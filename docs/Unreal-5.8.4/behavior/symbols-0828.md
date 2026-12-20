# Записи 827001–828000

[По модулям](README.md) · [Предыдущий том](symbols-0827.md) · [Следующий том](symbols-0829.md)

<a id="sym-827001"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeTitleColor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 55 · prototype

```
UE_API FLinearColor UMovieGraphAccumulationDOFModifierNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826693)

<a id="sym-827002"></a>

## UMovieGraphAccumulationDOFModifierNode::GetIconAndTint

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 56 · prototype

```
UE_API FSlateIcon UMovieGraphAccumulationDOFModifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826694)

<a id="sym-827003"></a>

## UMovieGraphAccumulationDOFModifierNode::GetAllModifiers

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 61 · prototype

```
UE_API TArray<UMovieGraphModifierBase * > UMovieGraphAccumulationDOFModifierNode::GetAllModifiers() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826695)

Комментарий исходника

```
~ Begin IMovieGraphModifierNodeInterface interface
```

<a id="sym-827004"></a>

## UMovieGraphAccumulationDOFModifierNode::SupportsCollections

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 62 · prototype

```
UE_API bool UMovieGraphAccumulationDOFModifierNode::SupportsCollections() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826696)

<a id="sym-827005"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeInstanceName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 66 · prototype

```
UE_API FString UMovieGraphAccumulationDOFModifierNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826697)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-827006"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAccumulationDOFMRG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-827007"></a>

## FMovieGraphAccumulationDOFPass::FMovieGraphAccumulationDOFPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 35 · prototype

```
FMovieGraphAccumulationDOFPass::FMovieGraphAccumulationDOFPass()
```

[Разбор связанной реализации](symbols-0827.md#sym-826699)

<a id="sym-827008"></a>

## FMovieGraphAccumulationDOFPass::Setup

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 40 · prototype

```
void FMovieGraphAccumulationDOFPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0827.md#sym-826701)

Комментарий исходника

```
~ FMovieGraphDeferredPass Interface
```

<a id="sym-827009"></a>

## FMovieGraphAccumulationDOFPass::Teardown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 41 · prototype

```
void FMovieGraphAccumulationDOFPass::Teardown()
```

[Разбор связанной реализации](symbols-0827.md#sym-826702)

<a id="sym-827010"></a>

## FMovieGraphAccumulationDOFPass::Render

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 42 · prototype

```
void FMovieGraphAccumulationDOFPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0827.md#sym-826706)

<a id="sym-827011"></a>

## FMovieGraphAccumulationDOFPass::AddReferencedObjects

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 43 · prototype

```
void FMovieGraphAccumulationDOFPass::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0827.md#sym-826703)

<a id="sym-827012"></a>

## FMovieGraphAccumulationDOFPass::UpdateRenderPassTelemetry

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 46 · prototype

```
void FMovieGraphAccumulationDOFPass::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826704)

Комментарий исходника

```
~ FMovieGraphImagePassBase Interface
```

<a id="sym-827013"></a>

## FMovieGraphAccumulationDOFPass::CreateSceneViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 47 · prototype

```
TSharedRef<FSceneViewFamilyContext> FMovieGraphAccumulationDOFPass::CreateSceneViewFamily(const UE::MovieGraph::Rendering::FViewFamilyInitData & InInitData) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826707)

<a id="sym-827014"></a>

## FMovieGraphAccumulationDOFPass::ComputeProjectionMatrixJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 48 · prototype

```
FVector2D FMovieGraphAccumulationDOFPass::ComputeProjectionMatrixJitter(const FVector2D & InDefaultJitter,const FIntPoint & InBackbufferResolution) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826708)

<a id="sym-827015"></a>

## FMovieGraphAccumulationDOFPass::CreateViewInitOptions

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 49 · prototype

```
FSceneViewInitOptions FMovieGraphAccumulationDOFPass::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateInterface * InViewStateInterface) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826709)

<a id="sym-827016"></a>

## FMovieGraphAccumulationDOFPass::CalculateProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 50 · prototype

```
void FMovieGraphAccumulationDOFPass::CalculateProjectionMatrix(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,FSceneViewProjectionData & InOutProjectionData,const FIntPoint InBackbufferResolution,const FIntPoint InAccumulatorResolution) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826710)

<a id="sym-827017"></a>

## FMovieGraphAccumulationDOFPass::ApplyMovieGraphOverridesToSceneView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 51 · prototype

```
void FMovieGraphAccumulationDOFPass::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const UE::MovieGraph::Rendering::FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826711)

<a id="sym-827018"></a>

## FMovieGraphAccumulationDOFPass::GetSceneViewState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 52 · prototype

```
FSceneViewStateInterface * FMovieGraphAccumulationDOFPass::GetSceneViewState(UMovieGraphImagePassBaseNode * ParentNodeThisFrame,int32_t TileX,int32_t TileY)
```

[Разбор связанной реализации](symbols-0827.md#sym-826712)

<a id="sym-827019"></a>

## FMovieGraphAccumulationDOFPass::GetPreviewBannerMessages

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 53 · prototype

```
void FMovieGraphAccumulationDOFPass::GetPreviewBannerMessages(TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826713)

<a id="sym-827020"></a>

## FMovieGraphAccumulationDOFPass::BuildSamplerConfig

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 122 · prototype

```
AccumulationDOF::FApertureSamplerConfig FMovieGraphAccumulationDOFPass::BuildSamplerConfig(UMovieGraphEvaluatedConfig * InEvaluatedConfig) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826719)

Комментарий исходника

```
Build sampler config from graph settings and component.
```

<a id="sym-827021"></a>

## FMovieGraphAccumulationDOFPass::BuildCameraState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 125 · prototype

```
AccumulationDOF::FApertureSamplerCameraState FMovieGraphAccumulationDOFPass::BuildCameraState() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826720)

Комментарий исходника

```
Build camera state from current sequence camera.
```

<a id="sym-827022"></a>

## FMovieGraphAccumulationDOFPass::InitializeSampler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 128 · prototype

```
void FMovieGraphAccumulationDOFPass::InitializeSampler(UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

[Разбор связанной реализации](symbols-0827.md#sym-826721)

Комментарий исходника

```
Initialize the aperture sampler.
```

<a id="sym-827023"></a>

## FMovieGraphAccumulationDOFPass::UpdateCameraDependentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 131 · prototype

```
void FMovieGraphAccumulationDOFPass::UpdateCameraDependentState()
```

[Разбор связанной реализации](symbols-0827.md#sym-826705)

Комментарий исходника

```
Update camera-dependent state (called each frame).
```

<a id="sym-827024"></a>

## FMovieGraphAccumulationDOFPass::FindCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 134 · prototype

```
UCineCameraComponent * FMovieGraphAccumulationDOFPass::FindCineCameraComponent() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826722)

Комментарий исходника

```
Find CineCameraComponent from MRG's camera binding.
```

<a id="sym-827025"></a>

## FMovieGraphAccumulationDOFPass::FindAccumulationDOFComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 137 · prototype

```
UAccumulationDOFComponent * FMovieGraphAccumulationDOFPass::FindAccumulationDOFComponent()
```

[Разбор связанной реализации](symbols-0827.md#sym-826723)

Комментарий исходника

```
Find AccumulationDOFComponent on the camera actor.
```

<a id="sym-827026"></a>

## FMovieGraphAccumulationDOFPass::GetEffectiveDOFSplatSize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 140 · prototype

```
float FMovieGraphAccumulationDOFPass::GetEffectiveDOFSplatSize() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826724)

Комментарий исходника

```
Get the DOF splat size from the component, or the default if there's no valid component.
```

<a id="sym-827027"></a>

## FMovieGraphAccumulationDOFPass::RenderSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 143 · prototype

```
void FMovieGraphAccumulationDOFPass::RenderSamples(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

[Разбор связанной реализации](symbols-0827.md#sym-826714)

Комментарий исходника

```
Render all aperture samples in one temporal sample.
```

<a id="sym-827028"></a>

## FMovieGraphAccumulationDOFPass::RenderSingleApertureSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 150 · prototype

```
void FMovieGraphAccumulationDOFPass::RenderSingleApertureSample(int32 SampleIndex,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

[Разбор связанной реализации](symbols-0827.md#sym-826715)

Комментарий исходника

```
Render a single aperture sample.
```

<a id="sym-827029"></a>

## FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFPass.h, строка 158 · prototype

```
void FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

[Разбор связанной реализации](symbols-0827.md#sym-826717)

Комментарий исходника

```
Injection pass and submit to MRG.
```

<a id="sym-827030"></a>

## FAccumulationDOFEditorCommands::RegisterCommands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorCommands.cpp, строка 7 · function

```
void FAccumulationDOFEditorCommands::RegisterCommands()
```

AST · строки 7–16

```
9 Вызывает UI_COMMAND( ToggleAccumulate, "Toggle Accumulate", "Toggle accumulation depth of field preview in the active viewport", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::D) )
```

<a id="sym-827031"></a>

## FAccumulationDOFEditorCommands::FAccumulationDOFEditorCommands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorCommands.h, строка 14 · function

```
FAccumulationDOFEditorCommands::FAccumulationDOFEditorCommands()
```

AST · строки 14–22

```
15 Инициализирует — : TCommands<FAccumulationDOFEditorCommands>( TEXT("AccumulationDOFEditor"), LOCTEXT("AccumulationDOFEditorCommandsContext", "Accumulation DOF"), TEXT("LevelViewport"), FAppStyle::GetAppStyleSetName() )
21 Пустое тело функции.
```

<a id="sym-827032"></a>

## FAccumulationDOFEditorCommands::RegisterCommands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorCommands.h, строка 24 · prototype

```
void FAccumulationDOFEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0828.md#sym-827030)

<a id="sym-827033"></a>

## FAccumulationDOFEditorModule::StartupModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 22 · function

```
void FAccumulationDOFEditorModule::StartupModule()
```

AST · строки 22–32

```
24 Записывает в ViewportManager значение MakeShared<FAccumulationDOFViewportManager>()
26 Вызывает FAccumulationDOFEditorCommands::Register()
28 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FAccumulationDOFEditorModule::OnEngineLoopInitComplete)
30 Записывает в ToolMenusStartupCallbackHandle значение UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FAccumulationDOFEditorModule::RegisterViewMenuExtension))
```

<a id="sym-827034"></a>

## FAccumulationDOFEditorModule::ShutdownModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 34 · function

```
void FAccumulationDOFEditorModule::ShutdownModule()
```

AST · строки 34–55

```
36 Если (ToolMenusStartupCallbackHandle.IsValid())
38   Вызывает UToolMenus::UnRegisterStartupCallback(ToolMenusStartupCallbackHandle)
39   Вызывает ToolMenusStartupCallbackHandle.Reset()
42 Вызывает UnregisterViewMenuExtension()
44 Вызывает BoundCommands.Reset()
45 Вызывает FAccumulationDOFEditorCommands::Unregister()
47 Если (GEditor)
49   Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
52 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
54 Вызывает ViewportManager.Reset()
```

<a id="sym-827035"></a>

## FAccumulationDOFEditorModule::RegisterViewMenuExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 57 · function

```
void FAccumulationDOFEditorModule::RegisterViewMenuExtension()
```

AST · строки 57–77

```
59 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScoped(this);
61 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolBar.PerformanceAndScalability");
63 Если (!Menu)
65   Завершает вызов без значения
68 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection( "AccumulationDOF", LOCTEXT("AccumulationDOF_SectionLabel", "Accumulation DOF") );
73 Вызывает Section.AddDynamicEntry( NAME_None, FNewToolMenuSectionDelegate::CreateRaw(this, &FAccumulationDOFEditorModule::AddAccumulationDOFControls) )
```

<a id="sym-827036"></a>

## FAccumulationDOFEditorModule::UnregisterViewMenuExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 79 · function

```
void FAccumulationDOFEditorModule::UnregisterViewMenuExtension()
```

AST · строки 79–85

```
81 Если (UObjectInitialized())
83   Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-827037"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 87 · function

```
void FAccumulationDOFEditorModule::AddAccumulationDOFControls(FToolMenuSection & InSection)
```

AST · строки 87–228

```
89 Объявляет — TSharedPtr<SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InSection);
91 Если (!LevelViewport.IsValid())
93   Завершает вызов без значения
96 Объявляет — TWeakPtr<SLevelViewport> WeakViewport = LevelViewport;
99 Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( FName("AccumulateDOF"), LOCTEXT("AccumulateDOF_Label", "Accumulate"), TAttribute<FText>::CreateLambda([]() -> FText { const FAccumulationDOFEditorCommands& Commands = FAccumulationDOFEditorCommands::Get(); if (Commands.ToggleAccumulate.IsValid()) { FText InputText = Commands.ToggleAccumulate->GetInputText(); if (!InputText.IsEmpty()) { return FText::Format(LOCTEXT("AccumulateDOF_Tooltip_WithShortcut", "Enable accumulation depth of field preview ({0})"), InputText); } } return LOCTEXT("AccumulateDOF_Tooltip_NoShortcut", "Enable accumulation depth of field preview (shortcut unset)"); }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } ToggleAccumulationForViewport(&Viewport->GetLevelViewportClient()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return false; } return IsAccumulationEnabledForViewport(&Viewport->GetLevelViewportClient()); })), EUserInterfaceActionType::ToggleButton ))
146 Объявляет — FToolMenuEntry OneshotEntry = FToolMenuEntry::InitMenuEntry( FName("OneshotDOF"), TAttribute<FText>::CreateLambda([this, WeakViewport]() -> FText { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return FText::GetEmpty(); } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); if (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient)) { if (Extension->IsFrozen()) { return LOCTEXT("UnfreezeDOF_Label", "Unfreeze"); } } return LOCTEXT("OneshotDOF_Label", "One-shot"); }), TAttribute<FText>::CreateLambda([this, WeakViewport]() -> FText { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return FText::GetEmpty(); } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); if (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient)) { if (Extension->IsFrozen()) { return LOCTEXT("UnfreezeDOF_Tooltip", "Unfreeze the accumulated DOF result"); } } return LOCTEXT("OneshotDOF_Tooltip", "Capture a single high-quality DOF frame"); }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); if (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient)) { if (Extension->IsFrozen()) { ViewportManager->Unfreeze(ViewportClient); return; } } ViewportManager->CaptureOneshot(ViewportClient); })), EUserInterfaceActionType::Button );
218 Вызывает InSection.AddEntry(OneshotEntry)
221 Вызывает InSection.AddSubMenu( "AccumulationDOFSettings", LOCTEXT("AccumulationDOFSettings_Label", "Settings"), LOCTEXT("AccumulationDOFSettings_ToolTip", "Sample count and splat size settings"), FNewToolMenuDelegate::CreateRaw(this, &FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu), false )
```

<a id="sym-827038"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 103 · function

```
FText FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0102()
```

Лямбда AST · строки 103–116

```
102 Захват лямбды — []
104 Объявляет — const FAccumulationDOFEditorCommands& Commands = FAccumulationDOFEditorCommands::Get();
106 Если (Commands.ToggleAccumulate.IsValid())
108   Объявляет — FText InputText = Commands.ToggleAccumulate->GetInputText();
109   Если (!InputText.IsEmpty())
111     Возвращает FText::Format(LOCTEXT("AccumulateDOF_Tooltip_WithShortcut", "Enable accumulation depth of field preview ({0})"), InputText)
115 Возвращает LOCTEXT("AccumulateDOF_Tooltip_NoShortcut", "Enable accumulation depth of field preview (shortcut unset)")
```

<a id="sym-827039"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 120 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0202()
```

Лямбда AST · строки 120–129

```
119 Захват лямбды — [this, WeakViewport]
121 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
123 Если (!Viewport.IsValid())
125   Завершает вызов без значения
128 Вызывает ToggleAccumulationForViewport(&Viewport->GetLevelViewportClient())
```

<a id="sym-827040"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0302

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 132 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0302()
```

Лямбда AST · строки 132–141

```
131 Захват лямбды — [this, WeakViewport]
133 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
135 Если (!Viewport.IsValid())
137   Возвращает false
140 Возвращает IsAccumulationEnabledForViewport(&Viewport->GetLevelViewportClient())
```

<a id="sym-827041"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0402

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 149 · function

```
FText FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0402()
```

Лямбда AST · строки 149–168

```
148 Захват лямбды — [this, WeakViewport]
150 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
152 Если (!Viewport.IsValid())
154   Возвращает FText::GetEmpty()
157 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
159 Если (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient))
161   Если (Extension->IsFrozen())
163     Возвращает LOCTEXT("UnfreezeDOF_Label", "Unfreeze")
167 Возвращает LOCTEXT("OneshotDOF_Label", "One-shot")
```

<a id="sym-827042"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0502

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 170 · function

```
FText FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0502()
```

Лямбда AST · строки 170–189

```
169 Захват лямбды — [this, WeakViewport]
171 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
173 Если (!Viewport.IsValid())
175   Возвращает FText::GetEmpty()
178 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
180 Если (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient))
182   Если (Extension->IsFrozen())
184     Возвращает LOCTEXT("UnfreezeDOF_Tooltip", "Unfreeze the accumulated DOF result")
188 Возвращает LOCTEXT("OneshotDOF_Tooltip", "Capture a single high-quality DOF frame")
```

<a id="sym-827043"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0602

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 193 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFControls::__anon3250ee5a0602()
```

Лямбда AST · строки 193–214

```
192 Захват лямбды — [this, WeakViewport]
194 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
196 Если (!Viewport.IsValid())
198   Завершает вызов без значения
201 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
203 Если (TSharedPtr<FAccumulationDOFViewportExtension> Extension = ViewportManager->GetViewportExtension(ViewportClient))
205   Если (Extension->IsFrozen())
207     Вызывает ViewportManager->Unfreeze(ViewportClient)
209     Завершает вызов без значения
213 Вызывает ViewportManager->CaptureOneshot(ViewportClient)
```

<a id="sym-827044"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 230 · function

```
void FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu(UToolMenu * Menu)
```

AST · строки 230–410

```
232 Записывает в Menu->bSearchable значение false
234 Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection( "AdvancedSettings", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* DynamicMenu) { TSharedPtr<SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(DynamicMenu); if (!LevelViewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &LevelViewport->GetLevelViewportClient(); ViewportManager->FindOrAddViewportSettings(ViewportClient); TWeakPtr<SLevelViewport> WeakViewport = LevelViewport; FToolMenuSection& SettingsSection = DynamicMenu->AddSection("AdvancedDOFSettings"); // Use Camera Settings checkbox SettingsSection.AddEntry(FToolMenuEntry::InitMenuEntry( FName("UseCameraSettings"), LOCTEXT("UseCameraSettings_Label", "Use Camera Settings"), LOCTEXT("UseCameraSettings_Tooltip", "Use the number of samples and DOF splat size specified the cine camera's AccumulationDOF component, if there is one."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.bUseCameraSettings = !Settings.bUseCameraSettings; EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return false; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings && Settings->bUseCameraSettings; })), EUserInterfaceActionType::ToggleButton )); // Number of samples SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "NumSamplesWidget", SNew(SSpinBox<int32>) .MinValue(1) .MaxValue(16384) .IsEnabled_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return true; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return !Settings || !Settings->bUseCameraSettings; }) .Value_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return 256; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings ? Settings->NumApertureSamples : 256; }) .OnValueCommitted_Lambda([this, WeakViewport](int32 NewValue, ETextCommit::Type) { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.NumApertureSamples = FMath::Clamp(NewValue, 1, 16384); EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), LOCTEXT("NumSamplesLabel", "Samples   ") )); // DOF Splat Size SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "SplatSizeWidget", SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) .IsEnabled_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return true; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return !Settings || !Settings->bUseCameraSettings; }) .Value_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return 0.125f; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings ? Settings->DOFSplatSize : 0.125f; }) .OnValueCommitted_Lambda([this, WeakViewport](float NewValue, ETextCommit::Type) { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.DOFSplatSize = FMath::Clamp(NewValue, 0.0f, 1.0f); EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), LOCTEXT("SplatSizeLabel", "Splat Size") )); }));
```

<a id="sym-827045"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 237 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 237–409

```
236 Захват лямбды — [this]
238 Объявляет — TSharedPtr<SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(DynamicMenu);
240 Если (!LevelViewport.IsValid())
242   Завершает вызов без значения
245 Объявляет — FLevelEditorViewportClient* ViewportClient = &LevelViewport->GetLevelViewportClient();
246 Вызывает ViewportManager->FindOrAddViewportSettings(ViewportClient)
247 Объявляет — TWeakPtr<SLevelViewport> WeakViewport = LevelViewport;
248 Объявляет — FToolMenuSection& SettingsSection = DynamicMenu->AddSection("AdvancedDOFSettings");
251 Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitMenuEntry( FName("UseCameraSettings"), LOCTEXT("UseCameraSettings_Label", "Use Camera Settings"), LOCTEXT("UseCameraSettings_Tooltip", "Use the number of samples and DOF splat size specified the cine camera's AccumulationDOF component, if there is one."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.bUseCameraSettings = !Settings.bUseCameraSettings; EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return false; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings && Settings->bUseCameraSettings; })), EUserInterfaceActionType::ToggleButton ))
296 Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "NumSamplesWidget", SNew(SSpinBox<int32>) .MinValue(1) .MaxValue(16384) .IsEnabled_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return true; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return !Settings || !Settings->bUseCameraSettings; }) .Value_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return 256; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings ? Settings->NumApertureSamples : 256; }) .OnValueCommitted_Lambda([this, WeakViewport](int32 NewValue, ETextCommit::Type) { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.NumApertureSamples = FMath::Clamp(NewValue, 1, 16384); EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), LOCTEXT("NumSamplesLabel", "Samples   ") ))
353 Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "SplatSizeWidget", SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) .IsEnabled_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return true; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return !Settings || !Settings->bUseCameraSettings; }) .Value_Lambda([this, WeakViewport]() { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return 0.125f; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient); return Settings ? Settings->DOFSplatSize : 0.125f; }) .OnValueCommitted_Lambda([this, WeakViewport](float NewValue, ETextCommit::Type) { TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return; } FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient(); FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient); Settings.DOFSplatSize = FMath::Clamp(NewValue, 0.0f, 1.0f); EnsureViewportTrackedForPersistence(ViewportClient, Viewport); ViewportManager->RestartAccumulation(ViewportClient); if (ViewportClient->Viewport) { ViewportClient->Viewport->Invalidate(); } }), LOCTEXT("SplatSizeLabel", "Splat Size") ))
```

<a id="sym-827046"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0802

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 258 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0802()
```

Лямбда AST · строки 258–276

```
257 Захват лямбды — [this, WeakViewport]
259 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
261 Если (!Viewport.IsValid())
263   Завершает вызов без значения
266 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
267 Объявляет — FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient);
268 Записывает в Settings.bUseCameraSettings значение !Settings.bUseCameraSettings
269 Вызывает EnsureViewportTrackedForPersistence(ViewportClient, Viewport)
270 Вызывает ViewportManager->RestartAccumulation(ViewportClient)
272 Если (ViewportClient->Viewport)
274   Вызывает ViewportClient->Viewport->Invalidate()
```

<a id="sym-827047"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0902

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 279 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0902()
```

Лямбда AST · строки 279–291

```
278 Захват лямбды — [this, WeakViewport]
280 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
282 Если (!Viewport.IsValid())
284   Возвращает false
287 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
288 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
290 Возвращает Settings && Settings->bUseCameraSettings
```

<a id="sym-827048"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0a02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 302 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0a02()
```

Лямбда AST · строки 302–314

```
301 Захват лямбды — [this, WeakViewport]
303 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
305 Если (!Viewport.IsValid())
307   Возвращает true
310 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
311 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
313 Возвращает !Settings || !Settings->bUseCameraSettings
```

<a id="sym-827049"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0b02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 316 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0b02()
```

Лямбда AST · строки 316–328

```
315 Захват лямбды — [this, WeakViewport]
317 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
319 Если (!Viewport.IsValid())
321   Возвращает 256
324 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
325 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
327 Возвращает Settings ? Settings->NumApertureSamples : 256
```

<a id="sym-827050"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0c02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 330 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0c02(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 330–348

```
329 Захват лямбды — [this, WeakViewport]
331 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
333 Если (!Viewport.IsValid())
335   Завершает вызов без значения
338 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
339 Объявляет — FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient);
340 Записывает в Settings.NumApertureSamples значение FMath::Clamp(NewValue, 1, 16384)
341 Вызывает EnsureViewportTrackedForPersistence(ViewportClient, Viewport)
342 Вызывает ViewportManager->RestartAccumulation(ViewportClient)
344 Если (ViewportClient->Viewport)
346   Вызывает ViewportClient->Viewport->Invalidate()
```

<a id="sym-827051"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0d02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 360 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0d02()
```

Лямбда AST · строки 360–372

```
359 Захват лямбды — [this, WeakViewport]
361 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
363 Если (!Viewport.IsValid())
365   Возвращает true
368 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
369 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
371 Возвращает !Settings || !Settings->bUseCameraSettings
```

<a id="sym-827052"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0e02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 374 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0e02()
```

Лямбда AST · строки 374–386

```
373 Захват лямбды — [this, WeakViewport]
375 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
377 Если (!Viewport.IsValid())
379   Возвращает 0.125f
382 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
383 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
385 Возвращает Settings ? Settings->DOFSplatSize : 0.125f
```

<a id="sym-827053"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0f02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 388 · function

```
FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu::__anon3250ee5a0702::__anon3250ee5a0f02(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 388–406

```
387 Захват лямбды — [this, WeakViewport]
389 Объявляет — TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
391 Если (!Viewport.IsValid())
393   Завершает вызов без значения
396 Объявляет — FLevelEditorViewportClient* ViewportClient = &Viewport->GetLevelViewportClient();
397 Объявляет — FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient);
398 Записывает в Settings.DOFSplatSize значение FMath::Clamp(NewValue, 0.0f, 1.0f)
399 Вызывает EnsureViewportTrackedForPersistence(ViewportClient, Viewport)
400 Вызывает ViewportManager->RestartAccumulation(ViewportClient)
402 Если (ViewportClient->Viewport)
404   Вызывает ViewportClient->Viewport->Invalidate()
```

<a id="sym-827054"></a>

## FAccumulationDOFEditorModule::OnLevelViewportClientListChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 412 · function

```
void FAccumulationDOFEditorModule::OnLevelViewportClientListChanged()
```

AST · строки 412–458

```
414 Если (!GEditor)
416   Завершает вызов без значения
419 Объявляет — const TArray<FLevelEditorViewportClient*> LevelViewportClients = GEditor->GetLevelViewportClients();
423 Цикл — for (auto ViewportIt = ConfiguredViewports.CreateIterator(); ViewportIt; ++ViewportIt)
425   Объявляет — FViewportPair& ViewportData = *ViewportIt;
427   Объявляет — bool bViewportStillExists = LevelViewportClients.ContainsByPredicate([ViewportData](const FLevelEditorViewportClient* Other) { return Other == ViewportData.Key; });
432   Если (bViewportStillExists)
434     Переходит к следующей итерации — continue;
438   Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportData.Key);
440   Если (Settings)
442     Вызывает GetMutableDefault<UAccumulationDOFLevelViewportSettings>()->SetViewportSettings(ViewportData.Value, *Settings)
443     Вызывает GetMutableDefault<UAccumulationDOFLevelViewportSettings>()->SaveConfig()
444     Вызывает ViewportManager->RemoveViewportSettings(ViewportData.Key)
447   Вызывает ViewportIt.RemoveCurrent()
451 Вызывает ViewportManager->RemoveInvalidViewports(LevelViewportClients)
454 Перебор — for (FLevelEditorViewportClient* LevelViewportClient : LevelViewportClients)
456   Вызывает SetupViewportDisplaySettings(LevelViewportClient)
```

<a id="sym-827055"></a>

## FAccumulationDOFEditorModule::OnLevelViewportClientListChanged::__anon3250ee5a1002

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 428 · function

```
FAccumulationDOFEditorModule::OnLevelViewportClientListChanged::__anon3250ee5a1002(const FLevelEditorViewportClient* Other)
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [ViewportData]
429 Возвращает Other == ViewportData.Key
```

<a id="sym-827056"></a>

## FAccumulationDOFEditorModule::OnEngineLoopInitComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 460 · function

```
void FAccumulationDOFEditorModule::OnEngineLoopInitComplete()
```

AST · строки 460–468

```
462 Если (GEditor)
464   Вызывает GEditor->OnLevelViewportClientListChanged().AddRaw(this, &FAccumulationDOFEditorModule::OnLevelViewportClientListChanged)
467 Вызывает BindCommands()
```

<a id="sym-827057"></a>

## FAccumulationDOFEditorModule::SetupViewportDisplaySettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 470 · function

```
void FAccumulationDOFEditorModule::SetupViewportDisplaySettings(FLevelEditorViewportClient * Client)
```

AST · строки 470–502

```
472 Объявляет — bool bAlreadyConfigured = ConfiguredViewports.ContainsByPredicate([Client](const FViewportPair& Other) { return Other.Key == Client; });
477 Если (bAlreadyConfigured)
479   Завершает вызов без значения
482 Объявляет — TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(Client->GetEditorViewportWidget());
484 Если (!LevelViewport.IsValid())
486   Завершает вызов без значения
489 Объявляет — TOptional<FAccumulationDOFViewportSettings> PresetConfig = GetDefault<UAccumulationDOFLevelViewportSettings>()->GetViewportSettings(LevelViewport->GetConfigKey());
492 Если (!PresetConfig.IsSet())
494   Завершает вызов без значения
497 Объявляет — FAccumulationDOFViewportSettings& ViewportConfig = ViewportManager->FindOrAddViewportSettings(Client);
498 Записывает в ViewportConfig значение PresetConfig.GetValue()
500 Объявляет — FViewportPair NewEntry(Client, LevelViewport->GetConfigKey());
501 Вызывает ConfiguredViewports.Emplace(MoveTemp(NewEntry))
```

<a id="sym-827058"></a>

## FAccumulationDOFEditorModule::SetupViewportDisplaySettings::__anon3250ee5a1102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 473 · function

```
FAccumulationDOFEditorModule::SetupViewportDisplaySettings::__anon3250ee5a1102(const FViewportPair& Other)
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [Client]
474 Возвращает Other.Key == Client
```

<a id="sym-827059"></a>

## FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 504 · function

```
void FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence(FLevelEditorViewportClient * Client,TSharedPtr<SLevelViewport> LevelViewport)
```

AST · строки 504–523

```
506 Если (!Client || !LevelViewport.IsValid())
508   Завершает вызов без значения
511 Объявляет — bool bAlreadyTracked = ConfiguredViewports.ContainsByPredicate([Client](const FViewportPair& Other) { return Other.Key == Client; });
516 Если (bAlreadyTracked)
518   Завершает вызов без значения
521 Объявляет — FViewportPair NewEntry(Client, LevelViewport->GetConfigKey());
522 Вызывает ConfiguredViewports.Emplace(MoveTemp(NewEntry))
```

<a id="sym-827060"></a>

## FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence::__anon3250ee5a1202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 512 · function

```
FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence::__anon3250ee5a1202(const FViewportPair& Other)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [Client]
513 Возвращает Other.Key == Client
```

<a id="sym-827061"></a>

## FAccumulationDOFEditorModule::ToggleAccumulationForViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 525 · function

```
void FAccumulationDOFEditorModule::ToggleAccumulationForViewport(FLevelEditorViewportClient * ViewportClient)
```

AST · строки 525–547

```
527 Если (!ViewportClient)
529   Завершает вызов без значения
532 Объявляет — TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(ViewportClient->GetEditorViewportWidget());
533 Объявляет — FAccumulationDOFViewportSettings& Settings = ViewportManager->FindOrAddViewportSettings(ViewportClient);
534 Записывает в Settings.bIsEnabled значение !Settings.bIsEnabled
536 Если (LevelViewport.IsValid())
538   Вызывает EnsureViewportTrackedForPersistence(ViewportClient, LevelViewport)
541 Вызывает ViewportManager->Unfreeze(ViewportClient)
543 Если (ViewportClient->Viewport)
545   Вызывает ViewportClient->Viewport->Invalidate()
```

<a id="sym-827062"></a>

## FAccumulationDOFEditorModule::IsAccumulationEnabledForViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 549 · function

```
bool FAccumulationDOFEditorModule::IsAccumulationEnabledForViewport(FLevelEditorViewportClient * ViewportClient) const
```

AST · строки 549–559

```
551 Если (!ViewportClient)
553   Возвращает false
556 Объявляет — const FAccumulationDOFViewportSettings* Settings = ViewportManager->GetViewportSettings(ViewportClient);
558 Возвращает Settings && Settings->bIsEnabled
```

<a id="sym-827063"></a>

## FAccumulationDOFEditorModule::BindCommands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 561 · function

```
void FAccumulationDOFEditorModule::BindCommands()
```

AST · строки 561–596

```
563 Если (!FModuleManager::Get().IsModuleLoaded("LevelEditor"))
565   Завершает вызов без значения
568 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
569 Объявляет — const TSharedRef<FUICommandList>& GlobalActions = LevelEditorModule.GetGlobalLevelEditorActions();
571 Объявляет — const FAccumulationDOFEditorCommands& Commands = FAccumulationDOFEditorCommands::Get();
573 Записывает в BoundCommands значение MakeShared<FUICommandList>()
574 Вызывает BoundCommands->MapAction( Commands.ToggleAccumulate, FExecuteAction::CreateLambda([]() { if (FAccumulationDOFEditorModule* Module = FModuleManager::Get().GetModulePtr<FAccumulationDOFEditorModule>("AccumulationDOFEditor")) { Module->ToggleAccumulationForViewport(GCurrentLevelEditingViewportClient); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (FAccumulationDOFEditorModule* Module = FModuleManager::Get().GetModulePtr<FAccumulationDOFEditorModule>("AccumulationDOFEditor")) { return Module->IsAccumulationEnabledForViewport(GCurrentLevelEditingViewportClient); } return false; }) )
595 Вызывает GlobalActions->Append(BoundCommands.ToSharedRef())
```

<a id="sym-827064"></a>

## FAccumulationDOFEditorModule::BindCommands::__anon3250ee5a1302

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 577 · function

```
FAccumulationDOFEditorModule::BindCommands::__anon3250ee5a1302()
```

Лямбда AST · строки 577–582

```
576 Захват лямбды — []
578 Если (FAccumulationDOFEditorModule* Module = FModuleManager::Get().GetModulePtr<FAccumulationDOFEditorModule>("AccumulationDOFEditor"))
580   Вызывает Module->ToggleAccumulationForViewport(GCurrentLevelEditingViewportClient)
```

<a id="sym-827065"></a>

## FAccumulationDOFEditorModule::BindCommands::__anon3250ee5a1402

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.cpp, строка 585 · function

```
FAccumulationDOFEditorModule::BindCommands::__anon3250ee5a1402()
```

Лямбда AST · строки 585–592

```
584 Захват лямбды — []
586 Если (FAccumulationDOFEditorModule* Module = FModuleManager::Get().GetModulePtr<FAccumulationDOFEditorModule>("AccumulationDOFEditor"))
588   Возвращает Module->IsAccumulationEnabledForViewport(GCurrentLevelEditingViewportClient)
591 Возвращает false
```

<a id="sym-827066"></a>

## FAccumulationDOFEditorModule::StartupModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 24 · prototype

```
void FAccumulationDOFEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0828.md#sym-827033)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-827067"></a>

## FAccumulationDOFEditorModule::ShutdownModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 25 · prototype

```
void FAccumulationDOFEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0828.md#sym-827034)

<a id="sym-827068"></a>

## FAccumulationDOFEditorModule::GetViewportManager

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 29 · function

```
FAccumulationDOFViewportManager & FAccumulationDOFEditorModule::GetViewportManager()
```

Границы Ctags · строки 29–33

```
31 Вызывает check(ViewportManager.IsValid())
32 Возвращает *ViewportManager
```

<a id="sym-827069"></a>

## FAccumulationDOFEditorModule::Get

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 36 · function

```
FAccumulationDOFEditorModule & FAccumulationDOFEditorModule::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает FModuleManager::GetModuleChecked<FAccumulationDOFEditorModule>("AccumulationDOFEditor")
```

<a id="sym-827070"></a>

## FAccumulationDOFEditorModule::RegisterViewMenuExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 44 · prototype

```
void FAccumulationDOFEditorModule::RegisterViewMenuExtension()
```

[Разбор связанной реализации](symbols-0828.md#sym-827035)

Комментарий исходника

```
Register the View menu extension
```

<a id="sym-827071"></a>

## FAccumulationDOFEditorModule::UnregisterViewMenuExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 47 · prototype

```
void FAccumulationDOFEditorModule::UnregisterViewMenuExtension()
```

[Разбор связанной реализации](symbols-0828.md#sym-827036)

Комментарий исходника

```
Unregister the View menu extension
```

<a id="sym-827072"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFControls

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 50 · prototype

```
void FAccumulationDOFEditorModule::AddAccumulationDOFControls(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0828.md#sym-827037)

Комментарий исходника

```
Add Accumulate checkbox and One-shot button to the section
```

<a id="sym-827073"></a>

## FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 53 · prototype

```
void FAccumulationDOFEditorModule::AddAccumulationDOFSettingsSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0828.md#sym-827044)

Комментарий исходника

```
Build the settings submenu (Samples, Splat Size)
```

<a id="sym-827074"></a>

## FAccumulationDOFEditorModule::OnLevelViewportClientListChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 56 · prototype

```
void FAccumulationDOFEditorModule::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827054)

Комментарий исходника

```
Called when level viewport client list changes
```

<a id="sym-827075"></a>

## FAccumulationDOFEditorModule::OnEngineLoopInitComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 59 · prototype

```
void FAccumulationDOFEditorModule::OnEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0828.md#sym-827056)

Комментарий исходника

```
Called when engine loop initialization is complete
```

<a id="sym-827076"></a>

## FAccumulationDOFEditorModule::SetupViewportDisplaySettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 62 · prototype

```
void FAccumulationDOFEditorModule::SetupViewportDisplaySettings(FLevelEditorViewportClient * Client)
```

[Разбор связанной реализации](symbols-0828.md#sym-827057)

Комментарий исходника

```
Setup viewport display settings from saved config
```

<a id="sym-827077"></a>

## FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 65 · prototype

```
void FAccumulationDOFEditorModule::EnsureViewportTrackedForPersistence(FLevelEditorViewportClient * Client,TSharedPtr<class SLevelViewport> LevelViewport)
```

[Разбор связанной реализации](symbols-0828.md#sym-827059)

Комментарий исходника

```
Ensure viewport is tracked for settings persistence on removal
```

<a id="sym-827078"></a>

## FAccumulationDOFEditorModule::ToggleAccumulationForViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 68 · prototype

```
void FAccumulationDOFEditorModule::ToggleAccumulationForViewport(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827061)

Комментарий исходника

```
Toggle accumulation for a specific viewport client
```

<a id="sym-827079"></a>

## FAccumulationDOFEditorModule::IsAccumulationEnabledForViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 71 · prototype

```
bool FAccumulationDOFEditorModule::IsAccumulationEnabledForViewport(FLevelEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827062)

Комментарий исходника

```
Check if accumulation is enabled for a specific viewport client
```

<a id="sym-827080"></a>

## FAccumulationDOFEditorModule::BindCommands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorModule.h, строка 74 · prototype

```
void FAccumulationDOFEditorModule::BindCommands()
```

[Разбор связанной реализации](symbols-0828.md#sym-827063)

Комментарий исходника

```
Bind keyboard shortcut commands
```

<a id="sym-827081"></a>

## FAccumulationDOFPerViewportSettingsPair::ToSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 44 · function

```
FAccumulationDOFViewportSettings FAccumulationDOFPerViewportSettingsPair::ToSettings() const
```

AST · строки 44–55

```
46 Объявляет — FAccumulationDOFViewportSettings Settings;
48 Записывает в Settings.bIsEnabled значение bIsEnabled
49 Записывает в Settings.bUseCameraSettings значение bUseCameraSettings
50 Записывает в Settings.NumApertureSamples значение FMath::Max(1, NumApertureSamples)
51 Записывает в Settings.DOFSplatSize значение FMath::Clamp(DOFSplatSize, 0.0f, 1.0f)
52 Записывает в Settings.SamplesPerFrame значение FMath::Max(1, SamplesPerFrame)
54 Возвращает Settings
```

<a id="sym-827082"></a>

## FAccumulationDOFPerViewportSettingsPair::FromSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 58 · function

```
void FAccumulationDOFPerViewportSettingsPair::FromSettings(const FAccumulationDOFViewportSettings & Settings)
```

AST · строки 58–65

```
60 Записывает в bIsEnabled значение Settings.bIsEnabled
61 Записывает в bUseCameraSettings значение Settings.bUseCameraSettings
62 Записывает в NumApertureSamples значение Settings.NumApertureSamples
63 Записывает в DOFSplatSize значение Settings.DOFSplatSize
64 Записывает в SamplesPerFrame значение Settings.SamplesPerFrame
```

<a id="sym-827083"></a>

## UAccumulationDOFLevelViewportSettings::GetViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 83 · function

```
TOptional<FAccumulationDOFViewportSettings> UAccumulationDOFLevelViewportSettings::GetViewportSettings(FName ViewportIdentifier) const
```

AST · строки 83–102

```
85 Если (ViewportIdentifier.IsNone())
87   Возвращает TOptional<FAccumulationDOFViewportSettings>()
90 Объявляет — const FAccumulationDOFPerViewportSettingsPair* Found = ViewportsSettings.FindByPredicate( [ViewportIdentifier](const FAccumulationDOFPerViewportSettingsPair& Pair) { return Pair.ViewportIdentifier == ViewportIdentifier; });
96 Если (Found)
98   Возвращает Found->ToSettings()
101 Возвращает TOptional<FAccumulationDOFViewportSettings>()
```

<a id="sym-827084"></a>

## UAccumulationDOFLevelViewportSettings::GetViewportSettings::__anon2e99dc2a0102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 92 · function

```
UAccumulationDOFLevelViewportSettings::GetViewportSettings::__anon2e99dc2a0102(const FAccumulationDOFPerViewportSettingsPair& Pair)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [ViewportIdentifier]
93 Возвращает Pair.ViewportIdentifier == ViewportIdentifier
```

<a id="sym-827085"></a>

## UAccumulationDOFLevelViewportSettings::SetViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 105 · function

```
void UAccumulationDOFLevelViewportSettings::SetViewportSettings(FName ViewportIdentifier,const FAccumulationDOFViewportSettings & Settings)
```

AST · строки 105–129

```
107 Если (ViewportIdentifier.IsNone())
109   Завершает вызов без значения
112 Объявляет — FAccumulationDOFPerViewportSettingsPair* Found = ViewportsSettings.FindByPredicate( [ViewportIdentifier](const FAccumulationDOFPerViewportSettingsPair& Pair) { return Pair.ViewportIdentifier == ViewportIdentifier; });
118 Если (Found)
120   Вызывает Found->FromSettings(Settings)
122 Иначе
124   Объявляет — FAccumulationDOFPerViewportSettingsPair NewPair;
125   Записывает в NewPair.ViewportIdentifier значение ViewportIdentifier
126   Вызывает NewPair.FromSettings(Settings)
127   Вызывает ViewportsSettings.Add(NewPair)
```

<a id="sym-827086"></a>

## UAccumulationDOFLevelViewportSettings::SetViewportSettings::__anon2e99dc2a0202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFEditorSettings.h, строка 114 · function

```
UAccumulationDOFLevelViewportSettings::SetViewportSettings::__anon2e99dc2a0202(const FAccumulationDOFPerViewportSettingsPair& Pair)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [ViewportIdentifier]
115 Возвращает Pair.ViewportIdentifier == ViewportIdentifier
```

<a id="sym-827087"></a>

## GetCameraFilmbackAspectRatio

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 48 · function

```
float GetCameraFilmbackAspectRatio(const UCineCameraComponent * CineCam)
```

AST · строки 48–75

```
50 Если (!CineCam)
52   Возвращает 0.0f
55 Объявляет — const float SensorWidth = CineCam->Filmback.SensorWidth;
56 Объявляет — const float SensorHeight = CineCam->Filmback.SensorHeight;
57 Объявляет — const float SqueezeFactor = CineCam->LensSettings.SqueezeFactor;
60 Если (SensorHeight <= UE_KINDA_SMALL_NUMBER)
62   Возвращает 0.0f
66 Объявляет — float FilmbackAspectRatio = (SensorWidth * SqueezeFactor) / SensorHeight;
69 Если (CineCam->CropSettings.AspectRatio > 0.0f)
71   Записывает в FilmbackAspectRatio значение CineCam->CropSettings.AspectRatio
74 Возвращает FilmbackAspectRatio
```

<a id="sym-827088"></a>

## FAccumulationDOFViewportExtension::FAccumulationDOFViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 78 · function

```
FAccumulationDOFViewportExtension::FAccumulationDOFViewportExtension(const FAutoRegister & AutoRegister,FLevelEditorViewportClient * AssociatedViewportClient)
```

AST · строки 78–107

```
81 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , LinkedViewportClient(AssociatedViewportClient)
85 Если (GEngine)
87   Записывает в OnActorMovedHandle значение GEngine->OnActorMoved().AddRaw( this, &FAccumulationDOFViewportExtension::OnSceneActorMoved )
91   Записывает в OnLevelActorAddedHandle значение GEngine->OnLevelActorAdded().AddRaw( this, &FAccumulationDOFViewportExtension::OnSceneLevelActorAdded )
95   Записывает в OnLevelActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddRaw( this, &FAccumulationDOFViewportExtension::OnSceneLevelActorDeleted )
99   Записывает в OnComponentTransformChangedHandle значение GEngine->OnComponentTransformChanged().AddRaw( this, &FAccumulationDOFViewportExtension::OnSceneComponentTransformChanged )
104 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw( this, &FAccumulationDOFViewportExtension::OnSceneObjectPropertyChanged )
```

<a id="sym-827089"></a>

## FAccumulationDOFViewportExtension::~FAccumulationDOFViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 109 · function

```
FAccumulationDOFViewportExtension::~FAccumulationDOFViewportExtension()
```

AST · строки 109–145

```
112 Если (GEngine)
114   Если (OnActorMovedHandle.IsValid())
116     Вызывает GEngine->OnActorMoved().Remove(OnActorMovedHandle)
119   Если (OnLevelActorAddedHandle.IsValid())
121     Вызывает GEngine->OnLevelActorAdded().Remove(OnLevelActorAddedHandle)
124   Если (OnLevelActorDeletedHandle.IsValid())
126     Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
129   Если (OnComponentTransformChangedHandle.IsValid())
131     Вызывает GEngine->OnComponentTransformChanged().Remove(OnComponentTransformChangedHandle)
135 Если (OnObjectPropertyChangedHandle.IsValid())
137   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
140 Если (ApertureSampler)
142   Вызывает ApertureSampler->Shutdown()
143   Записывает в ApertureSampler значение nullptr
```

<a id="sym-827090"></a>

## FAccumulationDOFViewportExtension::AddReferencedObjects

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 147 · function

```
void FAccumulationDOFViewportExtension::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 147–153

```
149 Если (ApertureSampler)
151   Вызывает Collector.AddReferencedObject(ApertureSampler)
```

<a id="sym-827091"></a>

## FAccumulationDOFViewportExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 155 · function

```
bool FAccumulationDOFViewportExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 155–177

```
157 Если (!Context.Viewport || LinkedViewportClient != Context.Viewport->GetClient())
159   Возвращает false
163 Если (!Settings.bIsEnabled && !bIsFrozen)
165   Возвращает false
171 Если (!GetPilotedCineCameraActor())
173   Возвращает false
176 Возвращает true
```

<a id="sym-827092"></a>

## FAccumulationDOFViewportExtension::SetupView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 179 · function

```
void FAccumulationDOFViewportExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 179–216

```
181 Записывает в bIsViewModeCompatible значение IsViewModeCompatible(InView)
184 Объявляет — EViewModeIndex NewViewMode = FindViewMode(InView.Family->EngineShowFlags);
185 Если (NewViewMode != CachedViewMode)
187   Записывает в CachedViewMode значение NewViewMode
188   Вызывает IncrementInvalidationCounter()
192 Если (!bIsViewModeCompatible || (!Settings.bIsEnabled && !bIsFrozen))
194   Завершает вызов без значения
198 Записывает в CachedViewRect значение InView.UnscaledViewRect
201 Вызывает const_cast<FSceneViewFamily*>(InView.Family)->EngineShowFlags.SetDepthOfField(false)
205 Объявляет — bool bUseSpectralLateralCA = true;
207 Если (UAccumulationDOFComponent* DOFComp = GetPilotedDOFComponent())
209   Записывает в bUseSpectralLateralCA значение DOFComp->bSpectralLateralChromaticAberration
212 Если (bUseSpectralLateralCA)
214   Записывает в InView.FinalPostProcessSettings.SceneFringeIntensity значение 0.0f
```

<a id="sym-827093"></a>

## FAccumulationDOFViewportExtension::BeginRenderViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 218 · function

```
void FAccumulationDOFViewportExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 218–266

```
221 Если ((!Settings.bIsEnabled && !bIsFrozen) || !bIsViewModeCompatible)
223   Завершает вызов без значения
227 Объявляет — uint64 CurrentFrame = GFrameCounter;
229 Если (CurrentFrame == LastTickFrame)
231   Завершает вызов без значения
234 Записывает в LastTickFrame значение CurrentFrame
237 Вызывает CheckFrozenCameraStateChanged()
239 Вызывает TickAmortizedRendering()
242 Если (ApertureSampler)
244   Записывает в CachedPreviewTexture значение ApertureSampler->PreparePreviewTexture()
245   Записывает в CachedProgressFraction значение ApertureSampler->GetProgress().GetProgressFraction()
246   Записывает в bCachedIsComplete значение ApertureSampler->IsComplete()
248   Если (UTextureRenderTarget2D* PreviewRT = CachedPreviewTexture.Get())
250     Если (FTextureRenderTargetResource* Resource = PreviewRT->GameThread_GetRenderTargetResource())
252       Записывает в CachedPreviewRHITexture_RenderThread значение Resource->GetRenderTargetTexture()
254     Иначе
256       Записывает в CachedPreviewRHITexture_RenderThread значение nullptr
259   Иначе
261     Записывает в CachedPreviewRHITexture_RenderThread значение nullptr
265 Записывает в bCachedIsFrozen значение bIsFrozen
```

<a id="sym-827094"></a>

## FAccumulationDOFViewportExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 268 · function

```
void FAccumulationDOFViewportExtension::SubscribeToPostProcessingPass(EPostProcessingPass Pass,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 268–285

```
275 Если ((!Settings.bIsEnabled && !bIsFrozen) || !bIsViewModeCompatible)
277   Завершает вызов без значения
280 Если (Pass == EPostProcessingPass::MotionBlur)
282   Вызывает InOutPassCallbacks.Add( FAfterPassCallbackDelegate::CreateRaw(this, &FAccumulationDOFViewportExtension::ProcessAtMotionBlurPass_RenderThread))
```

<a id="sym-827095"></a>

## FAccumulationDOFViewportExtension::TickAmortizedRendering

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 287 · function

```
void FAccumulationDOFViewportExtension::TickAmortizedRendering()
```

AST · строки 287–476

```
291 Если (bIsFrozen || !Settings.bIsEnabled)
293   Завершает вызов без значения
296 Объявляет — UWorld* World = GetWorld();
297 Если (!World)
299   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "TickAmortizedRendering: No world")
300   Завершает вызов без значения
305 Объявляет — const bool bSceneChanged = (SceneInvalidationCounter != LastSeenInvalidationCounter);
307 Записывает в LastSeenInvalidationCounter значение SceneInvalidationCounter
309 Если (bSceneChanged && ApertureSampler && ApertureSampler->IsInitialized())
311   Вызывает ApertureSampler->ResetAccumulation()
316 Объявляет — FIntPoint RenderResolution = CachedViewRect.Size();
318 Если (RenderResolution.X <= 0 || RenderResolution.Y <= 0)
320   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "TickAmortizedRendering: Invalid resolution %dx%d", RenderResolution.X, RenderResolution.Y)
321   Завершает вызов без значения
324 Объявляет — UCineCameraComponent* CineCam = GetPilotedCineCameraComponent();
327 Если (CineCam && CineCam->bConstrainAspectRatio)
329   Объявляет — const float CameraAspect = GetCameraFilmbackAspectRatio(CineCam);
330   Если (CameraAspect > 0.0f)
332     Записывает в RenderResolution.X значение FMath::RoundToInt(RenderResolution.Y * CameraAspect)
338 Объявляет — float OverscanFraction = 0.0f;
340 Если (CineCam)
342   Записывает в OverscanFraction значение CineCam->Overscan
344   Если (OverscanFraction > 0.0f)
346     Объявляет — const float OverscanScale = 1.0f + OverscanFraction;
347     Записывает в RenderResolution.X значение FMath::CeilToInt(RenderResolution.X * OverscanScale)
348     Записывает в RenderResolution.Y значение FMath::CeilToInt(RenderResolution.Y * OverscanScale)
353 Записывает в CachedOverscanFraction значение (CineCam && CineCam->bCropOverscan) ? OverscanFraction : 0.0f
357 Объявляет — bool bNeedsReinit = !ApertureSampler || !ApertureSampler->IsInitialized();
359 Если (ApertureSampler && CachedViewportResolution != RenderResolution)
361   Записывает в bNeedsReinit значение true
364 Если (CachedWorld.Get() != World)
366   Записывает в bNeedsReinit значение true
367   Записывает в bIsFrozen значение false
370 Если (bDOFSettingsNeedReinit)
372   Записывает в bNeedsReinit значение true
373   Записывает в bDOFSettingsNeedReinit значение false
378 Объявляет — AccumulationDOF::FApertureSamplerCameraState CameraState = BuildCameraStateFromViewport();
380 Если (!CameraState.bInitialized)
382   Завершает вызов без значения
385 Если (bNeedsReinit)
389   Объявляет — AccumulationDOF::FApertureSamplerConfig Config;
391   Записывает в Config.World значение World
392   Записывает в Config.Resolution значение RenderResolution
393   Записывает в Config.NumSamples значение Settings.NumApertureSamples
394   Записывает в Config.DOFSplatSize значение Settings.DOFSplatSize
395   Записывает в Config.SamplesPerFrame значение Settings.SamplesPerFrame
396   Записывает в Config.Mode значение AccumulationDOF::EApertureSamplerMode::Amortized
397   Записывает в Config.TemporalHistoryMode значение ETemporalHistoryMode::AllSamplesUpdate
400   Объявляет — const float MinScreenPercentage = static_cast<float>(CVarAccumulationDOFPreviewScreenPercentageMin.GetValueOnGameThread()) / 100.0f;
401   Объявляет — float ViewportScreenPercentage = 1.0f;
403   Если (FEditorViewportClient* EditorClient = LinkedViewportClient)
405     Записывает в ViewportScreenPercentage значение EditorClient->IsPreviewingScreenPercentage() ? EditorClient->GetPreviewScreenPercentage() / 100.0f : EditorClient->GetDefaultPrimaryResolutionFractionTarget()
410   Записывает в Config.ScreenPercentage значение FMath::Max(MinScreenPercentage, ViewportScreenPercentage)
413   Записывает в Config.OverscanFraction значение OverscanFraction
417   Если (UAccumulationDOFComponent* DOFComp = GetPilotedDOFComponent())
420     Если (Settings.bUseCameraSettings)
422       Записывает в Config.NumSamples значение DOFComp->NumSamples
423       Записывает в Config.DOFSplatSize значение DOFComp->DOFSplatSize
426     Записывает в Config.SamplingPattern значение DOFComp->SamplingPattern
427     Записывает в Config.AxialChromaticAberrationIntensity значение DOFComp->AxialChromaticAberrationIntensity
428     Записывает в Config.AxialChromaticAberrationNumBands значение DOFComp->AxialChromaticAberrationNumBands
429     Записывает в Config.bSpectralLateralChromaticAberration значение DOFComp->bSpectralLateralChromaticAberration
430     Записывает в Config.SphericalAberration значение DOFComp->SphericalAberration
431     Записывает в Config.ComaAberration значение DOFComp->ComaAberration
432     Записывает в Config.BokehTexture значение DOFComp->BokehTexture
433     Записывает в Config.bEnableBokehTexture значение DOFComp->bEnableBokehTexture
434     Записывает в Config.WeightChannel значение DOFComp->WeightChannel
435     Записывает в Config.TintStrength значение DOFComp->TintStrength
436     Записывает в Config.BokehEdgeSoftness значение DOFComp->BokehEdgeSoftness
437     Записывает в Config.bUseJitterAA значение DOFComp->bUseJitterAA
440   Записывает в Config.ViewModeIndex значение CachedViewMode
443   Если (FEditorViewportClient* EditorClient = LinkedViewportClient)
445     Записывает в Config.ExposureViewState значение EditorClient->ViewState.GetReference()
448   Если (!ApertureSampler)
450     Записывает в ApertureSampler значение NewObject<UApertureSampler>(GetTransientPackage())
452   Иначе
454     Вызывает ApertureSampler->Shutdown()
457   Если (!ApertureSampler->Initialize(Config, CameraState))
459     Завершает вызов без значения
462   Записывает в CachedViewportResolution значение RenderResolution
463   Записывает в CachedWorld значение World
465 Иначе
468   Вызывает ApertureSampler->UpdateCameraState(CameraState)
472 Если (!ApertureSampler->IsComplete())
474   Вызывает ApertureSampler->RenderAmortizedSamples()
```

<a id="sym-827096"></a>

## FAccumulationDOFViewportExtension::GetPilotedCineCameraActor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 478 · function

```
ACineCameraActor * FAccumulationDOFViewportExtension::GetPilotedCineCameraActor() const
```

AST · строки 478–497

```
480 Если (!LinkedViewportClient)
482   Возвращает nullptr
487 Объявляет — const FLevelViewportActorLock& CinematicLock = LinkedViewportClient->GetCinematicActorLock();
489 Если (CinematicLock.HasValidLockedActor())
491   Возвращает Cast<ACineCameraActor>(CinematicLock.GetLockedActor())
494 Объявляет — const FLevelViewportActorLock& ActorLock = LinkedViewportClient->GetActorLock();
496 Возвращает Cast<ACineCameraActor>(ActorLock.GetLockedActor())
```

<a id="sym-827097"></a>

## FAccumulationDOFViewportExtension::GetPilotedCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 499 · function

```
UCineCameraComponent * FAccumulationDOFViewportExtension::GetPilotedCineCameraComponent() const
```

AST · строки 499–507

```
501 Если (ACineCameraActor* CineActor = GetPilotedCineCameraActor())
503   Возвращает CineActor->GetCineCameraComponent()
506 Возвращает nullptr
```

<a id="sym-827098"></a>

## FAccumulationDOFViewportExtension::GetPilotedDOFComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 509 · function

```
UAccumulationDOFComponent * FAccumulationDOFViewportExtension::GetPilotedDOFComponent() const
```

AST · строки 509–517

```
511 Если (ACineCameraActor* CineActor = GetPilotedCineCameraActor())
513   Возвращает CineActor->FindComponentByClass<UAccumulationDOFComponent>()
516 Возвращает nullptr
```

<a id="sym-827099"></a>

## FAccumulationDOFViewportExtension::IsViewModeCompatible

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 519 · function

```
bool FAccumulationDOFViewportExtension::IsViewModeCompatible(const FSceneView & View) const
```

AST · строки 519–535

```
521 Объявляет — EViewModeIndex ViewMode = FindViewMode(View.Family->EngineShowFlags);
523 Выбор ветви — switch (ViewMode)
525   Ветка VMI_Lit
526   Ветка VMI_Lit_DetailLighting
527   Ветка VMI_LightingOnly
528   Ветка VMI_ReflectionOverride
530     Возвращает true
532   Ветка default
533     Возвращает false
```

<a id="sym-827100"></a>

## FAccumulationDOFViewportExtension::BuildCameraStateFromViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 537 · function

```
AccumulationDOF::FApertureSamplerCameraState FAccumulationDOFViewportExtension::BuildCameraStateFromViewport() const
```

AST · строки 537–558

```
539 Объявляет — AccumulationDOF::FApertureSamplerCameraState State;
541 Если (!LinkedViewportClient)
543   Возвращает State
547 Объявляет — ACineCameraActor* CineActor = GetPilotedCineCameraActor();
549 Если (CineActor)
551   Записывает в State.CineCameraComponent значение CineActor->GetCineCameraComponent()
552   Записывает в State.CameraLocation значение CineActor->GetCineCameraComponent()->GetComponentLocation()
553   Записывает в State.CameraRotation значение CineActor->GetCineCameraComponent()->GetComponentRotation()
554   Записывает в State.bInitialized значение true
557 Возвращает State
```

<a id="sym-827101"></a>

## FAccumulationDOFViewportExtension::GetWorld

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 560 · function

```
UWorld * FAccumulationDOFViewportExtension::GetWorld() const
```

AST · строки 560–568

```
562 Если (bIsInvalidated || !LinkedViewportClient)
564   Возвращает nullptr
567 Возвращает LinkedViewportClient->GetWorld()
```

<a id="sym-827102"></a>

## FAccumulationDOFViewportExtension::RestartAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 570 · function

```
void FAccumulationDOFViewportExtension::RestartAccumulation()
```

AST · строки 570–579

```
572 Записывает в bIsFrozen значение false
574 Если (ApertureSampler)
576   Вызывает ApertureSampler->Shutdown()
577   Записывает в ApertureSampler значение nullptr
```

<a id="sym-827103"></a>

## FAccumulationDOFViewportExtension::Unfreeze

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 581 · function

```
void FAccumulationDOFViewportExtension::Unfreeze()
```

AST · строки 581–587

```
583 Если (bIsFrozen)
585   Вызывает RestartAccumulation()
```

<a id="sym-827104"></a>

## FAccumulationDOFViewportExtension::CaptureOneshot

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 589 · function

```
void FAccumulationDOFViewportExtension::CaptureOneshot()
```

AST · строки 589–750

```
591 Объявляет — UWorld* World = GetWorld();
593 Если (!World)
595   Завершает вызов без значения
598 Объявляет — AccumulationDOF::FApertureSamplerCameraState CameraState = BuildCameraStateFromViewport();
600 Если (!CameraState.bInitialized)
602   Завершает вызов без значения
609 Если (!LinkedViewportClient || !LinkedViewportClient->Viewport)
611   Завершает вызов без значения
614 Объявляет — FIntPoint RenderResolution = LinkedViewportClient->Viewport->GetSizeXY();
616 Если (RenderResolution.X <= 0 || RenderResolution.Y <= 0)
618   Завершает вызов без значения
621 Объявляет — UCineCameraComponent* CineCam = GetPilotedCineCameraComponent();
624 Если (CineCam && CineCam->bConstrainAspectRatio)
626   Объявляет — const float CameraAspect = GetCameraFilmbackAspectRatio(CineCam);
627   Если (CameraAspect > 0.0f)
629     Записывает в RenderResolution.X значение FMath::RoundToInt(RenderResolution.Y * CameraAspect)
635 Объявляет — float OverscanFraction = 0.0f;
637 Если (CineCam)
639   Записывает в OverscanFraction значение CineCam->Overscan
640   Если (OverscanFraction > 0.0f)
642     Объявляет — const float OverscanScale = 1.0f + OverscanFraction;
643     Записывает в RenderResolution.X значение FMath::CeilToInt(RenderResolution.X * OverscanScale)
644     Записывает в RenderResolution.Y значение FMath::CeilToInt(RenderResolution.Y * OverscanScale)
650 Объявляет — AccumulationDOF::FApertureSamplerConfig Config;
652 Записывает в Config.World значение World
653 Записывает в Config.Resolution значение RenderResolution
654 Записывает в Config.NumSamples значение Settings.NumApertureSamples
655 Записывает в Config.DOFSplatSize значение Settings.DOFSplatSize
656 Записывает в Config.Mode значение AccumulationDOF::EApertureSamplerMode::OneShot
657 Записывает в Config.TemporalHistoryMode значение ETemporalHistoryMode::AllSamplesUpdate
658 Записывает в Config.OverscanFraction значение OverscanFraction
661 Объявляет — const float MinScreenPercentage = static_cast<float>(CVarAccumulationDOFPreviewScreenPercentageMin.GetValueOnGameThread()) / 100.0f;
662 Объявляет — float ViewportScreenPercentage = 1.0f;
664 Если (FEditorViewportClient* EditorClient = LinkedViewportClient)
666   Записывает в ViewportScreenPercentage значение EditorClient->IsPreviewingScreenPercentage() ? EditorClient->GetPreviewScreenPercentage() / 100.0f : EditorClient->GetDefaultPrimaryResolutionFractionTarget()
671 Записывает в Config.ScreenPercentage значение FMath::Max(MinScreenPercentage, ViewportScreenPercentage)
674 Если (UAccumulationDOFComponent* DOFComp = GetPilotedDOFComponent())
677   Если (Settings.bUseCameraSettings)
679     Записывает в Config.NumSamples значение DOFComp->NumSamples
680     Записывает в Config.DOFSplatSize значение DOFComp->DOFSplatSize
683   Записывает в Config.SamplingPattern значение DOFComp->SamplingPattern
684   Записывает в Config.AxialChromaticAberrationIntensity значение DOFComp->AxialChromaticAberrationIntensity
685   Записывает в Config.AxialChromaticAberrationNumBands значение DOFComp->AxialChromaticAberrationNumBands
686   Записывает в Config.bSpectralLateralChromaticAberration значение DOFComp->bSpectralLateralChromaticAberration
687   Записывает в Config.SphericalAberration значение DOFComp->SphericalAberration
688   Записывает в Config.ComaAberration значение DOFComp->ComaAberration
689   Записывает в Config.BokehTexture значение DOFComp->BokehTexture
690   Записывает в Config.bEnableBokehTexture значение DOFComp->bEnableBokehTexture
691   Записывает в Config.WeightChannel значение DOFComp->WeightChannel
692   Записывает в Config.TintStrength значение DOFComp->TintStrength
693   Записывает в Config.BokehEdgeSoftness значение DOFComp->BokehEdgeSoftness
696 Записывает в Config.ViewModeIndex значение CachedViewMode
699 Если (!ApertureSampler)
701   Записывает в ApertureSampler значение NewObject<UApertureSampler>(GetTransientPackage())
703 Иначе
705   Вызывает ApertureSampler->Shutdown()
708 Если (!ApertureSampler->Initialize(Config, CameraState))
710   Завершает вызов без значения
713 Объявляет — const bool bSuccess = ApertureSampler->RenderAllSamples();
715 Если (!bSuccess)
718   Завершает вызов без значения
722 Записывает в CachedViewportResolution значение RenderResolution
723 Записывает в CachedWorld значение World
724 Записывает в CachedOverscanFraction значение (CineCam && CineCam->bCropOverscan) ? OverscanFraction : 0.0f
727 Записывает в CachedPreviewTexture значение ApertureSampler->GetAccumulatedResult()
728 Записывает в CachedProgressFraction значение 1.0f
729 Записывает в bCachedIsComplete значение true
731 Если (UTextureRenderTarget2D* PreviewRT = CachedPreviewTexture.Get())
733   Если (FTextureRenderTargetResource* Resource = PreviewRT->GameThread_GetRenderTargetResource())
735     Записывает в CachedPreviewRHITexture_RenderThread значение Resource->GetRenderTargetTexture()
737   Иначе
739     Записывает в CachedPreviewRHITexture_RenderThread значение nullptr
742 Иначе
744   Записывает в CachedPreviewRHITexture_RenderThread значение nullptr
748 Записывает в bIsFrozen значение true
749 Записывает в FrozenCameraParams значение CaptureCameraParams()
```

<a id="sym-827105"></a>

## FAccumulationDOFViewportExtension::InvalidateViewportClient

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 752 · function

```
void FAccumulationDOFViewportExtension::InvalidateViewportClient()
```

AST · строки 752–777

```
755 Записывает в bIsInvalidated значение true
758 Если (GEngine)
760   Вызывает GEngine->OnActorMoved().Remove(OnActorMovedHandle)
761   Вызывает GEngine->OnLevelActorAdded().Remove(OnLevelActorAddedHandle)
762   Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
763   Вызывает GEngine->OnComponentTransformChanged().Remove(OnComponentTransformChangedHandle)
766 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
770 Вызывает OnActorMovedHandle.Reset()
771 Вызывает OnLevelActorAddedHandle.Reset()
772 Вызывает OnLevelActorDeletedHandle.Reset()
773 Вызывает OnComponentTransformChangedHandle.Reset()
774 Вызывает OnObjectPropertyChangedHandle.Reset()
776 Записывает в LinkedViewportClient значение nullptr
```

<a id="sym-827106"></a>

## FAccumulationDOFViewportExtension::GetProgressFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 779 · function

```
float FAccumulationDOFViewportExtension::GetProgressFraction() const
```

AST · строки 779–787

```
781 Если (ApertureSampler)
783   Возвращает ApertureSampler->GetProgress().GetProgressFraction()
786 Возвращает 0.0f
```

<a id="sym-827107"></a>

## FAccumulationDOFViewportExtension::IsComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 789 · function

```
bool FAccumulationDOFViewportExtension::IsComplete() const
```

AST · строки 789–792

```
791 Возвращает ApertureSampler && ApertureSampler->IsComplete()
```

<a id="sym-827108"></a>

## FAccumulationDOFViewportExtension::ProcessAtMotionBlurPass_RenderThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 794 · function

```
FScreenPassTexture FAccumulationDOFViewportExtension::ProcessAtMotionBlurPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 794–862

```
799 Объявляет — const FScreenPassTexture SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, InOutInputs.GetInput(EPostProcessMaterialInput::SceneColor));
801 Если (!SceneColor.IsValid())
803   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
806 Объявляет — FScreenPassRenderTarget Output = InOutInputs.OverrideOutput;
808 Если (!Output.IsValid())
810   Записывает в Output значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, SceneColor, View.GetOverwriteLoadAction(), TEXT("AccumulationDOFOutput"))
815 Если (!CachedPreviewRHITexture_RenderThread)
817   Вызывает AddCopyTexturePass(GraphBuilder, SceneColor.Texture, Output.Texture)
818   Возвращает MoveTemp(Output)
822 Объявляет — FRDGTextureRef AccumulatedRDG = GraphBuilder.RegisterExternalTexture( CreateRenderTarget( CachedPreviewRHITexture_RenderThread, TEXT("AccumulatedDOF")) );
830 Объявляет — const float Progress = CachedProgressFraction;
831 Объявляет — const bool bDrawProgressBar = !bCachedIsComplete;
834 Объявляет — FIntRect InjectionViewRect = SceneColor.ViewRect;
836 Объявляет — const bool bDrawPreviewLabel = CVarAccumulationDOFShowPreviewLabel.GetValueOnRenderThread() > 0;
842 Объявляет — const FLensDistortionLUT& LensDistortionLUT = LensDistortion::GetLUTUnsafe(View);
843 Объявляет — const FLensDistortionLUT* const LUTToApplyInShader = (LensDistortion::GetPassLocationUnsafe(View) == LensDistortion::EPassLocation::TSR) ? &LensDistortionLUT : nullptr;
848 Вызывает AccumulationDOF::InjectToSceneColor( GraphBuilder, AccumulatedRDG, Output.Texture, InjectionViewRect, Progress, bDrawProgressBar, CachedOverscanFraction, bDrawPreviewLabel, bCachedIsFrozen, /*bApplyAspectFit=*/true, LUTToApplyInShader)
861 Возвращает MoveTemp(Output)
```

<a id="sym-827109"></a>

## FAccumulationDOFViewportExtension::CaptureCameraParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 864 · function

```
FCameraParamsSnapshot FAccumulationDOFViewportExtension::CaptureCameraParams() const
```

AST · строки 864–882

```
866 Объявляет — FCameraParamsSnapshot Params;
868 Если (ACineCameraActor* CineActor = GetPilotedCineCameraActor())
871   Если (UCineCameraComponent* CineCam = CineActor->GetCineCameraComponent())
873     Записывает в Params.Location значение CineCam->GetComponentLocation()
874     Записывает в Params.Rotation значение CineCam->GetComponentRotation()
875     Записывает в Params.FocusDistance значение CineCam->FocusSettings.ManualFocusDistance
876     Записывает в Params.Aperture значение CineCam->CurrentAperture
877     Записывает в Params.FocalLength значение CineCam->CurrentFocalLength
881 Возвращает Params
```

<a id="sym-827110"></a>

## FAccumulationDOFViewportExtension::CheckFrozenCameraStateChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 884 · function

```
void FAccumulationDOFViewportExtension::CheckFrozenCameraStateChanged()
```

AST · строки 884–890

```
886 Если (bIsFrozen && !CaptureCameraParams().Equals(FrozenCameraParams))
888   Вызывает Unfreeze()
```

<a id="sym-827111"></a>

## FAccumulationDOFViewportExtension::IsActorRelevantToOurWorld

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 892 · function

```
bool FAccumulationDOFViewportExtension::IsActorRelevantToOurWorld(AActor * Actor) const
```

AST · строки 892–902

```
894 Если (!Actor)
896   Возвращает false
899 Объявляет — UWorld* OurWorld = GetWorld();
901 Возвращает OurWorld && (Actor->GetWorld() == OurWorld)
```

<a id="sym-827112"></a>

## FAccumulationDOFViewportExtension::OnSceneActorMoved

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 904 · function

```
void FAccumulationDOFViewportExtension::OnSceneActorMoved(AActor * Actor)
```

AST · строки 904–915

```
906 Если (bIsInvalidated)
908   Завершает вызов без значения
911 Если (IsActorRelevantToOurWorld(Actor) && !Actor->IsHiddenEd())
913   Вызывает IncrementInvalidationCounter()
```

<a id="sym-827113"></a>

## FAccumulationDOFViewportExtension::OnSceneLevelActorAdded

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 917 · function

```
void FAccumulationDOFViewportExtension::OnSceneLevelActorAdded(AActor * Actor)
```

AST · строки 917–928

```
919 Если (bIsInvalidated)
921   Завершает вызов без значения
924 Если (IsActorRelevantToOurWorld(Actor) && !Actor->IsHiddenEd())
926   Вызывает IncrementInvalidationCounter()
```

<a id="sym-827114"></a>

## FAccumulationDOFViewportExtension::OnSceneLevelActorDeleted

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 930 · function

```
void FAccumulationDOFViewportExtension::OnSceneLevelActorDeleted(AActor * Actor)
```

AST · строки 930–941

```
932 Если (bIsInvalidated)
934   Завершает вызов без значения
937 Если (IsActorRelevantToOurWorld(Actor) && !Actor->IsHiddenEd())
939   Вызывает IncrementInvalidationCounter()
```

<a id="sym-827115"></a>

## FAccumulationDOFViewportExtension::OnSceneComponentTransformChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 943 · function

```
void FAccumulationDOFViewportExtension::OnSceneComponentTransformChanged(USceneComponent * Component,ETeleportType Teleport)
```

AST · строки 943–960

```
946 Если (bIsInvalidated)
948   Завершает вызов без значения
951 Если (Component)
953   Объявляет — AActor* Owner = Component->GetOwner();
955   Если (IsActorRelevantToOurWorld(Owner) && !Owner->IsHiddenEd())
957     Вызывает IncrementInvalidationCounter()
```

<a id="sym-827116"></a>

## FAccumulationDOFViewportExtension::OnSceneObjectPropertyChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 962 · function

```
void FAccumulationDOFViewportExtension::OnSceneObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & Event)
```

AST · строки 962–998

```
967 Если (bIsInvalidated)
969   Завершает вызов без значения
972 Объявляет — AActor* Actor = Cast<AActor>(Object);
974 Если (!Actor)
976   Объявляет — UActorComponent* Component = Cast<UActorComponent>(Object);
977   Если (Component)
979     Записывает в Actor значение Component->GetOwner()
983 Если (!Actor || !IsActorRelevantToOurWorld(Actor))
985   Завершает вызов без значения
989 Объявляет — const FName PropertyName = Event.GetMemberPropertyName();
990 Объявляет — const bool bIsVisibilityChange = (PropertyName == GET_MEMBER_NAME_CHECKED(AActor, bHiddenEdLevel) || PropertyName == GET_MEMBER_NAME_CHECKED(AActor, bHiddenEd) || PropertyName == GET_MEMBER_NAME_CHECKED(AActor, bHiddenEdLayer));
994 Если (bIsVisibilityChange || !Actor->IsHiddenEd())
996   Вызывает IncrementInvalidationCounter()
```

<a id="sym-827117"></a>

## FAccumulationDOFViewportExtension::IncrementInvalidationCounter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.cpp, строка 1000 · function

```
void FAccumulationDOFViewportExtension::IncrementInvalidationCounter()
```

AST · строки 1000–1004

```
1002 Операция — SceneInvalidationCounter++
1003 Записывает в bDOFSettingsNeedReinit значение true
```

<a id="sym-827118"></a>

## FCameraParamsSnapshot::Equals

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 34 · function

```
bool FCameraParamsSnapshot::Equals(const FCameraParamsSnapshot & Other,float Tolerance=0.01f) const
```

AST · строки 34–41

```
36 Возвращает Location.Equals(Other.Location, Tolerance) && Rotation.Equals(Other.Rotation, Tolerance) && FMath::IsNearlyEqual(FocusDistance, Other.FocusDistance, Tolerance) && FMath::IsNearlyEqual(Aperture, Other.Aperture, 0.001f) && FMath::IsNearlyEqual(FocalLength, Other.FocalLength, Tolerance)
```

<a id="sym-827119"></a>

## FAccumulationDOFViewportExtension::FAccumulationDOFViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 53 · prototype

```
FAccumulationDOFViewportExtension::FAccumulationDOFViewportExtension(const FAutoRegister & AutoRegister,FLevelEditorViewportClient * AssociatedViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827088)

<a id="sym-827120"></a>

## FAccumulationDOFViewportExtension::~FAccumulationDOFViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 54 · prototype

```
FAccumulationDOFViewportExtension::~FAccumulationDOFViewportExtension()
```

[Разбор связанной реализации](symbols-0828.md#sym-827089)

<a id="sym-827121"></a>

## FAccumulationDOFViewportExtension::GetPriority

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 58 · function

```
int32 FAccumulationDOFViewportExtension::GetPriority() const
```

AST · строки 58–61

```
60 Возвращает -5
```

<a id="sym-827122"></a>

## FAccumulationDOFViewportExtension::SetupView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 63 · prototype

```
void FAccumulationDOFViewportExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0828.md#sym-827092)

<a id="sym-827123"></a>

## FAccumulationDOFViewportExtension::BeginRenderViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 64 · prototype

```
void FAccumulationDOFViewportExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0828.md#sym-827093)

<a id="sym-827124"></a>

## FAccumulationDOFViewportExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 65 · prototype

```
bool FAccumulationDOFViewportExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827091)

<a id="sym-827125"></a>

## FAccumulationDOFViewportExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 67 · prototype

```
void FAccumulationDOFViewportExtension::SubscribeToPostProcessingPass(EPostProcessingPass Pass,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0828.md#sym-827094)

<a id="sym-827126"></a>

## FAccumulationDOFViewportExtension::AddReferencedObjects

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 77 · prototype

```
void FAccumulationDOFViewportExtension::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0828.md#sym-827090)

<a id="sym-827127"></a>

## FAccumulationDOFViewportExtension::GetReferencerName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 79 · function

```
FString FAccumulationDOFViewportExtension::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAccumulationDOFViewportExtension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("FAccumulationDOFViewportExtension")
```

<a id="sym-827128"></a>

## FAccumulationDOFViewportExtension::GetAssociatedViewportClient

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 87 · function

```
FViewportClient * FAccumulationDOFViewportExtension::GetAssociatedViewportClient() const
```

AST · строки 87–90

```
89 Возвращает LinkedViewportClient
```

<a id="sym-827129"></a>

## FAccumulationDOFViewportExtension::InvalidateViewportClient

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 93 · prototype

```
void FAccumulationDOFViewportExtension::InvalidateViewportClient()
```

[Разбор связанной реализации](symbols-0828.md#sym-827105)

Комментарий исходника

```
Invalidate the viewport client pointer (call before removing from manager)
```

<a id="sym-827130"></a>

## FAccumulationDOFViewportExtension::GetSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 96 · function

```
FAccumulationDOFViewportSettings & FAccumulationDOFViewportExtension::GetSettings()
```

Границы Ctags · строки 96–99

```
98 Возвращает Settings
```

<a id="sym-827131"></a>

## FAccumulationDOFViewportExtension::GetSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 102 · function

```
const FAccumulationDOFViewportSettings & FAccumulationDOFViewportExtension::GetSettings() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Settings
```

<a id="sym-827132"></a>

## FAccumulationDOFViewportExtension::RestartAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 108 · prototype

```
void FAccumulationDOFViewportExtension::RestartAccumulation()
```

[Разбор связанной реализации](symbols-0828.md#sym-827102)

Комментарий исходника

```
Force restart of accumulation
```

<a id="sym-827133"></a>

## FAccumulationDOFViewportExtension::CaptureOneshot

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 111 · prototype

```
void FAccumulationDOFViewportExtension::CaptureOneshot()
```

[Разбор связанной реализации](symbols-0828.md#sym-827104)

Комментарий исходника

```
Perform blocking oneshot capture of all samples
```

<a id="sym-827134"></a>

## FAccumulationDOFViewportExtension::GetProgressFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 114 · prototype

```
float FAccumulationDOFViewportExtension::GetProgressFraction() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827106)

Комментарий исходника

```
Get progress fraction (0-1)
```

<a id="sym-827135"></a>

## FAccumulationDOFViewportExtension::IsComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 117 · prototype

```
bool FAccumulationDOFViewportExtension::IsComplete() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827107)

Комментарий исходника

```
Check if accumulation is complete
```

<a id="sym-827136"></a>

## FAccumulationDOFViewportExtension::IsFrozen

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 120 · function

```
bool FAccumulationDOFViewportExtension::IsFrozen() const
```

AST · строки 120–120

```
120 Возвращает bIsFrozen
```

<a id="sym-827137"></a>

## FAccumulationDOFViewportExtension::Unfreeze

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 123 · prototype

```
void FAccumulationDOFViewportExtension::Unfreeze()
```

[Разбор связанной реализации](symbols-0828.md#sym-827103)

Комментарий исходника

```
Unfreeze and restart accumulation
```

<a id="sym-827138"></a>

## FAccumulationDOFViewportExtension::TickAmortizedRendering

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 128 · prototype

```
void FAccumulationDOFViewportExtension::TickAmortizedRendering()
```

[Разбор связанной реализации](symbols-0828.md#sym-827095)

Комментарий исходника

```
Tick amortized rendering (called once per frame)
```

<a id="sym-827139"></a>

## FAccumulationDOFViewportExtension::GetPilotedCineCameraActor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 131 · prototype

```
ACineCameraActor * FAccumulationDOFViewportExtension::GetPilotedCineCameraActor() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827096)

Комментарий исходника

```
Get the CineCameraActor being piloted
```

<a id="sym-827140"></a>

## FAccumulationDOFViewportExtension::GetPilotedCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 134 · prototype

```
UCineCameraComponent * FAccumulationDOFViewportExtension::GetPilotedCineCameraComponent() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827097)

Комментарий исходника

```
Get CineCameraComponent from piloted camera
```

<a id="sym-827141"></a>

## FAccumulationDOFViewportExtension::GetPilotedDOFComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 137 · prototype

```
UAccumulationDOFComponent * FAccumulationDOFViewportExtension::GetPilotedDOFComponent() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827098)

Комментарий исходника

```
Get AccumulationDOFComponent from piloted camera
```

<a id="sym-827142"></a>

## FAccumulationDOFViewportExtension::IsViewModeCompatible

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 140 · prototype

```
bool FAccumulationDOFViewportExtension::IsViewModeCompatible(const FSceneView & View) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827099)

Комментарий исходника

```
Check if current view mode is compatible with DOF rendering
```

<a id="sym-827143"></a>

## FAccumulationDOFViewportExtension::BuildCameraStateFromViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 143 · prototype

```
AccumulationDOF::FApertureSamplerCameraState FAccumulationDOFViewportExtension::BuildCameraStateFromViewport() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827100)

Комментарий исходника

```
Build camera state from viewport. Only valid when piloting a CineCameraActor.
```

<a id="sym-827144"></a>

## FAccumulationDOFViewportExtension::GetWorld

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 146 · prototype

```
UWorld * FAccumulationDOFViewportExtension::GetWorld() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827101)

Комментарий исходника

```
Get world from viewport
```

<a id="sym-827145"></a>

## FAccumulationDOFViewportExtension::ProcessAtMotionBlurPass_RenderThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 149 · prototype

```
FScreenPassTexture FAccumulationDOFViewportExtension::ProcessAtMotionBlurPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0828.md#sym-827108)

Комментарий исходника

```
Inject callback for post-processing
```

<a id="sym-827146"></a>

## FAccumulationDOFViewportExtension::OnSceneActorMoved

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 155 · prototype

```
void FAccumulationDOFViewportExtension::OnSceneActorMoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827112)

Комментарий исходника

```
Callback when an actor is moved
```

<a id="sym-827147"></a>

## FAccumulationDOFViewportExtension::OnSceneLevelActorAdded

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 158 · prototype

```
void FAccumulationDOFViewportExtension::OnSceneLevelActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827113)

Комментарий исходника

```
Callback when a level actor is added
```

<a id="sym-827148"></a>

## FAccumulationDOFViewportExtension::OnSceneLevelActorDeleted

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 161 · prototype

```
void FAccumulationDOFViewportExtension::OnSceneLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827114)

Комментарий исходника

```
Callback when a level actor is deleted
```

<a id="sym-827149"></a>

## FAccumulationDOFViewportExtension::OnSceneComponentTransformChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 164 · prototype

```
void FAccumulationDOFViewportExtension::OnSceneComponentTransformChanged(USceneComponent * Component,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0828.md#sym-827115)

Комментарий исходника

```
Callback when a component transform changes
```

<a id="sym-827150"></a>

## FAccumulationDOFViewportExtension::OnSceneObjectPropertyChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 167 · prototype

```
void FAccumulationDOFViewportExtension::OnSceneObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0828.md#sym-827116)

Комментарий исходника

```
Callback when an object property changes
```

<a id="sym-827151"></a>

## FAccumulationDOFViewportExtension::IncrementInvalidationCounter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 170 · prototype

```
void FAccumulationDOFViewportExtension::IncrementInvalidationCounter()
```

[Разбор связанной реализации](symbols-0828.md#sym-827117)

Комментарий исходника

```
Increment the scene invalidation counter
```

<a id="sym-827152"></a>

## FAccumulationDOFViewportExtension::IsActorRelevantToOurWorld

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 173 · prototype

```
bool FAccumulationDOFViewportExtension::IsActorRelevantToOurWorld(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827111)

Комментарий исходника

```
Check if an actor is relevant to our world
```

<a id="sym-827153"></a>

## FAccumulationDOFViewportExtension::CheckFrozenCameraStateChanged

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 176 · prototype

```
void FAccumulationDOFViewportExtension::CheckFrozenCameraStateChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827110)

Комментарий исходника

```
Check if camera state changed while frozen, unfreeze if so
```

<a id="sym-827154"></a>

## FAccumulationDOFViewportExtension::CaptureCameraParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportExtension.h, строка 179 · prototype

```
FCameraParamsSnapshot FAccumulationDOFViewportExtension::CaptureCameraParams() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827109)

Комментарий исходника

```
Capture current camera parameters for change detection
```

<a id="sym-827155"></a>

## FAccumulationDOFViewportManager::~FAccumulationDOFViewportManager

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 12 · function

```
FAccumulationDOFViewportManager::~FAccumulationDOFViewportManager()
```

AST · строки 12–23

```
14 Перебор — for (TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Extension : ViewportExtensions)
16   Если (Extension.IsValid())
18     Вызывает Extension->InvalidateViewportClient()
22 Вызывает ViewportExtensions.Empty()
```

<a id="sym-827156"></a>

## FAccumulationDOFViewportManager::FindOrAddViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 25 · function

```
FAccumulationDOFViewportSettings & FAccumulationDOFViewportManager::FindOrAddViewportSettings(FLevelEditorViewportClient * InViewportClient)
```

Границы Ctags · строки 25–48

```
29 Объявляет — TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
35 Если (Found)
37   Возвращает (*Found)->GetSettings()
42 Объявляет — TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe> NewExtension = FSceneViewExtensions::NewExtension<FAccumulationDOFViewportExtension>(InViewportClient);
45 Вызывает ViewportExtensions.Add(NewExtension)
47 Возвращает NewExtension->GetSettings()
```

<a id="sym-827157"></a>

## FAccumulationDOFViewportManager::FindOrAddViewportSettings::__anon045c55680102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 31 · function

```
FAccumulationDOFViewportManager::FindOrAddViewportSettings::__anon045c55680102(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [InViewportClient]
32 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827158"></a>

## FAccumulationDOFViewportManager::GetViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 50 · function

```
const FAccumulationDOFViewportSettings * FAccumulationDOFViewportManager::GetViewportSettings(const FViewportClient * InViewportClient) const
```

AST · строки 50–64

```
52 Объявляет — const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
58 Если (Found)
60   Возвращает &(*Found)->GetSettings()
63 Возвращает nullptr
```

<a id="sym-827159"></a>

## FAccumulationDOFViewportManager::GetViewportSettings::__anon045c55680202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 54 · function

```
FAccumulationDOFViewportManager::GetViewportSettings::__anon045c55680202(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [InViewportClient]
55 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827160"></a>

## FAccumulationDOFViewportManager::RemoveViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 66 · function

```
bool FAccumulationDOFViewportManager::RemoveViewportSettings(const FViewportClient * InViewportClient)
```

AST · строки 66–83

```
68 Объявляет — int32 Index = ViewportExtensions.IndexOfByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
74 Если (Index != INDEX_NONE)
76   Вызывает ViewportExtensions[Index]->InvalidateViewportClient()
77   Вызывает ViewportExtensions.RemoveAtSwap(Index)
79   Возвращает true
82 Возвращает false
```

<a id="sym-827161"></a>

## FAccumulationDOFViewportManager::RemoveViewportSettings::__anon045c55680302

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 70 · function

```
FAccumulationDOFViewportManager::RemoveViewportSettings::__anon045c55680302(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [InViewportClient]
71 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827162"></a>

## FAccumulationDOFViewportManager::IsTrackingViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 85 · function

```
bool FAccumulationDOFViewportManager::IsTrackingViewport(const FViewportClient * InViewportClient) const
```

AST · строки 85–92

```
87 Возвращает ViewportExtensions.ContainsByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); })
```

<a id="sym-827163"></a>

## FAccumulationDOFViewportManager::IsTrackingViewport::__anon045c55680402

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 89 · function

```
FAccumulationDOFViewportManager::IsTrackingViewport::__anon045c55680402(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [InViewportClient]
90 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827164"></a>

## FAccumulationDOFViewportManager::RestartAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 94 · function

```
void FAccumulationDOFViewportManager::RestartAccumulation(FViewportClient * InViewportClient)
```

AST · строки 94–106

```
96 Объявляет — TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
102 Если (Found && Found->IsValid())
104   Вызывает (*Found)->RestartAccumulation()
```

<a id="sym-827165"></a>

## FAccumulationDOFViewportManager::RestartAccumulation::__anon045c55680502

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 98 · function

```
FAccumulationDOFViewportManager::RestartAccumulation::__anon045c55680502(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [InViewportClient]
99 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827166"></a>

## FAccumulationDOFViewportManager::CaptureOneshot

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 108 · function

```
void FAccumulationDOFViewportManager::CaptureOneshot(FViewportClient * InViewportClient)
```

AST · строки 108–120

```
110 Объявляет — TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
116 Если (Found && Found->IsValid())
118   Вызывает (*Found)->CaptureOneshot()
```

<a id="sym-827167"></a>

## FAccumulationDOFViewportManager::CaptureOneshot::__anon045c55680602

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 112 · function

```
FAccumulationDOFViewportManager::CaptureOneshot::__anon045c55680602(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [InViewportClient]
113 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827168"></a>

## FAccumulationDOFViewportManager::Unfreeze

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 122 · function

```
void FAccumulationDOFViewportManager::Unfreeze(FViewportClient * InViewportClient)
```

AST · строки 122–134

```
124 Объявляет — TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
130 Если (Found && Found->IsValid())
132   Вызывает (*Found)->Unfreeze()
```

<a id="sym-827169"></a>

## FAccumulationDOFViewportManager::Unfreeze::__anon045c55680702

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 126 · function

```
FAccumulationDOFViewportManager::Unfreeze::__anon045c55680702(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [InViewportClient]
127 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827170"></a>

## FAccumulationDOFViewportManager::GetViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 136 · function

```
TSharedPtr<FAccumulationDOFViewportExtension> FAccumulationDOFViewportManager::GetViewportExtension(const FViewportClient * InViewportClient) const
```

AST · строки 136–145

```
138 Объявляет — const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>* Found = ViewportExtensions.FindByPredicate( [InViewportClient](const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other) { return Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient(); });
144 Возвращает Found ? *Found : nullptr
```

<a id="sym-827171"></a>

## FAccumulationDOFViewportManager::GetViewportExtension::__anon045c55680802

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 140 · function

```
FAccumulationDOFViewportManager::GetViewportExtension::__anon045c55680802(const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [InViewportClient]
141 Возвращает Other.IsValid() && InViewportClient == Other->GetAssociatedViewportClient()
```

<a id="sym-827172"></a>

## FAccumulationDOFViewportManager::RemoveInvalidViewports

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 147 · function

```
void FAccumulationDOFViewportManager::RemoveInvalidViewports(const TArray<FLevelEditorViewportClient * > & ValidViewports)
```

AST · строки 147–173

```
149 Цикл — for (int32 SveIdx = ViewportExtensions.Num() - 1; SveIdx >= 0; --SveIdx)
151   Объявляет — const TSharedPtr<FAccumulationDOFViewportExtension, ESPMode::ThreadSafe>& Extension = ViewportExtensions[SveIdx];
153   Если (!Extension.IsValid())
155     Вызывает ViewportExtensions.RemoveAtSwap(SveIdx)
156     Переходит к следующей итерации — continue;
159   Объявляет — const FViewportClient* ExtensionViewport = Extension->GetAssociatedViewportClient();
161   Объявляет — const bool bIsValid = ValidViewports.ContainsByPredicate( [ExtensionViewport](const FLevelEditorViewportClient* Other) { return Other == ExtensionViewport; });
167   Если (!bIsValid)
169     Вызывает Extension->InvalidateViewportClient()
170     Вызывает ViewportExtensions.RemoveAtSwap(SveIdx)
```

<a id="sym-827173"></a>

## FAccumulationDOFViewportManager::RemoveInvalidViewports::__anon045c55680902

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.cpp, строка 163 · function

```
FAccumulationDOFViewportManager::RemoveInvalidViewports::__anon045c55680902(const FLevelEditorViewportClient* Other)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [ExtensionViewport]
164 Возвращает Other == ExtensionViewport
```

<a id="sym-827174"></a>

## FAccumulationDOFViewportManager::FAccumulationDOFViewportManager

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 22 · prototype

```
FAccumulationDOFViewportManager::FAccumulationDOFViewportManager()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-827175"></a>

## FAccumulationDOFViewportManager::~FAccumulationDOFViewportManager

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 23 · prototype

```
FAccumulationDOFViewportManager::~FAccumulationDOFViewportManager()
```

[Разбор связанной реализации](symbols-0828.md#sym-827155)

<a id="sym-827176"></a>

## FAccumulationDOFViewportManager::FindOrAddViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 29 · prototype

```
FAccumulationDOFViewportSettings & FAccumulationDOFViewportManager::FindOrAddViewportSettings(FLevelEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827156)

Комментарий исходника

```
Find or create configuration for a viewport.
Creates a scene view extension if one doesn't exist.
```

<a id="sym-827177"></a>

## FAccumulationDOFViewportManager::GetViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 32 · prototype

```
const FAccumulationDOFViewportSettings * FAccumulationDOFViewportManager::GetViewportSettings(const FViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827158)

Комментарий исходника

```
Get settings for a viewport if it's tracked
```

<a id="sym-827178"></a>

## FAccumulationDOFViewportManager::RemoveViewportSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 35 · prototype

```
bool FAccumulationDOFViewportManager::RemoveViewportSettings(const FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827160)

Комментарий исходника

```
Remove viewport tracking and cleanup
```

<a id="sym-827179"></a>

## FAccumulationDOFViewportManager::RemoveInvalidViewports

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 38 · prototype

```
void FAccumulationDOFViewportManager::RemoveInvalidViewports(const TArray<FLevelEditorViewportClient * > & ValidViewports)
```

[Разбор связанной реализации](symbols-0828.md#sym-827172)

Комментарий исходника

```
Remove all extensions for viewports not in the valid list
```

<a id="sym-827180"></a>

## FAccumulationDOFViewportManager::IsTrackingViewport

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 41 · prototype

```
bool FAccumulationDOFViewportManager::IsTrackingViewport(const FViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827162)

Комментарий исходника

```
Check if viewport is being tracked
```

<a id="sym-827181"></a>

## FAccumulationDOFViewportManager::RestartAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 44 · prototype

```
void FAccumulationDOFViewportManager::RestartAccumulation(FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827164)

Комментарий исходника

```
Force a viewport to restart its accumulation
```

<a id="sym-827182"></a>

## FAccumulationDOFViewportManager::CaptureOneshot

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 47 · prototype

```
void FAccumulationDOFViewportManager::CaptureOneshot(FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827166)

Комментарий исходника

```
Perform blocking oneshot capture for a viewport
```

<a id="sym-827183"></a>

## FAccumulationDOFViewportManager::Unfreeze

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 50 · prototype

```
void FAccumulationDOFViewportManager::Unfreeze(FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827168)

Комментарий исходника

```
Unfreeze a viewport (clears frozen state and restarts accumulation)
```

<a id="sym-827184"></a>

## FAccumulationDOFViewportManager::GetViewportExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportManager.h, строка 53 · prototype

```
TSharedPtr<FAccumulationDOFViewportExtension> FAccumulationDOFViewportManager::GetViewportExtension(const FViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827170)

Комментарий исходника

```
Get the extension for a viewport if it exists
```

<a id="sym-827185"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/Private/AccumulationDOFViewportSettings.h, строка 29 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAccumulationDOFSettingsChanged,const FAccumulationDOFViewportSettings &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAccumulationDOFSettingsChanged,const FAccumulationDOFViewportSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-827186"></a>

## FActorModifierAnchorAlignment::LocalBoundsOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/ActorModifierTypes.cpp, строка 5 · function

```
FVector FActorModifierAnchorAlignment::LocalBoundsOffset(const FBox & InBounds,const bool bInInverted) const
```

AST · строки 5–37

```
7 Объявляет — const FVector Extent = InBounds.GetExtent();
9 Объявляет — FVector BoundsOffset = FVector::ZeroVector;
11 Объявляет — auto HorizontalAlign = [bInInverted, Extent]() -> double { return bInInverted ? Extent.Y : -Extent.Y; };
12 Объявляет — auto VerticalAlign = [bInInverted, Extent]() -> double { return bInInverted ? Extent.Z : -Extent.Z; };
13 Объявляет — auto DepthAlign = [bInInverted, Extent]() -> double { return bInInverted ? Extent.X : -Extent.X; };
15 Выбор ветви — switch (Horizontal)
17   Ветка EActorModifierHorizontalAlignment::Left
17     Записывает в BoundsOffset.Y значение HorizontalAlign()
17     Выходит из ближайшего цикла или switch — break;
18   Ветка EActorModifierHorizontalAlignment::Center
18     Выходит из ближайшего цикла или switch — break;
19   Ветка EActorModifierHorizontalAlignment::Right
19     Записывает в BoundsOffset.Y значение -HorizontalAlign()
19     Выходит из ближайшего цикла или switch — break;
22 Выбор ветви — switch (Vertical)
24   Ветка EActorModifierVerticalAlignment::Top
24     Записывает в BoundsOffset.Z значение VerticalAlign()
24     Выходит из ближайшего цикла или switch — break;
25   Ветка EActorModifierVerticalAlignment::Center
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EActorModifierVerticalAlignment::Bottom
26     Записывает в BoundsOffset.Z значение -VerticalAlign()
26     Выходит из ближайшего цикла или switch — break;
29 Выбор ветви — switch (Depth)
31   Ветка EActorModifierDepthAlignment::Front
31     Записывает в BoundsOffset.X значение DepthAlign()
31     Выходит из ближайшего цикла или switch — break;
32   Ветка EActorModifierDepthAlignment::Center
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EActorModifierDepthAlignment::Back
33     Записывает в BoundsOffset.X значение -DepthAlign()
33     Выходит из ближайшего цикла или switch — break;
36 Возвращает BoundsOffset
```

<a id="sym-827187"></a>

## FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/ActorModifierTypes.cpp, строка 11 · function

```
double FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90102()
```

Лямбда AST · строки 11–11

```
11 Захват лямбды — [bInInverted, Extent]
11 Возвращает bInInverted ? Extent.Y : -Extent.Y
```

<a id="sym-827188"></a>

## FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/ActorModifierTypes.cpp, строка 12 · function

```
double FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90202()
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — [bInInverted, Extent]
12 Возвращает bInInverted ? Extent.Z : -Extent.Z
```

<a id="sym-827189"></a>

## FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90302

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/ActorModifierTypes.cpp, строка 13 · function

```
double FActorModifierAnchorAlignment::LocalBoundsOffset::__anonb87a35f90302()
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [bInInverted, Extent]
13 Возвращает bInInverted ? Extent.X : -Extent.X
```

<a id="sym-827190"></a>

## FActorModifierRenderStateUpdateExtension::FActorModifierRenderStateUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 12 · function

```
FActorModifierRenderStateUpdateExtension::FActorModifierRenderStateUpdateExtension(TNotNull<IActorModifierRenderStateUpdateHandler * > InExtensionHandler)
```

AST · строки 12–16

```
13 Инициализирует — : ExtensionHandlerWeak(InExtensionHandler) , RelevantReasons(InExtensionHandler->GetRenderStateDirtyEventTypes())
15 Пустое тело функции.
```

<a id="sym-827191"></a>

## FActorModifierRenderStateUpdateExtension::TrackActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 18 · function

```
void FActorModifierRenderStateUpdateExtension::TrackActorVisibility(AActor * InActor)
```

AST · строки 18–31

```
20 Если (!InActor)
22   Завершает вызов без значения
25 Если (IsActorVisibilityTracked(InActor))
27   Завершает вызов без значения
30 Вызывает TrackedActorsVisibility.Add(InActor, UE::ActorModifier::ActorUtils::IsActorVisible(InActor))
```

<a id="sym-827192"></a>

## FActorModifierRenderStateUpdateExtension::UntrackActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 33 · function

```
void FActorModifierRenderStateUpdateExtension::UntrackActorVisibility(AActor * InActor)
```

AST · строки 33–41

```
35 Если (!InActor)
37   Завершает вызов без значения
40 Вызывает TrackedActorsVisibility.Remove(InActor)
```

<a id="sym-827193"></a>

## FActorModifierRenderStateUpdateExtension::IsActorVisibilityTracked

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 43 · function

```
bool FActorModifierRenderStateUpdateExtension::IsActorVisibilityTracked(AActor * InActor) const
```

AST · строки 43–46

```
45 Возвращает InActor && TrackedActorsVisibility.Contains(InActor)
```

<a id="sym-827194"></a>

## FActorModifierRenderStateUpdateExtension::SetTrackedActorsVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 48 · function

```
void FActorModifierRenderStateUpdateExtension::SetTrackedActorsVisibility(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 48–64

```
51 Цикл — for (TMap<TWeakObjectPtr<AActor>, bool>::TIterator It(TrackedActorsVisibility); It; ++It)
53   Если (!InActors.Contains(It->Key))
55     Вызывает It.RemoveCurrent()
60 Перебор — for (const TWeakObjectPtr<AActor>& Actor : InActors)
62   Вызывает TrackActorVisibility(Actor.Get())
```

<a id="sym-827195"></a>

## FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 66 · function

```
void FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility(AActor * InActor,bool bInIncludeChildren)
```

AST · строки 66–86

```
68 Если (!InActor)
70   Завершает вызов без значения
73 Объявляет — TSet<TWeakObjectPtr<AActor>> TrackActors {InActor};
75 Если (bInIncludeChildren)
77   Объявляет — TArray<AActor*> AttachedActors;
78   Вызывает InActor->GetAttachedActors(AttachedActors, false, true)
79   Вызывает Algo::Transform(AttachedActors, TrackActors, [](AActor* InAttachedActor) { return InAttachedActor; })
85 Вызывает SetTrackedActorsVisibility(TrackActors)
```

<a id="sym-827196"></a>

## FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility::__anon77b8bdc40102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 80 · function

```
FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility::__anon77b8bdc40102(AActor* InAttachedActor)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает InAttachedActor
```

<a id="sym-827197"></a>

## FActorModifierRenderStateUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 88 · function

```
void FActorModifierRenderStateUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

Передаёт управление BindDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает BindDelegate()
```

<a id="sym-827198"></a>

## FActorModifierRenderStateUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 93 · function

```
void FActorModifierRenderStateUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

Передаёт управление UnbindDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает UnbindDelegate()
```

<a id="sym-827199"></a>

## FActorModifierRenderStateUpdateExtension::OnRenderStateDirty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 98 · function

```
void FActorModifierRenderStateUpdateExtension::OnRenderStateDirty(UActorComponent & InComponent)
```

AST · строки 98–170

```
100 Если (!UE::ActorModifierCore::IsRenderStateDirtyRelevant(RelevantReasons))
102   Завершает вызов без значения
105 Объявляет — const AActor* ModifierActor = GetModifierActor();
106 Объявляет — AActor* ActorDirty = InComponent.GetOwner();
108 Если (!ActorDirty || !ModifierActor)
110   Завершает вызов без значения
113 Если (ActorDirty->GetLevel() != ModifierActor->GetLevel())
115   Завершает вызов без значения
118 Объявляет — const UActorModifierCoreBase* Modifier = GetModifier();
119 Если (!Modifier || !Modifier->IsModifierEnabled() || !Modifier->IsModifierIdle())
121   Завершает вызов без значения
124 Если (IActorModifierRenderStateUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get())
126   Вызывает HandlerInterface->OnRenderStateUpdated(ActorDirty, &InComponent)
130 Если (!UE::ActorModifierCore::IsRenderStateDirtyRelevant(UE::ActorModifierCore::ERenderStateDirtyReason::Visibility) || !TrackedActorsVisibility.Contains(ActorDirty))
133   Завершает вызов без значения
137 Объявляет — TWeakObjectPtr<AActor> ActorDirtyWeak(ActorDirty);
138 Вызывает UActorModifierCoreSubsystem::GetModifierTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this, ActorDirtyWeak](float InDeltaSeconds)->bool { AActor* ActorDirty = ActorDirtyWeak.Get(); if (!ActorDirty) { return false; } bool* bOldVisibility = TrackedActorsVisibility.Find(ActorDirty); if (!bOldVisibility) { return false; } const bool bNewVisibility = UE::ActorModifier::ActorUtils::IsActorVisible(ActorDirty); bool& bOldVisibilityRef = *bOldVisibility; const bool bVisibilityChanged = bOldVisibilityRef != bNewVisibility; // Set new visibility bOldVisibilityRef = bNewVisibility; IActorModifierRenderStateUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get(); if (bVisibilityChanged && HandlerInterface) { HandlerInterface->OnActorVisibilityChanged(ActorDirty); } return false; }))
```

<a id="sym-827200"></a>

## FActorModifierRenderStateUpdateExtension::OnRenderStateDirty::__anon77b8bdc40202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 139 · function

```
bool FActorModifierRenderStateUpdateExtension::OnRenderStateDirty::__anon77b8bdc40202(float InDeltaSeconds)
```

Лямбда AST · строки 139–169

```
138 Захват лямбды — [this, ActorDirtyWeak]
140 Объявляет — AActor* ActorDirty = ActorDirtyWeak.Get();
142 Если (!ActorDirty)
144   Возвращает false
147 Объявляет — bool* bOldVisibility = TrackedActorsVisibility.Find(ActorDirty);
149 Если (!bOldVisibility)
151   Возвращает false
154 Объявляет — const bool bNewVisibility = UE::ActorModifier::ActorUtils::IsActorVisible(ActorDirty);
155 Объявляет — bool& bOldVisibilityRef = *bOldVisibility;
157 Объявляет — const bool bVisibilityChanged = bOldVisibilityRef != bNewVisibility;
160 Записывает в bOldVisibilityRef значение bNewVisibility
162 Объявляет — IActorModifierRenderStateUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get();
163 Если (bVisibilityChanged && HandlerInterface)
165   Вызывает HandlerInterface->OnActorVisibilityChanged(ActorDirty)
168 Возвращает false
```

<a id="sym-827201"></a>

## FActorModifierRenderStateUpdateExtension::BindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 172 · function

```
void FActorModifierRenderStateUpdateExtension::BindDelegate()
```

AST · строки 172–176

```
174 Вызывает UActorComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
175 Вызывает UActorComponent::MarkRenderStateDirtyEvent.AddSP(this, &FActorModifierRenderStateUpdateExtension::OnRenderStateDirty)
```

<a id="sym-827202"></a>

## FActorModifierRenderStateUpdateExtension::UnbindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierRenderStateUpdateExtension.cpp, строка 178 · function

```
void FActorModifierRenderStateUpdateExtension::UnbindDelegate()
```

Передаёт управление UActorComponent::MarkRenderStateDirtyEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает UActorComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
```

<a id="sym-827203"></a>

## FActorModifierSceneTreeUpdateExtension::FActorModifierSceneTreeUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 15 · function

```
FActorModifierSceneTreeUpdateExtension::FActorModifierSceneTreeUpdateExtension(IActorModifierSceneTreeUpdateHandler * InExtensionHandler)
```

AST · строки 15–19

```
16 Инициализирует — : ExtensionHandlerWeak(InExtensionHandler)
18 Вызывает check(InExtensionHandler)
```

<a id="sym-827204"></a>

## FActorModifierSceneTreeUpdateExtension::TrackSceneTree

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 21 · function

```
void FActorModifierSceneTreeUpdateExtension::TrackSceneTree(int32 InTrackedActorIdx,FActorModifierSceneTreeActor * InTrackedActor)
```

AST · строки 21–37

```
23 Если (!InTrackedActor)
25   Завершает вызов без значения
28 Записывает в InTrackedActor->LocalActorWeak значение GetModifierActor()
29 Вызывает InTrackedActor->ReferenceActorsWeak.Empty()
30 Вызывает InTrackedActor->ReferenceActorChildrenWeak.Empty()
31 Вызывает InTrackedActor->ReferenceActorParentsWeak.Empty()
32 Вызывает InTrackedActor->ReferenceActorDirectChildrenWeak.Empty()
34 Вызывает TrackedActors.Add(InTrackedActorIdx, InTrackedActor)
36 Вызывает CheckTrackedActorUpdate(InTrackedActorIdx)
```

<a id="sym-827205"></a>

## FActorModifierSceneTreeUpdateExtension::UntrackSceneTree

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 39 · function

```
void FActorModifierSceneTreeUpdateExtension::UntrackSceneTree(int32 InTrackedActorIdx)
```

AST · строки 39–47

```
41 Если (!TrackedActors.Contains(InTrackedActorIdx))
43   Завершает вызов без значения
46 Вызывает TrackedActors.Remove(InTrackedActorIdx)
```

<a id="sym-827206"></a>

## FActorModifierSceneTreeUpdateExtension::GetTrackedActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 49 · function

```
FActorModifierSceneTreeActor * FActorModifierSceneTreeUpdateExtension::GetTrackedActor(int32 InTrackedActorIdx) const
```

AST · строки 49–57

```
51 Если (FActorModifierSceneTreeActor* const* TrackedActor = TrackedActors.Find(InTrackedActorIdx))
53   Возвращает *TrackedActor
56 Возвращает nullptr
```

<a id="sym-827207"></a>

## FActorModifierSceneTreeUpdateExtension::CheckTrackedActorsUpdate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 59 · function

```
void FActorModifierSceneTreeUpdateExtension::CheckTrackedActorsUpdate() const
```

AST · строки 59–69

```
62 Объявляет — TArray<int32> TrackedKeys;
63 Вызывает TrackedActors.GenerateKeyArray(TrackedKeys)
65 Перебор — for (const int32 Key : TrackedKeys)
67   Вызывает CheckTrackedActorUpdate(Key)
```

<a id="sym-827208"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionInitialized

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 71 · function

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionInitialized()
```

AST · строки 71–78

```
73 Объявляет — ULevel* Level = GetModifierLevel();
74 Если (OnGetSceneTreeResolverDelegate.IsBound() && IsValid(Level))
76   Записывает в SceneTreeResolver значение OnGetSceneTreeResolverDelegate.Execute(Level)
```

<a id="sym-827209"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 80 · function

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 80–103

```
82 Объявляет — const UWorld* World = GetModifierWorld();
83 Если (!IsValid(World))
85   Завершает вызов без значения
89 Вызывает World->RemoveOnActorDestroyedHandler(WorldActorDestroyedDelegate)
90 Записывает в WorldActorDestroyedDelegate значение World->AddOnActorDestroyedHandler(FOnActorDestroyed::FDelegate::CreateSP(this, &FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed))
93 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
94 Вызывает USceneComponent::MarkRenderStateDirtyEvent.AddSP(this, &FActorModifierSceneTreeUpdateExtension::OnRenderStateDirty)
96 Если (SceneTreeResolver.IsValid())
98   Вызывает SceneTreeResolver->OnActorHierarchyChanged().AddSP(this, &FActorModifierSceneTreeUpdateExtension::OnRefreshTrackedActors)
99   Вызывает SceneTreeResolver->Activate()
102 Вызывает CheckTrackedActorsUpdate()
```

<a id="sym-827210"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 105 · function

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 105–122

```
107 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
109 Объявляет — const UWorld* World = GetModifierWorld();
110 Если (!IsValid(World))
112   Завершает вызов без значения
115 Вызывает World->RemoveOnActorDestroyedHandler(WorldActorDestroyedDelegate)
117 Если (SceneTreeResolver.IsValid())
119   Вызывает SceneTreeResolver->OnActorHierarchyChanged().RemoveAll(this)
120   Вызывает SceneTreeResolver->Deactivate()
```

<a id="sym-827211"></a>

## FActorModifierSceneTreeUpdateExtension::OnRefreshTrackedActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 124 · function

```
void FActorModifierSceneTreeUpdateExtension::OnRefreshTrackedActors(AActor * InActor)
```

AST · строки 124–151

```
127 Объявляет — TArray<int32> TrackedKeys;
128 Вызывает TrackedActors.GenerateKeyArray(TrackedKeys)
130 Перебор — for (const int32 Key : TrackedKeys)
132   Вызывает CheckTrackedActorUpdate(Key)
134   Если (InActor)
136     Если (const FActorModifierSceneTreeActor* TrackedActor = GetTrackedActor(Key))
138       Объявляет — const AActor* ReferenceActor = TrackedActor->ReferenceActorWeak.Get();
139       Объявляет — IActorModifierSceneTreeUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get();
141       Если (HandlerInterface && IsValid(ReferenceActor) && TrackedActor->ReferenceContainer == EActorModifierReferenceContainer::Other && (InActor == ReferenceActor || InActor->IsAttachedTo(ReferenceActor)))
146         Вызывает HandlerInterface->OnSceneTreeTrackedActorRearranged(Key, InActor)
```

<a id="sym-827212"></a>

## FActorModifierSceneTreeUpdateExtension::OnRenderStateDirty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 153 · function

```
void FActorModifierSceneTreeUpdateExtension::OnRenderStateDirty(UActorComponent & InComponent)
```

AST · строки 153–201

```
156 Объявляет — constexpr UE::ActorModifierCore::ERenderStateDirtyReason RelevantReasons = UE::ActorModifierCore::ERenderStateDirtyReason::Visibility | UE::ActorModifierCore::ERenderStateDirtyReason::SceneTree;
159 Если (!UE::ActorModifierCore::IsRenderStateDirtyRelevant(RelevantReasons))
161   Завершает вызов без значения
164 Объявляет — AActor* OwningActor = InComponent.GetOwner();
165 Если (!IsValid(OwningActor))
167   Завершает вызов без значения
170 Если (GetModifierWorld() != OwningActor->GetWorld())
172   Завершает вызов без значения
176 Объявляет — TArray<int32> TrackedKeys;
177 Вызывает TrackedActors.GenerateKeyArray(TrackedKeys)
179 Перебор — for (const int32 Key : TrackedKeys)
181   Объявляет — const FActorModifierSceneTreeActor* TrackedActor = GetTrackedActor(Key);
182   Если (!TrackedActor || !TrackedActor->LocalActorWeak.IsValid())
184     Переходит к следующей итерации — continue;
187   Объявляет — const AActor* ReferenceActor = TrackedActor->ReferenceActorWeak.Get();
189   Объявляет — const bool bIsReferenceActor = ReferenceActor == OwningActor || TrackedActor->ReferenceActorsWeak.Contains(OwningActor);
190   Объявляет — const bool bIsReferenceActorChild = ReferenceActor && OwningActor->IsAttachedTo(ReferenceActor);
191   Объявляет — const bool bIsReferenceActorSibling = ReferenceActor && OwningActor->GetAttachParentActor() == ReferenceActor->GetAttachParentActor();
192   Объявляет — const bool bIsReferenceActorParent = ReferenceActor && ReferenceActor->IsAttachedTo(OwningActor);
194   Если (!bIsReferenceActor && !bIsReferenceActorChild && !bIsReferenceActorSibling && !bIsReferenceActorParent)
196     Переходит к следующей итерации — continue;
199   Вызывает CheckTrackedActorUpdate(Key)
```

<a id="sym-827213"></a>

## FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 203 · function

```
void FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed(AActor * InActor)
```

AST · строки 203–216

```
205 Если (!InActor)
207   Завершает вызов без значения
211 Вызывает UActorModifierCoreSubsystem::GetModifierTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float InDeltaSeconds)->bool { CheckTrackedActorsUpdate(); return false; }))
```

<a id="sym-827214"></a>

## FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed::__anond0324e210102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 212 · function

```
bool FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed::__anond0324e210102(float InDeltaSeconds)
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — [this]
213 Вызывает CheckTrackedActorsUpdate()
214 Возвращает false
```

<a id="sym-827215"></a>

## FActorModifierSceneTreeUpdateExtension::IsSameActorArray

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 218 · function

```
bool FActorModifierSceneTreeUpdateExtension::IsSameActorArray(const TArray<TWeakObjectPtr<AActor>> & InPreviousActorWeak,const TArray<TWeakObjectPtr<AActor>> & InNewActorWeak) const
```

AST · строки 218–234

```
220 Если (InPreviousActorWeak.Num() != InNewActorWeak.Num())
222   Возвращает false
225 Цикл — for (int32 Idx = 0; Idx < InPreviousActorWeak.Num(); Idx++)
227   Если (InPreviousActorWeak[Idx].Get() != InNewActorWeak[Idx].Get())
229     Возвращает false
233 Возвращает true
```

<a id="sym-827216"></a>

## FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 236 · function

```
TSet<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive(const AActor * InActor) const
```

AST · строки 236–251

```
238 Объявляет — TSet<TWeakObjectPtr<AActor>> ChildrenWeak;
240 Если (InActor)
242   Объявляет — TArray<AActor*> ReferenceAttachedActors;
243   Вызывает InActor->GetAttachedActors(ReferenceAttachedActors, false, true)
244   Вызывает Algo::Transform(ReferenceAttachedActors, ChildrenWeak, [](AActor* InAttachedActor)->TWeakObjectPtr<AActor> { return InAttachedActor; })
250 Возвращает ChildrenWeak
```

<a id="sym-827217"></a>

## FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive::__anond0324e210202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 245 · function

```
TWeakObjectPtr<AActor> FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive::__anond0324e210202(AActor* InAttachedActor)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — []
246 Возвращает InAttachedActor
```

<a id="sym-827218"></a>

## FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 253 · function

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor(AActor * InActor) const
```

AST · строки 253–282

```
255 Объявляет — TArray<TWeakObjectPtr<AActor>> DirectChildrenWeak;
257 Если (!IsValid(InActor))
259   Возвращает DirectChildrenWeak
262 Объявляет — TArray<AActor*> DirectChildren;
263 Объявляет — bool bSuccess = false;
265 Если (SceneTreeResolver.IsValid())
267   Записывает в bSuccess значение SceneTreeResolver->GetDirectChildrenActor(InActor, DirectChildren)
270 Если (!bSuccess)
273   Вызывает InActor->GetAttachedActors(DirectChildren, /** Reset */true, /** Recursive */false)
276 Вызывает Algo::Transform(DirectChildren, DirectChildrenWeak, [](AActor* InActor)->TWeakObjectPtr<AActor> { return InActor; })
281 Возвращает DirectChildrenWeak
```

<a id="sym-827219"></a>

## FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor::__anond0324e210302

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 277 · function

```
TWeakObjectPtr<AActor> FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor::__anond0324e210302(AActor* InActor)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Возвращает InActor
```

<a id="sym-827220"></a>

## FActorModifierSceneTreeUpdateExtension::GetParentActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 284 · function

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetParentActors(const AActor * InActor) const
```

AST · строки 284–296

```
286 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorParentsWeak;
288 Цикл с условием — while (InActor && InActor->GetAttachParentActor())
290   Объявляет — AActor* ParentActor = InActor->GetAttachParentActor();
291   Вызывает ActorParentsWeak.Add(ParentActor)
292   Записывает в InActor значение ParentActor
295 Возвращает ActorParentsWeak
```

<a id="sym-827221"></a>

## FActorModifierSceneTreeUpdateExtension::GetReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 298 · function

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetReferenceActors(const FActorModifierSceneTreeActor * InReferenceActor) const
```

AST · строки 298–434

```
300 Объявляет — TArray<TWeakObjectPtr<AActor>> ReferenceActors;
302 Если (!InReferenceActor)
304   Возвращает ReferenceActors
307 Объявляет — AActor* LocalActor = InReferenceActor->GetLocalActor();
308 Если (!IsValid(LocalActor))
310   Возвращает ReferenceActors
313 Если (InReferenceActor->ReferenceContainer == EActorModifierReferenceContainer::Other)
315   Если (AActor* ReferenceActor = InReferenceActor->ReferenceActorWeak.Get())
317     Вызывает ReferenceActors.Add(ReferenceActor)
320   Возвращает ReferenceActors
325 Объявляет — UWorld* const World = LocalActor->GetTypedOuter<UWorld>();
326 Если (!IsValid(World))
328   Возвращает ReferenceActors
331 Объявляет — TArray<TWeakObjectPtr<AActor>> SiblingActors;
334 Если (AActor* const ParentActor = LocalActor->GetAttachParentActor())
336   Записывает в SiblingActors значение GetDirectChildrenActor(ParentActor)
338 Иначе
340   Записывает в SiblingActors значение GetRootActors(LocalActor->GetLevel())
343 Если (SiblingActors.IsEmpty())
345   Возвращает ReferenceActors
348 Объявляет — int32 FromActorIndex = INDEX_NONE;
349 Объявляет — int32 ToActorIndex = INDEX_NONE;
350 Если (!SiblingActors.Find(LocalActor, FromActorIndex))
352   Возвращает ReferenceActors
355 Выбор ветви — switch (InReferenceActor->ReferenceContainer)
357   Ветка EActorModifierReferenceContainer::Previous
359     Записывает в ToActorIndex значение 0
361     Выходит из ближайшего цикла или switch — break;
362   Ветка EActorModifierReferenceContainer::Next
364     Записывает в ToActorIndex значение SiblingActors.Num() - 1
366     Выходит из ближайшего цикла или switch — break;
367   Ветка EActorModifierReferenceContainer::First
369     Записывает в FromActorIndex значение 0
370     Записывает в ToActorIndex значение 0
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EActorModifierReferenceContainer::Last
375     Записывает в FromActorIndex значение SiblingActors.Num() - 1
376     Записывает в ToActorIndex значение SiblingActors.Num() - 1
378     Выходит из ближайшего цикла или switch — break;
379   Ветка default
379     Операция — ;
382 Если (!SiblingActors.IsValidIndex(FromActorIndex) || !SiblingActors.IsValidIndex(ToActorIndex))
385   Возвращает ReferenceActors
388 Объявляет — auto SearchReferenceActor = [&SiblingActors, &LocalActor, &ReferenceActors, &InReferenceActor](int32 Index)->bool { AActor* SiblingActor = SiblingActors[Index].Get(); if (SiblingActor == LocalActor) { return true; } ReferenceActors.Add(SiblingActor); if (!InReferenceActor->bSkipHiddenActors || UE::ActorModifier::ActorUtils::IsActorVisible(SiblingActor)) { return false; } return true; };
408 Если (FromActorIndex < ToActorIndex)
410   Цикл — for (int32 Index = FromActorIndex; Index <= ToActorIndex; Index++)
412     Если (!SearchReferenceActor(Index))
414       Выходит из ближайшего цикла или switch — break;
418 Иначе
418   Если (FromActorIndex > ToActorIndex)
420     Цикл — for (int32 Index = FromActorIndex; Index >= ToActorIndex; Index--)
422       Если (!SearchReferenceActor(Index))
424         Выходит из ближайшего цикла или switch — break;
428   Иначе
430     Вызывает SearchReferenceActor(FromActorIndex)
433 Возвращает ReferenceActors
```

<a id="sym-827222"></a>

## FActorModifierSceneTreeUpdateExtension::GetReferenceActors::__anond0324e210402

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 389 · function

```
bool FActorModifierSceneTreeUpdateExtension::GetReferenceActors::__anond0324e210402(int32 Index)
```

Лямбда AST · строки 389–406

```
388 Захват лямбды — [&SiblingActors, &LocalActor, &ReferenceActors, &InReferenceActor]
390 Объявляет — AActor* SiblingActor = SiblingActors[Index].Get();
392 Если (SiblingActor == LocalActor)
394   Возвращает true
397 Вызывает ReferenceActors.Add(SiblingActor)
399 Если (!InReferenceActor->bSkipHiddenActors || UE::ActorModifier::ActorUtils::IsActorVisible(SiblingActor))
402   Возвращает false
405 Возвращает true
```

<a id="sym-827223"></a>

## FActorModifierSceneTreeUpdateExtension::GetRootActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 436 · function

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetRootActors(ULevel * InLevel) const
```

AST · строки 436–473

```
438 Объявляет — TArray<TWeakObjectPtr<AActor>> RootActorsWeak;
440 Если (!IsValid(InLevel))
442   Возвращает RootActorsWeak
445 Объявляет — bool bSuccess = false;
446 Объявляет — TArray<AActor*> RootActors;
448 Если (SceneTreeResolver.IsValid())
450   Записывает в bSuccess значение SceneTreeResolver->GetRootActors(InLevel, RootActors)
453 Если (!bSuccess)
456   Вызывает RootActors.Empty(InLevel->Actors.Num())
458   Перебор — for (AActor* Actor : InLevel->Actors)
460     Если (IsValid(Actor) && !Actor->GetAttachParentActor())
462       Вызывает RootActors.Add(Actor)
467 Вызывает Algo::Transform(RootActors, RootActorsWeak, [](AActor* InActor) { return InActor; })
472 Возвращает RootActorsWeak
```

<a id="sym-827224"></a>

## FActorModifierSceneTreeUpdateExtension::GetRootActors::__anond0324e210502

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 468 · function

```
FActorModifierSceneTreeUpdateExtension::GetRootActors::__anond0324e210502(AActor* InActor)
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — []
469 Возвращает InActor
```

<a id="sym-827225"></a>

## FActorModifierSceneTreeUpdateExtension::CheckTrackedActorUpdate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierSceneTreeUpdateExtension.cpp, строка 475 · function

```
void FActorModifierSceneTreeUpdateExtension::CheckTrackedActorUpdate(int32 InIdx) const
```

AST · строки 475–553

```
477 Если (!IsExtensionEnabled())
479   Завершает вызов без значения
482 Объявляет — FActorModifierSceneTreeActor* TrackedActor = GetTrackedActor(InIdx);
483 Если (!TrackedActor)
485   Завершает вызов без значения
488 Объявляет — AActor* LocalActor = TrackedActor->LocalActorWeak.IsValid() ? TrackedActor->LocalActorWeak.Get() : GetModifierActor();
492 Если (!LocalActor)
494   Завершает вызов без значения
498 Записывает в TrackedActor->LocalActorWeak значение LocalActor
501 Объявляет — AActor* PreviousReferenceActor = !TrackedActor->ReferenceActorsWeak.IsEmpty() ? TrackedActor->ReferenceActorsWeak.Last().Get() : nullptr;
506 Записывает в TrackedActor->ReferenceActorsWeak значение GetReferenceActors(TrackedActor)
507 Объявляет — AActor* NewReferenceActor = !TrackedActor->ReferenceActorsWeak.IsEmpty() ? TrackedActor->ReferenceActorsWeak.Last().Get() : nullptr;
508 Записывает в TrackedActor->ReferenceActorWeak значение NewReferenceActor
511 Объявляет — const TSet<TWeakObjectPtr<AActor>> PreviousReferenceActorChildrenWeak = TrackedActor->ReferenceActorChildrenWeak;
512 Записывает в TrackedActor->ReferenceActorChildrenWeak значение GetChildrenActorsRecursive(NewReferenceActor)
515 Объявляет — const TArray<TWeakObjectPtr<AActor>> PreviousDirectChildrenWeak = TrackedActor->ReferenceActorDirectChildrenWeak;
516 Записывает в TrackedActor->ReferenceActorDirectChildrenWeak значение GetDirectChildrenActor(NewReferenceActor)
519 Объявляет — const TArray<TWeakObjectPtr<AActor>> PreviousParentActorsWeak = TrackedActor->ReferenceActorParentsWeak;
520 Записывает в TrackedActor->ReferenceActorParentsWeak значение GetParentActors(NewReferenceActor)
522 Объявляет — const bool bReferenceActorChanged = NewReferenceActor != PreviousReferenceActor;
523 Объявляет — const bool bReferenceActorChildrenChanged = !(TrackedActor->ReferenceActorChildrenWeak.Num() == PreviousReferenceActorChildrenWeak.Num() && TrackedActor->ReferenceActorChildrenWeak.Difference(PreviousReferenceActorChildrenWeak).IsEmpty());
525 Объявляет — const bool bReferenceActorDirectChildrenChanged = !IsSameActorArray(PreviousDirectChildrenWeak, TrackedActor->ReferenceActorDirectChildrenWeak);
526 Объявляет — const bool bReferenceActorParentChanged = !IsSameActorArray(PreviousParentActorsWeak, TrackedActor->ReferenceActorParentsWeak);
528 Если (IActorModifierSceneTreeUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get())
531   Если (bReferenceActorChanged)
533     Вызывает HandlerInterface->OnSceneTreeTrackedActorChanged(InIdx, PreviousReferenceActor, NewReferenceActor)
537   Если (bReferenceActorChildrenChanged)
539     Вызывает HandlerInterface->OnSceneTreeTrackedActorChildrenChanged(InIdx, PreviousReferenceActorChildrenWeak, TrackedActor->ReferenceActorChildrenWeak)
543   Если (bReferenceActorDirectChildrenChanged)
545     Вызывает HandlerInterface->OnSceneTreeTrackedActorDirectChildrenChanged(InIdx, PreviousDirectChildrenWeak, TrackedActor->ReferenceActorDirectChildrenWeak)
548   Если (bReferenceActorParentChanged)
550     Вызывает HandlerInterface->OnSceneTreeTrackedActorParentChanged(InIdx, PreviousParentActorsWeak, TrackedActor->ReferenceActorParentsWeak)
```

<a id="sym-827226"></a>

## FActorModifierTransformUpdateExtension::FActorModifierTransformUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 7 · function

```
FActorModifierTransformUpdateExtension::FActorModifierTransformUpdateExtension(IActorModifierTransformUpdateHandler * InExtensionInterface)
```

AST · строки 7–11

```
8 Инициализирует — : ExtensionHandlerWeak(InExtensionInterface)
10 Вызывает check(InExtensionInterface)
```

<a id="sym-827227"></a>

## FActorModifierTransformUpdateExtension::TrackActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 13 · function

```
void FActorModifierTransformUpdateExtension::TrackActor(AActor * InActor,bool bInReset)
```

AST · строки 13–37

```
15 Если (!InActor || !InActor->GetRootComponent())
17   Завершает вызов без значения
20 Если (bInReset)
22   Объявляет — const TSet<TWeakObjectPtr<AActor>> NewSet {InActor};
23   Вызывает UntrackActors(TrackedActors.Difference(NewSet))
26 Если (TrackedActors.Contains(InActor))
28   Завершает вызов без значения
31 Если (IsExtensionEnabled())
33   Вызывает BindDelegate(InActor)
36 Вызывает TrackedActors.Add(InActor)
```

<a id="sym-827228"></a>

## FActorModifierTransformUpdateExtension::UntrackActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 39 · function

```
void FActorModifierTransformUpdateExtension::UntrackActor(AActor * InActor)
```

AST · строки 39–54

```
41 Если (!InActor || !InActor->GetRootComponent())
43   Завершает вызов без значения
46 Если (!TrackedActors.Contains(InActor))
48   Завершает вызов без значения
51 Вызывает UnbindDelegate(InActor)
53 Вызывает TrackedActors.Remove(InActor)
```

<a id="sym-827229"></a>

## FActorModifierTransformUpdateExtension::TrackActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 56 · function

```
void FActorModifierTransformUpdateExtension::TrackActors(const TSet<TWeakObjectPtr<AActor>> & InActors,bool bInReset)
```

AST · строки 56–67

```
58 Если (bInReset)
60   Вызывает UntrackActors(TrackedActors.Difference(InActors))
63 Перебор — for (const TWeakObjectPtr<AActor>& InActor : InActors)
65   Вызывает TrackActor(InActor.Get(), false)
```

<a id="sym-827230"></a>

## FActorModifierTransformUpdateExtension::UntrackActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 69 · function

```
void FActorModifierTransformUpdateExtension::UntrackActors(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 69–75

```
71 Перебор — for (const TWeakObjectPtr<AActor>& InActor : InActors)
73   Вызывает UntrackActor(InActor.Get())
```

<a id="sym-827231"></a>

## FActorModifierTransformUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 77 · function

```
void FActorModifierTransformUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 77–83

```
79 Перебор — for (TWeakObjectPtr<AActor>& TrackedActor : TrackedActors)
81   Вызывает BindDelegate(TrackedActor.Get())
```

<a id="sym-827232"></a>

## FActorModifierTransformUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 85 · function

```
void FActorModifierTransformUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 85–91

```
87 Перебор — for (TWeakObjectPtr<AActor>& TrackedActor : TrackedActors)
89   Вызывает UnbindDelegate(TrackedActor.Get())
```

<a id="sym-827233"></a>

## FActorModifierTransformUpdateExtension::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 93 · function

```
void FActorModifierTransformUpdateExtension::OnTransformUpdated(USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InType)
```

AST · строки 93–116

```
95 Если (!InComponent)
97   Завершает вызов без значения
100 Объявляет — AActor* ActorTransformed = InComponent->GetOwner();
101 Если (!ActorTransformed)
103   Завершает вызов без значения
106 Объявляет — const UActorModifierCoreBase* Modifier = GetModifier();
107 Если (!Modifier || !Modifier->IsModifierEnabled())
109   Завершает вызов без значения
112 Если (IActorModifierTransformUpdateHandler* HandlerInterface = ExtensionHandlerWeak.Get())
114   Вызывает HandlerInterface->OnTransformUpdated(ActorTransformed, InFlags == EUpdateTransformFlags::PropagateFromParent)
```

<a id="sym-827234"></a>

## FActorModifierTransformUpdateExtension::BindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 118 · function

```
void FActorModifierTransformUpdateExtension::BindDelegate(const AActor * InActor)
```

AST · строки 118–130

```
120 Если (!InActor)
122   Завершает вызов без значения
125 Если (USceneComponent* SceneComponent = InActor->GetRootComponent())
127   Вызывает SceneComponent->TransformUpdated.RemoveAll(this)
128   Вызывает SceneComponent->TransformUpdated.AddSP(this, &FActorModifierTransformUpdateExtension::OnTransformUpdated)
```

<a id="sym-827235"></a>

## FActorModifierTransformUpdateExtension::UnbindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Extensions/ActorModifierTransformUpdateExtension.cpp, строка 132 · function

```
void FActorModifierTransformUpdateExtension::UnbindDelegate(const AActor * InActor)
```

AST · строки 132–143

```
134 Если (!InActor)
136   Завершает вызов без значения
139 Если (USceneComponent* SceneComponent = InActor->GetRootComponent())
141   Вызывает SceneComponent->TransformUpdated.RemoveAll(this)
```

<a id="sym-827236"></a>

## UActorModifierArrangeBaseModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierArrangeBaseModifier.cpp, строка 10 · function

```
void UActorModifierArrangeBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 10–25

```
12 Вызывает Super::OnModifierAdded(InReason)
14 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
15 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
17 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
19   Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
20   Записывает в ReferenceActor.ReferenceActorWeak значение GetModifiedActor()
21   Записывает в ReferenceActor.bSkipHiddenActors значение false
23   Вызывает SceneExtension->TrackSceneTree(0, &ReferenceActor)
```

<a id="sym-827237"></a>

## UActorModifierArrangeBaseModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierArrangeBaseModifier.cpp, строка 27 · function

```
void UActorModifierArrangeBaseModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 27–40

```
29 Вызывает Super::OnModifierDisabled(InReason)
31 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(false))
33   Вызывает LayoutShared->RestoreActorsState(this)
36 Если (UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(false))
38   Вызывает VisibilityShared->RestoreActorsState(this)
```

<a id="sym-827238"></a>

## UActorModifierArrangeBaseModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierArrangeBaseModifier.cpp, строка 42 · function

```
void UActorModifierArrangeBaseModifier::OnModifiedActorTransformed()
```

Передаёт управление Super::OnModifiedActorTransformed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Super::OnModifiedActorTransformed()
```

<a id="sym-827239"></a>

## UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierArrangeBaseModifier.cpp, строка 47 · function

```
void UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 47–60

```
51 Вызывает Super::OnSceneTreeTrackedActorChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
53 Объявляет — const AActor* const ModifyActor = GetModifiedActor();
54 Если (!IsValid(ModifyActor))
56   Завершает вызов без значения
59 Вызывает MarkModifierDirty()
```

<a id="sym-827240"></a>

## UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierArrangeBaseModifier.cpp, строка 62 · function

```
void UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 62–75

```
66 Вызывает Super::OnSceneTreeTrackedActorDirectChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
68 Объявляет — const AActor* const ModifyActor = GetModifiedActor();
69 Если (!IsValid(ModifyActor))
71   Завершает вызов без значения
74 Вызывает MarkModifierDirty()
```

<a id="sym-827241"></a>

## UActorModifierAttachmentBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierAttachmentBaseModifier.cpp, строка 7 · function

```
void UActorModifierAttachmentBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 7–15

```
9 Вызывает Super::OnModifierCDOSetup(InMetadata)
11 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor && InActor->FindComponentByClass<USceneComponent>(); })
```

<a id="sym-827242"></a>

## UActorModifierAttachmentBaseModifier::OnModifierCDOSetup::__anon4258d5080102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierAttachmentBaseModifier.cpp, строка 12 · function

```
bool UActorModifierAttachmentBaseModifier::OnModifierCDOSetup::__anon4258d5080102(const AActor* InActor)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — []
13 Возвращает InActor && InActor->FindComponentByClass<USceneComponent>()
```

<a id="sym-827243"></a>

## UActorModifierAttachmentBaseModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Modifiers/ActorModifierAttachmentBaseModifier.cpp, строка 17 · function

```
void UActorModifierAttachmentBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 17–22

```
19 Вызывает Super::OnModifierAdded(InReason)
21 Вызывает AddExtension<FActorModifierSceneTreeUpdateExtension>(this)
```

<a id="sym-827244"></a>

## FActorModifierTransformSharedModifierState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 8 · function

```
void FActorModifierTransformSharedModifierState::Save(const AActor * InActor,EActorModifierTransformSharedState InSaveState)
```

AST · строки 8–36

```
10 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
12   Если (InActor)
14     Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Location) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Location))
17       Вызывает ActorTransform.SetLocation(InActor->GetActorLocation())
18       Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Location)
21     Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Rotation) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Rotation))
24       Вызывает ActorTransform.SetRotation(InActor->GetActorRotation().Quaternion())
25       Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Rotation)
28     Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Scale) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Scale))
31       Вызывает ActorTransform.SetScale3D(InActor->GetActorScale3D())
32       Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Scale)
```

<a id="sym-827245"></a>

## FActorModifierTransformSharedModifierState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 38 · function

```
void FActorModifierTransformSharedModifierState::Restore(AActor * InActor,EActorModifierTransformSharedState InRestoreState)
```

AST · строки 38–73

```
40 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
42   Если (InActor)
44     Объявляет — FTransform RestoreTransform = ActorTransform;
45     Объявляет — const FTransform& CurrentActorTransform = InActor->GetActorTransform();
47     Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Location) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Location))
50       Вызывает RestoreTransform.SetLocation(CurrentActorTransform.GetLocation())
53     Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Rotation) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Rotation))
56       Вызывает RestoreTransform.SetRotation(CurrentActorTransform.GetRotation())
59     Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Scale) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Scale))
62       Вызывает RestoreTransform.SetScale3D(CurrentActorTransform.GetScale3D())
65     Если (!CurrentActorTransform.Equals(RestoreTransform))
67       Вызывает InActor->SetActorTransform(RestoreTransform)
70     Вызывает EnumRemoveFlags(SaveState, InRestoreState)
```

<a id="sym-827246"></a>

## FActorModifierTransformSharedActorState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 75 · function

```
void FActorModifierTransformSharedActorState::Save(EActorModifierTransformSharedState InSaveState)
```

AST · строки 75–100

```
77 Если (const AActor* Actor = ActorWeak.Get())
79   Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Location) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Location))
82     Вызывает ActorTransform.SetLocation(Actor->GetActorLocation())
83     Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Location)
86   Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Rotation) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Rotation))
89     Вызывает ActorTransform.SetRotation(Actor->GetActorRotation().Quaternion())
90     Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Rotation)
93   Если (EnumHasAnyFlags(InSaveState, EActorModifierTransformSharedState::Scale) && !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Scale))
96     Вызывает ActorTransform.SetScale3D(Actor->GetActorScale3D())
97     Вызывает EnumAddFlags(SaveState, EActorModifierTransformSharedState::Scale)
```

<a id="sym-827247"></a>

## FActorModifierTransformSharedActorState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 102 · function

```
void FActorModifierTransformSharedActorState::Restore(EActorModifierTransformSharedState InRestoreState)
```

AST · строки 102–134

```
104 Если (AActor* Actor = ActorWeak.Get())
106   Объявляет — FTransform RestoreTransform = ActorTransform;
107   Объявляет — const FTransform& CurrentActorTransform = Actor->GetActorTransform();
109   Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Location) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Location))
112     Вызывает RestoreTransform.SetLocation(CurrentActorTransform.GetLocation())
115   Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Rotation) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Rotation))
118     Вызывает RestoreTransform.SetRotation(CurrentActorTransform.GetRotation())
121   Если (!EnumHasAnyFlags(InRestoreState, EActorModifierTransformSharedState::Scale) || !EnumHasAnyFlags(SaveState, EActorModifierTransformSharedState::Scale))
124     Вызывает RestoreTransform.SetScale3D(CurrentActorTransform.GetScale3D())
127   Если (!CurrentActorTransform.Equals(RestoreTransform))
129     Вызывает Actor->SetActorTransform(RestoreTransform)
132   Вызывает EnumRemoveFlags(SaveState, InRestoreState)
```

<a id="sym-827248"></a>

## UActorModifierTransformShared::SaveActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 136 · function

```
void UActorModifierTransformShared::SaveActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor,EActorModifierTransformSharedState InSaveState)
```

AST · строки 136–148

```
138 Если (!IsValid(InActor))
140   Завершает вызов без значения
143 Объявляет — FActorModifierTransformSharedActorState& ActorState = ActorStates.FindOrAdd(FActorModifierTransformSharedActorState(InActor));
144 Вызывает ActorState.Save(InSaveState)
146 Объявляет — FActorModifierTransformSharedModifierState& ModifierState = ActorState.ModifierStates.FindOrAdd(FActorModifierTransformSharedModifierState(InModifierContext));
147 Вызывает ModifierState.Save(InActor, InSaveState)
```

<a id="sym-827249"></a>

## UActorModifierTransformShared::RestoreActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 150 · function

```
void UActorModifierTransformShared::RestoreActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor,EActorModifierTransformSharedState InRestoreState)
```

AST · строки 150–183

```
152 Если (!IsValid(InActor))
154   Завершает вызов без значения
157 Объявляет — FActorModifierTransformSharedActorState* ActorState = ActorStates.Find(FActorModifierTransformSharedActorState(InActor));
158 Если (!ActorState)
160   Завершает вызов без значения
163 Объявляет — FActorModifierTransformSharedModifierState* ActorModifierState = ActorState->ModifierStates.Find(FActorModifierTransformSharedModifierState(InModifierContext));
164 Если (!ActorModifierState)
166   Завершает вызов без значения
170 Вызывает ActorModifierState->Restore(InActor, InRestoreState)
172 Если (ActorModifierState->SaveState == EActorModifierTransformSharedState::None)
174   Вызывает ActorState->ModifierStates.Remove(*ActorModifierState)
178 Если (ActorState->ModifierStates.IsEmpty())
180   Вызывает ActorState->Restore(EActorModifierTransformSharedState::All)
181   Вызывает ActorStates.Remove(*ActorState)
```

<a id="sym-827250"></a>

## UActorModifierTransformShared::FindActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 185 · function

```
FActorModifierTransformSharedActorState * UActorModifierTransformShared::FindActorState(AActor * InActor)
```

AST · строки 185–193

```
187 Если (!IsValid(InActor))
189   Возвращает nullptr
192 Возвращает ActorStates.Find(FActorModifierTransformSharedActorState(InActor))
```

<a id="sym-827251"></a>

## UActorModifierTransformShared::FindActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 195 · function

```
TSet<FActorModifierTransformSharedActorState * > UActorModifierTransformShared::FindActorsState(UActorModifierCoreBase * InModifierContext)
```

AST · строки 195–208

```
197 Объявляет — TSet<FActorModifierTransformSharedActorState*> ModifierActorStates;
199 Перебор — for (FActorModifierTransformSharedActorState& ActorState : ActorStates)
201   Если (ActorState.ModifierStates.Contains(FActorModifierTransformSharedModifierState(InModifierContext)))
203     Вызывает ModifierActorStates.Add(&ActorState)
207 Возвращает ModifierActorStates
```

<a id="sym-827252"></a>

## UActorModifierTransformShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 210 · function

```
void UActorModifierTransformShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<AActor * > * InActors,EActorModifierTransformSharedState InRestoreState)
```

AST · строки 210–256

```
212 Объявляет — const FActorModifierTransformSharedModifierState SearchModifierState(InModifierContext);
213 Объявляет — TSet<AActor*> LinkedModifierActors;
214 Объявляет — TSet<UActorModifierCoreBase*> LinkedActorModifiers;
216 Перебор — for (const FActorModifierTransformSharedActorState& ActorState : ActorStates)
218   Объявляет — AActor* Actor = ActorState.ActorWeak.Get();
219   Если (!Actor)
221     Переходит к следующей итерации — continue;
224   Если (!ActorState.ModifierStates.Contains(SearchModifierState))
226     Переходит к следующей итерации — continue;
229   Если (InActors && !InActors->Contains(Actor))
231     Переходит к следующей итерации — continue;
235   Вызывает LinkedModifierActors.Add(Actor)
238   Перебор — for (const FActorModifierTransformSharedModifierState& ModifierState : ActorState.ModifierStates)
240     Если (UActorModifierCoreBase* Modifier = ModifierState.ModifierWeak.Get())
242       Вызывает LinkedActorModifiers.Add(Modifier)
249 Объявляет — FActorModifierCoreScopedLock ModifiersLock(LinkedActorModifiers);
252 Перебор — for (AActor* Actor : LinkedModifierActors)
254   Вызывает RestoreActorState(InModifierContext, Actor, InRestoreState)
```

<a id="sym-827253"></a>

## UActorModifierTransformShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 258 · function

```
void UActorModifierTransformShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<TWeakObjectPtr<AActor>> & InActors,EActorModifierTransformSharedState InRestoreState)
```

AST · строки 258–264

```
260 Объявляет — TSet<AActor*> Actors;
261 Вызывает Algo::Transform(InActors, Actors, [](const TWeakObjectPtr<AActor>& InActor)->AActor*{ return InActor.Get(); })
263 Вызывает RestoreActorsState(InModifierContext, &Actors, InRestoreState)
```

<a id="sym-827254"></a>

## UActorModifierTransformShared::RestoreActorsState::__anonbb0e967d0102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 261 · function

```
AActor * UActorModifierTransformShared::RestoreActorsState::__anonbb0e967d0102(const TWeakObjectPtr<AActor>& InActor)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — []
261 Возвращает InActor.Get()
```

<a id="sym-827255"></a>

## UActorModifierTransformShared::IsActorStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 266 · function

```
bool UActorModifierTransformShared::IsActorStateSaved(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

AST · строки 266–274

```
268 Если (const FActorModifierTransformSharedActorState* ActorState = FindActorState(InActor))
270   Возвращает ActorState->ModifierStates.Contains(FActorModifierTransformSharedModifierState(InModifierContext))
273 Возвращает false
```

<a id="sym-827256"></a>

## UActorModifierTransformShared::IsActorsStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 276 · function

```
bool UActorModifierTransformShared::IsActorsStateSaved(UActorModifierCoreBase * InModifierContext)
```

AST · строки 276–289

```
278 Объявляет — const FActorModifierTransformSharedModifierState ModifierState(InModifierContext);
280 Перебор — for (const FActorModifierTransformSharedActorState& ActorState : ActorStates)
282   Если (ActorState.ModifierStates.Contains(ModifierState))
284     Возвращает true
288 Возвращает false
```

<a id="sym-827257"></a>

## UActorModifierTransformShared::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierTransformShared.cpp, строка 291 · function

```
void UActorModifierTransformShared::PostLoad()
```

AST · строки 291–300

```
293 Вызывает Super::PostLoad()
296 Перебор — for (FActorModifierTransformSharedActorState& ActorState : ActorStates)
298   Вызывает ActorState.ModifierStates.Remove(FActorModifierTransformSharedModifierState(nullptr))
```

<a id="sym-827258"></a>

## FActorModifierVisibilitySharedModifierState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 8 · function

```
void FActorModifierVisibilitySharedModifierState::Save(const AActor * InActor)
```

AST · строки 8–21

```
10 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
12   Если (InActor)
14     Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Visibility);
15     Ветка препроцессора — #if WITH_EDITOR
16       Записывает в bActorHiddenInEditor значение InActor->IsTemporarilyHiddenInEditor()
18     Записывает в bActorHiddenInGame значение InActor->IsHidden()
```

<a id="sym-827259"></a>

## FActorModifierVisibilitySharedModifierState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 23 · function

```
void FActorModifierVisibilitySharedModifierState::Restore(AActor * InActor) const
```

AST · строки 23–36

```
25 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
27   Если (InActor)
29     Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Visibility);
30     Ветка препроцессора — #if WITH_EDITOR
31       Вызывает InActor->SetIsTemporarilyHiddenInEditor(bActorHiddenInEditor)
33     Вызывает InActor->SetActorHiddenInGame(bActorHiddenInGame)
```

<a id="sym-827260"></a>

## FActorModifierVisibilitySharedActorState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 38 · function

```
void FActorModifierVisibilitySharedActorState::Save()
```

AST · строки 38–47

```
40 Если (const AActor* Actor = ActorWeak.Get())
42   Ветка препроцессора — #if WITH_EDITOR
43     Записывает в bActorHiddenInEditor значение Actor->IsTemporarilyHiddenInEditor()
45   Записывает в bActorHiddenInGame значение Actor->IsHidden()
```

<a id="sym-827261"></a>

## FActorModifierVisibilitySharedActorState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 49 · function

```
void FActorModifierVisibilitySharedActorState::Restore() const
```

AST · строки 49–59

```
51 Если (AActor* Actor = ActorWeak.Get())
53   Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Visibility);
54   Ветка препроцессора — #if WITH_EDITOR
55     Вызывает Actor->SetIsTemporarilyHiddenInEditor(bActorHiddenInEditor)
57   Вызывает Actor->SetActorHiddenInGame(bActorHiddenInGame)
```

<a id="sym-827262"></a>

## UActorModifierVisibilityShared::SaveActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 61 · function

```
void UActorModifierVisibilityShared::SaveActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

AST · строки 61–81

```
63 Если (!IsValid(InActor))
65   Завершает вызов без значения
68 Объявляет — FActorModifierVisibilitySharedActorState& ActorState = ActorStates.FindOrAdd(FActorModifierVisibilitySharedActorState(InActor));
70 Если (ActorState.ModifierStates.IsEmpty())
72   Вызывает ActorState.Save()
75 Объявляет — FActorModifierVisibilitySharedModifierState ModifierState(InModifierContext);
76 Если (!ActorState.ModifierStates.Contains(ModifierState))
78   Вызывает ModifierState.Save(InActor)
79   Вызывает ActorState.ModifierStates.Add(InModifierContext)
```

<a id="sym-827263"></a>

## UActorModifierVisibilityShared::RestoreActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 83 · function

```
void UActorModifierVisibilityShared::RestoreActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

AST · строки 83–106

```
85 Если (!IsValid(InActor))
87   Завершает вызов без значения
90 Если (FActorModifierVisibilitySharedActorState* ActorState = ActorStates.Find(FActorModifierVisibilitySharedActorState(InActor)))
92   Если (const FActorModifierVisibilitySharedModifierState* ActorModifierState = ActorState->ModifierStates.Find(FActorModifierVisibilitySharedModifierState(InModifierContext)))
95     Вызывает ActorModifierState->Restore(InActor)
96     Вызывает ActorState->ModifierStates.Remove(*ActorModifierState)
99     Если (ActorState->ModifierStates.IsEmpty())
101       Вызывает ActorState->Restore()
102       Вызывает ActorStates.Remove(*ActorState)
```

<a id="sym-827264"></a>

## UActorModifierVisibilityShared::FindActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 108 · function

```
FActorModifierVisibilitySharedActorState * UActorModifierVisibilityShared::FindActorState(AActor * InActor)
```

AST · строки 108–116

```
110 Если (!IsValid(InActor))
112   Возвращает nullptr
115 Возвращает ActorStates.Find(FActorModifierVisibilitySharedActorState(InActor))
```

<a id="sym-827265"></a>

## UActorModifierVisibilityShared::SetActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 118 · function

```
void UActorModifierVisibilityShared::SetActorVisibility(UActorModifierCoreBase * InModifierContext,AActor * InActor,bool bInHidden,bool bInRecurse,EActorModifierVisibilityActor InActorVisibility)
```

AST · строки 118–135

```
120 Если (!IsValid(InActor))
122   Завершает вызов без значения
125 Объявляет — TArray<AActor*> Actors { InActor };
127 Если (bInRecurse)
129   Объявляет — constexpr bool bResetArray = false;
130   Объявляет — constexpr bool bRecursivelyIncludeAttachedActors = true;
131   Вызывает InActor->GetAttachedActors(Actors, bResetArray, bRecursivelyIncludeAttachedActors)
134 Вызывает SetActorsVisibility(InModifierContext, Actors, bInHidden, InActorVisibility)
```

<a id="sym-827266"></a>

## UActorModifierVisibilityShared::SetActorsVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 137 · function

```
void UActorModifierVisibilityShared::SetActorsVisibility(UActorModifierCoreBase * InModifierContext,TArray<AActor * > InActors,bool bInHidden,EActorModifierVisibilityActor InActorVisibility)
```

AST · строки 137–168

```
139 Перебор — for (AActor* Actor : InActors)
141   Если (!Actor)
143     Переходит к следующей итерации — continue;
146   Вызывает SaveActorState(InModifierContext, Actor)
148   Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Visibility);
150   Ветка препроцессора — #if WITH_EDITOR
151     Если (EnumHasAnyFlags(InActorVisibility, EActorModifierVisibilityActor::Editor))
153       Если (Actor->IsTemporarilyHiddenInEditor() != bInHidden)
155         Вызывает Actor->SetIsTemporarilyHiddenInEditor(bInHidden)
160   Если (EnumHasAnyFlags(InActorVisibility, EActorModifierVisibilityActor::Game))
162     Если (Actor->IsHidden() != bInHidden)
164       Вызывает Actor->SetActorHiddenInGame(bInHidden)
```

<a id="sym-827267"></a>

## UActorModifierVisibilityShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 170 · function

```
void UActorModifierVisibilityShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<AActor * > * InActors)
```

AST · строки 170–216

```
172 Объявляет — const FActorModifierVisibilitySharedModifierState SearchModifierState(InModifierContext);
173 Объявляет — TSet<AActor*> LinkedModifierActors;
174 Объявляет — TSet<UActorModifierCoreBase*> LinkedActorModifiers;
176 Перебор — for (const FActorModifierVisibilitySharedActorState& ActorState : ActorStates)
178   Объявляет — AActor* Actor = ActorState.ActorWeak.Get();
179   Если (!Actor)
181     Переходит к следующей итерации — continue;
184   Если (!ActorState.ModifierStates.Contains(SearchModifierState))
186     Переходит к следующей итерации — continue;
189   Если (InActors && !InActors->Contains(Actor))
191     Переходит к следующей итерации — continue;
195   Вызывает LinkedModifierActors.Add(Actor)
198   Перебор — for (const FActorModifierVisibilitySharedModifierState& ModifierState : ActorState.ModifierStates)
200     Если (UActorModifierCoreBase* Modifier = ModifierState.ModifierWeak.Get())
202       Вызывает LinkedActorModifiers.Add(Modifier)
209 Объявляет — FActorModifierCoreScopedLock ModifiersLock(LinkedActorModifiers);
212 Перебор — for (AActor* Actor : LinkedModifierActors)
214   Вызывает RestoreActorState(InModifierContext, Actor)
```

<a id="sym-827268"></a>

## UActorModifierVisibilityShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 218 · function

```
void UActorModifierVisibilityShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 218–224

```
220 Объявляет — TSet<AActor*> Actors;
221 Вызывает Algo::Transform(InActors, Actors, [](const TWeakObjectPtr<AActor>& InActor)->AActor*{ return InActor.Get(); })
223 Вызывает RestoreActorsState(InModifierContext, &Actors)
```

<a id="sym-827269"></a>

## UActorModifierVisibilityShared::RestoreActorsState::__anon36588e290102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 221 · function

```
AActor * UActorModifierVisibilityShared::RestoreActorsState::__anon36588e290102(const TWeakObjectPtr<AActor>& InActor)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — []
221 Возвращает InActor.Get()
```

<a id="sym-827270"></a>

## UActorModifierVisibilityShared::IsActorStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 226 · function

```
bool UActorModifierVisibilityShared::IsActorStateSaved(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

AST · строки 226–234

```
228 Если (const FActorModifierVisibilitySharedActorState* ActorState = FindActorState(InActor))
230   Возвращает ActorState->ModifierStates.Contains(FActorModifierVisibilitySharedModifierState(InModifierContext))
233 Возвращает false
```

<a id="sym-827271"></a>

## UActorModifierVisibilityShared::IsActorsStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 236 · function

```
bool UActorModifierVisibilityShared::IsActorsStateSaved(UActorModifierCoreBase * InModifierContext)
```

AST · строки 236–249

```
238 Объявляет — const FActorModifierVisibilitySharedModifierState ModifierState(InModifierContext);
240 Перебор — for (const FActorModifierVisibilitySharedActorState& ActorState : ActorStates)
242   Если (ActorState.ModifierStates.Contains(ModifierState))
244     Возвращает true
248 Возвращает false
```

<a id="sym-827272"></a>

## UActorModifierVisibilityShared::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Shared/ActorModifierVisibilityShared.cpp, строка 251 · function

```
void UActorModifierVisibilityShared::PostLoad()
```

AST · строки 251–260

```
253 Вызывает Super::PostLoad()
256 Перебор — for (FActorModifierVisibilitySharedActorState& ActorState : ActorStates)
258   Вызывает ActorState.ModifierStates.Remove(FActorModifierVisibilitySharedModifierState(nullptr))
```

<a id="sym-827273"></a>

## UE::ActorModifier::ActorUtils::IsActorVisible

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 10 · function

```
bool UE::ActorModifier::ActorUtils::IsActorVisible(const AActor * InActor)
```

Границы Ctags · строки 10–29

```
12 Если (!InActor)
14   Возвращает false
17 Объявляет — const bool bIsActorVisible = !InActor->IsHidden();
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — const bool bIsActorVisibleInEditor = !InActor->IsTemporarilyHiddenInEditor();
21   Ветка препроцессора — #else
22     Объявляет — constexpr bool bIsActorVisibleInEditor = true;
26 Объявляет — const bool bIsRootComponentVisible = !InActor->GetRootComponent() || InActor->GetRootComponent()->IsVisible();
28 Возвращает bIsActorVisible && bIsActorVisibleInEditor && bIsRootComponentVisible
```

<a id="sym-827274"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 31 · function

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(const TSet<TWeakObjectPtr<AActor>> & InActors,const FTransform & InReferenceTransform,bool bInSkipHidden,bool bInTransformBox)
```

Границы Ctags · строки 31–77

```
33 Объявляет — FBox ActorsBounds = FBox(EForceInit::ForceInit);
34 Записывает в ActorsBounds.IsValid значение 0
36 Объявляет — FVector OrientedVerts[8];
38 Объявляет — FTransform AccumulatedTransform = InReferenceTransform;
40 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : InActors)
42   Объявляет — const AActor* Actor = ActorWeak.Get();
44   Если (!Actor)
46     Переходит к следующей итерации — continue;
49   Если (bInSkipHidden && !UE::ActorModifier::ActorUtils::IsActorVisible(Actor))
51     Переходит к следующей итерации — continue;
54   Объявляет — const FBox ActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(Actor);
56   Если (ActorBounds.IsValid > 0)
58     Объявляет — FTransform ActorTransform = Actor->GetTransform();
59     Вызывает ActorTransform.SetScale3D(FVector::OneVector)
61     Объявляет — const FOrientedBox OrientedBox = UE::ActorModifier::ActorUtils::GetOrientedBox(ActorBounds, ActorTransform);
63     Вызывает OrientedBox.CalcVertices(OrientedVerts)
65     Перебор — for (const FVector& OrientedVert : OrientedVerts)
67       Обновляет ActorsBounds операцией += с AccumulatedTransform.InverseTransformPositionNoScale(OrientedVert)
70     Записывает в ActorsBounds.IsValid значение 1
74 Вызывает AccumulatedTransform.SetScale3D(FVector::OneVector)
76 Возвращает bInTransformBox ? ActorsBounds.TransformBy(AccumulatedTransform) : ActorsBounds
```

<a id="sym-827275"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 79 · function

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(const TSet<TWeakObjectPtr<AActor>> & InActors,const FTransform & InReferenceTransform,bool bInSkipHidden)
```

Границы Ctags · строки 79–83

```
81 Объявляет — constexpr bool bTransformBox = true;
82 Возвращает GetActorsBounds(InActors, InReferenceTransform, bInSkipHidden, bTransformBox)
```

<a id="sym-827276"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 85 · function

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(AActor * InActor,bool bInIncludeChildren,bool bInSkipHidden)
```

Границы Ctags · строки 85–105

```
87 Если (!InActor)
89   Возвращает FBox()
92 Объявляет — TSet<TWeakObjectPtr<AActor>> AttachedModifyActors {InActor};
94 Если (bInIncludeChildren)
96   Объявляет — TArray<AActor*> AttachedActors;
97   Вызывает InActor->GetAttachedActors(AttachedActors, false, true)
98   Вызывает Algo::Transform(AttachedActors, AttachedModifyActors, [](AActor* InAttachedActor) { return InAttachedActor; })
104 Возвращает UE::ActorModifier::ActorUtils::GetActorsBounds(AttachedModifyActors, InActor->GetActorTransform(), bInSkipHidden)
```

<a id="sym-827277"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds::__anonb74ffe190102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 99 · function

```
UE::ActorModifier::ActorUtils::GetActorsBounds::__anonb74ffe190102(AActor* InAttachedActor)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — []
100 Возвращает InAttachedActor
```

<a id="sym-827278"></a>

## UE::ActorModifier::ActorUtils::GetActorBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 107 · function

```
FBox UE::ActorModifier::ActorUtils::GetActorBounds(const AActor * InActor)
```

Границы Ctags · строки 107–144

```
109 Объявляет — FBox Box(ForceInit);
110 Записывает в Box.IsValid значение 0
112 Если (!InActor || !InActor->GetRootComponent())
114   Возвращает Box
117 Объявляет — FTransform ActorToWorld = InActor->GetTransform();
118 Вызывает ActorToWorld.SetScale3D(FVector::OneVector)
119 Объявляет — const FTransform WorldToActor = ActorToWorld.Inverse();
121 Вызывает InActor->ForEachComponent<UPrimitiveComponent>(true, [&WorldToActor, &Box](const UPrimitiveComponent* InPrimitiveComponent) { if (!IsValid(InPrimitiveComponent)) { return; } #if WITH_EDITOR // Ignore Visualization Components, but don't consider them as failed components. if (InPrimitiveComponent->IsVisualizationComponent()) { return; } #endif const FTransform ComponentToActor = InPrimitiveComponent->GetComponentTransform() * WorldToActor; const FBox ComponentBox = InPrimitiveComponent->CalcBounds(ComponentToActor).GetBox(); Box += ComponentBox; Box.IsValid = 1; })
143 Возвращает Box
```

<a id="sym-827279"></a>

## UE::ActorModifier::ActorUtils::GetActorBounds::__anonb74ffe190202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 122 · function

```
UE::ActorModifier::ActorUtils::GetActorBounds::__anonb74ffe190202(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 122–141

```
121 Захват лямбды — [&WorldToActor, &Box]
123 Если (!IsValid(InPrimitiveComponent))
125   Завершает вызов без значения
128 Ветка препроцессора — #if WITH_EDITOR
130   Если (InPrimitiveComponent->IsVisualizationComponent())
132     Завершает вызов без значения
136 Объявляет — const FTransform ComponentToActor = InPrimitiveComponent->GetComponentTransform() * WorldToActor;
137 Объявляет — const FBox ComponentBox = InPrimitiveComponent->CalcBounds(ComponentToActor).GetBox();
139 Обновляет Box операцией += с ComponentBox
140 Записывает в Box.IsValid значение 1
```

<a id="sym-827280"></a>

## UE::ActorModifier::ActorUtils::GetVectorAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 146 · function

```
FVector UE::ActorModifier::ActorUtils::GetVectorAxis(int32 InAxis)
```

Границы Ctags · строки 146–166

```
148 Объявляет — FVector FollowedAxisVector = FVector::ZeroVector;
150 Если (EnumHasAnyFlags(static_cast<EActorModifierAxis>(InAxis), EActorModifierAxis::X))
152   Записывает в FollowedAxisVector.X значение 1
155 Если (EnumHasAnyFlags(static_cast<EActorModifierAxis>(InAxis), EActorModifierAxis::Y))
157   Записывает в FollowedAxisVector.Y значение 1
160 Если (EnumHasAnyFlags(static_cast<EActorModifierAxis>(InAxis), EActorModifierAxis::Z))
162   Записывает в FollowedAxisVector.Z значение 1
165 Возвращает FollowedAxisVector
```

<a id="sym-827281"></a>

## UE::ActorModifier::ActorUtils::IsAxisVectorEquals

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 168 · function

```
bool UE::ActorModifier::ActorUtils::IsAxisVectorEquals(const FVector & InVectorA,const FVector & InVectorB,int32 InCompareAxis)
```

Границы Ctags · строки 168–178

```
171 Объявляет — const FVector FollowedAxisVector = UE::ActorModifier::ActorUtils::GetVectorAxis(InCompareAxis);
172 Если ((InVectorA * FollowedAxisVector).Equals(InVectorB * FollowedAxisVector, 0.1))
174   Возвращает true
177 Возвращает false
```

<a id="sym-827282"></a>

## UE::ActorModifier::ActorUtils::GetOrientedBox

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 180 · function

```
FOrientedBox UE::ActorModifier::ActorUtils::GetOrientedBox(const FBox & InLocalBox,const FTransform & InWorldTransform)
```

Границы Ctags · строки 180–193

```
182 Объявляет — FOrientedBox OutOrientedBox;
183 Записывает в OutOrientedBox.Center значение InWorldTransform.TransformPosition(InLocalBox.GetCenter())
185 Записывает в OutOrientedBox.AxisX значение InWorldTransform.TransformVector(FVector::UnitX())
186 Записывает в OutOrientedBox.AxisY значение InWorldTransform.TransformVector(FVector::UnitY())
187 Записывает в OutOrientedBox.AxisZ значение InWorldTransform.TransformVector(FVector::UnitZ())
189 Записывает в OutOrientedBox.ExtentX значение (InLocalBox.Max.X - InLocalBox.Min.X) / 2.f
190 Записывает в OutOrientedBox.ExtentY значение (InLocalBox.Max.Y - InLocalBox.Min.Y) / 2.f
191 Записывает в OutOrientedBox.ExtentZ значение (InLocalBox.Max.Z - InLocalBox.Min.Z) / 2.f
192 Возвращает OutOrientedBox
```

<a id="sym-827283"></a>

## UE::ActorModifier::ActorUtils::FindLookAtRotation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Private/Utilities/ActorModifierActorUtils.cpp, строка 195 · function

```
FRotator UE::ActorModifier::ActorUtils::FindLookAtRotation(const FVector & InEyePosition,const FVector & InTargetPosition,EActorModifierAxis InAxis,bool bInFlipAxis)
```

Границы Ctags · строки 195–228

```
197 Объявляет — const FVector Direction = bInFlipAxis ? (InEyePosition - InTargetPosition).GetSafeNormal() : (InTargetPosition - InEyePosition).GetSafeNormal();
199 Если (Direction.IsNearlyZero())
201   Возвращает FRotator::ZeroRotator
204 Объявляет — const FRotator BaseRotation = Direction.Rotation();
206 Объявляет — FQuat AxisQuat;
207 Выбор ветви — switch (InAxis)
209   Ветка EActorModifierAxis::X
210     Записывает в AxisQuat значение FQuat::Identity
211     Выходит из ближайшего цикла или switch — break;
213   Ветка EActorModifierAxis::Y
214     Записывает в AxisQuat значение FQuat(FVector::ZAxisVector, FMath::DegreesToRadians(-90.0f))
215     Выходит из ближайшего цикла или switch — break;
217   Ветка EActorModifierAxis::Z
218     Записывает в AxisQuat значение FQuat(FVector::YAxisVector, FMath::DegreesToRadians(90.0f))
219     Выходит из ближайшего цикла или switch — break;
221   Ветка default
222     Возвращает FRotator::ZeroRotator
225 Объявляет — const FQuat FinalQuat = BaseRotation.Quaternion() * AxisQuat;
227 Возвращает FinalQuat.Rotator()
```

<a id="sym-827284"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 16 · prototype

```
ENUM_CLASS_FLAGS(EActorModifierAxis)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-827285"></a>

## FActorModifierAnchorAlignment::FActorModifierAnchorAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 74 · function

```
FActorModifierAnchorAlignment::FActorModifierAnchorAlignment()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-827286"></a>

## FActorModifierAnchorAlignment::FActorModifierAnchorAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 75 · function

```
FActorModifierAnchorAlignment::FActorModifierAnchorAlignment(const EActorModifierHorizontalAlignment InHorizontal,const EActorModifierVerticalAlignment InVertical,const EActorModifierDepthAlignment InDepth)
```

AST · строки 75–77

```
76 Инициализирует — : Horizontal(InHorizontal), Vertical(InVertical), Depth(InDepth)
77 Пустое тело функции.
```

<a id="sym-827287"></a>

## FActorModifierAnchorAlignment::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 79 · function

```
bool FActorModifierAnchorAlignment::operator ==(const FActorModifierAnchorAlignment & Other) const
```

AST · строки 79–82

```
81 Возвращает Horizontal == Other.Horizontal && Vertical == Other.Vertical && Depth == Other.Depth
```

<a id="sym-827288"></a>

## FActorModifierAnchorAlignment::IsHorizontalMatch

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 84 · function

```
bool FActorModifierAnchorAlignment::IsHorizontalMatch(const FActorModifierAnchorAlignment & Other) const
```

Результат определяет оператор == для левого операнда Horizontal и правого операнда Other.Horizontal.

AST · строки 84–84

```
84 Возвращает Horizontal == Other.Horizontal
```

<a id="sym-827289"></a>

## FActorModifierAnchorAlignment::IsVerticalMatch

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 85 · function

```
bool FActorModifierAnchorAlignment::IsVerticalMatch(const FActorModifierAnchorAlignment & Other) const
```

Результат определяет оператор == для левого операнда Vertical и правого операнда Other.Vertical.

AST · строки 85–85

```
85 Возвращает Vertical == Other.Vertical
```

<a id="sym-827290"></a>

## FActorModifierAnchorAlignment::IsDepthMatch

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 86 · function

```
bool FActorModifierAnchorAlignment::IsDepthMatch(const FActorModifierAnchorAlignment & Other) const
```

Результат определяет оператор == для левого операнда Depth и правого операнда Other.Depth.

AST · строки 86–86

```
86 Возвращает Depth == Other.Depth
```

<a id="sym-827291"></a>

## FActorModifierAnchorAlignment::LocalBoundsOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/ActorModifierTypes.h, строка 89 · prototype

```
FVector FActorModifierAnchorAlignment::LocalBoundsOffset(const FBox & InBounds,const bool bInInverted=false) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827186)

Комментарий исходника

```
Returns a point on the bounds extent determined by the alignment properties of the structure.
```

<a id="sym-827292"></a>

## IActorModifierRenderStateUpdateHandler::GetRenderStateDirtyEventTypes

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 29 · function

```
UE::ActorModifierCore::ERenderStateDirtyReason IActorModifierRenderStateUpdateHandler::GetRenderStateDirtyEventTypes() const
```

AST · строки 29–32

```
31 Возвращает UE::ActorModifierCore::ERenderStateDirtyReason::All
```

<a id="sym-827293"></a>

## IActorModifierRenderStateUpdateHandler::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 35 · prototype

```
void IActorModifierRenderStateUpdateHandler::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827294"></a>

## IActorModifierRenderStateUpdateHandler::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 38 · prototype

```
void IActorModifierRenderStateUpdateHandler::OnActorVisibilityChanged(AActor * InActor)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827295"></a>

## FActorModifierRenderStateUpdateExtension::FActorModifierRenderStateUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 49 · prototype

```
FActorModifierRenderStateUpdateExtension::FActorModifierRenderStateUpdateExtension(TNotNull<IActorModifierRenderStateUpdateHandler * > InExtensionHandler)
```

[Разбор связанной реализации](symbols-0828.md#sym-827190)

<a id="sym-827296"></a>

## FActorModifierRenderStateUpdateExtension::TrackActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 52 · prototype

```
void FActorModifierRenderStateUpdateExtension::TrackActorVisibility(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827191)

Комментарий исходника

```
Adds an actor to track for visibility
```

<a id="sym-827297"></a>

## FActorModifierRenderStateUpdateExtension::UntrackActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 55 · prototype

```
void FActorModifierRenderStateUpdateExtension::UntrackActorVisibility(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827192)

Комментарий исходника

```
Removes a tracked actor for visibility
```

<a id="sym-827298"></a>

## FActorModifierRenderStateUpdateExtension::IsActorVisibilityTracked

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 58 · prototype

```
bool FActorModifierRenderStateUpdateExtension::IsActorVisibilityTracked(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827193)

Комментарий исходника

```
Checks if actor is tracked for visibility
```

<a id="sym-827299"></a>

## FActorModifierRenderStateUpdateExtension::SetTrackedActorsVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 61 · prototype

```
void FActorModifierRenderStateUpdateExtension::SetTrackedActorsVisibility(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827194)

Комментарий исходника

```
Sets current tracked actors, removes any actors not included
```

<a id="sym-827300"></a>

## FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 64 · prototype

```
void FActorModifierRenderStateUpdateExtension::SetTrackedActorVisibility(AActor * InActor,bool bInIncludeChildren)
```

[Разбор связанной реализации](symbols-0828.md#sym-827195)

Комментарий исходника

```
Sets current tracked actors with actor and its children, removes any actors not included
```

<a id="sym-827301"></a>

## FActorModifierRenderStateUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 68 · prototype

```
void FActorModifierRenderStateUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827197)

Комментарий исходника

```
~ Begin FActorModifierCoreExtension
```

<a id="sym-827302"></a>

## FActorModifierRenderStateUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 69 · prototype

```
void FActorModifierRenderStateUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827198)

<a id="sym-827303"></a>

## FActorModifierRenderStateUpdateExtension::OnRenderStateDirty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 73 · prototype

```
void FActorModifierRenderStateUpdateExtension::OnRenderStateDirty(UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827199)

<a id="sym-827304"></a>

## FActorModifierRenderStateUpdateExtension::BindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 75 · prototype

```
void FActorModifierRenderStateUpdateExtension::BindDelegate()
```

[Разбор связанной реализации](symbols-0828.md#sym-827201)

<a id="sym-827305"></a>

## FActorModifierRenderStateUpdateExtension::UnbindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierRenderStateUpdateExtension.h, строка 76 · prototype

```
void FActorModifierRenderStateUpdateExtension::UnbindDelegate()
```

[Разбор связанной реализации](symbols-0828.md#sym-827202)

<a id="sym-827306"></a>

## FActorModifierSceneTreeActor::FActorModifierSceneTreeActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 35 · prototype

```
FActorModifierSceneTreeActor::FActorModifierSceneTreeActor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-827307"></a>

## FActorModifierSceneTreeActor::FActorModifierSceneTreeActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 37 · function

```
FActorModifierSceneTreeActor::FActorModifierSceneTreeActor(AActor * InActor)
```

AST · строки 37–40

```
38 Инициализирует — : ReferenceContainer(EActorModifierReferenceContainer::Other) , ReferenceActorWeak(InActor)
40 Пустое тело функции.
```

<a id="sym-827308"></a>

## FActorModifierSceneTreeActor::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 54 · function

```
bool FActorModifierSceneTreeActor::operator ==(const FActorModifierSceneTreeActor & InOther) const
```

AST · строки 54–59

```
56 Возвращает ReferenceContainer == InOther.ReferenceContainer && ReferenceActorWeak == InOther.ReferenceActorWeak && bSkipHiddenActors == InOther.bSkipHiddenActors
```

<a id="sym-827309"></a>

## FActorModifierSceneTreeActor::GetLocalActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 61 · function

```
AActor * FActorModifierSceneTreeActor::GetLocalActor() const
```

Возвращает результат LocalActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LocalActorWeak.Get()
```

<a id="sym-827310"></a>

## IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 100 · prototype

```
void IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827311"></a>

## IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 102 · prototype

```
void IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827312"></a>

## IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 104 · prototype

```
void IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827313"></a>

## IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 106 · prototype

```
void IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827314"></a>

## IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 108 · prototype

```
void IActorModifierSceneTreeUpdateHandler::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827315"></a>

## IActorModifierSceneTreeCustomResolver::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 115 · prototype

```
IActorModifierSceneTreeCustomResolver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorHierarchyChanged,AActor *)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorHierarchyChanged,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-827316"></a>

## IActorModifierSceneTreeCustomResolver::Activate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 119 · prototype

```
void IActorModifierSceneTreeCustomResolver::Activate()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827317"></a>

## IActorModifierSceneTreeCustomResolver::Deactivate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 120 · prototype

```
void IActorModifierSceneTreeCustomResolver::Deactivate()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827318"></a>

## IActorModifierSceneTreeCustomResolver::GetDirectChildrenActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 121 · prototype

```
bool IActorModifierSceneTreeCustomResolver::GetDirectChildrenActor(AActor * InActor,TArray<AActor * > & OutActors) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827319"></a>

## IActorModifierSceneTreeCustomResolver::GetRootActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 122 · prototype

```
bool IActorModifierSceneTreeCustomResolver::GetRootActors(ULevel * InLevel,TArray<AActor * > & OutActors) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827320"></a>

## IActorModifierSceneTreeCustomResolver::OnActorHierarchyChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 123 · prototype

```
FOnActorHierarchyChanged::RegistrationType & IActorModifierSceneTreeCustomResolver::OnActorHierarchyChanged()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827321"></a>

## FActorModifierSceneTreeUpdateExtension::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 133 · function

```
FActorModifierSceneTreeUpdateExtension::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IActorModifierSceneTreeCustomResolver>,FOnGetSceneTreeResolver,ULevel *)
```

Границы Ctags · строки 133–137

```
136 Возвращает OnGetSceneTreeResolverDelegate
```

<a id="sym-827322"></a>

## FActorModifierSceneTreeUpdateExtension::FActorModifierSceneTreeUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 139 · prototype

```
FActorModifierSceneTreeUpdateExtension::FActorModifierSceneTreeUpdateExtension(IActorModifierSceneTreeUpdateHandler * InExtensionHandler)
```

[Разбор связанной реализации](symbols-0828.md#sym-827203)

<a id="sym-827323"></a>

## FActorModifierSceneTreeUpdateExtension::TrackSceneTree

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 141 · prototype

```
void FActorModifierSceneTreeUpdateExtension::TrackSceneTree(int32 InTrackedActorIdx,FActorModifierSceneTreeActor * InTrackedActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827204)

<a id="sym-827324"></a>

## FActorModifierSceneTreeUpdateExtension::UntrackSceneTree

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 142 · prototype

```
void FActorModifierSceneTreeUpdateExtension::UntrackSceneTree(int32 InTrackedActorIdx)
```

[Разбор связанной реализации](symbols-0828.md#sym-827205)

<a id="sym-827325"></a>

## FActorModifierSceneTreeUpdateExtension::GetTrackedActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 143 · prototype

```
FActorModifierSceneTreeActor * FActorModifierSceneTreeUpdateExtension::GetTrackedActor(int32 InTrackedActorIdx) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827206)

<a id="sym-827326"></a>

## FActorModifierSceneTreeUpdateExtension::CheckTrackedActorsUpdate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 145 · prototype

```
void FActorModifierSceneTreeUpdateExtension::CheckTrackedActorsUpdate() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827207)

<a id="sym-827327"></a>

## FActorModifierSceneTreeUpdateExtension::CheckTrackedActorUpdate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 146 · prototype

```
void FActorModifierSceneTreeUpdateExtension::CheckTrackedActorUpdate(int32 InIdx) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827225)

<a id="sym-827328"></a>

## FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 148 · prototype

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetDirectChildrenActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827218)

<a id="sym-827329"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionInitialized

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 152 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionInitialized()
```

[Разбор связанной реализации](symbols-0828.md#sym-827208)

Комментарий исходника

```
~ Begin FActorModifierCoreExtension
```

<a id="sym-827330"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 153 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827209)

<a id="sym-827331"></a>

## FActorModifierSceneTreeUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 154 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827210)

<a id="sym-827332"></a>

## FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 157 · prototype

```
TSet<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetChildrenActorsRecursive(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827216)

<a id="sym-827333"></a>

## FActorModifierSceneTreeUpdateExtension::GetParentActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 158 · prototype

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetParentActors(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827220)

<a id="sym-827334"></a>

## FActorModifierSceneTreeUpdateExtension::GetReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 159 · prototype

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetReferenceActors(const FActorModifierSceneTreeActor * InReferenceActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827221)

<a id="sym-827335"></a>

## FActorModifierSceneTreeUpdateExtension::GetRootActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 160 · prototype

```
TArray<TWeakObjectPtr<AActor>> FActorModifierSceneTreeUpdateExtension::GetRootActors(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827223)

<a id="sym-827336"></a>

## FActorModifierSceneTreeUpdateExtension::OnRefreshTrackedActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 165 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnRefreshTrackedActors(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827211)

<a id="sym-827337"></a>

## FActorModifierSceneTreeUpdateExtension::OnRenderStateDirty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 167 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnRenderStateDirty(UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827212)

<a id="sym-827338"></a>

## FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 168 · prototype

```
void FActorModifierSceneTreeUpdateExtension::OnWorldActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827213)

<a id="sym-827339"></a>

## FActorModifierSceneTreeUpdateExtension::IsSameActorArray

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierSceneTreeUpdateExtension.h, строка 170 · prototype

```
bool FActorModifierSceneTreeUpdateExtension::IsSameActorArray(const TArray<TWeakObjectPtr<AActor>> & InPreviousActorWeak,const TArray<TWeakObjectPtr<AActor>> & InNewActorWeak) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827215)

<a id="sym-827340"></a>

## IActorModifierTransformUpdateHandler::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 22 · prototype

```
void IActorModifierTransformUpdateHandler::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-827341"></a>

## FActorModifierTransformUpdateExtension::FActorModifierTransformUpdateExtension

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 33 · prototype

```
FActorModifierTransformUpdateExtension::FActorModifierTransformUpdateExtension(IActorModifierTransformUpdateHandler * InExtensionHandler)
```

[Разбор связанной реализации](symbols-0828.md#sym-827226)

<a id="sym-827342"></a>

## FActorModifierTransformUpdateExtension::TrackActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 35 · prototype

```
void FActorModifierTransformUpdateExtension::TrackActor(AActor * InActor,bool bInReset)
```

[Разбор связанной реализации](symbols-0828.md#sym-827227)

<a id="sym-827343"></a>

## FActorModifierTransformUpdateExtension::UntrackActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 36 · prototype

```
void FActorModifierTransformUpdateExtension::UntrackActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827228)

<a id="sym-827344"></a>

## FActorModifierTransformUpdateExtension::TrackActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 38 · prototype

```
void FActorModifierTransformUpdateExtension::TrackActors(const TSet<TWeakObjectPtr<AActor>> & InActors,bool bInReset)
```

[Разбор связанной реализации](symbols-0828.md#sym-827229)

<a id="sym-827345"></a>

## FActorModifierTransformUpdateExtension::UntrackActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 39 · prototype

```
void FActorModifierTransformUpdateExtension::UntrackActors(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827230)

<a id="sym-827346"></a>

## FActorModifierTransformUpdateExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 43 · prototype

```
void FActorModifierTransformUpdateExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827231)

Комментарий исходника

```
~ Begin FActorModifierCoreExtension
```

<a id="sym-827347"></a>

## FActorModifierTransformUpdateExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 44 · prototype

```
void FActorModifierTransformUpdateExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827232)

<a id="sym-827348"></a>

## FActorModifierTransformUpdateExtension::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 48 · prototype

```
void FActorModifierTransformUpdateExtension::OnTransformUpdated(USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InType)
```

[Разбор связанной реализации](symbols-0828.md#sym-827233)

<a id="sym-827349"></a>

## FActorModifierTransformUpdateExtension::BindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 50 · prototype

```
void FActorModifierTransformUpdateExtension::BindDelegate(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827234)

<a id="sym-827350"></a>

## FActorModifierTransformUpdateExtension::UnbindDelegate

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Extensions/ActorModifierTransformUpdateExtension.h, строка 51 · prototype

```
void FActorModifierTransformUpdateExtension::UnbindDelegate(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827235)

<a id="sym-827351"></a>

## UActorModifierArrangeBaseModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 24 · prototype

```
void UActorModifierArrangeBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827236)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827352"></a>

## UActorModifierArrangeBaseModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 25 · prototype

```
void UActorModifierArrangeBaseModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827237)

<a id="sym-827353"></a>

## UActorModifierArrangeBaseModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 26 · prototype

```
void UActorModifierArrangeBaseModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827238)

<a id="sym-827354"></a>

## UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 30 · prototype

```
void UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827239)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-827355"></a>

## UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 31 · prototype

```
void UActorModifierArrangeBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827240)

<a id="sym-827356"></a>

## UActorModifierArrangeBaseModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 35 · function

```
void UActorModifierArrangeBaseModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-827357"></a>

## UActorModifierArrangeBaseModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 36 · function

```
void UActorModifierArrangeBaseModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-827358"></a>

## UActorModifierArrangeBaseModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierArrangeBaseModifier.h, строка 40 · function

```
void UActorModifierArrangeBaseModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-827359"></a>

## UActorModifierAttachmentBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 22 · prototype

```
void UActorModifierAttachmentBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827241)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827360"></a>

## UActorModifierAttachmentBaseModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 23 · prototype

```
void UActorModifierAttachmentBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827243)

<a id="sym-827361"></a>

## UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 27 · function

```
void UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-827362"></a>

## UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 28 · function

```
void UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-827363"></a>

## UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 29 · function

```
void UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-827364"></a>

## UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 30 · function

```
void UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-827365"></a>

## UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Modifiers/ActorModifierAttachmentBaseModifier.h, строка 31 · function

```
void UActorModifierAttachmentBaseModifier::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-827366"></a>

## FActorModifierTransformSharedModifierState::FActorModifierTransformSharedModifierState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 31 · function

```
FActorModifierTransformSharedModifierState::FActorModifierTransformSharedModifierState()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-827367"></a>

## FActorModifierTransformSharedModifierState::FActorModifierTransformSharedModifierState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 32 · function

```
FActorModifierTransformSharedModifierState::FActorModifierTransformSharedModifierState(UActorModifierCoreBase * InModifier)
```

AST · строки 32–34

```
33 Инициализирует — : ModifierWeak(InModifier)
34 Пустое тело функции.
```

<a id="sym-827368"></a>

## FActorModifierTransformSharedModifierState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 37 · prototype

```
void FActorModifierTransformSharedModifierState::Save(const AActor * InActor,EActorModifierTransformSharedState InSaveState)
```

[Разбор связанной реализации](symbols-0828.md#sym-827244)

Комментарий исходника

```
Save this modifier state if valid
```

<a id="sym-827369"></a>

## FActorModifierTransformSharedModifierState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 40 · prototype

```
void FActorModifierTransformSharedModifierState::Restore(AActor * InActor,EActorModifierTransformSharedState InRestoreState)
```

[Разбор связанной реализации](symbols-0828.md#sym-827245)

Комментарий исходника

```
Restore this modifier state if valid
```

<a id="sym-827370"></a>

## GetTypeHash

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 42 · function

```
uint32 GetTypeHash(const FActorModifierTransformSharedModifierState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ModifierWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetTypeHash(InItem.ModifierWeak)
```

<a id="sym-827371"></a>

## FActorModifierTransformSharedModifierState::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 47 · function

```
bool FActorModifierTransformSharedModifierState::operator ==(const FActorModifierTransformSharedModifierState & Other) const
```

Результат определяет оператор == для левого операнда ModifierWeak и правого операнда Other.ModifierWeak.

AST · строки 47–50

```
49 Возвращает ModifierWeak == Other.ModifierWeak
```

<a id="sym-827372"></a>

## FActorModifierTransformSharedActorState::FActorModifierTransformSharedActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 70 · function

```
FActorModifierTransformSharedActorState::FActorModifierTransformSharedActorState()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-827373"></a>

## FActorModifierTransformSharedActorState::FActorModifierTransformSharedActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 71 · function

```
FActorModifierTransformSharedActorState::FActorModifierTransformSharedActorState(AActor * InActor)
```

AST · строки 71–73

```
72 Инициализирует — : ActorWeak(InActor)
73 Пустое тело функции.
```

<a id="sym-827374"></a>

## FActorModifierTransformSharedActorState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 76 · prototype

```
void FActorModifierTransformSharedActorState::Save(EActorModifierTransformSharedState InSaveState)
```

[Разбор связанной реализации](symbols-0828.md#sym-827246)

Комментарий исходника

```
Save this actor state if valid
```

<a id="sym-827375"></a>

## FActorModifierTransformSharedActorState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 79 · prototype

```
void FActorModifierTransformSharedActorState::Restore(EActorModifierTransformSharedState InRestoreState)
```

[Разбор связанной реализации](symbols-0828.md#sym-827247)

Комментарий исходника

```
Restore this actor state if valid
```

<a id="sym-827376"></a>

## GetTypeHash

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 81 · function

```
uint32 GetTypeHash(const FActorModifierTransformSharedActorState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetTypeHash(InItem.ActorWeak)
```

<a id="sym-827377"></a>

## FActorModifierTransformSharedActorState::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 86 · function

```
bool FActorModifierTransformSharedActorState::operator ==(const FActorModifierTransformSharedActorState & Other) const
```

Результат определяет оператор == для левого операнда ActorWeak и правого операнда Other.ActorWeak.

AST · строки 86–89

```
88 Возвращает ActorWeak == Other.ActorWeak
```

<a id="sym-827378"></a>

## UActorModifierTransformShared::SaveActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 121 · prototype

```
void UActorModifierTransformShared::SaveActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor,EActorModifierTransformSharedState InSaveState=EActorModifierTransformSharedState::All)
```

[Разбор связанной реализации](symbols-0828.md#sym-827248)

Комментарий исходника

```
Save actor state, adds it if it is not tracked
```

<a id="sym-827379"></a>

## UActorModifierTransformShared::RestoreActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 124 · prototype

```
void UActorModifierTransformShared::RestoreActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor,EActorModifierTransformSharedState InRestoreState=EActorModifierTransformSharedState::All)
```

[Разбор связанной реализации](symbols-0828.md#sym-827249)

Комментарий исходника

```
Restore actor state, removes it if no other modifier track that actor state
```

<a id="sym-827380"></a>

## UActorModifierTransformShared::FindActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 127 · prototype

```
FActorModifierTransformSharedActorState * UActorModifierTransformShared::FindActorState(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827250)

Комментарий исходника

```
Get the actor state for a specific actor
```

<a id="sym-827381"></a>

## UActorModifierTransformShared::FindActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 130 · prototype

```
TSet<FActorModifierTransformSharedActorState * > UActorModifierTransformShared::FindActorsState(UActorModifierCoreBase * InModifierContext)
```

[Разбор связанной реализации](symbols-0828.md#sym-827251)

Комментарий исходника

```
Get all actor state related to a modifier
```

<a id="sym-827382"></a>

## UActorModifierTransformShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 133 · prototype

```
void UActorModifierTransformShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<AActor * > * InActors=nullptr,EActorModifierTransformSharedState InRestoreState=EActorModifierTransformSharedState::All)
```

[Разбор связанной реализации](symbols-0828.md#sym-827252)

Комментарий исходника

```
Restore all actors states linked to this modifier
```

<a id="sym-827383"></a>

## UActorModifierTransformShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 136 · prototype

```
void UActorModifierTransformShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<TWeakObjectPtr<AActor>> & InActors,EActorModifierTransformSharedState InRestoreState=EActorModifierTransformSharedState::All)
```

[Разбор связанной реализации](symbols-0828.md#sym-827253)

Комментарий исходника

```
Restore all specified actors linked to this modifier
```

<a id="sym-827384"></a>

## UActorModifierTransformShared::IsActorStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 139 · prototype

```
bool UActorModifierTransformShared::IsActorStateSaved(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827255)

Комментарий исходника

```
Returns true, if this modifier is tracking this actor
```

<a id="sym-827385"></a>

## UActorModifierTransformShared::IsActorsStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 142 · prototype

```
bool UActorModifierTransformShared::IsActorsStateSaved(UActorModifierCoreBase * InModifierContext)
```

[Разбор связанной реализации](symbols-0828.md#sym-827256)

Комментарий исходника

```
Returns true, if this modifier is tracking any actor
```

<a id="sym-827386"></a>

## UActorModifierTransformShared::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierTransformShared.h, строка 146 · prototype

```
void UActorModifierTransformShared::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827257)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827387"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(EActorModifierVisibilityActor)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-827388"></a>

## FActorModifierVisibilitySharedModifierState::FActorModifierVisibilitySharedModifierState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 27 · function

```
FActorModifierVisibilitySharedModifierState::FActorModifierVisibilitySharedModifierState()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-827389"></a>

## FActorModifierVisibilitySharedModifierState::FActorModifierVisibilitySharedModifierState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 28 · function

```
FActorModifierVisibilitySharedModifierState::FActorModifierVisibilitySharedModifierState(UActorModifierCoreBase * InModifier)
```

AST · строки 28–30

```
29 Инициализирует — : ModifierWeak(InModifier)
30 Пустое тело функции.
```

<a id="sym-827390"></a>

## FActorModifierVisibilitySharedModifierState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 33 · prototype

```
void FActorModifierVisibilitySharedModifierState::Save(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827258)

Комментарий исходника

```
Save this modifier state if valid
```

<a id="sym-827391"></a>

## FActorModifierVisibilitySharedModifierState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 36 · prototype

```
void FActorModifierVisibilitySharedModifierState::Restore(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827259)

Комментарий исходника

```
Restore this modifier state if valid
```

<a id="sym-827392"></a>

## GetTypeHash

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 38 · function

```
uint32 GetTypeHash(const FActorModifierVisibilitySharedModifierState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ModifierWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetTypeHash(InItem.ModifierWeak)
```

<a id="sym-827393"></a>

## FActorModifierVisibilitySharedModifierState::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 43 · function

```
bool FActorModifierVisibilitySharedModifierState::operator ==(const FActorModifierVisibilitySharedModifierState & Other) const
```

Результат определяет оператор == для левого операнда ModifierWeak и правого операнда Other.ModifierWeak.

AST · строки 43–46

```
45 Возвращает ModifierWeak == Other.ModifierWeak
```

<a id="sym-827394"></a>

## FActorModifierVisibilitySharedActorState::FActorModifierVisibilitySharedActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 67 · function

```
FActorModifierVisibilitySharedActorState::FActorModifierVisibilitySharedActorState()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-827395"></a>

## FActorModifierVisibilitySharedActorState::FActorModifierVisibilitySharedActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 68 · function

```
FActorModifierVisibilitySharedActorState::FActorModifierVisibilitySharedActorState(AActor * InActor)
```

AST · строки 68–70

```
69 Инициализирует — : ActorWeak(InActor)
70 Пустое тело функции.
```

<a id="sym-827396"></a>

## FActorModifierVisibilitySharedActorState::Save

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 73 · prototype

```
void FActorModifierVisibilitySharedActorState::Save()
```

[Разбор связанной реализации](symbols-0828.md#sym-827260)

Комментарий исходника

```
Save this actor state if valid
```

<a id="sym-827397"></a>

## FActorModifierVisibilitySharedActorState::Restore

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 76 · prototype

```
void FActorModifierVisibilitySharedActorState::Restore() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827261)

Комментарий исходника

```
Restore this actor state if valid
```

<a id="sym-827398"></a>

## GetTypeHash

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 78 · function

```
uint32 GetTypeHash(const FActorModifierVisibilitySharedActorState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetTypeHash(InItem.ActorWeak)
```

<a id="sym-827399"></a>

## FActorModifierVisibilitySharedActorState::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 83 · function

```
bool FActorModifierVisibilitySharedActorState::operator ==(const FActorModifierVisibilitySharedActorState & Other) const
```

Результат определяет оператор == для левого операнда ActorWeak и правого операнда Other.ActorWeak.

AST · строки 83–86

```
85 Возвращает ActorWeak == Other.ActorWeak
```

<a id="sym-827400"></a>

## UActorModifierVisibilityShared::SaveActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 120 · prototype

```
void UActorModifierVisibilityShared::SaveActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827262)

Комментарий исходника

```
Watch actor state, adds it if it is not tracked
```

<a id="sym-827401"></a>

## UActorModifierVisibilityShared::RestoreActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 123 · prototype

```
void UActorModifierVisibilityShared::RestoreActorState(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827263)

Комментарий исходника

```
Unwatch actor state, removes it if no other modifier track that actor state
```

<a id="sym-827402"></a>

## UActorModifierVisibilityShared::FindActorState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 126 · prototype

```
FActorModifierVisibilitySharedActorState * UActorModifierVisibilityShared::FindActorState(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827264)

Комментарий исходника

```
Gather original state before any modifier is applied if there is one
```

<a id="sym-827403"></a>

## UActorModifierVisibilityShared::SetActorVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 129 · prototype

```
void UActorModifierVisibilityShared::SetActorVisibility(UActorModifierCoreBase * InModifierContext,AActor * InActor,bool bInHidden,bool bInRecurse=false,EActorModifierVisibilityActor InActorVisibility=EActorModifierVisibilityActor::GameAndEditor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827265)

Комментарий исходника

```
Set actor visibility in game or editor and recurse, tracks original state if not tracked
```

<a id="sym-827404"></a>

## UActorModifierVisibilityShared::SetActorsVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 132 · prototype

```
void UActorModifierVisibilityShared::SetActorsVisibility(UActorModifierCoreBase * InModifierContext,TArray<AActor * > InActors,bool bInHidden,EActorModifierVisibilityActor InActorVisibility=EActorModifierVisibilityActor::GameAndEditor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827266)

Комментарий исходника

```
Set actors visibility in game or editor, tracks original state if not tracked
```

<a id="sym-827405"></a>

## UActorModifierVisibilityShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 135 · prototype

```
void UActorModifierVisibilityShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<AActor * > * InActors=nullptr)
```

[Разбор связанной реализации](symbols-0828.md#sym-827267)

Комментарий исходника

```
Unwatch all actors states linked to this modifier
```

<a id="sym-827406"></a>

## UActorModifierVisibilityShared::RestoreActorsState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 137 · prototype

```
void UActorModifierVisibilityShared::RestoreActorsState(UActorModifierCoreBase * InModifierContext,const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827268)

<a id="sym-827407"></a>

## UActorModifierVisibilityShared::IsActorStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 140 · prototype

```
bool UActorModifierVisibilityShared::IsActorStateSaved(UActorModifierCoreBase * InModifierContext,AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827270)

Комментарий исходника

```
Returns true, if this modifier is tracking this actor
```

<a id="sym-827408"></a>

## UActorModifierVisibilityShared::IsActorsStateSaved

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 143 · prototype

```
bool UActorModifierVisibilityShared::IsActorsStateSaved(UActorModifierCoreBase * InModifierContext)
```

[Разбор связанной реализации](symbols-0828.md#sym-827271)

Комментарий исходника

```
Returns true, if this modifier is tracking any actor
```

<a id="sym-827409"></a>

## UActorModifierVisibilityShared::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Shared/ActorModifierVisibilityShared.h, строка 147 · prototype

```
void UActorModifierVisibilityShared::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827272)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827410"></a>

## UE::ActorModifier::ActorUtils::IsActorVisible

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 17 · prototype

```
bool UE::ActorModifier::ActorUtils::IsActorVisible(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827273)

Комментарий исходника

```
Rendering
```

<a id="sym-827411"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 20 · prototype

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(const TSet<TWeakObjectPtr<AActor>> & InActors,const FTransform & InReferenceTransform,bool bInSkipHidden,bool bInTransformBox)
```

[Разбор связанной реализации](symbols-0828.md#sym-827274)

Комментарий исходника

```
Layout
```

<a id="sym-827412"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 21 · prototype

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(const TSet<TWeakObjectPtr<AActor>> & InActors,const FTransform & InReferenceTransform,bool bInSkipHidden=false)
```

[Разбор связанной реализации](symbols-0828.md#sym-827275)

<a id="sym-827413"></a>

## UE::ActorModifier::ActorUtils::GetActorsBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 22 · prototype

```
FBox UE::ActorModifier::ActorUtils::GetActorsBounds(AActor * InActor,bool bInIncludeChildren,bool bInSkipHidden=false)
```

[Разбор связанной реализации](symbols-0828.md#sym-827276)

<a id="sym-827414"></a>

## UE::ActorModifier::ActorUtils::GetActorBounds

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 23 · prototype

```
FBox UE::ActorModifier::ActorUtils::GetActorBounds(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827278)

<a id="sym-827415"></a>

## UE::ActorModifier::ActorUtils::GetVectorAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 24 · prototype

```
FVector UE::ActorModifier::ActorUtils::GetVectorAxis(int32 InAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827280)

<a id="sym-827416"></a>

## UE::ActorModifier::ActorUtils::IsAxisVectorEquals

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 25 · prototype

```
bool UE::ActorModifier::ActorUtils::IsAxisVectorEquals(const FVector & InVectorA,const FVector & InVectorB,int32 InCompareAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827281)

<a id="sym-827417"></a>

## UE::ActorModifier::ActorUtils::GetOrientedBox

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 26 · prototype

```
FOrientedBox UE::ActorModifier::ActorUtils::GetOrientedBox(const FBox & InLocalBox,const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-0828.md#sym-827282)

<a id="sym-827418"></a>

## UE::ActorModifier::ActorUtils::FindLookAtRotation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierActorUtils.h, строка 27 · prototype

```
FRotator UE::ActorModifier::ActorUtils::FindLookAtRotation(const FVector & InEyePosition,const FVector & InTargetPosition,EActorModifierAxis InAxis,bool bInFlipAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827283)

<a id="sym-827419"></a>

## TActorModifierPropertyChangeDispatcher::TActorModifierPropertyChangeDispatcher

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierPropertyChangeDispatcher.h, строка 18 · function

```
TActorModifierPropertyChangeDispatcher::TActorModifierPropertyChangeDispatcher(std::initializer_list<TPairInitializer<const FName &,const FMemberFunctionType &>> InCallbacks)
```

AST · строки 18–20

```
19 Инициализирует — : PropertyChangedFunctions(InCallbacks)
20 Пустое тело функции.
```

<a id="sym-827420"></a>

## TActorModifierPropertyChangeDispatcher::OnPropertyChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/Public/Utilities/ActorModifierPropertyChangeDispatcher.h, строка 22 · function

```
void TActorModifierPropertyChangeDispatcher::OnPropertyChanged(InClassType * InObject,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 22–30

```
24 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
26 Если (const FMemberFunctionType* CallbackFunction = PropertyChangedFunctions.Find(MemberName))
28   Вызывает ::Invoke(*CallbackFunction, InObject)
```

<a id="sym-827421"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/ActorModifierEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FActorModifierEditorModule,ActorModifierEditor)
```

Границы Ctags · строки 11–22

```
15 Объявляет — using namespace UE::ActorModifierEditor::Private;
17 Вызывает FActorModifierEditorStyle::Get()
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
20 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(FActorModifierAnchorAlignment::StaticStruct()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::MakeInstance))
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(FWeakObjectProperty::StaticClass()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FActorModifierEditorActorComponentClassPropertyTypeCustomization::MakeInstance), MakeShared<FActorModifierEditorActorComponentClassPropertyTypeIdentifier>())
```

<a id="sym-827422"></a>

## FActorModifierEditorModule::ShutdownModule

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/ActorModifierEditorModule.cpp, строка 24 · function

```
void FActorModifierEditorModule::ShutdownModule()
```

AST · строки 24–33

```
26 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(TEXT("PropertyEditor")))
28   Перебор — for (const FName& Name : RegisteredCustomizations)
30     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(Name)
```

<a id="sym-827423"></a>

## FActorModifierEditorModule::StartupModule

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/ActorModifierEditorModule.h, строка 12 · prototype

```
void FActorModifierEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-827424"></a>

## FActorModifierEditorModule::ShutdownModule

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/ActorModifierEditorModule.h, строка 13 · prototype

```
void FActorModifierEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0828.md#sym-827422)

<a id="sym-827425"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.cpp, строка 14 · function

```
bool UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 14–25

```
16 Если (InPropertyHandle.HasMetaData(MetadataSpecifier))
18   Если (const FWeakObjectProperty* ObjectProperty = CastField<FWeakObjectProperty>(InPropertyHandle.GetProperty()))
20     Возвращает ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(AActor::StaticClass())
24 Возвращает false
```

<a id="sym-827426"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.cpp, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShared<FActorModifierEditorActorComponentClassPropertyTypeCustomization>()
```

<a id="sym-827427"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.cpp, строка 32 · function

```
void UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 32–44

```
34 Вызывает InPropertyHandle->MarkHiddenByCustomization()
36 Записывает в ComponentClass значение InPropertyHandle->GetClassMetaData(FActorModifierEditorActorComponentClassPropertyTypeIdentifier::MetadataSpecifier)
38 Записывает в ActorPickerNodeBuilder значение MakeShared<FCEEditorClonerCustomActorPickerNodeBuilder>( InPropertyHandle , FOnShouldFilterActor::CreateSP(this, &FActorModifierEditorActorComponentClassPropertyTypeCustomization::OnFilterActorByComponentClass) )
43 Вызывает ActorPickerNodeBuilder->GenerateHeaderRowContent(InHeaderRow)
```

<a id="sym-827428"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.cpp, строка 46 · function

```
void UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

Передаёт управление ActorPickerNodeBuilder->GenerateChildContent с аргументами InBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ActorPickerNodeBuilder->GenerateChildContent(InBuilder)
```

<a id="sym-827429"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::OnFilterActorByComponentClass

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.cpp, строка 51 · function

```
bool UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::OnFilterActorByComponentClass(const AActor * InActor)
```

AST · строки 51–59

```
53 Если (ComponentClass.Get())
55   Возвращает !!InActor->FindComponentByClass(ComponentClass)
58 Возвращает true
```

<a id="sym-827430"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.h, строка 26 · prototype

```
bool UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827425)

Комментарий исходника

```
~ Begin IPropertyTypeIdentifier
```

<a id="sym-827431"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.h, строка 36 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0828.md#sym-827426)

<a id="sym-827432"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.h, строка 39 · prototype

```
void UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0828.md#sym-827427)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-827433"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.h, строка 40 · prototype

```
void UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0828.md#sym-827428)

<a id="sym-827434"></a>

## UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::OnFilterActorByComponentClass

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorActorComponentClassPropertyTypeCustomization.h, строка 44 · prototype

```
bool UE::ActorModifierEditor::Private::FActorModifierEditorActorComponentClassPropertyTypeCustomization::OnFilterActorByComponentClass(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827429)

<a id="sym-827435"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FActorModifierEditorAnchorAlignmentPropertyTypeCustomization>()
```

<a id="sym-827436"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.cpp, строка 18 · function

```
void FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–38

```
22 Записывает в StructPropertyHandle значение InStructPropertyHandle
24 Вызывает check(StructPropertyHandle.IsValid())
26 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SActorModifierEditorAnchorAlignment) .UniformPadding(FMargin(5.0f, 2.0f)) .Anchors(this, &FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::GetAnchors) .OnAnchorChanged(this, &FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::OnAnchorChanged) ]
```

<a id="sym-827437"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::GetAnchors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.cpp, строка 40 · function

```
FActorModifierAnchorAlignment FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::GetAnchors() const
```

AST · строки 40–57

```
42 Если (!StructPropertyHandle.IsValid())
44   Возвращает FActorModifierAnchorAlignment()
47 Объявляет — void* AnchorsPtr = nullptr;
48 Вызывает StructPropertyHandle->GetValueData(AnchorsPtr)
49 Объявляет — const FActorModifierAnchorAlignment* Anchors = static_cast<FActorModifierAnchorAlignment*>(AnchorsPtr);
51 Если (!Anchors)
53   Возвращает FActorModifierAnchorAlignment()
56 Возвращает *Anchors
```

<a id="sym-827438"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::OnAnchorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.cpp, строка 59 · function

```
void FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::OnAnchorChanged(const FActorModifierAnchorAlignment NewAnchor) const
```

AST · строки 59–80

```
61 Если (!StructPropertyHandle.IsValid())
63   Завершает вызов без значения
66 Объявляет — void* AnchorsPtr = nullptr;
67 Вызывает StructPropertyHandle->GetValueData(AnchorsPtr)
68 Объявляет — FActorModifierAnchorAlignment* Anchors = static_cast<FActorModifierAnchorAlignment*>(AnchorsPtr);
70 Если (!Anchors)
72   Завершает вызов без значения
75 Вызывает StructPropertyHandle->NotifyPreChange()
77 Записывает в *Anchors значение NewAnchor
79 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-827439"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0828.md#sym-827435)

<a id="sym-827440"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.h, строка 27 · prototype

```
void FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0828.md#sym-827436)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-827441"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.h, строка 28 · function

```
void FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-827442"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::GetAnchors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.h, строка 34 · prototype

```
FActorModifierAnchorAlignment FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::GetAnchors() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827437)

<a id="sym-827443"></a>

## FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::OnAnchorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/ActorModifierEditorAnchorAlignmentPropertyTypeCustomization.h, строка 36 · prototype

```
void FActorModifierEditorAnchorAlignmentPropertyTypeCustomization::OnAnchorChanged(const FActorModifierAnchorAlignment NewAnchor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827438)

<a id="sym-827444"></a>

## SActorModifierEditorAnchorAlignment::Construct

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 13 · function

```
void SActorModifierEditorAnchorAlignment::Construct(const FArguments & InArgs)
```

AST · строки 13–55

```
15 Записывает в Anchors значение InArgs._Anchors
17 Записывает в OnAnchorChanged значение InArgs._OnAnchorChanged
19 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 1.0f) [ SNew(SActorModifierEditorHorizontalAlignment) .UniformPadding(InArgs._UniformPadding) .Visibility(this, &SActorModifierEditorAnchorAlignment::GetHorizontalVisibility) .Alignment(this, &SActorModifierEditorAnchorAlignment::GetHorizontalAlignment) .OnAlignmentChanged(this, &SActorModifierEditorAnchorAlignment::OnHorizontalAlignmentChanged) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 1.0f) [ SNew(SActorModifierEditorVerticalAlignment) .UniformPadding(InArgs._UniformPadding) .Visibility(this, &SActorModifierEditorAnchorAlignment::GetVerticalVisibility) .Alignment(this, &SActorModifierEditorAnchorAlignment::GetVerticalAlignment) .OnAlignmentChanged(this, &SActorModifierEditorAnchorAlignment::OnVerticalAlignmentChanged) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(SActorModifierEditorDepthAlignment) .UniformPadding(InArgs._UniformPadding) .Visibility(this, &SActorModifierEditorAnchorAlignment::GetDepthVisibility) .Alignment(this, &SActorModifierEditorAnchorAlignment::GetDepthAlignment) .OnAlignmentChanged(this, &SActorModifierEditorAnchorAlignment::OnDepthAlignmentChanged) ] ]
```

<a id="sym-827445"></a>

## SActorModifierEditorAnchorAlignment::GetHorizontalVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 57 · function

```
EVisibility SActorModifierEditorAnchorAlignment::GetHorizontalVisibility() const
```

AST · строки 57–65

```
59 Если (!Anchors.IsSet())
61   Возвращает EVisibility::SelfHitTestInvisible
64 Возвращает Anchors.Get().bUseHorizontal ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-827446"></a>

## SActorModifierEditorAnchorAlignment::GetVerticalVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 67 · function

```
EVisibility SActorModifierEditorAnchorAlignment::GetVerticalVisibility() const
```

AST · строки 67–75

```
69 Если (!Anchors.IsSet())
71   Возвращает EVisibility::SelfHitTestInvisible
74 Возвращает Anchors.Get().bUseVertical ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-827447"></a>

## SActorModifierEditorAnchorAlignment::GetDepthVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 77 · function

```
EVisibility SActorModifierEditorAnchorAlignment::GetDepthVisibility() const
```

AST · строки 77–85

```
79 Если (!Anchors.IsSet())
81   Возвращает EVisibility::SelfHitTestInvisible
84 Возвращает Anchors.Get().bUseDepth ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-827448"></a>

## SActorModifierEditorAnchorAlignment::GetHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 87 · function

```
EActorModifierHorizontalAlignment SActorModifierEditorAnchorAlignment::GetHorizontalAlignment() const
```

AST · строки 87–90

```
89 Возвращает Anchors.IsSet() ? Anchors.Get().Horizontal : EActorModifierHorizontalAlignment::Center
```

<a id="sym-827449"></a>

## SActorModifierEditorAnchorAlignment::GetVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 92 · function

```
EActorModifierVerticalAlignment SActorModifierEditorAnchorAlignment::GetVerticalAlignment() const
```

AST · строки 92–95

```
94 Возвращает Anchors.IsSet() ? Anchors.Get().Vertical : EActorModifierVerticalAlignment::Center
```

<a id="sym-827450"></a>

## SActorModifierEditorAnchorAlignment::GetDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 97 · function

```
EActorModifierDepthAlignment SActorModifierEditorAnchorAlignment::GetDepthAlignment() const
```

AST · строки 97–100

```
99 Возвращает Anchors.IsSet() ? Anchors.Get().Depth : EActorModifierDepthAlignment::Center
```

<a id="sym-827451"></a>

## SActorModifierEditorAnchorAlignment::OnHorizontalAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 102 · function

```
void SActorModifierEditorAnchorAlignment::OnHorizontalAlignmentChanged(const EActorModifierHorizontalAlignment InAlignment)
```

AST · строки 102–116

```
104 Если (!Anchors.IsSet())
106   Завершает вызов без значения
109 Объявляет — FActorModifierAnchorAlignment AnchorAlignment = Anchors.Get();
110 Записывает в AnchorAlignment.Horizontal значение InAlignment
112 Если (OnAnchorChanged.IsBound())
114   Вызывает OnAnchorChanged.Execute(AnchorAlignment)
```

<a id="sym-827452"></a>

## SActorModifierEditorAnchorAlignment::OnVerticalAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 118 · function

```
void SActorModifierEditorAnchorAlignment::OnVerticalAlignmentChanged(const EActorModifierVerticalAlignment InAlignment)
```

AST · строки 118–132

```
120 Если (!Anchors.IsSet())
122   Завершает вызов без значения
125 Объявляет — FActorModifierAnchorAlignment AnchorAlignment = Anchors.Get();
126 Записывает в AnchorAlignment.Vertical значение InAlignment
128 Если (OnAnchorChanged.IsBound())
130   Вызывает OnAnchorChanged.Execute(AnchorAlignment)
```

<a id="sym-827453"></a>

## SActorModifierEditorAnchorAlignment::OnDepthAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.cpp, строка 134 · function

```
void SActorModifierEditorAnchorAlignment::OnDepthAlignmentChanged(const EActorModifierDepthAlignment InAlignment)
```

AST · строки 134–148

```
136 Если (!Anchors.IsSet())
138   Завершает вызов без значения
141 Объявляет — FActorModifierAnchorAlignment AnchorAlignment = Anchors.Get();
142 Записывает в AnchorAlignment.Depth значение InAlignment
144 Если (OnAnchorChanged.IsBound())
146   Вызывает OnAnchorChanged.Execute(AnchorAlignment)
```

<a id="sym-827454"></a>

## SActorModifierEditorAnchorAlignment::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 20 · function

```
SActorModifierEditorAnchorAlignment::DECLARE_DELEGATE_OneParam(FOnAnchorChanged,FActorModifierAnchorAlignment)
```

Границы Ctags · строки 20–23

```
23 Пустое тело функции.
```

<a id="sym-827455"></a>

## SActorModifierEditorAnchorAlignment::SLATE_ATTRIBUTE

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 24 · prototype

```
SActorModifierEditorAnchorAlignment::SLATE_ATTRIBUTE(FActorModifierAnchorAlignment,Anchors)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-827456"></a>

## SActorModifierEditorAnchorAlignment::GetHorizontalVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 31 · prototype

```
EVisibility SActorModifierEditorAnchorAlignment::GetHorizontalVisibility() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827445)

<a id="sym-827457"></a>

## SActorModifierEditorAnchorAlignment::GetVerticalVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 32 · prototype

```
EVisibility SActorModifierEditorAnchorAlignment::GetVerticalVisibility() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827446)

<a id="sym-827458"></a>

## SActorModifierEditorAnchorAlignment::GetDepthVisibility

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 33 · prototype

```
EVisibility SActorModifierEditorAnchorAlignment::GetDepthVisibility() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827447)

<a id="sym-827459"></a>

## SActorModifierEditorAnchorAlignment::GetHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 35 · prototype

```
EActorModifierHorizontalAlignment SActorModifierEditorAnchorAlignment::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827448)

<a id="sym-827460"></a>

## SActorModifierEditorAnchorAlignment::GetVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 36 · prototype

```
EActorModifierVerticalAlignment SActorModifierEditorAnchorAlignment::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827449)

<a id="sym-827461"></a>

## SActorModifierEditorAnchorAlignment::GetDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 37 · prototype

```
EActorModifierDepthAlignment SActorModifierEditorAnchorAlignment::GetDepthAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827450)

<a id="sym-827462"></a>

## SActorModifierEditorAnchorAlignment::OnHorizontalAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 39 · prototype

```
void SActorModifierEditorAnchorAlignment::OnHorizontalAlignmentChanged(const EActorModifierHorizontalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827451)

<a id="sym-827463"></a>

## SActorModifierEditorAnchorAlignment::OnVerticalAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 40 · prototype

```
void SActorModifierEditorAnchorAlignment::OnVerticalAlignmentChanged(const EActorModifierVerticalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827452)

<a id="sym-827464"></a>

## SActorModifierEditorAnchorAlignment::OnDepthAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorAnchorAlignment.h, строка 41 · prototype

```
void SActorModifierEditorAnchorAlignment::OnDepthAlignmentChanged(const EActorModifierDepthAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827453)

<a id="sym-827465"></a>

## SActorModifierEditorDepthAlignment::Construct

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.cpp, строка 12 · function

```
void SActorModifierEditorDepthAlignment::Construct(const FArguments & InArgs)
```

AST · строки 12–35

```
14 Записывает в Alignment значение InArgs._Alignment
15 Записывает в OnAlignmentChanged значение InArgs._OnAlignmentChanged
17 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EActorModifierDepthAlignment>) .UniformPadding(InArgs._UniformPadding) .Value(this, &SActorModifierEditorDepthAlignment::GetCurrentAlignment) .OnValueChanged(this, &SActorModifierEditorDepthAlignment::OnCurrentAlignmentChanged) + SSegmentedControl<EActorModifierDepthAlignment>::Slot(EActorModifierDepthAlignment::Front) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.DepthFront")) .ToolTip(LOCTEXT("DAlignFront", "Front Align Depth")) + SSegmentedControl<EActorModifierDepthAlignment>::Slot(EActorModifierDepthAlignment::Center) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.DepthCenter")) .ToolTip(LOCTEXT("DAlignCenter", "Center Align Depth")) + SSegmentedControl<EActorModifierDepthAlignment>::Slot(EActorModifierDepthAlignment::Back) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.DepthBack")) .ToolTip(LOCTEXT("DAlignBack", "Back Align Depth")) ]
```

<a id="sym-827466"></a>

## SActorModifierEditorDepthAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.cpp, строка 37 · function

```
EActorModifierDepthAlignment SActorModifierEditorDepthAlignment::GetCurrentAlignment() const
```

Возвращает результат Alignment.Get с аргументами EActorModifierDepthAlignment::Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Alignment.Get(EActorModifierDepthAlignment::Center)
```

<a id="sym-827467"></a>

## SActorModifierEditorDepthAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.cpp, строка 42 · function

```
void SActorModifierEditorDepthAlignment::OnCurrentAlignmentChanged(const EActorModifierDepthAlignment NewAlignment)
```

Передаёт управление OnAlignmentChanged.ExecuteIfBound с аргументами NewAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnAlignmentChanged.ExecuteIfBound(NewAlignment)
```

<a id="sym-827468"></a>

## SActorModifierEditorDepthAlignment::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.h, строка 18 · function

```
SActorModifierEditorDepthAlignment::DECLARE_DELEGATE_OneParam(FOnDepthAlignmentChanged,EActorModifierDepthAlignment)
```

Границы Ctags · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-827469"></a>

## SActorModifierEditorDepthAlignment::SLATE_ATTRIBUTE

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.h, строка 22 · prototype

```
SActorModifierEditorDepthAlignment::SLATE_ATTRIBUTE(EActorModifierDepthAlignment,Alignment)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-827470"></a>

## SActorModifierEditorDepthAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.h, строка 34 · prototype

```
EActorModifierDepthAlignment SActorModifierEditorDepthAlignment::GetCurrentAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827466)

<a id="sym-827471"></a>

## SActorModifierEditorDepthAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorDepthAlignment.h, строка 36 · prototype

```
void SActorModifierEditorDepthAlignment::OnCurrentAlignmentChanged(const EActorModifierDepthAlignment NewAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827467)

<a id="sym-827472"></a>

## SActorModifierEditorHorizontalAlignment::Construct

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.cpp, строка 12 · function

```
void SActorModifierEditorHorizontalAlignment::Construct(const FArguments & InArgs)
```

AST · строки 12–35

```
14 Записывает в Alignment значение InArgs._Alignment
15 Записывает в OnAlignmentChanged значение InArgs._OnAlignmentChanged
17 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EActorModifierHorizontalAlignment>) .UniformPadding(InArgs._UniformPadding) .Value(this, &SActorModifierEditorHorizontalAlignment::GetCurrentAlignment) .OnValueChanged(this, &SActorModifierEditorHorizontalAlignment::OnCurrentAlignmentChanged) + SSegmentedControl<EActorModifierHorizontalAlignment>::Slot(EActorModifierHorizontalAlignment::Left) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.HorizontalLeft")) .ToolTip(LOCTEXT("HAlignLeft", "Left Align Horizontally")) + SSegmentedControl<EActorModifierHorizontalAlignment>::Slot(EActorModifierHorizontalAlignment::Center) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.HorizontalCenter")) .ToolTip(LOCTEXT("HAlignCenter", "Center Align Horizontally")) + SSegmentedControl<EActorModifierHorizontalAlignment>::Slot(EActorModifierHorizontalAlignment::Right) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.HorizontalRight")) .ToolTip(LOCTEXT("HAlignRight", "Right Align Horizontally")) ]
```

<a id="sym-827473"></a>

## SActorModifierEditorHorizontalAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.cpp, строка 37 · function

```
EActorModifierHorizontalAlignment SActorModifierEditorHorizontalAlignment::GetCurrentAlignment() const
```

Возвращает результат Alignment.Get с аргументами EActorModifierHorizontalAlignment::Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Alignment.Get(EActorModifierHorizontalAlignment::Center)
```

<a id="sym-827474"></a>

## SActorModifierEditorHorizontalAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.cpp, строка 42 · function

```
void SActorModifierEditorHorizontalAlignment::OnCurrentAlignmentChanged(const EActorModifierHorizontalAlignment NewAlignment)
```

Передаёт управление OnAlignmentChanged.ExecuteIfBound с аргументами NewAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnAlignmentChanged.ExecuteIfBound(NewAlignment)
```

<a id="sym-827475"></a>

## SActorModifierEditorHorizontalAlignment::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.h, строка 18 · function

```
SActorModifierEditorHorizontalAlignment::DECLARE_DELEGATE_OneParam(FOnHorizontalAlignmentChanged,EActorModifierHorizontalAlignment)
```

Границы Ctags · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-827476"></a>

## SActorModifierEditorHorizontalAlignment::SLATE_ATTRIBUTE

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.h, строка 22 · prototype

```
SActorModifierEditorHorizontalAlignment::SLATE_ATTRIBUTE(EActorModifierHorizontalAlignment,Alignment)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-827477"></a>

## SActorModifierEditorHorizontalAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.h, строка 34 · prototype

```
EActorModifierHorizontalAlignment SActorModifierEditorHorizontalAlignment::GetCurrentAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827473)

<a id="sym-827478"></a>

## SActorModifierEditorHorizontalAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorHorizontalAlignment.h, строка 36 · prototype

```
void SActorModifierEditorHorizontalAlignment::OnCurrentAlignmentChanged(const EActorModifierHorizontalAlignment NewAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827474)

<a id="sym-827479"></a>

## SActorModifierEditorVerticalAlignment::Construct

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.cpp, строка 12 · function

```
void SActorModifierEditorVerticalAlignment::Construct(const FArguments & InArgs)
```

AST · строки 12–35

```
14 Записывает в Alignment значение InArgs._Alignment
15 Записывает в OnAlignmentChanged значение InArgs._OnAlignmentChanged
17 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EActorModifierVerticalAlignment>) .UniformPadding(InArgs._UniformPadding) .Value(this, &SActorModifierEditorVerticalAlignment::GetCurrentAlignment) .OnValueChanged(this, &SActorModifierEditorVerticalAlignment::OnCurrentAlignmentChanged) + SSegmentedControl<EActorModifierVerticalAlignment>::Slot(EActorModifierVerticalAlignment::Top) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.VerticalTop")) .ToolTip(LOCTEXT("VAlignTop", "Top Align Vertically")) + SSegmentedControl<EActorModifierVerticalAlignment>::Slot(EActorModifierVerticalAlignment::Center) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.VerticalCenter")) .ToolTip(LOCTEXT("VAlignCenter", "Center Align Vertically")) + SSegmentedControl<EActorModifierVerticalAlignment>::Slot(EActorModifierVerticalAlignment::Bottom) .Icon(FActorModifierEditorStyle::Get().GetBrush("Icons.VerticalBottom")) .ToolTip(LOCTEXT("VAlignBottom", "Bottom Align Vertically")) ]
```

<a id="sym-827480"></a>

## SActorModifierEditorVerticalAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.cpp, строка 37 · function

```
EActorModifierVerticalAlignment SActorModifierEditorVerticalAlignment::GetCurrentAlignment() const
```

Возвращает результат Alignment.Get с аргументами EActorModifierVerticalAlignment::Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Alignment.Get(EActorModifierVerticalAlignment::Center)
```

<a id="sym-827481"></a>

## SActorModifierEditorVerticalAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.cpp, строка 42 · function

```
void SActorModifierEditorVerticalAlignment::OnCurrentAlignmentChanged(const EActorModifierVerticalAlignment NewAlignment)
```

Передаёт управление OnAlignmentChanged.ExecuteIfBound с аргументами NewAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnAlignmentChanged.ExecuteIfBound(NewAlignment)
```

<a id="sym-827482"></a>

## SActorModifierEditorVerticalAlignment::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.h, строка 18 · function

```
SActorModifierEditorVerticalAlignment::DECLARE_DELEGATE_OneParam(FOnVerticalAlignmentChanged,EActorModifierVerticalAlignment)
```

Границы Ctags · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-827483"></a>

## SActorModifierEditorVerticalAlignment::SLATE_ATTRIBUTE

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.h, строка 22 · prototype

```
SActorModifierEditorVerticalAlignment::SLATE_ATTRIBUTE(EActorModifierVerticalAlignment,Alignment)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-827484"></a>

## SActorModifierEditorVerticalAlignment::GetCurrentAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.h, строка 33 · prototype

```
EActorModifierVerticalAlignment SActorModifierEditorVerticalAlignment::GetCurrentAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827480)

<a id="sym-827485"></a>

## SActorModifierEditorVerticalAlignment::OnCurrentAlignmentChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Customizations/SActorModifierEditorVerticalAlignment.h, строка 35 · prototype

```
void SActorModifierEditorVerticalAlignment::OnCurrentAlignmentChanged(const EActorModifierVerticalAlignment NewAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827481)

<a id="sym-827486"></a>

## FActorModifierEditorStyle::FActorModifierEditorStyle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Styles/ActorModifierEditorStyle.cpp, строка 27 · function

```
FActorModifierEditorStyle::FActorModifierEditorStyle()
```

AST · строки 27–64

```
28 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
30 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
32 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
33 Вызывает check(Plugin.IsValid())
35 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Content"))
37 Вызывает Set("ClassIcon.ActorModifierCoreBase", new IMAGE_BRUSH_SVG("Icons/Modifiers/BaseModifier", Icon16x16))
39 Вызывает Set("Icons.DepthBack", new IMAGE_BRUSH_SVG("Icons/Alignments/DepthBack", Icon16x16))
40 Вызывает Set("Icons.DepthCenter", new IMAGE_BRUSH_SVG("Icons/Alignments/DepthCenter", Icon16x16))
41 Вызывает Set("Icons.DepthFront", new IMAGE_BRUSH_SVG("Icons/Alignments/DepthFront", Icon16x16))
43 Вызывает Set("Icons.HorizontalLeft", new IMAGE_BRUSH_SVG("Icons/Alignments/HorizontalLeft", Icon16x16))
44 Вызывает Set("Icons.HorizontalCenter", new IMAGE_BRUSH_SVG("Icons/Alignments/HorizontalCenter", Icon16x16))
45 Вызывает Set("Icons.HorizontalRight", new IMAGE_BRUSH_SVG("Icons/Alignments/HorizontalRight", Icon16x16))
47 Вызывает Set("Icons.VerticalTop", new IMAGE_BRUSH_SVG("Icons/Alignments/VerticalTop", Icon16x16))
48 Вызывает Set("Icons.VerticalCenter", new IMAGE_BRUSH_SVG("Icons/Alignments/VerticalCenter", Icon16x16))
49 Вызывает Set("Icons.VerticalBottom", new IMAGE_BRUSH_SVG("Icons/Alignments/VerticalBottom", Icon16x16))
51 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
54   Вызывает ModifierSubsystem->ForEachModifierMetadata([this](const FActorModifierCoreMetadata& InMetadata)->bool { OnModifierClassRegistered(InMetadata); return true; })
61 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
63 Вызывает UActorModifierCoreSubsystem::OnModifierClassRegistered().AddRaw(this, &FActorModifierEditorStyle::OnModifierClassRegistered)
```

<a id="sym-827487"></a>

## FActorModifierEditorStyle::FActorModifierEditorStyle::__anon536e14960102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Styles/ActorModifierEditorStyle.cpp, строка 55 · function

```
bool FActorModifierEditorStyle::FActorModifierEditorStyle::__anon536e14960102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [this]
56 Вызывает OnModifierClassRegistered(InMetadata)
57 Возвращает true
```

<a id="sym-827488"></a>

## FActorModifierEditorStyle::GetModifierCategoryColor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Styles/ActorModifierEditorStyle.cpp, строка 66 · function

```
const FSlateColor & FActorModifierEditorStyle::GetModifierCategoryColor(FName CategoryName)
```

Границы Ctags · строки 66–74

```
68 Если (ModifierCategoriesColors.Contains(CategoryName))
70   Возвращает ModifierCategoriesColors[CategoryName]
73 Возвращает ModifierCategoriesColors[TEXT("Unspecified")]
```

<a id="sym-827489"></a>

## FActorModifierEditorStyle::OnModifierClassRegistered

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Styles/ActorModifierEditorStyle.cpp, строка 76 · function

```
void FActorModifierEditorStyle::OnModifierClassRegistered(const FActorModifierCoreMetadata & InMetadata)
```

AST · строки 76–92

```
79 Объявляет — FActorModifierCoreMetadata& MutableMetadata = const_cast<FActorModifierCoreMetadata&>(InMetadata);
81 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
82 Объявляет — const FString ModifierIconPath = TEXT("Icons/Modifiers/") + InMetadata.GetName().ToString() + TEXT("Modifier");
84 Вызывает MutableMetadata.SetColor(GetModifierCategoryColor(InMetadata.GetCategory()).GetSpecifiedColor())
86 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*RootToContentDir(ModifierIconPath, TEXT(".svg"))))
88   Объявляет — const FName ModifierClassStyleName(TEXT("ClassIcon.") + InMetadata.GetClass()->GetName());
89   Вызывает Set(ModifierClassStyleName, new IMAGE_BRUSH_SVG(ModifierIconPath, Icon16x16))
90   Вызывает MutableMetadata.SetIcon(FSlateIcon(GetStyleSetName(), ModifierClassStyleName))
```

<a id="sym-827490"></a>

## FActorModifierEditorStyle::~FActorModifierEditorStyle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Private/Styles/ActorModifierEditorStyle.cpp, строка 94 · function

```
FActorModifierEditorStyle::~FActorModifierEditorStyle()
```

AST · строки 94–99

```
96 Вызывает UActorModifierCoreSubsystem::OnModifierClassRegistered().RemoveAll(this)
98 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-827491"></a>

## FActorModifierEditorStyle::Get

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Public/Styles/ActorModifierEditorStyle.h, строка 13 · function

```
FActorModifierEditorStyle & FActorModifierEditorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FActorModifierEditorStyle Instance;
16 Возвращает Instance
```

<a id="sym-827492"></a>

## FActorModifierEditorStyle::FActorModifierEditorStyle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Public/Styles/ActorModifierEditorStyle.h, строка 19 · prototype

```
FActorModifierEditorStyle::FActorModifierEditorStyle()
```

[Разбор связанной реализации](symbols-0828.md#sym-827486)

<a id="sym-827493"></a>

## FActorModifierEditorStyle::GetModifierCategoryColor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Public/Styles/ActorModifierEditorStyle.h, строка 22 · prototype

```
const FSlateColor & FActorModifierEditorStyle::GetModifierCategoryColor(FName CategoryName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827488)

<a id="sym-827494"></a>

## FActorModifierEditorStyle::OnModifierClassRegistered

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/Public/Styles/ActorModifierEditorStyle.h, строка 25 · prototype

```
void FActorModifierEditorStyle::OnModifierClassRegistered(const FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827489)

<a id="sym-827495"></a>

## UActorModifierAlignBetweenModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 11 · function

```
void UActorModifierAlignBetweenModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 11–16

```
13 Вызывает Super::OnModifierAdded(InReason)
15 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
```

<a id="sym-827496"></a>

## UActorModifierAlignBetweenModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 18 · function

```
void UActorModifierAlignBetweenModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 18–29

```
20 Вызывает Super::OnModifierEnabled(InReason)
23 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(true))
25   Вызывает LayoutShared->SaveActorState(this, GetModifiedActor(), EActorModifierTransformSharedState::Location)
28 Вызывает SetTransformExtensionReferenceActors()
```

<a id="sym-827497"></a>

## UActorModifierAlignBetweenModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 31 · function

```
void UActorModifierAlignBetweenModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 31–40

```
33 Вызывает Super::OnModifierDisabled(InReason)
36 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(false))
38   Вызывает LayoutShared->RestoreActorState(this, GetModifiedActor(), EActorModifierTransformSharedState::Location)
```

<a id="sym-827498"></a>

## UActorModifierAlignBetweenModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 42 · function

```
void UActorModifierAlignBetweenModifier::Apply()
```

AST · строки 42–79

```
44 Объявляет — AActor* const ModifyActor = GetModifiedActor();
46 Если (ReferenceActors.IsEmpty())
48   Вызывает Next()
49   Завершает вызов без значения
52 Объявляет — const TSet<FActorModifierAlignBetweenWeightedActor> WeightedActors = GetEnabledReferenceActors();
54 Объявляет — float TotalWeight = 0.0f;
55 Перебор — for (const FActorModifierAlignBetweenWeightedActor& WeightedActor : WeightedActors)
57   Если (WeightedActor.ActorWeak.IsValid())
59     Обновляет TotalWeight операцией += с WeightedActor.Weight
63 Если (TotalWeight > 0.0f)
65   Объявляет — FVector AverageWeightedLocation = FVector::ZeroVector;
67   Перебор — for (const FActorModifierAlignBetweenWeightedActor& WeightedActor : WeightedActors)
69     Если (const AActor* Actor = WeightedActor.ActorWeak.Get())
71       Обновляет AverageWeightedLocation операцией += с Actor->GetActorLocation() * (WeightedActor.Weight / TotalWeight)
75   Вызывает ModifyActor->SetActorLocation(AverageWeightedLocation)
78 Вызывает Next()
```

<a id="sym-827499"></a>

## UActorModifierAlignBetweenModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 81 · function

```
void UActorModifierAlignBetweenModifier::OnModifiedActorTransformed()
```

AST · строки 81–86

```
83 Вызывает Super::OnModifiedActorTransformed()
85 Вызывает MarkModifierDirty()
```

<a id="sym-827500"></a>

## UActorModifierAlignBetweenModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 89 · function

```
void UActorModifierAlignBetweenModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 89–101

```
91 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
93 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
95 Объявляет — static const FName ReferenceActorsPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAlignBetweenModifier, ReferenceActors);
97 Если (MemberName == ReferenceActorsPropertyName)
99   Вызывает OnReferenceActorsChanged()
```

<a id="sym-827501"></a>

## UActorModifierAlignBetweenModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 103 · function

```
void UActorModifierAlignBetweenModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 103–108

```
105 Вызывает OnReferenceActorsChanged()
107 Вызывает Super::PostTransacted(TransactionEvent)
```

<a id="sym-827502"></a>

## UActorModifierAlignBetweenModifier::GetActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 111 · function

```
TSet<AActor * > UActorModifierAlignBetweenModifier::GetActors(const bool bEnabledOnly) const
```

AST · строки 111–124

```
113 Объявляет — TSet<AActor*> OutActors;
115 Перебор — for (const FActorModifierAlignBetweenWeightedActor& WeightedActor : ReferenceActors)
117   Если (!bEnabledOnly|| (bEnabledOnly && WeightedActor.bEnabled))
119     Вызывает OutActors.Add(WeightedActor.ActorWeak.Get())
123 Возвращает OutActors
```

<a id="sym-827503"></a>

## UActorModifierAlignBetweenModifier::SetReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 126 · function

```
void UActorModifierAlignBetweenModifier::SetReferenceActors(const TSet<FActorModifierAlignBetweenWeightedActor> & InReferenceActors)
```

AST · строки 126–130

```
128 Записывает в ReferenceActors значение InReferenceActors
129 Вызывает OnReferenceActorsChanged()
```

<a id="sym-827504"></a>

## UActorModifierAlignBetweenModifier::AddReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 132 · function

```
bool UActorModifierAlignBetweenModifier::AddReferenceActor(const FActorModifierAlignBetweenWeightedActor & InReferenceActor)
```

AST · строки 132–156

```
134 Объявляет — const AActor* const ModifyActor = GetModifiedActor();
135 Если (!IsValid(ModifyActor))
137   Возвращает false
140 Если (!InReferenceActor.ActorWeak.IsValid() || InReferenceActor.ActorWeak == ModifyActor)
142   Возвращает false
145 Объявляет — bool bAlreadyInSet = false;
146 Вызывает ReferenceActors.Add(InReferenceActor, &bAlreadyInSet)
148 Если (!bAlreadyInSet)
150   Вызывает SetTransformExtensionReferenceActors()
152   Вызывает MarkModifierDirty()
155 Возвращает !bAlreadyInSet
```

<a id="sym-827505"></a>

## UActorModifierAlignBetweenModifier::RemoveReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 158 · function

```
bool UActorModifierAlignBetweenModifier::RemoveReferenceActor(AActor * const InActor)
```

AST · строки 158–173

```
160 Если (!IsValid(InActor))
162   Возвращает false
165 Если (ReferenceActors.Remove(FActorModifierAlignBetweenWeightedActor(InActor)) > 0)
167   Вызывает MarkModifierDirty()
169   Возвращает true
172 Возвращает false
```

<a id="sym-827506"></a>

## UActorModifierAlignBetweenModifier::FindReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 175 · function

```
bool UActorModifierAlignBetweenModifier::FindReferenceActor(AActor * InActor,FActorModifierAlignBetweenWeightedActor & OutReferenceActor) const
```

AST · строки 175–189

```
177 Если (!IsValid(InActor))
179   Возвращает false
182 Если (const FActorModifierAlignBetweenWeightedActor* OutReference = ReferenceActors.Find(FActorModifierAlignBetweenWeightedActor(InActor)))
184   Записывает в OutReferenceActor значение *OutReference
185   Возвращает true
188 Возвращает false
```

<a id="sym-827507"></a>

## UActorModifierAlignBetweenModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 191 · function

```
void UActorModifierAlignBetweenModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 191–201

```
193 Вызывает Super::OnModifierCDOSetup(InMetadata)
195 Вызывает InMetadata.SetName(TEXT("AlignBetween"))
196 Вызывает InMetadata.SetCategory(TEXT("Layout"))
197 Ветка препроцессора — #if WITH_EDITOR
198   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Align Between"))
199   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Positions an actor between a group of weighted actors"))
```

<a id="sym-827508"></a>

## UActorModifierAlignBetweenModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 203 · function

```
void UActorModifierAlignBetweenModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 203–213

```
206 Объявляет — FActorModifierAlignBetweenWeightedActor ReferenceActor;
207 Вызывает FindReferenceActor(InActor, ReferenceActor)
209 Если (ReferenceActor.IsValid() && ReferenceActor.bEnabled && ReferenceActor.Weight > 0)
211   Вызывает MarkModifierDirty()
```

<a id="sym-827509"></a>

## UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 215 · function

```
void UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors()
```

AST · строки 215–226

```
217 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
219   Объявляет — TSet<TWeakObjectPtr<AActor>> ExtensionActors;
220   Вызывает Algo::Transform(ReferenceActors, ExtensionActors, [](const FActorModifierAlignBetweenWeightedActor& InActor)->AActor* { return InActor.ActorWeak.Get(); })
224   Вызывает TransformExtension->TrackActors(ExtensionActors, true)
```

<a id="sym-827510"></a>

## UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors::__anond79f14570102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 221 · function

```
AActor * UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors::__anond79f14570102(const FActorModifierAlignBetweenWeightedActor& InActor)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает InActor.ActorWeak.Get()
```

<a id="sym-827511"></a>

## UActorModifierAlignBetweenModifier::OnReferenceActorsChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 228 · function

```
void UActorModifierAlignBetweenModifier::OnReferenceActorsChanged()
```

AST · строки 228–242

```
231 Объявляет — AActor* const ModifyActor = GetModifiedActor();
232 Если (!IsValid(ModifyActor))
234   Завершает вызов без значения
237 Вызывает ReferenceActors.Remove(FActorModifierAlignBetweenWeightedActor(ModifyActor))
239 Вызывает SetTransformExtensionReferenceActors()
241 Вызывает MarkModifierDirty()
```

<a id="sym-827512"></a>

## UActorModifierAlignBetweenModifier::GetEnabledReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAlignBetweenModifier.cpp, строка 244 · function

```
TSet<FActorModifierAlignBetweenWeightedActor> UActorModifierAlignBetweenModifier::GetEnabledReferenceActors() const
```

AST · строки 244–258

```
246 Объявляет — TSet<FActorModifierAlignBetweenWeightedActor> OutReferences;
247 Вызывает OutReferences.Reserve(ReferenceActors.Num())
249 Перебор — for (const FActorModifierAlignBetweenWeightedActor& WeightedActor : ReferenceActors)
251   Если (WeightedActor.IsValid())
253     Вызывает OutReferences.Add(WeightedActor)
257 Возвращает OutReferences
```

<a id="sym-827513"></a>

## UActorModifierAutoFollowModifier::IsModifierDirtyable

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 12 · function

```
bool UActorModifierAutoFollowModifier::IsModifierDirtyable() const
```

AST · строки 12–33

```
14 Объявляет — AActor* const ActorModified = GetModifiedActor();
15 Объявляет — AActor* const FollowedActor = ReferenceActor.ReferenceActorWeak.Get();
17 Если (!IsValid(FollowedActor) || !IsValid(ActorModified))
19   Возвращает Super::IsModifierDirtyable()
22 Объявляет — const FBox ReferenceActorLocalBounds = UE::ActorModifier::ActorUtils::GetActorsBounds(FollowedActor, true);
23 Объявляет — const FBox ModifiedActorLocalBounds = UE::ActorModifier::ActorUtils::GetActorsBounds(ActorModified, true);
26 Если (ReferenceActorLocalBounds.Equals(CachedReferenceBounds, 0.01) && ModifiedActorLocalBounds.Equals(CachedModifiedBounds, 0.01))
29   Возвращает Super::IsModifierDirtyable()
32 Возвращает true
```

<a id="sym-827514"></a>

## UActorModifierAutoFollowModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 35 · function

```
void UActorModifierAutoFollowModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 35–46

```
37 Вызывает Super::OnModifierCDOSetup(InMetadata)
39 Вызывает InMetadata.AllowTick(true)
40 Вызывает InMetadata.SetName(TEXT("AutoFollow"))
41 Вызывает InMetadata.SetCategory(TEXT("Layout"))
42 Ветка препроцессора — #if WITH_EDITOR
43   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Auto Follow"))
44   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Positions an actor relative to another actor using their bounds"))
```

<a id="sym-827515"></a>

## UActorModifierAutoFollowModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 48 · function

```
void UActorModifierAutoFollowModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 48–61

```
50 Вызывает Super::OnModifierAdded(InReason)
52 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
53 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
55 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
57   Вызывает SceneExtension->TrackSceneTree(0, &ReferenceActor)
60 Записывает в bDeprecatedPropertiesMigrated значение true
```

<a id="sym-827516"></a>

## UActorModifierAutoFollowModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 63 · function

```
void UActorModifierAutoFollowModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 63–72

```
65 Вызывает Super::OnModifierEnabled(InReason)
68 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(true))
70   Вызывает LayoutShared->SaveActorState(this, GetModifiedActor())
```

<a id="sym-827517"></a>

## UActorModifierAutoFollowModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 74 · function

```
void UActorModifierAutoFollowModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 74–83

```
76 Вызывает Super::OnModifierDisabled(InReason)
79 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(false))
81   Вызывает LayoutShared->RestoreActorState(this, GetModifiedActor())
```

<a id="sym-827518"></a>

## UActorModifierAutoFollowModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 85 · function

```
void UActorModifierAutoFollowModifier::OnModifiedActorTransformed()
```

AST · строки 85–102

```
87 Объявляет — const AActor* const FollowedActor = ReferenceActor.ReferenceActorWeak.Get();
88 Объявляет — const AActor* const ActorModified = GetModifiedActor();
90 Если (!FollowedActor || !ActorModified)
92   Завершает вызов без значения
96 Если (UE::ActorModifier::ActorUtils::IsAxisVectorEquals(ActorModified->GetActorLocation(), CachedFollowLocation, FollowedAxis))
98   Завершает вызов без значения
101 Вызывает MarkModifierDirty()
```

<a id="sym-827519"></a>

## UActorModifierAutoFollowModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 104 · function

```
void UActorModifierAutoFollowModifier::Apply()
```

AST · строки 104–179

```
106 Объявляет — AActor* const ModifyActor = GetModifiedActor();
108 Объявляет — AActor* const FollowedActor = ReferenceActor.ReferenceActorWeak.Get();
109 Если (!IsValid(FollowedActor))
111   Вызывает Next()
112   Завершает вызов без значения
115 Если (ModifyActor->IsAttachedTo(FollowedActor))
117   Вызывает Fail(LOCTEXT("InvalidReferenceActor", "Followed actor cannot be a parent of modified actor"))
118   Завершает вызов без значения
121 Объявляет — const FVector FollowAxisVector = UE::ActorModifier::ActorUtils::GetVectorAxis(FollowedAxis);
122 Если (FollowAxisVector.IsNearlyZero())
124   Вызывает Next()
125   Завершает вызов без значения
129 Объявляет — const FVector DistancePadding = FMath::Lerp<FVector>(DefaultDistance, MaxDistance, Progress / 100.0f);
132 Записывает в CachedReferenceBounds значение UE::ActorModifier::ActorUtils::GetActorsBounds(FollowedActor, true)
133 Записывает в CachedModifiedBounds значение UE::ActorModifier::ActorUtils::GetActorsBounds(ModifyActor, true)
136 Объявляет — const bool bReferenceActorZeroSizeBounds = CachedReferenceBounds.GetSize().IsNearlyZero();
137 Объявляет — const bool bModifyActorZeroSizeBounds = CachedModifiedBounds.GetSize().IsNearlyZero();
140 Объявляет — const FVector ReferenceActorLocation = FollowedActor->GetActorLocation();
141 Объявляет — const FVector ModifyActorLocation = ModifyActor->GetActorLocation();
144 Объявляет — const FVector ReferenceActorCenter = !bReferenceActorZeroSizeBounds ? CachedReferenceBounds.GetCenter() : ReferenceActorLocation;
145 Объявляет — const FVector ModifierActorCenter = !bModifyActorZeroSizeBounds ? CachedModifiedBounds.GetCenter() : ModifyActorLocation;
148 Объявляет — const FVector ReferenceActorExtent = CachedReferenceBounds.GetExtent();
149 Объявляет — const FVector ModifierActorExtent = CachedModifiedBounds.GetExtent();
152 Объявляет — const FVector ReferenceActorLocalOffset = ReferenceActorExtent * OffsetAxis;
153 Объявляет — const FVector ModifierActorLocalOffset = ModifierActorExtent * OffsetAxis;
156 Объявляет — const FVector ReferenceActorBoundsOffset = FollowedAlignment.LocalBoundsOffset(FBox(-ReferenceActorExtent, ReferenceActorExtent));
157 Объявляет — const FVector ModifierActorBoundsOffset = LocalAlignment.LocalBoundsOffset(FBox(-ModifierActorExtent, ModifierActorExtent));
160 Объявляет — const FVector ReferenceActorPivotToBoundsOffset = ReferenceActorLocation - ReferenceActorCenter;
161 Объявляет — const FVector ModifiedActorPivotToBoundsOffset = ModifyActorLocation - ModifierActorCenter;
163 Объявляет — const FVector OffsetLocation = // Reference actor extent - reference actor alignment ReferenceActorLocalOffset - ReferenceActorBoundsOffset // Modified actor extent + modified actor alignment + ModifierActorLocalOffset + ModifierActorBoundsOffset // Distance progress offset + DistancePadding // finally removing any existing pivot to bounds offset + (ModifiedActorPivotToBoundsOffset - ReferenceActorPivotToBoundsOffset);
174 Записывает в CachedFollowLocation значение ModifyActorLocation + (ReferenceActorLocation - ModifyActorLocation + OffsetLocation) * FollowAxisVector
176 Вызывает ModifyActor->SetActorLocation(CachedFollowLocation)
178 Вызывает Next()
```

<a id="sym-827520"></a>

## UActorModifierAutoFollowModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 181 · function

```
void UActorModifierAutoFollowModifier::PostLoad()
```

AST · строки 181–195

```
183 Если (!bDeprecatedPropertiesMigrated && ReferenceActor.ReferenceContainer == EActorModifierReferenceContainer::Other && ReferenceActor.ReferenceActorWeak == nullptr)
187   Записывает в ReferenceActor.ReferenceContainer значение ReferenceContainer_DEPRECATED
188   Записывает в ReferenceActor.ReferenceActorWeak значение ReferenceActorWeak_DEPRECATED
189   Записывает в ReferenceActor.bSkipHiddenActors значение bIgnoreHiddenActors_DEPRECATED
191   Записывает в bDeprecatedPropertiesMigrated значение true
194 Вызывает Super::PostLoad()
```

<a id="sym-827521"></a>

## UActorModifierAutoFollowModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 198 · function

```
void UActorModifierAutoFollowModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 198–230

```
200 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
202 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
204 Объявляет — static const FName ReferenceActorPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, ReferenceActor);
205 Объявляет — static const FName DefaultDistancePropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, DefaultDistance);
206 Объявляет — static const FName MaxDistancePropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, MaxDistance);
207 Объявляет — static const FName ProgressPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, Progress);
208 Объявляет — static const FName FollowerAlignmentPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, FollowedAlignment);
209 Объявляет — static const FName LocalAlignmentPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, LocalAlignment);
210 Объявляет — static const FName OffsetAxisPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, OffsetAxis);
211 Объявляет — static const FName FollowedAxisPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierAutoFollowModifier, FollowedAxis);
213 Если (MemberName == ReferenceActorPropertyName)
215   Вызывает OnReferenceActorChanged()
217 Иначе
217   Если (MemberName == DefaultDistancePropertyName || MemberName == MaxDistancePropertyName || MemberName == ProgressPropertyName || MemberName == FollowerAlignmentPropertyName || MemberName == LocalAlignmentPropertyName || MemberName == OffsetAxisPropertyName)
224     Вызывает MarkModifierDirty()
226   Иначе
226     Если (MemberName == FollowedAxisPropertyName)
228       Вызывает OnFollowedAxisChanged()
```

<a id="sym-827522"></a>

## UActorModifierAutoFollowModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 232 · function

```
void UActorModifierAutoFollowModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 232–237

```
234 Вызывает OnReferenceActorChanged()
236 Вызывает Super::PostTransacted(TransactionEvent)
```

<a id="sym-827523"></a>

## UActorModifierAutoFollowModifier::SetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 240 · function

```
void UActorModifierAutoFollowModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

AST · строки 240–249

```
242 Если (ReferenceActor == InReferenceActor)
244   Завершает вызов без значения
247 Записывает в ReferenceActor значение InReferenceActor
248 Вызывает OnReferenceActorChanged()
```

<a id="sym-827524"></a>

## UActorModifierAutoFollowModifier::SetFollowedAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 251 · function

```
void UActorModifierAutoFollowModifier::SetFollowedAxis(int32 InFollowedAxis)
```

AST · строки 251–260

```
253 Если (FollowedAxis == InFollowedAxis)
255   Завершает вызов без значения
258 Записывает в FollowedAxis значение InFollowedAxis
259 Вызывает OnFollowedAxisChanged()
```

<a id="sym-827525"></a>

## UActorModifierAutoFollowModifier::OnFollowedAxisChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 262 · function

```
void UActorModifierAutoFollowModifier::OnFollowedAxisChanged()
```

AST · строки 262–271

```
264 Объявляет — const FVector FollowedAxisVector = UE::ActorModifier::ActorUtils::GetVectorAxis(FollowedAxis);
266 Записывает в LocalAlignment.bUseDepth значение FollowedAlignment.bUseDepth = FollowedAxisVector.X != 0
267 Записывает в LocalAlignment.bUseHorizontal значение FollowedAlignment.bUseHorizontal = FollowedAxisVector.Y != 0
268 Записывает в LocalAlignment.bUseVertical значение FollowedAlignment.bUseVertical = FollowedAxisVector.Z != 0
270 Вызывает MarkModifierDirty()
```

<a id="sym-827526"></a>

## UActorModifierAutoFollowModifier::SetDefaultDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 273 · function

```
void UActorModifierAutoFollowModifier::SetDefaultDistance(const FVector & InDefaultDistance)
```

AST · строки 273–278

```
275 Записывает в DefaultDistance значение InDefaultDistance
277 Вызывает MarkModifierDirty()
```

<a id="sym-827527"></a>

## UActorModifierAutoFollowModifier::SetMaxDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 280 · function

```
void UActorModifierAutoFollowModifier::SetMaxDistance(const FVector & InMaxDistance)
```

AST · строки 280–285

```
282 Записывает в MaxDistance значение InMaxDistance
284 Вызывает MarkModifierDirty()
```

<a id="sym-827528"></a>

## UActorModifierAutoFollowModifier::SetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 287 · function

```
void UActorModifierAutoFollowModifier::SetProgress(const FVector & InProgress)
```

AST · строки 287–292

```
289 Записывает в Progress значение InProgress
291 Вызывает MarkModifierDirty()
```

<a id="sym-827529"></a>

## UActorModifierAutoFollowModifier::SetFollowedAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 294 · function

```
void UActorModifierAutoFollowModifier::SetFollowedAlignment(const FActorModifierAnchorAlignment & InFollowedAlignment)
```

AST · строки 294–299

```
296 Записывает в FollowedAlignment значение InFollowedAlignment
298 Вызывает MarkModifierDirty()
```

<a id="sym-827530"></a>

## UActorModifierAutoFollowModifier::SetLocalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 301 · function

```
void UActorModifierAutoFollowModifier::SetLocalAlignment(const FActorModifierAnchorAlignment & InLocalAlignment)
```

AST · строки 301–306

```
303 Записывает в LocalAlignment значение InLocalAlignment
305 Вызывает MarkModifierDirty()
```

<a id="sym-827531"></a>

## UActorModifierAutoFollowModifier::SetOffsetAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 308 · function

```
void UActorModifierAutoFollowModifier::SetOffsetAxis(const FVector & InOffsetAxis)
```

AST · строки 308–313

```
310 Записывает в OffsetAxis значение InOffsetAxis
312 Вызывает MarkModifierDirty()
```

<a id="sym-827532"></a>

## UActorModifierAutoFollowModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 315 · function

```
void UActorModifierAutoFollowModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 315–331

```
317 Объявляет — const AActor* ActorModified = GetModifiedActor();
318 Если (!IsValid(ActorModified))
320   Завершает вызов без значения
323 Объявляет — const AActor* FollowedActor = ReferenceActor.ReferenceActorWeak.Get();
324 Объявляет — const bool bIsAttachedToReferenceActor = InActor->IsAttachedTo(FollowedActor);
325 Объявляет — const bool bIsReferenceActor = InActor == FollowedActor;
327 Если (!bInParentMoved && IsValid(FollowedActor) && (bIsAttachedToReferenceActor || bIsReferenceActor))
329   Вызывает MarkModifierDirty()
```

<a id="sym-827533"></a>

## UActorModifierAutoFollowModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 333 · function

```
void UActorModifierAutoFollowModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 333–363

```
335 Объявляет — const AActor* ActorModified = GetModifiedActor();
336 Если (!IsValid(ActorModified))
338   Завершает вызов без значения
341 Объявляет — const AActor* FollowedActor = ReferenceActor.ReferenceActorWeak.Get();
342 Объявляет — const UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(false);
344 Если (!InActor || !FollowedActor || !LayoutShared)
346   Завершает вызов без значения
349 Объявляет — const bool bIsReferenceActor = FollowedActor == InActor;
350 Объявляет — const bool bIsAttachedToReferenceActor = InActor->IsAttachedTo(FollowedActor);
352 Если (!bIsReferenceActor && !bIsAttachedToReferenceActor)
354   Завершает вызов без значения
357 Объявляет — const bool bModifierDirtyable = IsModifierDirtyable();
359 Если (bModifierDirtyable)
361   Вызывает MarkModifierDirty()
```

<a id="sym-827534"></a>

## UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 365 · function

```
void UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 365–383

```
367 Вызывает Super::OnSceneTreeTrackedActorChanged(InIdx, InPreviousActor, InNewActor)
369 Если (InNewActor == GetModifiedActor())
371   Вызывает OnReferenceActorChanged()
372   Завершает вызов без значения
376 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
378   Вызывает TransformExtension->UntrackActor(InPreviousActor)
379   Вызывает TransformExtension->TrackActor(InNewActor, true)
382 Вызывает MarkModifierDirty()
```

<a id="sym-827535"></a>

## UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 385 · function

```
void UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 385–401

```
389 Вызывает Super::OnSceneTreeTrackedActorChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
392 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
394   Вызывает TransformExtension->UntrackActors(InPreviousChildrenActors)
395   Вызывает TransformExtension->TrackActors(InNewChildrenActors, false)
398 Записывает в ChildrenActorsWeak значение InNewChildrenActors
400 Вызывает MarkModifierDirty()
```

<a id="sym-827536"></a>

## UActorModifierAutoFollowModifier::OnReferenceActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierAutoFollowModifier.cpp, строка 403 · function

```
void UActorModifierAutoFollowModifier::OnReferenceActorChanged()
```

AST · строки 403–418

```
405 Объявляет — const AActor* FollowerActor = GetModifiedActor();
406 Объявляет — const AActor* TrackedActor = ReferenceActor.ReferenceActorWeak.Get();
408 Если (TrackedActor == FollowerActor || FollowerActor->IsAttachedTo(TrackedActor))
411   Записывает в ReferenceActor.ReferenceActorWeak значение nullptr
414 Если (const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
416   Вызывает SceneExtension->CheckTrackedActorUpdate(0)
```

<a id="sym-827537"></a>

## UActorModifierGridArrangeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 12 · function

```
void UActorModifierGridArrangeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 12–30

```
14 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
16 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
18 Объявляет — static const FName CountPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierGridArrangeModifier, Count);
19 Объявляет — static const FName SpreadPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierGridArrangeModifier, Spread);
20 Объявляет — static const FName StartCornerPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierGridArrangeModifier, StartCorner);
21 Объявляет — static const FName StartDirectionPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierGridArrangeModifier, StartDirection);
23 Если (MemberName == CountPropertyName || MemberName == SpreadPropertyName || MemberName == StartCornerPropertyName || MemberName == StartDirectionPropertyName)
28   Вызывает MarkModifierDirty()
```

<a id="sym-827538"></a>

## UActorModifierGridArrangeModifier::SetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 33 · function

```
void UActorModifierGridArrangeModifier::SetCount(const FIntPoint & InCount)
```

AST · строки 33–44

```
35 Объявляет — const FIntPoint NewCount = InCount.ComponentMax(FIntPoint(1, 1));
37 Если (Count == NewCount)
39   Завершает вызов без значения
42 Записывает в Count значение NewCount
43 Вызывает MarkModifierDirty()
```

<a id="sym-827539"></a>

## UActorModifierGridArrangeModifier::SetSpread

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 46 · function

```
void UActorModifierGridArrangeModifier::SetSpread(const FVector2D & InSpread)
```

AST · строки 46–55

```
48 Если (Spread == InSpread)
50   Завершает вызов без значения
53 Записывает в Spread значение InSpread
54 Вызывает MarkModifierDirty()
```

<a id="sym-827540"></a>

## UActorModifierGridArrangeModifier::SetStartCorner

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 57 · function

```
void UActorModifierGridArrangeModifier::SetStartCorner(EActorModifierGridArrangeCorner2D InCorner)
```

AST · строки 57–66

```
59 Если (StartCorner == InCorner)
61   Завершает вызов без значения
64 Записывает в StartCorner значение InCorner
65 Вызывает MarkModifierDirty()
```

<a id="sym-827541"></a>

## UActorModifierGridArrangeModifier::SetStartDirection

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 68 · function

```
void UActorModifierGridArrangeModifier::SetStartDirection(EActorModifierGridArrangeDirection InDirection)
```

AST · строки 68–77

```
70 Если (StartDirection == InDirection)
72   Завершает вызов без значения
75 Записывает в StartDirection значение InDirection
76 Вызывает MarkModifierDirty()
```

<a id="sym-827542"></a>

## UActorModifierGridArrangeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 79 · function

```
void UActorModifierGridArrangeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 79–89

```
81 Вызывает Super::OnModifierCDOSetup(InMetadata)
83 Вызывает InMetadata.SetName(TEXT("GridArrange"))
84 Вызывает InMetadata.SetCategory(TEXT("Layout"))
85 Ветка препроцессора — #if WITH_EDITOR
86   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Grid Arrange"))
87   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Positions child actors in a 2D grid format"))
```

<a id="sym-827543"></a>

## UActorModifierGridArrangeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 91 · function

```
void UActorModifierGridArrangeModifier::Apply()
```

AST · строки 91–205

```
93 Объявляет — AActor* const ModifyActor = GetModifiedActor();
95 Объявляет — const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>();
96 Если (!SceneExtension)
98   Вызывает Fail(LOCTEXT("InvalidSceneExtension", "Scene extension could not be found"))
99   Завершает вызов без значения
102 Если (Count.X < 1 || Count.Y < 1)
104   Вызывает Fail(LOCTEXT("InvalidGridCount", "Count must be greater than 0"))
105   Завершает вызов без значения
108 Объявляет — const TArray<TWeakObjectPtr<AActor>> AttachedActors = SceneExtension->GetDirectChildrenActor(ModifyActor);
109 Объявляет — const int32 TotalSlotCount = Count.X * Count.Y;
110 Объявляет — const int32 AttachedActorCount = AttachedActors.Num();
112 Объявляет — auto GetGridX = [this](const int32 ChildIndex) { return StartDirection == EActorModifierGridArrangeDirection::Horizontal ? ChildIndex % Count.X : ChildIndex / Count.X; };
118 Объявляет — auto GetGridY = [this](const int32 ChildIndex) { return StartDirection == EActorModifierGridArrangeDirection::Horizontal ? ChildIndex / Count.X : ChildIndex % Count.X; };
125 Объявляет — auto GetReversedGridX = [this, GetGridX](const int32 ChildIndex) { return (Count.X - 1) - GetGridX(ChildIndex); };
126 Объявляет — auto GetReversedGridY = [this, GetGridY](const int32 ChildIndex) { return (Count.Y - 1) - GetGridY(ChildIndex); };
128 Объявляет — constexpr bool bCreate = true;
129 Объявляет — UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(bCreate);
130 Объявляет — UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(bCreate);
132 Если (!VisibilityShared || !LayoutShared)
134   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid modifier shared object retrieved"))
135   Завершает вызов без значения
138 Объявляет — TSet<TWeakObjectPtr<AActor>> NewChildrenActorsWeak;
139 Цикл — for (int32 ChildIndex = 0; ChildIndex < AttachedActorCount; ++ChildIndex)
141   Объявляет — AActor* AttachedActor = AttachedActors[ChildIndex].Get();
143   Если (!AttachedActor)
145     Переходит к следующей итерации — continue;
150   Объявляет — TArray<AActor*> ChildrenActors { AttachedActor };
151   Вызывает AttachedActor->GetAttachedActors(ChildrenActors, false, true)
152   Перебор — for (AActor* ChildActor : ChildrenActors)
154     Вызывает NewChildrenActorsWeak.Add(ChildActor)
159   Если (AttachedActor->GetAttachParentActor() != ModifyActor)
161     Переходит к следующей итерации — continue;
165   Объявляет — const bool bIsVisible = ChildIndex < TotalSlotCount;
166   Вызывает VisibilityShared->SetActorVisibility(this, AttachedActor, !bIsVisible, true)
168   Объявляет — FVector RelativeOffset = FVector::ZeroVector;
169   Выбор ветви — switch (StartCorner)
171     Ветка EActorModifierGridArrangeCorner2D::TopLeft
172       Записывает в RelativeOffset.Y значение GetGridX(ChildIndex)
173       Записывает в RelativeOffset.Z значение GetGridY(ChildIndex)
174       Выходит из ближайшего цикла или switch — break;
175     Ветка EActorModifierGridArrangeCorner2D::TopRight
176       Записывает в RelativeOffset.Y значение -GetReversedGridX(ChildIndex)
177       Записывает в RelativeOffset.Z значение GetGridY(ChildIndex)
178       Выходит из ближайшего цикла или switch — break;
179     Ветка EActorModifierGridArrangeCorner2D::BottomLeft
180       Записывает в RelativeOffset.Y значение GetGridX(ChildIndex)
181       Записывает в RelativeOffset.Z значение -GetReversedGridY(ChildIndex)
182       Выходит из ближайшего цикла или switch — break;
183     Ветка EActorModifierGridArrangeCorner2D::BottomRight
184       Записывает в RelativeOffset.Y значение -GetReversedGridX(ChildIndex)
185       Записывает в RelativeOffset.Z значение -GetReversedGridY(ChildIndex)
186       Выходит из ближайшего цикла или switch — break;
189   Обновляет RelativeOffset.Y операцией *= с Spread.X
190   Обновляет RelativeOffset.Z операцией *= с -Spread.Y
193   Вызывает LayoutShared->SaveActorState(this, AttachedActor)
194   Вызывает AttachedActor->SetActorRelativeLocation(RelativeOffset)
198 Объявляет — const TSet<TWeakObjectPtr<AActor>> UntrackActors = ChildrenActorsWeak.Difference(NewChildrenActorsWeak);
199 Вызывает LayoutShared->RestoreActorsState(this, UntrackActors)
200 Вызывает VisibilityShared->RestoreActorsState(this, UntrackActors)
202 Записывает в ChildrenActorsWeak значение NewChildrenActorsWeak
204 Вызывает Next()
```

<a id="sym-827544"></a>

## UActorModifierGridArrangeModifier::Apply::__anon71c3bd880102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 113 · function

```
UActorModifierGridArrangeModifier::Apply::__anon71c3bd880102(const int32 ChildIndex)
```

Лямбда AST · строки 113–117

```
112 Захват лямбды — [this]
114 Возвращает StartDirection == EActorModifierGridArrangeDirection::Horizontal ? ChildIndex % Count.X : ChildIndex / Count.X
```

<a id="sym-827545"></a>

## UActorModifierGridArrangeModifier::Apply::__anon71c3bd880202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 119 · function

```
UActorModifierGridArrangeModifier::Apply::__anon71c3bd880202(const int32 ChildIndex)
```

Лямбда AST · строки 119–123

```
118 Захват лямбды — [this]
120 Возвращает StartDirection == EActorModifierGridArrangeDirection::Horizontal ? ChildIndex / Count.X : ChildIndex % Count.X
```

<a id="sym-827546"></a>

## UActorModifierGridArrangeModifier::Apply::__anon71c3bd880302

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 125 · function

```
UActorModifierGridArrangeModifier::Apply::__anon71c3bd880302(const int32 ChildIndex)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this, GetGridX]
125 Возвращает (Count.X - 1) - GetGridX(ChildIndex)
```

<a id="sym-827547"></a>

## UActorModifierGridArrangeModifier::Apply::__anon71c3bd880402

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierGridArrangeModifier.cpp, строка 126 · function

```
UActorModifierGridArrangeModifier::Apply::__anon71c3bd880402(const int32 ChildIndex)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this, GetGridY]
126 Возвращает (Count.Y - 1) - GetGridY(ChildIndex)
```

<a id="sym-827548"></a>

## UActorModifierJustifyModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 13 · function

```
void UActorModifierJustifyModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 13–24

```
15 Вызывает Super::OnModifierCDOSetup(InMetadata)
17 Вызывает InMetadata.AllowTick(true)
18 Вызывает InMetadata.SetName(TEXT("Justify"))
19 Вызывает InMetadata.SetCategory(TEXT("Layout"))
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Justify"))
22   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Aligns child actors according to the specified justification option, based on their bounding boxes"))
```

<a id="sym-827549"></a>

## UActorModifierJustifyModifier::IsModifierDirtyable

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 26 · function

```
bool UActorModifierJustifyModifier::IsModifierDirtyable() const
```

AST · строки 26–44

```
28 Объявляет — const AActor* ActorModified = GetModifiedActor();
29 Если (!IsValid(ActorModified))
31   Возвращает Super::IsModifierDirtyable()
34 Объявляет — constexpr bool bSkipHidden = true;
35 Объявляет — constexpr bool bTransformBox = false;
36 Объявляет — const FBox TrackedActorLocalBounds = UE::ActorModifier::ActorUtils::GetActorsBounds(ChildrenActorsWeak, ActorModified->GetActorTransform(), bSkipHidden, bTransformBox);
38 Если (TrackedActorLocalBounds.Equals(CachedTrackedBounds, 0.01))
40   Возвращает Super::IsModifierDirtyable()
43 Возвращает true
```

<a id="sym-827550"></a>

## UActorModifierJustifyModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 46 · function

```
void UActorModifierJustifyModifier::OnModifiedActorTransformed()
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-827551"></a>

## UActorModifierJustifyModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 51 · function

```
void UActorModifierJustifyModifier::Apply()
```

AST · строки 51–127

```
53 Объявляет — const AActor* const ActorModified = GetModifiedActor();
56 Объявляет — TSet<TWeakObjectPtr<AActor>> NewChildrenActorsWeak;
57 Вызывает GetChildrenActors(NewChildrenActorsWeak)
60 Объявляет — constexpr bool bSkipHidden = true;
61 Объявляет — constexpr bool bTransformBox = false;
62 Записывает в CachedTrackedBounds значение UE::ActorModifier::ActorUtils::GetActorsBounds(NewChildrenActorsWeak, ActorModified->GetActorTransform(), bSkipHidden, bTransformBox)
64 Объявляет — FVector BoundsCenter;
65 Объявляет — FVector BoundsExtent;
66 Вызывает CachedTrackedBounds.GetCenterAndExtents(BoundsCenter, BoundsExtent)
68 Объявляет — const FVector AlignmentOffset = GetAlignmentOffset(BoundsExtent);
69 Объявляет — const FVector AnchorOffsetVector = GetAnchorOffset();
73 Объявляет — const FVector ConstraintVector = GetConstraintVector(BoundsCenter, FVector::ZeroVector);
74 Объявляет — const FVector ChildLocationOffset = ConstraintVector + AlignmentOffset - AnchorOffsetVector;
76 Объявляет — constexpr bool bCreate = true;
77 Объявляет — UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(bCreate);
79 Если (!LayoutShared)
81   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid modifier shared object retrieved"))
82   Завершает вызов без значения
86 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
88   Вызывает TransformExtension->UntrackActors(ChildrenActorsWeak)
92 Если (FActorModifierRenderStateUpdateExtension* RenderExtension = GetExtension<FActorModifierRenderStateUpdateExtension>())
94   Вызывает RenderExtension->SetTrackedActorsVisibility(NewChildrenActorsWeak)
98 Перебор — for (TWeakObjectPtr<AActor>& ChildActorWeak : NewChildrenActorsWeak)
100   Если (AActor* const Child = ChildActorWeak.Get())
102     Если (Child->GetAttachParentActor() != ActorModified)
104       Переходит к следующей итерации — continue;
107     Вызывает LayoutShared->SaveActorState(this, Child)
109     Объявляет — const FVector RelativeLocation = Child->GetRootComponent()->GetRelativeLocation();
110     Объявляет — const FVector DesiredLocation = RelativeLocation - ChildLocationOffset;
112     Вызывает Child->SetActorRelativeLocation(DesiredLocation)
117 Вызывает LayoutShared->RestoreActorsState(this, ChildrenActorsWeak.Difference(NewChildrenActorsWeak))
119 Записывает в ChildrenActorsWeak значение NewChildrenActorsWeak
121 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
123   Вызывает TransformExtension->TrackActors(ChildrenActorsWeak, true)
126 Вызывает Next()
```

<a id="sym-827552"></a>

## UActorModifierJustifyModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 130 · function

```
void UActorModifierJustifyModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 130–150

```
132 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
134 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
136 Объявляет — static const TSet<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, HorizontalAlignment), GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, VerticalAlignment), GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, DepthAlignment), GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, HorizontalAnchor), GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, VerticalAnchor), GET_MEMBER_NAME_CHECKED(UActorModifierJustifyModifier, DepthAnchor) };
146 Если (PropertyNames.Contains(PropertyName))
148   Вызывает MarkModifierDirty()
```

<a id="sym-827553"></a>

## UActorModifierJustifyModifier::SetHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 153 · function

```
void UActorModifierJustifyModifier::SetHorizontalAlignment(EActorModifierJustifyHorizontal InHorizontalAlignment)
```

AST · строки 153–158

```
155 Записывает в HorizontalAlignment значение InHorizontalAlignment
157 Вызывает MarkModifierDirty()
```

<a id="sym-827554"></a>

## UActorModifierJustifyModifier::SetVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 160 · function

```
void UActorModifierJustifyModifier::SetVerticalAlignment(EActorModifierJustifyVertical InVerticalAlignment)
```

AST · строки 160–165

```
162 Записывает в VerticalAlignment значение InVerticalAlignment
164 Вызывает MarkModifierDirty()
```

<a id="sym-827555"></a>

## UActorModifierJustifyModifier::SetDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 167 · function

```
void UActorModifierJustifyModifier::SetDepthAlignment(EActorModifierJustifyDepth InDepthAlignment)
```

AST · строки 167–172

```
169 Записывает в DepthAlignment значение InDepthAlignment
171 Вызывает MarkModifierDirty()
```

<a id="sym-827556"></a>

## UActorModifierJustifyModifier::SetHorizontalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 174 · function

```
void UActorModifierJustifyModifier::SetHorizontalAnchor(const float InHorizontalAnchor)
```

AST · строки 174–179

```
176 Записывает в HorizontalAnchor значение InHorizontalAnchor
178 Вызывает MarkModifierDirty()
```

<a id="sym-827557"></a>

## UActorModifierJustifyModifier::SetVerticalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 181 · function

```
void UActorModifierJustifyModifier::SetVerticalAnchor(const float InVerticalAnchor)
```

AST · строки 181–186

```
183 Записывает в VerticalAnchor значение InVerticalAnchor
185 Вызывает MarkModifierDirty()
```

<a id="sym-827558"></a>

## UActorModifierJustifyModifier::SetDepthAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 188 · function

```
void UActorModifierJustifyModifier::SetDepthAnchor(const float InDepthAnchor)
```

AST · строки 188–193

```
190 Записывает в DepthAnchor значение InDepthAnchor
192 Вызывает MarkModifierDirty()
```

<a id="sym-827559"></a>

## UActorModifierJustifyModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 195 · function

```
void UActorModifierJustifyModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 195–200

```
198 Пустое тело функции.
```

<a id="sym-827560"></a>

## UActorModifierJustifyModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 202 · function

```
void UActorModifierJustifyModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 202–225

```
204 Вызывает Super::OnRenderStateUpdated(InActor, InComponent)
206 Объявляет — const AActor* ActorModified = GetModifiedActor();
207 Если (!IsValid(ActorModified))
209   Завершает вызов без значения
213 Если (InActor->GetAttachParentActor() != ActorModified)
215   Завершает вызов без значения
219 Объявляет — const bool bModifierDirtyable = IsModifierDirtyable();
221 Если (bModifierDirtyable)
223   Вызывает MarkModifierDirty()
```

<a id="sym-827561"></a>

## UActorModifierJustifyModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 227 · function

```
void UActorModifierJustifyModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 227–243

```
229 Вызывает Super::OnActorVisibilityChanged(InActor)
231 Объявляет — const AActor* ActorModified = GetModifiedActor();
232 Если (!IsValid(ActorModified))
234   Завершает вызов без значения
237 Если (!InActor->IsAttachedTo(ActorModified))
239   Завершает вызов без значения
242 Вызывает MarkModifierDirty()
```

<a id="sym-827562"></a>

## UActorModifierJustifyModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 245 · function

```
void UActorModifierJustifyModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 245–270

```
247 Вызывает Super::OnTransformUpdated(InActor, bInParentMoved)
249 Объявляет — const AActor* ActorModified = GetModifiedActor();
250 Если (!ActorModified || !InActor)
252   Завершает вызов без значения
255 Если (!InActor->IsAttachedTo(ActorModified))
257   Завершает вызов без значения
260 Если (bInParentMoved)
262   Завершает вызов без значения
266 Если (HasHorizontalAlignment() || HasVerticalAlignment() || HasDepthAlignment())
268   Вызывает MarkModifierDirty()
```

<a id="sym-827563"></a>

## UActorModifierJustifyModifier::MakeConstrainedAxisVector

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 272 · function

```
FVector UActorModifierJustifyModifier::MakeConstrainedAxisVector() const
```

AST · строки 272–282

```
279 Возвращает FVector(static_cast<float>(HasDepthAlignment()), static_cast<float>(HasHorizontalAlignment()), static_cast<float>(HasVerticalAlignment()))
```

<a id="sym-827564"></a>

## UActorModifierJustifyModifier::GetChildrenActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 284 · function

```
void UActorModifierJustifyModifier::GetChildrenActors(TSet<TWeakObjectPtr<AActor>> & OutChildren) const
```

AST · строки 284–294

```
286 Вызывает ForEachActor<AActor>([this, &OutChildren](AActor* InActor)->bool { if (IsValid(InActor)) { OutChildren.Add(InActor); } return true; }, EActorModifierCoreLookup::AllChildren)
```

<a id="sym-827565"></a>

## UActorModifierJustifyModifier::GetChildrenActors::__anon0329ec900102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 287 · function

```
bool UActorModifierJustifyModifier::GetChildrenActors::__anon0329ec900102(AActor* InActor)
```

Лямбда AST · строки 287–293

```
286 Захват лямбды — [this, &OutChildren]
288 Если (IsValid(InActor))
290   Вызывает OutChildren.Add(InActor)
292 Возвращает true
```

<a id="sym-827566"></a>

## UActorModifierJustifyModifier::GetTrackedActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 296 · function

```
void UActorModifierJustifyModifier::GetTrackedActors(const TSet<TWeakObjectPtr<AActor>> & InChildrenActors,TArray<TWeakObjectPtr<const AActor>> & OutTrackedActors) const
```

AST · строки 296–314

```
298 Перебор — for (const TWeakObjectPtr<AActor>& ChildActorWeak : InChildrenActors)
300   Объявляет — const AActor* ChildActor = ChildActorWeak.Get();
301   Если (!IsValid(ChildActor))
303     Переходит к следующей итерации — continue;
307   Если (!UE::ActorModifier::ActorUtils::IsActorVisible(ChildActor))
309     Переходит к следующей итерации — continue;
312   Вызывает OutTrackedActors.Add(ChildActor)
```

<a id="sym-827567"></a>

## UActorModifierJustifyModifier::GetConstraintVector

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 316 · function

```
FVector UActorModifierJustifyModifier::GetConstraintVector(const FVector & InBoundsCenter,const FVector & InModifiedActorPosition) const
```

AST · строки 316–325

```
318 Объявляет — const FVector BoundsCenterToModifiedActor = InBoundsCenter - InModifiedActorPosition;
319 Объявляет — const FVector ConstrainedAxisVector = MakeConstrainedAxisVector();
322 Объявляет — const FVector ConstraintVector = ConstrainedAxisVector * BoundsCenterToModifiedActor;
324 Возвращает ConstraintVector
```

<a id="sym-827568"></a>

## UActorModifierJustifyModifier::HasDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 327 · function

```
bool UActorModifierJustifyModifier::HasDepthAlignment() const
```

Результат определяет оператор != для левого операнда DepthAlignment и правого операнда EActorModifierJustifyDepth::None.

AST · строки 327–330

```
329 Возвращает DepthAlignment != EActorModifierJustifyDepth::None
```

<a id="sym-827569"></a>

## UActorModifierJustifyModifier::HasHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 332 · function

```
bool UActorModifierJustifyModifier::HasHorizontalAlignment() const
```

Результат определяет оператор != для левого операнда HorizontalAlignment и правого операнда EActorModifierJustifyHorizontal::None.

AST · строки 332–335

```
334 Возвращает HorizontalAlignment != EActorModifierJustifyHorizontal::None
```

<a id="sym-827570"></a>

## UActorModifierJustifyModifier::HasVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 337 · function

```
bool UActorModifierJustifyModifier::HasVerticalAlignment() const
```

Результат определяет оператор != для левого операнда VerticalAlignment и правого операнда EActorModifierJustifyVertical::None.

AST · строки 337–340

```
339 Возвращает VerticalAlignment != EActorModifierJustifyVertical::None
```

<a id="sym-827571"></a>

## UActorModifierJustifyModifier::GetAnchorOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 342 · function

```
FVector UActorModifierJustifyModifier::GetAnchorOffset() const
```

AST · строки 342–379

```
346 Объявляет — FVector AnchorOffsetVector = FVector(DepthAnchor, HorizontalAnchor, VerticalAnchor);
349 Выбор ветви — switch (DepthAlignment)
351   Ветка EActorModifierJustifyDepth::None
352     Записывает в AnchorOffsetVector.X значение 0.0f
353     Выходит из ближайшего цикла или switch — break;
354   Ветка default
355     Выходит из ближайшего цикла или switch — break;
359 Выбор ветви — switch (HorizontalAlignment)
361   Ветка EActorModifierJustifyHorizontal::None
362     Записывает в AnchorOffsetVector.Y значение 0.0f
363     Выходит из ближайшего цикла или switch — break;
364   Ветка default
365     Выходит из ближайшего цикла или switch — break;
369 Выбор ветви — switch (VerticalAlignment)
371   Ветка EActorModifierJustifyVertical::None
372     Записывает в AnchorOffsetVector.Z значение 0.0f
373     Выходит из ближайшего цикла или switch — break;
374   Ветка default
375     Выходит из ближайшего цикла или switch — break;
378 Возвращает AnchorOffsetVector
```

<a id="sym-827572"></a>

## UActorModifierJustifyModifier::GetAlignmentOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierJustifyModifier.cpp, строка 381 · function

```
FVector UActorModifierJustifyModifier::GetAlignmentOffset(const FVector & InExtent) const
```

AST · строки 381–447

```
384 Объявляет — FVector AlignmentOffset = FVector::ZeroVector;
387 Выбор ветви — switch (DepthAlignment)
389   Ветка EActorModifierJustifyDepth::None
390     Записывает в AlignmentOffset.X значение 0.0f
391     Выходит из ближайшего цикла или switch — break;
393   Ветка EActorModifierJustifyDepth::Front
394     Записывает в AlignmentOffset.X значение InExtent.X
395     Выходит из ближайшего цикла или switch — break;
397   Ветка EActorModifierJustifyDepth::Center
398     Записывает в AlignmentOffset.X значение 0.0f
399     Выходит из ближайшего цикла или switch — break;
401   Ветка EActorModifierJustifyDepth::Back
402     Записывает в AlignmentOffset.X значение -InExtent.X
403     Выходит из ближайшего цикла или switch — break;
407 Выбор ветви — switch (HorizontalAlignment)
409   Ветка EActorModifierJustifyHorizontal::None
410     Записывает в AlignmentOffset.Y значение 0.0f
411     Выходит из ближайшего цикла или switch — break;
413   Ветка EActorModifierJustifyHorizontal::Left
414     Записывает в AlignmentOffset.Y значение -InExtent.Y
415     Выходит из ближайшего цикла или switch — break;
417   Ветка EActorModifierJustifyHorizontal::Center
418     Записывает в AlignmentOffset.Y значение 0.0f
419     Выходит из ближайшего цикла или switch — break;
421   Ветка EActorModifierJustifyHorizontal::Right
422     Записывает в AlignmentOffset.Y значение InExtent.Y
423     Выходит из ближайшего цикла или switch — break;
427 Выбор ветви — switch (VerticalAlignment)
429   Ветка EActorModifierJustifyVertical::None
430     Записывает в AlignmentOffset.Z значение 0.0f
431     Выходит из ближайшего цикла или switch — break;
433   Ветка EActorModifierJustifyVertical::Top
434     Записывает в AlignmentOffset.Z значение InExtent.Z
435     Выходит из ближайшего цикла или switch — break;
437   Ветка EActorModifierJustifyVertical::Center
438     Записывает в AlignmentOffset.Z значение 0.0f
439     Выходит из ближайшего цикла или switch — break;
441   Ветка EActorModifierJustifyVertical::Bottom
442     Записывает в AlignmentOffset.Z значение -InExtent.Z
443     Выходит из ближайшего цикла или switch — break;
446 Возвращает AlignmentOffset
```

<a id="sym-827573"></a>

## UActorModifierLookAtModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 13 · function

```
void UActorModifierLookAtModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 13–30

```
15 Вызывает Super::OnModifierAdded(InReason)
17 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
19 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
21   Вызывает SceneExtension->TrackSceneTree(0, &ReferenceActor)
24 Если (InReason == EActorModifierCoreEnableReason::User)
26   Записывает в OrientationAxis значение EActorModifierAxis::X
29 Записывает в bDeprecatedPropertiesMigrated значение true
```

<a id="sym-827574"></a>

## UActorModifierLookAtModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 32 · function

```
void UActorModifierLookAtModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 32–40

```
34 Вызывает Super::OnModifierEnabled(InReason)
36 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(/** CreateIfNone */true))
38   Вызывает LayoutShared->SaveActorState(this, GetModifiedActor(), EActorModifierTransformSharedState::Rotation)
```

<a id="sym-827575"></a>

## UActorModifierLookAtModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 42 · function

```
void UActorModifierLookAtModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 42–50

```
44 Вызывает Super::OnModifierDisabled(InReason)
46 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(/** CreateIfNone */false))
48   Вызывает LayoutShared->RestoreActorState(this, GetModifiedActor(), EActorModifierTransformSharedState::Rotation)
```

<a id="sym-827576"></a>

## UActorModifierLookAtModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 52 · function

```
void UActorModifierLookAtModifier::Apply()
```

AST · строки 52–67

```
54 Объявляет — AActor* const ModifyActor = GetModifiedActor();
56 Объявляет — const AActor* LookActor = ReferenceActor.ReferenceActorWeak.Get();
57 Если (!IsValid(LookActor))
59   Вызывает Next()
60   Завершает вызов без значения
63 Объявляет — const FRotator NewRotation = UE::ActorModifier::ActorUtils::FindLookAtRotation(ModifyActor->GetActorLocation(), LookActor->GetActorLocation(), OrientationAxis, bFlipAxis);
64 Вызывает ModifyActor->SetActorRotation(NewRotation)
66 Вызывает Next()
```

<a id="sym-827577"></a>

## UActorModifierLookAtModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 69 · function

```
void UActorModifierLookAtModifier::OnModifiedActorTransformed()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает MarkModifierDirty()
```

<a id="sym-827578"></a>

## UActorModifierLookAtModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 74 · function

```
void UActorModifierLookAtModifier::PostLoad()
```

AST с фрагментами · строки 74–97

```
76 Если (!bDeprecatedPropertiesMigrated && ReferenceActor.ReferenceContainer == EActorModifierReferenceContainer::Other && ReferenceActor.ReferenceActorWeak == nullptr)
80   Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
81   Записывает в ReferenceActor.ReferenceActorWeak значение ReferenceActorWeak
82   Записывает в ReferenceActor.bSkipHiddenActors значение false
84   Записывает в bDeprecatedPropertiesMigrated значение true
87 Если (OrientationAxis == EActorModifierAxis::None)
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OrientationAxis = static_cast<EActorModifierAxis>(1 << static_cast<int32>(Axis));
93   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
96 Вызывает Super::PostLoad()
```

<a id="sym-827579"></a>

## UActorModifierLookAtModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 100 · function

```
void UActorModifierLookAtModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 100–119

```
102 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
104 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
106 Объявляет — static const FName ReferenceActorPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierLookAtModifier, ReferenceActor);
107 Объявляет — static const FName OrientationAxisPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierLookAtModifier, OrientationAxis);
108 Объявляет — static const FName FlipAxisPropertyName = GET_MEMBER_NAME_CHECKED(UActorModifierLookAtModifier, bFlipAxis);
110 Если (MemberName == ReferenceActorPropertyName)
112   Вызывает OnReferenceActorChanged()
114 Иначе
114   Если (MemberName == OrientationAxisPropertyName || MemberName == FlipAxisPropertyName)
117     Вызывает MarkModifierDirty()
```

<a id="sym-827580"></a>

## UActorModifierLookAtModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 121 · function

```
void UActorModifierLookAtModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 121–126

```
123 Вызывает OnReferenceActorChanged()
125 Вызывает Super::PostTransacted(TransactionEvent)
```

<a id="sym-827581"></a>

## UActorModifierLookAtModifier::SetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 129 · function

```
void UActorModifierLookAtModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

AST · строки 129–138

```
131 Если (ReferenceActor == InReferenceActor)
133   Завершает вызов без значения
136 Записывает в ReferenceActor значение InReferenceActor
137 Вызывает OnReferenceActorChanged()
```

<a id="sym-827582"></a>

## UActorModifierLookAtModifier::OnReferenceActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 140 · function

```
void UActorModifierLookAtModifier::OnReferenceActorChanged()
```

AST · строки 140–151

```
142 Если (ReferenceActor.ReferenceActorWeak.Get() == GetModifiedActor())
144   Записывает в ReferenceActor.ReferenceActorWeak значение nullptr
147 Если (const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
149   Вызывает SceneExtension->CheckTrackedActorUpdate(0)
```

<a id="sym-827583"></a>

## UActorModifierLookAtModifier::SetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 153 · function

```
void UActorModifierLookAtModifier::SetOrientationAxis(EActorModifierAxis InAxis)
```

AST · строки 153–162

```
155 Если (OrientationAxis == InAxis || OrientationAxis == EActorModifierAxis::None)
157   Завершает вызов без значения
160 Записывает в OrientationAxis значение InAxis
161 Вызывает MarkModifierDirty()
```

<a id="sym-827584"></a>

## UActorModifierLookAtModifier::SetFlipAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 164 · function

```
void UActorModifierLookAtModifier::SetFlipAxis(const bool bInFlipAxis)
```

AST · строки 164–173

```
166 Если (bFlipAxis == bInFlipAxis)
168   Завершает вызов без значения
171 Записывает в bFlipAxis значение bInFlipAxis
172 Вызывает MarkModifierDirty()
```

<a id="sym-827585"></a>

## UActorModifierLookAtModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 175 · function

```
void UActorModifierLookAtModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 175–185

```
177 Вызывает Super::OnModifierCDOSetup(InMetadata)
179 Вызывает InMetadata.SetName(TEXT("LookAt"))
180 Вызывает InMetadata.SetCategory(TEXT("Layout"))
181 Ветка препроцессора — #if WITH_EDITOR
182   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Look At"))
183   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Rotates an actor to face another actor"))
```

<a id="sym-827586"></a>

## UActorModifierLookAtModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 187 · function

```
void UActorModifierLookAtModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 187–193

```
189 Если (InActor && InActor == ReferenceActor.ReferenceActorWeak.Get())
191   Вызывает MarkModifierDirty()
```

<a id="sym-827587"></a>

## UActorModifierLookAtModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierLookAtModifier.cpp, строка 195 · function

```
void UActorModifierLookAtModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 195–213

```
197 Вызывает Super::OnSceneTreeTrackedActorChanged(InIdx, InPreviousActor, InNewActor)
199 Если (InNewActor == GetModifiedActor())
201   Вызывает OnReferenceActorChanged()
202   Завершает вызов без значения
206 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
208   Вызывает TransformExtension->UntrackActor(InPreviousActor)
209   Вызывает TransformExtension->TrackActor(InNewActor, true)
212 Вызывает MarkModifierDirty()
```

<a id="sym-827588"></a>

## UActorModifierRadialArrangeModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 13 · function

```
void UActorModifierRadialArrangeModifier::PostLoad()
```

AST с фрагментами · строки 13–25

```
15 Вызывает Super::PostLoad()
17 Если (OrientationAxis == EActorModifierAxis::None)
19   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OrientationAxis = static_cast<EActorModifierAxis>(1 << static_cast<int32>(OrientAxis));
23   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-827589"></a>

## UActorModifierRadialArrangeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 28 · function

```
void UActorModifierRadialArrangeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–54

```
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
32 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
34 Объявляет — static const TSet<FName> PropertiesName = { GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, Count), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, Rings), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, InnerRadius), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, OuterRadius), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, StartAngle), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, EndAngle), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, Arrangement), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, bStartFromOuterRadius), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, bOrient), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, OrientationAxis), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, BaseOrientation), GET_MEMBER_NAME_CHECKED(UActorModifierRadialArrangeModifier, bFlipOrient) };
50 Если (PropertiesName.Contains(MemberName))
52   Вызывает MarkModifierDirty()
```

<a id="sym-827590"></a>

## UActorModifierRadialArrangeModifier::SetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 57 · function

```
void UActorModifierRadialArrangeModifier::SetCount(const int32 InCount)
```

AST · строки 57–66

```
59 Если (Count == InCount)
61   Завершает вызов без значения
64 Записывает в Count значение InCount
65 Вызывает MarkModifierDirty()
```

<a id="sym-827591"></a>

## UActorModifierRadialArrangeModifier::SetRings

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 68 · function

```
void UActorModifierRadialArrangeModifier::SetRings(const int32 InRings)
```

AST · строки 68–77

```
70 Если (Rings == InRings)
72   Завершает вызов без значения
75 Записывает в Rings значение InRings
76 Вызывает MarkModifierDirty()
```

<a id="sym-827592"></a>

## UActorModifierRadialArrangeModifier::SetInnerRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 79 · function

```
void UActorModifierRadialArrangeModifier::SetInnerRadius(const float InInnerRadius)
```

AST · строки 79–88

```
81 Если (FMath::IsNearlyEqual(InnerRadius, InInnerRadius))
83   Завершает вызов без значения
86 Записывает в InnerRadius значение InInnerRadius
87 Вызывает MarkModifierDirty()
```

<a id="sym-827593"></a>

## UActorModifierRadialArrangeModifier::SetOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 90 · function

```
void UActorModifierRadialArrangeModifier::SetOuterRadius(const float InOuterRadius)
```

AST · строки 90–99

```
92 Если (FMath::IsNearlyEqual(OuterRadius, InOuterRadius))
94   Завершает вызов без значения
97 Записывает в OuterRadius значение InOuterRadius
98 Вызывает MarkModifierDirty()
```

<a id="sym-827594"></a>

## UActorModifierRadialArrangeModifier::SetStartAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 101 · function

```
void UActorModifierRadialArrangeModifier::SetStartAngle(const float InStartAngle)
```

AST · строки 101–110

```
103 Если (FMath::IsNearlyEqual(StartAngle, InStartAngle))
105   Завершает вызов без значения
108 Записывает в StartAngle значение InStartAngle
109 Вызывает MarkModifierDirty()
```

<a id="sym-827595"></a>

## UActorModifierRadialArrangeModifier::SetEndAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 112 · function

```
void UActorModifierRadialArrangeModifier::SetEndAngle(const float InEndAngle)
```

AST · строки 112–121

```
114 Если (FMath::IsNearlyEqual(EndAngle, InEndAngle))
116   Завершает вызов без значения
119 Записывает в EndAngle значение InEndAngle
120 Вызывает MarkModifierDirty()
```

<a id="sym-827596"></a>

## UActorModifierRadialArrangeModifier::SetArrangement

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 123 · function

```
void UActorModifierRadialArrangeModifier::SetArrangement(const EActorModifierRadialArrangeMode InArrangement)
```

AST · строки 123–132

```
125 Если (Arrangement == InArrangement)
127   Завершает вызов без значения
130 Записывает в Arrangement значение InArrangement
131 Вызывает MarkModifierDirty()
```

<a id="sym-827597"></a>

## UActorModifierRadialArrangeModifier::SetStartFromOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 134 · function

```
void UActorModifierRadialArrangeModifier::SetStartFromOuterRadius(const bool bInStartFromOuterRadius)
```

AST · строки 134–143

```
136 Если (bStartFromOuterRadius == bInStartFromOuterRadius)
138   Завершает вызов без значения
141 Записывает в bStartFromOuterRadius значение bInStartFromOuterRadius
142 Вызывает MarkModifierDirty()
```

<a id="sym-827598"></a>

## UActorModifierRadialArrangeModifier::SetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 145 · function

```
void UActorModifierRadialArrangeModifier::SetOrient(const bool bInOrient)
```

AST · строки 145–154

```
147 Если (bOrient == bInOrient)
149   Завершает вызов без значения
152 Записывает в bOrient значение bInOrient
153 Вызывает MarkModifierDirty()
```

<a id="sym-827599"></a>

## UActorModifierRadialArrangeModifier::SetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 156 · function

```
void UActorModifierRadialArrangeModifier::SetOrientationAxis(EActorModifierAxis InAxis)
```

AST · строки 156–165

```
158 Если (OrientationAxis == InAxis)
160   Завершает вызов без значения
163 Записывает в OrientationAxis значение InAxis
164 Вызывает MarkModifierDirty()
```

<a id="sym-827600"></a>

## UActorModifierRadialArrangeModifier::SetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 167 · function

```
void UActorModifierRadialArrangeModifier::SetBaseOrientation(const FRotator & InRotation)
```

AST · строки 167–176

```
169 Если (BaseOrientation.Equals(InRotation))
171   Завершает вызов без значения
174 Записывает в BaseOrientation значение InRotation
175 Вызывает MarkModifierDirty()
```

<a id="sym-827601"></a>

## UActorModifierRadialArrangeModifier::SetFlipOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 178 · function

```
void UActorModifierRadialArrangeModifier::SetFlipOrient(const bool bInFlipOrient)
```

AST · строки 178–187

```
180 Если (bFlipOrient == bInFlipOrient)
182   Завершает вызов без значения
185 Записывает в bFlipOrient значение bInFlipOrient
186 Вызывает MarkModifierDirty()
```

<a id="sym-827602"></a>

## UActorModifierRadialArrangeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 189 · function

```
void UActorModifierRadialArrangeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 189–199

```
191 Вызывает Super::OnModifierCDOSetup(InMetadata)
193 Вызывает InMetadata.SetName(TEXT("RadialArrange"))
194 Вызывает InMetadata.SetCategory(TEXT("Layout"))
195 Ветка препроцессора — #if WITH_EDITOR
196   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Radial Arrange"))
197   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Positions child actors in a 2D radial format"))
```

<a id="sym-827603"></a>

## UActorModifierRadialArrangeModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 201 · function

```
void UActorModifierRadialArrangeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 201–209

```
203 Вызывает Super::OnModifierAdded(InReason)
205 Если (InReason == EActorModifierCoreEnableReason::User)
207   Записывает в OrientationAxis значение EActorModifierAxis::X
```

<a id="sym-827604"></a>

## UActorModifierRadialArrangeModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 211 · function

```
void UActorModifierRadialArrangeModifier::OnModifiedActorTransformed()
```

AST · строки 211–215

```
212 Пустое тело функции.
```

<a id="sym-827605"></a>

## UActorModifierRadialArrangeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 217 · function

```
void UActorModifierRadialArrangeModifier::Apply()
```

AST · строки 217–377

```
219 Объявляет — AActor* ModifyActor = GetModifiedActor();
221 Объявляет — const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>();
222 Если (!SceneExtension)
224   Вызывает Fail(LOCTEXT("InvalidSceneExtension", "Scene extension could not be found"))
225   Завершает вызов без значения
228 Объявляет — TArray<TWeakObjectPtr<AActor>> AttachedActors = SceneExtension->GetDirectChildrenActor(ModifyActor);
229 Объявляет — const int32 AttachedActorCount = AttachedActors.Num();
230 Объявляет — const int32 TotalSlotCount = Count == -1 ? AttachedActorCount : FMath::Min(AttachedActorCount, Count);
233 Объявляет — const float AngleOpenDistance = EndAngle - StartAngle;
234 Объявляет — const float RadiusDistance = Rings > 1 ? OuterRadius - InnerRadius : 0.0f;
235 Объявляет — const float RadiusDistancePerRing = RadiusDistance / Rings;
237 Объявляет — auto CalculateRelativeOffset = [this, RadiusDistancePerRing](float InAngleInDegrees, const int32 InRingIndex)->FVector { InAngleInDegrees = FRotator::NormalizeAxis(InAngleInDegrees); double SlotSin = 0.0f; double SlotCos = 0.0f; FMath::SinCos(&SlotSin, &SlotCos, FMath::DegreesToRadians(InAngleInDegrees)); const float RingStartOffset = RadiusDistancePerRing * InRingIndex; const float ChildRadius = InnerRadius + RingStartOffset; return FVector(ChildRadius * SlotCos, ChildRadius * SlotSin, 0); };
251 Объявляет — constexpr bool bCreate = true;
252 Объявляет — UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(bCreate);
253 Объявляет — UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(bCreate);
255 Если (!LayoutShared || !VisibilityShared)
257   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid modifier shared object retrieved"))
258   Завершает вызов без значения
261 Объявляет — TSet<TWeakObjectPtr<AActor>> NewChildrenActorsWeak;
262 Цикл — for (int32 ChildIndex = 0; ChildIndex < AttachedActorCount; ++ChildIndex)
264   Объявляет — AActor* AttachedActor = AttachedActors[ChildIndex].Get();
266   Если (!AttachedActor)
268     Переходит к следующей итерации — continue;
273   Объявляет — TArray<AActor*> ChildrenActors { AttachedActor };
274   Вызывает AttachedActor->GetAttachedActors(ChildrenActors, false, true)
275   Перебор — for (AActor* ChildActor : ChildrenActors)
277     Вызывает NewChildrenActorsWeak.Add(ChildActor)
282   Если (AttachedActor->GetAttachParentActor() != ModifyActor)
284     Переходит к следующей итерации — continue;
288   Объявляет — const bool bIsVisible = ChildIndex < TotalSlotCount;
289   Вызывает VisibilityShared->SetActorVisibility(this, AttachedActor, !bIsVisible, true)
291   Объявляет — const int32 ChildIndexToUse = ChildIndex;
292   Объявляет — float RingAngleStep = 0.0f;
293   Объявляет — int32 RingIndex = 0;
294   Объявляет — int32 RingColumnIndex = 0;
295   Объявляет — float SlotAngle = 0.0f;
297   Выбор ветви — switch (Arrangement)
303     Ветка EActorModifierRadialArrangeMode::Monospace
305       Объявляет — const int32 ChildrenPerRing = FMath::Max(1, FMath::CeilToInt32((float)TotalSlotCount / Rings));
307       Записывает в RingAngleStep значение ChildrenPerRing > 1 ? (AngleOpenDistance / (ChildrenPerRing - 1)) : 0.0f
309       Записывает в RingColumnIndex значение ChildIndexToUse % ChildrenPerRing
310       Записывает в RingIndex значение FMath::FloorToInt32((float)ChildIndexToUse / ChildrenPerRing)
312       Записывает в SlotAngle значение StartAngle + (RingAngleStep * RingColumnIndex) + 90
316       Выходит из ближайшего цикла или switch — break;
323     Ветка EActorModifierRadialArrangeMode::Equal
327       Записывает в RingAngleStep значение (AngleOpenDistance / TotalSlotCount) * Rings
329       Объявляет — const int32 ChildrenPerRing = FMath::Max(1, FMath::CeilToInt32((float)TotalSlotCount / Rings));
331       Записывает в RingColumnIndex значение ChildIndexToUse % ChildrenPerRing
332       Записывает в RingIndex значение FMath::FloorToInt32((float)ChildIndexToUse / ChildrenPerRing)
334       Записывает в SlotAngle значение StartAngle + (RingAngleStep * RingColumnIndex) + 90
338       Выходит из ближайшего цикла или switch — break;
342   Если (bStartFromOuterRadius)
344     Записывает в RingIndex значение Rings - (RingIndex - 1)
348   Вызывает LayoutShared->SaveActorState(this, AttachedActor, EActorModifierTransformSharedState::LocationRotation)
350   Объявляет — const FVector RelativeOffset = CalculateRelativeOffset(SlotAngle, RingIndex);
351   Вызывает AttachedActor->SetActorRelativeLocation(RelativeOffset)
353   Если (bOrient)
355     Объявляет — const FVector EyePosition = RelativeOffset;
356     Объявляет — const FVector TargetPosition = FVector::ZeroVector;
358     Объявляет — FRotator NewRotation = BaseOrientation + UE::ActorModifier::ActorUtils::FindLookAtRotation(EyePosition, TargetPosition, OrientationAxis, bFlipOrient);
360     Вызывает AttachedActor->SetActorRelativeRotation(NewRotation)
363   Иначе
365     Вызывает LayoutShared->RestoreActorState(this, AttachedActor, EActorModifierTransformSharedState::Rotation)
370 Объявляет — const TSet<TWeakObjectPtr<AActor>> UntrackActors = ChildrenActorsWeak.Difference(NewChildrenActorsWeak);
371 Вызывает LayoutShared->RestoreActorsState(this, UntrackActors)
372 Вызывает VisibilityShared->RestoreActorsState(this, UntrackActors)
374 Записывает в ChildrenActorsWeak значение NewChildrenActorsWeak
376 Вызывает Next()
```

<a id="sym-827606"></a>

## UActorModifierRadialArrangeModifier::Apply::__anon51456acf0102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierRadialArrangeModifier.cpp, строка 238 · function

```
FVector UActorModifierRadialArrangeModifier::Apply::__anon51456acf0102(float InAngleInDegrees, const int32 InRingIndex)
```

Лямбда AST · строки 238–249

```
237 Захват лямбды — [this, RadiusDistancePerRing]
239 Записывает в InAngleInDegrees значение FRotator::NormalizeAxis(InAngleInDegrees)
241 Объявляет — double SlotSin = 0.0f;
242 Объявляет — double SlotCos = 0.0f;
243 Вызывает FMath::SinCos(&SlotSin, &SlotCos, FMath::DegreesToRadians(InAngleInDegrees))
245 Объявляет — const float RingStartOffset = RadiusDistancePerRing * InRingIndex;
246 Объявляет — const float ChildRadius = InnerRadius + RingStartOffset;
248 Возвращает FVector(ChildRadius * SlotCos, ChildRadius * SlotSin, 0)
```

<a id="sym-827607"></a>

## UActorModifierSplinePathModifier::SetSplineActorWeak

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 11 · function

```
void UActorModifierSplinePathModifier::SetSplineActorWeak(TWeakObjectPtr<AActor> InActor)
```

AST · строки 11–20

```
13 Если (SplineActorWeak == InActor)
15   Завершает вызов без значения
18 Записывает в SplineActorWeak значение InActor
19 Вызывает OnSplineActorWeakChanged()
```

<a id="sym-827608"></a>

## UActorModifierSplinePathModifier::SetSplineActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 22 · function

```
void UActorModifierSplinePathModifier::SetSplineActor(AActor * InActor)
```

Передаёт управление SetSplineActorWeak с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает SetSplineActorWeak(InActor)
```

<a id="sym-827609"></a>

## UActorModifierSplinePathModifier::SetSampleMode

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 27 · function

```
void UActorModifierSplinePathModifier::SetSampleMode(EActorModifierLayoutSplinePathSampleMode InMode)
```

AST · строки 27–36

```
29 Если (SampleMode == InMode)
31   Завершает вызов без значения
34 Записывает в SampleMode значение InMode
35 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827610"></a>

## UActorModifierSplinePathModifier::SetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 38 · function

```
void UActorModifierSplinePathModifier::SetProgress(float InProgress)
```

AST · строки 38–48

```
40 Записывает в InProgress значение FMath::Max(InProgress, 0.f)
41 Если (FMath::IsNearlyEqual(Progress, InProgress))
43   Завершает вызов без значения
46 Записывает в Progress значение InProgress
47 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827611"></a>

## UActorModifierSplinePathModifier::SetDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 50 · function

```
void UActorModifierSplinePathModifier::SetDistance(float InDistance)
```

AST · строки 50–60

```
52 Записывает в InDistance значение FMath::Max(InDistance, 0.f)
53 Если (FMath::IsNearlyEqual(Distance, InDistance))
55   Завершает вызов без значения
58 Записывает в Distance значение InDistance
59 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827612"></a>

## UActorModifierSplinePathModifier::SetTime

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 62 · function

```
void UActorModifierSplinePathModifier::SetTime(float InTime)
```

AST · строки 62–72

```
64 Записывает в InTime значение FMath::Max(InTime, 0.f)
65 Если (FMath::IsNearlyEqual(Time, InTime))
67   Завершает вызов без значения
70 Записывает в Time значение InTime
71 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827613"></a>

## UActorModifierSplinePathModifier::SetPointIndex

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 74 · function

```
void UActorModifierSplinePathModifier::SetPointIndex(int32 InIndex)
```

AST · строки 74–84

```
76 Записывает в InIndex значение FMath::Max(InIndex, 0)
77 Если (PointIndex == InIndex)
79   Завершает вызов без значения
82 Записывает в PointIndex значение InIndex
83 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827614"></a>

## UActorModifierSplinePathModifier::SetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 86 · function

```
void UActorModifierSplinePathModifier::SetOrient(bool bInOrient)
```

AST · строки 86–95

```
88 Если (bOrient == bInOrient)
90   Завершает вызов без значения
93 Записывает в bOrient значение bInOrient
94 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827615"></a>

## UActorModifierSplinePathModifier::SetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 97 · function

```
void UActorModifierSplinePathModifier::SetBaseOrientation(const FRotator & InOrientation)
```

AST · строки 97–106

```
99 Если (BaseOrientation.Equals(InOrientation))
101   Завершает вызов без значения
104 Записывает в BaseOrientation значение InOrientation
105 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827616"></a>

## UActorModifierSplinePathModifier::SetScale

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 108 · function

```
void UActorModifierSplinePathModifier::SetScale(bool bInScale)
```

AST · строки 108–117

```
110 Если (bScale == bInScale)
112   Завершает вызов без значения
115 Записывает в bScale значение bInScale
116 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827617"></a>

## UActorModifierSplinePathModifier::GetSplineActorWeakPropertyName

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 120 · function

```
FName UActorModifierSplinePathModifier::GetSplineActorWeakPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UActorModifierSplinePathModifier, SplineActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GET_MEMBER_NAME_CHECKED(UActorModifierSplinePathModifier, SplineActorWeak)
```

<a id="sym-827618"></a>

## UActorModifierSplinePathModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 138 · function

```
void UActorModifierSplinePathModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 138–143

```
140 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
142 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-827619"></a>

## UActorModifierSplinePathModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 146 · function

```
void UActorModifierSplinePathModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 146–152

```
148 Если (InActor == SplineActorWeak.Get())
150   Вызывает OnSplineOptionsChanged()
```

<a id="sym-827620"></a>

## UActorModifierSplinePathModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 154 · function

```
void UActorModifierSplinePathModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 154–160

```
156 Если (InActor == SplineActorWeak.Get())
158   Вызывает MarkModifierDirty()
```

<a id="sym-827621"></a>

## UActorModifierSplinePathModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 162 · function

```
void UActorModifierSplinePathModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 162–177

```
164 Вызывает Super::OnModifierCDOSetup(InMetadata)
166 Вызывает InMetadata.SetName(TEXT("SplinePath"))
167 Вызывает InMetadata.SetCategory(TEXT("Layout"))
168 Ветка препроцессора — #if WITH_EDITOR
169   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Spline Path"))
170   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Samples a spline for an actor to follow a path"))
173 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return IsValid(InActor) && IsValid(InActor->GetRootComponent()); })
```

<a id="sym-827622"></a>

## UActorModifierSplinePathModifier::OnModifierCDOSetup::__anon6da1275a0102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 174 · function

```
bool UActorModifierSplinePathModifier::OnModifierCDOSetup::__anon6da1275a0102(const AActor* InActor)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает IsValid(InActor) && IsValid(InActor->GetRootComponent())
```

<a id="sym-827623"></a>

## UActorModifierSplinePathModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 179 · function

```
void UActorModifierSplinePathModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 179–185

```
181 Вызывает Super::OnModifierAdded(InReason)
183 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
184 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
```

<a id="sym-827624"></a>

## UActorModifierSplinePathModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 187 · function

```
void UActorModifierSplinePathModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 187–195

```
189 Вызывает Super::OnModifierDisabled(InReason)
191 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(/** CreateIfNone */false))
193   Вызывает LayoutShared->RestoreActorState(this, GetModifiedActor())
```

<a id="sym-827625"></a>

## UActorModifierSplinePathModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 197 · function

```
void UActorModifierSplinePathModifier::Apply()
```

AST · строки 197–320

```
199 Объявляет — AActor* ActorModified = GetModifiedActor();
200 Если (!ActorModified)
202   Завершает вызов без значения
205 Объявляет — UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(true);
206 Если (!LayoutShared)
208   Вызывает Fail(LOCTEXT("InvalidTransformSharedObject", "Invalid transform shared object"))
209   Завершает вызов без значения
212 Объявляет — const USplineComponent* SplineComponent = SplineComponentWeak.Get();
213 Если (!SplineComponent)
215   Вызывает Next()
216   Завершает вызов без значения
219 Если (SplineComponent->GetSplineLength() <= 0.f || SplineComponent->GetNumberOfSplinePoints() <= 0 || SplineComponent->Duration <= UE_SMALL_NUMBER)
223   Вызывает Fail(LOCTEXT("InvalidSplineValues", "Invalid spline values"))
224   Завершает вызов без значения
227 Объявляет — float SampleDistance = 0.f;
229 Если (SampleMode == EActorModifierLayoutSplinePathSampleMode::Distance)
231   Если (Distance < 0)
233     Записывает в SampleDistance значение SplineComponent->GetSplineLength() - FMath::Abs(FMath::Fmod(Distance, SplineComponent->GetSplineLength()))
235   Иначе
237     Записывает в SampleDistance значение FMath::Fmod(Distance, SplineComponent->GetSplineLength())
240 Иначе
240   Если (SampleMode == EActorModifierLayoutSplinePathSampleMode::Percentage)
242     Если (Progress < 0)
244       Записывает в SampleDistance значение SplineComponent->GetSplineLength() - FMath::Abs(FMath::Fmod(SplineComponent->GetSplineLength() * Progress / 100.f, SplineComponent->GetSplineLength()))
246     Иначе
248       Записывает в SampleDistance значение FMath::Fmod(SplineComponent->GetSplineLength() * Progress / 100.f, SplineComponent->GetSplineLength())
251   Иначе
251     Если (SampleMode == EActorModifierLayoutSplinePathSampleMode::Time)
253       Если (Time < 0)
255         Записывает в SampleDistance значение SplineComponent->GetSplineLength() - FMath::Abs(FMath::Fmod(SplineComponent->GetSplineLength() * Time / SplineComponent->Duration, SplineComponent->GetSplineLength()))
257       Иначе
259         Записывает в SampleDistance значение FMath::Fmod(SplineComponent->GetSplineLength() * Time / SplineComponent->Duration, SplineComponent->GetSplineLength())
262     Иначе
262       Если (SampleMode == EActorModifierLayoutSplinePathSampleMode::Point)
264         Объявляет — int32 SampleIndex = PointIndex;
266         Если (SampleIndex < 0)
268           Записывает в SampleIndex значение SplineComponent->GetNumberOfSplinePoints() - FMath::Modulo(FMath::Abs(SampleIndex), SplineComponent->GetNumberOfSplinePoints() + 1)
270         Иначе
272           Записывает в SampleIndex значение FMath::Modulo(SampleIndex, SplineComponent->GetNumberOfSplinePoints())
275         Если (SampleIndex < SplineComponent->GetNumberOfSplinePoints())
277           Записывает в SampleDistance значение SplineComponent->GetDistanceAlongSplineAtSplinePoint(SampleIndex)
279         Иначе
281           Записывает в SampleDistance значение SplineComponent->GetSplineLength()
285 Записывает в SampleDistance значение FMath::Max(SampleDistance, 0.f)
287 Если (SplineComponent->IsClosedLoop())
289   Записывает в SampleDistance значение FMath::Fmod(SampleDistance, SplineComponent->GetSplineLength())
292 Вызывает LayoutShared->SaveActorState(this, ActorModified, EActorModifierTransformSharedState::Location)
294 Объявляет — const FVector WorldLocation = SplineComponent->GetLocationAtDistanceAlongSpline(SampleDistance, ESplineCoordinateSpace::World);
295 Вызывает ActorModified->SetActorLocation(WorldLocation)
297 Если (bOrient)
299   Вызывает LayoutShared->SaveActorState(this, ActorModified, EActorModifierTransformSharedState::Rotation)
300   Объявляет — const FQuat WorldRotationQuat = SplineComponent->GetQuaternionAtDistanceAlongSpline(SampleDistance, ESplineCoordinateSpace::World) * BaseOrientation.Quaternion();
301   Вызывает ActorModified->SetActorRotation(WorldRotationQuat)
303 Иначе
305   Вызывает LayoutShared->RestoreActorState(this, ActorModified, EActorModifierTransformSharedState::Rotation)
308 Если (bScale)
310   Вызывает LayoutShared->SaveActorState(this, ActorModified, EActorModifierTransformSharedState::Scale)
311   Объявляет — const FVector WorldScale = SplineComponent->GetComponentScale() * SplineComponent->GetScaleAtDistanceAlongSpline(SampleDistance);
312   Вызывает ActorModified->SetActorScale3D(WorldScale)
314 Иначе
316   Вызывает LayoutShared->RestoreActorState(this, ActorModified, EActorModifierTransformSharedState::Scale)
319 Вызывает Next()
```

<a id="sym-827626"></a>

## UActorModifierSplinePathModifier::OnSplineActorWeakChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 322 · function

```
void UActorModifierSplinePathModifier::OnSplineActorWeakChanged()
```

AST · строки 322–360

```
324 Объявляет — const AActor* SplineActor = SplineActorWeak.Get();
326 Если (!SplineActor)
328   Завершает вызов без значения
331 Объявляет — USplineComponent* SplineComponent = SplineActor->FindComponentByClass<USplineComponent>();
334 Если (!SplineComponent)
336   Вызывает SplineActorWeak.Reset()
340 Если (SplineComponentWeak == SplineComponent)
342   Завершает вызов без значения
345 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
347   Если (const USplineComponent* OldComponent = SplineComponentWeak.Get())
349     Вызывает TransformExtension->UntrackActor(OldComponent->GetOwner())
352   Если (SplineComponent)
354     Вызывает TransformExtension->TrackActor(SplineComponent->GetOwner(), /** Reset */false)
358 Записывает в SplineComponentWeak значение SplineComponent
359 Вызывает OnSplineOptionsChanged()
```

<a id="sym-827627"></a>

## UActorModifierSplinePathModifier::OnSplineOptionsChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Private/Modifiers/ActorModifierSplinePathModifier.cpp, строка 362 · function

```
void UActorModifierSplinePathModifier::OnSplineOptionsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает MarkModifierDirty()
```

<a id="sym-827628"></a>

## FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 17 · function

```
FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-827629"></a>

## FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 20 · function

```
FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor(AActor * InActor)
```

AST · строки 20–22

```
21 Инициализирует — : ActorWeak(InActor)
22 Пустое тело функции.
```

<a id="sym-827630"></a>

## FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 24 · function

```
FActorModifierAlignBetweenWeightedActor::FActorModifierAlignBetweenWeightedActor(AActor * InActor,float InWeight,bool bInEnabled)
```

AST · строки 24–28

```
25 Инициализирует — : ActorWeak(InActor) , Weight(InWeight) , bEnabled(bInEnabled)
28 Пустое тело функции.
```

<a id="sym-827631"></a>

## FActorModifierAlignBetweenWeightedActor::IsValid

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 31 · function

```
bool FActorModifierAlignBetweenWeightedActor::IsValid() const
```

AST · строки 31–34

```
33 Возвращает ActorWeak.IsValid() && bEnabled
```

<a id="sym-827632"></a>

## GetTypeHash

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 36 · function

```
uint32 GetTypeHash(const FActorModifierAlignBetweenWeightedActor & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetTypeHash(InItem.ActorWeak)
```

<a id="sym-827633"></a>

## FActorModifierAlignBetweenWeightedActor::operator ==

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 41 · function

```
bool FActorModifierAlignBetweenWeightedActor::operator ==(const FActorModifierAlignBetweenWeightedActor & Other) const
```

Результат определяет оператор == для левого операнда ActorWeak и правого операнда Other.ActorWeak.

AST · строки 41–44

```
43 Возвращает ActorWeak == Other.ActorWeak
```

<a id="sym-827634"></a>

## UActorModifierAlignBetweenModifier::GetReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 71 · function

```
TSet<FActorModifierAlignBetweenWeightedActor> UActorModifierAlignBetweenModifier::GetReferenceActors() const
```

AST · строки 71–74

```
73 Возвращает ReferenceActors
```

<a id="sym-827635"></a>

## UActorModifierAlignBetweenModifier::SetReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 78 · prototype

```
void UActorModifierAlignBetweenModifier::SetReferenceActors(const TSet<FActorModifierAlignBetweenWeightedActor> & InReferenceActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827503)

Комментарий исходника

```
Sets all reference actors and their weights.
```

<a id="sym-827636"></a>

## UActorModifierAlignBetweenModifier::AddReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 82 · prototype

```
bool UActorModifierAlignBetweenModifier::AddReferenceActor(const FActorModifierAlignBetweenWeightedActor & InReferenceActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827504)

Комментарий исходника

```
Adds an actor to the reference list.
```

<a id="sym-827637"></a>

## UActorModifierAlignBetweenModifier::RemoveReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 86 · prototype

```
bool UActorModifierAlignBetweenModifier::RemoveReferenceActor(AActor * const InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827505)

Комментарий исходника

```
Removes an actor from the reference list.
```

<a id="sym-827638"></a>

## UActorModifierAlignBetweenModifier::FindReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 90 · prototype

```
bool UActorModifierAlignBetweenModifier::FindReferenceActor(AActor * InActor,FActorModifierAlignBetweenWeightedActor & OutReferenceActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827506)

Комментарий исходника

```
Finds an actor in the reference list.
```

<a id="sym-827639"></a>

## UActorModifierAlignBetweenModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 95 · prototype

```
void UActorModifierAlignBetweenModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827500)

<a id="sym-827640"></a>

## UActorModifierAlignBetweenModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 96 · prototype

```
void UActorModifierAlignBetweenModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827501)

<a id="sym-827641"></a>

## UActorModifierAlignBetweenModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 101 · prototype

```
void UActorModifierAlignBetweenModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827507)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827642"></a>

## UActorModifierAlignBetweenModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 102 · prototype

```
void UActorModifierAlignBetweenModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827495)

<a id="sym-827643"></a>

## UActorModifierAlignBetweenModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 103 · prototype

```
void UActorModifierAlignBetweenModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827496)

<a id="sym-827644"></a>

## UActorModifierAlignBetweenModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 104 · prototype

```
void UActorModifierAlignBetweenModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827497)

<a id="sym-827645"></a>

## UActorModifierAlignBetweenModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 105 · prototype

```
void UActorModifierAlignBetweenModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827498)

<a id="sym-827646"></a>

## UActorModifierAlignBetweenModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 106 · prototype

```
void UActorModifierAlignBetweenModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827499)

<a id="sym-827647"></a>

## UActorModifierAlignBetweenModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 110 · prototype

```
void UActorModifierAlignBetweenModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0828.md#sym-827508)

Комментарий исходника

```
~ Begin IAvaTransformUpdatedExtension
```

<a id="sym-827648"></a>

## UActorModifierAlignBetweenModifier::OnReferenceActorsChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 113 · prototype

```
void UActorModifierAlignBetweenModifier::OnReferenceActorsChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827511)

<a id="sym-827649"></a>

## UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 114 · prototype

```
void UActorModifierAlignBetweenModifier::SetTransformExtensionReferenceActors()
```

[Разбор связанной реализации](symbols-0828.md#sym-827509)

<a id="sym-827650"></a>

## UActorModifierAlignBetweenModifier::GetActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 117 · prototype

```
TSet<AActor * > UActorModifierAlignBetweenModifier::GetActors(const bool bEnabledOnly=false) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827502)

Комментарий исходника

```
Gets all actors from their reference actor structs.
```

<a id="sym-827651"></a>

## UActorModifierAlignBetweenModifier::GetEnabledReferenceActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAlignBetweenModifier.h, строка 120 · prototype

```
TSet<FActorModifierAlignBetweenWeightedActor> UActorModifierAlignBetweenModifier::GetEnabledReferenceActors() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827512)

Комментарий исходника

```
Returns all valid reference actors that enabled and have a weight greater than 0.
```

<a id="sym-827652"></a>

## UActorModifierAutoFollowModifier::SetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 27 · prototype

```
void UActorModifierAutoFollowModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827523)

<a id="sym-827653"></a>

## UActorModifierAutoFollowModifier::GetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 30 · function

```
const FActorModifierSceneTreeActor & UActorModifierAutoFollowModifier::GetReferenceActor() const
```

Границы Ctags · строки 30–33

```
32 Возвращает ReferenceActor
```

<a id="sym-827654"></a>

## UActorModifierAutoFollowModifier::SetFollowedAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 36 · prototype

```
void UActorModifierAutoFollowModifier::SetFollowedAxis(int32 InFollowedAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827524)

<a id="sym-827655"></a>

## UActorModifierAutoFollowModifier::GetFollowedAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 39 · function

```
int32 UActorModifierAutoFollowModifier::GetFollowedAxis() const
```

AST · строки 39–42

```
41 Возвращает FollowedAxis
```

<a id="sym-827656"></a>

## UActorModifierAutoFollowModifier::SetDefaultDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 46 · prototype

```
void UActorModifierAutoFollowModifier::SetDefaultDistance(const FVector & InDefaultDistance)
```

[Разбор связанной реализации](symbols-0828.md#sym-827526)

Комментарий исходника

```
Sets the distance from this actor to the followed actor.
```

<a id="sym-827657"></a>

## UActorModifierAutoFollowModifier::GetDefaultDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 50 · function

```
FVector UActorModifierAutoFollowModifier::GetDefaultDistance() const
```

AST · строки 50–53

```
52 Возвращает DefaultDistance
```

<a id="sym-827658"></a>

## UActorModifierAutoFollowModifier::SetMaxDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 57 · prototype

```
void UActorModifierAutoFollowModifier::SetMaxDistance(const FVector & InMaxDistance)
```

[Разбор связанной реализации](symbols-0828.md#sym-827527)

Комментарий исходника

```
Sets the maximum distance from this actor to the followed actor.
```

<a id="sym-827659"></a>

## UActorModifierAutoFollowModifier::GetMaxDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 61 · function

```
FVector UActorModifierAutoFollowModifier::GetMaxDistance() const
```

AST · строки 61–64

```
63 Возвращает MaxDistance
```

<a id="sym-827660"></a>

## UActorModifierAutoFollowModifier::SetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 68 · prototype

```
void UActorModifierAutoFollowModifier::SetProgress(const FVector & InProgress)
```

[Разбор связанной реализации](symbols-0828.md#sym-827528)

Комментарий исходника

```
Sets the percent % progress from the maximum distance to the default distance.
```

<a id="sym-827661"></a>

## UActorModifierAutoFollowModifier::GetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 72 · function

```
FVector UActorModifierAutoFollowModifier::GetProgress() const
```

AST · строки 72–75

```
74 Возвращает Progress
```

<a id="sym-827662"></a>

## UActorModifierAutoFollowModifier::SetFollowedAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 79 · prototype

```
void UActorModifierAutoFollowModifier::SetFollowedAlignment(const FActorModifierAnchorAlignment & InFollowedAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827529)

Комментарий исходника

```
Sets the alignment for the followed actor's center.
```

<a id="sym-827663"></a>

## UActorModifierAutoFollowModifier::GetFollowedAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 83 · function

```
FActorModifierAnchorAlignment UActorModifierAutoFollowModifier::GetFollowedAlignment() const
```

AST · строки 83–86

```
85 Возвращает FollowedAlignment
```

<a id="sym-827664"></a>

## UActorModifierAutoFollowModifier::SetLocalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 90 · prototype

```
void UActorModifierAutoFollowModifier::SetLocalAlignment(const FActorModifierAnchorAlignment & InLocalAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827530)

Комментарий исходника

```
Sets the alignment for this actor's center.
```

<a id="sym-827665"></a>

## UActorModifierAutoFollowModifier::GetLocalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 94 · function

```
FActorModifierAnchorAlignment UActorModifierAutoFollowModifier::GetLocalAlignment() const
```

AST · строки 94–97

```
96 Возвращает LocalAlignment
```

<a id="sym-827666"></a>

## UActorModifierAutoFollowModifier::SetOffsetAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 101 · prototype

```
void UActorModifierAutoFollowModifier::SetOffsetAxis(const FVector & InOffsetAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827531)

Комментарий исходника

```
Sets the axis direction to offset this actor from the followed actor's bounds.
```

<a id="sym-827667"></a>

## UActorModifierAutoFollowModifier::GetOffsetAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 105 · function

```
FVector UActorModifierAutoFollowModifier::GetOffsetAxis() const
```

AST · строки 105–108

```
107 Возвращает OffsetAxis
```

<a id="sym-827668"></a>

## UActorModifierAutoFollowModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 112 · prototype

```
void UActorModifierAutoFollowModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827520)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827669"></a>

## UActorModifierAutoFollowModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 114 · prototype

```
void UActorModifierAutoFollowModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827521)

<a id="sym-827670"></a>

## UActorModifierAutoFollowModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 115 · prototype

```
void UActorModifierAutoFollowModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827522)

<a id="sym-827671"></a>

## UActorModifierAutoFollowModifier::IsModifierDirtyable

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 120 · prototype

```
bool UActorModifierAutoFollowModifier::IsModifierDirtyable() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827513)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827672"></a>

## UActorModifierAutoFollowModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 121 · prototype

```
void UActorModifierAutoFollowModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827514)

<a id="sym-827673"></a>

## UActorModifierAutoFollowModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 122 · prototype

```
void UActorModifierAutoFollowModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827515)

<a id="sym-827674"></a>

## UActorModifierAutoFollowModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 123 · prototype

```
void UActorModifierAutoFollowModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827516)

<a id="sym-827675"></a>

## UActorModifierAutoFollowModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 124 · prototype

```
void UActorModifierAutoFollowModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827517)

<a id="sym-827676"></a>

## UActorModifierAutoFollowModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 125 · prototype

```
void UActorModifierAutoFollowModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827518)

<a id="sym-827677"></a>

## UActorModifierAutoFollowModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 126 · prototype

```
void UActorModifierAutoFollowModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827519)

<a id="sym-827678"></a>

## UActorModifierAutoFollowModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 130 · prototype

```
void UActorModifierAutoFollowModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0828.md#sym-827532)

Комментарий исходника

```
~ Begin IAvaTransformUpdatedExtension
```

<a id="sym-827679"></a>

## UActorModifierAutoFollowModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 134 · prototype

```
void UActorModifierAutoFollowModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827533)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-827680"></a>

## UActorModifierAutoFollowModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 135 · function

```
void UActorModifierAutoFollowModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-827681"></a>

## UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 139 · prototype

```
void UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827534)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-827682"></a>

## UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 140 · prototype

```
void UActorModifierAutoFollowModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827535)

<a id="sym-827683"></a>

## UActorModifierAutoFollowModifier::OnReferenceActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 143 · prototype

```
void UActorModifierAutoFollowModifier::OnReferenceActorChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827536)

<a id="sym-827684"></a>

## UActorModifierAutoFollowModifier::OnFollowedAxisChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierAutoFollowModifier.h, строка 145 · prototype

```
void UActorModifierAutoFollowModifier::OnFollowedAxisChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827525)

<a id="sym-827685"></a>

## UActorModifierGridArrangeModifier::SetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 37 · prototype

```
void UActorModifierGridArrangeModifier::SetCount(const FIntPoint & InCount)
```

[Разбор связанной реализации](symbols-0828.md#sym-827538)

Комментарий исходника

```
Sets the width and height of the grid.
```

<a id="sym-827686"></a>

## UActorModifierGridArrangeModifier::GetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 41 · function

```
FIntPoint UActorModifierGridArrangeModifier::GetCount() const
```

AST · строки 41–44

```
43 Возвращает Count
```

<a id="sym-827687"></a>

## UActorModifierGridArrangeModifier::SetSpread

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 48 · prototype

```
void UActorModifierGridArrangeModifier::SetSpread(const FVector2D & InSpread)
```

[Разбор связанной реализации](symbols-0828.md#sym-827539)

Комментарий исходника

```
Sets the distance between each horizontal and vertical child.
```

<a id="sym-827688"></a>

## UActorModifierGridArrangeModifier::GetSpread

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 52 · function

```
FVector2D UActorModifierGridArrangeModifier::GetSpread() const
```

AST · строки 52–55

```
54 Возвращает Spread
```

<a id="sym-827689"></a>

## UActorModifierGridArrangeModifier::SetStartCorner

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 58 · prototype

```
void UActorModifierGridArrangeModifier::SetStartCorner(EActorModifierGridArrangeCorner2D InCorner)
```

[Разбор связанной реализации](symbols-0828.md#sym-827540)

<a id="sym-827690"></a>

## UActorModifierGridArrangeModifier::GetStartCorner

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 61 · function

```
EActorModifierGridArrangeCorner2D UActorModifierGridArrangeModifier::GetStartCorner() const
```

AST · строки 61–64

```
63 Возвращает StartCorner
```

<a id="sym-827691"></a>

## UActorModifierGridArrangeModifier::SetStartDirection

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 67 · prototype

```
void UActorModifierGridArrangeModifier::SetStartDirection(EActorModifierGridArrangeDirection InDirection)
```

[Разбор связанной реализации](symbols-0828.md#sym-827541)

<a id="sym-827692"></a>

## UActorModifierGridArrangeModifier::GetStartDirection

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 70 · function

```
EActorModifierGridArrangeDirection UActorModifierGridArrangeModifier::GetStartDirection() const
```

AST · строки 70–73

```
72 Возвращает StartDirection
```

<a id="sym-827693"></a>

## UActorModifierGridArrangeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 78 · prototype

```
void UActorModifierGridArrangeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827537)

<a id="sym-827694"></a>

## UActorModifierGridArrangeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 83 · prototype

```
void UActorModifierGridArrangeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827542)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827695"></a>

## UActorModifierGridArrangeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierGridArrangeModifier.h, строка 84 · prototype

```
void UActorModifierGridArrangeModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827543)

<a id="sym-827696"></a>

## UActorModifierJustifyModifier::SetHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 48 · prototype

```
void UActorModifierJustifyModifier::SetHorizontalAlignment(EActorModifierJustifyHorizontal InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827553)

<a id="sym-827697"></a>

## UActorModifierJustifyModifier::GetHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 51 · function

```
EActorModifierJustifyHorizontal UActorModifierJustifyModifier::GetHorizontalAlignment() const
```

AST · строки 51–54

```
53 Возвращает HorizontalAlignment
```

<a id="sym-827698"></a>

## UActorModifierJustifyModifier::SetVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 57 · prototype

```
void UActorModifierJustifyModifier::SetVerticalAlignment(EActorModifierJustifyVertical InVerticalAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827554)

<a id="sym-827699"></a>

## UActorModifierJustifyModifier::GetVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 60 · function

```
EActorModifierJustifyVertical UActorModifierJustifyModifier::GetVerticalAlignment() const
```

AST · строки 60–63

```
62 Возвращает VerticalAlignment
```

<a id="sym-827700"></a>

## UActorModifierJustifyModifier::SetDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 66 · prototype

```
void UActorModifierJustifyModifier::SetDepthAlignment(EActorModifierJustifyDepth InDepthAlignment)
```

[Разбор связанной реализации](symbols-0828.md#sym-827555)

<a id="sym-827701"></a>

## UActorModifierJustifyModifier::GetDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 69 · function

```
EActorModifierJustifyDepth UActorModifierJustifyModifier::GetDepthAlignment() const
```

AST · строки 69–72

```
71 Возвращает DepthAlignment
```

<a id="sym-827702"></a>

## UActorModifierJustifyModifier::SetHorizontalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 75 · prototype

```
void UActorModifierJustifyModifier::SetHorizontalAnchor(float InHorizontalAnchor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827556)

<a id="sym-827703"></a>

## UActorModifierJustifyModifier::GetHorizontalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 78 · function

```
float UActorModifierJustifyModifier::GetHorizontalAnchor() const
```

AST · строки 78–81

```
80 Возвращает HorizontalAnchor
```

<a id="sym-827704"></a>

## UActorModifierJustifyModifier::SetVerticalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 84 · prototype

```
void UActorModifierJustifyModifier::SetVerticalAnchor(float InVerticalAnchor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827557)

<a id="sym-827705"></a>

## UActorModifierJustifyModifier::GetVerticalAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 87 · function

```
float UActorModifierJustifyModifier::GetVerticalAnchor() const
```

AST · строки 87–90

```
89 Возвращает VerticalAnchor
```

<a id="sym-827706"></a>

## UActorModifierJustifyModifier::SetDepthAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 93 · prototype

```
void UActorModifierJustifyModifier::SetDepthAnchor(float InDepthAnchor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827558)

<a id="sym-827707"></a>

## UActorModifierJustifyModifier::GetDepthAnchor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 96 · function

```
float UActorModifierJustifyModifier::GetDepthAnchor() const
```

AST · строки 96–99

```
98 Возвращает DepthAnchor
```

<a id="sym-827708"></a>

## UActorModifierJustifyModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 104 · prototype

```
void UActorModifierJustifyModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827552)

<a id="sym-827709"></a>

## UActorModifierJustifyModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 109 · prototype

```
void UActorModifierJustifyModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827548)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827710"></a>

## UActorModifierJustifyModifier::IsModifierDirtyable

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 110 · prototype

```
bool UActorModifierJustifyModifier::IsModifierDirtyable() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827549)

<a id="sym-827711"></a>

## UActorModifierJustifyModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 111 · prototype

```
void UActorModifierJustifyModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827550)

<a id="sym-827712"></a>

## UActorModifierJustifyModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 112 · prototype

```
void UActorModifierJustifyModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827551)

<a id="sym-827713"></a>

## UActorModifierJustifyModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 116 · prototype

```
void UActorModifierJustifyModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827559)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-827714"></a>

## UActorModifierJustifyModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 120 · prototype

```
void UActorModifierJustifyModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827560)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-827715"></a>

## UActorModifierJustifyModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 121 · prototype

```
void UActorModifierJustifyModifier::OnActorVisibilityChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827561)

<a id="sym-827716"></a>

## UActorModifierJustifyModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 125 · prototype

```
void UActorModifierJustifyModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0828.md#sym-827562)

Комментарий исходника

```
~ Begin IAvaTransformUpdateExtension
```

<a id="sym-827717"></a>

## UActorModifierJustifyModifier::GetChildrenActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 129 · prototype

```
void UActorModifierJustifyModifier::GetChildrenActors(TSet<TWeakObjectPtr<AActor>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827564)

Комментарий исходника

```
Get tracked actors from children actors
```

<a id="sym-827718"></a>

## UActorModifierJustifyModifier::GetTrackedActors

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 130 · prototype

```
void UActorModifierJustifyModifier::GetTrackedActors(const TSet<TWeakObjectPtr<AActor>> & InChildrenActors,TArray<TWeakObjectPtr<const AActor>> & OutTrackedActors) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827566)

<a id="sym-827719"></a>

## UActorModifierJustifyModifier::HasDepthAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 132 · prototype

```
bool UActorModifierJustifyModifier::HasDepthAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827568)

<a id="sym-827720"></a>

## UActorModifierJustifyModifier::HasHorizontalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 133 · prototype

```
bool UActorModifierJustifyModifier::HasHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827569)

<a id="sym-827721"></a>

## UActorModifierJustifyModifier::HasVerticalAlignment

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 134 · prototype

```
bool UActorModifierJustifyModifier::HasVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827570)

<a id="sym-827722"></a>

## UActorModifierJustifyModifier::GetConstraintVector

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 136 · prototype

```
FVector UActorModifierJustifyModifier::GetConstraintVector(const FVector & InBoundsCenter,const FVector & InModifiedActorPosition) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827567)

<a id="sym-827723"></a>

## UActorModifierJustifyModifier::MakeConstrainedAxisVector

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 137 · prototype

```
FVector UActorModifierJustifyModifier::MakeConstrainedAxisVector() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827563)

<a id="sym-827724"></a>

## UActorModifierJustifyModifier::GetAnchorOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 138 · prototype

```
FVector UActorModifierJustifyModifier::GetAnchorOffset() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827571)

<a id="sym-827725"></a>

## UActorModifierJustifyModifier::GetAlignmentOffset

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierJustifyModifier.h, строка 139 · prototype

```
FVector UActorModifierJustifyModifier::GetAlignmentOffset(const FVector & InExtent) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827572)

<a id="sym-827726"></a>

## UActorModifierLookAtModifier::SetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 23 · prototype

```
void UActorModifierLookAtModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827581)

<a id="sym-827727"></a>

## UActorModifierLookAtModifier::GetReferenceActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 26 · function

```
const FActorModifierSceneTreeActor & UActorModifierLookAtModifier::GetReferenceActor() const
```

Границы Ctags · строки 26–29

```
28 Возвращает ReferenceActor
```

<a id="sym-827728"></a>

## UActorModifierLookAtModifier::SetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 33 · prototype

```
void UActorModifierLookAtModifier::SetOrientationAxis(EActorModifierAxis InAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827583)

Комментарий исходника

```
Sets the axis that will point towards the reference actor.
```

<a id="sym-827729"></a>

## UActorModifierLookAtModifier::GetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 37 · function

```
EActorModifierAxis UActorModifierLookAtModifier::GetOrientationAxis() const
```

AST · строки 37–40

```
39 Возвращает OrientationAxis
```

<a id="sym-827730"></a>

## UActorModifierLookAtModifier::SetFlipAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 44 · prototype

```
void UActorModifierLookAtModifier::SetFlipAxis(const bool bInFlipAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827584)

Комментарий исходника

```
Sets the look-at direction to be flipped.
```

<a id="sym-827731"></a>

## UActorModifierLookAtModifier::GetFlipAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 48 · function

```
bool UActorModifierLookAtModifier::GetFlipAxis() const
```

AST · строки 48–51

```
50 Возвращает bFlipAxis
```

<a id="sym-827732"></a>

## UActorModifierLookAtModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 55 · prototype

```
void UActorModifierLookAtModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827578)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827733"></a>

## UActorModifierLookAtModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 57 · prototype

```
void UActorModifierLookAtModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827579)

<a id="sym-827734"></a>

## UActorModifierLookAtModifier::PostTransacted

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 58 · prototype

```
void UActorModifierLookAtModifier::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827580)

<a id="sym-827735"></a>

## UActorModifierLookAtModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 63 · prototype

```
void UActorModifierLookAtModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827585)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827736"></a>

## UActorModifierLookAtModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 64 · prototype

```
void UActorModifierLookAtModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827573)

<a id="sym-827737"></a>

## UActorModifierLookAtModifier::OnModifierEnabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 65 · prototype

```
void UActorModifierLookAtModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827574)

<a id="sym-827738"></a>

## UActorModifierLookAtModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 66 · prototype

```
void UActorModifierLookAtModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827575)

<a id="sym-827739"></a>

## UActorModifierLookAtModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 67 · prototype

```
void UActorModifierLookAtModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827576)

<a id="sym-827740"></a>

## UActorModifierLookAtModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 68 · prototype

```
void UActorModifierLookAtModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827577)

<a id="sym-827741"></a>

## UActorModifierLookAtModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 72 · prototype

```
void UActorModifierLookAtModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0828.md#sym-827586)

Комментарий исходника

```
~ Begin IAvaTransformUpdateExtension
```

<a id="sym-827742"></a>

## UActorModifierLookAtModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 76 · prototype

```
void UActorModifierLookAtModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827587)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-827743"></a>

## UActorModifierLookAtModifier::OnReferenceActorChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierLookAtModifier.h, строка 79 · prototype

```
void UActorModifierLookAtModifier::OnReferenceActorChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827582)

<a id="sym-827744"></a>

## UActorModifierRadialArrangeModifier::SetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 45 · prototype

```
void UActorModifierRadialArrangeModifier::SetCount(const int32 InCount)
```

[Разбор связанной реализации](symbols-0828.md#sym-827590)

Комментарий исходника

```
Sets the number of child elements to use in the arrangement. Children whose index is greater than or equal to this value will be hidden.
```

<a id="sym-827745"></a>

## UActorModifierRadialArrangeModifier::GetCount

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 49 · function

```
int32 UActorModifierRadialArrangeModifier::GetCount() const
```

AST · строки 49–52

```
51 Возвращает Count
```

<a id="sym-827746"></a>

## UActorModifierRadialArrangeModifier::SetRings

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 56 · prototype

```
void UActorModifierRadialArrangeModifier::SetRings(const int32 InRings)
```

[Разбор связанной реализации](symbols-0828.md#sym-827591)

Комментарий исходника

```
Sets the number of rings.
```

<a id="sym-827747"></a>

## UActorModifierRadialArrangeModifier::GetRings

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 60 · function

```
int32 UActorModifierRadialArrangeModifier::GetRings() const
```

AST · строки 60–63

```
62 Возвращает Rings
```

<a id="sym-827748"></a>

## UActorModifierRadialArrangeModifier::SetInnerRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 67 · prototype

```
void UActorModifierRadialArrangeModifier::SetInnerRadius(const float InInnerRadius)
```

[Разбор связанной реализации](symbols-0828.md#sym-827592)

Комментарий исходника

```
Sets the radius from the center to the first inner ring.
```

<a id="sym-827749"></a>

## UActorModifierRadialArrangeModifier::GetInnerRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 71 · function

```
float UActorModifierRadialArrangeModifier::GetInnerRadius() const
```

AST · строки 71–74

```
73 Возвращает InnerRadius
```

<a id="sym-827750"></a>

## UActorModifierRadialArrangeModifier::SetOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 78 · prototype

```
void UActorModifierRadialArrangeModifier::SetOuterRadius(const float InOuterRadius)
```

[Разбор связанной реализации](symbols-0828.md#sym-827593)

Комментарий исходника

```
Sets the radius from the center to the last outer ring.
```

<a id="sym-827751"></a>

## UActorModifierRadialArrangeModifier::GetOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 82 · function

```
float UActorModifierRadialArrangeModifier::GetOuterRadius() const
```

AST · строки 82–85

```
84 Возвращает OuterRadius
```

<a id="sym-827752"></a>

## UActorModifierRadialArrangeModifier::SetStartAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 89 · prototype

```
void UActorModifierRadialArrangeModifier::SetStartAngle(const float InStartAngle)
```

[Разбор связанной реализации](symbols-0828.md#sym-827594)

Комментарий исходника

```
Sets the start angle for the arrangement space and moving clockwise. 0 = Up, -90 = Left, 90 = Right
```

<a id="sym-827753"></a>

## UActorModifierRadialArrangeModifier::GetStartAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 93 · function

```
float UActorModifierRadialArrangeModifier::GetStartAngle() const
```

AST · строки 93–96

```
95 Возвращает StartAngle
```

<a id="sym-827754"></a>

## UActorModifierRadialArrangeModifier::SetEndAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 100 · prototype

```
void UActorModifierRadialArrangeModifier::SetEndAngle(const float InEndAngle)
```

[Разбор связанной реализации](symbols-0828.md#sym-827595)

Комментарий исходника

```
Sets the end angle for the arrangement space. 0 = Up, -90 = Left, 90 = Right
```

<a id="sym-827755"></a>

## UActorModifierRadialArrangeModifier::GetEndAngle

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 104 · function

```
float UActorModifierRadialArrangeModifier::GetEndAngle() const
```

AST · строки 104–107

```
106 Возвращает EndAngle
```

<a id="sym-827756"></a>

## UActorModifierRadialArrangeModifier::SetArrangement

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 111 · prototype

```
void UActorModifierRadialArrangeModifier::SetArrangement(const EActorModifierRadialArrangeMode InArrangement)
```

[Разбор связанной реализации](symbols-0828.md#sym-827596)

Комментарий исходника

```
Defines how to arrange the child elements around the center.
```

<a id="sym-827757"></a>

## UActorModifierRadialArrangeModifier::GetArrangement

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 115 · function

```
EActorModifierRadialArrangeMode UActorModifierRadialArrangeModifier::GetArrangement() const
```

AST · строки 115–118

```
117 Возвращает Arrangement
```

<a id="sym-827758"></a>

## UActorModifierRadialArrangeModifier::SetStartFromOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 122 · prototype

```
void UActorModifierRadialArrangeModifier::SetStartFromOuterRadius(const bool bInStartFromOuterRadius)
```

[Разбор связанной реализации](symbols-0828.md#sym-827597)

Комментарий исходника

```
If true, will arrange the child elements starting from the outer radius and moving to the inner radius. Has no effect if only using one ring.
```

<a id="sym-827759"></a>

## UActorModifierRadialArrangeModifier::GetStartFromOuterRadius

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 126 · function

```
bool UActorModifierRadialArrangeModifier::GetStartFromOuterRadius() const
```

AST · строки 126–129

```
128 Возвращает bStartFromOuterRadius
```

<a id="sym-827760"></a>

## UActorModifierRadialArrangeModifier::SetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 133 · prototype

```
void UActorModifierRadialArrangeModifier::SetOrient(const bool bInOrient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827598)

Комментарий исходника

```
If true, will orient the selected axis torwards the center.
```

<a id="sym-827761"></a>

## UActorModifierRadialArrangeModifier::GetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 137 · function

```
bool UActorModifierRadialArrangeModifier::GetOrient() const
```

AST · строки 137–140

```
139 Возвращает bOrient
```

<a id="sym-827762"></a>

## UActorModifierRadialArrangeModifier::SetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 144 · prototype

```
void UActorModifierRadialArrangeModifier::SetOrientationAxis(EActorModifierAxis InAxis)
```

[Разбор связанной реализации](symbols-0828.md#sym-827599)

Комментарий исходника

```
Sets the axis to look at the center.
```

<a id="sym-827763"></a>

## UActorModifierRadialArrangeModifier::GetOrientationAxis

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 148 · function

```
EActorModifierAxis UActorModifierRadialArrangeModifier::GetOrientationAxis() const
```

AST · строки 148–151

```
150 Возвращает OrientationAxis
```

<a id="sym-827764"></a>

## UActorModifierRadialArrangeModifier::SetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 155 · prototype

```
void UActorModifierRadialArrangeModifier::SetBaseOrientation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0828.md#sym-827600)

Комментарий исходника

```
Sets the base rotation
```

<a id="sym-827765"></a>

## UActorModifierRadialArrangeModifier::GetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 159 · function

```
const FRotator & UActorModifierRadialArrangeModifier::GetBaseOrientation() const
```

Границы Ctags · строки 159–162

```
161 Возвращает BaseOrientation
```

<a id="sym-827766"></a>

## UActorModifierRadialArrangeModifier::SetFlipOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 166 · prototype

```
void UActorModifierRadialArrangeModifier::SetFlipOrient(const bool bInFlipOrient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827601)

Комментарий исходника

```
If true, will flip the center orientation to face outwards.
```

<a id="sym-827767"></a>

## UActorModifierRadialArrangeModifier::GetFlipOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 170 · function

```
bool UActorModifierRadialArrangeModifier::GetFlipOrient() const
```

AST · строки 170–173

```
172 Возвращает bFlipOrient
```

<a id="sym-827768"></a>

## UActorModifierRadialArrangeModifier::PostLoad

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 177 · prototype

```
void UActorModifierRadialArrangeModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827588)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827769"></a>

## UActorModifierRadialArrangeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 179 · prototype

```
void UActorModifierRadialArrangeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827589)

<a id="sym-827770"></a>

## UActorModifierRadialArrangeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 184 · prototype

```
void UActorModifierRadialArrangeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827602)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827771"></a>

## UActorModifierRadialArrangeModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 185 · prototype

```
void UActorModifierRadialArrangeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827603)

<a id="sym-827772"></a>

## UActorModifierRadialArrangeModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 186 · prototype

```
void UActorModifierRadialArrangeModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0828.md#sym-827604)

<a id="sym-827773"></a>

## UActorModifierRadialArrangeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierRadialArrangeModifier.h, строка 187 · prototype

```
void UActorModifierRadialArrangeModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827605)

<a id="sym-827774"></a>

## UActorModifierSplinePathModifier::GetSplineActorWeakPropertyName

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 34 · prototype

```
FName UActorModifierSplinePathModifier::GetSplineActorWeakPropertyName()
```

[Разбор связанной реализации](symbols-0828.md#sym-827617)

<a id="sym-827775"></a>

## UActorModifierSplinePathModifier::SetSplineActorWeak

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 37 · prototype

```
void UActorModifierSplinePathModifier::SetSplineActorWeak(TWeakObjectPtr<AActor> InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827607)

<a id="sym-827776"></a>

## UActorModifierSplinePathModifier::GetSplineActorWeak

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 38 · function

```
TWeakObjectPtr<AActor> UActorModifierSplinePathModifier::GetSplineActorWeak() const
```

AST · строки 38–41

```
40 Возвращает SplineActorWeak
```

<a id="sym-827777"></a>

## UActorModifierSplinePathModifier::SetSplineActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 44 · prototype

```
void UActorModifierSplinePathModifier::SetSplineActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827608)

<a id="sym-827778"></a>

## UActorModifierSplinePathModifier::GetSplineActor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 47 · function

```
AActor * UActorModifierSplinePathModifier::GetSplineActor() const
```

Возвращает результат SplineActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает SplineActorWeak.Get()
```

<a id="sym-827779"></a>

## UActorModifierSplinePathModifier::SetSampleMode

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 53 · prototype

```
void UActorModifierSplinePathModifier::SetSampleMode(EActorModifierLayoutSplinePathSampleMode InMode)
```

[Разбор связанной реализации](symbols-0828.md#sym-827609)

<a id="sym-827780"></a>

## UActorModifierSplinePathModifier::GetSampleMode

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 56 · function

```
EActorModifierLayoutSplinePathSampleMode UActorModifierSplinePathModifier::GetSampleMode() const
```

AST · строки 56–59

```
58 Возвращает SampleMode
```

<a id="sym-827781"></a>

## UActorModifierSplinePathModifier::SetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 62 · prototype

```
void UActorModifierSplinePathModifier::SetProgress(float InProgress)
```

[Разбор связанной реализации](symbols-0828.md#sym-827610)

<a id="sym-827782"></a>

## UActorModifierSplinePathModifier::GetProgress

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 65 · function

```
float UActorModifierSplinePathModifier::GetProgress() const
```

AST · строки 65–68

```
67 Возвращает Progress
```

<a id="sym-827783"></a>

## UActorModifierSplinePathModifier::SetDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 71 · prototype

```
void UActorModifierSplinePathModifier::SetDistance(float InDistance)
```

[Разбор связанной реализации](symbols-0828.md#sym-827611)

<a id="sym-827784"></a>

## UActorModifierSplinePathModifier::GetDistance

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 74 · function

```
float UActorModifierSplinePathModifier::GetDistance() const
```

AST · строки 74–77

```
76 Возвращает Distance
```

<a id="sym-827785"></a>

## UActorModifierSplinePathModifier::SetTime

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 80 · prototype

```
void UActorModifierSplinePathModifier::SetTime(float InTime)
```

[Разбор связанной реализации](symbols-0828.md#sym-827612)

<a id="sym-827786"></a>

## UActorModifierSplinePathModifier::GetTime

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 83 · function

```
float UActorModifierSplinePathModifier::GetTime() const
```

AST · строки 83–86

```
85 Возвращает Time
```

<a id="sym-827787"></a>

## UActorModifierSplinePathModifier::SetPointIndex

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 89 · prototype

```
void UActorModifierSplinePathModifier::SetPointIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0828.md#sym-827613)

<a id="sym-827788"></a>

## UActorModifierSplinePathModifier::GetPointIndex

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 92 · function

```
int32 UActorModifierSplinePathModifier::GetPointIndex() const
```

AST · строки 92–95

```
94 Возвращает PointIndex
```

<a id="sym-827789"></a>

## UActorModifierSplinePathModifier::SetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 98 · prototype

```
void UActorModifierSplinePathModifier::SetOrient(bool bInOrient)
```

[Разбор связанной реализации](symbols-0828.md#sym-827614)

<a id="sym-827790"></a>

## UActorModifierSplinePathModifier::GetOrient

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 101 · function

```
bool UActorModifierSplinePathModifier::GetOrient() const
```

AST · строки 101–104

```
103 Возвращает bOrient
```

<a id="sym-827791"></a>

## UActorModifierSplinePathModifier::SetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 107 · prototype

```
void UActorModifierSplinePathModifier::SetBaseOrientation(const FRotator & InOrientation)
```

[Разбор связанной реализации](symbols-0828.md#sym-827615)

<a id="sym-827792"></a>

## UActorModifierSplinePathModifier::GetBaseOrientation

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 110 · function

```
const FRotator & UActorModifierSplinePathModifier::GetBaseOrientation() const
```

Границы Ctags · строки 110–113

```
112 Возвращает BaseOrientation
```

<a id="sym-827793"></a>

## UActorModifierSplinePathModifier::SetScale

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 116 · prototype

```
void UActorModifierSplinePathModifier::SetScale(bool bInScale)
```

[Разбор связанной реализации](symbols-0828.md#sym-827616)

<a id="sym-827794"></a>

## UActorModifierSplinePathModifier::GetScale

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 119 · function

```
bool UActorModifierSplinePathModifier::GetScale() const
```

AST · строки 119–122

```
121 Возвращает bScale
```

<a id="sym-827795"></a>

## UActorModifierSplinePathModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 127 · prototype

```
void UActorModifierSplinePathModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827618)

<a id="sym-827796"></a>

## UActorModifierSplinePathModifier::OnRenderStateUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 132 · prototype

```
void UActorModifierSplinePathModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827619)

Комментарий исходника

```
~ Begin IActorModifierRenderStateUpdateHandler
```

<a id="sym-827797"></a>

## UActorModifierSplinePathModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 133 · function

```
void UActorModifierSplinePathModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-827798"></a>

## UActorModifierSplinePathModifier::OnTransformUpdated

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 137 · prototype

```
void UActorModifierSplinePathModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0828.md#sym-827620)

Комментарий исходника

```
~ Begin IActorModifierTransformUpdateHandler
```

<a id="sym-827799"></a>

## UActorModifierSplinePathModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 141 · prototype

```
void UActorModifierSplinePathModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827621)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827800"></a>

## UActorModifierSplinePathModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 142 · prototype

```
void UActorModifierSplinePathModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827623)

<a id="sym-827801"></a>

## UActorModifierSplinePathModifier::OnModifierDisabled

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 143 · prototype

```
void UActorModifierSplinePathModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827624)

<a id="sym-827802"></a>

## UActorModifierSplinePathModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 144 · prototype

```
void UActorModifierSplinePathModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827625)

<a id="sym-827803"></a>

## UActorModifierSplinePathModifier::OnSplineActorWeakChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 147 · prototype

```
void UActorModifierSplinePathModifier::OnSplineActorWeakChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827626)

<a id="sym-827804"></a>

## UActorModifierSplinePathModifier::OnSplineOptionsChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/Public/Modifiers/ActorModifierSplinePathModifier.h, строка 148 · prototype

```
void UActorModifierSplinePathModifier::OnSplineOptionsChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827627)

<a id="sym-827805"></a>

## UActorModifierHoldoutCompositeModifier::SetIncludeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 10 · function

```
void UActorModifierHoldoutCompositeModifier::SetIncludeChildren(bool bInInclude)
```

AST · строки 10–19

```
12 Если (bInInclude == bIncludeChildren)
14   Завершает вызов без значения
17 Записывает в bIncludeChildren значение bInInclude
18 Вызывает OnIncludeChildrenChanged()
```

<a id="sym-827806"></a>

## UActorModifierHoldoutCompositeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 22 · function

```
void UActorModifierHoldoutCompositeModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 22–32

```
24 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
26 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
28 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UActorModifierHoldoutCompositeModifier, bIncludeChildren))
30   Вызывает OnIncludeChildrenChanged()
```

<a id="sym-827807"></a>

## UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 35 · function

```
void UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 35–49

```
37 Вызывает Super::OnModifierCDOSetup(InMetadata)
39 Вызывает InMetadata.SetName(TEXT("HoldoutComposite"))
40 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
41 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor->FindComponentByClass<UHoldoutCompositeComponent>() == nullptr; })
45 Ветка препроцессора — #if WITH_EDITOR
46   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Holdout composite"))
47   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Renders the attached primitives in a separate pass and composites it back using an alpha holdout mask"))
```

<a id="sym-827808"></a>

## UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup::__anonff3feff40102

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 42 · function

```
bool UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup::__anonff3feff40102(const AActor* InActor)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает InActor->FindComponentByClass<UHoldoutCompositeComponent>() == nullptr
```

<a id="sym-827809"></a>

## UActorModifierHoldoutCompositeModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 51 · function

```
void UActorModifierHoldoutCompositeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 51–64

```
53 Вызывает Super::OnModifierAdded(InReason)
56 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
58   Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
59   Записывает в ReferenceActor.ReferenceActorWeak значение GetModifiedActor()
60   Записывает в ReferenceActor.bSkipHiddenActors значение false
62   Вызывает SceneExtension->TrackSceneTree(0, &ReferenceActor)
```

<a id="sym-827810"></a>

## UActorModifierHoldoutCompositeModifier::RestorePreState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 66 · function

```
void UActorModifierHoldoutCompositeModifier::RestorePreState()
```

AST · строки 66–71

```
68 Вызывает Super::RestorePreState()
70 Вызывает UnregisterPrimitiveComponents()
```

<a id="sym-827811"></a>

## UActorModifierHoldoutCompositeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 73 · function

```
void UActorModifierHoldoutCompositeModifier::Apply()
```

AST · строки 73–118

```
75 Объявляет — UCompositeCoreSubsystem* CompositeSubsystem = UWorld::GetSubsystem<UCompositeCoreSubsystem>(GetWorld());
76 Если (!CompositeSubsystem)
78   Вызывает Fail(LOCTEXT("InvalidCompositeSubsystem", "Composite subsystem is not valid"))
79   Завершает вызов без значения
82 Если (!UCompositeCoreSubsystem::IsProjectSettingsValid())
84   Вызывает Fail(LOCTEXT("InvalidProjectSettings", "Invalid holdout rendering project settings"))
85   Завершает вызов без значения
89 Вызывает ForEachComponent<UPrimitiveComponent>( [this](UPrimitiveComponent* InComponent)->bool { PrimitiveComponentsWeak.Add(InComponent); return true; } , EActorModifierCoreComponentType::All , bIncludeChildren ? EActorModifierCoreLookup::SelfAndAllChildren : EActorModifierCoreLookup::Self )
99 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
100 Вызывает PrimitiveComponents.Reserve(PrimitiveComponentsWeak.Num())
102 Вызывает Algo::TransformIf( PrimitiveComponentsWeak, PrimitiveComponents, [](const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak) { return InComponentWeak.IsValid(); }, [](const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak) { return InComponentWeak.Get(); } )
115 Вызывает CompositeSubsystem->RegisterPrimitives(PrimitiveComponents)
117 Вызывает Next()
```

<a id="sym-827812"></a>

## UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40202

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 91 · function

```
bool UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [this]
92 Вызывает PrimitiveComponentsWeak.Add(InComponent)
93 Возвращает true
```

<a id="sym-827813"></a>

## UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40302

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 106 · function

```
UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40302(const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает InComponentWeak.IsValid()
```

<a id="sym-827814"></a>

## UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40402

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 110 · function

```
UActorModifierHoldoutCompositeModifier::Apply::__anonff3feff40402(const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — []
111 Возвращает InComponentWeak.Get()
```

<a id="sym-827815"></a>

## UActorModifierHoldoutCompositeModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 120 · function

```
void UActorModifierHoldoutCompositeModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 120–128

```
122 Вызывает Super::OnSceneTreeTrackedActorChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
124 Если (bIncludeChildren)
126   Вызывает MarkModifierDirty()
```

<a id="sym-827816"></a>

## UActorModifierHoldoutCompositeModifier::OnIncludeChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 130 · function

```
void UActorModifierHoldoutCompositeModifier::OnIncludeChildrenChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает MarkModifierDirty()
```

<a id="sym-827817"></a>

## UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 135 · function

```
void UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents()
```

AST · строки 135–157

```
137 Если (UCompositeCoreSubsystem* CompositeSubsystem = UWorld::GetSubsystem<UCompositeCoreSubsystem>(GetWorld()))
139   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
140   Вызывает Algo::TransformIf( PrimitiveComponentsWeak, PrimitiveComponents, [](const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak) { return InComponentWeak.IsValid(); }, [](const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak) { return InComponentWeak.Get(); } )
153   Вызывает CompositeSubsystem->UnregisterPrimitives(PrimitiveComponents)
155   Вызывает PrimitiveComponentsWeak.Empty()
```

<a id="sym-827818"></a>

## UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents::__anonff3feff40502

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 144 · function

```
UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents::__anonff3feff40502(const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает InComponentWeak.IsValid()
```

<a id="sym-827819"></a>

## UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents::__anonff3feff40602

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Private/Modifiers/ActorModifierHoldoutCompositeModifier.cpp, строка 148 · function

```
UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents::__anonff3feff40602(const TWeakObjectPtr<UPrimitiveComponent>& InComponentWeak)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает InComponentWeak.Get()
```

<a id="sym-827820"></a>

## UActorModifierHoldoutCompositeModifier::SetIncludeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 22 · prototype

```
void UActorModifierHoldoutCompositeModifier::SetIncludeChildren(bool bInInclude)
```

[Разбор связанной реализации](symbols-0828.md#sym-827805)

<a id="sym-827821"></a>

## UActorModifierHoldoutCompositeModifier::GetIncludeChildren

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 25 · function

```
bool UActorModifierHoldoutCompositeModifier::GetIncludeChildren() const
```

AST · строки 25–28

```
27 Возвращает bIncludeChildren
```

<a id="sym-827822"></a>

## UActorModifierHoldoutCompositeModifier::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 33 · prototype

```
void UActorModifierHoldoutCompositeModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827806)

<a id="sym-827823"></a>

## UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 38 · prototype

```
void UActorModifierHoldoutCompositeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0828.md#sym-827807)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-827824"></a>

## UActorModifierHoldoutCompositeModifier::OnModifierAdded

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 39 · prototype

```
void UActorModifierHoldoutCompositeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827809)

<a id="sym-827825"></a>

## UActorModifierHoldoutCompositeModifier::RestorePreState

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 40 · prototype

```
void UActorModifierHoldoutCompositeModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0828.md#sym-827810)

<a id="sym-827826"></a>

## UActorModifierHoldoutCompositeModifier::Apply

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 41 · prototype

```
void UActorModifierHoldoutCompositeModifier::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827811)

<a id="sym-827827"></a>

## UActorModifierHoldoutCompositeModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 45 · prototype

```
void UActorModifierHoldoutCompositeModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0828.md#sym-827815)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-827828"></a>

## UActorModifierHoldoutCompositeModifier::OnIncludeChildrenChanged

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 48 · prototype

```
void UActorModifierHoldoutCompositeModifier::OnIncludeChildrenChanged()
```

[Разбор связанной реализации](symbols-0828.md#sym-827816)

<a id="sym-827829"></a>

## UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/Public/Modifiers/ActorModifierHoldoutCompositeModifier.h, строка 49 · prototype

```
void UActorModifierHoldoutCompositeModifier::UnregisterPrimitiveComponents()
```

[Разбор связанной реализации](symbols-0828.md#sym-827817)

<a id="sym-827830"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-827831"></a>

## UActorModifierCoreBase::GetShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 16 · function

```
UActorModifierCoreSharedObject * UActorModifierCoreBase::GetShared(TSubclassOf<UActorModifierCoreSharedObject> InClass,bool bInCreateIfNone) const
```

AST · строки 16–47

```
18 Объявляет — UActorModifierCoreSharedObject* SharedObject = nullptr;
20 Если (!InClass.Get())
22   Возвращает SharedObject
25 Объявляет — const AActor* ActorModified = GetModifiedActor();
26 Если (!ActorModified)
28   Возвращает SharedObject
31 Если (const UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
33   Объявляет — ULevel* Level = ActorModified->GetLevel();
34   Записывает в SharedObject значение Subsystem->GetModifierSharedObject(Level, InClass, bInCreateIfNone)
37 Если (bInCreateIfNone && !SharedObject)
39   Вызывает UE_LOGF(LogActorModifierCore, Error, "[%ls][%ls][%ls] Failed to create and retrieve the specific shared object : %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InClass.Get()->GetName())
46 Возвращает SharedObject
```

<a id="sym-827832"></a>

## UActorModifierCoreBase::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 49 · function

```
void UActorModifierCoreBase::Apply()
```

AST · строки 49–53

```
51 Вызывает checkNoEntry()
52 Вызывает Fail(FText::FromString(TEXT("Apply not implemented")))
```

<a id="sym-827833"></a>

## UActorModifierCoreBase::Next

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 55 · function

```
void UActorModifierCoreBase::Next()
```

AST с фрагментами · строки 55–93

```
57 Объявляет — auto ExecuteNext = [this]() { if (UActorModifierCoreStack* ModifierStack = GetModifierStack()) { if (!bModifierIdle && ModifierStack->ExecutionTask.GetCurrentModifier() == this) { // Success Status = FActorModifierCoreStatus(EActorModifierCoreStatus::Success, FText::GetEmpty()); ModifierStack->ExecutionTask.Next(); } else { checkf(false, TEXT("Next is called again after execution is done")) } } };
74 Если (!IsInGameThread())
76   Объявляет — TWeakObjectPtr<UActorModifierCoreBase> ThisWeak(this);
77   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([ThisWeak, ExecuteNext]() { const UActorModifierCoreBase* This = ThisWeak.Get(); if (!This) { return; } ExecuteNext(); }, {}, nullptr, ENamedThreads::GameThread)
89 Иначе
91   Вызывает ExecuteNext()
```

<a id="sym-827834"></a>

## UActorModifierCoreBase::Next::__anon884e470b0102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 58 · function

```
UActorModifierCoreBase::Next::__anon884e470b0102()
```

Лямбда AST с фрагментами · строки 58–72

```
57 Захват лямбды — [this]
59 Если (UActorModifierCoreStack* ModifierStack = GetModifierStack())
61   Если (!bModifierIdle && ModifierStack->ExecutionTask.GetCurrentModifier() == this)
64     Записывает в Status значение FActorModifierCoreStatus(EActorModifierCoreStatus::Success, FText::GetEmpty())
65     Вызывает ModifierStack->ExecutionTask.Next()
67   Иначе
69     Вызывает checkf(false, TEXT("Next is called again after execution is done"))
```

<a id="sym-827835"></a>

## UActorModifierCoreBase::Next::__anon884e470b0202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 78 · function

```
UActorModifierCoreBase::Next::__anon884e470b0202()
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [ThisWeak, ExecuteNext]
79 Объявляет — const UActorModifierCoreBase* This = ThisWeak.Get();
81 Если (!This)
83   Завершает вызов без значения
86 Вызывает ExecuteNext()
```

<a id="sym-827836"></a>

## UActorModifierCoreBase::Next::__anon884e470b0302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 87 · function

```
UActorModifierCoreBase::Next::__anon884e470b0302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-827836)

<a id="sym-827837"></a>

## UActorModifierCoreBase::Fail

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 95 · function

```
void UActorModifierCoreBase::Fail(const FText & InFailReason)
```

AST с фрагментами · строки 95–136

```
97 Объявляет — auto ExecuteFail = [this, InFailReason]() { if (UActorModifierCoreStack* ModifierStack = GetModifierStack()) { if (!bModifierIdle && ModifierStack->ExecutionTask.GetCurrentModifier() == this) { // Provide a valid failing reason checkf(!InFailReason.IsEmpty(), TEXT("Provide a valid fail reason")) // Success Status = FActorModifierCoreStatus(EActorModifierCoreStatus::Error, InFailReason); ModifierStack->ExecutionTask.Fail(); } else { checkf(false, TEXT("Fail is called again after execution is done")); } } };
117 Если (!IsInGameThread())
119   Объявляет — TWeakObjectPtr<UActorModifierCoreBase> ThisWeak(this);
120   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([ThisWeak, ExecuteFail]() { const UActorModifierCoreBase* This = ThisWeak.Get(); if (!This) { return; } ExecuteFail(); }, {}, nullptr, ENamedThreads::GameThread)
132 Иначе
134   Вызывает ExecuteFail()
```

<a id="sym-827838"></a>

## UActorModifierCoreBase::Fail::__anon884e470b0402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 98 · function

```
UActorModifierCoreBase::Fail::__anon884e470b0402()
```

Лямбда AST с фрагментами · строки 98–115

```
97 Захват лямбды — [this, InFailReason]
99 Если (UActorModifierCoreStack* ModifierStack = GetModifierStack())
101   Если (!bModifierIdle && ModifierStack->ExecutionTask.GetCurrentModifier() == this)
104     Обновляет checkf(!InFailReason.IsEmpty(), TEXT("Provide a valid fail reason")) операцией // Success Status = с FActorModifierCoreStatus(EActorModifierCoreStatus::Error, InFailReason)
108     Вызывает ModifierStack->ExecutionTask.Fail()
110   Иначе
112     Вызывает checkf(false, TEXT("Fail is called again after execution is done"))
```

<a id="sym-827839"></a>

## UActorModifierCoreBase::Fail::__anon884e470b0502

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 121 · function

```
UActorModifierCoreBase::Fail::__anon884e470b0502()
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [ThisWeak, ExecuteFail]
122 Объявляет — const UActorModifierCoreBase* This = ThisWeak.Get();
124 Если (!This)
126   Завершает вызов без значения
129 Вызывает ExecuteFail()
```

<a id="sym-827840"></a>

## UActorModifierCoreBase::Fail::__anon884e470b0602

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 130 · function

```
UActorModifierCoreBase::Fail::__anon884e470b0602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-827840)

<a id="sym-827841"></a>

## UActorModifierCoreBase::Unapply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 138 · function

```
void UActorModifierCoreBase::Unapply()
```

AST · строки 138–152

```
140 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Unapplying modifier" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
146 Если (bModifierApplied)
148   Вызывает RestorePreState()
150   Записывает в bModifierApplied значение false
```

<a id="sym-827842"></a>

## UActorModifierCoreBase::OnModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 154 · function

```
void UActorModifierCoreBase::OnModifierDirty(UActorModifierCoreBase * DirtyModifier,bool bExecute)
```

AST · строки 154–160

```
156 Если (UActorModifierCoreStack* ModifierStack = GetModifierStack())
158   Вызывает ModifierStack->OnModifierDirty(DirtyModifier, bExecute)
```

<a id="sym-827843"></a>

## UActorModifierCoreBase::GetModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 162 · function

```
const FActorModifierCoreMetadata & UActorModifierCoreBase::GetModifierMetadata() const
```

Границы Ctags · строки 162–165

```
164 Возвращает *Metadata
```

<a id="sym-827844"></a>

## UActorModifierCoreBase::GetModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 167 · function

```
FName UActorModifierCoreBase::GetModifierName() const
```

Возвращает результат Metadata->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Metadata->GetName()
```

<a id="sym-827845"></a>

## UActorModifierCoreBase::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 172 · function

```
FName UActorModifierCoreBase::GetModifierCategory() const
```

Возвращает результат Metadata->GetCategory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает Metadata->GetCategory()
```

<a id="sym-827846"></a>

## UActorModifierCoreBase::IsModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 177 · function

```
bool UActorModifierCoreBase::IsModifierStack() const
```

Возвращает результат Metadata->IsStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Metadata->IsStack()
```

<a id="sym-827847"></a>

## UActorModifierCoreBase::GetModifiedActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 182 · function

```
AActor * UActorModifierCoreBase::GetModifiedActor() const
```

AST · строки 182–189

```
184 Если (!ModifiedActor.IsValid())
186   Записывает в const_cast<UActorModifierCoreBase*>(this)->ModifiedActor значение GetTypedOuter<AActor>()
188 Возвращает ModifiedActor.Get()
```

<a id="sym-827848"></a>

## UActorModifierCoreBase::GetModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 191 · function

```
UActorModifierCoreStack * UActorModifierCoreBase::GetModifierStack() const
```

AST · строки 191–194

```
193 Возвращает GetTypedOuter<UActorModifierCoreStack>()
```

<a id="sym-827849"></a>

## UActorModifierCoreBase::GetRootModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 196 · function

```
UActorModifierCoreStack * UActorModifierCoreBase::GetRootModifierStack() const
```

AST · строки 196–207

```
199 Если (const UActorModifierCoreStack* Stack = GetModifierStack())
201   Возвращает Stack->GetRootModifierStack()
205 Объявляет — UActorModifierCoreBase* This = const_cast<UActorModifierCoreBase*>(this);
206 Возвращает Cast<UActorModifierCoreStack>(This)
```

<a id="sym-827850"></a>

## UActorModifierCoreBase::GetModifierComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 209 · function

```
UActorModifierCoreComponent * UActorModifierCoreBase::GetModifierComponent() const
```

AST · строки 209–212

```
211 Возвращает GetTypedOuter<UActorModifierCoreComponent>()
```

<a id="sym-827851"></a>

## UActorModifierCoreBase::GetPreviousModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 214 · function

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetPreviousModifier() const
```

AST · строки 214–233

```
216 Объявляет — const UActorModifierCoreBase* PreviousNameModifier = nullptr;
217 Если (const UActorModifierCoreStack* RootStack = GetRootModifierStack())
219   Вызывает RootStack->ProcessFunction([&PreviousNameModifier, this](const UActorModifierCoreBase* InModifier)->bool { // stop when we are the current modifier if (InModifier == this) { return false; } PreviousNameModifier = InModifier; return true; })
232 Возвращает PreviousNameModifier
```

<a id="sym-827852"></a>

## UActorModifierCoreBase::GetPreviousModifier::__anon884e470b0702

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 220 · function

```
bool UActorModifierCoreBase::GetPreviousModifier::__anon884e470b0702(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 220–230

```
219 Захват лямбды — [&PreviousNameModifier, this]
222 Если (InModifier == this)
224   Возвращает false
227 Записывает в PreviousNameModifier значение InModifier
229 Возвращает true
```

<a id="sym-827853"></a>

## UActorModifierCoreBase::GetNextModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 235 · function

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetNextModifier() const
```

AST · строки 235–261

```
237 Объявляет — const UActorModifierCoreBase* NextNameModifier = nullptr;
238 Если (const UActorModifierCoreStack* RootStack = GetRootModifierStack())
240   Объявляет — bool bStartSearch = false;
241   Вызывает RootStack->ProcessFunction([&NextNameModifier, &bStartSearch, this](const UActorModifierCoreBase* InModifier)->bool { if (bStartSearch) { NextNameModifier = InModifier; // stop we have found our next modifier return false; } if (InModifier == this) { bStartSearch = true; } // keep going return true; })
260 Возвращает NextNameModifier
```

<a id="sym-827854"></a>

## UActorModifierCoreBase::GetNextModifier::__anon884e470b0802

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 242 · function

```
bool UActorModifierCoreBase::GetNextModifier::__anon884e470b0802(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 242–258

```
241 Захват лямбды — [&NextNameModifier, &bStartSearch, this]
243 Если (bStartSearch)
245   Записывает в NextNameModifier значение InModifier
248   Возвращает false
251 Если (InModifier == this)
253   Записывает в bStartSearch значение true
257 Возвращает true
```

<a id="sym-827855"></a>

## UActorModifierCoreBase::GetPreviousNameModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 263 · function

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetPreviousNameModifier(const FName & InModifierName) const
```

AST · строки 263–287

```
265 Объявляет — const UActorModifierCoreBase* PreviousNameModifier = nullptr;
266 Если (const UActorModifierCoreStack* RootStack = GetRootModifierStack())
268   Вызывает RootStack->ProcessFunction([&PreviousNameModifier, InModifierName, this](const UActorModifierCoreBase* InModifier)->bool { // stop when we are the current modifier if (InModifier == this) { return false; } // is it the name we are looking for if (InModifier->GetModifierName() == InModifierName) { PreviousNameModifier = InModifier; } // keep going since we want the closest one return true; })
286 Возвращает PreviousNameModifier
```

<a id="sym-827856"></a>

## UActorModifierCoreBase::GetPreviousNameModifier::__anon884e470b0902

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 269 · function

```
bool UActorModifierCoreBase::GetPreviousNameModifier::__anon884e470b0902(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 269–284

```
268 Захват лямбды — [&PreviousNameModifier, InModifierName, this]
271 Если (InModifier == this)
273   Возвращает false
277 Если (InModifier->GetModifierName() == InModifierName)
279   Записывает в PreviousNameModifier значение InModifier
283 Возвращает true
```

<a id="sym-827857"></a>

## UActorModifierCoreBase::GetNextNameModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 289 · function

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetNextNameModifier(const FName & InModifierName) const
```

AST · строки 289–319

```
291 Объявляет — const UActorModifierCoreBase* NextNameModifier = nullptr;
292 Если (const UActorModifierCoreStack* RootStack = GetRootModifierStack())
294   Объявляет — bool bStartSearch = false;
295   Вызывает RootStack->ProcessFunction([&NextNameModifier, &bStartSearch, InModifierName, this](const UActorModifierCoreBase* InModifier)->bool { if (bStartSearch) { // is this the name we are looking for if (InModifier->GetModifierName() == InModifierName) { NextNameModifier = InModifier; // stop we have found our next modifier return false; } } if (InModifier == this) { bStartSearch = true; } // keep going return true; })
318 Возвращает NextNameModifier
```

<a id="sym-827858"></a>

## UActorModifierCoreBase::GetNextNameModifier::__anon884e470b0a02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 296 · function

```
bool UActorModifierCoreBase::GetNextNameModifier::__anon884e470b0a02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 296–316

```
295 Захват лямбды — [&NextNameModifier, &bStartSearch, InModifierName, this]
297 Если (bStartSearch)
300   Если (InModifier->GetModifierName() == InModifierName)
302     Записывает в NextNameModifier значение InModifier
305     Возвращает false
309 Если (InModifier == this)
311   Записывает в bStartSearch значение true
315 Возвращает true
```

<a id="sym-827859"></a>

## UActorModifierCoreBase::CanMarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 321 · function

```
bool UActorModifierCoreBase::CanMarkModifierDirty() const
```

AST · строки 321–339

```
323 Объявляет — const UActorModifierCoreStack* Stack = GetRootModifierStack();
326 Если (!Stack || !Stack->IsModifierIdle() || !Stack->IsModifierInitialized() || !IsModifierInitialized())
328   Возвращает false
332 Если (!IsModifierEnabled() && !IsModifierApplied())
334   Возвращает false
338 Возвращает !bModifierDirty
```

<a id="sym-827860"></a>

## UActorModifierCoreBase::MarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 341 · function

```
bool UActorModifierCoreBase::MarkModifierDirty(bool bExecute)
```

AST · строки 341–350

```
343 Если (CanMarkModifierDirty() || bExecute)
345   Записывает в bModifierDirty значение true
346   Вызывает OnModifierDirty(this, bExecute)
347   Возвращает true
349 Возвращает false
```

<a id="sym-827861"></a>

## UActorModifierCoreBase::IsModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 352 · function

```
bool UActorModifierCoreBase::IsModifierEnabled() const
```

AST · строки 352–360

```
354 Если (!bModifierEnabled)
356   Возвращает false
358 Объявляет — const UActorModifierCoreStack* Stack = GetModifierStack();
359 Возвращает !Stack || (Stack->IsModifierEnabled() && !Stack->IsModifierStackFrozen())
```

<a id="sym-827862"></a>

## UActorModifierCoreBase::ProcessLockFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 362 · function

```
void UActorModifierCoreBase::ProcessLockFunction(TFunctionRef<void ()> InFunction)
```

AST · строки 362–367

```
364 Вызывает LockModifierExecution()
365 Вызывает InFunction()
366 Вызывает UnlockModifierExecution()
```

<a id="sym-827863"></a>

## UActorModifierCoreBase::LockModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 369 · function

```
void UActorModifierCoreBase::LockModifierExecution()
```

AST · строки 369–380

```
371 Если (!bModifierExecutionLocked)
373   Записывает в bModifierExecutionLocked значение true
375   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Locking modifier execution" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
```

<a id="sym-827864"></a>

## UActorModifierCoreBase::UnlockModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 382 · function

```
void UActorModifierCoreBase::UnlockModifierExecution()
```

AST · строки 382–398

```
384 Если (bModifierExecutionLocked)
386   Записывает в bModifierExecutionLocked значение false
388   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Unlocking modifier execution" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
393   Если (IsModifierDirty())
395     Вызывает MarkModifierDirty(true)
```

<a id="sym-827865"></a>

## UActorModifierCoreBase::AddExtensionInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 400 · function

```
void UActorModifierCoreBase::AddExtensionInternal(const FName & InExtensionType,TSharedPtr<FActorModifierCoreExtension> InExtension)
```

AST · строки 400–421

```
402 Если (!InExtension.IsValid())
404   Завершает вызов без значения
407 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Adding modifier extension %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InExtensionType.ToString())
413 Вызывает ModifierExtensions.Emplace(InExtensionType, InExtension)
415 Вызывает InExtension->ConstructInternal(this, InExtensionType)
417 Если (bModifierEnabled)
419   Вызывает InExtension->EnableExtension(EActorModifierCoreEnableReason::User)
```

<a id="sym-827866"></a>

## UActorModifierCoreBase::SetModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 423 · function

```
void UActorModifierCoreBase::SetModifierEnabled(bool bInEnabled)
```

AST · строки 423–436

```
425 Если (bModifierEnabled == bInEnabled)
427   Завершает вызов без значения
430 Ветка препроцессора — #if WITH_EDITOR
431   Вызывает Modify()
434 Записывает в bModifierEnabled значение bInEnabled
435 Вызывает OnModifierEnabledChanged(/** Execute */true)
```

<a id="sym-827867"></a>

## UActorModifierCoreBase::IsModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 438 · function

```
bool UActorModifierCoreBase::IsModifierProfiling() const
```

AST · строки 438–446

```
440 Если (const UActorModifierCoreStack* Stack = GetRootModifierStack())
442   Возвращает Stack->bModifierProfiling
445 Возвращает false
```

<a id="sym-827868"></a>

## UActorModifierCoreBase::ProcessFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 448 · function

```
bool UActorModifierCoreBase::ProcessFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

Возвращает результат InFunction с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает InFunction(this)
```

<a id="sym-827869"></a>

## UActorModifierCoreBase::DeferInitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 453 · function

```
void UActorModifierCoreBase::DeferInitializeModifier()
```

AST · строки 453–476

```
455 Если (IsModifierInitialized())
457   Завершает вызов без значения
461 Объявляет — UActorModifierCoreStack* Stack = GetRootModifierStack();
463 Если (!Stack)
465   Завершает вызов без значения
468 Если (!Stack->IsModifierExecutionLocked() && !Stack->IsModifierStackInitialized())
470   Вызывает Stack->LockModifierExecution()
474 Вызывает FWorldDelegates::OnWorldTickEnd.RemoveAll(this)
475 Вызывает FWorldDelegates::OnWorldTickEnd.AddUObject(this, &UActorModifierCoreBase::PostModifierWorldLoad)
```

<a id="sym-827870"></a>

## UActorModifierCoreBase::UActorModifierCoreBase

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 478 · function

```
UActorModifierCoreBase::UActorModifierCoreBase()
```

AST · строки 478–486

```
481 Если (!IsTemplate())
483   Объявляет — const UActorModifierCoreBase* CDO = GetClass()->GetDefaultObject<UActorModifierCoreBase>();
484   Записывает в Metadata значение CDO->Metadata
```

<a id="sym-827871"></a>

## UActorModifierCoreBase::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 488 · function

```
void UActorModifierCoreBase::PostLoad()
```

AST · строки 488–546

```
490 Вызывает Super::PostLoad()
492 Объявляет — const AActor* OwningActor = GetModifiedActor();
493 Объявляет — const UObject* Outer = GetOuter();
494 Объявляет — const UActorModifierCoreComponent* OwningComponent = OwningActor ? OwningActor->FindComponentByClass<UActorModifierCoreComponent>() : nullptr;
496 Если (OwningActor && OwningComponent && Outer && Outer->IsA<AActor>())
501   Объявляет — constexpr int32 RenameFlags = REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch;
504   Если (const UActorModifierCoreStack* ThisStack = Cast<UActorModifierCoreStack>(this))
506     Объявляет — UActorModifierCoreStack* ComponentStack = OwningComponent->ModifierStack;
508     Если (ComponentStack && ComponentStack != this)
510       Объявляет — const FString ThisStackName = GetName();
511       Объявляет — const EObjectFlags ThisStackFlags = GetFlags();
513       Вызывает UE_LOGF(LogActorModifierCore, Log, "[%ls][%ls][%ls] Modifier stack migrated to component stack %ls %ls with %i modifiers" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *OwningComponent->GetName() , *ComponentStack->GetName() , ThisStack->Modifiers.Num())
521       Вызывает Rename(nullptr, GetTransientPackage(), RenameFlags)
523       Вызывает ComponentStack->Rename(*ThisStackName, nullptr, RenameFlags)
524       Записывает в ComponentStack->Modifiers значение ThisStack->Modifiers
525       Записывает в ComponentStack->bModifierProfiling значение ThisStack->bModifierProfiling
526       Вызывает ComponentStack->SetFlags(ThisStackFlags)
528       Завершает вызов без значения
532   Иначе
534     Объявляет — const bool bSuccess = Rename(nullptr, OwningComponent->GetModifierStack(), RenameFlags);
536     Вызывает UE_LOGF(LogActorModifierCore, Log, "[%ls][%ls][%ls] Modifier outer renamed to stack %ls : %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *OwningComponent->GetModifierStack()->GetName() , bSuccess ? TEXT("OK") : TEXT("Fail"))
545 Вызывает DeferInitializeModifier()
```

<a id="sym-827872"></a>

## UActorModifierCoreBase::PostEditImport

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 548 · function

```
void UActorModifierCoreBase::PostEditImport()
```

AST · строки 548–559

```
550 Вызывает Super::PostEditImport()
552 Вызывает InitializeModifier(EActorModifierCoreEnableReason::Duplicate)
555 Если (IsModifierStack())
557   Вызывает OnModifierEnabledChanged(true)
```

<a id="sym-827873"></a>

## UActorModifierCoreBase::PostDuplicate

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 561 · function

```
void UActorModifierCoreBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 561–571

```
563 Вызывает Super::PostDuplicate(DuplicateMode)
567 Если (DuplicateMode != EDuplicateMode::PIE)
569   Вызывает InitializeModifier(EActorModifierCoreEnableReason::Duplicate)
```

<a id="sym-827874"></a>

## UActorModifierCoreBase::PreEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 574 · function

```
void UActorModifierCoreBase::PreEditUndo()
```

AST · строки 574–587

```
576 Вызывает Super::PreEditUndo()
578 Если (UActorModifierCoreStack* RootStack = GetRootModifierStack())
580   Если (RootStack->IsModifierIdle())
582     Вызывает RootStack->LockModifierExecution()
583     Вызывает RootStack->MarkModifierDirty(false)
584     Вызывает RootStack->RestorePreState()
```

<a id="sym-827875"></a>

## UActorModifierCoreBase::PostEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 589 · function

```
void UActorModifierCoreBase::PostEditUndo()
```

AST · строки 589–617

```
591 Вызывает Super::PostEditUndo()
593 Объявляет — UActorModifierCoreStack* ModifierStack = GetModifierStack();
596 Объявляет — const bool bModifierInStack = ModifierStack && ModifierStack->Modifiers.Contains(this);
597 Объявляет — const bool bStackRegistered = IsA<UActorModifierCoreStack>() && !ModifierStack;
598 Объявляет — const bool bModifierValid = bModifierInStack || bStackRegistered;
600 Если (!bModifierValid)
602   Вызывает UninitializeModifier(EActorModifierCoreDisableReason::Undo)
604 Иначе
606   Вызывает InitializeModifier(EActorModifierCoreEnableReason::Undo)
610 Если (UActorModifierCoreStack* InStack = GetRootModifierStack())
612   Если (InStack->IsModifierStackInitialized())
614     Вызывает InStack->UnlockModifierExecution()
```

<a id="sym-827876"></a>

## UActorModifierCoreBase::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 619 · function

```
void UActorModifierCoreBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 619–629

```
621 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
623 Объявляет — static const FName ModifierEnabledName = GET_MEMBER_NAME_CHECKED(UActorModifierCoreBase, bModifierEnabled);
625 Если (InPropertyChangedEvent.GetMemberPropertyName() == ModifierEnabledName)
627   Вызывает OnModifierEnabledChanged()
```

<a id="sym-827877"></a>

## UActorModifierCoreBase::GetExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 632 · function

```
FActorModifierCoreExtension * UActorModifierCoreBase::GetExtension(const FName & InExtensionType) const
```

AST · строки 632–636

```
634 Объявляет — const TSharedPtr<FActorModifierCoreExtension>* Extension = ModifierExtensions.Find(InExtensionType);
635 Возвращает Extension ? Extension->Get() : nullptr
```

<a id="sym-827878"></a>

## UActorModifierCoreBase::RemoveExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 638 · function

```
bool UActorModifierCoreBase::RemoveExtension(const FName & InExtensionType)
```

AST · строки 638–657

```
640 Если (const TSharedPtr<FActorModifierCoreExtension>* Extension = ModifierExtensions.Find(InExtensionType))
642   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Removing modifier extension %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InExtensionType.ToString())
648   Если (bModifierEnabled)
650     Вызывает Extension->Get()->DisableExtension(EActorModifierCoreDisableReason::User)
653   Возвращает ModifierExtensions.Remove(InExtensionType) > 0
656 Возвращает false
```

<a id="sym-827879"></a>

## UActorModifierCoreBase::LogModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 659 · function

```
void UActorModifierCoreBase::LogModifier(const FString & InLog,bool bInForce,EActorModifierCoreStatus InType) const
```

AST · строки 659–661

```
660 Пустое тело функции.
```

<a id="sym-827880"></a>

## UActorModifierCoreBase::PostModifierCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 663 · function

```
void UActorModifierCoreBase::PostModifierCreation(UActorModifierCoreStack * InStack)
```

AST · строки 663–684

```
666 Если (GetModifierStack() == InStack)
668   Если (UActorModifierCoreBase* CDO = GetClass()->GetDefaultObject<UActorModifierCoreBase>())
670     Если (!CDO->Metadata.IsValid())
672       Если (UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
674         Вызывает ModifierSubsystem->RegisterModifierClass(CDO->GetClass(), /** Override*/true)
678     Записывает в Metadata значение CDO->Metadata
681   Записывает в ModifiedActor значение GetModifiedActor()
682   Записывает в bModifierInitialized значение false
```

<a id="sym-827881"></a>

## UActorModifierCoreBase::PostModifierCDOCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 686 · function

```
void UActorModifierCoreBase::PostModifierCDOCreation()
```

AST · строки 686–701

```
688 Если (IsTemplate())
690   Записывает в Metadata значение MakeShared<FActorModifierCoreMetadata>(this)
691   Вызывает OnModifierCDOSetup(*Metadata)
693   Ветка препроцессора — #if WITH_EDITOR
695     Если (Metadata->GetDisplayName().IsEmpty())
697       Вызывает Metadata->SetDisplayName(FText::FromString(FName::NameToDisplayString(Metadata->GetName().ToString(), false)))
```

<a id="sym-827882"></a>

## UActorModifierCoreBase::PostModifierWorldLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 703 · function

```
void UActorModifierCoreBase::PostModifierWorldLoad(UWorld * InWorld,ELevelTick InType,float InDelta)
```

AST · строки 703–748

```
705 Объявляет — const AActor* Actor = GetModifiedActor();
708 Если (Actor && InWorld == Actor->GetWorld() && !Actor->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading) && !Actor->HasAnyFlags(EObjectFlags::RF_NeedPostLoad) && !Actor->HasAnyFlags(EObjectFlags::RF_NeedPostLoadSubobjects))
715   Объявляет — const bool bActorComponentsPostLoaded = ForEachComponent<UActorComponent>([](UActorComponent* InComponent)->bool { return InComponent && !InComponent->HasAnyFlags(EObjectFlags::RF_NeedPostLoad) && !InComponent->HasAnyFlags(EObjectFlags::RF_NeedPostLoadSubobjects); } , EActorModifierCoreComponentType::All , EActorModifierCoreLookup::Self);
724   Если (!bActorComponentsPostLoaded)
726     Завершает вызов без значения
730   Вызывает FWorldDelegates::OnWorldTickEnd.RemoveAll(this)
733   Вызывает InitializeModifier(EActorModifierCoreEnableReason::Load)
736   Если (GetRootModifierStack() == this)
738     Если (IsModifierExecutionLocked())
740       Вызывает UnlockModifierExecution()
742     Иначе
744       Вызывает MarkModifierDirty()
```

<a id="sym-827883"></a>

## UActorModifierCoreBase::PostModifierWorldLoad::__anon884e470b0b02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 716 · function

```
bool UActorModifierCoreBase::PostModifierWorldLoad::__anon884e470b0b02(UActorComponent* InComponent)
```

Лямбда AST · строки 716–720

```
715 Захват лямбды — []
717 Возвращает InComponent && !InComponent->HasAnyFlags(EObjectFlags::RF_NeedPostLoad) && !InComponent->HasAnyFlags(EObjectFlags::RF_NeedPostLoadSubobjects)
```

<a id="sym-827884"></a>

## UActorModifierCoreBase::EnableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 750 · function

```
void UActorModifierCoreBase::EnableModifier(EActorModifierCoreEnableReason InReason)
```

AST · строки 750–762

```
752 Вызывает OnModifierEnabled(InReason)
755 Перебор — for (const TPair<FName, TSharedPtr<FActorModifierCoreExtension>>& ExtensionPair : ModifierExtensions)
757   Если (ExtensionPair.Value.IsValid())
759     Вызывает ExtensionPair.Value->EnableExtension(InReason)
```

<a id="sym-827885"></a>

## UActorModifierCoreBase::DisableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 764 · function

```
void UActorModifierCoreBase::DisableModifier(EActorModifierCoreDisableReason InReason)
```

AST · строки 764–776

```
766 Вызывает OnModifierDisabled(InReason)
769 Перебор — for (const TPair<FName, TSharedPtr<FActorModifierCoreExtension>>& ExtensionPair : ModifierExtensions)
771   Если (ExtensionPair.Value.IsValid())
773     Вызывает ExtensionPair.Value->DisableExtension(InReason)
```

<a id="sym-827886"></a>

## UActorModifierCoreBase::InitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 778 · function

```
void UActorModifierCoreBase::InitializeModifier(EActorModifierCoreEnableReason InReason)
```

AST с фрагментами · строки 778–837

```
781 Если (!bModifierInitialized)
783   Записывает в bModifierInitialized значение true
785   Ветка препроцессора — #if WITH_EDITOR
787     Если (!HasAnyFlags(RF_Transactional))
789       Вызывает SetFlags(GetFlags() | RF_Transactional)
794   Записывает в ModifiedActor значение GetModifiedActor()
797   Если (!Metadata.IsValid())
799     Вызывает PostModifierCreation(GetModifierStack())
802     Записывает в bModifierInitialized значение true
805     Если (!Metadata.IsValid())
807       Вызывает UE_LOGF(LogActorModifierCoreBase, Fatal, "Invalid modifier metadata for instance of class %ls", *GetClass()->GetName())
812   Если (!Profiler.IsValid())
814     Записывает в Profiler значение Metadata->CreateProfilerInstance(this)
817   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Initializing modifier with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
824   Вызывает OnModifierAdded(InReason)
827   Если (bModifierEnabled)
829     Вызывает EnableModifier(InReason)
832   Объявляет — const bool bExecuteModifiers = IsModifierStack();
833   Вызывает MarkModifierDirty(bExecuteModifiers)
835   Вызывает UActorModifierCoreStack::OnModifierAddedDelegate.Broadcast(this, InReason)
```

<a id="sym-827887"></a>

## UActorModifierCoreBase::UninitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 839 · function

```
void UActorModifierCoreBase::UninitializeModifier(EActorModifierCoreDisableReason InReason)
```

AST · строки 839–873

```
841 Если (bModifierInitialized)
843   Записывает в bModifierInitialized значение false
845   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Uninitializing modifier with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
851   Объявляет — const bool bWasModifierEnabled = bModifierEnabled;
853   Вызывает MarkModifierDirty(false)
856   Если (bModifierEnabled)
858     Записывает в bModifierEnabled значение false
859     Вызывает DisableModifier(InReason)
863   Вызывает OnModifierRemoved(InReason)
866   Записывает в ModifiedActor значение GetModifiedActor()
869   Записывает в bModifierEnabled значение bWasModifierEnabled
871   Вызывает UActorModifierCoreStack::OnModifierRemovedDelegate.Broadcast(this, InReason)
```

<a id="sym-827888"></a>

## UActorModifierCoreBase::OnModifierEnabledChanged

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 875 · function

```
void UActorModifierCoreBase::OnModifierEnabledChanged(bool bInExecute)
```

AST · строки 875–893

```
877 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Modifier %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , bModifierEnabled ? TEXT("enabled") : TEXT("disabled"))
883 Если (bModifierEnabled)
885   Вызывает EnableModifier(EActorModifierCoreEnableReason::User)
887 Иначе
889   Вызывает DisableModifier(EActorModifierCoreDisableReason::User)
892 Вызывает MarkModifierDirty(bInExecute)
```

<a id="sym-827889"></a>

## UActorModifierCoreBase::BeginModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 895 · function

```
void UActorModifierCoreBase::BeginModifierExecution()
```

AST · строки 895–912

```
897 Записывает в bModifierIdle значение false
899 Объявляет — const UActorModifierCoreStack* Stack = GetRootModifierStack();
901 Если (IsModifierEnabled() && Stack && Stack->IsModifierEnabled() && Stack->IsModifierProfiling() && Profiler.IsValid())
905   Вызывает Profiler->BeginProfiling()
908 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Applying Modifier" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
```

<a id="sym-827890"></a>

## UActorModifierCoreBase::EndModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreBase.cpp, строка 914 · function

```
void UActorModifierCoreBase::EndModifierExecution()
```

AST · строки 914–932

```
916 Записывает в bModifierIdle значение true
918 Объявляет — const UActorModifierCoreStack* Stack = GetRootModifierStack();
920 Если (IsModifierEnabled() && Stack && Stack->IsModifierEnabled() && Stack->IsModifierProfiling() && Profiler.IsValid())
924   Вызывает Profiler->EndProfiling()
927 Вызывает UE_CLOGF(Status.GetStatus() != EActorModifierCoreStatus::Success, LogActorModifierCore, Warning, "[%ls][%ls][%ls] Modifier execution failed due to reason : %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *Status.GetStatusMessage().ToString())
```

<a id="sym-827891"></a>

## UActorModifierCoreComponent::UActorModifierCoreComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 6 · function

```
UActorModifierCoreComponent::UActorModifierCoreComponent()
```

AST · строки 6–16

```
8 Записывает в ModifierStack значение CreateDefaultSubobject<UActorModifierCoreStack>(TEXT("ModifierStack"))
9 Вызывает ModifierStack->PostModifierCreation(/** Parentstack */nullptr)
11 Если (!IsTemplate())
13   Записывает в PrimaryComponentTick.bCanEverTick значение true
14   Записывает в bTickInEditor значение true
```

<a id="sym-827892"></a>

## UActorModifierCoreComponent::CreateAndExposeComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 18 · function

```
UActorModifierCoreComponent * UActorModifierCoreComponent::CreateAndExposeComponent(AActor * InParentActor)
```

AST · строки 18–53

```
20 Если (!InParentActor)
22   Возвращает nullptr
25 Если (UActorModifierCoreComponent* ModifierComponent = InParentActor->FindComponentByClass<UActorModifierCoreComponent>())
27   Возвращает ModifierComponent
30 Ветка препроцессора — #if WITH_EDITOR
31   Вызывает InParentActor->Modify()
34 Объявляет — const UClass* const ModifierComponentClass = UActorModifierCoreComponent::StaticClass();
37 Объявляет — UActorModifierCoreComponent* const ModifierComponent = NewObject<UActorModifierCoreComponent>(InParentActor , ModifierComponentClass , MakeUniqueObjectName(InParentActor, ModifierComponentClass, TEXT("ModifierStackComponent")) , RF_Transactional);
43 Вызывает InParentActor->AddInstanceComponent(ModifierComponent)
44 Вызывает ModifierComponent->OnComponentCreated()
45 Вызывает ModifierComponent->RegisterComponent()
47 Ветка препроцессора — #if WITH_EDITOR
49   Вызывает InParentActor->RerunConstructionScripts()
52 Возвращает ModifierComponent
```

<a id="sym-827893"></a>

## UActorModifierCoreComponent::OnComponentCreated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 55 · function

```
void UActorModifierCoreComponent::OnComponentCreated()
```

AST · строки 55–63

```
57 Вызывает Super::OnComponentCreated()
59 Если (ModifierStack && !ModifierStack->IsModifierInitialized())
61   Вызывает ModifierStack->InitializeModifier(EActorModifierCoreEnableReason::User)
```

<a id="sym-827894"></a>

## UActorModifierCoreComponent::OnComponentDestroyed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 65 · function

```
void UActorModifierCoreComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 65–74

```
67 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
70 Если (ModifierStack)
72   Вызывает ModifierStack->UninitializeModifier(EActorModifierCoreDisableReason::Destroyed)
```

<a id="sym-827895"></a>

## UActorModifierCoreComponent::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 76 · function

```
void UActorModifierCoreComponent::PostLoad()
```

AST · строки 76–85

```
78 Вызывает Super::PostLoad()
81 Если (ModifierStack && !ModifierStack->IsModifierInitialized())
83   Вызывает ModifierStack->DeferInitializeModifier()
```

<a id="sym-827896"></a>

## UActorModifierCoreComponent::PostEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 88 · function

```
void UActorModifierCoreComponent::PostEditUndo()
```

AST · строки 88–100

```
90 Вызывает Super::PostEditUndo()
92 Если (ModifierStack)
95   Вызывает ModifierStack->PostEditUndo()
98   Вызывает ModifierStack->MarkModifierDirty()
```

<a id="sym-827897"></a>

## UActorModifierCoreComponent::TickComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreComponent.cpp, строка 103 · function

```
void UActorModifierCoreComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

AST · строки 103–111

```
105 Вызывает Super::TickComponent(InDeltaTime, InTickType, InThisTickFunction)
107 Если (ModifierStack)
109   Вызывает ModifierStack->TickModifier(InDeltaTime)
```

<a id="sym-827898"></a>

## FActorModifierCoreMetadata::FActorModifierCoreMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 16 · function

```
FActorModifierCoreMetadata::FActorModifierCoreMetadata()
```

AST · строки 16–23

```
17 Инициализирует — : bIsStack(false) #if WITH_EDITOR , bHidden(false) , Color(FLinearColor::White)
22 Пустое тело функции.
```

<a id="sym-827899"></a>

## FActorModifierCoreMetadata::FActorModifierCoreMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 25 · function

```
FActorModifierCoreMetadata::FActorModifierCoreMetadata(const UActorModifierCoreBase * InModifier)
```

AST · строки 25–51

```
27 Вызывает check(InModifier && InModifier->IsTemplate())
29 Записывает в Class значение InModifier->GetClass()
30 Записывает в bIsStack значение InModifier->IsA<UActorModifierCoreStack>()
32 Вызывает SetCategory(DefaultCategory)
33 Вызывает SetName(Class->GetFName())
34 Вызывает SetProfilerClass<FActorModifierCoreProfiler>()
35 Вызывает SetCompatibilityRule([](const AActor* InActor)->bool { return IsValid(InActor); })
40 Ветка препроцессора — #if WITH_EDITOR
41   Записывает в Icon значение FSlateIconFinder::FindIconForClass(Class)
42   Если (!Icon.IsSet())
44     Записывает в Icon значение FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass())
47   Записывает в Description значение Class->GetToolTipText()
48   Записывает в DisplayName значение Class->GetDisplayNameText()
49   Записывает в bHidden значение Class->HasMetaData("Hidden")
```

<a id="sym-827900"></a>

## FActorModifierCoreMetadata::FActorModifierCoreMetadata::__anon77652ab20102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 36 · function

```
bool FActorModifierCoreMetadata::FActorModifierCoreMetadata::__anon77652ab20102(const AActor* InActor)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает IsValid(InActor)
```

<a id="sym-827901"></a>

## FActorModifierCoreMetadata::IsDisallowedAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 53 · function

```
bool FActorModifierCoreMetadata::IsDisallowedAfter(const FName & InModifierName) const
```

Возвращает результат DisallowedAfter.Contains с аргументами InModifierName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает DisallowedAfter.Contains(InModifierName)
```

<a id="sym-827902"></a>

## FActorModifierCoreMetadata::IsDisallowedBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 58 · function

```
bool FActorModifierCoreMetadata::IsDisallowedBefore(const FName & InModifierName) const
```

Возвращает результат DisallowedBefore.Contains с аргументами InModifierName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает DisallowedBefore.Contains(InModifierName)
```

<a id="sym-827903"></a>

## FActorModifierCoreMetadata::IsAllowedAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 63 · function

```
bool FActorModifierCoreMetadata::IsAllowedAfter(const FName & InModifierName) const
```

AST · строки 63–66

```
65 Возвращает !IsDisallowedAfter(InModifierName)
```

<a id="sym-827904"></a>

## FActorModifierCoreMetadata::IsAllowedBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 68 · function

```
bool FActorModifierCoreMetadata::IsAllowedBefore(const FName & InModifierName) const
```

AST · строки 68–71

```
70 Возвращает !IsDisallowedBefore(InModifierName)
```

<a id="sym-827905"></a>

## FActorModifierCoreMetadata::IsCompatibleWith

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 73 · function

```
bool FActorModifierCoreMetadata::IsCompatibleWith(const AActor * InActor) const
```

AST · строки 73–81

```
75 Если (CompatibilityRuleDelegate.IsBound())
77   Возвращает CompatibilityRuleDelegate.Execute(InActor)
80 Возвращает CompatibilityRuleFunction(InActor)
```

<a id="sym-827906"></a>

## FActorModifierCoreMetadata::DependsOn

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 83 · function

```
bool FActorModifierCoreMetadata::DependsOn(const FName & InModifierName) const
```

AST · строки 83–101

```
85 Если (InModifierName.IsNone() || Name == InModifierName)
87   Возвращает false
90 Если (Dependencies.Contains(InModifierName))
92   Возвращает true
95 Если (const UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
97   Объявляет — TArray<FName> OutDependencies;
98   Возвращает Subsystem->BuildModifierDependencies(Name, OutDependencies) && OutDependencies.Contains(InModifierName)
100 Возвращает false
```

<a id="sym-827907"></a>

## FActorModifierCoreMetadata::IsRequiredBy

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 103 · function

```
bool FActorModifierCoreMetadata::IsRequiredBy(const FName & InModifierName) const
```

AST · строки 103–116

```
105 Если (InModifierName.IsNone() || Name == InModifierName)
107   Возвращает false
110 Если (const UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
112   Объявляет — TArray<FName> OutDependencies;
113   Возвращает Subsystem->BuildModifierDependencies(InModifierName, OutDependencies) && OutDependencies.Contains(Name)
115 Возвращает false
```

<a id="sym-827908"></a>

## FActorModifierCoreMetadata::ShouldAvoidBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 118 · function

```
bool FActorModifierCoreMetadata::ShouldAvoidBefore(FName InCategory) const
```

Возвращает результат AvoidedBeforeCategories.Contains с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает AvoidedBeforeCategories.Contains(InCategory)
```

<a id="sym-827909"></a>

## FActorModifierCoreMetadata::ShouldAvoidAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 123 · function

```
bool FActorModifierCoreMetadata::ShouldAvoidAfter(FName InCategory) const
```

Возвращает результат AvoidedAfterCategories.Contains с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает AvoidedAfterCategories.Contains(InCategory)
```

<a id="sym-827910"></a>

## FActorModifierCoreMetadata::ResetDefault

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 128 · function

```
bool FActorModifierCoreMetadata::ResetDefault()
```

AST · строки 128–153

```
130 Если (const UActorModifierCoreBase* CDO = GetClass()->GetDefaultObject<UActorModifierCoreBase>())
132   Объявляет — const FActorModifierCoreMetadata& CDOMetadata = CDO->GetModifierMetadata();
134   Ветка препроцессора — #if WITH_EDITOR
135     Записывает в Color значение CDOMetadata.Color
136     Записывает в Icon значение CDOMetadata.Icon
137     Записывает в bHidden значение CDOMetadata.bHidden
140   Записывает в Dependencies значение CDOMetadata.Dependencies
141   Записывает в DisallowedAfter значение CDOMetadata.DisallowedAfter
142   Записывает в DisallowedBefore значение CDOMetadata.DisallowedBefore
143   Записывает в bTickAllowed значение CDOMetadata.bTickAllowed
144   Записывает в bMultipleAllowed значение CDOMetadata.bMultipleAllowed
145   Записывает в CompatibilityRuleFunction значение CDOMetadata.CompatibilityRuleFunction
146   Записывает в CompatibilityRuleDelegate значение CDOMetadata.CompatibilityRuleDelegate
147   Записывает в ProfilerFunction значение CDOMetadata.ProfilerFunction
149   Возвращает true
152 Возвращает false
```

<a id="sym-827911"></a>

## FActorModifierCoreMetadata::SetDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 156 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetDisplayName(const FText & InName)
```

Границы Ctags · строки 156–169

```
158 Записывает в DisplayName значение InName
160 Если (const TSubclassOf<UActorModifierCoreBase> ModifierClass = GetClass())
162   Если (ModifierClass->IsChildOf<UActorModifierCoreBlueprintBase>())
164     Записывает в DisplayName значение FText::Format(LOCTEXT("BlueprintModifierDisplayName", "{0} {1}"), DisplayName, LOCTEXT("BlueprintModifierLabel", "(Blueprint)"))
168 Возвращает *this
```

<a id="sym-827912"></a>

## FActorModifierCoreMetadata::SetDescription

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 171 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetDescription(const FText & InDescription)
```

Границы Ctags · строки 171–175

```
173 Записывает в Description значение InDescription
174 Возвращает *this
```

<a id="sym-827913"></a>

## FActorModifierCoreMetadata::SetColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 177 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetColor(const FLinearColor & InColor)
```

Границы Ctags · строки 177–181

```
179 Записывает в Color значение InColor
180 Возвращает *this
```

<a id="sym-827914"></a>

## FActorModifierCoreMetadata::SetIcon

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 183 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetIcon(const FSlateIcon & InIcon)
```

Границы Ctags · строки 183–187

```
185 Записывает в Icon значение InIcon
186 Возвращает *this
```

<a id="sym-827915"></a>

## FActorModifierCoreMetadata::SetHidden

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 189 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetHidden(bool bInHidden)
```

Границы Ctags · строки 189–193

```
191 Записывает в bHidden значение bInHidden
192 Возвращает *this
```

<a id="sym-827916"></a>

## FActorModifierCoreMetadata::SetupProfilerInstanceInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 196 · function

```
void FActorModifierCoreMetadata::SetupProfilerInstanceInternal(TSharedPtr<FActorModifierCoreProfiler> InProfiler,UActorModifierCoreBase * InModifier,const FName & InProfilerType) const
```

AST · строки 196–204

```
198 Если (!InProfiler.IsValid() || InProfilerType.IsNone())
200   Завершает вызов без значения
203 Вызывает InProfiler->ConstructInternal(InModifier, InProfilerType)
```

<a id="sym-827917"></a>

## FActorModifierCoreMetadata::SetName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 206 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetName(FName InName)
```

Границы Ctags · строки 206–210

```
208 Записывает в Name значение InName
209 Возвращает *this
```

<a id="sym-827918"></a>

## FActorModifierCoreMetadata::SetCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 212 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCategory(FName InCategory)
```

Границы Ctags · строки 212–216

```
214 Записывает в Category значение InCategory
215 Возвращает *this
```

<a id="sym-827919"></a>

## FActorModifierCoreMetadata::AllowTick

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 218 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AllowTick(bool bInAllowed)
```

Границы Ctags · строки 218–222

```
220 Записывает в bTickAllowed значение bInAllowed
221 Возвращает *this
```

<a id="sym-827920"></a>

## FActorModifierCoreMetadata::AllowMultiple

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 224 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AllowMultiple(bool bInAllowed)
```

Границы Ctags · строки 224–228

```
226 Записывает в bMultipleAllowed значение bInAllowed
227 Возвращает *this
```

<a id="sym-827921"></a>

## FActorModifierCoreMetadata::AddDependency

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 230 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AddDependency(const FName & InModifierName)
```

Границы Ctags · строки 230–234

```
232 Вызывает Dependencies.AddUnique(InModifierName)
233 Возвращает *this
```

<a id="sym-827922"></a>

## FActorModifierCoreMetadata::DisallowBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 236 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::DisallowBefore(const FName & InModifierName)
```

Границы Ctags · строки 236–240

```
238 Вызывает DisallowedBefore.Add(InModifierName)
239 Возвращает *this
```

<a id="sym-827923"></a>

## FActorModifierCoreMetadata::DisallowAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 242 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::DisallowAfter(const FName & InModifierName)
```

Границы Ctags · строки 242–246

```
244 Вызывает DisallowedAfter.Add(InModifierName)
245 Возвращает *this
```

<a id="sym-827924"></a>

## FActorModifierCoreMetadata::AvoidBeforeCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 248 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AvoidBeforeCategory(const FName & InCategory)
```

Границы Ctags · строки 248–252

```
250 Вызывает AvoidedBeforeCategories.Add(InCategory)
251 Возвращает *this
```

<a id="sym-827925"></a>

## FActorModifierCoreMetadata::AvoidAfterCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 254 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AvoidAfterCategory(const FName & InCategory)
```

Границы Ctags · строки 254–258

```
256 Вызывает AvoidedAfterCategories.Add(InCategory)
257 Возвращает *this
```

<a id="sym-827926"></a>

## FActorModifierCoreMetadata::SetCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 260 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCompatibilityRule(const TFunction<bool (const AActor *)> & InModifierRule)
```

Границы Ctags · строки 260–264

```
262 Записывает в CompatibilityRuleFunction значение InModifierRule
263 Возвращает *this
```

<a id="sym-827927"></a>

## FActorModifierCoreMetadata::SetCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 266 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCompatibilityRule(const FModifierCompatibilityRule & InModifierRule)
```

Границы Ctags · строки 266–270

```
268 Записывает в CompatibilityRuleDelegate значение InModifierRule
269 Возвращает *this
```

<a id="sym-827928"></a>

## FActorModifierCoreMetadata::CreateModifierInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 272 · function

```
UActorModifierCoreBase * FActorModifierCoreMetadata::CreateModifierInstance(UActorModifierCoreStack * InStack) const
```

AST · строки 272–282

```
274 Если (InStack && InStack->GetModifiedActor())
276   Объявляет — UActorModifierCoreBase* NewModifierInstance = NewObject<UActorModifierCoreBase>(InStack, Class, NAME_None, RF_Transactional);
277   Вызывает NewModifierInstance->PostModifierCreation(InStack)
278   Возвращает NewModifierInstance
281 Возвращает nullptr
```

<a id="sym-827929"></a>

## FActorModifierCoreMetadata::CreateProfilerInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 284 · function

```
TSharedPtr<FActorModifierCoreProfiler> FActorModifierCoreMetadata::CreateProfilerInstance(UActorModifierCoreBase * InModifier) const
```

AST · строки 284–292

```
286 Если (InModifier && InModifier->GetModifiedActor())
288   Возвращает ProfilerFunction(InModifier)
291 Возвращает nullptr
```

<a id="sym-827930"></a>

## FActorModifierCoreStackSearchOp::GetDefault

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 294 · function

```
const FActorModifierCoreStackSearchOp & FActorModifierCoreStackSearchOp::GetDefault()
```

Границы Ctags · строки 294–298

```
296 Объявляет — static const FActorModifierCoreStackSearchOp Default = {};
297 Возвращает Default
```

<a id="sym-827931"></a>

## FActorModifierCoreScopedLock::FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 300 · function

```
FActorModifierCoreScopedLock::FActorModifierCoreScopedLock(UActorModifierCoreBase * InModifier)
```

AST · строки 300–307

```
302 Если (InModifier)
304   Вызывает InModifier->LockModifierExecution()
305   Вызывает ModifiersWeak.Add(InModifier)
```

<a id="sym-827932"></a>

## FActorModifierCoreScopedLock::FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 309 · function

```
FActorModifierCoreScopedLock::FActorModifierCoreScopedLock(const TSet<UActorModifierCoreBase * > & InModifiers)
```

AST · строки 309–320

```
312 Перебор — for (UActorModifierCoreBase* Modifier : InModifiers)
314   Если (Modifier)
316     Вызывает Modifier->LockModifierExecution()
317     Вызывает ModifiersWeak.Add(Modifier)
```

<a id="sym-827933"></a>

## FActorModifierCoreScopedLock::~FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 322 · function

```
FActorModifierCoreScopedLock::~FActorModifierCoreScopedLock()
```

AST · строки 322–334

```
325 Перебор — for (const TWeakObjectPtr<UActorModifierCoreBase>& ModifierWeak : ModifiersWeak)
327   Если (UActorModifierCoreBase* Modifier = ModifierWeak.Get())
329     Вызывает Modifier->UnlockModifierExecution()
333 Вызывает ModifiersWeak.Empty()
```

<a id="sym-827934"></a>

## FActorModifierCoreExecutionTask::Restore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 336 · function

```
void FActorModifierCoreExecutionTask::Restore()
```

AST · строки 336–375

```
338 Объявляет — bool bAllModifiersDirty = false;
339 Если (ModifierStack)
341   Записывает в bAllModifiersDirty значение ModifierStack->bAllModifiersDirty
345 Объявляет — bool bModifierBeforeDirty = false;
346 Объявляет — TArray<TObjectPtr<UActorModifierCoreBase>> ModifiersRestoreChain;
347 Вызывает ModifiersRestoreChain.Reserve(Modifiers.Num())
348 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
350   Если (Modifier)
352     Если ((bAllModifiersDirty || bModifierBeforeDirty || Modifier->IsModifierDirty()))
354       Записывает в bModifierBeforeDirty значение true
355       Вызывает ModifiersRestoreChain.Add(Modifier)
361 Вызывает Algo::Reverse(ModifiersRestoreChain)
364 Перебор — for (TObjectPtr<UActorModifierCoreBase>& Modifier : ModifiersRestoreChain)
366   Если (Modifier && Modifier->IsModifierApplied())
369     Вызывает Modifier->Unapply()
373 Записывает в CurrentIndex значение INDEX_NONE
374 Вызывает Modifiers.Empty()
```

<a id="sym-827935"></a>

## FActorModifierCoreExecutionTask::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 377 · function

```
void FActorModifierCoreExecutionTask::Apply(TConstArrayView<UActorModifierCoreBase * > InModifiers,UActorModifierCoreStack * InStack)
```

AST с фрагментами · строки 377–391

```
379 Вызывает check(Modifiers.IsEmpty() && CurrentIndex == INDEX_NONE)
381 Вызывает BuildExecutionChain(InModifiers, InStack)
383 Если (Modifiers.IsValidIndex(CurrentIndex))
385   Вызывает ExecuteCurrentModifier()
387 Иначе
387   Если (ModifierStack)
389     Вызывает ModifierStack->OnModifierExecutionFinished(/** Result */true)
```

<a id="sym-827936"></a>

## FActorModifierCoreExecutionTask::Next

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 393 · function

```
void FActorModifierCoreExecutionTask::Next()
```

AST · строки 393–410

```
395 Объявляет — UActorModifierCoreBase* CurrentModifier = Modifiers[CurrentIndex];
397 Если (!CurrentModifier->IsModifierIdle())
400   Вызывает CurrentModifier->EndModifierExecution()
404 Записывает в CurrentModifier->bModifierDirty значение false
405 Записывает в CurrentModifier->bModifierApplied значение true
408 Операция — CurrentIndex++
409 Вызывает ExecuteCurrentModifier()
```

<a id="sym-827937"></a>

## FActorModifierCoreExecutionTask::Fail

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 412 · function

```
void FActorModifierCoreExecutionTask::Fail()
```

AST · строки 412–426

```
414 Объявляет — UActorModifierCoreBase* CurrentModifier = Modifiers[CurrentIndex];
416 Если (!CurrentModifier->IsModifierIdle())
419   Вызывает CurrentModifier->EndModifierExecution()
422 Если (ModifierStack)
424   Вызывает ModifierStack->OnModifierExecutionFinished(/** Result */false)
```

<a id="sym-827938"></a>

## FActorModifierCoreExecutionTask::Skip

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 428 · function

```
void FActorModifierCoreExecutionTask::Skip()
```

AST · строки 428–440

```
430 Объявляет — UActorModifierCoreBase* CurrentModifier = Modifiers[CurrentIndex];
433 Записывает в CurrentModifier->Status значение FActorModifierCoreStatus(EActorModifierCoreStatus::Success, FText::GetEmpty())
434 Записывает в CurrentModifier->bModifierDirty значение false
435 Записывает в CurrentModifier->bModifierApplied значение false
438 Операция — CurrentIndex++
439 Вызывает ExecuteCurrentModifier()
```

<a id="sym-827939"></a>

## FActorModifierCoreExecutionTask::GetCurrentModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 442 · function

```
UActorModifierCoreBase * FActorModifierCoreExecutionTask::GetCurrentModifier() const
```

AST · строки 442–450

```
444 Если (Modifiers.IsValidIndex(CurrentIndex))
446   Возвращает Modifiers[CurrentIndex]
449 Возвращает nullptr
```

<a id="sym-827940"></a>

## FActorModifierCoreExecutionTask::ReplaceModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 452 · function

```
void FActorModifierCoreExecutionTask::ReplaceModifier(UActorModifierCoreBase & InOldModifier,UActorModifierCoreBase & InNewModifier)
```

AST · строки 452–460

```
454 Объявляет — const int32 Index = Modifiers.Find(&InOldModifier);
456 Если (Modifiers.IsValidIndex(Index))
458   Записывает в Modifiers[Index] значение &InNewModifier
```

<a id="sym-827941"></a>

## FActorModifierCoreExecutionTask::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 462 · function

```
void FActorModifierCoreExecutionTask::RemoveModifier(UActorModifierCoreBase & InModifier)
```

Передаёт управление Modifiers.Remove с аргументами &InModifier. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает Modifiers.Remove(&InModifier)
```

<a id="sym-827942"></a>

## FActorModifierCoreExecutionTask::BuildExecutionChain

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 467 · function

```
void FActorModifierCoreExecutionTask::BuildExecutionChain(TConstArrayView<UActorModifierCoreBase * > InModifiers,UActorModifierCoreStack * InStack)
```

AST · строки 467–498

```
469 Записывает в ModifierStack значение InStack
470 Записывает в Modifiers значение InModifiers
472 Объявляет — bool bAllModifiersDirty = false;
474 Если (ModifierStack)
476   Если (!ModifierStack->IsModifierEnabled())
478     Завершает вызов без значения
481   Записывает в bAllModifiersDirty значение ModifierStack->bAllModifiersDirty
484 Цикл — for (int32 Index = 0; Index < Modifiers.Num(); ++Index)
486   Если (UActorModifierCoreBase* Modifier = Modifiers[Index])
488     Если (bAllModifiersDirty || Modifier->IsModifierDirty() // Give a chance to non tickable modifier to set themselves dirty too || (!Modifier->GetModifierMetadata().IsTickAllowed() && Modifier->IsModifierDirtyable()))
493       Записывает в CurrentIndex значение Index
494       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-827943"></a>

## FActorModifierCoreExecutionTask::ExecuteCurrentModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreDefs.cpp, строка 500 · function

```
void FActorModifierCoreExecutionTask::ExecuteCurrentModifier()
```

AST · строки 500–553

```
503 Если (CurrentIndex > Modifiers.Num() - 1)
505   Если (ModifierStack)
507     Вызывает ModifierStack->OnModifierExecutionFinished(/** Result */true)
510   Завершает вызов без значения
513 Объявляет — const TObjectPtr<UActorModifierCoreBase>& Modifier = Modifiers[CurrentIndex];
515 Если (!IsValid(Modifier))
517   Если (ModifierStack)
519     Вызывает ModifierStack->OnModifierExecutionFinished(/** Result */false)
522   Завершает вызов без значения
525 Объявляет — const bool bValidActor = IsValid(Modifier->GetModifiedActor());
526 Объявляет — const bool bModifierReady = Modifier->bModifierIdle && Modifier->IsModifierReady();
528 Если (bValidActor && bModifierReady)
530   Объявляет — const bool bModifierStackFrozen = ModifierStack && ModifierStack->IsModifierStackFrozen();
531   Если (!bModifierStackFrozen && (Modifier->bModifierEnabled || Modifier->IsModifierStack()))
534     Вызывает Modifier->BeginModifierExecution()
537     Вызывает Modifier->SavePreState()
540     Вызывает Modifier->Apply()
543   Иначе
545     Вызывает Skip()
549 Иначе
551   Вызывает Fail()
```

<a id="sym-827944"></a>

## FActorModifierCoreExtension::~FActorModifierCoreExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 6 · function

```
FActorModifierCoreExtension::~FActorModifierCoreExtension()
```

Передаёт управление DisableExtension с аргументами EActorModifierCoreDisableReason::Destroyed. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает DisableExtension(EActorModifierCoreDisableReason::Destroyed)
```

<a id="sym-827945"></a>

## FActorModifierCoreExtension::ConstructInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 11 · function

```
void FActorModifierCoreExtension::ConstructInternal(UActorModifierCoreBase * InModifier,const FName & InExtensionType)
```

AST · строки 11–22

```
13 Если (bExtensionInitialized)
15   Завершает вызов без значения
18 Записывает в ModifierWeak значение InModifier
19 Записывает в ExtensionType значение InExtensionType
20 Записывает в bExtensionInitialized значение true
21 Вызывает OnExtensionInitialized()
```

<a id="sym-827946"></a>

## FActorModifierCoreExtension::EnableExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 24 · function

```
void FActorModifierCoreExtension::EnableExtension(EActorModifierCoreEnableReason InReason)
```

AST · строки 24–33

```
26 Объявляет — const UActorModifierCoreBase* Modifier = GetModifier();
28 Если (!bExtensionEnabled && Modifier)
30   Записывает в bExtensionEnabled значение true
31   Вызывает OnExtensionEnabled(InReason)
```

<a id="sym-827947"></a>

## FActorModifierCoreExtension::DisableExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 35 · function

```
void FActorModifierCoreExtension::DisableExtension(EActorModifierCoreDisableReason InReason)
```

AST · строки 35–42

```
37 Если (bExtensionEnabled)
39   Записывает в bExtensionEnabled значение false
40   Вызывает OnExtensionDisabled(InReason)
```

<a id="sym-827948"></a>

## FActorModifierCoreExtension::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 44 · function

```
AActor * FActorModifierCoreExtension::GetModifierActor() const
```

AST · строки 44–48

```
46 Объявляет — const UActorModifierCoreBase* Modifier = GetModifier();
47 Возвращает Modifier ? Modifier->GetModifiedActor() : nullptr
```

<a id="sym-827949"></a>

## FActorModifierCoreExtension::GetModifierWorld

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 50 · function

```
UWorld * FActorModifierCoreExtension::GetModifierWorld() const
```

AST · строки 50–54

```
52 Объявляет — const AActor* ModifiedActor = GetModifierActor();
53 Возвращает ModifiedActor ? ModifiedActor->GetWorld() : nullptr
```

<a id="sym-827950"></a>

## FActorModifierCoreExtension::GetModifierLevel

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreExtension.cpp, строка 56 · function

```
ULevel * FActorModifierCoreExtension::GetModifierLevel() const
```

AST · строки 56–60

```
58 Объявляет — const AActor* ModifiedActor = GetModifierActor();
59 Возвращает ModifiedActor ? ModifiedActor->GetLevel() : nullptr
```

<a id="sym-827951"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreSharedActor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-827952"></a>

## AActorModifierCoreSharedActor::AActorModifierCoreSharedActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 9 · function

```
AActorModifierCoreSharedActor::AActorModifierCoreSharedActor()
```

Передаёт управление OnDestroyed.AddUniqueDynamic с аргументами this, &AActorModifierCoreSharedActor::OnActorDestroyed. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает OnDestroyed.AddUniqueDynamic(this, &AActorModifierCoreSharedActor::OnActorDestroyed)
```

<a id="sym-827953"></a>

## AActorModifierCoreSharedActor::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 14 · function

```
void AActorModifierCoreSharedActor::PostLoad()
```

AST · строки 14–34

```
16 Вызывает Super::PostLoad()
18 Если (const UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
20   Вызывает Subsystem->RegisterModifierSharedProvider(this)
24 Цикл — for (TMap<TObjectPtr<UClass>, TObjectPtr<UActorModifierCoreSharedObject>>::TIterator It(SharedObjects); It; ++It)
26   Если (!IsValid(It->Value.Get()))
28     Вызывает It.RemoveCurrent()
29     Переходит к следующей итерации — continue;
32   Вызывает UE_LOGF(LogActorModifierCoreSharedActor, Verbose, "%ls : Modifier Shared object of class %ls loaded", *GetActorNameOrLabel(), *It->Key->GetName())
```

<a id="sym-827954"></a>

## AActorModifierCoreSharedActor::FindOrAddShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 36 · function

```
UActorModifierCoreSharedObject * AActorModifierCoreSharedActor::FindOrAddShared(TSubclassOf<UActorModifierCoreSharedObject> InSharedClass)
```

AST · строки 36–54

```
38 Если (!InSharedClass.Get())
40   Возвращает nullptr
43 Если (UActorModifierCoreSharedObject* SharedObject = FindShared(InSharedClass))
45   Возвращает SharedObject
48 Объявляет — UActorModifierCoreSharedObject* NewSharedObject = NewObject<UActorModifierCoreSharedObject>(this, InSharedClass);
49 Вызывает SharedObjects.Add(InSharedClass, NewSharedObject)
51 Вызывает UE_LOGF(LogActorModifierCoreSharedActor, Verbose, "%ls : Modifier Shared object of class %ls created", *GetActorNameOrLabel(), *InSharedClass->GetName())
53 Возвращает NewSharedObject
```

<a id="sym-827955"></a>

## AActorModifierCoreSharedActor::FindShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 56 · function

```
UActorModifierCoreSharedObject * AActorModifierCoreSharedActor::FindShared(TSubclassOf<UActorModifierCoreSharedObject> InSharedClass) const
```

AST · строки 56–67

```
58 Если (const TObjectPtr<UActorModifierCoreSharedObject>* SharedObject = SharedObjects.Find(InSharedClass))
60   Если (IsValid(SharedObject->Get()))
62     Возвращает SharedObject->Get()
66 Возвращает nullptr
```

<a id="sym-827956"></a>

## AActorModifierCoreSharedActor::OnActorDestroyed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.cpp, строка 69 · function

```
void AActorModifierCoreSharedActor::OnActorDestroyed(AActor * InActor)
```

AST · строки 69–75

```
71 Если (const UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
73   Вызывает Subsystem->UnregisterModifierSharedProvider(InActor)
```

<a id="sym-827957"></a>

## AActorModifierCoreSharedActor::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 23 · prototype

```
void AActorModifierCoreSharedActor::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827953)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-827958"></a>

## AActorModifierCoreSharedActor::AActorModifierCoreSharedActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 26 · prototype

```
AActorModifierCoreSharedActor::AActorModifierCoreSharedActor()
```

[Разбор связанной реализации](symbols-0828.md#sym-827952)

<a id="sym-827959"></a>

## AActorModifierCoreSharedActor::FindOrAddShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 30 · function

```
InSharedClass * AActorModifierCoreSharedActor::FindOrAddShared()
```

AST · строки 30–34

```
32 Объявляет — UClass* SharedClass = InSharedClass::StaticClass();
33 Возвращает Cast<InSharedClass>(FindOrAddShared(SharedClass))
```

<a id="sym-827960"></a>

## AActorModifierCoreSharedActor::FindShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 38 · function

```
InSharedClass * AActorModifierCoreSharedActor::FindShared() const
```

AST · строки 38–42

```
40 Объявляет — UClass* SharedClass = InSharedClass::StaticClass();
41 Возвращает Cast<InSharedClass>(FindShared(SharedClass))
```

<a id="sym-827961"></a>

## AActorModifierCoreSharedActor::FindOrAddShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 45 · prototype

```
UActorModifierCoreSharedObject * AActorModifierCoreSharedActor::FindOrAddShared(TSubclassOf<UActorModifierCoreSharedObject> InSharedClass)
```

[Разбор связанной реализации](symbols-0828.md#sym-827954)

Комментарий исходника

```
Queries a shared object or create one if none
```

<a id="sym-827962"></a>

## AActorModifierCoreSharedActor::FindShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 48 · prototype

```
UActorModifierCoreSharedObject * AActorModifierCoreSharedActor::FindShared(TSubclassOf<UActorModifierCoreSharedObject> InSharedClass) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827955)

Комментарий исходника

```
Queries a shared object
```

<a id="sym-827963"></a>

## AActorModifierCoreSharedActor::OnActorDestroyed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreSharedActor.h, строка 52 · prototype

```
void AActorModifierCoreSharedActor::OnActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827956)

Комментарий исходника

```
Called when actor is destroyed
```

<a id="sym-827964"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreStack,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-827965"></a>

## UActorModifierCoreStack::Create

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 22 · function

```
UActorModifierCoreStack * UActorModifierCoreStack::Create(UActorModifierCoreComponent * InComponent,UActorModifierCoreStack * InParentStack)
```

AST · строки 22–41

```
24 Если (IsValid(InComponent) && (!InParentStack || InParentStack->GetModifiedActor() == InComponent->GetOwner()))
26   Объявляет — UObject* NewOuter = nullptr;
27   Если (InParentStack)
29     Записывает в NewOuter значение InParentStack
31   Иначе
33     Записывает в NewOuter значение InComponent
35   Объявляет — UActorModifierCoreStack* NewStack = NewObject<UActorModifierCoreStack>(NewOuter, NAME_None, RF_Transactional);
36   Вызывает NewStack->PostModifierCreation(InParentStack)
37   Вызывает NewStack->InitializeModifier(EActorModifierCoreEnableReason::User)
38   Возвращает NewStack
40 Возвращает nullptr
```

<a id="sym-827966"></a>

## UActorModifierCoreStack::IsModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 43 · function

```
bool UActorModifierCoreStack::IsModifierStackFrozen() const
```

AST · строки 43–46

```
45 Возвращает bModifierStackFrozen
```

<a id="sym-827967"></a>

## UActorModifierCoreStack::SetModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 48 · function

```
void UActorModifierCoreStack::SetModifierStackFrozen(bool bInFrozen)
```

AST · строки 48–57

```
50 Если (bModifierStackFrozen == bInFrozen)
52   Завершает вызов без значения
55 Записывает в bModifierStackFrozen значение bInFrozen
56 Вызывает OnModifierStackFrozenChanged()
```

<a id="sym-827968"></a>

## UActorModifierCoreStack::IsModifierReady

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 59 · function

```
bool UActorModifierCoreStack::IsModifierReady() const
```

AST · строки 59–72

```
61 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
63   Если (!Modifier || !Modifier->IsModifierReady() || !Modifier->IsModifierIdle() || Modifier->IsModifierExecutionLocked())
68     Возвращает false
71 Возвращает true
```

<a id="sym-827969"></a>

## UActorModifierCoreStack::ProcessFunctionOnRestore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 74 · function

```
void UActorModifierCoreStack::ProcessFunctionOnRestore(const TFunction<void ()> & InFunction)
```

Передаёт управление OnRestoreFunctions.Add с аргументами InFunction. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает OnRestoreFunctions.Add(InFunction)
```

<a id="sym-827970"></a>

## UActorModifierCoreStack::ProcessFunctionOnIdle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 79 · function

```
void UActorModifierCoreStack::ProcessFunctionOnIdle(const TFunction<void ()> & InFunction)
```

AST · строки 79–89

```
81 Если (IsModifierIdle() && !IsModifierExecutionLocked())
83   Вызывает InFunction()
85 Иначе
87   Вызывает OnIdleFunctions.Add(InFunction)
```

<a id="sym-827971"></a>

## UActorModifierCoreStack::IsModifierStackInitialized

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 91 · function

```
bool UActorModifierCoreStack::IsModifierStackInitialized() const
```

AST · строки 91–101

```
93 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
95   Если (Modifier && !Modifier->IsModifierInitialized())
97     Возвращает false
100 Возвращает true
```

<a id="sym-827972"></a>

## UActorModifierCoreStack::SetModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 103 · function

```
void UActorModifierCoreStack::SetModifierProfiling(bool bInProfiling)
```

AST · строки 103–112

```
105 Записывает в bModifierProfiling значение bInProfiling
107 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Profiling %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , bInProfiling ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-827973"></a>

## UActorModifierCoreStack::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 114 · function

```
void UActorModifierCoreStack::PostLoad()
```

AST · строки 114–123

```
117 Вызывает Modifiers.SetNum(Algo::RemoveIf(Modifiers, [](const UActorModifierCoreBase* InModifier) { return !InModifier; }))
122 Вызывает Super::PostLoad()
```

<a id="sym-827974"></a>

## UActorModifierCoreStack::PostLoad::__anon6d2d6f260102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 118 · function

```
UActorModifierCoreStack::PostLoad::__anon6d2d6f260102(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — []
119 Возвращает !InModifier
```

<a id="sym-827975"></a>

## UActorModifierCoreStack::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 126 · function

```
void UActorModifierCoreStack::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 126–134

```
128 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
130 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierStackFrozen))
132   Вызывает OnModifierStackFrozenChanged()
```

<a id="sym-827976"></a>

## UActorModifierCoreStack::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 137 · function

```
void UActorModifierCoreStack::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 137–174

```
139 Вызывает Super::OnModifierAdded(InReason)
141 Если (UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
144   Если (IsRootStack())
147     Если (ModifierSubsystem->RegisterActorModifierStack(this))
150       Если (AActor* Actor = GetModifiedActor())
152         Если (USceneComponent* RootComponent = ModifiedActor->GetRootComponent())
154           Если (!RootComponent->TransformUpdated.IsBoundToObject(this))
156             Вызывает RootComponent->TransformUpdated.AddUObject(this, &UActorModifierCoreStack::OnActorTransformUpdated)
163   Вызывает ModifierSubsystem->OnModifierReplaced().AddUObject(this, &UActorModifierCoreStack::OnBlueprintModifierReplaced)
167 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
169   Если (Modifier)
171     Вызывает Modifier->InitializeModifier(InReason)
```

<a id="sym-827977"></a>

## UActorModifierCoreStack::ProcessFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 176 · function

```
bool UActorModifierCoreStack::ProcessFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 176–211

```
178 Если (!InSearchOptions.bSkipStack)
180   Если (!InFunction(this))
182     Возвращает false
186 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
188   Если (Modifier)
190     Если (Modifier->IsModifierStack() && !InSearchOptions.bRecurse)
192       Если (!InSearchOptions.bSkipStack)
194         Если (!InFunction(this))
196           Возвращает false
200     Иначе
202       Если (!Modifier->ProcessFunction(InFunction, InSearchOptions))
204         Возвращает false
210 Возвращает true
```

<a id="sym-827978"></a>

## UActorModifierCoreStack::ProcessSearchFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 213 · function

```
bool UActorModifierCoreStack::ProcessSearchFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 213–255

```
215 Объявляет — bool bResult = true;
217 Если (InSearchOptions.Position == EActorModifierCoreStackPosition::After)
219   Объявляет — bool bAfter = !InSearchOptions.PositionContext;
220   Записывает в bResult значение ProcessFunction([&InSearchOptions, &bAfter, &InFunction](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InSearchOptions.PositionContext) { bAfter = true; return true; } if (bAfter && !InFunction(InModifier)) { return false; } return true; }, InSearchOptions)
236 Иначе
236   Если (InSearchOptions.Position == EActorModifierCoreStackPosition::Before)
238     Записывает в bResult значение ProcessFunction([&InSearchOptions, &InFunction](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InSearchOptions.PositionContext) { return false; } if (!InFunction(InModifier)) { return false; } return true; }, InSearchOptions)
254 Возвращает bResult
```

<a id="sym-827979"></a>

## UActorModifierCoreStack::ProcessSearchFunction::__anon6d2d6f260202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 221 · function

```
bool UActorModifierCoreStack::ProcessSearchFunction::__anon6d2d6f260202(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 221–234

```
220 Захват лямбды — [&InSearchOptions, &bAfter, &InFunction]
222 Если (InModifier == InSearchOptions.PositionContext)
224   Записывает в bAfter значение true
225   Возвращает true
228 Если (bAfter && !InFunction(InModifier))
230   Возвращает false
233 Возвращает true
```

<a id="sym-827980"></a>

## UActorModifierCoreStack::ProcessSearchFunction::__anon6d2d6f260302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 239 · function

```
bool UActorModifierCoreStack::ProcessSearchFunction::__anon6d2d6f260302(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 239–251

```
238 Захват лямбды — [&InSearchOptions, &InFunction]
240 Если (InModifier == InSearchOptions.PositionContext)
242   Возвращает false
245 Если (!InFunction(InModifier))
247   Возвращает false
250 Возвращает true
```

<a id="sym-827981"></a>

## UActorModifierCoreStack::GetFirstModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 257 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::GetFirstModifier() const
```

AST · строки 257–264

```
259 Если (Modifiers.Num() >= 1)
261   Возвращает Modifiers[0]
263 Возвращает nullptr
```

<a id="sym-827982"></a>

## UActorModifierCoreStack::GetLastModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 266 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::GetLastModifier() const
```

AST · строки 266–273

```
268 Если (Modifiers.Num() >= 1)
270   Возвращает Modifiers.Last()
272 Возвращает nullptr
```

<a id="sym-827983"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 275 · function

```
bool UActorModifierCoreStack::ContainsModifier(const FName & InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 275–278

```
277 Возвращает FindModifier(InSearchName, InSearchOptions) != nullptr
```

<a id="sym-827984"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 280 · function

```
bool UActorModifierCoreStack::ContainsModifier(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 280–283

```
282 Возвращает FindModifier(InSearchClass, InSearchOptions) != nullptr
```

<a id="sym-827985"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 285 · function

```
bool UActorModifierCoreStack::ContainsModifier(const UActorModifierCoreBase * InSearchModifier,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 285–306

```
287 Если (!InSearchModifier)
289   Возвращает false
292 Объявляет — bool bFound = false;
293 Вызывает ProcessSearchFunction([InSearchModifier, &bFound](const UActorModifierCoreBase* InModifier)->bool { // false to stop processing if (InModifier && InModifier == InSearchModifier) { bFound = true; return false; } return true; }, InSearchOptions)
305 Возвращает bFound
```

<a id="sym-827986"></a>

## UActorModifierCoreStack::ContainsModifier::__anon6d2d6f260402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 294 · function

```
bool UActorModifierCoreStack::ContainsModifier::__anon6d2d6f260402(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 294–303

```
293 Захват лямбды — [InSearchModifier, &bFound]
296 Если (InModifier && InModifier == InSearchModifier)
298   Записывает в bFound значение true
299   Возвращает false
302 Возвращает true
```

<a id="sym-827987"></a>

## UActorModifierCoreStack::FindModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 308 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::FindModifier(FName InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 308–329

```
310 Объявляет — UActorModifierCoreBase* FoundModifier = nullptr;
312 Если (InSearchName.IsNone())
314   Возвращает FoundModifier
317 Вызывает ProcessSearchFunction([InSearchName, &FoundModifier](const UActorModifierCoreBase* InModifier)->bool { if (InModifier && InModifier->GetModifierName() == InSearchName) { FoundModifier = const_cast<UActorModifierCoreBase*>(InModifier); return false; } return true; }, InSearchOptions)
328 Возвращает FoundModifier
```

<a id="sym-827988"></a>

## UActorModifierCoreStack::FindModifier::__anon6d2d6f260502

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 318 · function

```
bool UActorModifierCoreStack::FindModifier::__anon6d2d6f260502(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 318–326

```
317 Захват лямбды — [InSearchName, &FoundModifier]
319 Если (InModifier && InModifier->GetModifierName() == InSearchName)
321   Записывает в FoundModifier значение const_cast<UActorModifierCoreBase*>(InModifier)
322   Возвращает false
325 Возвращает true
```

<a id="sym-827989"></a>

## UActorModifierCoreStack::FindModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 331 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::FindModifier(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 331–352

```
333 Объявляет — UActorModifierCoreBase* FoundModifier = nullptr;
335 Если (!InSearchClass || !InSearchClass->IsChildOf<UActorModifierCoreBase>())
337   Возвращает FoundModifier
340 Вызывает ProcessSearchFunction([InSearchClass, &FoundModifier](const UActorModifierCoreBase* InModifier)->bool { if (InModifier && InModifier->IsA(InSearchClass)) { FoundModifier = const_cast<UActorModifierCoreBase*>(InModifier); return false; } return true; }, InSearchOptions)
351 Возвращает FoundModifier
```

<a id="sym-827990"></a>

## UActorModifierCoreStack::FindModifier::__anon6d2d6f260602

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 341 · function

```
bool UActorModifierCoreStack::FindModifier::__anon6d2d6f260602(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 341–349

```
340 Захват лямбды — [InSearchClass, &FoundModifier]
342 Если (InModifier && InModifier->IsA(InSearchClass))
344   Записывает в FoundModifier значение const_cast<UActorModifierCoreBase*>(InModifier)
345   Возвращает false
348 Возвращает true
```

<a id="sym-827991"></a>

## UActorModifierCoreStack::FindModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 354 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreStack::FindModifiers(FName InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 354–374

```
356 Объявляет — TArray<UActorModifierCoreBase*> FoundModifiers;
358 Если (InSearchName.IsNone())
360   Возвращает FoundModifiers
363 Вызывает ProcessSearchFunction([InSearchName, &FoundModifiers](const UActorModifierCoreBase* InModifier)->bool { if (InModifier && InModifier->GetModifierName() == InSearchName) { FoundModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier)); } return true; }, InSearchOptions)
373 Возвращает FoundModifiers
```

<a id="sym-827992"></a>

## UActorModifierCoreStack::FindModifiers::__anon6d2d6f260702

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 364 · function

```
bool UActorModifierCoreStack::FindModifiers::__anon6d2d6f260702(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 364–371

```
363 Захват лямбды — [InSearchName, &FoundModifiers]
365 Если (InModifier && InModifier->GetModifierName() == InSearchName)
367   Вызывает FoundModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier))
370 Возвращает true
```

<a id="sym-827993"></a>

## UActorModifierCoreStack::FindModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 376 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreStack::FindModifiers(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

AST · строки 376–396

```
378 Объявляет — TArray<UActorModifierCoreBase*> FoundModifiers;
380 Если (!InSearchClass || !InSearchClass->IsChildOf<UActorModifierCoreBase>())
382   Возвращает FoundModifiers
385 Вызывает ProcessSearchFunction([InSearchClass, &FoundModifiers](const UActorModifierCoreBase* InModifier)->bool { if (InModifier && InModifier->IsA(InSearchClass)) { FoundModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier)); } return true; }, InSearchOptions)
395 Возвращает FoundModifiers
```

<a id="sym-827994"></a>

## UActorModifierCoreStack::FindModifiers::__anon6d2d6f260802

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 386 · function

```
bool UActorModifierCoreStack::FindModifiers::__anon6d2d6f260802(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 386–393

```
385 Захват лямбды — [InSearchClass, &FoundModifiers]
387 Если (InModifier && InModifier->IsA(InSearchClass))
389   Вызывает FoundModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier))
392 Возвращает true
```

<a id="sym-827995"></a>

## UActorModifierCoreStack::IsRootStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 398 · function

```
bool UActorModifierCoreStack::IsRootStack() const
```

AST · строки 398–401

```
400 Возвращает !GetModifierStack()
```

<a id="sym-827996"></a>

## UActorModifierCoreStack::ContainsModifierBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 403 · function

```
bool UActorModifierCoreStack::ContainsModifierBefore(const FName & InSearchName,const UActorModifierCoreBase * InBeforeModifier) const
```

AST · строки 403–428

```
405 Если (!IsValid(InBeforeModifier))
407   Возвращает ContainsModifier(InSearchName)
410 Объявляет — bool bFound = false;
411 Вызывает ProcessFunction([InSearchName, InBeforeModifier, &bFound](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InBeforeModifier) { return false; } if (InModifier && InModifier->GetModifierName() == InSearchName) { bFound = true; return false; } return true; })
427 Возвращает bFound
```

<a id="sym-827997"></a>

## UActorModifierCoreStack::ContainsModifierBefore::__anon6d2d6f260902

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 412 · function

```
bool UActorModifierCoreStack::ContainsModifierBefore::__anon6d2d6f260902(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 412–425

```
411 Захват лямбды — [InSearchName, InBeforeModifier, &bFound]
413 Если (InModifier == InBeforeModifier)
415   Возвращает false
418 Если (InModifier && InModifier->GetModifierName() == InSearchName)
420   Записывает в bFound значение true
421   Возвращает false
424 Возвращает true
```

<a id="sym-827998"></a>

## UActorModifierCoreStack::ContainsModifierBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 430 · function

```
bool UActorModifierCoreStack::ContainsModifierBefore(const UActorModifierCoreBase * InSearchModifier,const UActorModifierCoreBase * InBeforeModifier) const
```

AST · строки 430–455

```
432 Если (!IsValid(InBeforeModifier))
434   Возвращает ContainsModifier(InSearchModifier)
437 Объявляет — bool bFound = false;
438 Вызывает ProcessFunction([InSearchModifier, InBeforeModifier, &bFound](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InBeforeModifier) { return false; } if (InModifier && InModifier == InSearchModifier) { bFound = true; return false; } return true; })
454 Возвращает bFound
```

<a id="sym-827999"></a>

## UActorModifierCoreStack::ContainsModifierBefore::__anon6d2d6f260a02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 439 · function

```
bool UActorModifierCoreStack::ContainsModifierBefore::__anon6d2d6f260a02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 439–452

```
438 Захват лямбды — [InSearchModifier, InBeforeModifier, &bFound]
440 Если (InModifier == InBeforeModifier)
442   Возвращает false
445 Если (InModifier && InModifier == InSearchModifier)
447   Записывает в bFound значение true
448   Возвращает false
451 Возвращает true
```

<a id="sym-828000"></a>

## UActorModifierCoreStack::ContainsModifierAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 457 · function

```
bool UActorModifierCoreStack::ContainsModifierAfter(const FName & InSearchName,const UActorModifierCoreBase * InAfterModifier) const
```

AST · строки 457–484

```
459 Если (!IsValid(InAfterModifier))
461   Возвращает ContainsModifier(InSearchName)
464 Объявляет — bool bFound = false;
465 Объявляет — bool bAfter = false;
466 Вызывает ProcessFunction([InSearchName, InAfterModifier, &bFound, &bAfter](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InAfterModifier) { bAfter = true; return true; } if (bAfter && InModifier && InModifier->GetModifierName() == InSearchName) { bFound = true; return false; } return true; })
483 Возвращает bFound
```

