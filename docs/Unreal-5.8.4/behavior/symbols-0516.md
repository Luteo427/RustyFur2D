# Записи 515001–516000

[По модулям](README.md) · [Предыдущий том](symbols-0515.md) · [Следующий том](symbols-0517.md)

<a id="sym-515001"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::~FMovieGraphImagePassBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 76 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::~FMovieGraphImagePassBase()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515002"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 78 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0515.md#sym-514654)

<a id="sym-515003"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 79 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Teardown()
```

[Разбор связанной реализации](symbols-0515.md#sym-514655)

<a id="sym-515004"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 81 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-515005"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 82 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-515006"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::UpdateRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 83 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514656)

<a id="sym-515007"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 84 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514657)

<a id="sym-515008"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetBranchName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 85 · function

```
FName UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetBranchName() const
```

AST · строки 85–85

```
85 Возвращает NAME_None
```

<a id="sym-515009"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 86 · function

```
FString UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetCameraName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FString()
```

<a id="sym-515010"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 87 · function

```
TWeakObjectPtr<UMovieGraphDefaultRenderer> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderer() const
```

AST · строки 87–87

```
87 Возвращает WeakGraphRenderer
```

<a id="sym-515011"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetPreviewBannerMessages

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 93 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetPreviewBannerMessages(TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-515012"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 96 · function

```
TSharedPtr<const FMovieGraphRenderCameraSource> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraSource() const
```

AST · строки 96–96

```
96 Возвращает RenderCameraSource
```

<a id="sym-515013"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 97 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraSource()
```

AST · строки 97–97

```
97 Возвращает RenderCameraSource
```

<a id="sym-515014"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 105 · function

```
int32 UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraIndex() const
```

AST · строки 105–105

```
105 Возвращает INDEX_NONE
```

<a id="sym-515015"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 108 · prototype

```
UE_API UE::MovieGraph::DefaultRenderer::FCameraInfo UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraInfo() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514658)

Комментарий исходника

```
Returns the camera info for the given camera index, forwarding this pass's camera source to the renderer.
```

<a id="sym-515016"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 111 · prototype

```
UE_API float UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraOverscan() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514659)

Комментарий исходника

```
Returns the overscan fraction for the given camera index, forwarding this pass's camera source to the renderer.
```

<a id="sym-515017"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculateProjectionMatrix

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 114 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculateProjectionMatrix(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,FSceneViewProjectionData & InOutProjectionData,const FIntPoint InBackbufferResolution,const FIntPoint InAccumulatorResolution) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514669)

Комментарий исходника

```
Utility function for calculating a Projection Matrix (Orthographic or Perspective), and modify it based on the overscan percentage, aspect ratio, etc.
```

<a id="sym-515018"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ModifyProjectionMatrixForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 117 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514671)

Комментарий исходника

```
Utility function for modifying the projection matrix to match the given tiling parameters.
```

<a id="sym-515019"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculatePrinciplePointOffsetForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 120 · prototype

```
UE_API FVector4f UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculatePrinciplePointOffsetForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514670)

Комментарий исходника

```
Utility function for calculating the PrinciplePointOffset with the given tiling parameters. Used to make some effects (like vignette) work with tiling.
```

<a id="sym-515020"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 123 · prototype

```
UE_API FSceneViewInitOptions UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateInterface * InViewStateInterface) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514661)

Комментарий исходника

```
Utility function for creating FSceneViewInitOptions based on the specified camera info.
```

<a id="sym-515021"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ReapplyOverscanPreservingEngineScaling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 134 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ReapplyOverscanPreservingEngineScaling(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,float InOverscanMagnitude,const FIntPoint & InAccumulatorResolution,const FIntPoint & InOutputResolution)
```

[Разбор связанной реализации](symbols-0515.md#sym-514662)

Комментарий исходника

```
Reapplies an overscan magnitude to ViewInfo and enables engine-side view-rect scaling so the renderer
supersamples for quality preservation. 

Note: The camera's bScaleResolutionWithOverscan is intentionally ignored to preserve offline render quality.

Render passes should call this instead of ClearOverscan + ApplyOverscan directly because the raw
pattern silently drops OverscanResolutionFraction.
```

<a id="sym-515022"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 141 · prototype

```
UE_API FSceneViewInitOptions UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateReference & InViewStateRef) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514660)

<a id="sym-515023"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 144 · prototype

```
UE_API FSceneView * UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneView(const FSceneViewInitOptions & InInitOptions,TSharedRef<FSceneViewFamilyContext> InViewFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514663)

Комментарий исходника

```
Utility function for creating a FSceneView for the given InitOptions, Family, and Camera.
```

<a id="sym-515024"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderTargetInitParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 147 · prototype

```
UE_API DefaultRenderer::FRenderTargetInitParams UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderTargetInitParams(const FMovieGraphTimeStepData & InTimeData,const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-0515.md#sym-514664)

Комментарий исходника

```
Gets the render target init params that will be used when creating the render target.
```

<a id="sym-515025"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyCameraManagerPostProcessBlends

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 149 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyCameraManagerPostProcessBlends(FSceneView * InView,const FMinimalViewInfo & InViewInfo,bool bApplyCameraManagerPostProcessBlends) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514665)

<a id="sym-515026"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 150 · prototype

```
UE_API TSharedRef<FSceneViewFamilyContext> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneViewFamily(const FViewFamilyInitData & InInitData) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514666)

<a id="sym-515027"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 151 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514668)

<a id="sym-515028"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 152 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToViewFamily(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514667)

<a id="sym-515029"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 153 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514672)

<a id="sym-515030"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 154 · prototype

```
UE_API TFunction<void (TUniquePtr<FImagePixelData> &&)> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint(const FMovieGraphSampleState & InSampleState,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514676)

<a id="sym-515031"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 155 · function

```
bool UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-515032"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 156 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-515033"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 158 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 158–158

```
158 Возвращает nullptr
```

<a id="sym-515034"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetOrCreateAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 161 · prototype

```
UE_API TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetOrCreateAccumulator(TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const FMovieGraphSampleState & InSampleState) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514679)

Комментарий исходника

```
Gets an accumulator that's in use for the provided sample state (or creates a new one), and returns the accumulator args that are in use.
```

<a id="sym-515035"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetAccumulateSampleFunction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 164 · prototype

```
UE_API FAccumulatorSampleFunc UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetAccumulateSampleFunction() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514680)

Комментарий исходника

```
Gets the function that the accumulator will use to perform accumulation.
```

<a id="sym-515036"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphPathTracerPass.h, строка 12 · prototype

```
UE_API UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514682)

<a id="sym-515037"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphPathTracerPass.h, строка 13 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514685)

<a id="sym-515038"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphPathTracerPass.h, строка 14 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514686)

<a id="sym-515039"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphPathTracerPass.h, строка 15 · prototype

```
UE_API bool UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514684)

<a id="sym-515040"></a>

## UMovieGraphImageSequenceOutputNode::UMovieGraphImageSequenceOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 30 · prototype

```
UE_API UMovieGraphImageSequenceOutputNode::UMovieGraphImageSequenceOutputNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514688)

<a id="sym-515041"></a>

## UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 33 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

[Разбор связанной реализации](symbols-0515.md#sym-514693)

Комментарий исходника

```
UMovieGraphFileOutputNode Interface
```

<a id="sym-515042"></a>

## UMovieGraphImageSequenceOutputNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 34 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0515.md#sym-514689)

<a id="sym-515043"></a>

## UMovieGraphImageSequenceOutputNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 35 · prototype

```
UE_API bool UMovieGraphImageSequenceOutputNode::IsFinishedWritingToDiskImpl() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514690)

<a id="sym-515044"></a>

## UMovieGraphImageSequenceOutputNode::CreateFileName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 66 · prototype

```
UE_API FString UMovieGraphImageSequenceOutputNode::CreateFileName(UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const UMovieGraphImageSequenceOutputNode * InParentNode,const UMovieGraphPipeline * InPipeline,const TPair<FMovieGraphRenderDataIdentifier,TUniquePtr<FImagePixelData>> & InRenderData,const EImageFormat InImageFormat,FMovieGraphResolveArgs & OutMergedFormatArgs,FString & OutFrameTemplatedFileName) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514691)

Комментарий исходника

```
Convenience function to create the output file name.
```

<a id="sym-515045"></a>

## UMovieGraphImageSequenceOutputNode::GetFrameTemplatedFileName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 76 · prototype

```
UE_API FString UMovieGraphImageSequenceOutputNode::GetFrameTemplatedFileName(const FMovieGraphFilenameResolveParams & InParams,const FString & InFileNameFormatString,FMovieGraphResolveArgs & OutMergedFormatArgs) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514692)

Комментарий исходника

```
Gets a "frame-number templated" filename (eg, Seq.Shot.{frame_placeholder}.exr) where '{frame_placeholder}' is used in place of the frame number.
```

<a id="sym-515046"></a>

## UMovieGraphImageSequenceOutputNode_EXR::UMovieGraphImageSequenceOutputNode_EXR

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 104 · function

```
UMovieGraphImageSequenceOutputNode_EXR::UMovieGraphImageSequenceOutputNode_EXR()
```

AST · строки 104–110

```
106 Записывает в OutputFormat значение EImageFormat::EXR
107 Записывает в bQuantizeTo8Bit значение false
108 Записывает в Compression значение EEXRCompressionFormat::PIZ
109 Записывает в LosslessCompression значение EEXRCompressionFormat::PIZ
```

<a id="sym-515047"></a>

## UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 113 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

[Разбор связанной реализации](symbols-0515.md#sym-514699)

<a id="sym-515048"></a>

## UMovieGraphImageSequenceOutputNode_EXR::ShouldCropOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 116 · function

```
bool UMovieGraphImageSequenceOutputNode_EXR::ShouldCropOverscanImpl() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-515049"></a>

## UMovieGraphImageSequenceOutputNode_EXR::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 119 · function

```
FText UMovieGraphImageSequenceOutputNode_EXR::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 119–123

```
121 Объявляет — static const FText EXRSequenceNodeName = NSLOCTEXT("MovieGraph", "NodeName_EXRSequence", ".exr Sequence (Single-Layer)");
122 Возвращает EXRSequenceNodeName
```

<a id="sym-515050"></a>

## UMovieGraphImageSequenceOutputNode_EXR::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 125 · function

```
FText UMovieGraphImageSequenceOutputNode_EXR::GetKeywords() const
```

AST · строки 125–129

```
127 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraph", "ImageSequenceOutputNode_EXR_Keywords", "exr image single layer");
128 Возвращает Keywords
```

<a id="sym-515051"></a>

## UMovieGraphImageSequenceOutputNode_EXR::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 131 · function

```
FLinearColor UMovieGraphImageSequenceOutputNode_EXR::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-515052"></a>

## UMovieGraphImageSequenceOutputNode_EXR::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 136 · function

```
FSlateIcon UMovieGraphImageSequenceOutputNode_EXR::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 136–142

```
138 Объявляет — static const FSlateIcon ImageSequenceIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderSequenceOutput");
140 Записывает в OutColor значение FLinearColor::White
141 Возвращает ImageSequenceIcon
```

<a id="sym-515053"></a>

## UMovieGraphImageSequenceOutputNode_EXR::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 146 · prototype

```
void UMovieGraphImageSequenceOutputNode_EXR::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514701)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector interface
```

<a id="sym-515054"></a>

## UMovieGraphImageSequenceOutputNode_EXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 150 · prototype

```
void UMovieGraphImageSequenceOutputNode_EXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514702)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-515055"></a>

## UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 220 · prototype

```
UE_API TUniquePtr<FEXRImageWriteTask> UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask(FString InFileName,EEXRCompressionFormat InCompression,bool bMultiPart=false,int32 InCompressionLevel=45) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514695)

Комментарий исходника

```
Convenience function to create a new EXR image write task, given a file name and compression format.
```

<a id="sym-515056"></a>

## UMovieGraphImageSequenceOutputNode_EXR::PrepareTaskGlobalMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 228 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode_EXR::PrepareTaskGlobalMetadata(FEXRImageWriteTask & InOutImageTask,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,TMap<FString,FString> & InMetadata) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514697)

Комментарий исходника

```
Convenience function to prepare the image write task's global file metadata.
```

<a id="sym-515057"></a>

## UMovieGraphImageSequenceOutputNode_EXR::UpdateTaskPerLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 235 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode_EXR::UpdateTaskPerLayer(FEXRImageWriteTask & InOutImageTask,const UMovieGraphImageSequenceOutputNode * InParentNode,TUniquePtr<FImagePixelData> InImageData,int32 InLayerIndex,const FString & InLayerName={},const TMap<FString,FString> & InResolvedOCIOContext={} ) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514698)

Комментарий исходника

```
Convenience function to update the image write task for layer data.
```

<a id="sym-515058"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UMovieGraphImageSequenceOutputNode_MultiLayerEXR

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 257 · function

```
UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UMovieGraphImageSequenceOutputNode_MultiLayerEXR()
```

AST · строки 257–262

```
258 Инициализирует — : UMovieGraphImageSequenceOutputNode_EXR()
261 Записывает в FileNameFormat значение TEXT("{sequence_name}.{frame_number}")
```

<a id="sym-515059"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 264 · function

```
EMovieGraphBranchRestriction UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetBranchRestriction() const
```

AST · строки 264–267

```
266 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-515060"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 270 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

[Разбор связанной реализации](symbols-0515.md#sym-514703)

<a id="sym-515061"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ShouldCropOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 273 · function

```
bool UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ShouldCropOverscanImpl() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-515062"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 276 · function

```
FText UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 276–280

```
278 Объявляет — static const FText EXRSequenceNodeName = NSLOCTEXT("MovieGraph", "NodeName_EXRSequenceMultilayer", ".exr Sequence (Multilayer)");
279 Возвращает EXRSequenceNodeName
```

<a id="sym-515063"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 282 · function

```
FText UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraph", "BasicConfigShortName_EXR", "EXR". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает NSLOCTEXT("MovieGraph", "BasicConfigShortName_EXR", "EXR")
```

<a id="sym-515064"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 287 · function

```
FText UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetKeywords() const
```

AST · строки 287–291

```
289 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraph", "ImageSequenceOutputNode_EXRMultilayer_Keywords", ".exr image multi layer (Multilayer)");
290 Возвращает Keywords
```

<a id="sym-515065"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 293 · function

```
FLinearColor UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-515066"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 298 · function

```
FSlateIcon UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 298–304

```
300 Объявляет — static const FSlateIcon ImageSequenceIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderSequenceOutput");
302 Записывает в OutColor значение FLinearColor::White
303 Возвращает ImageSequenceIcon
```

<a id="sym-515067"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 306 · function

```
FText UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "FileOutputGraphNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает NSLOCTEXT("MovieGraphNodes", "FileOutputGraphNode_Category", "Output Type")
```

<a id="sym-515068"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 313 · prototype

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514707)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector interface
```

<a id="sym-515069"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 317 · prototype

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514708)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-515070"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 336 · prototype

```
UE_API void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings(const UMovieGraphImageSequenceOutputNode_MultiLayerEXR * InParentNode,UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,TMap<FString,FEXROutputConfigForFilename> & OutFilenameToOutputConfigs) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514709)

Комментарий исходника

```
Generates an output config for each filename, which consists of a list of render IDs, the resolve args that were created
when resolving the filename, the frame-templated filenames (ie, filenames that have placeholders in the place of frame numbers),
and the maximum resolution of all the layers written to the file, which will be used to pad out lower resolution layers so that
they can all be in the same EXR file (when multi-part is not used).
```

<a id="sym-515071"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ResolveOutputFilename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 345 · prototype

```
UE_API FString UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ResolveOutputFilename(const UMovieGraphImageSequenceOutputNode_MultiLayerEXR * InParentNode,const UMovieGraphPipeline * InPipeline,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,FMovieGraphResolveArgs & OutResolveArgs,FString & OutFrameTemplatedFilename) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514711)

Комментарий исходника

```
Generates the filename that the EXR will be written to, as well as the resulting resolve args via OutResolveArgs.
Use GetFilenameToRenderIDMappings() to guarantee that the filename respects EXR limitations.
```

<a id="sym-515072"></a>

## UMovieGraphImageSequenceOutputNode_BMP::UMovieGraphImageSequenceOutputNode_BMP

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 385 · function

```
UMovieGraphImageSequenceOutputNode_BMP::UMovieGraphImageSequenceOutputNode_BMP()
```

AST · строки 385–389

```
387 Записывает в OutputFormat значение EImageFormat::BMP
388 Записывает в bQuantizeTo8Bit значение true
```

<a id="sym-515073"></a>

## UMovieGraphImageSequenceOutputNode_BMP::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 392 · function

```
FText UMovieGraphImageSequenceOutputNode_BMP::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 392–399

```
394 Если (bGetDescriptive)
396   Возвращает NSLOCTEXT("MovieGraph", "ImgSequenceBMPSetting_NodeTitleFull", ".bmp Sequence\n[8bit]")
398 Возвращает NSLOCTEXT("MovieGraph", "ImgSequenceBMPSetting_NodeTitleShort", ".bmp Sequence")
```

<a id="sym-515074"></a>

## UMovieGraphImageSequenceOutputNode_BMP::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 401 · function

```
FText UMovieGraphImageSequenceOutputNode_BMP::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraph", "BasicConfigShortName_BMP", "BMP". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает NSLOCTEXT("MovieGraph", "BasicConfigShortName_BMP", "BMP")
```

<a id="sym-515075"></a>

## UMovieGraphImageSequenceOutputNode_BMP::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 406 · function

```
FText UMovieGraphImageSequenceOutputNode_BMP::GetKeywords() const
```

AST · строки 406–410

```
408 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraph", "ImageSequenceOutputNode_BMP_Keywords", "bmp image");
409 Возвращает Keywords
```

<a id="sym-515076"></a>

## UMovieGraphImageSequenceOutputNode_BMP::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 412 · function

```
FLinearColor UMovieGraphImageSequenceOutputNode_BMP::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-515077"></a>

## UMovieGraphImageSequenceOutputNode_BMP::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 417 · function

```
FSlateIcon UMovieGraphImageSequenceOutputNode_BMP::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 417–423

```
419 Объявляет — static const FSlateIcon ImageSequenceIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderSequenceOutput");
421 Записывает в OutColor значение FLinearColor::White
422 Возвращает ImageSequenceIcon
```

<a id="sym-515078"></a>

## UMovieGraphImageSequenceOutputNode_BMP::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 427 · prototype

```
void UMovieGraphImageSequenceOutputNode_BMP::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514712)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector interface
```

<a id="sym-515079"></a>

## UMovieGraphImageSequenceOutputNode_BMP::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 431 · prototype

```
void UMovieGraphImageSequenceOutputNode_BMP::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514713)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-515080"></a>

## UMovieGraphImageSequenceOutputNode_JPG::UMovieGraphImageSequenceOutputNode_JPG

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 476 · function

```
UMovieGraphImageSequenceOutputNode_JPG::UMovieGraphImageSequenceOutputNode_JPG()
```

AST · строки 476–480

```
478 Записывает в OutputFormat значение EImageFormat::JPEG
479 Записывает в bQuantizeTo8Bit значение true
```

<a id="sym-515081"></a>

## UMovieGraphImageSequenceOutputNode_JPG::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 483 · function

```
FText UMovieGraphImageSequenceOutputNode_JPG::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 483–490

```
485 Если (bGetDescriptive)
487   Возвращает NSLOCTEXT("MovieGraph", "ImgSequenceJPGSetting_NodeTitleFull", ".jpg Sequence\n[8bit]")
489 Возвращает NSLOCTEXT("MovieGraph", "ImgSequenceJPGSetting_NodeTitleShort", ".jpg Sequence")
```

<a id="sym-515082"></a>

## UMovieGraphImageSequenceOutputNode_JPG::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 492 · function

```
FText UMovieGraphImageSequenceOutputNode_JPG::GetKeywords() const
```

AST · строки 492–496

```
494 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraph", "ImageSequenceOutputNode_JPG_Keywords", "jpg jpeg image");
495 Возвращает Keywords
```

<a id="sym-515083"></a>

## UMovieGraphImageSequenceOutputNode_JPG::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 498 · function

```
FText UMovieGraphImageSequenceOutputNode_JPG::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraph", "BasicConfigShortName_JPG", "JPG". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает NSLOCTEXT("MovieGraph", "BasicConfigShortName_JPG", "JPG")
```

<a id="sym-515084"></a>

## UMovieGraphImageSequenceOutputNode_JPG::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 503 · function

```
FLinearColor UMovieGraphImageSequenceOutputNode_JPG::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-515085"></a>

## UMovieGraphImageSequenceOutputNode_JPG::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 508 · function

```
FSlateIcon UMovieGraphImageSequenceOutputNode_JPG::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 508–514

```
510 Объявляет — static const FSlateIcon ImageSequenceIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderSequenceOutput");
512 Записывает в OutColor значение FLinearColor::White
513 Возвращает ImageSequenceIcon
```

<a id="sym-515086"></a>

## UMovieGraphImageSequenceOutputNode_JPG::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 518 · prototype

```
void UMovieGraphImageSequenceOutputNode_JPG::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514714)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector interface
```

<a id="sym-515087"></a>

## UMovieGraphImageSequenceOutputNode_JPG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 522 · prototype

```
void UMovieGraphImageSequenceOutputNode_JPG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514715)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-515088"></a>

## UMovieGraphImageSequenceOutputNode_PNG::UMovieGraphImageSequenceOutputNode_PNG

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 566 · function

```
UMovieGraphImageSequenceOutputNode_PNG::UMovieGraphImageSequenceOutputNode_PNG()
```

AST · строки 566–572

```
568 Записывает в OutputFormat значение EImageFormat::PNG
571 Записывает в bQuantizeTo8Bit значение true
```

<a id="sym-515089"></a>

## UMovieGraphImageSequenceOutputNode_PNG::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 575 · function

```
FText UMovieGraphImageSequenceOutputNode_PNG::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 575–582

```
577 Если (bGetDescriptive)
579   Возвращает NSLOCTEXT("MovieGraph", "ImgSequencePNGSetting_NodeTitleFull", ".png Sequence\n[8bit]")
581 Возвращает NSLOCTEXT("MovieGraph", "ImgSequencePNGSetting_NodeTitleShort", ".png Sequence")
```

<a id="sym-515090"></a>

## UMovieGraphImageSequenceOutputNode_PNG::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 584 · function

```
FText UMovieGraphImageSequenceOutputNode_PNG::GetKeywords() const
```

AST · строки 584–588

```
586 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraph", "ImageSequenceOutputNode_PNG_Keywords", "png image");
587 Возвращает Keywords
```

<a id="sym-515091"></a>

## UMovieGraphImageSequenceOutputNode_PNG::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 590 · function

```
FText UMovieGraphImageSequenceOutputNode_PNG::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraph", "BasicConfigShortName_PNG", "PNG". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает NSLOCTEXT("MovieGraph", "BasicConfigShortName_PNG", "PNG")
```

<a id="sym-515092"></a>

## UMovieGraphImageSequenceOutputNode_PNG::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 595 · function

```
FLinearColor UMovieGraphImageSequenceOutputNode_PNG::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-515093"></a>

## UMovieGraphImageSequenceOutputNode_PNG::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 600 · function

```
FSlateIcon UMovieGraphImageSequenceOutputNode_PNG::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 600–606

```
602 Объявляет — static const FSlateIcon ImageSequenceIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderSequenceOutput");
604 Записывает в OutColor значение FLinearColor::White
605 Возвращает ImageSequenceIcon
```

<a id="sym-515094"></a>

## UMovieGraphImageSequenceOutputNode_PNG::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 610 · prototype

```
void UMovieGraphImageSequenceOutputNode_PNG::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514716)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector interface
```

<a id="sym-515095"></a>

## UMovieGraphImageSequenceOutputNode_PNG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MovieGraphImageSequenceOutputNode.h, строка 614 · prototype

```
void UMovieGraphImageSequenceOutputNode_PNG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514717)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-515096"></a>

## UMoviePipelineDeferredPassBase::UMoviePipelineDeferredPassBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 61 · prototype

```
UE_API UMoviePipelineDeferredPassBase::UMoviePipelineDeferredPassBase()
```

[Разбор связанной реализации](symbols-0515.md#sym-514718)

<a id="sym-515097"></a>

## UMoviePipelineDeferredPassBase::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 64 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::PostLoad()
```

[Разбор связанной реализации](symbols-0515.md#sym-514719)

Комментарий исходника

```
UObject Interface
```

<a id="sym-515098"></a>

## UMoviePipelineDeferredPassBase::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 69 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0515.md#sym-514729)

Комментарий исходника

```
UMoviePipelineRenderPass API
```

<a id="sym-515099"></a>

## UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 70 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0515.md#sym-514736)

<a id="sym-515100"></a>

## UMoviePipelineDeferredPassBase::OnTileStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 71 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::OnTileStartImpl(FIntPoint TileIndexes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514740)

<a id="sym-515101"></a>

## UMoviePipelineDeferredPassBase::OnTileEndImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 72 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::OnTileEndImpl(FIntPoint TileIndexes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514741)

<a id="sym-515102"></a>

## UMoviePipelineDeferredPassBase::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 73 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::TeardownImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514730)

<a id="sym-515103"></a>

## UMoviePipelineDeferredPassBase::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 75 · function

```
FText UMoviePipelineDeferredPassBase::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_Lit", "Deferred Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_Lit", "Deferred Rendering")
```

<a id="sym-515104"></a>

## UMoviePipelineDeferredPassBase::MoviePipelineRenderShowFlagOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 77 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::MoviePipelineRenderShowFlagOverride(FEngineShowFlags & OutShowFlag)
```

[Разбор связанной реализации](symbols-0515.md#sym-514728)

<a id="sym-515105"></a>

## UMoviePipelineDeferredPassBase::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 78 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0515.md#sym-514734)

<a id="sym-515106"></a>

## UMoviePipelineDeferredPassBase::IsAntiAliasingSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 79 · function

```
bool UMoviePipelineDeferredPassBase::IsAntiAliasingSupported() const
```

Возвращает результат применения оператора ! к bDisableMultisampleEffects.

AST · строки 79–79

```
79 Возвращает !bDisableMultisampleEffects
```

<a id="sym-515107"></a>

## UMoviePipelineDeferredPassBase::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 80 · function

```
int32 UMoviePipelineDeferredPassBase::GetOutputFileSortingOrder() const
```

AST · строки 80–80

```
80 Возвращает 0
```

<a id="sym-515108"></a>

## UMoviePipelineDeferredPassBase::GetSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 81 · prototype

```
UE_API FSceneViewStateInterface * UMoviePipelineDeferredPassBase::GetSceneViewStateInterface(IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514732)

<a id="sym-515109"></a>

## UMoviePipelineDeferredPassBase::GetExposureSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 82 · prototype

```
UE_API FSceneViewStateInterface * UMoviePipelineDeferredPassBase::GetExposureSceneViewStateInterface(IViewCalcPayload * OptPayload=nullptr,int32 CubeFaceIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0515.md#sym-514733)

<a id="sym-515110"></a>

## UMoviePipelineDeferredPassBase::AddViewExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 83 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::AddViewExtensions(FSceneViewFamilyContext & InContext,FMoviePipelineRenderPassMetrics & InOutSampleState)
```

[Разбор связанной реализации](symbols-0515.md#sym-514735)

<a id="sym-515111"></a>

## UMoviePipelineDeferredPassBase::IsAutoExposureAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 84 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::IsAutoExposureAllowed(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514751)

<a id="sym-515112"></a>

## UMoviePipelineDeferredPassBase::BlendPostProcessSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 85 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514746)

<a id="sym-515113"></a>

## UMoviePipelineDeferredPassBase::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 86 · prototype

```
UE_API UE::MoviePipeline::FImagePassCameraViewData UMoviePipelineDeferredPassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514745)

<a id="sym-515114"></a>

## UMoviePipelineDeferredPassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 90 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514731)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-515115"></a>

## UMoviePipelineDeferredPassBase::MakeForwardingEndpoint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 93 · prototype

```
UE_API TFunction<void (TUniquePtr<FImagePixelData> &&)> UMoviePipelineDeferredPassBase::MakeForwardingEndpoint(const FMoviePipelinePassIdentifier InPassIdentifier,const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0515.md#sym-514742)

<a id="sym-515116"></a>

## UMoviePipelineDeferredPassBase::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 94 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState,const FMoviePipelinePassIdentifier InPassIdentifier,const int32 InSortingOrder,FCanvas & InCanvas)
```

[Разбор связанной реализации](symbols-0515.md#sym-514747)

<a id="sym-515117"></a>

## UMoviePipelineDeferredPassBase::GetNumCamerasToRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 96 · prototype

```
UE_API int32 UMoviePipelineDeferredPassBase::GetNumCamerasToRender() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514724)

<a id="sym-515118"></a>

## UMoviePipelineDeferredPassBase::GetCameraIndexForRenderPass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 97 · prototype

```
UE_API int32 UMoviePipelineDeferredPassBase::GetCameraIndexForRenderPass(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514725)

<a id="sym-515119"></a>

## UMoviePipelineDeferredPassBase::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 98 · prototype

```
UE_API FString UMoviePipelineDeferredPassBase::GetCameraName(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514726)

<a id="sym-515120"></a>

## UMoviePipelineDeferredPassBase::GetCameraNameOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 99 · prototype

```
UE_API FString UMoviePipelineDeferredPassBase::GetCameraNameOverride(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514727)

<a id="sym-515121"></a>

## UMoviePipelineDeferredPassBase::GetRenderPassMetricsForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 101 · prototype

```
UE_API FMoviePipelineRenderPassMetrics UMoviePipelineDeferredPassBase::GetRenderPassMetricsForCamera(const int32 InCameraIndex,const FMoviePipelineRenderPassMetrics & InSampleState) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514723)

<a id="sym-515122"></a>

## UMoviePipelineDeferredPassBase::GetEffectiveOutputResolutionForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 104 · prototype

```
UE_API FIntPoint UMoviePipelineDeferredPassBase::GetEffectiveOutputResolutionForCamera(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514720)

<a id="sym-515123"></a>

## UMoviePipelineDeferredPassBase::GetOverscannedResolutionForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 105 · prototype

```
UE_API FIntPoint UMoviePipelineDeferredPassBase::GetOverscannedResolutionForCamera(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514721)

<a id="sym-515124"></a>

## UMoviePipelineDeferredPassBase::GetManualExposureEnabledForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 106 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::GetManualExposureEnabledForCamera(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514722)

<a id="sym-515125"></a>

## UMoviePipelineDeferredPassBase::IsUsingDataLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 108 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::IsUsingDataLayers() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514760)

<a id="sym-515126"></a>

## UMoviePipelineDeferredPassBase::GetNumStencilLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 109 · prototype

```
UE_API int32 UMoviePipelineDeferredPassBase::GetNumStencilLayers() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514761)

<a id="sym-515127"></a>

## UMoviePipelineDeferredPassBase::GetStencilLayerNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 110 · prototype

```
UE_API TArray<FString> UMoviePipelineDeferredPassBase::GetStencilLayerNames() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514762)

<a id="sym-515128"></a>

## UMoviePipelineDeferredPassBase::IsActorInLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 111 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::IsActorInLayer(AActor * InActor,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514764)

<a id="sym-515129"></a>

## UMoviePipelineDeferredPassBase::IsActorInAnyStencilLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 112 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::IsActorInAnyStencilLayer(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514765)

<a id="sym-515130"></a>

## UMoviePipelineDeferredPassBase::GetValidDataLayerByIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 113 · prototype

```
UE_API FSoftObjectPath UMoviePipelineDeferredPassBase::GetValidDataLayerByIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514763)

<a id="sym-515131"></a>

## UMoviePipelineDeferredPassBase::CheckIfPathTracerIsSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 115 · prototype

```
UE_API bool UMoviePipelineDeferredPassBase::CheckIfPathTracerIsSupported() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514753)

<a id="sym-515132"></a>

## UMoviePipelineDeferredPassBase::PathTracerValidationImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 116 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::PathTracerValidationImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514754)

<a id="sym-515133"></a>

## UMoviePipelineDeferredPassBase::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 118 · prototype

```
UE_API void UMoviePipelineDeferredPassBase::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514766)

<a id="sym-515134"></a>

## UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 122 · prototype

```
UE_API FString UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial(const UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0515.md#sym-514768)

Комментарий исходника

```
Gets the name for a post-process material (either the custom-specified name, or the material name).
```

<a id="sym-515135"></a>

## UMoviePipelineDeferredPass_Unlit::UMoviePipelineDeferredPass_Unlit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 241 · function

```
UMoviePipelineDeferredPass_Unlit::UMoviePipelineDeferredPass_Unlit()
```

AST · строки 241–244

```
241 Инициализирует — : UMoviePipelineDeferredPassBase()
243 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("Unlit")
```

<a id="sym-515136"></a>

## UMoviePipelineDeferredPass_Unlit::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 246 · function

```
FText UMoviePipelineDeferredPass_Unlit::GetDisplayText() const
```

AST · строки 246–246

```
246 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_Unlit", "Deferred Rendering (Unlit)")
```

<a id="sym-515137"></a>

## UMoviePipelineDeferredPass_Unlit::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 248 · function

```
void UMoviePipelineDeferredPass_Unlit::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 248–252

```
250 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
251 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Unlit
```

<a id="sym-515138"></a>

## UMoviePipelineDeferredPass_Unlit::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 253 · function

```
int32 UMoviePipelineDeferredPass_Unlit::GetOutputFileSortingOrder() const
```

AST · строки 253–253

```
253 Возвращает 2
```

<a id="sym-515139"></a>

## UMoviePipelineDeferredPass_DetailLighting::UMoviePipelineDeferredPass_DetailLighting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 263 · function

```
UMoviePipelineDeferredPass_DetailLighting::UMoviePipelineDeferredPass_DetailLighting()
```

AST · строки 263–266

```
263 Инициализирует — : UMoviePipelineDeferredPassBase()
265 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("DetailLightingOnly")
```

<a id="sym-515140"></a>

## UMoviePipelineDeferredPass_DetailLighting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 268 · function

```
FText UMoviePipelineDeferredPass_DetailLighting::GetDisplayText() const
```

AST · строки 268–268

```
268 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_DetailLighting", "Deferred Rendering (Detail Lighting)")
```

<a id="sym-515141"></a>

## UMoviePipelineDeferredPass_DetailLighting::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 270 · function

```
void UMoviePipelineDeferredPass_DetailLighting::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 270–275

```
272 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
273 Вызывает OutShowFlag.SetLightingOnlyOverride(true)
274 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Lit_DetailLighting
```

<a id="sym-515142"></a>

## UMoviePipelineDeferredPass_DetailLighting::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 276 · function

```
int32 UMoviePipelineDeferredPass_DetailLighting::GetOutputFileSortingOrder() const
```

AST · строки 276–276

```
276 Возвращает 2
```

<a id="sym-515143"></a>

## UMoviePipelineDeferredPass_LightingOnly::UMoviePipelineDeferredPass_LightingOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 286 · function

```
UMoviePipelineDeferredPass_LightingOnly::UMoviePipelineDeferredPass_LightingOnly()
```

AST · строки 286–289

```
286 Инициализирует — : UMoviePipelineDeferredPassBase()
288 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("LightingOnly")
```

<a id="sym-515144"></a>

## UMoviePipelineDeferredPass_LightingOnly::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 291 · function

```
FText UMoviePipelineDeferredPass_LightingOnly::GetDisplayText() const
```

AST · строки 291–291

```
291 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_LightingOnly", "Deferred Rendering (Lighting Only)")
```

<a id="sym-515145"></a>

## UMoviePipelineDeferredPass_LightingOnly::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 293 · function

```
void UMoviePipelineDeferredPass_LightingOnly::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 293–298

```
295 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
296 Вызывает OutShowFlag.SetLightingOnlyOverride(true)
297 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_LightingOnly
```

<a id="sym-515146"></a>

## UMoviePipelineDeferredPass_LightingOnly::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 299 · function

```
int32 UMoviePipelineDeferredPass_LightingOnly::GetOutputFileSortingOrder() const
```

AST · строки 299–299

```
299 Возвращает 2
```

<a id="sym-515147"></a>

## UMoviePipelineDeferredPass_ReflectionsOnly::UMoviePipelineDeferredPass_ReflectionsOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 309 · function

```
UMoviePipelineDeferredPass_ReflectionsOnly::UMoviePipelineDeferredPass_ReflectionsOnly()
```

AST · строки 309–312

```
309 Инициализирует — : UMoviePipelineDeferredPassBase()
311 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("ReflectionsOnly")
```

<a id="sym-515148"></a>

## UMoviePipelineDeferredPass_ReflectionsOnly::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 314 · function

```
FText UMoviePipelineDeferredPass_ReflectionsOnly::GetDisplayText() const
```

AST · строки 314–314

```
314 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_ReflectionsOnly", "Deferred Rendering (Reflections Only)")
```

<a id="sym-515149"></a>

## UMoviePipelineDeferredPass_ReflectionsOnly::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 316 · function

```
void UMoviePipelineDeferredPass_ReflectionsOnly::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 316–321

```
318 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
319 Вызывает OutShowFlag.SetReflectionOverride(true)
320 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_ReflectionOverride
```

<a id="sym-515150"></a>

## UMoviePipelineDeferredPass_ReflectionsOnly::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 322 · function

```
int32 UMoviePipelineDeferredPass_ReflectionsOnly::GetOutputFileSortingOrder() const
```

AST · строки 322–322

```
322 Возвращает 2
```

<a id="sym-515151"></a>

## UMoviePipelineDeferredPass_PathTracer::UMoviePipelineDeferredPass_PathTracer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 332 · function

```
UMoviePipelineDeferredPass_PathTracer::UMoviePipelineDeferredPass_PathTracer()
```

AST · строки 332–335

```
332 Инициализирует — : UMoviePipelineDeferredPassBase()
334 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("PathTracer")
```

<a id="sym-515152"></a>

## UMoviePipelineDeferredPass_PathTracer::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 337 · function

```
FText UMoviePipelineDeferredPass_PathTracer::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_PathTracer", "Path Tracer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_PathTracer", "Path Tracer")
```

<a id="sym-515153"></a>

## UMoviePipelineDeferredPass_PathTracer::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 338 · prototype

```
UE_API FText UMoviePipelineDeferredPass_PathTracer::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514752)

<a id="sym-515154"></a>

## UMoviePipelineDeferredPass_PathTracer::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 340 · function

```
void UMoviePipelineDeferredPass_PathTracer::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 340–346

```
342 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
343 Вызывает OutShowFlag.SetPathTracing(true)
344 Вызывает OutShowFlag.SetMotionBlur(!bReferenceMotionBlur)
345 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_PathTracing
```

<a id="sym-515155"></a>

## UMoviePipelineDeferredPass_PathTracer::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 347 · function

```
int32 UMoviePipelineDeferredPass_PathTracer::GetOutputFileSortingOrder() const
```

AST · строки 347–347

```
347 Возвращает 2
```

<a id="sym-515156"></a>

## UMoviePipelineDeferredPass_PathTracer::IsAntiAliasingSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 349 · function

```
bool UMoviePipelineDeferredPass_PathTracer::IsAntiAliasingSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 349–349

```
349 Возвращает false
```

<a id="sym-515157"></a>

## UMoviePipelineDeferredPass_PathTracer::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 350 · prototype

```
UE_API void UMoviePipelineDeferredPass_PathTracer::ValidateStateImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514755)

<a id="sym-515158"></a>

## UMoviePipelineDeferredPass_PathTracer::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 351 · prototype

```
UE_API void UMoviePipelineDeferredPass_PathTracer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0515.md#sym-514756)

<a id="sym-515159"></a>

## UMoviePipelineDeferredPass_PathTracer::CalculateViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 353 · prototype

```
UE_API TSharedPtr<FSceneViewFamilyContext> UMoviePipelineDeferredPass_PathTracer::CalculateViewFamily(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

[Разбор связанной реализации](symbols-0515.md#sym-514757)

<a id="sym-515160"></a>

## UMoviePipelineDeferredPass_PathTracer::NeedsFrameThrottle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 355 · function

```
bool UMoviePipelineDeferredPass_PathTracer::NeedsFrameThrottle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 355–355

```
355 Возвращает true
```

<a id="sym-515161"></a>

## UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineDeferredPasses.h, строка 356 · prototype

```
UE_API void UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514758)

<a id="sym-515162"></a>

## UE::MoviePipeline::UpdateColorSpaceMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 44 · prototype

```
void UE::MoviePipeline::UpdateColorSpaceMetadata(const FOpenColorIOColorConversionSettings & InConversionSettings,FEXRImageWriteTask & InOutImageTask)
```

[Разбор связанной реализации](symbols-0515.md#sym-514792)

Комментарий исходника

```
Update the image write task with color space metadata from the OpenColorIO transform.
```

<a id="sym-515163"></a>

## UE::MoviePipeline::UpdateColorSpaceMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 47 · prototype

```
void UE::MoviePipeline::UpdateColorSpaceMetadata(ESceneCaptureSource InSceneCaptureSource,FEXRImageWriteTask & InOutImageTask)
```

[Разбор связанной реализации](symbols-0515.md#sym-514793)

Комментарий исходника

```
Update the image write task with color space metadata from the render capture source mode.
```

<a id="sym-515164"></a>

## FEXRImageWriteTask::FEXRImageWriteTask

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 144 · function

```
FEXRImageWriteTask::FEXRImageWriteTask()
```

AST · строки 144–152

```
145 Инициализирует — : bOverwriteFile(true) , Compression(EEXRCompressionFormat::PIZ) , CompressionLevel(45) , OverscanPercentage(0.0f) , CropRectangle(FIntRect()) , bMultipart(true) , bPadToDataWindowSize(true)
152 Пустое тело функции.
```

<a id="sym-515165"></a>

## FEXRImageWriteTask::RunTask

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 156 · prototype

```
bool FEXRImageWriteTask::RunTask()
```

[Разбор связанной реализации](symbols-0515.md#sym-514774)

<a id="sym-515166"></a>

## FEXRImageWriteTask::OnAbandoned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 157 · prototype

```
void FEXRImageWriteTask::OnAbandoned()
```

[Разбор связанной реализации](symbols-0515.md#sym-514776)

<a id="sym-515167"></a>

## FEXRImageWriteTask::GenerateFilePartsForResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 170 · prototype

```
bool FEXRImageWriteTask::GenerateFilePartsForResolution(const FIntPoint & Resolution,const TArray<FImagePixelData * > & InLayers,const EEXRCompressionFormat CompressionType,const FString & InPartName,FEXRPart & OutPart,TArray<TUniquePtr<FImagePixelData>> & OutQuantizedLayers)
```

[Разбор связанной реализации](symbols-0515.md#sym-514778)

Комментарий исходника

```
Generates EXR file parts (header, framebuffer, etc) for the specified layers at the specified resolution
```

<a id="sym-515168"></a>

## FEXRImageWriteTask::WriteToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 177 · prototype

```
bool FEXRImageWriteTask::WriteToDisk()
```

[Разбор связанной реализации](symbols-0515.md#sym-514780)

Комментарий исходника

```
Run the task, attempting to write out the raw data using the currently specified parameters

@return true on success, false on any failure
```

<a id="sym-515169"></a>

## FEXRImageWriteTask::EnsureWritableFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 184 · prototype

```
bool FEXRImageWriteTask::EnsureWritableFile()
```

[Разбор связанной реализации](symbols-0515.md#sym-514787)

Комментарий исходника

```
Ensures that the desired output filename is writable, deleting an existing file if bOverwriteFile is true

@return True if the file is writable and the task can proceed, false otherwise
```

<a id="sym-515170"></a>

## FEXRImageWriteTask::AddFileMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 189 · prototype

```
void FEXRImageWriteTask::AddFileMetadata(Imf::Header & InHeader)
```

[Разбор связанной реализации](symbols-0515.md#sym-514788)

Комментарий исходника

```
Adds arbitrary key/value pair metadata to the header of the file.
```

<a id="sym-515171"></a>

## FEXRImageWriteTask::PreProcess

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 194 · prototype

```
void FEXRImageWriteTask::PreProcess()
```

[Разбор связанной реализации](symbols-0515.md#sym-514789)

Комментарий исходника

```
Run over all the processors for the pixel data
```

<a id="sym-515172"></a>

## FEXRImageWriteTask::CompressRaw

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 197 · prototype

```
int64 FEXRImageWriteTask::CompressRaw(Imf::Header & InHeader,Imf::FrameBuffer & InFrameBuffer,FImagePixelData * InLayer)
```

[Разбор связанной реализации](symbols-0515.md#sym-514786)

<a id="sym-515173"></a>

## UMoviePipelineImageSequenceOutput_EXR::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 207 · function

```
FText UMoviePipelineImageSequenceOutput_EXR::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ImgSequenceEXRSettingDisplayName", ".exr Sequence [16bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает NSLOCTEXT("MovieRenderPipeline", "ImgSequenceEXRSettingDisplayName", ".exr Sequence [16bit]")
```

<a id="sym-515174"></a>

## UMoviePipelineImageSequenceOutput_EXR::UMoviePipelineImageSequenceOutput_EXR

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 210 · function

```
UMoviePipelineImageSequenceOutput_EXR::UMoviePipelineImageSequenceOutput_EXR()
```

AST · строки 210–216

```
212 Записывает в OutputFormat значение EImageFormat::EXR
213 Записывает в Compression значение EEXRCompressionFormat::PIZ
214 Записывает в bMultilayer значение true
215 Записывает в bMultipart значение false
```

<a id="sym-515175"></a>

## UMoviePipelineImageSequenceOutput_EXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 219 · prototype

```
void UMoviePipelineImageSequenceOutput_EXR::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

[Разбор связанной реализации](symbols-0515.md#sym-514794)

<a id="sym-515176"></a>

## UMoviePipelineImageSequenceOutput_EXR::IsAlphaAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 221 · function

```
bool UMoviePipelineImageSequenceOutput_EXR::IsAlphaAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-515177"></a>

## UMoviePipelineImageSequenceOutput_EXR::ShouldCropOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 222 · function

```
bool UMoviePipelineImageSequenceOutput_EXR::ShouldCropOverscanImpl() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–222

```
222 Возвращает false
```

<a id="sym-515178"></a>

## UMoviePipelineImageSequenceOutput_EXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineEXROutput.h, строка 224 · prototype

```
void UMoviePipelineImageSequenceOutput_EXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514795)

<a id="sym-515179"></a>

## UE::MoviePipeline::FImagePassCameraViewData::FImagePassCameraViewData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 35 · function

```
UE::MoviePipeline::FImagePassCameraViewData::FImagePassCameraViewData()
```

AST · строки 35–38

```
36 Инициализирует — : ViewActor(nullptr) , bUseCustomProjectionMatrix(false)
38 Пустое тело функции.
```

<a id="sym-515180"></a>

## FMoviePipelineBackgroundAccumulateTask::Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 56 · function

```
FGraphEventRef FMoviePipelineBackgroundAccumulateTask::Execute(TUniqueFunction<void ()> InFunctor)
```

AST · строки 56–67

```
58 Если (LastCompletionEvent)
60   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId(), LastCompletionEvent)
62 Иначе
64   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId())
66 Возвращает LastCompletionEvent
```

<a id="sym-515181"></a>

## FMoviePipelineBackgroundAccumulateTask::GetStatId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 69 · function

```
TStatId FMoviePipelineBackgroundAccumulateTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMoviePipelineBackgroundAccumulateTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMoviePipelineBackgroundAccumulateTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-515182"></a>

## MoviePipeline::FLetterboxData::FLetterboxData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 98 · function

```
MoviePipeline::FLetterboxData::FLetterboxData()
```

AST · строки 98–104

```
98 Инициализирует — : bDrawLetterboxBorder(false) , LeftSamplePixelsClearedBeforeAccumulation(0) , RightSamplePixelsClearedBeforeAccumulation(0) , TopSamplePixelsClearedBeforeAccumulation(0) , BottomSamplePixelsClearedBeforeAccumulation(0)
104 Пустое тело функции.
```

<a id="sym-515183"></a>

## MoviePipeline::AccumulateSample_TaskThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 118 · prototype

```
void MoviePipeline::AccumulateSample_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const MoviePipeline::FImageSampleAccumulationArgs & InParams)
```

[Разбор связанной реализации](symbols-0515.md#sym-514823)

<a id="sym-515184"></a>

## UMoviePipelineImagePassBase::UMoviePipelineImagePassBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 128 · function

```
UMoviePipelineImagePassBase::UMoviePipelineImagePassBase()
```

AST · строки 128–133

```
129 Инициализирует — : UMoviePipelineRenderPass() , bAllowCameraAspectRatio(true)
132 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("ImagePassBase")
```

<a id="sym-515185"></a>

## UMoviePipelineImagePassBase::OnFrameStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 140 · prototype

```
UE_API void UMoviePipelineImagePassBase::OnFrameStartImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514808)

Комментарий исходника

```
UMoviePipelineRenderPass API
```

<a id="sym-515186"></a>

## UMoviePipelineImagePassBase::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 141 · prototype

```
UE_API void UMoviePipelineImagePassBase::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0515.md#sym-514809)

<a id="sym-515187"></a>

## UMoviePipelineImagePassBase::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 142 · prototype

```
UE_API void UMoviePipelineImagePassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0515.md#sym-514797)

<a id="sym-515188"></a>

## UMoviePipelineImagePassBase::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 143 · prototype

```
UE_API void UMoviePipelineImagePassBase::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0515.md#sym-514801)

<a id="sym-515189"></a>

## UMoviePipelineImagePassBase::WaitUntilTasksComplete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 144 · prototype

```
UE_API void UMoviePipelineImagePassBase::WaitUntilTasksComplete()
```

[Разбор связанной реализации](symbols-0515.md#sym-514798)

<a id="sym-515190"></a>

## UMoviePipelineImagePassBase::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 145 · prototype

```
UE_API void UMoviePipelineImagePassBase::TeardownImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514799)

<a id="sym-515191"></a>

## UMoviePipelineImagePassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 149 · prototype

```
UE_API void UMoviePipelineImagePassBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514800)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-515192"></a>

## UMoviePipelineImagePassBase::CalculatePrinciplePointOffsetForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 152 · prototype

```
UE_API FVector4 UMoviePipelineImagePassBase::CalculatePrinciplePointOffsetForTiling(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514813)

<a id="sym-515193"></a>

## UMoviePipelineImagePassBase::ModifyProjectionMatrixForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 153 · prototype

```
UE_API void UMoviePipelineImagePassBase::ModifyProjectionMatrixForTiling(const FMoviePipelineRenderPassMetrics & InSampleState,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514814)

<a id="sym-515194"></a>

## UMoviePipelineImagePassBase::CalcCubeFaceTransform

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 155 · prototype

```
UE_API FMatrix UMoviePipelineImagePassBase::CalcCubeFaceTransform(ECubeFace Face) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514815)

<a id="sym-515195"></a>

## UMoviePipelineImagePassBase::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 158 · prototype

```
UE_API void UMoviePipelineImagePassBase::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514796)

<a id="sym-515196"></a>

## UMoviePipelineImagePassBase::CalculateViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 159 · prototype

```
UE_API TSharedPtr<FSceneViewFamilyContext> UMoviePipelineImagePassBase::CalculateViewFamily(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514806)

<a id="sym-515197"></a>

## UMoviePipelineImagePassBase::BlendPostProcessSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 160 · prototype

```
UE_API void UMoviePipelineImagePassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514812)

<a id="sym-515198"></a>

## UMoviePipelineImagePassBase::SetupViewForViewModeOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 161 · prototype

```
UE_API void UMoviePipelineImagePassBase::SetupViewForViewModeOverride(FSceneView * View)
```

[Разбор связанной реализации](symbols-0515.md#sym-514807)

<a id="sym-515199"></a>

## UMoviePipelineImagePassBase::MoviePipelineRenderShowFlagOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 162 · function

```
void UMoviePipelineImagePassBase::MoviePipelineRenderShowFlagOverride(FEngineShowFlags & OutShowFlag)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-515200"></a>

## UMoviePipelineImagePassBase::IsScreenPercentageSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 163 · function

```
bool UMoviePipelineImagePassBase::IsScreenPercentageSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–163

```
163 Возвращает true
```

<a id="sym-515201"></a>

## UMoviePipelineImagePassBase::IsAntiAliasingSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 164 · function

```
bool UMoviePipelineImagePassBase::IsAntiAliasingSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–164

```
164 Возвращает true
```

<a id="sym-515202"></a>

## UMoviePipelineImagePassBase::GetOutputFileSortingOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 165 · function

```
int32 UMoviePipelineImagePassBase::GetOutputFileSortingOrder() const
```

AST · строки 165–165

```
165 Возвращает -1
```

<a id="sym-515203"></a>

## UMoviePipelineImagePassBase::GetSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 166 · function

```
FSceneViewStateInterface * UMoviePipelineImagePassBase::GetSceneViewStateInterface(IViewCalcPayload * OptPayload=nullptr)
```

Возвращает результат ViewState.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает ViewState.GetReference()
```

<a id="sym-515204"></a>

## UMoviePipelineImagePassBase::GetExposureSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 167 · function

```
FSceneViewStateInterface * UMoviePipelineImagePassBase::GetExposureSceneViewStateInterface(IViewCalcPayload * OptPayload=nullptr,int32 CubeFaceIndex=INDEX_NONE)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–167

```
167 Возвращает nullptr
```

<a id="sym-515205"></a>

## UMoviePipelineImagePassBase::AddViewExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 168 · function

```
void UMoviePipelineImagePassBase::AddViewExtensions(FSceneViewFamilyContext & InContext,FMoviePipelineRenderPassMetrics & InOutSampleState)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-515206"></a>

## UMoviePipelineImagePassBase::IsAutoExposureAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 169 · function

```
bool UMoviePipelineImagePassBase::IsAutoExposureAllowed(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-515207"></a>

## UMoviePipelineImagePassBase::GetSceneViewForSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 170 · prototype

```
UE_API FSceneView * UMoviePipelineImagePassBase::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514811)

<a id="sym-515208"></a>

## UMoviePipelineImagePassBase::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 171 · prototype

```
UE_API UE::MoviePipeline::FImagePassCameraViewData UMoviePipelineImagePassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514816)

<a id="sym-515209"></a>

## UMoviePipelineImagePassBase::GetOrCreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 173 · prototype

```
UE_API TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineImagePassBase::GetOrCreateViewRenderTarget(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514802)

<a id="sym-515210"></a>

## UMoviePipelineImagePassBase::GetOrCreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 174 · prototype

```
UE_API TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineImagePassBase::GetOrCreateSurfaceQueue(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0515.md#sym-514803)

<a id="sym-515211"></a>

## UMoviePipelineImagePassBase::CreateViewRenderTargetImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 176 · prototype

```
UE_API TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineImagePassBase::CreateViewRenderTargetImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514804)

<a id="sym-515212"></a>

## UMoviePipelineImagePassBase::CreateSurfaceQueueImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 177 · prototype

```
UE_API TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineImagePassBase::CreateSurfaceQueueImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514805)

<a id="sym-515213"></a>

## UMoviePipelineImagePassBase::GetViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 180 · function

```
UTextureRenderTarget2D * UMoviePipelineImagePassBase::GetViewRenderTarget(IViewCalcPayload * OptPayload=nullptr) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 180–180

```
180 Возвращает nullptr
```

<a id="sym-515214"></a>

## FAccumulatorPool::FAccumulatorInstance::FAccumulatorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 208 · function

```
FAccumulatorPool::FAccumulatorInstance::FAccumulatorInstance(TSharedPtr<MoviePipeline::IMoviePipelineOverlappedAccumulator,ESPMode::ThreadSafe> InAccumulator)
```

AST · строки 208–213

```
210 Записывает в Accumulator значение InAccumulator
211 Записывает в ActiveFrameNumber значение INDEX_NONE
212 Записывает в bIsActive значение false
```

<a id="sym-515215"></a>

## FAccumulatorPool::FAccumulatorInstance::IsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 216 · prototype

```
bool FAccumulatorPool::FAccumulatorInstance::IsActive() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514818)

<a id="sym-515216"></a>

## FAccumulatorPool::FAccumulatorInstance::SetIsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 217 · prototype

```
void FAccumulatorPool::FAccumulatorInstance::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-0515.md#sym-514819)

<a id="sym-515217"></a>

## FAccumulatorPool::~FAccumulatorPool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 226 · prototype

```
FAccumulatorPool::~FAccumulatorPool()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515218"></a>

## FAccumulatorPool::BlockAndGetAccumulator_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 232 · prototype

```
UE_API TSharedPtr<FAccumulatorPool::FAccumulatorInstance,ESPMode::ThreadSafe> FAccumulatorPool::BlockAndGetAccumulator_GameThread(int32 InFrameNumber,const FMoviePipelinePassIdentifier & InPassIdentifier)
```

[Разбор связанной реализации](symbols-0515.md#sym-514817)

<a id="sym-515219"></a>

## FAccumulatorPool::CreateNewAccumulatorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 235 · function

```
TSharedPtr<FAccumulatorInstance,ESPMode::ThreadSafe> FAccumulatorPool::CreateNewAccumulatorInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 235–235

```
235 Возвращает nullptr
```

<a id="sym-515220"></a>

## FAccumulatorPool::GetPoolName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 236 · function

```
FName FAccumulatorPool::GetPoolName() const
```

AST · строки 236–236

```
236 Возвращает NAME_None
```

<a id="sym-515221"></a>

## TAccumulatorPool::TAccumulatorPool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 242 · function

```
TAccumulatorPool::TAccumulatorPool(int32 InNumAccumulators)
```

AST · строки 242–252

```
243 Инициализирует — : FAccumulatorPool()
245 Цикл — for (int32 Index = 0; Index < InNumAccumulators; Index++)
248   Объявляет — TSharedPtr<MoviePipeline::IMoviePipelineOverlappedAccumulator, ESPMode::ThreadSafe> Accumulator = MakeShared<AccumulatorType, ESPMode::ThreadSafe>();
249   Вызывает Accumulators.Add(MakeShared<FAccumulatorInstance, ESPMode::ThreadSafe>(Accumulator))
```

<a id="sym-515222"></a>

## TAccumulatorPool::CreateNewAccumulatorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 255 · function

```
TSharedPtr<FAccumulatorInstance,ESPMode::ThreadSafe> TAccumulatorPool::CreateNewAccumulatorInstance()
```

AST · строки 255–259

```
257 Объявляет — TSharedPtr<MoviePipeline::IMoviePipelineOverlappedAccumulator, ESPMode::ThreadSafe> Accumulator = MakeShared<AccumulatorType, ESPMode::ThreadSafe>();
258 Возвращает MakeShared<FAccumulatorInstance, ESPMode::ThreadSafe>(Accumulator)
```

<a id="sym-515223"></a>

## TAccumulatorPool::GetPoolName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImagePassBase.h, строка 261 · function

```
FName TAccumulatorPool::GetPoolName() const
```

Возвращает результат AccumulatorType::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает AccumulatorType::GetName()
```

<a id="sym-515224"></a>

## UE::MoviePipeline::FAsyncImageQuantization::FAsyncImageQuantization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 22 · prototype

```
UE::MoviePipeline::FAsyncImageQuantization::FAsyncImageQuantization(FImageWriteTask * InWriteTask,const bool bInConvertToSRGB)
```

[Разбор связанной реализации](symbols-0515.md#sym-514824)

Комментарий исходника

```
Constructor.
```

<a id="sym-515225"></a>

## UE::MoviePipeline::FAsyncImageQuantization::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 25 · prototype

```
void UE::MoviePipeline::FAsyncImageQuantization::operator ()(FImagePixelData * PixelData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514825)

Комментарий исходника

```
Process/quantize pixel data
```

<a id="sym-515226"></a>

## UMoviePipelineImageSequenceOutputBase::UMoviePipelineImageSequenceOutputBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 41 · prototype

```
UE_API UMoviePipelineImageSequenceOutputBase::UMoviePipelineImageSequenceOutputBase()
```

[Разбор связанной реализации](symbols-0515.md#sym-514826)

<a id="sym-515227"></a>

## UMoviePipelineImageSequenceOutputBase::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 43 · prototype

```
UE_API void UMoviePipelineImageSequenceOutputBase::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

[Разбор связанной реализации](symbols-0515.md#sym-514830)

<a id="sym-515228"></a>

## UMoviePipelineImageSequenceOutputBase::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 47 · prototype

```
UE_API void UMoviePipelineImageSequenceOutputBase::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514827)

Комментарий исходника

```
UMovieRenderPipelineOutputContainer interface
```

<a id="sym-515229"></a>

## UMoviePipelineImageSequenceOutputBase::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 48 · prototype

```
UE_API bool UMoviePipelineImageSequenceOutputBase::HasFinishedProcessingImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514828)

<a id="sym-515230"></a>

## UMoviePipelineImageSequenceOutputBase::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 49 · prototype

```
UE_API void UMoviePipelineImageSequenceOutputBase::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

[Разбор связанной реализации](symbols-0515.md#sym-514829)

<a id="sym-515231"></a>

## UMoviePipelineImageSequenceOutputBase::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 52 · prototype

```
UE_API void UMoviePipelineImageSequenceOutputBase::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514831)

<a id="sym-515232"></a>

## UMoviePipelineImageSequenceOutputBase::IsAlphaAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 53 · function

```
bool UMoviePipelineImageSequenceOutputBase::IsAlphaAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-515233"></a>

## UMoviePipelineImageSequenceOutput_BMP::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 72 · function

```
FText UMoviePipelineImageSequenceOutput_BMP::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ImgSequenceBMPSettingDisplayName", ".bmp Sequence [8bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает NSLOCTEXT("MovieRenderPipeline", "ImgSequenceBMPSettingDisplayName", ".bmp Sequence [8bit]")
```

<a id="sym-515234"></a>

## UMoviePipelineImageSequenceOutput_BMP::UMoviePipelineImageSequenceOutput_BMP

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 75 · function

```
UMoviePipelineImageSequenceOutput_BMP::UMoviePipelineImageSequenceOutput_BMP()
```

Выполняет присваивание OutputFormat из EImageFormat::BMP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в OutputFormat значение EImageFormat::BMP
```

<a id="sym-515235"></a>

## UMoviePipelineImageSequenceOutput_BMP::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 80 · prototype

```
void UMoviePipelineImageSequenceOutput_BMP::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514832)

<a id="sym-515236"></a>

## UMoviePipelineImageSequenceOutput_PNG::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 89 · function

```
FText UMoviePipelineImageSequenceOutput_PNG::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ImgSequencePNGSettingDisplayName", ".png Sequence [8bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает NSLOCTEXT("MovieRenderPipeline", "ImgSequencePNGSettingDisplayName", ".png Sequence [8bit]")
```

<a id="sym-515237"></a>

## UMoviePipelineImageSequenceOutput_PNG::IsAlphaAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 91 · function

```
bool UMoviePipelineImageSequenceOutput_PNG::IsAlphaAllowed() const
```

AST · строки 91–91

```
91 Возвращает bWriteAlpha
```

<a id="sym-515238"></a>

## UMoviePipelineImageSequenceOutput_PNG::UMoviePipelineImageSequenceOutput_PNG

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 94 · function

```
UMoviePipelineImageSequenceOutput_PNG::UMoviePipelineImageSequenceOutput_PNG()
```

AST · строки 94–98

```
96 Записывает в OutputFormat значение EImageFormat::PNG
97 Записывает в bWriteAlpha значение true
```

<a id="sym-515239"></a>

## UMoviePipelineImageSequenceOutput_PNG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 100 · prototype

```
void UMoviePipelineImageSequenceOutput_PNG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514833)

<a id="sym-515240"></a>

## UMoviePipelineImageSequenceOutput_JPG::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 112 · function

```
FText UMoviePipelineImageSequenceOutput_JPG::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ImgSequenceJPGSettingDisplayName", ".jpg Sequence [8bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает NSLOCTEXT("MovieRenderPipeline", "ImgSequenceJPGSettingDisplayName", ".jpg Sequence [8bit]")
```

<a id="sym-515241"></a>

## UMoviePipelineImageSequenceOutput_JPG::UMoviePipelineImageSequenceOutput_JPG

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 115 · function

```
UMoviePipelineImageSequenceOutput_JPG::UMoviePipelineImageSequenceOutput_JPG()
```

Выполняет присваивание OutputFormat из EImageFormat::JPEG. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в OutputFormat значение EImageFormat::JPEG
```

<a id="sym-515242"></a>

## UMoviePipelineImageSequenceOutput_JPG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineImageSequenceOutput.h, строка 120 · prototype

```
void UMoviePipelineImageSequenceOutput_JPG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514834)

<a id="sym-515243"></a>

## UMoviePipelineWaveOutput::UMoviePipelineWaveOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 15 · function

```
UMoviePipelineWaveOutput::UMoviePipelineWaveOutput()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-515244"></a>

## UMoviePipelineWaveOutput::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 21 · function

```
FText UMoviePipelineWaveOutput::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "AudioSettingDisplayName", ".wav Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("MovieRenderPipeline", "AudioSettingDisplayName", ".wav Audio")
```

<a id="sym-515245"></a>

## UMoviePipelineWaveOutput::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 23 · prototype

```
UE_API void UMoviePipelineWaveOutput::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

[Разбор связанной реализации](symbols-0515.md#sym-514840)

<a id="sym-515246"></a>

## UMoviePipelineWaveOutput::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 26 · prototype

```
UE_API void UMoviePipelineWaveOutput::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514838)

<a id="sym-515247"></a>

## UMoviePipelineWaveOutput::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 27 · prototype

```
UE_API bool UMoviePipelineWaveOutput::HasFinishedProcessingImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514841)

<a id="sym-515248"></a>

## UMoviePipelineWaveOutput::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 28 · prototype

```
UE_API void UMoviePipelineWaveOutput::ValidateStateImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514842)

<a id="sym-515249"></a>

## UMoviePipelineWaveOutput::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 29 · prototype

```
UE_API void UMoviePipelineWaveOutput::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514843)

<a id="sym-515250"></a>

## UMoviePipelineWaveOutput::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/MoviePipelineWaveOutput.h, строка 30 · prototype

```
UE_API void UMoviePipelineWaveOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514844)

<a id="sym-515251"></a>

## UMoviePipelineBurnInSetting::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineBurnInSetting.cpp, строка 25 · function

```
void UMoviePipelineBurnInSetting::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

AST · строки 25–45

```
27 Если (BurnInClass.IsValid() && WidgetRenderer != nullptr)
29   Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
30   Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
31   Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
33   Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
35     Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
36     Записывает в PassIdentifierForCurrentCamera.Name значение TEXT("BurnInOverlay")
39     Объявляет — int32 LocalCameraIndex = CameraSettings->bRenderAllCameras ? CameraIndex : -1;
40     Записывает в PassIdentifierForCurrentCamera.CameraName значение CurrentShot->GetCameraName(LocalCameraIndex)
42     Вызывает ExpectedRenderPasses.Add(PassIdentifierForCurrentCamera)
```

<a id="sym-515252"></a>

## UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineBurnInSetting.cpp, строка 47 · function

```
void UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 47–128

```
49 Если (InSampleState.bDiscardResult)
51   Завершает вызов без значения
54 Если (!WidgetRenderer)
56   Завершает вызов без значения
59 Объявляет — const bool bFirstTile = InSampleState.GetTileIndex() == 0;
60 Объявляет — const bool bFirstSpatial = InSampleState.SpatialSampleIndex == (InSampleState.SpatialSampleCount - 1);
61 Объявляет — const bool bFirstTemporal = InSampleState.TemporalSampleIndex == (InSampleState.TemporalSampleCount - 1);
63 Если (bFirstTile && bFirstSpatial && bFirstTemporal)
65   Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
66   Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
67   Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
68   Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
71     Объявляет — int32 LocalCameraIndex = CameraSettings->bRenderAllCameras ? CameraIndex : -1;
73     Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
74     Записывает в PassIdentifierForCurrentCamera.Name значение TEXT("BurnInOverlay")
75     Записывает в PassIdentifierForCurrentCamera.CameraName значение CurrentShot->GetCameraName(LocalCameraIndex)
77     Объявляет — UMoviePipelineBurnInWidget* CurrentWidget = BurnInWidgetInstances[FMath::Clamp(LocalCameraIndex, 0, LocalCameraIndex)];
79     Вызывает VirtualWindow->SetContent(CurrentWidget->TakeWidget())
82     Вызывает CurrentWidget->OnOutputFrameStarted(GetPipeline())
86     Вызывает WidgetRenderer->DrawWindow(RenderTarget, VirtualWindow->GetHittestGrid(), VirtualWindow.ToSharedRef(), 1.f, OutputResolution, InSampleState.OutputState.TimeData.FrameDeltaTime)
92     Если (InSampleState.OutputState.ShotOutputFrameNumber == 0)
94       Вызывает WidgetRenderer->DrawWindow(RenderTarget, VirtualWindow->GetHittestGrid(), VirtualWindow.ToSharedRef(), 1.f, OutputResolution, InSampleState.OutputState.TimeData.FrameDeltaTime)
98     Объявляет — FRenderTarget* BackbufferRenderTarget = RenderTarget->GameThread_GetRenderTargetResource();
99     Объявляет — TSharedPtr<FMoviePipelineOutputMerger, ESPMode::ThreadSafe> OutputBuilder = GetPipeline()->OutputBuilder;
101     Вызывает ENQUEUE_RENDER_COMMAND(BurnInRenderTargetResolveCommand)( [InSampleState, PassIdentifierForCurrentCamera, bComposite = bCompositeOntoFinalImage, BackbufferRenderTarget, OutputBuilder](FRHICommandListImmediate& RHICmdList) { FIntRect SourceRect = FIntRect(0, 0, BackbufferRenderTarget->GetSizeXY().X, BackbufferRenderTarget->GetSizeXY().Y); // Read the data back to the CPU TArray<FColor> RawPixels; RawPixels.SetNum(SourceRect.Width() * SourceRect.Height()); FReadSurfaceDataFlags ReadDataFlags(ERangeCompressionMode::RCM_MinMax); ReadDataFlags.SetLinearToGamma(false); RHICmdList.ReadSurfaceData(BackbufferRenderTarget->GetRenderTargetTexture(), SourceRect, RawPixels, ReadDataFlags); TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FrameData = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>(); FrameData->PassIdentifier = PassIdentifierForCurrentCamera; FrameData->SampleState = InSampleState; FrameData->bRequireTransparentOutput = true; FrameData->SortingOrder = 4; FrameData->bCompositeToFinalImage = bComposite; TUniquePtr<FImagePixelData> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels)), FrameData); OutputBuilder->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(PixelData)); })
```

<a id="sym-515253"></a>

## UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl::__anon97970dab0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineBurnInSetting.cpp, строка 103 · function

```
UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl::__anon97970dab0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 103–125

```
102 Захват лямбды — [InSampleState, PassIdentifierForCurrentCamera, bComposite = bCompositeOntoFinalImage, BackbufferRenderTarget, OutputBuilder]
104 Объявляет — FIntRect SourceRect = FIntRect(0, 0, BackbufferRenderTarget->GetSizeXY().X, BackbufferRenderTarget->GetSizeXY().Y);
107 Объявляет — TArray<FColor> RawPixels;
108 Вызывает RawPixels.SetNum(SourceRect.Width() * SourceRect.Height())
110 Объявляет — FReadSurfaceDataFlags ReadDataFlags(ERangeCompressionMode::RCM_MinMax);
111 Вызывает ReadDataFlags.SetLinearToGamma(false)
113 Вызывает RHICmdList.ReadSurfaceData(BackbufferRenderTarget->GetRenderTargetTexture(), SourceRect, RawPixels, ReadDataFlags)
115 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FrameData = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
116 Записывает в FrameData->PassIdentifier значение PassIdentifierForCurrentCamera
117 Записывает в FrameData->SampleState значение InSampleState
118 Записывает в FrameData->bRequireTransparentOutput значение true
119 Записывает в FrameData->SortingOrder значение 4
120 Записывает в FrameData->bCompositeToFinalImage значение bComposite
122 Объявляет — TUniquePtr<FImagePixelData> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels)), FrameData);
124 Вызывает OutputBuilder->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(PixelData))
```

<a id="sym-515254"></a>

## UMoviePipelineBurnInSetting::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineBurnInSetting.cpp, строка 130 · function

```
void UMoviePipelineBurnInSetting::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 130–181

```
132 Если (!BurnInClass.IsValid())
134   Завершает вызов без значения
138 Объявляет — const float CameraOverscan = GetPipeline()->GetCachedCameraOverscan(INDEX_NONE);
139 Объявляет — const FIntRect CropRect = UMoviePipelineBlueprintLibrary::GetOverscanCropRectangle(GetPipeline()->GetPipelinePrimaryConfig(), GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()], CameraOverscan);
143 Записывает в OutputResolution значение CropRect.Size()
144 Объявляет — int32 MaxResolution = GetMax2DTextureDimension();
145 Если (OutputResolution.X > MaxResolution || OutputResolution.Y > MaxResolution)
147   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Resolution %dx%d exceeds maximum allowed by GPU. Burn-ins do not support high-resolution tiling and thus can't exceed %dx%d.", OutputResolution.X, OutputResolution.Y, MaxResolution, MaxResolution)
148   Вызывает GetPipeline()->Shutdown(true)
149   Завершает вызов без значения
152 Объявляет — UClass* BurnIn = BurnInClass.TryLoadClass<UMoviePipelineBurnInWidget>();
153 Если (!ensureAlwaysMsgf(BurnIn, TEXT("Failed to load burnin class: '%s'."), *BurnInClass.GetAssetPathString()))
155   Завершает вызов без значения
158 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
159 Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
160 Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
161 Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
163   Вызывает BurnInWidgetInstances.Add(CreateWidget<UMoviePipelineBurnInWidget>(GetWorld(), BurnIn))
166 Записывает в VirtualWindow значение SNew(SVirtualWindow).Size(FVector2D(OutputResolution.X, OutputResolution.Y))
168 Если (FSlateApplication::IsInitialized())
170   Вызывает FSlateApplication::Get().RegisterVirtualWindow(VirtualWindow.ToSharedRef())
173 Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>()
174 Записывает в RenderTarget->ClearColor значение FLinearColor::Transparent
176 Объявляет — bool bInForceLinearGamma = false;
177 Вызывает RenderTarget->InitCustomFormat(OutputResolution.X, OutputResolution.Y, EPixelFormat::PF_B8G8R8A8, bInForceLinearGamma)
179 Объявляет — bool bApplyGammaCorrection = false;
180 Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>(bApplyGammaCorrection)
```

<a id="sym-515255"></a>

## UMoviePipelineBurnInSetting::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineBurnInSetting.cpp, строка 183 · function

```
void UMoviePipelineBurnInSetting::TeardownImpl()
```

AST · строки 183–197

```
185 Вызывает FlushRenderingCommands()
187 Если (FSlateApplication::IsInitialized() && VirtualWindow.IsValid())
189   Вызывает FSlateApplication::Get().UnregisterVirtualWindow(VirtualWindow.ToSharedRef())
192 Записывает в VirtualWindow значение nullptr
194 Записывает в WidgetRenderer значение nullptr
195 Записывает в RenderTarget значение nullptr
196 Вызывает BurnInWidgetInstances.Reset()
```

<a id="sym-515256"></a>

## UE::MoviePipeline::SetValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 28 · function

```
void UE::MoviePipeline::SetValue(IConsoleVariable * InCVar,float InValue)
```

AST · строки 28–48

```
30 Вызывает check(InCVar)
36 Если (InCVar->IsVariableInt())
38   Вызывает InCVar->SetWithCurrentPriority(static_cast<int32>(InValue), NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
40 Иначе
40   Если (InCVar->IsVariableBool())
42     Вызывает InCVar->SetWithCurrentPriority(InValue != 0.f ? true : false, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
44   Иначе
46     Вызывает InCVar->SetWithCurrentPriority(InValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-515257"></a>

## UE::MoviePipeline::IsCVarTrackPresent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 54 · function

```
bool UE::MoviePipeline::IsCVarTrackPresent(const UMovieScene * InMovieScene)
```

AST · строки 54–109

```
56 Если (!InMovieScene)
58   Возвращает false
61 Перебор — for (UMovieSceneTrack* Track : InMovieScene->GetTracks())
65   Если (Track->IsA<UMovieSceneCVarTrack>())
67     Объявляет — const UMovieSceneCVarTrack* CVarTrack = Cast<UMovieSceneCVarTrack>(Track);
68     Перебор — for (const UMovieSceneSection* Section : CVarTrack->GetAllSections())
70       Объявляет — const UMovieSceneCVarSection* CVarSection = Cast<UMovieSceneCVarSection>(Section);
71       Если (!CVarSection || !MovieSceneHelpers::IsSectionKeyable(CVarSection))
73         Переходит к следующей итерации — continue;
77       Если (!CVarSection->ConsoleVariableCollections.IsEmpty() || !CVarSection->ConsoleVariables.ValuesByCVar.IsEmpty())
79         Возвращает true
85   Если (Track->IsA<UMovieSceneSubTrack>())
87     Объявляет — const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track);
88     Перебор — for (const UMovieSceneSection* Section : SubTrack->GetAllSections())
90       Объявляет — const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
91       Если (!SubSection || !MovieSceneHelpers::IsSectionKeyable(SubSection))
93         Переходит к следующей итерации — continue;
97       Если (const UMovieSceneSequence* SubSequence = SubSection->GetSequence())
99         Если (IsCVarTrackPresent(SubSequence->GetMovieScene()))
101           Возвращает true
108 Возвращает false
```

<a id="sym-515258"></a>

## UMoviePipelineConsoleVariableSetting::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 115 · function

```
FText UMoviePipelineConsoleVariableSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

AST · строки 115–136

```
117 Если (!InJob)
119   Возвращает FText()
122 Объявляет — const ULevelSequence* LoadedSequence = Cast<ULevelSequence>(InJob->Sequence.TryLoad());
123 Если (!LoadedSequence)
125   Возвращает FText()
128 Если (!UE::MoviePipeline::IsCVarTrackPresent(LoadedSequence->MovieScene))
130   Возвращает FText()
133 Возвращает FText(LOCTEXT( "SequencerCvarWarning", "The current job contains a Level Sequence with a Console Variables Track, additional settings are configured in Sequencer."))
```

<a id="sym-515259"></a>

## UMoviePipelineConsoleVariableSetting::ResolvePresetValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 138 · function

```
FString UMoviePipelineConsoleVariableSetting::ResolvePresetValue(const FString & InCVarName) const
```

AST · строки 138–166

```
140 Объявляет — FString ResolvedValue;
143 Цикл — for (int32 Index = ConsoleVariablePresets.Num() - 1; Index >= 0; --Index)
145   Объявляет — const TScriptInterface<IMovieSceneConsoleVariableTrackInterface>& Preset = ConsoleVariablePresets[Index];
146   Если (!Preset)
148     Переходит к следующей итерации — continue;
151   Объявляет — const bool bOnlyIncludeChecked = true;
152   Объявляет — TArray<TPair<FString, FString>> PresetCVars;
153   Вызывает Preset->GetConsoleVariablesForTrack(bOnlyIncludeChecked, PresetCVars)
155   Перебор — for (const TPair<FString, FString>& CVar : PresetCVars)
157     Если (CVar.Key.Equals(InCVarName))
160       Возвращает CVar.Value
165 Возвращает FString()
```

<a id="sym-515260"></a>

## UMoviePipelineConsoleVariableSetting::ResolveDisabledValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 168 · function

```
FString UMoviePipelineConsoleVariableSetting::ResolveDisabledValue(const FMoviePipelineConsoleVariableEntry & InEntry) const
```

AST · строки 168–200

```
173 Цикл — for (int32 Index = CVars.Num() - 1; Index >= 0; --Index)
175   Объявляет — const FMoviePipelineConsoleVariableEntry& CVarEntry = CVars[Index];
176   Если (CVarEntry.Name.Equals(InEntry.Name) && CVarEntry.bIsEnabled)
178     Возвращает FString::SanitizeFloat(CVarEntry.Value)
183 Объявляет — const FString PresetValue = ResolvePresetValue(InEntry.Name);
184 Если (!PresetValue.IsEmpty())
186   Возвращает PresetValue
189 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
190 Объявляет — const TWeakPtr<FConsoleVariablesEditorCommandInfo> WeakCommandInfo = ConsoleVariablesEditorModule.FindCommandInfoByName(InEntry.Name);
193 Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = WeakCommandInfo.Pin();
194 Если (CommandInfo.IsValid())
196   Возвращает CommandInfo->StartupValueAsString
199 Возвращает FString()
```

<a id="sym-515261"></a>

## UMoviePipelineConsoleVariableSetting::GetCVarAtIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 202 · function

```
FMoviePipelineConsoleVariableEntry * UMoviePipelineConsoleVariableSetting::GetCVarAtIndex(const int32 InIndex)
```

AST · строки 202–210

```
204 Если (!CVars.IsValidIndex(InIndex))
206   Возвращает nullptr
209 Возвращает &CVars[InIndex]
```

<a id="sym-515262"></a>

## UMoviePipelineConsoleVariableSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 214 · function

```
void UMoviePipelineConsoleVariableSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

Передаёт управление ApplyCVarSettings с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает ApplyCVarSettings(true)
```

<a id="sym-515263"></a>

## UMoviePipelineConsoleVariableSetting::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 219 · function

```
void UMoviePipelineConsoleVariableSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

Передаёт управление ApplyCVarSettings с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает ApplyCVarSettings(false)
```

<a id="sym-515264"></a>

## UMoviePipelineConsoleVariableSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 224 · function

```
void UMoviePipelineConsoleVariableSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 224–231

```
226 Обновляет InTelemetry->bSetsConsoleVariables операцией |= с CVars.ContainsByPredicate([](const FMoviePipelineConsoleVariableEntry& Entry) { return Entry.bIsEnabled; })
230 Обновляет InTelemetry->bUsesConsoleVariablePreset операцией |= с !ConsoleVariablePresets.IsEmpty()
```

<a id="sym-515265"></a>

## UMoviePipelineConsoleVariableSetting::UpdateTelemetry::__anon02db19360102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 227 · function

```
UMoviePipelineConsoleVariableSetting::UpdateTelemetry::__anon02db19360102(const FMoviePipelineConsoleVariableEntry& Entry)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — []
228 Возвращает Entry.bIsEnabled
```

<a id="sym-515266"></a>

## UMoviePipelineConsoleVariableSetting::ApplyCVarSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 233 · function

```
void UMoviePipelineConsoleVariableSetting::ApplyCVarSettings(const bool bOverrideValues)
```

AST · строки 233–286

```
235 Если (bOverrideValues)
237   Вызывает MergeInPresetConsoleVariables()
238   Вызывает PreviousConsoleVariableValues.Reset()
239   Вызывает PreviousConsoleVariableValues.SetNumZeroed(MergedConsoleVariables.Num())
242 Объявляет — int32 Index = 0;
243 Перебор — for(const FMoviePipelineConsoleVariableEntry& CVarEntry : MergedConsoleVariables)
246   Объявляет — const FString TrimmedCvar = CVarEntry.Name.TrimStartAndEnd();
247   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*TrimmedCvar);
248   Если (CVar)
250     Если (bOverrideValues)
252       Записывает в PreviousConsoleVariableValues[Index] значение CVar->GetFloat()
253       Вызывает UE::MoviePipeline::SetValue(CVar, CVarEntry.Value)
254       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Applying CVar \"%ls\" PreviousValue: %f NewValue: %f", *CVarEntry.Name, PreviousConsoleVariableValues[Index], CVarEntry.Value)
256     Иначе
258       Вызывает UE::MoviePipeline::SetValue(CVar, PreviousConsoleVariableValues[Index])
259       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Restoring CVar \"%ls\" PreviousValue: %f NewValue: %f", *CVarEntry.Name, CVarEntry.Value, PreviousConsoleVariableValues[Index])
262   Иначе
264     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to apply CVar \"%ls\" due to no cvar by that name. Ignoring.", *CVarEntry.Name)
267   Операция — Index++
270 Если (bOverrideValues)
272   Перебор — for (const FString& Command : StartConsoleCommands)
274     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Executing Console Command \"%ls\" before shot starts.", *Command)
275     Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GetWorld(), Command, nullptr)
278 Иначе
280   Перебор — for (const FString& Command : EndConsoleCommands)
282     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Executing Console Command \"%ls\" after shot ends.", *Command)
283     Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GetWorld(), Command, nullptr)
```

<a id="sym-515267"></a>

## UMoviePipelineConsoleVariableSetting::GetConsoleVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 288 · function

```
TArray<FMoviePipelineConsoleVariableEntry> UMoviePipelineConsoleVariableSetting::GetConsoleVariables() const
```

AST · строки 288–291

```
290 Возвращает CVars
```

<a id="sym-515268"></a>

## UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 293 · function

```
bool UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable(const FString & Name,const bool bRemoveAllInstances)
```

AST · строки 293–317

```
295 Если (bRemoveAllInstances)
297   Объявляет — const int32 NumRemoved = CVars.RemoveAll([&Name](const FMoviePipelineConsoleVariableEntry& Entry) { return Entry.Name.Equals(Name); });
302   Возвращает NumRemoved != 0
305 Объявляет — const int32 LastMatch = CVars.FindLastByPredicate([&Name](const FMoviePipelineConsoleVariableEntry& Entry) { return Entry.Name.Equals(Name); });
310 Если (LastMatch != INDEX_NONE)
312   Вызывает CVars.RemoveAt(LastMatch)
313   Возвращает true
316 Возвращает false
```

<a id="sym-515269"></a>

## UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable::__anon02db19360202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 298 · function

```
UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable::__anon02db19360202(const FMoviePipelineConsoleVariableEntry& Entry)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [&Name]
299 Возвращает Entry.Name.Equals(Name)
```

<a id="sym-515270"></a>

## UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable::__anon02db19360302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 306 · function

```
UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable::__anon02db19360302(const FMoviePipelineConsoleVariableEntry& Entry)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [&Name]
307 Возвращает Entry.Name.Equals(Name)
```

<a id="sym-515271"></a>

## UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 319 · function

```
bool UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable(const FString & Name,const float Value)
```

AST · строки 319–335

```
321 Объявляет — const int32 LastMatch = CVars.FindLastByPredicate([&Name](const FMoviePipelineConsoleVariableEntry& Entry) { return Entry.Name.Equals(Name); });
326 Если (LastMatch != INDEX_NONE)
328   Записывает в CVars[LastMatch].Value значение Value
329   Возвращает true
332 Вызывает CVars.Add(FMoviePipelineConsoleVariableEntry(Name, Value))
334 Возвращает true
```

<a id="sym-515272"></a>

## UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable::__anon02db19360402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 322 · function

```
UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable::__anon02db19360402(const FMoviePipelineConsoleVariableEntry& Entry)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [&Name]
323 Возвращает Entry.Name.Equals(Name)
```

<a id="sym-515273"></a>

## UMoviePipelineConsoleVariableSetting::AddConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 337 · function

```
bool UMoviePipelineConsoleVariableSetting::AddConsoleVariable(const FString & Name,const float Value)
```

AST · строки 337–342

```
339 Вызывает CVars.Add(FMoviePipelineConsoleVariableEntry(Name, Value))
341 Возвращает true
```

<a id="sym-515274"></a>

## UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 344 · function

```
bool UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState(const FString & Name,const bool bIsEnabled)
```

AST · строки 344–358

```
346 Объявляет — const int32 LastMatch = CVars.FindLastByPredicate([&Name](const FMoviePipelineConsoleVariableEntry& Entry) { return Entry.Name.Equals(Name); });
351 Если (LastMatch != INDEX_NONE)
353   Записывает в CVars[LastMatch].bIsEnabled значение bIsEnabled
354   Возвращает true
357 Возвращает false
```

<a id="sym-515275"></a>

## UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState::__anon02db19360502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 347 · function

```
UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState::__anon02db19360502(const FMoviePipelineConsoleVariableEntry& Entry)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [&Name]
348 Возвращает Entry.Name.Equals(Name)
```

<a id="sym-515276"></a>

## UMoviePipelineConsoleVariableSetting::MergeInPresetConsoleVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineConsoleVariableSetting.cpp, строка 360 · function

```
void UMoviePipelineConsoleVariableSetting::MergeInPresetConsoleVariables()
```

AST · строки 360–408

```
362 Вызывает MergedConsoleVariables.Reset()
365 Перебор — for (const TScriptInterface<IMovieSceneConsoleVariableTrackInterface>& Preset : ConsoleVariablePresets)
367   Если (!Preset)
369     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid CVar preset specified. Ignoring.")
370     Переходит к следующей итерации — continue;
373   Объявляет — const bool bOnlyIncludeChecked = true;
374   Объявляет — TArray<TTuple<FString, FString>> PresetCVars;
375   Вызывает Preset->GetConsoleVariablesForTrack(bOnlyIncludeChecked, PresetCVars)
377   Перебор — for (const TTuple<FString, FString>& CVarPair : PresetCVars)
379     Объявляет — float CVarFloatValue = 0.0f;
380     Объявляет — bool bCvarBoolValue = false;
382     Если (FDefaultValueHelper::ParseFloat(CVarPair.Value, CVarFloatValue))
384       Вызывает MergedConsoleVariables.Add(FMoviePipelineConsoleVariableEntry(CVarPair.Key, CVarFloatValue))
386     Иначе
386       Если (FDefaultValueHelper::ParseBool(CVarPair.Value, bCvarBoolValue))
388         Вызывает MergedConsoleVariables.Add(FMoviePipelineConsoleVariableEntry(CVarPair.Key, bCvarBoolValue ? 1.0f : 0.0f))
390       Иначе
392         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to apply CVar \"%ls\" (from preset \"%ls\") because value could not be parsed into a float. Ignoring.", *CVarPair.Key, *Preset.GetObject()->GetName())
399 Перебор — for (const FMoviePipelineConsoleVariableEntry& Entry : CVars)
401   Если (!Entry.bIsEnabled)
403     Переходит к следующей итерации — continue;
406   Вызывает MergedConsoleVariables.Add(Entry)
```

<a id="sym-515277"></a>

## UMoviePipelineWidgetRenderer::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 26 · function

```
void UMoviePipelineWidgetRenderer::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

AST · строки 26–42

```
28 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
29 Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
30 Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
32 Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
34   Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
35   Записывает в PassIdentifierForCurrentCamera.Name значение TEXT("ViewportUI")
37   Объявляет — int32 LocalCameraIndex = CameraSettings->bRenderAllCameras ? CameraIndex : -1;
38   Записывает в PassIdentifierForCurrentCamera.CameraName значение CurrentShot->GetCameraName(LocalCameraIndex)
40   Вызывает ExpectedRenderPasses.Add(PassIdentifierForCurrentCamera)
```

<a id="sym-515278"></a>

## UMoviePipelineWidgetRenderer::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 44 · function

```
void UMoviePipelineWidgetRenderer::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesUIRenderer из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в InTelemetry->bUsesUIRenderer значение true
```

<a id="sym-515279"></a>

## UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 49 · function

```
void UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 49–114

```
51 Если (InSampleState.bDiscardResult)
53   Завершает вызов без значения
56 Объявляет — const bool bFirstTile = InSampleState.GetTileIndex() == 0;
57 Объявляет — const bool bFirstSpatial = InSampleState.SpatialSampleIndex == (InSampleState.SpatialSampleCount - 1);
58 Объявляет — const bool bFirstTemporal = InSampleState.TemporalSampleIndex == (InSampleState.TemporalSampleCount - 1);
60 Если (bFirstTile && bFirstSpatial && bFirstTemporal)
62   Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
63   Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
64   Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
65   Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
67     Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
68     Записывает в PassIdentifierForCurrentCamera.Name значение TEXT("ViewportUI")
71     Объявляет — int32 LocalCameraIndex = CameraSettings->bRenderAllCameras ? CameraIndex : -1;
72     Записывает в PassIdentifierForCurrentCamera.CameraName значение CurrentShot->GetCameraName(LocalCameraIndex)
75     Объявляет — FRenderTarget* BackbufferRenderTarget = RenderTarget->GameThread_GetRenderTargetResource();
77     Объявляет — ULocalPlayer* LocalPlayer = GetWorld()->GetFirstLocalPlayerFromController();
80     Объявляет — TSharedPtr<SGameLayerManager> GameLayerManager = StaticCastSharedPtr<SGameLayerManager>(LocalPlayer->ViewportClient->GetGameLayerManager());
83     Вызывает WidgetRenderer->DrawWidget(BackbufferRenderTarget, GameLayerManager.ToSharedRef(), 1.f, FVector2D(RenderTarget->SizeX, RenderTarget->SizeY), (float)InSampleState.OutputState.TimeData.FrameDeltaTime)
85     Объявляет — TSharedPtr<FMoviePipelineOutputMerger, ESPMode::ThreadSafe> OutputBuilder = GetPipeline()->OutputBuilder;
87     Вызывает ENQUEUE_RENDER_COMMAND(BurnInRenderTargetResolveCommand)( [InSampleState, PassIdentifierForCurrentCamera, bComposite = bCompositeOntoFinalImage, BackbufferRenderTarget, OutputBuilder](FRHICommandListImmediate& RHICmdList) { FIntRect SourceRect = FIntRect(0, 0, BackbufferRenderTarget->GetSizeXY().X, BackbufferRenderTarget->GetSizeXY().Y); // Read the data back to the CPU TArray<FColor> RawPixels; RawPixels.SetNum(SourceRect.Width() * SourceRect.Height()); FReadSurfaceDataFlags ReadDataFlags(ERangeCompressionMode::RCM_MinMax); ReadDataFlags.SetLinearToGamma(false); RHICmdList.ReadSurfaceData(BackbufferRenderTarget->GetRenderTargetTexture(), SourceRect, RawPixels, ReadDataFlags); TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FrameData = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>(); FrameData->PassIdentifier = PassIdentifierForCurrentCamera; FrameData->SampleState = InSampleState; FrameData->bRequireTransparentOutput = true; FrameData->SortingOrder = 3; FrameData->bCompositeToFinalImage = bComposite; TUniquePtr<FImagePixelData> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels)), FrameData); OutputBuilder->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(PixelData)); })
```

<a id="sym-515280"></a>

## UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl::__anonfb419c210102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 89 · function

```
UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl::__anonfb419c210102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 89–111

```
88 Захват лямбды — [InSampleState, PassIdentifierForCurrentCamera, bComposite = bCompositeOntoFinalImage, BackbufferRenderTarget, OutputBuilder]
90 Объявляет — FIntRect SourceRect = FIntRect(0, 0, BackbufferRenderTarget->GetSizeXY().X, BackbufferRenderTarget->GetSizeXY().Y);
93 Объявляет — TArray<FColor> RawPixels;
94 Вызывает RawPixels.SetNum(SourceRect.Width() * SourceRect.Height())
96 Объявляет — FReadSurfaceDataFlags ReadDataFlags(ERangeCompressionMode::RCM_MinMax);
97 Вызывает ReadDataFlags.SetLinearToGamma(false)
99 Вызывает RHICmdList.ReadSurfaceData(BackbufferRenderTarget->GetRenderTargetTexture(), SourceRect, RawPixels, ReadDataFlags)
101 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FrameData = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
102 Записывает в FrameData->PassIdentifier значение PassIdentifierForCurrentCamera
103 Записывает в FrameData->SampleState значение InSampleState
104 Записывает в FrameData->bRequireTransparentOutput значение true
105 Записывает в FrameData->SortingOrder значение 3
106 Записывает в FrameData->bCompositeToFinalImage значение bComposite
108 Объявляет — TUniquePtr<FImagePixelData> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels)), FrameData);
110 Вызывает OutputBuilder->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(PixelData))
```

<a id="sym-515281"></a>

## UMoviePipelineWidgetRenderer::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 116 · function

```
void UMoviePipelineWidgetRenderer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 116–143

```
118 Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>()
119 Записывает в RenderTarget->ClearColor значение FLinearColor::Transparent
121 Объявляет — bool bInForceLinearGamma = false;
124 Объявляет — const float CameraOverscan = GetPipeline()->GetCachedCameraOverscan(INDEX_NONE);
125 Объявляет — const FIntRect CropRect = UMoviePipelineBlueprintLibrary::GetOverscanCropRectangle(GetPipeline()->GetPipelinePrimaryConfig(), GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()], CameraOverscan);
129 Объявляет — FIntPoint OutputResolution = CropRect.Size();
131 Объявляет — int32 MaxResolution = GetMax2DTextureDimension();
132 Если (OutputResolution.X > MaxResolution || OutputResolution.Y > MaxResolution)
134   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Resolution %dx%d exceeds maximum allowed by GPU. Widget Renderer does not support high-resolution tiling and thus can't exceed %dx%d.", OutputResolution.X, OutputResolution.Y, MaxResolution, MaxResolution)
135   Вызывает GetPipeline()->Shutdown(true)
136   Завершает вызов без значения
139 Вызывает RenderTarget->InitCustomFormat(OutputResolution.X, OutputResolution.Y, EPixelFormat::PF_B8G8R8A8, bInForceLinearGamma)
141 Объявляет — bool bApplyGammaCorrection = false;
142 Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>(bApplyGammaCorrection)
```

<a id="sym-515282"></a>

## UMoviePipelineWidgetRenderer::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MoviePipelineWidgetRenderSetting.cpp, строка 145 · function

```
void UMoviePipelineWidgetRenderer::TeardownImpl()
```

AST · строки 145–151

```
147 Вызывает FlushRenderingCommands()
149 Записывает в WidgetRenderer значение nullptr
150 Записывает в RenderTarget значение nullptr
```

<a id="sym-515283"></a>

## FMovieRenderPipelineSettingsModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MovieRenderPipelineSettingsModule.cpp, строка 9 · function

```
void FMovieRenderPipelineSettingsModule::StartupModule()
```

AST · строки 9–37

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Если (IsRunningCookCommandlet())
14     Вызывает UE::Cook::FDelegates::ModifyCook.AddLambda( [](UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules) { // Ensure these assets (which are referenced only by code) get packaged const FString* Assets[] = { &UMoviePipelineBurnInSetting::DefaultBurnInWidgetAsset }; for (FString const* Asset : Assets) { InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineSettingsModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } ); } } )
```

<a id="sym-515284"></a>

## FMovieRenderPipelineSettingsModule::StartupModule::__anon377fcf760102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MovieRenderPipelineSettingsModule.cpp, строка 16 · function

```
FMovieRenderPipelineSettingsModule::StartupModule::__anon377fcf760102(UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules)
```

Лямбда AST · строки 16–33

```
15 Захват лямбды — []
18 Объявляет — const FString* Assets[] = { &UMoviePipelineBurnInSetting::DefaultBurnInWidgetAsset };
23 Перебор — for (FString const* Asset : Assets)
25   Вызывает InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineSettingsModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } )
```

<a id="sym-515285"></a>

## FMovieRenderPipelineSettingsModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MovieRenderPipelineSettingsModule.cpp, строка 39 · function

```
void FMovieRenderPipelineSettingsModule::ShutdownModule()
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-515286"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Private/MovieRenderPipelineSettingsModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FMovieRenderPipelineSettingsModule,MovieRenderPipelineSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-515287"></a>

## UMoviePipelineBurnInSetting::UMoviePipelineBurnInSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 23 · function

```
UMoviePipelineBurnInSetting::UMoviePipelineBurnInSetting()
```

AST · строки 23–27

```
24 Инициализирует — : BurnInClass(DefaultBurnInWidgetAsset) , bCompositeOntoFinalImage(true)
26 Пустое тело функции.
```

<a id="sym-515288"></a>

## UMoviePipelineBurnInSetting::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 31 · prototype

```
UE_API void UMoviePipelineBurnInSetting::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0516.md#sym-515254)

Комментарий исходника

```
UMoviePipelineRenderPass Interface
```

<a id="sym-515289"></a>

## UMoviePipelineBurnInSetting::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 32 · prototype

```
UE_API void UMoviePipelineBurnInSetting::TeardownImpl()
```

[Разбор связанной реализации](symbols-0516.md#sym-515255)

<a id="sym-515290"></a>

## UMoviePipelineBurnInSetting::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 33 · prototype

```
UE_API void UMoviePipelineBurnInSetting::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0516.md#sym-515251)

<a id="sym-515291"></a>

## UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 34 · prototype

```
UE_API void UMoviePipelineBurnInSetting::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0516.md#sym-515252)

<a id="sym-515292"></a>

## UMoviePipelineBurnInSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 40 · function

```
FText UMoviePipelineBurnInSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "BurnInSettingDisplayName", "Burn In". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает NSLOCTEXT("MovieRenderPipeline", "BurnInSettingDisplayName", "Burn In")
```

<a id="sym-515293"></a>

## UMoviePipelineBurnInSetting::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 41 · function

```
FText UMoviePipelineBurnInSetting::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DefaultCategoryName_Text", "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает NSLOCTEXT("MovieRenderPipeline", "DefaultCategoryName_Text", "Settings")
```

<a id="sym-515294"></a>

## UMoviePipelineBurnInSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 43 · function

```
bool UMoviePipelineBurnInSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-515295"></a>

## UMoviePipelineBurnInSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInSetting.h, строка 44 · function

```
bool UMoviePipelineBurnInSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-515296"></a>

## UMoviePipelineBurnInWidget::OnOutputFrameStarted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineBurnInWidget.h, строка 24 · prototype

```
UE_API void UMoviePipelineBurnInWidget::OnOutputFrameStarted(UMoviePipeline * ForPipeline)
```

Явное объявление · строки 24–24

```
24 Объявляет событие UMoviePipelineBurnInWidget::OnOutputFrameStarted для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-515297"></a>

## UMoviePipelineConsoleVariableSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 25 · function

```
FText UMoviePipelineConsoleVariableSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ConsoleVariableSettingDisplayName", "Console Variables". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("MovieRenderPipeline", "ConsoleVariableSettingDisplayName", "Console Variables")
```

<a id="sym-515298"></a>

## UMoviePipelineConsoleVariableSetting::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 26 · prototype

```
FText UMoviePipelineConsoleVariableSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515258)

<a id="sym-515299"></a>

## UMoviePipelineConsoleVariableSetting::ResolvePresetValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 32 · prototype

```
FString UMoviePipelineConsoleVariableSetting::ResolvePresetValue(const FString & InCVarName) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515259)

Комментарий исходника

```
Returns the value of the given console variable within the presets for this setting. If none of the presets contain
this cvar, an empty string is returned.
```

<a id="sym-515300"></a>

## UMoviePipelineConsoleVariableSetting::ResolveDisabledValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 38 · prototype

```
FString UMoviePipelineConsoleVariableSetting::ResolveDisabledValue(const FMoviePipelineConsoleVariableEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515260)

Комментарий исходника

```
Returns the value of the console variable if the given entry were to be disabled in this setting. Searches other
override cvars first, then presets, and lastly the startup value.
```

<a id="sym-515301"></a>

## UMoviePipelineConsoleVariableSetting::GetCVarAtIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 41 · prototype

```
FMoviePipelineConsoleVariableEntry * UMoviePipelineConsoleVariableSetting::GetCVarAtIndex(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515261)

Комментарий исходника

```
Returns the console variable entry at the specified index, else nullptr if the index is invalid.
```

<a id="sym-515302"></a>

## UMoviePipelineConsoleVariableSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 43 · function

```
bool UMoviePipelineConsoleVariableSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-515303"></a>

## UMoviePipelineConsoleVariableSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 44 · function

```
bool UMoviePipelineConsoleVariableSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-515304"></a>

## UMoviePipelineConsoleVariableSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 45 · prototype

```
void UMoviePipelineConsoleVariableSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0516.md#sym-515262)

<a id="sym-515305"></a>

## UMoviePipelineConsoleVariableSetting::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 46 · prototype

```
void UMoviePipelineConsoleVariableSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0516.md#sym-515263)

<a id="sym-515306"></a>

## UMoviePipelineConsoleVariableSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 47 · prototype

```
void UMoviePipelineConsoleVariableSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515264)

<a id="sym-515307"></a>

## UMoviePipelineConsoleVariableSetting::GetPriority

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 51 · function

```
int32 UMoviePipelineConsoleVariableSetting::GetPriority() const
```

AST · строки 51–51

```
51 Возвращает 1
```

<a id="sym-515308"></a>

## UMoviePipelineConsoleVariableSetting::ApplyCVarSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 53 · prototype

```
void UMoviePipelineConsoleVariableSetting::ApplyCVarSettings(const bool bOverrideValues)
```

[Разбор связанной реализации](symbols-0516.md#sym-515266)

<a id="sym-515309"></a>

## UMoviePipelineConsoleVariableSetting::GetConsoleVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 86 · prototype

```
TArray<FMoviePipelineConsoleVariableEntry> UMoviePipelineConsoleVariableSetting::GetConsoleVariables() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515267)

Комментарий исходника

```
Gets a copy of all console variable overrides. These are not meant to be changed; use the mutator methods if
console variables need to be updated.
```

<a id="sym-515310"></a>

## UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 94 · prototype

```
bool UMoviePipelineConsoleVariableSetting::RemoveConsoleVariable(const FString & Name,const bool bRemoveAllInstances=false)
```

[Разбор связанной реализации](symbols-0516.md#sym-515268)

Комментарий исходника

```
Removes the console variable override with the specified name. If more than one with the same name exists, the
last one will be removed. Returns true if at least one console variable was removed, else false.
@param bRemoveAllInstances Remove all console variables overrides with the given name (not just the last one)
```

<a id="sym-515311"></a>

## UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 103 · prototype

```
bool UMoviePipelineConsoleVariableSetting::AddOrUpdateConsoleVariable(const FString & Name,const float Value)
```

[Разбор связанной реализации](symbols-0516.md#sym-515271)

Комментарий исходника

```
Adds a console variable override with the given name and value if one does not already exist. If the console
variable with the given name already exists, its value will be updated (the last one will be updated if there are
duplicates with the same name). Returns true if the operation was successful, else false.
@see AddConsoleVariable()
```

<a id="sym-515312"></a>

## UMoviePipelineConsoleVariableSetting::AddConsoleVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 111 · prototype

```
bool UMoviePipelineConsoleVariableSetting::AddConsoleVariable(const FString & Name,const float Value)
```

[Разбор связанной реализации](symbols-0516.md#sym-515273)

Комментарий исходника

```
Adds a console variable override with the given name and value, and will add a duplicate if one with the provided
name already exists. Returns true if the operation was successful, else false.
@see AddOrUpdateConsoleVariable()
```

<a id="sym-515313"></a>

## UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 119 · prototype

```
bool UMoviePipelineConsoleVariableSetting::UpdateConsoleVariableEnableState(const FString & Name,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0516.md#sym-515274)

Комментарий исходника

```
Updates the enable state of the console variable override with the provided name. If there are duplicate cvars
with the same name, the last one with the provided name will be updated. Returns true if the operation was
successful, else false.
```

<a id="sym-515314"></a>

## UMoviePipelineConsoleVariableSetting::MergeInPresetConsoleVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineConsoleVariableSetting.h, строка 123 · prototype

```
void UMoviePipelineConsoleVariableSetting::MergeInPresetConsoleVariables()
```

[Разбор связанной реализации](symbols-0516.md#sym-515276)

Комментарий исходника

```
Merge together preset and override cvars into MergedConsoleVariables. Discards result of a prior merge (if any).
```

<a id="sym-515315"></a>

## UMoviePipelineWidgetRenderer::UMoviePipelineWidgetRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 22 · function

```
UMoviePipelineWidgetRenderer::UMoviePipelineWidgetRenderer()
```

AST · строки 22–26

```
23 Инициализирует — : UMoviePipelineRenderPass() , bCompositeOntoFinalImage(true)
25 Пустое тело функции.
```

<a id="sym-515316"></a>

## UMoviePipelineWidgetRenderer::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 29 · prototype

```
UE_API void UMoviePipelineWidgetRenderer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0516.md#sym-515281)

Комментарий исходника

```
UMoviePipelineRenderPass Interface
```

<a id="sym-515317"></a>

## UMoviePipelineWidgetRenderer::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 30 · prototype

```
UE_API void UMoviePipelineWidgetRenderer::TeardownImpl()
```

[Разбор связанной реализации](symbols-0516.md#sym-515282)

<a id="sym-515318"></a>

## UMoviePipelineWidgetRenderer::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 31 · prototype

```
UE_API void UMoviePipelineWidgetRenderer::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0516.md#sym-515277)

<a id="sym-515319"></a>

## UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 32 · prototype

```
UE_API void UMoviePipelineWidgetRenderer::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0516.md#sym-515279)

<a id="sym-515320"></a>

## UMoviePipelineWidgetRenderer::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 35 · prototype

```
UE_API void UMoviePipelineWidgetRenderer::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515278)

<a id="sym-515321"></a>

## UMoviePipelineWidgetRenderer::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 44 · function

```
FText UMoviePipelineWidgetRenderer::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "WidgetRendererSettingDisplayName", "UI Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает NSLOCTEXT("MovieRenderPipeline", "WidgetRendererSettingDisplayName", "UI Renderer")
```

<a id="sym-515322"></a>

## UMoviePipelineWidgetRenderer::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 45 · function

```
FText UMoviePipelineWidgetRenderer::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "WidgetRendererSettingCategoryName", "Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает NSLOCTEXT("MovieRenderPipeline", "WidgetRendererSettingCategoryName", "Rendering")
```

<a id="sym-515323"></a>

## UMoviePipelineWidgetRenderer::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 47 · function

```
bool UMoviePipelineWidgetRenderer::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-515324"></a>

## UMoviePipelineWidgetRenderer::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineSettings/Public/MoviePipelineWidgetRenderSetting.h, строка 48 · function

```
bool UMoviePipelineWidgetRenderer::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-515325"></a>

## FOpenExrRTTIModule::AddFileMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/openexrRTTI/Private/OpenExrRTTIModule.cpp, строка 16 · function

```
void FOpenExrRTTIModule::AddFileMetadata(const TMap<FString,FStringFormatArg> & InMetadata,Imf::Header & InHeader)
```

AST · строки 16–58

```
18 Перебор — for (const TPair<FString, FStringFormatArg>& KVP : InMetadata)
20   Объявляет — OPENEXR_IMF_INTERNAL_NAMESPACE::Attribute* Attribute = nullptr;
21   Выбор ветви — switch (KVP.Value.Type)
23     Ветка FStringFormatArg::EType::Int
24       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::IntAttribute(KVP.Value.IntValue)
25       Выходит из ближайшего цикла или switch — break;
26     Ветка FStringFormatArg::EType::Double
29       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::FloatAttribute(KVP.Value.DoubleValue)
30       Выходит из ближайшего цикла или switch — break;
31     Ветка FStringFormatArg::EType::String
32       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::StringAttribute(std::string(TCHAR_TO_ANSI(*KVP.Value.StringValue)))
33       Выходит из ближайшего цикла или switch — break;
34     Ветка FStringFormatArg::EType::StringLiteralANSI
35       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::StringAttribute(std::string(KVP.Value.StringLiteralANSIValue))
36       Выходит из ближайшего цикла или switch — break;
37     Ветка FStringFormatArg::EType::StringLiteralWIDE
38       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::StringAttribute(std::string(StringCast<ANSICHAR>(KVP.Value.StringLiteralWIDEValue).Get()))
39       Выходит из ближайшего цикла или switch — break;
40     Ветка FStringFormatArg::EType::StringLiteralUCS2
41       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::StringAttribute(std::string(StringCast<ANSICHAR>(KVP.Value.StringLiteralUCS2Value).Get()))
42       Выходит из ближайшего цикла или switch — break;
43     Ветка FStringFormatArg::EType::StringLiteralUTF8
44       Записывает в Attribute значение new OPENEXR_IMF_INTERNAL_NAMESPACE::StringAttribute(std::string(StringCast<ANSICHAR>(KVP.Value.StringLiteralUTF8Value).Get()))
45       Выходит из ближайшего цикла или switch — break;
47     Ветка FStringFormatArg::EType::UInt
48     Ветка default
49       Вызывает ensureMsgf(false, TEXT("Failed to add Metadata to EXR file, unsupported type."))
52   Если (Attribute)
54     Вызывает InHeader.insert(std::string(TCHAR_TO_ANSI(*KVP.Key)), *Attribute)
55     Операция — delete Attribute
```

<a id="sym-515326"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MovieRenderPipeline/Source/openexrRTTI/Private/OpenExrRTTIModule.cpp, строка 61 · prototype

```
IMPLEMENT_MODULE(FOpenExrRTTIModule,UEOpenExrRTTI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-515327"></a>

## IOpenExrRTTIModule::AddFileMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/openexrRTTI/Public/IOpenExrRTTIModule.h, строка 17 · prototype

```
void IOpenExrRTTIModule::AddFileMetadata(const TMap<FString,FStringFormatArg> & InMetadata,Imf::Header & InHeader)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-515328"></a>

## UE::MovieScene::FTextComponentTypes::Get

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Private/TextComponentTypes.cpp, строка 15 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTextComponentTypes * UE::MovieScene::FTextComponentTypes::Get()
```

AST · строки 15–23

```
17 Если (!GTextComponentTypes.IsValid())
19   Вызывает check(!GTextComponentTypesDestroyed)
20   Вызывает GTextComponentTypes.Reset(new FTextComponentTypes)
22 Возвращает GTextComponentTypes.Get()
```

<a id="sym-515329"></a>

## UE::MovieScene::FTextComponentTypes::Destroy

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Private/TextComponentTypes.cpp, строка 26 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::MovieScene::FTextComponentTypes::Destroy()
```

AST · строки 26–30

```
28 Вызывает GTextComponentTypes.Reset()
29 Записывает в GTextComponentTypesDestroyed значение true
```

<a id="sym-515330"></a>

## UE::MovieScene::FTextComponentTypes::Get

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 15 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTextComponentTypes * UE::MovieScene::FTextComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0516.md#sym-515328)

<a id="sym-515331"></a>

## UE::MovieScene::FTextComponentTypes::Destroy

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 18 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::MovieScene::FTextComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0516.md#sym-515329)

<a id="sym-515332"></a>

## UE::MovieScene::FTextComponentTypes::FTextComponentTypes

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::MovieScene::FTextComponentTypes::FTextComponentTypes()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515333"></a>

## UE::MovieScene::FTextComponentTypes::FTextComponentTypes

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 31 · prototype

```
UE::MovieScene::FTextComponentTypes::FTextComponentTypes(const FTextComponentTypes &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515334"></a>

## UE::MovieScene::FTextComponentTypes::FTextComponentTypes

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 32 · prototype

```
UE::MovieScene::FTextComponentTypes::FTextComponentTypes(FTextComponentTypes &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515335"></a>

## UE::MovieScene::FTextComponentTypes::operator =

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 33 · prototype

```
FTextComponentTypes & UE::MovieScene::FTextComponentTypes::operator =(const FTextComponentTypes &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-515336"></a>

## UE::MovieScene::FTextComponentTypes::operator =

Plugins/MovieScene/MovieSceneTextTrack/Source/MovieSceneTextTrack/Public/TextComponentTypes.h, строка 34 · prototype

```
FTextComponentTypes & UE::MovieScene::FTextComponentTypes::operator =(FTextComponentTypes &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-515337"></a>

## FMovieSceneDefaultReplayBrokerTicker::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 15 · prototype

```
FMovieSceneDefaultReplayBrokerTicker & FMovieSceneDefaultReplayBrokerTicker::Get(UWorld * World)
```

[Разбор связанной реализации](symbols-0516.md#sym-515345)

<a id="sym-515338"></a>

## FMovieSceneDefaultReplayBrokerTicker::Discard

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 16 · prototype

```
void FMovieSceneDefaultReplayBrokerTicker::Discard(UWorld * World)
```

[Разбор связанной реализации](symbols-0516.md#sym-515346)

<a id="sym-515339"></a>

## FMovieSceneDefaultReplayBrokerTicker::GetStatId

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 18 · function

```
TStatId FMovieSceneDefaultReplayBrokerTicker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMovieSceneDefaultReplayBrokerTicker, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMovieSceneDefaultReplayBrokerTicker, STATGROUP_Tickables)
```

<a id="sym-515340"></a>

## FMovieSceneDefaultReplayBrokerTicker::GetTickableTickType

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 19 · function

```
ETickableTickType FMovieSceneDefaultReplayBrokerTicker::GetTickableTickType() const
```

AST · строки 19–19

```
19 Возвращает ETickableTickType::Conditional
```

<a id="sym-515341"></a>

## FMovieSceneDefaultReplayBrokerTicker::IsTickable

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 20 · function

```
bool FMovieSceneDefaultReplayBrokerTicker::IsTickable() const
```

AST · строки 20–20

```
20 Возвращает bEnabled
```

<a id="sym-515342"></a>

## FMovieSceneDefaultReplayBrokerTicker::IsTickableWhenPaused

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 21 · function

```
bool FMovieSceneDefaultReplayBrokerTicker::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-515343"></a>

## FMovieSceneDefaultReplayBrokerTicker::Tick

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 22 · prototype

```
void FMovieSceneDefaultReplayBrokerTicker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515348)

<a id="sym-515344"></a>

## FMovieSceneDefaultReplayBrokerTicker::FMovieSceneDefaultReplayBrokerTicker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 27 · prototype

```
FMovieSceneDefaultReplayBrokerTicker::FMovieSceneDefaultReplayBrokerTicker()
```

[Разбор связанной реализации](symbols-0516.md#sym-515347)

<a id="sym-515345"></a>

## FMovieSceneDefaultReplayBrokerTicker::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 38 · function

```
FMovieSceneDefaultReplayBrokerTicker & FMovieSceneDefaultReplayBrokerTicker::Get(UWorld * World)
```

Границы Ctags · строки 38–44

```
40 Вызывает ensure(World != nullptr)
41 Вызывает ensure(Instance.World == nullptr || Instance.World == World)
42 Записывает в Instance.World значение World
43 Возвращает Instance
```

<a id="sym-515346"></a>

## FMovieSceneDefaultReplayBrokerTicker::Discard

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 46 · function

```
void FMovieSceneDefaultReplayBrokerTicker::Discard(UWorld * World)
```

AST · строки 46–51

```
48 Вызывает ensure(Instance.World == World)
49 Записывает в Instance.World значение nullptr
50 Записывает в Instance.bEnabled значение false
```

<a id="sym-515347"></a>

## FMovieSceneDefaultReplayBrokerTicker::FMovieSceneDefaultReplayBrokerTicker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 53 · function

```
FMovieSceneDefaultReplayBrokerTicker::FMovieSceneDefaultReplayBrokerTicker()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-515348"></a>

## FMovieSceneDefaultReplayBrokerTicker::Tick

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 57 · function

```
void FMovieSceneDefaultReplayBrokerTicker::Tick(float DeltaTime)
```

AST · строки 57–66

```
59 Если (ensure(World))
64   Вызывает World->GetWorldSettings()->SetTimeDilation(TimeDilation)
```

<a id="sym-515349"></a>

## FMovieSceneDefaultReplayBroker::FMovieSceneDefaultReplayBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 76 · function

```
FMovieSceneDefaultReplayBroker::FMovieSceneDefaultReplayBroker()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-515350"></a>

## FMovieSceneDefaultReplayBroker::SupportsWorld

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 79 · function

```
bool FMovieSceneDefaultReplayBroker::SupportsWorld(const UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-515351"></a>

## FMovieSceneDefaultReplayBroker::CanStartReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 80 · prototype

```
bool FMovieSceneDefaultReplayBroker::CanStartReplay(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515356)

<a id="sym-515352"></a>

## FMovieSceneDefaultReplayBroker::OnReplayStarted

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 81 · prototype

```
void FMovieSceneDefaultReplayBroker::OnReplayStarted(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515357)

<a id="sym-515353"></a>

## FMovieSceneDefaultReplayBroker::OnReplayPlay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 82 · prototype

```
void FMovieSceneDefaultReplayBroker::OnReplayPlay(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515358)

<a id="sym-515354"></a>

## FMovieSceneDefaultReplayBroker::OnReplayPause

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 83 · prototype

```
void FMovieSceneDefaultReplayBroker::OnReplayPause(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515359)

<a id="sym-515355"></a>

## FMovieSceneDefaultReplayBroker::OnReplayStopped

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 84 · prototype

```
void FMovieSceneDefaultReplayBroker::OnReplayStopped(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515360)

<a id="sym-515356"></a>

## FMovieSceneDefaultReplayBroker::CanStartReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 87 · function

```
bool FMovieSceneDefaultReplayBroker::CanStartReplay(const UWorld * InWorld) const
```

AST · строки 87–97

```
89 Если (APlayerController* PlayerController = InWorld->GetFirstPlayerController())
91   Если (ASpectatorPawn* SpectatorPawn = PlayerController->GetSpectatorPawn())
93     Возвращает true
96 Возвращает false
```

<a id="sym-515357"></a>

## FMovieSceneDefaultReplayBroker::OnReplayStarted

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 99 · function

```
void FMovieSceneDefaultReplayBroker::OnReplayStarted(UWorld * InWorld)
```

AST · строки 99–107

```
105 Объявляет — FMovieSceneDefaultReplayBrokerTicker& Ticker = FMovieSceneDefaultReplayBrokerTicker::Get(InWorld);
106 Записывает в Ticker.bEnabled значение true
```

<a id="sym-515358"></a>

## FMovieSceneDefaultReplayBroker::OnReplayPlay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 109 · function

```
void FMovieSceneDefaultReplayBroker::OnReplayPlay(UWorld * InWorld)
```

AST · строки 109–113

```
111 Объявляет — FMovieSceneDefaultReplayBrokerTicker& Ticker = FMovieSceneDefaultReplayBrokerTicker::Get(InWorld);
112 Записывает в Ticker.TimeDilation значение 1.f
```

<a id="sym-515359"></a>

## FMovieSceneDefaultReplayBroker::OnReplayPause

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 115 · function

```
void FMovieSceneDefaultReplayBroker::OnReplayPause(UWorld * InWorld)
```

AST · строки 115–119

```
117 Объявляет — FMovieSceneDefaultReplayBrokerTicker& Ticker = FMovieSceneDefaultReplayBrokerTicker::Get(InWorld);
118 Записывает в Ticker.TimeDilation значение 0.f
```

<a id="sym-515360"></a>

## FMovieSceneDefaultReplayBroker::OnReplayStopped

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 121 · function

```
void FMovieSceneDefaultReplayBroker::OnReplayStopped(UWorld * InWorld)
```

AST · строки 121–127

```
123 Вызывает FMovieSceneDefaultReplayBrokerTicker::Discard(InWorld)
126 Вызывает InWorld->GetWorldSettings()->SetTimeDilation(1.f)
```

<a id="sym-515361"></a>

## FMovieSceneReplayManager::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 129 · function

```
FMovieSceneReplayManager & FMovieSceneReplayManager::Get()
```

Границы Ctags · строки 129–133

```
131 Объявляет — static FMovieSceneReplayManager Instance;
132 Возвращает Instance
```

<a id="sym-515362"></a>

## FMovieSceneReplayManager::FMovieSceneReplayManager

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 135 · function

```
FMovieSceneReplayManager::FMovieSceneReplayManager()
```

AST · строки 135–138

```
137 Вызывает RegisterBroker<FMovieSceneDefaultReplayBroker>()
```

<a id="sym-515363"></a>

## FMovieSceneReplayManager::IsReplayArmed

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 140 · function

```
bool FMovieSceneReplayManager::IsReplayArmed() const
```

AST · строки 140–143

```
142 Возвращает bIsReplayArmed
```

<a id="sym-515364"></a>

## FMovieSceneReplayManager::ArmReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 145 · function

```
void FMovieSceneReplayManager::ArmReplay()
```

AST · строки 145–151

```
147 Если (ensure(!bIsReplayArmed))
149   Записывает в bIsReplayArmed значение true
```

<a id="sym-515365"></a>

## FMovieSceneReplayManager::DisarmReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 153 · function

```
void FMovieSceneReplayManager::DisarmReplay()
```

AST · строки 153–159

```
155 Если (ensure(bIsReplayArmed))
157   Записывает в bIsReplayArmed значение false
```

<a id="sym-515366"></a>

## FMovieSceneReplayManager::UnregisterBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 161 · function

```
bool FMovieSceneReplayManager::UnregisterBroker(FMovieSceneReplayBrokerHandle InHandle)
```

AST · строки 161–170

```
163 Если (ensure(Brokers.IsValidIndex(InHandle.Value)))
166   Вызывает Brokers.RemoveAt(InHandle.Value)
167   Возвращает true
169 Возвращает false
```

<a id="sym-515367"></a>

## FMovieSceneReplayManager::FindBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 172 · function

```
FMovieSceneReplayBroker * FMovieSceneReplayManager::FindBroker(const UWorld * InWorld) const
```

AST · строки 172–182

```
176 Объявляет — int32 Index = Brokers.FindLastByPredicate([InWorld](const TInlineValue<FMovieSceneReplayBroker>& It) { check(It.IsValid()); return It->SupportsWorld(InWorld); });
181 Возвращает (Index != INDEX_NONE) ? Brokers[Index].GetPtr() : nullptr
```

<a id="sym-515368"></a>

## FMovieSceneReplayManager::FindBroker::__anon64e94c4c0102

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/MovieSceneReplayManager.cpp, строка 177 · function

```
FMovieSceneReplayManager::FindBroker::__anon64e94c4c0102(const TInlineValue<FMovieSceneReplayBroker>& It)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [InWorld]
178 Вызывает check(It.IsValid())
179 Возвращает It->SupportsWorld(InWorld)
```

<a id="sym-515369"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/ReplayTracksModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ReplayTracks)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-515370"></a>

## UMovieSceneReplaySection::UMovieSceneReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Sections/MovieSceneReplaySection.cpp, строка 7 · function

```
UMovieSceneReplaySection::UMovieSceneReplaySection(const FObjectInitializer & ObjInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjInitializer)
9 Пустое тело функции.
```

<a id="sym-515371"></a>

## UMovieSceneReplaySection::ImportEntityImpl

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Sections/MovieSceneReplaySection.cpp, строка 12 · function

```
void UMovieSceneReplaySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 12–22

```
14 Объявляет — using namespace UE::MovieScene;
16 Объявляет — const FReplayComponentTypes* ReplayComponents = FReplayComponentTypes::Get();
18 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(ReplayComponents->Replay, this) )
```

<a id="sym-515372"></a>

## UE::MovieScene::FReplayComponentTypes::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 32 · function

```
FReplayComponentTypes * UE::MovieScene::FReplayComponentTypes::Get()
```

AST · строки 32–39

```
34 Если (!GReplayComponentTypes.IsValid())
36   Вызывает GReplayComponentTypes.Reset(new FReplayComponentTypes)
38 Возвращает GReplayComponentTypes.Get()
```

<a id="sym-515373"></a>

## UE::MovieScene::FReplayComponentTypes::FReplayComponentTypes

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 41 · function

```
UE::MovieScene::FReplayComponentTypes::FReplayComponentTypes()
```

AST · строки 41–50

```
43 Объявляет — using namespace UE::MovieScene;
45 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
47 Вызывает ComponentRegistry->NewComponentType(&Replay, TEXT("Replay"))
49 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(Replay)
```

<a id="sym-515374"></a>

## UMovieSceneReplaySystem::UMovieSceneReplaySystem

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 60 · function

```
UMovieSceneReplaySystem::UMovieSceneReplaySystem(const FObjectInitializer & ObjInit)
```

AST · строки 60–74

```
61 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
63 Объявляет — using namespace UE::MovieScene;
65 Объявляет — const FReplayComponentTypes* ReplayComponents = FReplayComponentTypes::Get();
66 Записывает в RelevantComponent значение ReplayComponents->Replay
68 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Evaluation
70 Если (HasAnyFlags(RF_ClassDefaultObject))
72   Вызывает DefineImplicitPrerequisite(UMovieSceneRootInstantiatorSystem::StaticClass(), GetClass())
```

<a id="sym-515375"></a>

## UMovieSceneReplaySystem::OnRun

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 76 · function

```
void UMovieSceneReplaySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 76–98

```
79 Объявляет — UWorld* OwningWorld = GetWorld();
80 Если (OwningWorld == nullptr || (OwningWorld->WorldType != EWorldType::Game && OwningWorld->WorldType != EWorldType::PIE))
82   Завершает вызов без значения
85 Объявляет — using namespace UE::MovieScene;
87 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
88 Объявляет — ESystemPhase CurrentPhase = Runner->GetCurrentPhase();
90 Если (CurrentPhase == ESystemPhase::Instantiation)
92   Вызывает OnRunInstantiation()
94 Иначе
94   Если (CurrentPhase == ESystemPhase::Evaluation)
96     Вызывает OnRunEvaluation()
```

<a id="sym-515376"></a>

## UMovieSceneReplaySystem::OnRunInstantiation

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 100 · function

```
void UMovieSceneReplaySystem::OnRunInstantiation()
```

AST · строки 100–189

```
102 Объявляет — using namespace UE::MovieScene;
104 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
105 Объявляет — const FReplayComponentTypes* ReplayComponents = FReplayComponentTypes::Get();
108 Объявляет — FReplayInfo PreviousReplayInfo;
109 Если (CurrentReplayInfos.Num() > 0)
111   Записывает в PreviousReplayInfo значение CurrentReplayInfos[0]
115 Объявляет — auto RemoveOldReplayInfos = [this](const FInstanceHandle& InstanceHandle, const FReplayComponentData& ReplayData) { if (ReplayData.Section != nullptr) { const FReplayInfo Key{ ReplayData.Section, InstanceHandle }; const int32 Removed = CurrentReplayInfos.RemoveSingle(Key); ensure(Removed == 1); } };
125 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(ReplayComponents->Replay) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, RemoveOldReplayInfos)
131 Объявляет — auto AddNewReplayInfos = [this](const FInstanceHandle& InstanceHandle, const FReplayComponentData& ReplayData) { if (ReplayData.Section != nullptr) { const FReplayInfo Key{ ReplayData.Section, InstanceHandle }; CurrentReplayInfos.Add(Key); } };
140 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(ReplayComponents->Replay) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, AddNewReplayInfos)
147 Объявляет — FReplayInfo NewReplayInfo;
148 Если (CurrentReplayInfos.Num() > 0)
150   Записывает в NewReplayInfo значение CurrentReplayInfos[0]
154 Если (PreviousReplayInfo.IsValid() && (NewReplayInfo != PreviousReplayInfo))
156   Если (bReplayActive)
158     Вызывает StopReplay(PreviousReplayInfo)
166 Если (NewReplayInfo.IsValid() && (NewReplayInfo != PreviousReplayInfo))
168   Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
169   Если (Manager.GetReplayStatus() == EMovieSceneReplayStatus::Loading)
173     Записывает в bReplayActive значение true
176     Записывает в Manager.ReplayStatus значение EMovieSceneReplayStatus::Playing
178   Иначе
178     Если (Manager.IsReplayArmed())
180       Вызывает StartReplay(NewReplayInfo)
185 Если (ShowFlagMotionBlur == nullptr)
187   Записывает в ShowFlagMotionBlur значение IConsoleManager::Get().FindConsoleVariable(TEXT("showflag.motionblur"))
```

<a id="sym-515377"></a>

## UMovieSceneReplaySystem::OnRunInstantiation::__anon40a4ddbd0102

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 116 · function

```
UMovieSceneReplaySystem::OnRunInstantiation::__anon40a4ddbd0102(const FInstanceHandle& InstanceHandle, const FReplayComponentData& ReplayData)
```

Лямбда AST · строки 116–123

```
115 Захват лямбды — [this]
117 Если (ReplayData.Section != nullptr)
119   Объявляет — const FReplayInfo Key{ ReplayData.Section, InstanceHandle };
120   Объявляет — const int32 Removed = CurrentReplayInfos.RemoveSingle(Key);
121   Вызывает ensure(Removed == 1)
```

<a id="sym-515378"></a>

## UMovieSceneReplaySystem::OnRunInstantiation::__anon40a4ddbd0202

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 132 · function

```
UMovieSceneReplaySystem::OnRunInstantiation::__anon40a4ddbd0202(const FInstanceHandle& InstanceHandle, const FReplayComponentData& ReplayData)
```

Лямбда AST · строки 132–138

```
131 Захват лямбды — [this]
133 Если (ReplayData.Section != nullptr)
135   Объявляет — const FReplayInfo Key{ ReplayData.Section, InstanceHandle };
136   Вызывает CurrentReplayInfos.Add(Key)
```

<a id="sym-515379"></a>

## UMovieSceneReplaySystem::OnRunEvaluation

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 191 · function

```
void UMovieSceneReplaySystem::OnRunEvaluation()
```

AST · строки 191–320

```
193 Объявляет — using namespace UE::MovieScene;
196 Если (CurrentReplayInfos.Num() == 0)
198   Завершает вызов без значения
200 Если (!ensure(CurrentReplayInfos[0].IsValid()))
202   Завершает вызов без значения
206 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
207 Если (Manager.ReplayStatus == EMovieSceneReplayStatus::Loading)
209   Завершает вызов без значения
214 Объявляет — const FReplayInfo& ActiveReplayInfo = CurrentReplayInfos[0];
215 Если (!Manager.IsReplayArmed() && bReplayActive)
217   Вызывает StopReplay(ActiveReplayInfo)
218   Завершает вызов без значения
220 Иначе
220   Если (Manager.IsReplayArmed() && !bReplayActive)
222     Вызывает StartReplay(ActiveReplayInfo)
223     Завершает вызов без значения
226 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
227 Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(ActiveReplayInfo.InstanceHandle);
229 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
230 Объявляет — const FMovieSceneContext& Context = Instance.GetContext();
232 Объявляет — UWorld* World = SharedPlaybackState->GetPlaybackContext()->GetWorld();
233 Объявляет — UDemoNetDriver* DemoNetDriver = World->GetDemoNetDriver();
235 Если (DemoNetDriver)
237   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
238   Объявляет — FMovieSceneReplayBroker* Broker = Manager.FindBroker(World);
240   Объявляет — const bool bIsInit = bNeedsInit;
241   Если (bNeedsInit)
245     Записывает в bNeedsInit значение false
246     Вызывает Broker->OnReplayStarted(World)
250   Объявляет — const EMovieScenePlayerStatus::Type CurrentPlayerStatus = Context.GetStatus();
252   Объявляет — const bool bIsPlaying = (CurrentPlayerStatus == EMovieScenePlayerStatus::Playing);
253   Объявляет — const bool bWasPlaying = (PreviousPlayerStatus == EMovieScenePlayerStatus::Playing);
255   Объявляет — const bool bIsPaused = ( CurrentPlayerStatus == EMovieScenePlayerStatus::Paused || CurrentPlayerStatus == EMovieScenePlayerStatus::Stopped);
258   Объявляет — const bool bWasPaused = ( PreviousPlayerStatus == EMovieScenePlayerStatus::Paused || PreviousPlayerStatus == EMovieScenePlayerStatus::Stopped);
262   Если (bIsInit || (bIsPaused && !bWasPaused))
265     Вызывает WorldSettings->SetTimeDilation(0.f)
266     Вызывает Broker->OnReplayPause(World)
268   Иначе
268     Если (bIsPlaying && !bWasPlaying)
271       Вызывает WorldSettings->SetTimeDilation(1.f)
272       Вызывает WorldSettings->SetPauserPlayerState(nullptr)
273       Вызывает Broker->OnReplayPlay(World)
276   Записывает в PreviousPlayerStatus значение CurrentPlayerStatus
279   Объявляет — const FFrameNumber SectionStartTime = ActiveReplayInfo.Section->GetTrueRange().GetLowerBoundValue();
280   Объявляет — const FFrameTime CurrentReplayTime = Context.GetTime() - SectionStartTime;
281   Объявляет — const float CurrentReplayTimeInSeconds = Context.GetFrameRate().AsSeconds(CurrentReplayTime);
283   Объявляет — const bool bIsScrubbing = Context.HasJumped() || (CurrentPlayerStatus == EMovieScenePlayerStatus::Scrubbing) || (CurrentPlayerStatus == EMovieScenePlayerStatus::Jumping) || (CurrentPlayerStatus == EMovieScenePlayerStatus::Stepping);
288   Если (bIsScrubbing || bIsPaused)
291     Вызывает DemoNetDriver->GotoTimeInSeconds(CurrentReplayTimeInSeconds)
292     Вызывает Broker->OnGoToTime(World, CurrentReplayTimeInSeconds)
294   Иначе
294     Если (bIsPlaying)
297       Вызывает DemoNetDriver->SetDemoCurrentTime(CurrentReplayTimeInSeconds)
301   Если (ShowFlagMotionBlur)
303     Объявляет — int32 ShowMotionBlur = bIsPlaying ? 1 : 0;
304     Вызывает ShowFlagMotionBlur->Set(ShowMotionBlur)
308   Если (APlayerController* PlayerController = World->GetFirstPlayerController())
310     Если (ASpectatorPawn* SpectatorPawn = PlayerController->GetSpectatorPawn())
312       Если (USpectatorPawnMovement* SpectatorPawnMovement = Cast<USpectatorPawnMovement>(SpectatorPawn->GetMovementComponent()))
314         Записывает в SpectatorPawnMovement->bIgnoreTimeDilation значение true
```

<a id="sym-515380"></a>

## UMovieSceneReplaySystem::StartReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 322 · function

```
void UMovieSceneReplaySystem::StartReplay(const FReplayInfo & ReplayInfo)
```

AST · строки 322–379

```
324 Объявляет — using namespace UE::MovieScene;
326 Если (!ensure(ReplayInfo.IsValid()))
328   Завершает вызов без значения
331 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
332 Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(ReplayInfo.InstanceHandle);
333 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
334 Объявляет — const FMovieSceneContext Context = Instance.GetContext();
335 Объявляет — UWorld* World = SharedPlaybackState->GetPlaybackContext()->GetWorld();
337 Объявляет — UDemoNetDriver* DemoNetDriver = World->GetDemoNetDriver();
338 Если (!ensure(DemoNetDriver == nullptr))
341   Завершает вызов без значения
343 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
344 Если (!ensure(GameInstance != nullptr))
347   Завершает вызов без значения
352 Вызывает World->GetTimerManager().SetTimerForNextTick([this, World, ReplayInfo]() { check(ReplayInfo.IsValid()); const FString ReplayName = ReplayInfo.Section->ReplayName; World->GetGameInstance()->PlayReplay(ReplayName, nullptr, TArray<FString>()); })
360 Если (!PreLoadMapHandle.IsValid())
362   Записывает в PreLoadMapHandle значение FCoreUObjectDelegates::PreLoadMap.AddStatic(UMovieSceneReplaySystem::OnPreLoadMap, SharedPlaybackState)
364 Если (!PostLoadMapHandle.IsValid())
366   Записывает в PostLoadMapHandle значение FCoreUObjectDelegates::PostLoadMapWithWorld.AddStatic(UMovieSceneReplaySystem::OnPostLoadMap, SharedPlaybackState, Context)
368 Если (!EndPlayMapHandle.IsValid())
370   Записывает в EndPlayMapHandle значение FGameDelegates::Get().GetEndPlayMapDelegate().AddStatic(UMovieSceneReplaySystem::OnEndPlayMap)
374 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
375 Записывает в Manager.ReplayStatus значение EMovieSceneReplayStatus::Loading
377 Записывает в bReplayActive значение true
378 Записывает в bNeedsInit значение true
```

<a id="sym-515381"></a>

## UMovieSceneReplaySystem::StartReplay::__anon40a4ddbd0302

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 353 · function

```
UMovieSceneReplaySystem::StartReplay::__anon40a4ddbd0302()
```

Лямбда AST · строки 353–357

```
352 Захват лямбды — [this, World, ReplayInfo]
354 Вызывает check(ReplayInfo.IsValid())
355 Объявляет — const FString ReplayName = ReplayInfo.Section->ReplayName;
356 Вызывает World->GetGameInstance()->PlayReplay(ReplayName, nullptr, TArray<FString>())
```

<a id="sym-515382"></a>

## UMovieSceneReplaySystem::StopReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 381 · function

```
void UMovieSceneReplaySystem::StopReplay(const FReplayInfo & ReplayInfo)
```

AST · строки 381–411

```
383 Объявляет — using namespace UE::MovieScene;
385 Если (!ensure(ReplayInfo.IsValid() && bReplayActive))
387   Завершает вызов без значения
390 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
391 Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(ReplayInfo.InstanceHandle);
392 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
393 Объявляет — UWorld* World = SharedPlaybackState->GetPlaybackContext()->GetWorld();
394 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
395 Объявляет — UReplaySubsystem* ReplaySubsystem = GameInstance ? GameInstance->GetSubsystem<UReplaySubsystem>() : nullptr;
396 Если (ReplaySubsystem != nullptr)
398   Записывает в ReplaySubsystem->bLoadDefaultMapOnStop значение false
400   Вызывает World->GetTimerManager().SetTimerForNextTick([ReplaySubsystem]() { ReplaySubsystem->StopReplay(); })
406 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
407 Записывает в Manager.ReplayStatus значение EMovieSceneReplayStatus::Stopped
408 Вызывает Manager.FindBroker(World)->OnReplayStopped(World)
410 Записывает в bReplayActive значение false
```

<a id="sym-515383"></a>

## UMovieSceneReplaySystem::StopReplay::__anon40a4ddbd0402

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 401 · function

```
UMovieSceneReplaySystem::StopReplay::__anon40a4ddbd0402()
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [ReplaySubsystem]
402 Вызывает ReplaySubsystem->StopReplay()
```

<a id="sym-515384"></a>

## UMovieSceneReplaySystem::OnPreLoadMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 413 · function

```
void UMovieSceneReplaySystem::OnPreLoadMap(const FString & MapName,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 413–429

```
415 Вызывает FCoreUObjectDelegates::PreLoadMap.Remove(PreLoadMapHandle)
416 Вызывает PreLoadMapHandle.Reset()
424 Если (FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>())
426   Вызывает SpawnRegister->ForgetExternallyOwnedSpawnedObjects(SharedPlaybackState)
427   Вызывает SpawnRegister->CleanUp(SharedPlaybackState)
```

<a id="sym-515385"></a>

## UMovieSceneReplaySystem::OnPostLoadMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 431 · function

```
void UMovieSceneReplaySystem::OnPostLoadMap(UWorld * World,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,FMovieSceneContext LastContext)
```

AST · строки 431–456

```
433 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.Remove(PostLoadMapHandle)
434 Вызывает PostLoadMapHandle.Reset()
438 Вызывает World->GetTimerManager().SetTimer(ReEvaluateHandle, [World, SharedPlaybackState, LastContext]() { FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get(); FMovieSceneReplayBroker* Broker = Manager.FindBroker(World); if (Broker->CanStartReplay(World)) { World->GetTimerManager().ClearTimer(ReEvaluateHandle); // Re-evaluate synchronously. if (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner()) { Runner->QueueUpdate(LastContext, SharedPlaybackState->GetRootInstanceHandle()); Runner->Flush(); } } }, 0.1f, true)
```

<a id="sym-515386"></a>

## UMovieSceneReplaySystem::OnPostLoadMap::__anon40a4ddbd0502

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 439 · function

```
UMovieSceneReplaySystem::OnPostLoadMap::__anon40a4ddbd0502()
```

Лямбда AST · строки 439–453

```
438 Захват лямбды — [World, SharedPlaybackState, LastContext]
440 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
441 Объявляет — FMovieSceneReplayBroker* Broker = Manager.FindBroker(World);
442 Если (Broker->CanStartReplay(World))
444   Вызывает World->GetTimerManager().ClearTimer(ReEvaluateHandle)
447   Если (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner())
449     Вызывает Runner->QueueUpdate(LastContext, SharedPlaybackState->GetRootInstanceHandle())
450     Вызывает Runner->Flush()
```

<a id="sym-515387"></a>

## UMovieSceneReplaySystem::OnEndPlayMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 458 · function

```
void UMovieSceneReplaySystem::OnEndPlayMap()
```

AST · строки 458–470

```
460 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().Remove(EndPlayMapHandle)
461 Вызывает EndPlayMapHandle.Reset()
465 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
466 Если (Manager.IsReplayArmed())
468   Вызывает Manager.DisarmReplay()
```

<a id="sym-515388"></a>

## UMovieSceneReplaySystem::FReplayInfo::IsValid

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.cpp, строка 472 · function

```
bool UMovieSceneReplaySystem::FReplayInfo::IsValid() const
```

Границы Ctags · строки 472–475

```
474 Возвращает Section != nullptr && !Section->ReplayName.IsEmpty() && InstanceHandle.IsValid()
```

<a id="sym-515389"></a>

## UE::MovieScene::FReplayComponentData::FReplayComponentData

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 26 · function

```
UE::MovieScene::FReplayComponentData::FReplayComponentData()
```

AST · строки 26–26

```
26 Инициализирует — : Section(nullptr)
26 Пустое тело функции.
```

<a id="sym-515390"></a>

## UE::MovieScene::FReplayComponentData::FReplayComponentData

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 27 · function

```
UE::MovieScene::FReplayComponentData::FReplayComponentData(const UMovieSceneReplaySection * InSection)
```

AST · строки 27–27

```
27 Инициализирует — : Section(InSection)
27 Пустое тело функции.
```

<a id="sym-515391"></a>

## UE::MovieScene::FReplayComponentTypes::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 35 · prototype

```
FReplayComponentTypes * UE::MovieScene::FReplayComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0516.md#sym-515372)

<a id="sym-515392"></a>

## UE::MovieScene::FReplayComponentTypes::FReplayComponentTypes

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 40 · prototype

```
UE::MovieScene::FReplayComponentTypes::FReplayComponentTypes()
```

[Разбор связанной реализации](symbols-0516.md#sym-515373)

<a id="sym-515393"></a>

## UMovieSceneReplaySystem::UMovieSceneReplaySystem

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 52 · prototype

```
UMovieSceneReplaySystem::UMovieSceneReplaySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0516.md#sym-515374)

<a id="sym-515394"></a>

## UMovieSceneReplaySystem::OnRun

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 55 · prototype

```
void UMovieSceneReplaySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0516.md#sym-515375)

<a id="sym-515395"></a>

## UMovieSceneReplaySystem::OnRunInstantiation

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 57 · prototype

```
void UMovieSceneReplaySystem::OnRunInstantiation()
```

[Разбор связанной реализации](symbols-0516.md#sym-515376)

<a id="sym-515396"></a>

## UMovieSceneReplaySystem::OnRunEvaluation

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 58 · prototype

```
void UMovieSceneReplaySystem::OnRunEvaluation()
```

[Разбор связанной реализации](symbols-0516.md#sym-515379)

<a id="sym-515397"></a>

## UMovieSceneReplaySystem::FReplayInfo::IsValid

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 67 · prototype

```
bool UMovieSceneReplaySystem::FReplayInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515388)

<a id="sym-515398"></a>

## UMovieSceneReplaySystem::operator ==

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 69 · function

```
bool UMovieSceneReplaySystem::operator ==(const FReplayInfo & A,const FReplayInfo & B)
```

AST · строки 69–72

```
71 Возвращает A.Section == B.Section && A.InstanceHandle == B.InstanceHandle
```

<a id="sym-515399"></a>

## UMovieSceneReplaySystem::operator !=

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 73 · function

```
bool UMovieSceneReplaySystem::operator !=(const FReplayInfo & A,const FReplayInfo & B)
```

AST · строки 73–76

```
75 Возвращает A.Section != B.Section || A.InstanceHandle != B.InstanceHandle
```

<a id="sym-515400"></a>

## UMovieSceneReplaySystem::StartReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 79 · prototype

```
void UMovieSceneReplaySystem::StartReplay(const FReplayInfo & ReplayInfo)
```

[Разбор связанной реализации](symbols-0516.md#sym-515380)

<a id="sym-515401"></a>

## UMovieSceneReplaySystem::StopReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 80 · prototype

```
void UMovieSceneReplaySystem::StopReplay(const FReplayInfo & ReplayInfo)
```

[Разбор связанной реализации](symbols-0516.md#sym-515382)

<a id="sym-515402"></a>

## UMovieSceneReplaySystem::OnPreLoadMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 97 · prototype

```
void UMovieSceneReplaySystem::OnPreLoadMap(const FString & MapName,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0516.md#sym-515384)

Комментарий исходника

```
Handlers for replay events. These are all static because they happen across level reloads,
which mean that the current object may have been wiped out and re-created, so we can't rely
on any instance data.
```

<a id="sym-515403"></a>

## UMovieSceneReplaySystem::OnPostLoadMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 98 · prototype

```
void UMovieSceneReplaySystem::OnPostLoadMap(UWorld * World,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,FMovieSceneContext LastContext)
```

[Разбор связанной реализации](symbols-0516.md#sym-515385)

<a id="sym-515404"></a>

## UMovieSceneReplaySystem::OnEndPlayMap

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Systems/MovieSceneReplaySystem.h, строка 99 · prototype

```
void UMovieSceneReplaySystem::OnEndPlayMap()
```

[Разбор связанной реализации](symbols-0516.md#sym-515387)

<a id="sym-515405"></a>

## UMovieSceneReplayTrack::UMovieSceneReplayTrack

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 9 · function

```
UMovieSceneReplayTrack::UMovieSceneReplayTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
```

<a id="sym-515406"></a>

## UMovieSceneReplayTrack::AddSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 15 · function

```
void UMovieSceneReplayTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 15–21

```
17 Если (UMovieSceneReplaySection* ReplaySection = Cast<UMovieSceneReplaySection>(&Section))
19   Вызывает Sections.Add(ReplaySection)
```

<a id="sym-515407"></a>

## UMovieSceneReplayTrack::SupportsType

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 23 · function

```
bool UMovieSceneReplayTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 23–26

```
25 Возвращает SectionClass == UMovieSceneReplaySection::StaticClass()
```

<a id="sym-515408"></a>

## UMovieSceneReplayTrack::CreateNewSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 28 · function

```
UMovieSceneSection * UMovieSceneReplayTrack::CreateNewSection()
```

AST · строки 28–31

```
30 Возвращает NewObject<UMovieSceneReplaySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-515409"></a>

## UMovieSceneReplayTrack::GetAllSections

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 33 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneReplayTrack::GetAllSections() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Sections
```

<a id="sym-515410"></a>

## UMovieSceneReplayTrack::HasSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 38 · function

```
bool UMovieSceneReplayTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Sections.Contains(&Section)
```

<a id="sym-515411"></a>

## UMovieSceneReplayTrack::IsEmpty

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 44 · function

```
bool UMovieSceneReplayTrack::IsEmpty() const
```

AST · строки 44–47

```
46 Возвращает Sections.Num() == 0
```

<a id="sym-515412"></a>

## UMovieSceneReplayTrack::RemoveSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 49 · function

```
void UMovieSceneReplayTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Sections.Remove(&Section)
```

<a id="sym-515413"></a>

## UMovieSceneReplayTrack::RemoveSectionAt

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 54 · function

```
void UMovieSceneReplayTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-515414"></a>

## UMovieSceneReplayTrack::RemoveAllAnimationData

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 59 · function

```
void UMovieSceneReplayTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Sections.Empty()
```

<a id="sym-515415"></a>

## UMovieSceneReplayTrack::AddNewReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 64 · function

```
UMovieSceneReplaySection * UMovieSceneReplayTrack::AddNewReplaySection(FFrameNumber KeyTime)
```

AST · строки 64–75

```
66 Объявляет — UMovieSceneReplaySection* NewSection = Cast<UMovieSceneReplaySection>(CreateNewSection());
68 Объявляет — const UMovieScene* OwnerScene = GetTypedOuter<UMovieScene>();
69 Объявляет — const TRange<FFrameNumber> PlaybackRange = OwnerScene->GetPlaybackRange();
70 Вызывает NewSection->InitialPlacement(Sections, KeyTime, PlaybackRange.Size<FFrameNumber>().Value, false)
72 Вызывает AddSection(*NewSection)
74 Возвращает NewSection
```

<a id="sym-515416"></a>

## UMovieSceneReplayTrack::GetDisplayName

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Private/Tracks/MovieSceneReplayTrack.cpp, строка 79 · function

```
FText UMovieSceneReplayTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Replay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("TrackName", "Replay")
```

<a id="sym-515417"></a>

## FMovieSceneReplayBroker::~FMovieSceneReplayBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 17 · function

```
FMovieSceneReplayBroker::~FMovieSceneReplayBroker()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-515418"></a>

## FMovieSceneReplayBroker::SupportsWorld

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 19 · function

```
bool FMovieSceneReplayBroker::SupportsWorld(const UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-515419"></a>

## FMovieSceneReplayBroker::CanStartReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 21 · function

```
bool FMovieSceneReplayBroker::CanStartReplay(const UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-515420"></a>

## FMovieSceneReplayBroker::OnReplayStarted

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 22 · function

```
void FMovieSceneReplayBroker::OnReplayStarted(UWorld * InWorld)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-515421"></a>

## FMovieSceneReplayBroker::OnGoToTime

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 24 · function

```
void FMovieSceneReplayBroker::OnGoToTime(UWorld * InWorld,float TimeInSeconds)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-515422"></a>

## FMovieSceneReplayBroker::OnReplayPlay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 25 · function

```
void FMovieSceneReplayBroker::OnReplayPlay(UWorld * InWorld)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-515423"></a>

## FMovieSceneReplayBroker::OnReplayPause

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 26 · function

```
void FMovieSceneReplayBroker::OnReplayPause(UWorld * InWorld)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-515424"></a>

## FMovieSceneReplayBroker::OnReplayStopped

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 28 · function

```
void FMovieSceneReplayBroker::OnReplayStopped(UWorld * InWorld)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-515425"></a>

## FMovieSceneReplayManager::Get

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 56 · prototype

```
FMovieSceneReplayManager & FMovieSceneReplayManager::Get()
```

[Разбор связанной реализации](symbols-0516.md#sym-515361)

Комментарий исходника

```
Gets the global replay manager.
```

<a id="sym-515426"></a>

## FMovieSceneReplayManager::IsReplayArmed

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 59 · prototype

```
bool FMovieSceneReplayManager::IsReplayArmed() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515363)

Комментарий исходника

```
Returns whether replay is armed.
```

<a id="sym-515427"></a>

## FMovieSceneReplayManager::ArmReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 61 · prototype

```
void FMovieSceneReplayManager::ArmReplay()
```

[Разбор связанной реализации](symbols-0516.md#sym-515364)

Комментарий исходника

```
Arms replay, i.e. indicates that it's ready to start.
```

<a id="sym-515428"></a>

## FMovieSceneReplayManager::DisarmReplay

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 63 · prototype

```
void FMovieSceneReplayManager::DisarmReplay()
```

[Разбор связанной реализации](symbols-0516.md#sym-515365)

Комментарий исходника

```
Disarms replay, i.e. indicates that it's not ready anymore, or should be stopped if currently playing.
```

<a id="sym-515429"></a>

## FMovieSceneReplayManager::GetReplayStatus

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 66 · function

```
EMovieSceneReplayStatus FMovieSceneReplayManager::GetReplayStatus() const
```

AST · строки 66–66

```
66 Возвращает ReplayStatus
```

<a id="sym-515430"></a>

## FMovieSceneReplayManager::RegisterBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 70 · function

```
FMovieSceneReplayBrokerHandle FMovieSceneReplayManager::RegisterBroker(Args &&...ArgList)
```

AST · строки 70–74

```
72 Объявляет — int32 Index = Brokers.Emplace(BrokerClass(Forward<Args>(ArgList)...));
73 Возвращает FMovieSceneReplayBrokerHandle{ Index }
```

<a id="sym-515431"></a>

## FMovieSceneReplayManager::UnregisterBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 77 · prototype

```
bool FMovieSceneReplayManager::UnregisterBroker(FMovieSceneReplayBrokerHandle InHandle)
```

[Разбор связанной реализации](symbols-0516.md#sym-515366)

Комментарий исходника

```
Unregisters an existing broker.
```

<a id="sym-515432"></a>

## FMovieSceneReplayManager::FindBroker

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 80 · prototype

```
FMovieSceneReplayBroker * FMovieSceneReplayManager::FindBroker(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515367)

Комментарий исходника

```
Finds the broker appropriate for a given world.
```

<a id="sym-515433"></a>

## FMovieSceneReplayManager::FMovieSceneReplayManager

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 83 · prototype

```
FMovieSceneReplayManager::FMovieSceneReplayManager()
```

[Разбор связанной реализации](symbols-0516.md#sym-515362)

<a id="sym-515434"></a>

## FMovieSceneReplayManager::FMovieSceneReplayManager

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 84 · prototype

```
FMovieSceneReplayManager::FMovieSceneReplayManager(const FMovieSceneReplayManager &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-515435"></a>

## FMovieSceneReplayManager::operator =

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/MovieSceneReplayManager.h, строка 85 · prototype

```
FMovieSceneReplayManager & FMovieSceneReplayManager::operator =(const FMovieSceneReplayManager & In)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-515436"></a>

## UMovieSceneReplaySection::UMovieSceneReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Sections/MovieSceneReplaySection.h, строка 21 · prototype

```
UMovieSceneReplaySection::UMovieSceneReplaySection(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-0516.md#sym-515370)

<a id="sym-515437"></a>

## UMovieSceneReplaySection::ImportEntityImpl

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Sections/MovieSceneReplaySection.h, строка 25 · prototype

```
void UMovieSceneReplaySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0516.md#sym-515371)

<a id="sym-515438"></a>

## UMovieSceneReplayTrack::UMovieSceneReplayTrack

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 20 · prototype

```
UMovieSceneReplayTrack::UMovieSceneReplayTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0516.md#sym-515405)

<a id="sym-515439"></a>

## UMovieSceneReplayTrack::AddNewReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 22 · prototype

```
UMovieSceneReplaySection * UMovieSceneReplayTrack::AddNewReplaySection(FFrameNumber KeyTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515415)

<a id="sym-515440"></a>

## UMovieSceneReplayTrack::AddSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 25 · prototype

```
void UMovieSceneReplayTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515406)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-515441"></a>

## UMovieSceneReplayTrack::SupportsType

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 26 · prototype

```
bool UMovieSceneReplayTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515407)

<a id="sym-515442"></a>

## UMovieSceneReplayTrack::CreateNewSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 27 · prototype

```
UMovieSceneSection * UMovieSceneReplayTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0516.md#sym-515408)

<a id="sym-515443"></a>

## UMovieSceneReplayTrack::GetAllSections

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 28 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneReplayTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515409)

<a id="sym-515444"></a>

## UMovieSceneReplayTrack::HasSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 29 · prototype

```
bool UMovieSceneReplayTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515410)

<a id="sym-515445"></a>

## UMovieSceneReplayTrack::IsEmpty

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 30 · prototype

```
bool UMovieSceneReplayTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515411)

<a id="sym-515446"></a>

## UMovieSceneReplayTrack::RemoveSection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 31 · prototype

```
void UMovieSceneReplayTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515412)

<a id="sym-515447"></a>

## UMovieSceneReplayTrack::RemoveSectionAt

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 32 · prototype

```
void UMovieSceneReplayTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515413)

<a id="sym-515448"></a>

## UMovieSceneReplayTrack::RemoveAllAnimationData

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 33 · prototype

```
void UMovieSceneReplayTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0516.md#sym-515414)

<a id="sym-515449"></a>

## UMovieSceneReplayTrack::GetDisplayName

Plugins/MovieScene/ReplayTracks/Source/ReplayTracks/Public/Tracks/MovieSceneReplayTrack.h, строка 36 · prototype

```
FText UMovieSceneReplayTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515416)

<a id="sym-515450"></a>

## UReplayTracksCameraModifier::SetLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 14 · function

```
void UReplayTracksCameraModifier::SetLockedActor(AActor * InLockedActor)
```

Выполняет присваивание LockedActor из InLockedActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в LockedActor значение InLockedActor
```

<a id="sym-515451"></a>

## UReplayTracksCameraModifier::ModifyCamera

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 19 · function

```
void UReplayTracksCameraModifier::ModifyCamera(float DeltaTime,FVector ViewLocation,FRotator ViewRotation,float FOV,FVector & NewViewLocation,FRotator & NewViewRotation,float & NewFOV)
```

AST · строки 19–35

```
22 Если (AActor* Actor = LockedActor.Get())
24   Объявляет — FMinimalViewInfo ViewInfo;
25   Записывает в ViewInfo.Location значение ViewLocation
26   Записывает в ViewInfo.Rotation значение ViewRotation
27   Записывает в ViewInfo.FOV значение FOV
29   Вызывает Actor->CalcCamera(DeltaTime, ViewInfo)
33   Записывает в NewFOV значение ViewInfo.FOV
```

<a id="sym-515452"></a>

## UReplayTracksCameraModifier::ModifyPostProcess

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 37 · function

```
void UReplayTracksCameraModifier::ModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

AST · строки 37–47

```
39 Если (AActor* Actor = LockedActor.Get())
41   Если (UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromActor(Actor))
43     Записывает в PostProcessSettings значение CameraComponent->PostProcessSettings
44     Записывает в PostProcessBlendWeight значение CameraComponent->PostProcessBlendWeight
```

<a id="sym-515453"></a>

## FReplayTracksEditorModule::FReplayTracksEditorModule

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 55 · function

```
FReplayTracksEditorModule::FReplayTracksEditorModule()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-515454"></a>

## FReplayTracksEditorModule::StartupModule

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 59 · function

```
void FReplayTracksEditorModule::StartupModule()
```

Передаёт управление RegisterTrackEditors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает RegisterTrackEditors()
```

<a id="sym-515455"></a>

## FReplayTracksEditorModule::ShutdownModule

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 64 · function

```
void FReplayTracksEditorModule::ShutdownModule()
```

Передаёт управление UnregisterTrackEditors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает UnregisterTrackEditors()
```

<a id="sym-515456"></a>

## FReplayTracksEditorModule::SetLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 69 · function

```
void FReplayTracksEditorModule::SetLockedActor(UWorld * World,AActor * LockedActor)
```

AST · строки 69–88

```
71 Объявляет — APlayerController* PlayerController = World->GetFirstPlayerController();
73 Если (LockedActor)
75   Если (!LockedActorCameraModifier.IsValid())
77     Записывает в LockedActorCameraModifier значение CastChecked<UReplayTracksCameraModifier>(PlayerController->PlayerCameraManager->AddNewCameraModifier(UReplayTracksCameraModifier::StaticClass()))
79   Вызывает LockedActorCameraModifier->SetLockedActor(LockedActor)
81 Иначе
83   Если (LockedActorCameraModifier.IsValid())
85     Вызывает LockedActorCameraModifier->SetLockedActor(nullptr)
```

<a id="sym-515457"></a>

## FReplayTracksEditorModule::RegisterTrackEditors

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 91 · function

```
void FReplayTracksEditorModule::RegisterTrackEditors()
```

AST · строки 91–95

```
93 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
94 Записывает в ReplayTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FReplayTrackEditor::CreateTrackEditor))
```

<a id="sym-515458"></a>

## FReplayTracksEditorModule::UnregisterTrackEditors

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 97 · function

```
void FReplayTracksEditorModule::UnregisterTrackEditors()
```

AST · строки 97–104

```
99 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
100 Если (SequencerModule)
102   Вызывает SequencerModule->UnRegisterTrackEditor(ReplayTrackCreateEditorHandle)
```

<a id="sym-515459"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.cpp, строка 111 · prototype

```
IMPLEMENT_MODULE(FReplayTracksEditorModule,ReplayTracksEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-515460"></a>

## UReplayTracksCameraModifier::SetLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.h, строка 19 · prototype

```
void UReplayTracksCameraModifier::SetLockedActor(AActor * InLockedActor)
```

[Разбор связанной реализации](symbols-0516.md#sym-515450)

<a id="sym-515461"></a>

## UReplayTracksCameraModifier::ModifyCamera

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.h, строка 22 · prototype

```
void UReplayTracksCameraModifier::ModifyCamera(float DeltaTime,FVector ViewLocation,FRotator ViewRotation,float FOV,FVector & NewViewLocation,FRotator & NewViewRotation,float & NewFOV)
```

[Разбор связанной реализации](symbols-0516.md#sym-515451)

<a id="sym-515462"></a>

## UReplayTracksCameraModifier::ModifyPostProcess

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.h, строка 23 · prototype

```
void UReplayTracksCameraModifier::ModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

[Разбор связанной реализации](symbols-0516.md#sym-515452)

<a id="sym-515463"></a>

## IReplayTracksEditorModule::SetLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/ReplayTracksEditorModule.h, строка 35 · prototype

```
void IReplayTracksEditorModule::SetLockedActor(UWorld * World,AActor * LockedActor)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-515464"></a>

## FReplayTrackEditor::FReplayTrackEditor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 21 · function

```
FReplayTrackEditor::FReplayTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 21–24

```
22 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
23 Пустое тело функции.
```

<a id="sym-515465"></a>

## FReplayTrackEditor::CreateTrackEditor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FReplayTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 26–29

```
28 Возвращает MakeShareable(new FReplayTrackEditor(InSequencer))
```

<a id="sym-515466"></a>

## FReplayTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 31 · function

```
TSharedPtr<SWidget> FReplayTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 31–58

```
33 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ FSequencerUtilities::MakeAddButton(LOCTEXT("AddReplayButton", "Replay"), FOnGetContent::CreateSP(this, &FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent), Params.NodeIsHovered, GetSequencer()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(5, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &FReplayTrackEditor::HandleToggleReplayButtonIsEnabled) .ToolTipText(this, &FReplayTrackEditor::HandleToggleReplayButtonToolTipText) .OnClicked(this, &FReplayTrackEditor::HandleToggleReplayButtonClicked) [ SNew(STextBlock) .Text(this, &FReplayTrackEditor::HandleGetToggleReplayButtonContent) ] ]
```

<a id="sym-515467"></a>

## FReplayTrackEditor::MakeSectionInterface

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 60 · function

```
TSharedRef<ISequencerSection> FReplayTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 60–65

```
62 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
64 Возвращает MakeShareable(new FReplaySection(GetSequencer(), *CastChecked<UMovieSceneReplaySection>(&SectionObject)))
```

<a id="sym-515468"></a>

## FReplayTrackEditor::SupportsType

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 67 · function

```
bool FReplayTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 67–70

```
69 Возвращает Type == UMovieSceneReplayTrack::StaticClass()
```

<a id="sym-515469"></a>

## FReplayTrackEditor::BuildAddTrackMenu

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 72 · function

```
void FReplayTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 72–83

```
74 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddReplayTrack", "Replay Track"), LOCTEXT("AddReplayTrackTooltip", "Adds a replay track."), FSlateIcon(), //FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.CameraCut"), FUIAction( FExecuteAction::CreateRaw(this, &FReplayTrackEditor::HandleAddReplayTrackMenuEntryExecute), FCanExecuteAction::CreateRaw(this, &FReplayTrackEditor::HandleAddReplayTrackMenuEntryCanExecute) ) )
```

<a id="sym-515470"></a>

## FReplayTrackEditor::HandleAddReplayTrackMenuEntryCanExecute

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 85 · function

```
bool FReplayTrackEditor::HandleAddReplayTrackMenuEntryCanExecute() const
```

AST · строки 85–90

```
87 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
89 Возвращает ((FocusedMovieScene != nullptr) && (FocusedMovieScene->FindTrack<UMovieSceneReplayTrack>() == nullptr))
```

<a id="sym-515471"></a>

## FReplayTrackEditor::HandleAddReplayTrackMenuEntryExecute

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 92 · function

```
void FReplayTrackEditor::HandleAddReplayTrackMenuEntryExecute()
```

AST · строки 92–103

```
94 Объявляет — UMovieSceneReplayTrack* ReplayTrack = FindOrCreateReplayTrack();
96 Если (ReplayTrack)
98   Если (GetSequencer().IsValid())
100     Вызывает GetSequencer()->OnAddTrack(ReplayTrack, FGuid())
```

<a id="sym-515472"></a>

## FReplayTrackEditor::HandleGetToggleReplayButtonContent

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 105 · function

```
FText FReplayTrackEditor::HandleGetToggleReplayButtonContent() const
```

AST · строки 105–121

```
107 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
108 Объявляет — const bool bIsArmed = Manager.IsReplayArmed();
109 Выбор ветви — switch (Manager.GetReplayStatus())
111   Ветка EMovieSceneReplayStatus::Stopped
112   Ветка default
113     Возвращает bIsArmed ? LOCTEXT("ReplayButtonArmed", "Ready for Replay") : LOCTEXT("ReplayButtonDisarmed", "Start Replay")
116   Ветка EMovieSceneReplayStatus::Loading
117     Возвращает LOCTEXT("ReplayButtonLoading", "Loading Replay")
118   Ветка EMovieSceneReplayStatus::Playing
119     Возвращает LOCTEXT("ReplayButtonPlaying", "Stop Replay")
```

<a id="sym-515473"></a>

## FReplayTrackEditor::HandleGetToggleReplayButtonColor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 123 · function

```
FSlateColor FReplayTrackEditor::HandleGetToggleReplayButtonColor() const
```

AST · строки 123–131

```
125 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
126 Если (Manager.IsReplayArmed())
128   Возвращает FSlateColor(FLinearColor(1.f, 0.1f, 0.f, 0.6f))
130 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-515474"></a>

## FReplayTrackEditor::HandleToggleReplayButtonIsEnabled

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 133 · function

```
bool FReplayTrackEditor::HandleToggleReplayButtonIsEnabled() const
```

AST · строки 133–137

```
135 Объявляет — UWorld* PlaybackWorld = GetPIEPlaybackWorld();
136 Возвращает PlaybackWorld != nullptr
```

<a id="sym-515475"></a>

## FReplayTrackEditor::HandleToggleReplayButtonToolTipText

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 139 · function

```
FText FReplayTrackEditor::HandleToggleReplayButtonToolTipText() const
```

AST · строки 139–159

```
141 Объявляет — UWorld* PlaybackWorld = GetPIEPlaybackWorld();
142 Если (!PlaybackWorld)
144   Возвращает LOCTEXT("ReplayButtonDisabledToolTip", "Please start PIE before starting the replay")
147 Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
148 Объявляет — const bool bIsArmed = Manager.IsReplayArmed();
149 Выбор ветви — switch (Manager.GetReplayStatus())
151   Ветка EMovieSceneReplayStatus::Stopped
152   Ветка default
153     Возвращает LOCTEXT("ReplayButtonArmedToolTip", "Start the replay in PIE")
154   Ветка EMovieSceneReplayStatus::Loading
155     Возвращает LOCTEXT("ReplayButtonLoadingToolTip", "The replay is currently loading, please wait")
156   Ветка EMovieSceneReplayStatus::Playing
157     Возвращает LOCTEXT("ReplayButtonPlayingToolTip", "Replay is active, press the button to stop it")
```

<a id="sym-515476"></a>

## FReplayTrackEditor::HandleToggleReplayButtonClicked

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 161 · function

```
FReply FReplayTrackEditor::HandleToggleReplayButtonClicked()
```

AST · строки 161–178

```
163 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
164 Если (SequencerPtr.IsValid())
166   Объявляет — FMovieSceneReplayManager& Manager = FMovieSceneReplayManager::Get();
167   Если (!Manager.IsReplayArmed())
169     Вызывает Manager.ArmReplay()
171   Иначе
173     Вызывает Manager.DisarmReplay()
175   Вызывает SequencerPtr->ForceEvaluate()
177 Возвращает FReply::Handled()
```

<a id="sym-515477"></a>

## FReplayTrackEditor::FindOrCreateReplayTrack

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 180 · function

```
UMovieSceneReplayTrack * FReplayTrackEditor::FindOrCreateReplayTrack(bool * bWasCreated)
```

AST · строки 180–204

```
182 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
183 Если (FocusedMovieScene->IsReadOnly())
185   Возвращает nullptr
188 Объявляет — UMovieSceneReplayTrack* ReplayTrack = FocusedMovieScene->FindTrack<UMovieSceneReplayTrack>();
190 Если (ReplayTrack == nullptr)
192   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddReplayTrack_Transaction", "Add Replay Track"));
193   Вызывает FocusedMovieScene->Modify()
195   Записывает в ReplayTrack значение FocusedMovieScene->AddTrack<UMovieSceneReplayTrack>()
197   Если (bWasCreated)
199     Записывает в *bWasCreated значение true
203 Возвращает ReplayTrack
```

<a id="sym-515478"></a>

## FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 206 · function

```
TSharedRef<SWidget> FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent()
```

AST · строки 206–223

```
208 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
210 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
212 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddReplaySection", "Add Replay"), LOCTEXT("AddReplaySectionTooltip", "Adds a replay section"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FReplayTrackEditor::AddKeyInternal)); })) )
222 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-515479"></a>

## FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent::__anon9b52d5a40102

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 217 · function

```
FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent::__anon9b52d5a40102()
```

Лямбда AST · строки 217–219

```
217 Захват лямбды — [this]
218 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FReplayTrackEditor::AddKeyInternal))
```

<a id="sym-515480"></a>

## FReplayTrackEditor::AddKeyInternal

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 225 · function

```
FKeyPropertyResult FReplayTrackEditor::AddKeyInternal(FFrameNumber KeyTime)
```

AST · строки 225–240

```
227 Объявляет — FKeyPropertyResult KeyPropertyResult;
229 Объявляет — UMovieSceneReplayTrack* ReplayTrack = FindOrCreateReplayTrack(&KeyPropertyResult.bTrackCreated);
230 Объявляет — const TArray<UMovieSceneSection*>& AllSections = ReplayTrack->GetAllSections();
232 Объявляет — UMovieSceneReplaySection* NewSection = ReplayTrack->AddNewReplaySection(KeyTime);
233 Записывает в KeyPropertyResult.bTrackModified значение true
235 Вызывает GetSequencer()->EmptySelection()
236 Вызывает GetSequencer()->SelectSection(NewSection)
237 Вызывает GetSequencer()->ThrobSectionSelection()
239 Возвращает KeyPropertyResult
```

<a id="sym-515481"></a>

## FReplayTrackEditor::OnInitialize

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 242 · function

```
void FReplayTrackEditor::OnInitialize()
```

AST · строки 242–246

```
244 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
245 Записывает в GlobalTimeChangedHandle значение SequencerPtr->OnGlobalTimeChanged().Add(FSimpleDelegate::CreateSP(this, &FReplayTrackEditor::OnGlobalTimeChanged))
```

<a id="sym-515482"></a>

## FReplayTrackEditor::OnRelease

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 248 · function

```
void FReplayTrackEditor::OnRelease()
```

AST · строки 248–255

```
250 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
251 Если (SequencerPtr.IsValid())
253   Вызывает SequencerPtr->OnGlobalTimeChanged().Remove(GlobalTimeChangedHandle)
```

<a id="sym-515483"></a>

## FReplayTrackEditor::Tick

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 257 · function

```
void FReplayTrackEditor::Tick(float DeltaTime)
```

AST · строки 257–263

```
259 Если (UWorld* World = GetPIEPlaybackWorld())
261   Вызывает MoveLockedActorsToPIEViewTarget(World)
```

<a id="sym-515484"></a>

## FReplayTrackEditor::OnGlobalTimeChanged

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 265 · function

```
void FReplayTrackEditor::OnGlobalTimeChanged()
```

AST · строки 265–272

```
268 Если (UWorld* World = GetPIEPlaybackWorld())
270   Вызывает MovePIEViewTargetToLockedActor(World)
```

<a id="sym-515485"></a>

## FReplayTrackEditor::GetPIEPlaybackWorld

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 274 · function

```
UWorld * FReplayTrackEditor::GetPIEPlaybackWorld() const
```

AST · строки 274–291

```
276 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
278 Если (!ensure(SequencerPtr.IsValid()))
280   Возвращает nullptr
283 Объявляет — const UObject* PlaybackContext = SequencerPtr->GetPlaybackContext();
284 Объявляет — UWorld* PlaybackWorld = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
285 Если (PlaybackWorld && PlaybackWorld->WorldType != EWorldType::PIE && PlaybackWorld->WorldType != EWorldType::Game)
287   Возвращает nullptr
290 Возвращает PlaybackWorld
```

<a id="sym-515486"></a>

## FReplayTrackEditor::GetPIEViewportLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 293 · function

```
AActor * FReplayTrackEditor::GetPIEViewportLockedActor()
```

AST · строки 293–310

```
295 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
298   Если (LevelVC != nullptr && LevelVC->AllowsCinematicControl())
300     Объявляет — const FLevelViewportActorLock& ActorLock = LevelVC->GetActorLock();
301     Объявляет — const bool bIsLocked = LevelVC->bLockedCameraView;
302     Объявляет — AActor* LockedActor = ActorLock.GetLockedActor();
303     Если (LockedActor && bIsLocked)
305       Возвращает LockedActor
309 Возвращает nullptr
```

<a id="sym-515487"></a>

## FReplayTrackEditor::MoveLockedActorsToPIEViewTarget

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 312 · function

```
void FReplayTrackEditor::MoveLockedActorsToPIEViewTarget(UWorld * PlaybackWorld)
```

AST · строки 312–359

```
314 Если (!PlaybackWorld)
316   Завершает вызов без значения
319 Объявляет — bool bMoveLockedActor = true;
320 Объявляет — AActor* LockedActor = GetPIEViewportLockedActor();
322 Если (LockedActor != LastLockedActor.Get())
326   Вызывает GetSequencer()->RequestEvaluate()
327   Записывает в bMoveLockedActor значение false
331 Записывает в LastLockedActor значение LockedActor
334 Объявляет — IReplayTracksEditorModule& ReplayTracksEditorModule = FModuleManager::LoadModuleChecked<IReplayTracksEditorModule>("ReplayTracksEditor");
335 Вызывает ReplayTracksEditorModule.SetLockedActor(PlaybackWorld, LastLockedActor.Get())
338 Объявляет — const APlayerController* PlayerController = PlaybackWorld->GetFirstPlayerController();
339 Если (bMoveLockedActor && LockedActor != nullptr && PlayerController != nullptr && PlayerController->PlayerCameraManager != nullptr)
341   Если (USceneComponent* LockedActorSceneComponent = LockedActor->GetRootComponent())
343     Объявляет — FVector Translation;
344     Объявляет — FRotator Rotation;
346     Вызывает PlayerController->GetPlayerViewPoint(Translation, Rotation)
349     Вызывает Rotation.Normalize()
352     Объявляет — const bool bIsSimulatingPhysics = LockedActorSceneComponent ? LockedActorSceneComponent->IsSimulatingPhysics() : false;
353     Вызывает LockedActorSceneComponent->SetRelativeLocationAndRotation(Translation, Rotation, false, nullptr, bIsSimulatingPhysics ? ETeleportType::ResetPhysics : ETeleportType::None)
355     Вызывает LockedActorSceneComponent->SetRelativeLocation_Direct(Translation)
356     Вызывает LockedActorSceneComponent->SetRelativeRotation_Direct(Rotation)
```

<a id="sym-515488"></a>

## FReplayTrackEditor::MovePIEViewTargetToLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 361 · function

```
void FReplayTrackEditor::MovePIEViewTargetToLockedActor(UWorld * PlaybackWorld)
```

AST · строки 361–403

```
363 Если (!PlaybackWorld)
365   Завершает вызов без значения
368 Объявляет — AActor* LockedActor = GetPIEViewportLockedActor();
370 Объявляет — APlayerController* PlayerController = PlaybackWorld->GetFirstPlayerController();
371 Если (LockedActor != nullptr && PlayerController != nullptr && PlayerController->PlayerCameraManager != nullptr)
373   Объявляет — AActor* ViewTarget = PlayerController->PlayerCameraManager->GetViewTarget();
374   Объявляет — USceneComponent* ViewTargetSceneComponent = ViewTarget ? ViewTarget->GetRootComponent() : nullptr;
376   Если (ViewTargetSceneComponent)
378     Объявляет — const USceneComponent* LockedActorSceneComponent = LockedActor->GetRootComponent();
379     Объявляет — const FTransform LockedTargetTransform = LockedActorSceneComponent->GetComponentTransform();
381     Объявляет — const FVector Translation = LockedTargetTransform.GetTranslation();
382     Объявляет — const FRotator Rotation = LockedTargetTransform.GetRotation().Rotator();
385     Объявляет — const bool bIsSimulatingPhysics = ViewTargetSceneComponent ? ViewTargetSceneComponent->IsSimulatingPhysics() : false;
386     Вызывает ViewTargetSceneComponent->SetRelativeLocationAndRotation(Translation, Rotation, false, nullptr, bIsSimulatingPhysics ? ETeleportType::ResetPhysics : ETeleportType::None)
388     Вызывает ViewTargetSceneComponent->SetRelativeLocation_Direct(Translation)
389     Вызывает ViewTargetSceneComponent->SetRelativeRotation_Direct(Rotation)
393     Если (ASpectatorPawn* SpectatorPawn = PlayerController->GetSpectatorPawn())
395       Вызывает SpectatorPawn->SetActorRotation(Rotation)
400     Вызывает PlayerController->SetInitialLocationAndRotation(Translation, Rotation)
```

<a id="sym-515489"></a>

## FReplaySection::FReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.cpp, строка 405 · function

```
FReplaySection::FReplaySection(TSharedPtr<ISequencer> InSequencer,UMovieSceneReplaySection & InSection)
```

AST · строки 405–408

```
406 Инициализирует — : FSequencerSection(InSection)
407 Пустое тело функции.
```

<a id="sym-515490"></a>

## FReplayTrackEditor::FReplayTrackEditor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 16 · prototype

```
FReplayTrackEditor::FReplayTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0516.md#sym-515464)

<a id="sym-515491"></a>

## FReplayTrackEditor::CreateTrackEditor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 18 · prototype

```
TSharedRef<ISequencerTrackEditor> FReplayTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0516.md#sym-515465)

<a id="sym-515492"></a>

## FReplayTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 22 · prototype

```
TSharedPtr<SWidget> FReplayTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0516.md#sym-515466)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-515493"></a>

## FReplayTrackEditor::MakeSectionInterface

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 23 · prototype

```
TSharedRef<ISequencerSection> FReplayTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515467)

<a id="sym-515494"></a>

## FReplayTrackEditor::SupportsType

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 24 · prototype

```
bool FReplayTrackEditor::SupportsType(TSubclassOf<class UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515468)

<a id="sym-515495"></a>

## FReplayTrackEditor::BuildAddTrackMenu

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 25 · prototype

```
void FReplayTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515469)

<a id="sym-515496"></a>

## FReplayTrackEditor::OnInitialize

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 27 · prototype

```
void FReplayTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-0516.md#sym-515481)

<a id="sym-515497"></a>

## FReplayTrackEditor::OnRelease

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 28 · prototype

```
void FReplayTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0516.md#sym-515482)

<a id="sym-515498"></a>

## FReplayTrackEditor::Tick

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 30 · prototype

```
void FReplayTrackEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515483)

<a id="sym-515499"></a>

## FReplayTrackEditor::HandleAddReplayTrackMenuEntryCanExecute

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 33 · prototype

```
bool FReplayTrackEditor::HandleAddReplayTrackMenuEntryCanExecute() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515470)

<a id="sym-515500"></a>

## FReplayTrackEditor::HandleAddReplayTrackMenuEntryExecute

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 34 · prototype

```
void FReplayTrackEditor::HandleAddReplayTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-0516.md#sym-515471)

<a id="sym-515501"></a>

## FReplayTrackEditor::FindOrCreateReplayTrack

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 36 · prototype

```
UMovieSceneReplayTrack * FReplayTrackEditor::FindOrCreateReplayTrack(bool * bWasCreated=nullptr)
```

[Разбор связанной реализации](symbols-0516.md#sym-515477)

<a id="sym-515502"></a>

## FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 38 · prototype

```
TSharedRef<SWidget> FReplayTrackEditor::HandleAddReplayTrackComboButtonGetMenuContent()
```

[Разбор связанной реализации](symbols-0516.md#sym-515478)

<a id="sym-515503"></a>

## FReplayTrackEditor::HandleGetToggleReplayButtonContent

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 39 · prototype

```
FText FReplayTrackEditor::HandleGetToggleReplayButtonContent() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515472)

<a id="sym-515504"></a>

## FReplayTrackEditor::HandleGetToggleReplayButtonColor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 40 · prototype

```
FSlateColor FReplayTrackEditor::HandleGetToggleReplayButtonColor() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515473)

<a id="sym-515505"></a>

## FReplayTrackEditor::HandleToggleReplayButtonIsEnabled

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 41 · prototype

```
bool FReplayTrackEditor::HandleToggleReplayButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515474)

<a id="sym-515506"></a>

## FReplayTrackEditor::HandleToggleReplayButtonToolTipText

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 42 · prototype

```
FText FReplayTrackEditor::HandleToggleReplayButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515475)

<a id="sym-515507"></a>

## FReplayTrackEditor::HandleToggleReplayButtonClicked

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 43 · prototype

```
FReply FReplayTrackEditor::HandleToggleReplayButtonClicked()
```

[Разбор связанной реализации](symbols-0516.md#sym-515476)

<a id="sym-515508"></a>

## FReplayTrackEditor::AddKeyInternal

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 45 · prototype

```
FKeyPropertyResult FReplayTrackEditor::AddKeyInternal(FFrameNumber AutoKeyTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515480)

<a id="sym-515509"></a>

## FReplayTrackEditor::OnGlobalTimeChanged

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 47 · prototype

```
void FReplayTrackEditor::OnGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0516.md#sym-515484)

<a id="sym-515510"></a>

## FReplayTrackEditor::GetPIEPlaybackWorld

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 49 · prototype

```
UWorld * FReplayTrackEditor::GetPIEPlaybackWorld() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515485)

<a id="sym-515511"></a>

## FReplayTrackEditor::GetPIEViewportLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 50 · prototype

```
AActor * FReplayTrackEditor::GetPIEViewportLockedActor()
```

[Разбор связанной реализации](symbols-0516.md#sym-515486)

<a id="sym-515512"></a>

## FReplayTrackEditor::MoveLockedActorsToPIEViewTarget

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 51 · prototype

```
void FReplayTrackEditor::MoveLockedActorsToPIEViewTarget(UWorld * PlaybackWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515487)

<a id="sym-515513"></a>

## FReplayTrackEditor::MovePIEViewTargetToLockedActor

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 52 · prototype

```
void FReplayTrackEditor::MovePIEViewTargetToLockedActor(UWorld * PlaybackWorld)
```

[Разбор связанной реализации](symbols-0516.md#sym-515488)

<a id="sym-515514"></a>

## FReplaySection::FReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 65 · prototype

```
FReplaySection::FReplaySection(TSharedPtr<ISequencer> InSequencer,UMovieSceneReplaySection & InSection)
```

[Разбор связанной реализации](symbols-0516.md#sym-515489)

<a id="sym-515515"></a>

## FReplaySection::~FReplaySection

Plugins/MovieScene/ReplayTracks/Source/ReplayTracksEditor/Private/TrackEditors/ReplayTrackEditor.h, строка 66 · function

```
FReplaySection::~FReplaySection()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-515516"></a>

## UE::Sequencer::FSequenceValidatorCommands::FSequenceValidatorCommands

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorCommands.cpp, строка 15 · function

```
UE::Sequencer::FSequenceValidatorCommands::FSequenceValidatorCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FSequenceValidatorCommands>( "SequenceValidator", LOCTEXT("SequenceValidator", "Sequence Validator"), NAME_None, FSequenceValidatorStyle::Get()->GetStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-515517"></a>

## UE::Sequencer::FSequenceValidatorCommands::RegisterCommands

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorCommands.cpp, строка 25 · function

```
void UE::Sequencer::FSequenceValidatorCommands::RegisterCommands()
```

AST · строки 25–32

```
27 Вызывает UI_COMMAND( StartValidation, "Start Validation", "Start validating the sequences in the queue", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-515518"></a>

## UE::Sequencer::FSequenceValidatorCommands::FSequenceValidatorCommands

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorCommands.h, строка 19 · prototype

```
UE::Sequencer::FSequenceValidatorCommands::FSequenceValidatorCommands()
```

[Разбор связанной реализации](symbols-0516.md#sym-515516)

<a id="sym-515519"></a>

## UE::Sequencer::FSequenceValidatorCommands::RegisterCommands

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorCommands.h, строка 21 · prototype

```
void UE::Sequencer::FSequenceValidatorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0516.md#sym-515517)

<a id="sym-515520"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogSequenceValidator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-515521"></a>

## UE::Sequencer::FSequenceValidatorModule::StartupModule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 25 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0516.md#sym-515529)

Комментарий исходника

```
IModuleInterface interface.
```

<a id="sym-515522"></a>

## UE::Sequencer::FSequenceValidatorModule::ShutdownModule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 26 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0516.md#sym-515530)

<a id="sym-515523"></a>

## UE::Sequencer::FSequenceValidatorModule::RegisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 29 · prototype

```
FSequenceValidationRuleID UE::Sequencer::FSequenceValidatorModule::RegisterValidationRule(FSequenceValidationRuleInfo && InRuleInfo)
```

[Разбор связанной реализации](symbols-0516.md#sym-515534)

Комментарий исходника

```
ISequenceValidatorModule interface.
```

<a id="sym-515524"></a>

## UE::Sequencer::FSequenceValidatorModule::GetValidationRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 30 · prototype

```
TConstArrayView<FSequenceValidationRuleInfo> UE::Sequencer::FSequenceValidatorModule::GetValidationRules() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515535)

<a id="sym-515525"></a>

## UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 31 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule(FSequenceValidationRuleID InHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 94](symbols-0516.md#sym-515533)

<a id="sym-515526"></a>

## UE::Sequencer::FSequenceValidatorModule::OnPostEngineInit

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 35 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0516.md#sym-515531)

<a id="sym-515527"></a>

## UE::Sequencer::FSequenceValidatorModule::RegisterBuiltInRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 37 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::RegisterBuiltInRules()
```

[Разбор связанной реализации](symbols-0516.md#sym-515532)

<a id="sym-515528"></a>

## UE::Sequencer::FSequenceValidatorModule::UnregisterBuiltInRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 38 · prototype

```
void UE::Sequencer::FSequenceValidatorModule::UnregisterBuiltInRules()
```

[Разбор связанной реализации](symbols-0516.md#sym-515533)

<a id="sym-515529"></a>

## UE::Sequencer::FSequenceValidatorModule::StartupModule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 46 · function

```
void UE::Sequencer::FSequenceValidatorModule::StartupModule()
```

AST · строки 46–60

```
48 Если (GEditor)
50   Вызывает OnPostEngineInit()
52 Иначе
54   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FSequenceValidatorModule::OnPostEngineInit)
57 Вызывает FSequenceValidatorCommands::Register()
59 Вызывает RegisterBuiltInRules()
```

<a id="sym-515530"></a>

## UE::Sequencer::FSequenceValidatorModule::ShutdownModule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 62 · function

```
void UE::Sequencer::FSequenceValidatorModule::ShutdownModule()
```

AST · строки 62–71

```
64 Вызывает SSequenceValidator::UnregisterTabSpawners()
66 Вызывает FSequenceValidatorCommands::Unregister()
68 Вызывает UnregisterBuiltInRules()
70 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-515531"></a>

## UE::Sequencer::FSequenceValidatorModule::OnPostEngineInit

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 73 · function

```
void UE::Sequencer::FSequenceValidatorModule::OnPostEngineInit()
```

Передаёт управление SSequenceValidator::RegisterTabSpawners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает SSequenceValidator::RegisterTabSpawners()
```

<a id="sym-515532"></a>

## UE::Sequencer::FSequenceValidatorModule::RegisterBuiltInRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 78 · function

```
void UE::Sequencer::FSequenceValidatorModule::RegisterBuiltInRules()
```

AST · строки 78–88

```
80 Вызывает BuiltInValidationRules.Add( RegisterValidationRule(FSequenceValidationRule_SectionAlignments::MakeRuleInfo()))
82 Вызывает BuiltInValidationRules.Add( RegisterValidationRule(FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo()))
84 Вызывает BuiltInValidationRules.Add( RegisterValidationRule(FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo()))
86 Вызывает BuiltInValidationRules.Add( RegisterValidationRule(FSequenceValidationRule_DuplicateKeys::MakeRuleInfo()))
```

<a id="sym-515533"></a>

## UE::Sequencer::FSequenceValidatorModule::UnregisterBuiltInRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 90 · function

```
void UE::Sequencer::FSequenceValidatorModule::UnregisterBuiltInRules()
```

AST · строки 90–97

```
92 Перебор — for (FDelegateHandle Handle : BuiltInValidationRules)
94   Вызывает UnregisterValidationRule(Handle)
96 Вызывает BuiltInValidationRules.Reset()
```

<a id="sym-515534"></a>

## UE::Sequencer::FSequenceValidatorModule::RegisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 99 · function

```
FSequenceValidationRuleID UE::Sequencer::FSequenceValidatorModule::RegisterValidationRule(FSequenceValidationRuleInfo && InRuleInfo)
```

AST · строки 99–103

```
101 Вызывает ValidationRules.Add(MoveTemp(InRuleInfo))
102 Возвращает ValidationRules.Last().RuleFactory.GetHandle()
```

<a id="sym-515535"></a>

## UE::Sequencer::FSequenceValidatorModule::GetValidationRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 105 · function

```
TConstArrayView<FSequenceValidationRuleInfo> UE::Sequencer::FSequenceValidatorModule::GetValidationRules() const
```

AST · строки 105–108

```
107 Возвращает ValidationRules
```

<a id="sym-515536"></a>

## UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 110 · function

```
void UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule(FDelegateHandle InHandle)
```

AST · строки 110–117

```
112 Вызывает ValidationRules.RemoveAll( [=](const FSequenceValidationRuleInfo& RuleInfo) { return RuleInfo.RuleFactory.GetHandle() == InHandle; })
```

<a id="sym-515537"></a>

## UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule::__anon8d0fb64f0102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 114 · function

```
UE::Sequencer::FSequenceValidatorModule::UnregisterValidationRule::__anon8d0fb64f0102(const FSequenceValidationRuleInfo& RuleInfo)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [=]
115 Возвращает RuleInfo.RuleFactory.GetHandle() == InHandle
```

<a id="sym-515538"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorModule.cpp, строка 121 · prototype

```
IMPLEMENT_MODULE(UE::Sequencer::FSequenceValidatorModule,SequenceValidator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-515539"></a>

## UE::Sequencer::FSequenceValidatorStyle::FSequenceValidatorStyle

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.cpp, строка 18 · function

```
UE::Sequencer::FSequenceValidatorStyle::FSequenceValidatorStyle()
```

AST · строки 18–72

```
19 Инициализирует — : FSlateStyleSet("SequenceValidatorStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("SequenceValidator"))->GetContentDir();
24 Вызывает SetContentRoot(ContentDir)
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Объявляет — const ISlateStyle& CoreStyle = FAppStyle::Get();
28 Объявляет — const FTextBlockStyle NormalText = CoreStyle.GetWidgetStyle<FTextBlockStyle>("NormalText");
29 Объявляет — const FTableRowStyle AlternatingTableRowStyle = CoreStyle.GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow");
32 Вызывает Set("ValidationRule.RowStyle", AlternatingTableRowStyle)
33 Вызывает Set("ValidationRule.Rule", new IMAGE_BRUSH("Icons/ValidationRule-Rule", Icon16x16))
36 Вызывает Set("ValidationResult.Key", new IMAGE_BRUSH("Icons/ValidationResult-Key", Icon16x16))
37 Вызывает Set("ValidationResult.Section", new IMAGE_BRUSH("Icons/ValidationResult-Section", Icon16x16))
38 Вызывает Set("ValidationResult.Track", new IMAGE_BRUSH("Icons/ValidationResult-Track", Icon16x16))
39 Вызывает Set("ValidationResult.Sequence", new IMAGE_BRUSH("Icons/ValidationResult-Sequence", Icon16x16))
40 Вызывает Set("ValidationResult.Pass", new IMAGE_BRUSH_SVG("Icons/ValidationResult-Pass", Icon16x16))
42 Вызывает Set("ValidationResult.RowStyle", AlternatingTableRowStyle)
45 Вызывает Set("SequenceValidator.QueueSequence", new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus", Icon16x16))
46 Вызывает Set("SequenceValidator.StartValidation", new IMAGE_BRUSH_SVG("Icons/SequenceValidation", Icon16x16))
49 Вызывает Set("SequenceValidator.TabIcon", new IMAGE_BRUSH_SVG("Icons/SequenceValidation", Icon16x16))
52 Вызывает Set("SequenceValidator.QueueTitleIcon", new IMAGE_BRUSH_SVG("Icons/ValidationQueue", Icon16x16))
53 Вызывает Set("SequenceValidator.RulesTitleIcon", new IMAGE_BRUSH_SVG("Icons/ValidationRule", Icon16x16))
54 Вызывает Set("SequenceValidator.ResultsTitleIcon", new IMAGE_BRUSH_SVG("Icons/ValidationResults", Icon16x16))
58 Вызывает Set("SequenceValidator.PanelTitleText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 16)) .SetColorAndOpacity(FLinearColor(0.8f, 0.8f, 0.8f)) .SetHighlightColor(FLinearColor(1.0f, 1.0f, 1.0f)) .SetShadowOffset(FVector2f::UnitVector) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
65 Вызывает Set("ValidatorRule.RuleNameText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12)))
68 Вызывает Set("ValidatorRule.RuleDescriptionText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)))
71 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-515540"></a>

## UE::Sequencer::FSequenceValidatorStyle::~FSequenceValidatorStyle

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.cpp, строка 74 · function

```
UE::Sequencer::FSequenceValidatorStyle::~FSequenceValidatorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-515541"></a>

## UE::Sequencer::FSequenceValidatorStyle::Get

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.cpp, строка 79 · function

```
TSharedRef<FSequenceValidatorStyle> UE::Sequencer::FSequenceValidatorStyle::Get()
```

AST · строки 79–86

```
81 Если (!Singleton.IsValid())
83   Записывает в Singleton значение MakeShareable(new FSequenceValidatorStyle)
85 Возвращает Singleton.ToSharedRef()
```

<a id="sym-515542"></a>

## UE::Sequencer::FSequenceValidatorStyle::FSequenceValidatorStyle

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.h, строка 17 · prototype

```
UE::Sequencer::FSequenceValidatorStyle::FSequenceValidatorStyle()
```

[Разбор связанной реализации](symbols-0516.md#sym-515539)

<a id="sym-515543"></a>

## UE::Sequencer::FSequenceValidatorStyle::~FSequenceValidatorStyle

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.h, строка 18 · prototype

```
UE::Sequencer::FSequenceValidatorStyle::~FSequenceValidatorStyle()
```

[Разбор связанной реализации](symbols-0516.md#sym-515540)

<a id="sym-515544"></a>

## UE::Sequencer::FSequenceValidatorStyle::Get

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/SequenceValidatorStyle.h, строка 20 · prototype

```
TSharedRef<FSequenceValidatorStyle> UE::Sequencer::FSequenceValidatorStyle::Get()
```

[Разбор связанной реализации](symbols-0516.md#sym-515541)

<a id="sym-515545"></a>

## UE::Sequencer::FDuplicateKeysVisitor::FDuplicateKeysVisitor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 26 · function

```
UE::Sequencer::FDuplicateKeysVisitor::FDuplicateKeysVisitor(const FSequenceValidationRuleInfo & InRuleInfo,FSequenceValidationResults & OutResults)
```

AST · строки 26–30

```
27 Инициализирует — : RuleInfo(InRuleInfo) , Results(OutResults)
29 Пустое тело функции.
```

<a id="sym-515546"></a>

## UE::Sequencer::FDuplicateKeysVisitor::VisitStartSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 32 · function

```
void UE::Sequencer::FDuplicateKeysVisitor::VisitStartSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

Передаёт управление CurrentSubSectionTrail.Add с аргументами SubSection. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CurrentSubSectionTrail.Add(SubSection)
```

<a id="sym-515547"></a>

## UE::Sequencer::FDuplicateKeysVisitor::VisitEndSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 37 · function

```
void UE::Sequencer::FDuplicateKeysVisitor::VisitEndSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 37–41

```
39 Вызывает ensure(CurrentSubSectionTrail.Num() > 0 && CurrentSubSectionTrail.Last() == SubSection)
40 Вызывает CurrentSubSectionTrail.Pop(EAllowShrinking::No)
```

<a id="sym-515548"></a>

## UE::Sequencer::FDuplicateKeysVisitor::VisitSection

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 43 · function

```
void UE::Sequencer::FDuplicateKeysVisitor::VisitSection(UMovieSceneTrack * Track,UMovieSceneSection * Section,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 43–85

```
45 Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : Section->GetChannelProxy().GetAllEntries())
47   Объявляет — TConstArrayView<FMovieSceneChannel*> Channels = ChannelEntry.GetChannels();
48   Объявляет — TConstArrayView<FMovieSceneChannelMetaData> ChannelMetaData = ChannelEntry.GetMetaData();
50   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
52     Если (FMovieSceneChannel* Channel = Channels[ChannelIndex])
54       Объявляет — TArray<FFrameNumber> KeyTimes;
55       Объявляет — TArray<FKeyHandle> KeyHandles;
57       Вызывает Channel->GetKeys(TRange<FFrameNumber>::All(), &KeyTimes, &KeyHandles)
59       Объявляет — TSet<FFrameNumber> UniqueKeyTimes;
60       Объявляет — TArray<FKeyHandle> DuplicateKeyHandles;
61       Объявляет — FFrameNumber LocalTime;
63       Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyTimes.Num(); ++KeyIndex)
65         Если (!UniqueKeyTimes.Contains(KeyTimes[KeyIndex]))
67           Вызывает UniqueKeyTimes.Add(KeyTimes[KeyIndex])
69         Иначе
72           Вызывает DuplicateKeyHandles.Add(KeyHandles[KeyIndex])
73           Записывает в LocalTime значение KeyTimes[KeyIndex]
77       Если (DuplicateKeyHandles.Num() > 0)
79         Объявляет — const FMovieSceneChannelMetaData& MetaData = ChannelMetaData[ChannelIndex];
80         Вызывает AddWarning(Section, Channel, MetaData, DuplicateKeyHandles, LocalTime)
```

<a id="sym-515549"></a>

## UE::Sequencer::FDuplicateKeysVisitor::AddWarning

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 89 · function

```
void UE::Sequencer::FDuplicateKeysVisitor::AddWarning(UMovieSceneSection * Section,FMovieSceneChannel * Channel,const FMovieSceneChannelMetaData & ChannelMetaData,const TArray<FKeyHandle> & KeyHandles,FFrameTime LocalTime)
```

AST · строки 89–97

```
91 Объявляет — TSharedRef<FSequenceValidationResult> NewResult = MakeShared<FSequenceValidationResult>(EMessageSeverity::Warning, Section, RuleInfo);
92 Вызывает NewResult->SetSubSectionTrail(CurrentSubSectionTrail)
93 Вызывает NewResult->SetTargetKeys(FTargetKeys(Channel, KeyHandles))
94 Вызывает NewResult->SetLocalTime(LocalTime)
95 Вызывает NewResult->SetUserMessage(FText::Format(LOCTEXT("DuplicateKeyWarningFmt", " Channel {0} : contains {1} duplicate key(s)"), MovieSceneHelpers::GetDisplayPathName(Section, Channel, ChannelMetaData), KeyHandles.Num()))
96 Вызывает Results.AddResult(NewResult)
```

<a id="sym-515550"></a>

## UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 106 · function

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo()
```

AST · строки 106–114

```
108 Объявляет — FSequenceValidationRuleInfo RuleInfo;
109 Записывает в RuleInfo.RuleName значение LOCTEXT("RuleName", "Duplicate Keys")
110 Записывает в RuleInfo.RuleDescription значение LOCTEXT("RuleDescription", "Check for duplicate keys on the same channel.")
111 Записывает в RuleInfo.RuleFactory значение FOnCreateSequenceValidationRule::CreateLambda([]() { return MakeShared<FSequenceValidationRule_DuplicateKeys>(); })
112 Записывает в RuleInfo.RuleColor значение FSequenceValidationRule::GetRuleColor(RuleInfo.RuleName)
113 Возвращает RuleInfo
```

<a id="sym-515551"></a>

## UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo::__anon7105cc900102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 111 · function

```
UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo::__anon7105cc900102()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает MakeShared<FSequenceValidationRule_DuplicateKeys>()
```

<a id="sym-515552"></a>

## UE::Sequencer::FSequenceValidationRule_DuplicateKeys::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.cpp, строка 116 · function

```
void UE::Sequencer::FSequenceValidationRule_DuplicateKeys::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

AST · строки 116–127

```
118 Объявляет — UE::MovieScene::FSequenceVisitParams VisitParams;
119 Записывает в VisitParams.bVisitRootTracks значение true
120 Записывает в VisitParams.bVisitObjectBindings значение true
121 Записывает в VisitParams.bVisitSubSequences значение true
122 Записывает в VisitParams.bVisitTracks значение true
123 Записывает в VisitParams.bVisitSections значение true
125 Объявляет — FDuplicateKeysVisitor Visitor(MakeRuleInfo(), OutResults);
126 Вызывает UE::MovieScene::VisitSequence(const_cast<UMovieSceneSequence*>(InSequence), VisitParams, Visitor)
```

<a id="sym-515553"></a>

## UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.h, строка 17 · prototype

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_DuplicateKeys::MakeRuleInfo()
```

[Разбор связанной реализации](symbols-0516.md#sym-515550)

<a id="sym-515554"></a>

## UE::Sequencer::FSequenceValidationRule_DuplicateKeys::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_DuplicateKeys.h, строка 21 · prototype

```
void UE::Sequencer::FSequenceValidationRule_DuplicateKeys::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515552)

<a id="sym-515555"></a>

## UE::Sequencer::operator <

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 31 · function

```
bool UE::Sequencer::operator <(const FImportantFrameTime & A,const FImportantFrameTime & B)
```

Результат определяет оператор < для левого операнда A.FrameTime и правого операнда B.FrameTime.

AST · строки 31–34

```
33 Возвращает A.FrameTime < B.FrameTime
```

<a id="sym-515556"></a>

## UE::Sequencer::operator ==

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 36 · function

```
bool UE::Sequencer::operator ==(const FImportantFrameTime & A,const FImportantFrameTime & B)
```

Результат определяет оператор == для левого операнда A.FrameTime и правого операнда B.FrameTime.

AST · строки 36–39

```
38 Возвращает A.FrameTime == B.FrameTime
```

<a id="sym-515557"></a>

## UE::Sequencer::GetTypeHash

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 41 · function

```
uint32 UE::Sequencer::GetTypeHash(const FImportantFrameTime & A)
```

AST · строки 41–44

```
43 Возвращает HashCombine(::GetTypeHash(A.FrameTime.FrameNumber.Value), ::GetTypeHash(A.FrameTime.GetSubFrame()))
```

<a id="sym-515558"></a>

## UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::VisitTrack

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 52 · function

```
void UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::VisitTrack(UMovieSceneTrack * Track,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 52–65

```
54 Если (UMovieSceneCameraCutTrack* CameraCutTrack = Cast<UMovieSceneCameraCutTrack>(Track))
56   Перебор — for (UMovieSceneSection* CameraCutSection : CameraCutTrack->GetAllSections())
58     Объявляет — TRange<FFrameNumber> TimeRange = CameraCutSection->GetTrueRange();
59     Вызывает AddImportantTimes( TimeRange, LocalSpace, LOCTEXT("CameraCutBound", "Camera Cut Bound"), LOCTEXT("CameraCutBound", "Camera Cut Bound"))
```

<a id="sym-515559"></a>

## UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::AddImportantTimes

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 69 · function

```
void UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::AddImportantTimes(const TRange<FFrameNumber> & InTimeRange,const FSubSequenceSpace & LocalSpace,const FText & LowerTimeLabel,const FText & UpperTimeLabel)
```

AST · строки 69–90

```
73 Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = LocalSpace.RootToSequenceTransform.Inverse();
74 Если (InTimeRange.HasLowerBound())
76   Объявляет — TOptional<FFrameTime> RootTime = SequenceToRootTransform.TryTransformTime(InTimeRange.GetLowerBoundValue());
77   Если (RootTime.IsSet())
79     Вызывает ImportantTimes.FindOrAdd({ RootTime.GetValue(), LowerTimeLabel })
82 Если (InTimeRange.HasUpperBound())
84   Объявляет — TOptional<FFrameTime> RootTime = SequenceToRootTransform.TryTransformTime(InTimeRange.GetUpperBoundValue());
85   Если (RootTime.IsSet())
87     Вызывает ImportantTimes.FindOrAdd({ RootTime.GetValue(), UpperTimeLabel })
```

<a id="sym-515560"></a>

## UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::GetImportantTimes

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 92 · function

```
void UE::Sequencer::FSectionAlignmentsImportantTimeVisitor::GetImportantTimes(TArray<FImportantFrameTime> & OutImportantTimes)
```

AST · строки 92–95

```
94 Записывает в OutImportantTimes значение ImportantTimes.Array()
```

<a id="sym-515561"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::FSectionAlignmentsValidationVisitor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 108 · function

```
UE::Sequencer::FSectionAlignmentsValidationVisitor::FSectionAlignmentsValidationVisitor(const FSequenceValidationRuleInfo & InRuleInfo,TArrayView<FImportantFrameTime> InImportantTimes,FSequenceValidationResults & OutResults)
```

AST · строки 108–113

```
109 Инициализирует — : RuleInfo(InRuleInfo) , ImportantTimes(InImportantTimes) , Results(OutResults)
112 Пустое тело функции.
```

<a id="sym-515562"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::Initialize

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 115 · function

```
void UE::Sequencer::FSectionAlignmentsValidationVisitor::Initialize(const UMovieSceneSequence * InSequence)
```

AST · строки 115–126

```
117 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
119 Вызывает ImportantTimes.Sort()
120 Вызывает CurrentSubSectionTrail.Reserve(4)
123 Объявляет — const FFrameRate& DisplayRate = MovieScene->GetDisplayRate();
124 Объявляет — const FFrameRate& TickResolution = MovieScene->GetTickResolution();
125 Записывает в Threshold значение FFrameRate::TransformTime(FFrameTime(2), DisplayRate, TickResolution)
```

<a id="sym-515563"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitStartSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 128 · function

```
void UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitStartSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

Передаёт управление CurrentSubSectionTrail.Add с аргументами SubSection. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает CurrentSubSectionTrail.Add(SubSection)
```

<a id="sym-515564"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitEndSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 133 · function

```
void UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitEndSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 133–137

```
135 Вызывает ensure(CurrentSubSectionTrail.Num() > 0 && CurrentSubSectionTrail.Last() == SubSection)
136 Вызывает CurrentSubSectionTrail.Pop(EAllowShrinking::No)
```

<a id="sym-515565"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitSection

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 139 · function

```
void UE::Sequencer::FSectionAlignmentsValidationVisitor::VisitSection(UMovieSceneTrack * Track,UMovieSceneSection * Section,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 139–151

```
141 Объявляет — TRange<FFrameNumber> TimeRange = Section->GetTrueRange();
142 Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = LocalSpace.RootToSequenceTransform.Inverse();
143 Если (TimeRange.HasLowerBound())
145   Вызывает MaybeWarnAbout(Results, SequenceToRootTransform, TimeRange.GetLowerBoundValue(), Section)
147 Если (TimeRange.HasUpperBound())
149   Вызывает MaybeWarnAbout(Results, SequenceToRootTransform, TimeRange.GetUpperBoundValue(), Section)
```

<a id="sym-515566"></a>

## UE::Sequencer::FSectionAlignmentsValidationVisitor::MaybeWarnAbout

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 155 · function

```
void UE::Sequencer::FSectionAlignmentsValidationVisitor::MaybeWarnAbout(FSequenceValidationResults & OutResults,const FMovieSceneInverseSequenceTransform & SequenceToRootTransform,FFrameTime InTime,UMovieSceneSection * Section)
```

AST · строки 155–201

```
159 Объявляет — TOptional<FFrameTime> OptRootTime = SequenceToRootTransform.TryTransformTime(InTime);
160 Если (!OptRootTime.IsSet())
162   Завершает вызов без значения
165 Объявляет — const FFrameTime RootTime = OptRootTime.GetValue();
167 Объявляет — const int32 NextTimeIndex = Algo::LowerBound(ImportantTimes, FImportantFrameTime{ RootTime });
168 Объявляет — const int32 PreviousTimeIndex = NextTimeIndex - 1;
170 Объявляет — bool bDoWarn = false;
171 Объявляет — FText TimeLabel;
172 Если (ImportantTimes.IsValidIndex(PreviousTimeIndex))
174   Объявляет — const FImportantFrameTime& PreviousTime = ImportantTimes[PreviousTimeIndex];
175   Если (RootTime != PreviousTime.FrameTime && FMath::Abs((RootTime - PreviousTime.FrameTime)) <= Threshold)
177     Записывает в bDoWarn значение true
178     Записывает в TimeLabel значение PreviousTime.Label
181 Если (ImportantTimes.IsValidIndex(NextTimeIndex))
183   Объявляет — const FImportantFrameTime& NextTime = ImportantTimes[NextTimeIndex];
184   Если (RootTime != NextTime.FrameTime && FMath::Abs((RootTime - NextTime.FrameTime)) <= Threshold)
186     Записывает в bDoWarn значение true
187     Записывает в TimeLabel значение NextTime.Label
191 Если (bDoWarn)
193   Объявляет — TSharedRef<FSequenceValidationResult> NewResult = MakeShared<FSequenceValidationResult>(EMessageSeverity::Warning, Section, RuleInfo);
194   Вызывает NewResult->SetSubSectionTrail(CurrentSubSectionTrail)
195   Вызывает NewResult->SetLocalTime(InTime)
196   Вызывает NewResult->SetUserMessage(FText::Format( LOCTEXT("AlignmentWarningFmt", "Section {0} : bound is within two frames of {1}."), MovieSceneHelpers::GetDisplayPathName(Section), TimeLabel))
199   Вызывает OutResults.AddResult(NewResult)
```

<a id="sym-515567"></a>

## UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 212 · function

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo()
```

AST · строки 212–220

```
214 Объявляет — FSequenceValidationRuleInfo RuleInfo;
215 Записывает в RuleInfo.RuleName значение LOCTEXT("RuleName", "Section Alignments")
216 Записывает в RuleInfo.RuleDescription значение LOCTEXT("RuleDescription", "Check that sections are not off by a couple frames from notable frames.")
217 Записывает в RuleInfo.RuleFactory значение FOnCreateSequenceValidationRule::CreateLambda([]() { return MakeShared<FSequenceValidationRule_SectionAlignments>(); })
218 Записывает в RuleInfo.RuleColor значение FSequenceValidationRule::GetRuleColor(RuleInfo.RuleName)
219 Возвращает RuleInfo
```

<a id="sym-515568"></a>

## UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo::__anon897a08200102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 217 · function

```
UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo::__anon897a08200102()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает MakeShared<FSequenceValidationRule_SectionAlignments>()
```

<a id="sym-515569"></a>

## UE::Sequencer::FSequenceValidationRule_SectionAlignments::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.cpp, строка 222 · function

```
void UE::Sequencer::FSequenceValidationRule_SectionAlignments::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

AST · строки 222–251

```
224 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
226 Объявляет — FSectionAlignmentsImportantTimeVisitor Visitor;
229 Вызывает Visitor.AddImportantTimes( MovieScene->GetPlaybackRange(), UE::MovieScene::FSubSequenceSpace(), LOCTEXT("PlaybackRangeLowerBound", "Playback Range's Lower Bound"), LOCTEXT("PlaybackRangeUpperBound", "Playback Range's Upper Bound"))
235 Объявляет — UE::MovieScene::FSequenceVisitParams VisitParams;
236 Записывает в VisitParams.bVisitRootTracks значение true
237 Записывает в VisitParams.bVisitSubSequences значение true
238 Вызывает UE::MovieScene::VisitSequence(const_cast<UMovieSceneSequence*>(InSequence), VisitParams, Visitor)
240 Объявляет — TArray<FImportantFrameTime> ImportantTimes;
241 Вызывает Visitor.GetImportantTimes(ImportantTimes)
244 Записывает в VisitParams.bVisitObjectBindings значение true
245 Записывает в VisitParams.bVisitSections значение true
246 Записывает в VisitParams.bVisitTracks значение true
248 Объявляет — FSectionAlignmentsValidationVisitor Validator(MakeRuleInfo(), ImportantTimes, OutResults);
249 Вызывает Validator.Initialize(InSequence)
250 Вызывает UE::MovieScene::VisitSequence(const_cast<UMovieSceneSequence*>(InSequence), VisitParams, Validator)
```

<a id="sym-515570"></a>

## UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.h, строка 18 · prototype

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_SectionAlignments::MakeRuleInfo()
```

[Разбор связанной реализации](symbols-0516.md#sym-515567)

<a id="sym-515571"></a>

## UE::Sequencer::FSequenceValidationRule_SectionAlignments::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_SectionAlignments.h, строка 22 · prototype

```
void UE::Sequencer::FSequenceValidationRule_SectionAlignments::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515569)

<a id="sym-515572"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::FUnassignedBindingsAndAssetsValidationVisitor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 31 · function

```
UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::FUnassignedBindingsAndAssetsValidationVisitor(const FSequenceValidationRuleInfo & InRuleInfo,FSequenceValidationResults & OutResults)
```

AST · строки 31–35

```
32 Инициализирует — : RuleInfo(InRuleInfo) , Results(OutResults)
34 Пустое тело функции.
```

<a id="sym-515573"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::Initialize

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 37 · function

```
void UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::Initialize(const UMovieSceneSequence * InSequence)
```

AST · строки 37–42

```
39 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
41 Вызывает CurrentSubSectionTrail.Reserve(4)
```

<a id="sym-515574"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitStartSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 44 · function

```
void UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitStartSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

Передаёт управление CurrentSubSectionTrail.Add с аргументами SubSection. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает CurrentSubSectionTrail.Add(SubSection)
```

<a id="sym-515575"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitEndSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 49 · function

```
void UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitEndSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 49–53

```
51 Вызывает ensure(CurrentSubSectionTrail.Num() > 0 && CurrentSubSectionTrail.Last() == SubSection)
52 Вызывает CurrentSubSectionTrail.Pop(EAllowShrinking::No)
```

<a id="sym-515576"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitSection

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 55 · function

```
void UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::VisitSection(UMovieSceneTrack * Track,UMovieSceneSection * Section,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 55–92

```
57 Если (UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(Section))
59   Если (!AudioSection->GetSound())
61     Вызывает WarnAbout(Results, Section)
64 Иначе
64   Если (UMovieSceneCameraCutSection* CameraCutSection = Cast<UMovieSceneCameraCutSection>(Section))
66     Если (!CameraCutSection->GetCameraBindingID().IsValid())
68       Вызывает WarnAbout(Results, Section)
71   Иначе
71     Если (UMovieScene3DConstraintSection* ConstraintSection = Cast<UMovieScene3DConstraintSection>(Section))
73       Если (!ConstraintSection->GetConstraintBindingID().IsValid())
75         Вызывает WarnAbout(Results, Section)
78     Иначе
78       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
80         Если (!SubSection->GetSequence())
82           Вызывает WarnAbout(Results, Section)
85       Иначе
85         Если (UMovieSceneSkeletalAnimationSection* SkeletalAnimationSection = Cast<UMovieSceneSkeletalAnimationSection>(Section))
87           Если (!SkeletalAnimationSection->GetAnimation())
89             Вызывает WarnAbout(Results, Section)
```

<a id="sym-515577"></a>

## UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::WarnAbout

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 96 · function

```
void UE::Sequencer::FUnassignedBindingsAndAssetsValidationVisitor::WarnAbout(FSequenceValidationResults & OutResults,UMovieSceneSection * Section)
```

AST · строки 96–104

```
98 Объявляет — TSharedRef<FSequenceValidationResult> NewResult = MakeShared<FSequenceValidationResult>(EMessageSeverity::Warning, Section, RuleInfo);
99 Вызывает NewResult->SetSubSectionTrail(CurrentSubSectionTrail)
100 Вызывает NewResult->SetUserMessage(FText::Format( LOCTEXT("UnassignedBindingsAndAssetsWarningFmt", "Section {0} : contains an unassigned binding/asset."), MovieSceneHelpers::GetDisplayPathName(Section)))
103 Вызывает OutResults.AddResult(NewResult)
```

<a id="sym-515578"></a>

## UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 113 · function

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo()
```

AST · строки 113–121

```
115 Объявляет — FSequenceValidationRuleInfo RuleInfo;
116 Записывает в RuleInfo.RuleName значение LOCTEXT("RuleName", "Unassigned Bindings/Assets")
117 Записывает в RuleInfo.RuleDescription значение LOCTEXT("RuleDescription", "Check that animations, audio, subsequences, camera cuts, attach/path sections reference valid assets.")
118 Записывает в RuleInfo.RuleFactory значение FOnCreateSequenceValidationRule::CreateLambda([]() { return MakeShared<FSequenceValidationRule_UnassignedBindingsAndAssets>(); })
119 Записывает в RuleInfo.RuleColor значение FSequenceValidationRule::GetRuleColor(RuleInfo.RuleName)
120 Возвращает RuleInfo
```

<a id="sym-515579"></a>

## UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo::__anon25368ade0102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 118 · function

```
UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo::__anon25368ade0102()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — []
118 Возвращает MakeShared<FSequenceValidationRule_UnassignedBindingsAndAssets>()
```

<a id="sym-515580"></a>

## UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.cpp, строка 123 · function

```
void UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

AST · строки 123–138

```
125 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
128 Объявляет — UE::MovieScene::FSequenceVisitParams VisitParams;
129 Записывает в VisitParams.bVisitRootTracks значение true
130 Записывает в VisitParams.bVisitObjectBindings значение true
131 Записывает в VisitParams.bVisitSubSequences значение true
132 Записывает в VisitParams.bVisitTracks значение true
133 Записывает в VisitParams.bVisitSections значение true
135 Объявляет — FUnassignedBindingsAndAssetsValidationVisitor Validator(MakeRuleInfo(), OutResults);
136 Вызывает Validator.Initialize(InSequence)
137 Вызывает UE::MovieScene::VisitSequence(const_cast<UMovieSceneSequence*>(InSequence), VisitParams, Validator)
```

<a id="sym-515581"></a>

## UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.h, строка 17 · prototype

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::MakeRuleInfo()
```

[Разбор связанной реализации](symbols-0516.md#sym-515578)

<a id="sym-515582"></a>

## UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_UnassignedBindingsAndAssets.h, строка 21 · prototype

```
void UE::Sequencer::FSequenceValidationRule_UnassignedBindingsAndAssets::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515580)

<a id="sym-515583"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::FWholeSectionRangeVisitor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 25 · function

```
UE::Sequencer::FWholeSectionRangeVisitor::FWholeSectionRangeVisitor(const FSequenceValidationRuleInfo & InRuleInfo,FSequenceValidationResults & OutResults)
```

AST · строки 25–30

```
26 Инициализирует — : RuleInfo(InRuleInfo) , Results(OutResults)
29 Вызывает UpperBoundExcludedSectionClasses.Add(UMovieSceneSkeletalAnimationSection::StaticClass())
```

<a id="sym-515584"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::VisitStartSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 32 · function

```
void UE::Sequencer::FWholeSectionRangeVisitor::VisitStartSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

Передаёт управление CurrentSubSectionTrail.Add с аргументами SubSection. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CurrentSubSectionTrail.Add(SubSection)
```

<a id="sym-515585"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::VisitEndSubSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 37 · function

```
void UE::Sequencer::FWholeSectionRangeVisitor::VisitEndSubSequence(UMovieSceneSubSection * SubSection,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 37–41

```
39 Вызывает ensure(CurrentSubSectionTrail.Num() > 0 && CurrentSubSectionTrail.Last() == SubSection)
40 Вызывает CurrentSubSectionTrail.Pop(EAllowShrinking::No)
```

<a id="sym-515586"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::VisitSection

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 43 · function

```
void UE::Sequencer::FWholeSectionRangeVisitor::VisitSection(UMovieSceneTrack * Track,UMovieSceneSection * Section,const FGuid & ObjectBindingID,const FSubSequenceSpace & LocalSpace)
```

AST · строки 43–70

```
45 Объявляет — UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>();
46 Объявляет — const FFrameRate& DisplayRate = MovieScene->GetDisplayRate();
47 Объявляет — const FFrameRate& TickResolution = MovieScene->GetTickResolution();
49 Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
50 Если (SectionRange.HasLowerBound())
52   Объявляет — const FFrameNumber LowerBoundValue = SectionRange.GetLowerBoundValue();
53   Объявляет — const FFrameTime StartTime = ConvertFrameTime(LowerBoundValue, TickResolution, DisplayRate);
54   Если (StartTime.GetSubFrame() != 0.f)
56     Объявляет — const bool bIsLowerBound = true;
57     Вызывает AddWarning(Section, LowerBoundValue, bIsLowerBound)
60 Если (SectionRange.HasUpperBound() && ShouldSectionHaveWholeFrameUpperBound(Section))
62   Объявляет — const FFrameNumber UpperBoundValue = SectionRange.GetUpperBoundValue();
63   Объявляет — const FFrameTime EndTime = ConvertFrameTime(UpperBoundValue, TickResolution, DisplayRate);
64   Если (EndTime.GetSubFrame() != 0.f)
66     Объявляет — const bool bIsLowerBound = false;
67     Вызывает AddWarning(Section, UpperBoundValue, bIsLowerBound)
```

<a id="sym-515587"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::ShouldSectionHaveWholeFrameUpperBound

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 74 · function

```
bool UE::Sequencer::FWholeSectionRangeVisitor::ShouldSectionHaveWholeFrameUpperBound(UMovieSceneSection * Section)
```

AST · строки 74–85

```
76 Объявляет — UClass* SectionClass = Section->GetClass();
77 Перебор — for (TSubclassOf<UMovieSceneSection> Class : UpperBoundExcludedSectionClasses)
79   Если (SectionClass->IsChildOf(Class))
81     Возвращает false
84 Возвращает true
```

<a id="sym-515588"></a>

## UE::Sequencer::FWholeSectionRangeVisitor::AddWarning

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 87 · function

```
void UE::Sequencer::FWholeSectionRangeVisitor::AddWarning(UMovieSceneSection * Section,FFrameTime LocalTime,const bool bIsLowerBound)
```

AST · строки 87–101

```
89 Объявляет — TSharedRef<FSequenceValidationResult> NewResult = MakeShared<FSequenceValidationResult>(EMessageSeverity::Warning, Section, RuleInfo);
90 Вызывает NewResult->SetSubSectionTrail(CurrentSubSectionTrail)
91 Вызывает NewResult->SetLocalTime(LocalTime)
92 Если (bIsLowerBound)
94   Вызывает NewResult->SetUserMessage(FText::Format(LOCTEXT("WholeFrameLowerBoundWarningFmt", "Section {0} : lower bound is not on a whole frame."), MovieSceneHelpers::GetDisplayPathName(Section)))
96 Иначе
98   Вызывает NewResult->SetUserMessage(FText::Format(LOCTEXT("WholeFrameUpperBoundWarningFmt", "Section {0} : upper bound is not on a whole frame."), MovieSceneHelpers::GetDisplayPathName(Section)))
100 Вызывает Results.AddResult(NewResult)
```

<a id="sym-515589"></a>

## UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 112 · function

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo()
```

AST · строки 112–120

```
114 Объявляет — FSequenceValidationRuleInfo RuleInfo;
115 Записывает в RuleInfo.RuleName значение LOCTEXT("RuleName", "Whole Section Ranges")
116 Записывает в RuleInfo.RuleDescription значение LOCTEXT("RuleDescription", "Check that most sections start and end on whole frames.")
117 Записывает в RuleInfo.RuleFactory значение FOnCreateSequenceValidationRule::CreateLambda([]() { return MakeShared<FSequenceValidationRule_WholeSectionRanges>(); })
118 Записывает в RuleInfo.RuleColor значение FSequenceValidationRule::GetRuleColor(RuleInfo.RuleName)
119 Возвращает RuleInfo
```

<a id="sym-515590"></a>

## UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo::__anon18fac98d0102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 117 · function

```
UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo::__anon18fac98d0102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает MakeShared<FSequenceValidationRule_WholeSectionRanges>()
```

<a id="sym-515591"></a>

## UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.cpp, строка 122 · function

```
void UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

AST · строки 122–133

```
124 Объявляет — UE::MovieScene::FSequenceVisitParams VisitParams;
125 Записывает в VisitParams.bVisitRootTracks значение true
126 Записывает в VisitParams.bVisitObjectBindings значение true
127 Записывает в VisitParams.bVisitSubSequences значение true
128 Записывает в VisitParams.bVisitTracks значение true
129 Записывает в VisitParams.bVisitSections значение true
131 Объявляет — FWholeSectionRangeVisitor Visitor(MakeRuleInfo(), OutResults);
132 Вызывает UE::MovieScene::VisitSequence(const_cast<UMovieSceneSequence*>(InSequence), VisitParams, Visitor)
```

<a id="sym-515592"></a>

## UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.h, строка 17 · prototype

```
FSequenceValidationRuleInfo UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::MakeRuleInfo()
```

[Разбор связанной реализации](symbols-0516.md#sym-515589)

<a id="sym-515593"></a>

## UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/Rules/SequenceValidationRule_WholeSectionRanges.h, строка 21 · prototype

```
void UE::Sequencer::FSequenceValidationRule_WholeSectionRanges::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515591)

<a id="sym-515594"></a>

## UE::Sequencer::FSequenceValidationResult::GetSubSectionTrail

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 11 · function

```
bool UE::Sequencer::FSequenceValidationResult::GetSubSectionTrail(TArray<UMovieSceneSubSection * > & OutTrail) const
```

AST · строки 11–32

```
13 Объявляет — bool bSuccess = true;
14 Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> WeakSubSection : WeakSubSectionTrail)
16   Если (UMovieSceneSubSection* SubSection = WeakSubSection.Get())
18     Вызывает OutTrail.Add(SubSection)
20   Иначе
22     Записывает в bSuccess значение false
23     Выходит из ближайшего цикла или switch — break;
26 Если (!bSuccess)
28   Вызывает OutTrail.Reset()
29   Возвращает false
31 Возвращает true
```

<a id="sym-515595"></a>

## UE::Sequencer::FSequenceValidationResult::SetSubSectionTrail

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 34 · function

```
void UE::Sequencer::FSequenceValidationResult::SetSubSectionTrail(TArrayView<UMovieSceneSubSection * > InTrail)
```

AST · строки 34–41

```
36 Вызывает WeakSubSectionTrail.Reset()
37 Перебор — for (UMovieSceneSubSection* SubSection : InTrail)
39   Вызывает WeakSubSectionTrail.Add(SubSection)
```

<a id="sym-515596"></a>

## UE::Sequencer::FSequenceValidationResult::GetRoot

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 43 · function

```
TSharedPtr<FSequenceValidationResult> UE::Sequencer::FSequenceValidationResult::GetRoot()
```

AST · строки 43–51

```
45 Объявляет — TSharedPtr<FSequenceValidationResult> Current = SharedThis(this);
46 Цикл с условием — while (TSharedPtr<FSequenceValidationResult> Parent = Current->GetParent())
48   Записывает в Current значение Parent
50 Возвращает Current
```

<a id="sym-515597"></a>

## UE::Sequencer::FSequenceValidationResult::AddChild

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 53 · function

```
void UE::Sequencer::FSequenceValidationResult::AddChild(TSharedRef<FSequenceValidationResult> InChild)
```

AST · строки 53–60

```
55 Если (ensure(!InChild->WeakParent.IsValid()))
57   Записывает в InChild->WeakParent значение SharedThis(this)
58   Вызывает Children.Add(InChild)
```

<a id="sym-515598"></a>

## UE::Sequencer::FSequenceValidationResult::AppendChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 62 · function

```
void UE::Sequencer::FSequenceValidationResult::AppendChildren(TConstArrayView<TSharedPtr<FSequenceValidationResult>> InChildren)
```

AST · строки 62–72

```
64 Перебор — for (TSharedPtr<FSequenceValidationResult> Child : InChildren)
66   Если (Child && ensure(!Child->WeakParent.IsValid()))
68     Записывает в Child->WeakParent значение SharedThis(this)
69     Вызывает Children.Add(Child)
```

<a id="sym-515599"></a>

## UE::Sequencer::FSequenceValidationResults::AddResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 74 · function

```
void UE::Sequencer::FSequenceValidationResults::AddResult(TSharedRef<FSequenceValidationResult> InResult)
```

Передаёт управление ValidationResults.Add с аргументами InResult. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ValidationResults.Add(InResult)
```

<a id="sym-515600"></a>

## UE::Sequencer::FSequenceValidationResults::AppendResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 79 · function

```
void UE::Sequencer::FSequenceValidationResults::AppendResults(const FSequenceValidationResults & InResults)
```

Передаёт управление ValidationResults.Append с аргументами InResults.ValidationResults. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает ValidationResults.Append(InResults.ValidationResults)
```

<a id="sym-515601"></a>

## UE::Sequencer::FSequenceValidationResults::AppendResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 84 · function

```
void UE::Sequencer::FSequenceValidationResults::AppendResults(TConstArrayView<TSharedPtr<FSequenceValidationResult>> InResults)
```

Передаёт управление ValidationResults.Append с аргументами InResults. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ValidationResults.Append(InResults)
```

<a id="sym-515602"></a>

## UE::Sequencer::FSequenceValidationResults::GetResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 89 · function

```
TArrayView<const TSharedPtr<FSequenceValidationResult>> UE::Sequencer::FSequenceValidationResults::GetResults() const
```

AST · строки 89–92

```
91 Возвращает ValidationResults
```

<a id="sym-515603"></a>

## UE::Sequencer::FSequenceValidationResults::Reset

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationResult.cpp, строка 94 · function

```
void UE::Sequencer::FSequenceValidationResults::Reset()
```

Передаёт управление ValidationResults.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ValidationResults.Reset()
```

<a id="sym-515604"></a>

## UE::Sequencer::FSequenceValidationRule::GetRuleColor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationRule.cpp, строка 8 · function

```
FSlateColor UE::Sequencer::FSequenceValidationRule::GetRuleColor(const FText & InRuleName)
```

AST · строки 8–44

```
10 Если (InRuleName.IsEmpty())
12   Возвращает FSlateColor::UseForeground()
15 Объявляет — static TMap<FString, FSlateColor> RuleColorMap;
16 Если (!RuleColorMap.Contains(InRuleName.ToString()))
18   Объявляет — static int32 Count = 0;
19   Объявляет — static TArray<FSlateColor> AvailableRuleColors = { FSlateColor(FLinearColor::FromSRGBColor(FColor(253, 94, 94, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(225, 102, 182, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(187, 107, 240, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(134, 138, 253, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(51, 191, 255, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(68, 213, 191, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(95, 227, 103, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(170, 231, 85, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(247, 216, 43, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(249, 169, 31, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(254, 133, 57, 255))), FSlateColor(FLinearColor::FromSRGBColor(FColor(169, 129, 102, 255))) };
35   Вызывает RuleColorMap.Add(InRuleName.ToString(), AvailableRuleColors[Count])
37   Операция — Count++
38   Если (Count >= AvailableRuleColors.Num())
40     Записывает в Count значение 0
43 Возвращает RuleColorMap[InRuleName.ToString()]
```

<a id="sym-515605"></a>

## UE::Sequencer::FSequenceValidationRule::Run

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidationRule.cpp, строка 46 · function

```
void UE::Sequencer::FSequenceValidationRule::Run(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

Передаёт управление OnRun с аргументами InSequence, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает OnRun(InSequence, OutResults)
```

<a id="sym-515606"></a>

## UE::Sequencer::Internal::FSequenceValidatorTask::FSequenceValidatorTask

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 41 · function

```
UE::Sequencer::Internal::FSequenceValidatorTask::FSequenceValidatorTask(const UMovieSceneSequence * InSequence,TSharedPtr<const FSequenceValidationRule> InRule)
```

AST · строки 41–45

```
42 Инициализирует — : Sequence(InSequence) , ValidationRule(InRule)
44 Пустое тело функции.
```

<a id="sym-515607"></a>

## UE::Sequencer::Internal::FSequenceValidatorTask::Run

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 47 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTask::Run()
```

[Разбор связанной реализации](symbols-0516.md#sym-515619)

<a id="sym-515608"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::FSequenceValidatorTaskRunner

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 57 · function

```
UE::Sequencer::Internal::FSequenceValidatorTaskRunner::FSequenceValidatorTaskRunner(int32 InRunnerIndex)
```

AST · строки 57–57

```
57 Инициализирует — : RunnerIndex(InRunnerIndex)
57 Пустое тело функции.
```

<a id="sym-515609"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 59 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start(FSequenceValidatorTaskScheduler & InScheduler)
```

[Разбор связанной реализации](symbols-0516.md#sym-515620)

<a id="sym-515610"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::IsRunning

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 61 · function

```
bool UE::Sequencer::Internal::FSequenceValidatorTaskRunner::IsRunning() const
```

AST · строки 61–61

```
61 Возвращает bIsRunning
```

<a id="sym-515611"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::ThreadedRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 65 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTaskRunner::ThreadedRun(FSequenceValidatorTaskScheduler & InScheduler)
```

[Разбор связанной реализации](symbols-0516.md#sym-515622)

<a id="sym-515612"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::FSequenceValidatorTaskScheduler

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 80 · function

```
UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::FSequenceValidatorTaskScheduler(TArray<TSharedPtr<FSequenceValidationRuleInfo>> InRuleInfos)
```

AST · строки 80–83

```
81 Инициализирует — : ValidationRuleInfos(InRuleInfos)
82 Пустое тело функции.
```

<a id="sym-515613"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::~FSequenceValidatorTaskScheduler

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 85 · function

```
UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::~FSequenceValidatorTaskScheduler()
```

Передаёт управление ensure с аргументами !MainSignal. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ensure(!MainSignal)
```

<a id="sym-515614"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 90 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue(TArrayView<UMovieSceneSequence * > InQueue,FSimpleDelegate && InOnFinished)
```

[Разбор связанной реализации](symbols-0516.md#sym-515623)

<a id="sym-515615"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GetResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 92 · function

```
const FSequenceValidationResults & UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GetResults() const
```

Границы Ctags · строки 92–92

```
92 Возвращает Results
```

<a id="sym-515616"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::AcquireNextTask

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 96 · prototype

```
FSequenceValidatorTask * UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::AcquireNextTask(int32 InRunnerIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515626)

<a id="sym-515617"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::OnRunnerFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 97 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::OnRunnerFinished(int32 InRunnerIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515627)

<a id="sym-515618"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GatherResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 98 · prototype

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GatherResults(TArrayView<UMovieSceneSequence * > InQueue)
```

[Разбор связанной реализации](symbols-0516.md#sym-515625)

<a id="sym-515619"></a>

## UE::Sequencer::Internal::FSequenceValidatorTask::Run

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 116 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTask::Run()
```

AST · строки 116–122

```
118 Если (Sequence && ValidationRule)
120   Вызывает ValidationRule->Run(Sequence, TaskResults)
```

<a id="sym-515620"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 124 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start(FSequenceValidatorTaskScheduler & InScheduler)
```

AST · строки 124–133

```
126 Вызывает UE_LOGF(LogSequenceValidator, Log, "Starting sequence validator runner %d", RunnerIndex)
127 Записывает в bIsRunning значение true
129 Вызывает UE::Tasks::Launch( TEXT("SequenceValidatorTaskRunner"), [this, &InScheduler]() { this->ThreadedRun(InScheduler); }, UE::Tasks::ETaskPriority::Default)
```

<a id="sym-515621"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start::__anon18375ce30102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 131 · function

```
UE::Sequencer::Internal::FSequenceValidatorTaskRunner::Start::__anon18375ce30102()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this, &InScheduler]
131 Вызывает this->ThreadedRun(InScheduler)
```

<a id="sym-515622"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskRunner::ThreadedRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 135 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTaskRunner::ThreadedRun(FSequenceValidatorTaskScheduler & InScheduler)
```

AST · строки 135–153

```
137 Цикл — for (;;)
139   Объявляет — FSequenceValidatorTask* NextTask = InScheduler.AcquireNextTask(RunnerIndex);
140   Если (NextTask)
142     Вызывает NextTask->Run()
144   Иначе
146     Выходит из ближайшего цикла или switch — break;
150 Вызывает UE_LOGF(LogSequenceValidator, Log, "Stopping sequence validator runner %d", RunnerIndex)
151 Записывает в bIsRunning значение false
152 Вызывает InScheduler.OnRunnerFinished(RunnerIndex)
```

<a id="sym-515623"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 155 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue(TArrayView<UMovieSceneSequence * > InQueue,FSimpleDelegate && InOnFinished)
```

AST · строки 155–213

```
157 Вызывает ensure(!MainSignal)
158 Записывает в MainSignal значение FPlatformProcess::GetSynchEventFromPool()
161 Вызывает Tasks.Reset()
162 Перебор — for (const UMovieSceneSequence* Sequence : InQueue)
164   Перебор — for (TSharedPtr<FSequenceValidationRuleInfo> RuleInfo : ValidationRuleInfos)
166     Если (RuleInfo && RuleInfo->bIsEnabled)
168       Объявляет — TSharedRef<FSequenceValidationRule> Rule = RuleInfo->RuleFactory.Execute();
169       Вызывает Tasks.Emplace(Sequence, Rule)
174 Объявляет — const int32 ConfiguredMaxConcurrentTasks = CVarSequenceValidationMaxConcurrentTasks.GetValueOnAnyThread();
175 Объявляет — const int32 NumConcurrentTasks = ConfiguredMaxConcurrentTasks == -1 ? FPlatformMisc::NumberOfCores() : ConfiguredMaxConcurrentTasks;
177 Записывает в NextTaskIndex значение 0
178 Записывает в NumRemainingRunners значение NumConcurrentTasks
180 Вызывает UE_LOGF(LogSequenceValidator, Log, "Preparing %d sequence validator runners", NumConcurrentTasks)
181 Объявляет — TArray<FSequenceValidatorTaskRunner> Runners;
182 Вызывает Runners.Reserve(NumConcurrentTasks)
183 Цикл — for (int32 RunnerIndex = 0; RunnerIndex < NumConcurrentTasks; ++RunnerIndex)
185   Объявляет — FSequenceValidatorTaskRunner& Runner = Runners.Emplace_GetRef(RunnerIndex);
186   Вызывает Runner.Start(*this)
189 Если (ensure(MainSignal))
191   Вызывает MainSignal->Wait()
194 Вызывает UE_LOGF(LogSequenceValidator, Log, "All sequence validator runners finished!")
195 Объявляет — const bool bAllRunnersFinished = Algo::AllOf(Runners, [](const FSequenceValidatorTaskRunner& InRunner) { return !InRunner.IsRunning(); });
200 Вызывает ensure(bAllRunnersFinished)
202 Если (ensure(MainSignal))
204   Вызывает FPlatformProcess::ReturnSynchEventToPool(MainSignal)
205   Записывает в MainSignal значение nullptr
208 Вызывает GatherResults(InQueue)
210 Вызывает Tasks.Reset()
212 Вызывает InOnFinished.ExecuteIfBound()
```

<a id="sym-515624"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue::__anon18375ce30202

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 197 · function

```
UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::RunQueue::__anon18375ce30202(const FSequenceValidatorTaskRunner& InRunner)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Возвращает !InRunner.IsRunning()
```

<a id="sym-515625"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GatherResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 215 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::GatherResults(TArrayView<UMovieSceneSequence * > InQueue)
```

AST · строки 215–248

```
217 Вызывает Results.Reset()
220 Объявляет — TMap<UMovieSceneSequence*, TSharedPtr<FSequenceValidationResult>> SequenceToResult;
221 Перебор — for (UMovieSceneSequence* Sequence : InQueue)
223   Объявляет — TSharedRef<FSequenceValidationResult> SequenceResult = MakeShared<FSequenceValidationResult>((UObject*)Sequence);
224   Вызывает SequenceToResult.Add(Sequence, SequenceResult)
225   Вызывает Results.AddResult(SequenceResult)
229 Перебор — for (FSequenceValidatorTask& Task : Tasks)
231   Если (TSharedPtr<FSequenceValidationResult> SequenceResult = SequenceToResult.FindRef(Task.Sequence))
233     Вызывает SequenceResult->AppendChildren(Task.TaskResults.GetResults())
238 Перебор — for (UMovieSceneSequence* Sequence : InQueue)
240   Объявляет — TSharedPtr<FSequenceValidationResult> SequenceResult = SequenceToResult.FindRef(Sequence);
241   Если (SequenceResult && !SequenceResult->HasChildren())
243     Объявляет — TSharedRef<FSequenceValidationResult> EmptyResult = MakeShared<FSequenceValidationResult>( EMessageSeverity::Info, LOCTEXT("EmptyResultMessage", "No issues found."));
245     Вызывает SequenceResult->AddChild(EmptyResult)
```

<a id="sym-515626"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::AcquireNextTask

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 250 · function

```
FSequenceValidatorTask * UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::AcquireNextTask(int32 InRunnerIndex)
```

AST · строки 250–260

```
252 Объявляет — const int32 NewNextTaskIndex = FPlatformAtomics::InterlockedIncrement(&NextTaskIndex);
253 Объявляет — const int32 CurrentTaskIndex = NewNextTaskIndex - 1;
254 Если (CurrentTaskIndex < Tasks.Num())
256   Вызывает UE_LOGF(LogSequenceValidator, Log, "Dispatching sequence validation task %d to runner %d", CurrentTaskIndex, InRunnerIndex)
257   Возвращает &Tasks[CurrentTaskIndex]
259 Возвращает nullptr
```

<a id="sym-515627"></a>

## UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::OnRunnerFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 262 · function

```
void UE::Sequencer::Internal::FSequenceValidatorTaskScheduler::OnRunnerFinished(int32 InRunnerIndex)
```

AST · строки 262–270

```
264 Объявляет — const int32 NewNumRemainingRunners = FPlatformAtomics::InterlockedDecrement(&NumRemainingRunners);
265 Вызывает UE_LOGF(LogSequenceValidator, Log, "Sequence validator runner %d finished, %d runners remaining", InRunnerIndex, NewNumRemainingRunners)
266 Если (NewNumRemainingRunners == 0)
268   Вызывает MainSignal->Trigger()
```

<a id="sym-515628"></a>

## UE::Sequencer::FSequenceValidator::FSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 274 · function

```
UE::Sequencer::FSequenceValidator::FSequenceValidator()
```

Передаёт управление CreateValidationRuleInfos без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает CreateValidationRuleInfos()
```

<a id="sym-515629"></a>

## UE::Sequencer::FSequenceValidator::~FSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 279 · function

```
UE::Sequencer::FSequenceValidator::~FSequenceValidator()
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-515630"></a>

## UE::Sequencer::FSequenceValidator::GetQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 283 · function

```
TArrayView<UMovieSceneSequence * const> UE::Sequencer::FSequenceValidator::GetQueue() const
```

AST · строки 283–286

```
285 Возвращает ValidationQueue
```

<a id="sym-515631"></a>

## UE::Sequencer::FSequenceValidator::GetRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 288 · function

```
TArray<TSharedPtr<FSequenceValidationRuleInfo>> UE::Sequencer::FSequenceValidator::GetRules() const
```

AST · строки 288–296

```
290 Объявляет — TArray<TSharedPtr<FSequenceValidationRuleInfo>> Rules;
291 Перебор — for (TSharedRef<FSequenceValidationRuleInfo> ValidationRuleInfo : ValidationRuleInfos)
293   Вызывает Rules.Add(ValidationRuleInfo.ToSharedPtr())
295 Возвращает Rules
```

<a id="sym-515632"></a>

## UE::Sequencer::FSequenceValidator::GetResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 298 · function

```
const FSequenceValidationResults & UE::Sequencer::FSequenceValidator::GetResults() const
```

Границы Ctags · строки 298–301

```
300 Возвращает ValidationResults
```

<a id="sym-515633"></a>

## UE::Sequencer::FSequenceValidator::Queue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 303 · function

```
void UE::Sequencer::FSequenceValidator::Queue(UMovieSceneSequence * InSequence)
```

Передаёт управление ValidationQueue.AddUnique с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает ValidationQueue.AddUnique(InSequence)
```

<a id="sym-515634"></a>

## UE::Sequencer::FSequenceValidator::Queue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 308 · function

```
void UE::Sequencer::FSequenceValidator::Queue(TArrayView<UMovieSceneSequence * > InSequences)
```

AST · строки 308–314

```
310 Перебор — for (UMovieSceneSequence* Sequence : InSequences)
312   Вызывает ValidationQueue.AddUnique(Sequence)
```

<a id="sym-515635"></a>

## UE::Sequencer::FSequenceValidator::Delete

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 316 · function

```
void UE::Sequencer::FSequenceValidator::Delete(UMovieSceneSequence * InSequence)
```

Передаёт управление ValidationQueue.Remove с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает ValidationQueue.Remove(InSequence)
```

<a id="sym-515636"></a>

## UE::Sequencer::FSequenceValidator::ClearQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 321 · function

```
void UE::Sequencer::FSequenceValidator::ClearQueue()
```

Передаёт управление ValidationQueue.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает ValidationQueue.Reset()
```

<a id="sym-515637"></a>

## UE::Sequencer::FSequenceValidator::Validate

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 326 · function

```
void UE::Sequencer::FSequenceValidator::Validate(UMovieSceneSequence * InSequence)
```

AST · строки 326–331

```
328 Вызывает Queue(InSequence)
329 Вызывает StartValidation(false)
330 Вызывает ClearQueue()
```

<a id="sym-515638"></a>

## UE::Sequencer::FSequenceValidator::Validate

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 333 · function

```
void UE::Sequencer::FSequenceValidator::Validate(TArrayView<UMovieSceneSequence * > InSequences)
```

AST · строки 333–338

```
335 Вызывает Queue(InSequences)
336 Вызывает StartValidation(false)
337 Вызывает ClearQueue()
```

<a id="sym-515639"></a>

## UE::Sequencer::FSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 340 · function

```
void UE::Sequencer::FSequenceValidator::StartValidation()
```

Передаёт управление StartValidation с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает StartValidation(true)
```

<a id="sym-515640"></a>

## UE::Sequencer::FSequenceValidator::IsValidating

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 345 · function

```
bool UE::Sequencer::FSequenceValidator::IsValidating() const
```

Возвращает результат Scheduler.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает Scheduler.IsValid()
```

<a id="sym-515641"></a>

## UE::Sequencer::FSequenceValidator::GetOnValidationFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 350 · function

```
FSimpleMulticastDelegate & UE::Sequencer::FSequenceValidator::GetOnValidationFinished()
```

Границы Ctags · строки 350–353

```
352 Возвращает OnValidationFinishedDelegate
```

<a id="sym-515642"></a>

## UE::Sequencer::FSequenceValidator::CreateValidationRuleInfos

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 355 · function

```
void UE::Sequencer::FSequenceValidator::CreateValidationRuleInfos()
```

AST · строки 355–363

```
357 Объявляет — ISequenceValidatorModule& ValidationModule = FModuleManager::LoadModuleChecked<ISequenceValidatorModule>("SequenceValidator");
359 Перебор — for (const FSequenceValidationRuleInfo& ValidationRuleInfo : ValidationModule.GetValidationRules())
361   Вызывает ValidationRuleInfos.Add(MakeShared<FSequenceValidationRuleInfo>(ValidationRuleInfo))
```

<a id="sym-515643"></a>

## UE::Sequencer::FSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 365 · function

```
void UE::Sequencer::FSequenceValidator::StartValidation(bool bAsync)
```

AST · строки 365–400

```
367 Если (Scheduler.IsValid())
369   Завершает вызов без значения
372 Вызывает ValidationResults.Reset()
374 Если (ValidationQueue.IsEmpty())
376   Завершает вызов без значения
379 Объявляет — using namespace Internal;
381 Записывает в Scheduler значение MakeUnique<FSequenceValidatorTaskScheduler>(GetRules())
383 Если (bAsync)
385   Вызывает UE::Tasks::Launch(TEXT("SequenceValidatorMain"), [this]() { Scheduler->RunQueue( ValidationQueue, FSimpleDelegate::CreateRaw(this, &FSequenceValidator::OnValidationFinished)); }, UE::Tasks::ETaskPriority::Normal)
394 Иначе
396   Вызывает Scheduler->RunQueue( ValidationQueue, FSimpleDelegate::CreateRaw(this, &FSequenceValidator::OnValidationFinished))
```

<a id="sym-515644"></a>

## UE::Sequencer::FSequenceValidator::StartValidation::__anon18375ce30302

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 387 · function

```
UE::Sequencer::FSequenceValidator::StartValidation::__anon18375ce30302()
```

Лямбда AST · строки 387–391

```
386 Захват лямбды — [this]
388 Вызывает Scheduler->RunQueue( ValidationQueue, FSimpleDelegate::CreateRaw(this, &FSequenceValidator::OnValidationFinished))
```

<a id="sym-515645"></a>

## UE::Sequencer::FSequenceValidator::OnValidationFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Validation/SequenceValidator.cpp, строка 402 · function

```
void UE::Sequencer::FSequenceValidator::OnValidationFinished()
```

AST · строки 402–406

```
404 Записывает в ValidationResults значение Scheduler->GetResults()
405 Вызывает Scheduler.Reset()
```

<a id="sym-515646"></a>

## UE::Sequencer::SSequenceValidator::RegisterTabSpawners

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 32 · function

```
void UE::Sequencer::SSequenceValidator::RegisterTabSpawners()
```

AST · строки 32–45

```
34 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
36 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( SSequenceValidator::WindowName, FOnSpawnTab::CreateStatic(&SSequenceValidator::SpawnSequenceValidator) ) .SetDisplayName(LOCTEXT("TabDisplayName", "Sequence Validator")) .SetTooltipText(LOCTEXT("TabTooltipText", "Open the Sequence Validator tab.")) .SetIcon(FSlateIcon(ValidatorStyle->GetStyleSetName(), "SequenceValidator.TabIcon")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .SetCanSidebarTab(false)
```

<a id="sym-515647"></a>

## UE::Sequencer::SSequenceValidator::SpawnSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 47 · function

```
TSharedRef<SDockTab> UE::Sequencer::SSequenceValidator::SpawnSequenceValidator(const FSpawnTabArgs & Args)
```

AST · строки 47–56

```
49 Объявляет — auto NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(LOCTEXT("TabTitle", "Sequence Validator"));
53 Объявляет — TSharedRef<SWidget> MainWidget = SNew(SSequenceValidator);
54 Вызывает NomadTab->SetContent(MainWidget)
55 Возвращает NomadTab
```

<a id="sym-515648"></a>

## UE::Sequencer::SSequenceValidator::UnregisterTabSpawners

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 58 · function

```
void UE::Sequencer::SSequenceValidator::UnregisterTabSpawners()
```

AST · строки 58–64

```
60 Если (FSlateApplication::IsInitialized())
62   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SSequenceValidator::WindowName)
```

<a id="sym-515649"></a>

## UE::Sequencer::SSequenceValidator::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 66 · function

```
void UE::Sequencer::SSequenceValidator::Construct(const FArguments & InArgs)
```

AST · строки 66–143

```
68 Записывает в Validator значение MakeShared<FSequenceValidator>()
71 Объявляет — const FSequenceValidatorCommands& Commands = FSequenceValidatorCommands::Get();
72 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShareable(new FUICommandList);
73 Вызывает CommandList->MapAction( Commands.StartValidation, FExecuteAction::CreateSP(this, &SSequenceValidator::StartValidation), FCanExecuteAction::CreateSP(this, &SSequenceValidator::CanStartValidation))
79 Объявляет — TSharedRef<SWidget> MenubarContents = ConstructMenubar();
82 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ MenubarContents ] +SVerticalBox::Slot() .Padding(2.0) .FillHeight(1.f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) +SSplitter::Slot() .Value(0.4) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() [ SAssignNew(QueueWidget, SSequenceValidatorQueue) .Validator(Validator) ] + SSplitter::Slot() [ SAssignNew(RulesWidget, SSequenceValidatorRules) .Validator(Validator) ] ] +SSplitter::Slot() .Value(0.6) [ SAssignNew(ResultsWidget, SSequenceValidatorResults) .Validator(Validator) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.f, 8.f) [ SNew(STextBlock) .Text(this, &SSequenceValidator::GetValidationStatusText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(4.f, 8.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("StartValidation", "Start Validation")) .ToolTipText(LOCTEXT("StartValidationTooltip", "Start validating the sequences in the queue")) .OnClicked(FOnClicked::CreateLambda([this]() { StartValidation(); return FReply::Handled(); })) .IsEnabled_Lambda([this]() -> bool { return this->CanStartValidation(); }) ] ] ]
```

<a id="sym-515650"></a>

## UE::Sequencer::SSequenceValidator::Construct::__anon10c6af020102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 138 · function

```
UE::Sequencer::SSequenceValidator::Construct::__anon10c6af020102()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Вызывает StartValidation()
138 Возвращает FReply::Handled()
```

<a id="sym-515651"></a>

## UE::Sequencer::SSequenceValidator::Construct::__anon10c6af020202

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 139 · function

```
bool UE::Sequencer::SSequenceValidator::Construct::__anon10c6af020202()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает this->CanStartValidation()
```

<a id="sym-515652"></a>

## UE::Sequencer::SSequenceValidator::ConstructMenubar

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 145 · function

```
TSharedRef<SWidget> UE::Sequencer::SSequenceValidator::ConstructMenubar()
```

AST · строки 145–158

```
147 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
148 Если (!ToolMenus->IsMenuRegistered(SSequenceValidator::MenubarName))
150   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
152   Объявляет — UToolMenu* Menubar = ToolMenus->RegisterMenu( SSequenceValidator::MenubarName, NAME_None, EMultiBoxType::MenuBar);
156 Объявляет — FToolMenuContext MenubarContext;
157 Возвращает ToolMenus->GenerateWidget(SSequenceValidator::MenubarName, MenubarContext)
```

<a id="sym-515653"></a>

## UE::Sequencer::SSequenceValidator::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 160 · function

```
void UE::Sequencer::SSequenceValidator::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 160–170

```
162 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
164 Если (bWaitingForValidationToFinish && !Validator->IsValidating())
166   Записывает в bWaitingForValidationToFinish значение false
168   Вызывает ResultsWidget->RequestListRefresh()
```

<a id="sym-515654"></a>

## UE::Sequencer::SSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 172 · function

```
void UE::Sequencer::SSequenceValidator::StartValidation()
```

AST · строки 172–176

```
174 Записывает в bWaitingForValidationToFinish значение true
175 Вызывает Validator->StartValidation()
```

<a id="sym-515655"></a>

## UE::Sequencer::SSequenceValidator::CanStartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 178 · function

```
bool UE::Sequencer::SSequenceValidator::CanStartValidation() const
```

AST · строки 178–181

```
180 Возвращает !Validator->IsValidating()
```

<a id="sym-515656"></a>

## UE::Sequencer::SSequenceValidator::GetValidationStatusVisibility

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 183 · function

```
EVisibility UE::Sequencer::SSequenceValidator::GetValidationStatusVisibility() const
```

AST · строки 183–186

```
185 Возвращает Validator->IsValidating() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-515657"></a>

## UE::Sequencer::SSequenceValidator::GetValidationStatusText

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.cpp, строка 188 · function

```
FText UE::Sequencer::SSequenceValidator::GetValidationStatusText() const
```

AST · строки 188–193

```
190 Возвращает Validator->IsValidating() ? FText::Format(LOCTEXT("ValidationStatus_Running", "Validating {0} sequences..."), Validator->GetQueue().Num()) : LOCTEXT("ValidationStatus_Waiting", "Ready to validate")
```

<a id="sym-515658"></a>

## UE::Sequencer::SSequenceValidator::RegisterTabSpawners

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 31 · prototype

```
void UE::Sequencer::SSequenceValidator::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0516.md#sym-515646)

<a id="sym-515659"></a>

## UE::Sequencer::SSequenceValidator::SpawnSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 32 · prototype

```
TSharedRef<SDockTab> UE::Sequencer::SSequenceValidator::SpawnSequenceValidator(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0516.md#sym-515647)

<a id="sym-515660"></a>

## UE::Sequencer::SSequenceValidator::UnregisterTabSpawners

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 33 · prototype

```
void UE::Sequencer::SSequenceValidator::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0516.md#sym-515648)

<a id="sym-515661"></a>

## UE::Sequencer::SSequenceValidator::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 37 · function

```
UE::Sequencer::SSequenceValidator::SLATE_BEGIN_ARGS(SSequenceValidator)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-515662"></a>

## UE::Sequencer::SSequenceValidator::SLATE_END_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 39 · prototype

```
UE::Sequencer::SSequenceValidator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-515663"></a>

## UE::Sequencer::SSequenceValidator::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 46 · prototype

```
void UE::Sequencer::SSequenceValidator::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515653)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-515664"></a>

## UE::Sequencer::SSequenceValidator::ConstructMenubar

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SSequenceValidator::ConstructMenubar()
```

[Разбор связанной реализации](symbols-0516.md#sym-515652)

<a id="sym-515665"></a>

## UE::Sequencer::SSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 52 · prototype

```
void UE::Sequencer::SSequenceValidator::StartValidation()
```

[Разбор связанной реализации](symbols-0516.md#sym-515654)

<a id="sym-515666"></a>

## UE::Sequencer::SSequenceValidator::CanStartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 53 · prototype

```
bool UE::Sequencer::SSequenceValidator::CanStartValidation() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515655)

<a id="sym-515667"></a>

## UE::Sequencer::SSequenceValidator::GetValidationStatusVisibility

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 55 · prototype

```
EVisibility UE::Sequencer::SSequenceValidator::GetValidationStatusVisibility() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515656)

<a id="sym-515668"></a>

## UE::Sequencer::SSequenceValidator::GetValidationStatusText

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidator.h, строка 56 · prototype

```
FText UE::Sequencer::SSequenceValidator::GetValidationStatusText() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515657)

<a id="sym-515669"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 24 · function

```
UE::Sequencer::SSequenceValidatorQueueEntry::SLATE_BEGIN_ARGS(SSequenceValidatorQueueEntry)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-515670"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 26 · prototype

```
UE::Sequencer::SSequenceValidatorQueueEntry::SLATE_ARGUMENT(TWeakObjectPtr<UMovieSceneSequence>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515671"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::GetThumbnailBorder

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 33 · prototype

```
const FSlateBrush * UE::Sequencer::SSequenceValidatorQueueEntry::GetThumbnailBorder() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515674)

<a id="sym-515672"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::GetSequenceName

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 34 · prototype

```
FText UE::Sequencer::SSequenceValidatorQueueEntry::GetSequenceName() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515675)

<a id="sym-515673"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 44 · function

```
void UE::Sequencer::SSequenceValidatorQueueEntry::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 44–106

```
46 Операция — using FSuperRowType = STableRow<UMovieSceneSequence*>;
48 Записывает в WeakItem значение InArgs._Item
50 Объявляет — FIntPoint ThumbnailSize(48, 48);
51 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = UThumbnailManager::Get().GetSharedThumbnailPool();
53 Объявляет — FAssetData AssetData(WeakItem.Get());
54 Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(AssetData, ThumbnailSize.X, ThumbnailSize.Y, ThumbnailPool)
55 Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
57 Операция — ChildSlot .Padding(0, 3, 5, 0) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(0, 0, 4, 4) .Visibility(EVisibility::SelfHitTestInvisible) .BorderImage(FAppStyle::Get().GetBrush("PropertyEditor.AssetTileItem.DropShadow")) [ SNew(SOverlay) +SOverlay::Slot() .Padding(1.0f) [ SAssignNew(ThumbnailBorder, SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SBox) .WidthOverride(ThumbnailSize.X) .HeightOverride(ThumbnailSize.Y) [ AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig) ] ] ] +SOverlay::Slot() [ SNew(SImage) .Image(this, &SSequenceValidatorQueueEntry::GetThumbnailBorder) .Visibility(EVisibility::SelfHitTestInvisible) ] ] ] +SHorizontalBox::Slot() .Padding(8, 4, 4, 4) .FillWidth(1.f) [ SNew(STextBlock) .Text(this, &SSequenceValidatorQueueEntry::GetSequenceName) ] ]
103 Вызывает FSuperRowType::ConstructInternal( FSuperRowType::FArguments(), OwnerTable)
```

<a id="sym-515674"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::GetThumbnailBorder

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 108 · function

```
const FSlateBrush * UE::Sequencer::SSequenceValidatorQueueEntry::GetThumbnailBorder() const
```

AST · строки 108–114

```
110 Объявляет — static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered");
111 Объявляет — static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder");
113 Возвращает ThumbnailBorder->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName)
```

<a id="sym-515675"></a>

## UE::Sequencer::SSequenceValidatorQueueEntry::GetSequenceName

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 116 · function

```
FText UE::Sequencer::SSequenceValidatorQueueEntry::GetSequenceName() const
```

AST · строки 116–123

```
118 Если (UMovieSceneSequence* Item = WeakItem.Get())
120   Возвращает Item->GetDisplayName()
122 Возвращает FText::GetEmpty()
```

<a id="sym-515676"></a>

## UE::Sequencer::SSequenceValidatorQueue::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 125 · function

```
void UE::Sequencer::SSequenceValidatorQueue::Construct(const FArguments & InArgs)
```

AST · строки 125–185

```
127 Записывает в Validator значение InArgs._Validator
129 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
131 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 4.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ValidatorStyle->GetBrush("SequenceValidator.QueueTitleIcon")) ] + SHorizontalBox::Slot() .Padding(0.f, 4.f) .FillWidth(1.f) [ SNew(STextBlock) .Margin(4.f) .Text(LOCTEXT("QueueTitle", "Queue")) .TextStyle(ValidatorStyle, "SequenceValidator.PanelTitleText") ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(8.f, 8.f) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddSequence_Label", "Add")) .ToolTipText(LOCTEXT("AddSequence_ToolTip", "Add a sequence to the queue")) .OnGetMenuContent(this, &SSequenceValidatorQueue::GenerateAddSequenceMenu) ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ListView, SListView<UMovieSceneSequence*>) .ListItemsSource(&ItemSource) .OnGenerateRow(this, &SSequenceValidatorQueue::OnListGenerateItemRow) .OnContextMenuOpening(this, &SSequenceValidatorQueue::GetContextMenuContent) ] ]
```

<a id="sym-515677"></a>

## UE::Sequencer::SSequenceValidatorQueue::GenerateAddSequenceMenu

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 188 · function

```
TSharedRef<SWidget> UE::Sequencer::SSequenceValidatorQueue::GenerateAddSequenceMenu()
```

AST · строки 188–201

```
190 Объявляет — FAssetPickerConfig PickerConfig;
191 Записывает в PickerConfig.bAllowNullSelection значение false
192 Записывает в PickerConfig.bFocusSearchBoxWhenOpened значение true
193 Записывает в PickerConfig.Filter.bRecursiveClasses значение true
194 Вызывает PickerConfig.Filter.ClassPaths.Add(UMovieSceneSequence::StaticClass()->GetClassPathName())
195 Записывает в PickerConfig.SelectionMode значение ESelectionMode::Single
196 Записывает в PickerConfig.InitialAssetViewType значение EAssetViewType::List
197 Записывает в PickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSequenceValidatorQueue::OnAddSequence)
198 Записывает в PickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SSequenceValidatorQueue::OnAddSequences)
200 Возвращает IContentBrowserSingleton::Get().CreateAssetPicker(PickerConfig)
```

<a id="sym-515678"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnAddSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 203 · function

```
void UE::Sequencer::SSequenceValidatorQueue::OnAddSequence(const FAssetData & SelectedAsset)
```

AST · строки 203–211

```
205 Если (UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(SelectedAsset.GetAsset()))
207   Вызывает Validator->Queue(Sequence)
210 Вызывает RequestListRefresh()
```

<a id="sym-515679"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnAddSequences

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 213 · function

```
void UE::Sequencer::SSequenceValidatorQueue::OnAddSequences(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 213–224

```
215 Перебор — for (const FAssetData& AssetData : ActivatedAssets)
217   Если (UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(AssetData.GetAsset()))
219     Вызывает Validator->Queue(Sequence)
223 Вызывает RequestListRefresh()
```

<a id="sym-515680"></a>

## UE::Sequencer::SSequenceValidatorQueue::DeleteSequences

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 226 · function

```
void UE::Sequencer::SSequenceValidatorQueue::DeleteSequences()
```

AST · строки 226–233

```
228 Перебор — for (UMovieSceneSequence* Sequence : ListView->GetSelectedItems())
230   Вызывает Validator->Delete(Sequence)
232 Вызывает RequestListRefresh()
```

<a id="sym-515681"></a>

## UE::Sequencer::SSequenceValidatorQueue::ClearQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 235 · function

```
void UE::Sequencer::SSequenceValidatorQueue::ClearQueue()
```

AST · строки 235–240

```
237 Вызывает Validator->ClearQueue()
239 Вызывает RequestListRefresh()
```

<a id="sym-515682"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnListGenerateItemRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 242 · function

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorQueue::OnListGenerateItemRow(UMovieSceneSequence * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 242–246

```
244 Возвращает SNew(SSequenceValidatorQueueEntry, OwnerTable) .Item(Item)
```

<a id="sym-515683"></a>

## UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 248 · function

```
TSharedPtr<SWidget> UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent()
```

AST · строки 248–276

```
250 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
251 Вызывает MenuBuilder.BeginSection("Edit")
252 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteFromQueue", "Delete from Queue"), LOCTEXT("DeleteFromQueue_Tooltip", "Delete the selected sequences from the queue"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSequenceValidatorQueue::DeleteSequences), FCanExecuteAction::CreateLambda([this] { return ListView->GetNumItemsSelected() > 0; }) ), NAME_None, EUserInterfaceActionType::Button )
263 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearQueue", "Clear Queue"), LOCTEXT("ClearQueue_Tooltip", "Clear all the sequences from the queue"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSequenceValidatorQueue::ClearQueue) ), NAME_None, EUserInterfaceActionType::Button )
273 Вызывает MenuBuilder.EndSection()
275 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-515684"></a>

## UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent::__anon05c292670102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 258 · function

```
UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent::__anon05c292670102
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-515685"></a>

## UE::Sequencer::SSequenceValidatorQueue::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 278 · function

```
void UE::Sequencer::SSequenceValidatorQueue::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 278–290

```
280 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
282 Если (bUpdateItemSource)
284   Записывает в bUpdateItemSource значение false
286   Вызывает UpdateItemSource()
288   Вызывает ListView->RequestListRefresh()
```

<a id="sym-515686"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnDragEnter

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 292 · function

```
void UE::Sequencer::SSequenceValidatorQueue::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление SCompoundWidget::OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-515687"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnDrop

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 297 · function

```
FReply UE::Sequencer::SSequenceValidatorQueue::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 297–326

```
299 Объявляет — TArray<UMovieSceneSequence*> DroppedSequences;
301 Если (TSharedPtr<FAssetDragDropOp> AssetDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>())
303   Объявляет — const TArray<FAssetData>& Assets = AssetDragDropOp->GetAssets();
304   Перебор — for (const FAssetData& Asset : Assets)
306     Объявляет — const UClass* AssetClass = Asset.GetClass();
307     Если (AssetClass && AssetClass->IsChildOf<UMovieSceneSequence>())
309       Если (UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(Asset.GetAsset()))
311         Вызывает DroppedSequences.Add(Sequence)
317 Если (!DroppedSequences.IsEmpty())
319   Вызывает Validator->Queue(DroppedSequences)
320   Вызывает RequestListRefresh()
322   Возвращает FReply::Handled()
325 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-515688"></a>

## UE::Sequencer::SSequenceValidatorQueue::RequestListRefresh

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 328 · function

```
void UE::Sequencer::SSequenceValidatorQueue::RequestListRefresh()
```

Выполняет присваивание bUpdateItemSource из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в bUpdateItemSource значение true
```

<a id="sym-515689"></a>

## UE::Sequencer::SSequenceValidatorQueue::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.cpp, строка 333 · function

```
void UE::Sequencer::SSequenceValidatorQueue::UpdateItemSource()
```

AST · строки 333–341

```
335 Вызывает ItemSource.Reset()
337 Перебор — for (UMovieSceneSequence* Sequence : Validator->GetQueue())
339   Вызывает ItemSource.Add(Sequence)
```

<a id="sym-515690"></a>

## UE::Sequencer::SSequenceValidatorQueue::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 19 · function

```
UE::Sequencer::SSequenceValidatorQueue::SLATE_BEGIN_ARGS(SSequenceValidatorQueue)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-515691"></a>

## UE::Sequencer::SSequenceValidatorQueue::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 21 · prototype

```
UE::Sequencer::SSequenceValidatorQueue::SLATE_ARGUMENT(TSharedPtr<FSequenceValidator>,Validator)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515692"></a>

## UE::Sequencer::SSequenceValidatorQueue::RequestListRefresh

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 26 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0516.md#sym-515688)

<a id="sym-515693"></a>

## UE::Sequencer::SSequenceValidatorQueue::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 31 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515685)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-515694"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnDragEnter

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 32 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0516.md#sym-515686)

<a id="sym-515695"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnDrop

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 33 · prototype

```
FReply UE::Sequencer::SSequenceValidatorQueue::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0516.md#sym-515687)

<a id="sym-515696"></a>

## UE::Sequencer::SSequenceValidatorQueue::GenerateAddSequenceMenu

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SSequenceValidatorQueue::GenerateAddSequenceMenu()
```

[Разбор связанной реализации](symbols-0516.md#sym-515677)

<a id="sym-515697"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnAddSequence

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 38 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::OnAddSequence(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-0516.md#sym-515678)

<a id="sym-515698"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnAddSequences

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 39 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::OnAddSequences(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-0516.md#sym-515679)

<a id="sym-515699"></a>

## UE::Sequencer::SSequenceValidatorQueue::DeleteSequences

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 40 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::DeleteSequences()
```

[Разбор связанной реализации](symbols-0516.md#sym-515680)

<a id="sym-515700"></a>

## UE::Sequencer::SSequenceValidatorQueue::ClearQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 41 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::ClearQueue()
```

[Разбор связанной реализации](symbols-0516.md#sym-515681)

<a id="sym-515701"></a>

## UE::Sequencer::SSequenceValidatorQueue::OnListGenerateItemRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 43 · prototype

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorQueue::OnListGenerateItemRow(UMovieSceneSequence * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0516.md#sym-515682)

<a id="sym-515702"></a>

## UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 44 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::SSequenceValidatorQueue::GetContextMenuContent()
```

[Разбор связанной реализации](symbols-0516.md#sym-515683)

<a id="sym-515703"></a>

## UE::Sequencer::SSequenceValidatorQueue::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorQueue.h, строка 46 · prototype

```
void UE::Sequencer::SSequenceValidatorQueue::UpdateItemSource()
```

[Разбор связанной реализации](symbols-0516.md#sym-515689)

<a id="sym-515704"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 33 · function

```
UE::Sequencer::SSequenceValidatorResultEntry::SLATE_BEGIN_ARGS(SSequenceValidatorResultEntry)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-515705"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 35 · prototype

```
UE::Sequencer::SSequenceValidatorResultEntry::SLATE_ARGUMENT(TSharedPtr<FSequenceValidationResult>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515706"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetIcon

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 42 · prototype

```
const FSlateBrush * UE::Sequencer::SSequenceValidatorResultEntry::GetIcon() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515711)

<a id="sym-515707"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetColorAndOpacity

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 43 · prototype

```
FSlateColor UE::Sequencer::SSequenceValidatorResultEntry::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515712)

<a id="sym-515708"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetMessage

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 44 · prototype

```
FText UE::Sequencer::SSequenceValidatorResultEntry::GetMessage() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515713)

<a id="sym-515709"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 51 · function

```
void UE::Sequencer::SSequenceValidatorResultEntry::Construct(const FArguments & InArgs)
```

AST · строки 51–134

```
53 Записывает в WeakItem значение InArgs._Item
55 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
57 Объявляет — TSharedPtr<SHorizontalBox> ResultBox;
59 Объявляет — TSharedPtr<FSequenceValidationResult> Item = WeakItem.Pin();
61 Если (Item && Item->GetChildren().Num() > 0)
63   Если (!ResultBox)
65     Записывает в ResultBox значение SNew(SHorizontalBox)
69   Объявляет — TSet<FString> RuleInfoNames;
70   Перебор — for (TSharedPtr<FSequenceValidationResult> Child : Item->GetChildren())
72     Объявляет — const FSequenceValidationRuleInfo& RuleInfo = Child->GetRuleInfo();
73     Если (RuleInfo.RuleName.IsEmpty() || RuleInfoNames.Contains(RuleInfo.RuleName.ToString()))
75       Переходит к следующей итерации — continue;
77     Вызывает RuleInfoNames.Add(RuleInfo.RuleName.ToString())
79     Операция — ResultBox->AddSlot() .Padding(FMargin(4, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(ValidatorStyle->GetBrush("ValidationRule.Rule")) .ColorAndOpacity_Lambda([RuleInfo]{ return RuleInfo.RuleColor; }) ]
89   Если (RuleInfoNames.Num() == 0)
91     Операция — ResultBox->AddSlot() .Padding(FMargin(4, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(ValidatorStyle->GetBrush("ValidationResult.Pass")) ]
101 Операция — ChildSlot .Padding(0, 4, 5, 4) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SImage) .Image(this, &SSequenceValidatorResultEntry::GetIcon) .ColorAndOpacity(this, &SSequenceValidatorResultEntry::GetColorAndOpacity) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(STextBlock) .Text(this, &SSequenceValidatorResultEntry::GetMessage) .AutoWrapText(true) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 2) [ ResultBox.IsValid() ? ResultBox.ToSharedRef() : SNullWidget::NullWidget ] ]
```

<a id="sym-515710"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::Construct::__anone3508d540102

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 85 · function

```
UE::Sequencer::SSequenceValidatorResultEntry::Construct::__anone3508d540102
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [RuleInfo]
85 Возвращает RuleInfo.RuleColor
```

<a id="sym-515711"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetIcon

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 136 · function

```
const FSlateBrush * UE::Sequencer::SSequenceValidatorResultEntry::GetIcon() const
```

AST · строки 136–159

```
138 Если (TSharedPtr<FSequenceValidationResult> Item = WeakItem.Pin())
140   Если (UObject* Target = Item->GetTarget())
142     Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
144     Если (Target->IsA<UMovieSceneSection>())
146       Возвращает ValidatorStyle->GetBrush("ValidationResult.Section")
148     Иначе
148       Если (Target->IsA<UMovieSceneTrack>())
150         Возвращает ValidatorStyle->GetBrush("ValidationResult.Track")
152       Иначе
152         Если (Target->IsA<UMovieSceneSequence>())
154           Возвращает ValidatorStyle->GetBrush("ValidationResult.Sequence")
158 Возвращает nullptr
```

<a id="sym-515712"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetColorAndOpacity

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 161 · function

```
FSlateColor UE::Sequencer::SSequenceValidatorResultEntry::GetColorAndOpacity() const
```

AST · строки 161–169

```
163 Если (TSharedPtr<FSequenceValidationResult> Item = WeakItem.Pin())
165   Возвращает Item->GetRuleInfo().RuleColor
168 Возвращает FSlateColor::UseForeground()
```

<a id="sym-515713"></a>

## UE::Sequencer::SSequenceValidatorResultEntry::GetMessage

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 171 · function

```
FText UE::Sequencer::SSequenceValidatorResultEntry::GetMessage() const
```

AST · строки 171–188

```
173 Если (TSharedPtr<FSequenceValidationResult> Item = WeakItem.Pin())
175   Объявляет — const FText& UserMessage = Item->GetUserMessage();
176   Если (!UserMessage.IsEmpty())
178     Возвращает UserMessage
181   Объявляет — UObject* Target = Item->GetTarget();
182   Если (Target)
184     Возвращает FText::FromString(GetNameSafe(Target))
187 Возвращает FText::GetEmpty()
```

<a id="sym-515714"></a>

## UE::Sequencer::SSequenceValidatorResults::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 190 · function

```
void UE::Sequencer::SSequenceValidatorResults::Construct(const FArguments & InArgs)
```

AST · строки 190–251

```
192 Записывает в Validator значение InArgs._Validator
194 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
196 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 4.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ValidatorStyle->GetBrush("SequenceValidator.ResultsTitleIcon")) ] + SHorizontalBox::Slot() .Padding(0.f, 4.f) .FillWidth(1.f) [ SNew(STextBlock) .Margin(4.f) .Text(LOCTEXT("ResultsTitle", "Results")) .TextStyle(ValidatorStyle, "SequenceValidator.PanelTitleText") ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSequenceValidatorResults::GetEmptyResultsMessageVisibility) [ SNew(STextBlock) .Text(LOCTEXT("EmptyResultsMessage", "All good!")) ] ] +SOverlay::Slot() [ SAssignNew(TreeView, STreeView<FTreeItemPtr>) .TreeItemsSource(&ItemSource) .OnGenerateRow(this, &SSequenceValidatorResults::OnTreeViewGenerateRow) .OnGetChildren(this, &SSequenceValidatorResults::OnTreeViewGetChildren) .OnMouseButtonDoubleClick(this, &SSequenceValidatorResults::OnTreeViewMouseButtonDoubleClick) ] ] ]
```

<a id="sym-515715"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewGenerateRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 253 · function

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorResults::OnTreeViewGenerateRow(TSharedPtr<FSequenceValidationResult> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 253–262

```
255 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
256 Возвращает SNew(STableRow<TSharedPtr<FSequenceValidationResult>>, OwnerTable) .Style(&ValidatorStyle->GetWidgetStyle<FTableRowStyle>("ValidationResult.RowStyle")) [ SNew(SSequenceValidatorResultEntry) .Item(Item) ]
```

<a id="sym-515716"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewGetChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 264 · function

```
void UE::Sequencer::SSequenceValidatorResults::OnTreeViewGetChildren(FTreeItemPtr Item,TArray<FTreeItemPtr> & OutChildren)
```

AST · строки 264–267

```
266 Вызывает OutChildren.Append(Item->GetChildren())
```

<a id="sym-515717"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewMouseButtonDoubleClick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 269 · function

```
void UE::Sequencer::SSequenceValidatorResults::OnTreeViewMouseButtonDoubleClick(FTreeItemPtr Item)
```

AST · строки 269–380

```
271 Объявляет — TSharedPtr<FSequenceValidationResult> RootItem = Item->GetRoot();
272 Если (!RootItem)
274   Завершает вызов без значения
277 Объявляет — UObject* Asset = RootItem->GetTarget();
278 Если (!Asset)
280   Завершает вызов без значения
284 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
286 Объявляет — FScopedSlowTask SlowTask(1.f, LOCTEXT("OpenSequenceSlowTask", "Loading sequence..."));
287 Вызывает SlowTask.MakeDialog()
288 Вызывает SlowTask.EnterProgressFrame()
290 Вызывает AssetEditorSubsystem->OpenEditorForAsset(Asset)
293 Объявляет — TSharedPtr<ISequencer> Sequencer;
294 Если (Asset->IsA<ULevelSequence>())
296   Объявляет — ILevelSequenceEditorToolkit* SequencerEditor = (ILevelSequenceEditorToolkit*)AssetEditorSubsystem->FindEditorForAsset(Asset, true);
297   Если (SequencerEditor)
299     Записывает в Sequencer значение SequencerEditor->GetSequencer()
303 Если (!ensureMsgf(Sequencer, TEXT("Couldn't open Sequencer editor for root sequence '%s'"), *GetNameSafe(Asset)))
305   Завершает вызов без значения
308 Объявляет — TSharedPtr<FSequencerSelection> Selection = Sequencer->GetViewModel()->GetSelection();
310 Объявляет — const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
311 Если (!bAdd)
313   Вызывает Selection->Empty()
316 Объявляет — UObject* Target = Item->GetTarget();
317 Если (Target)
321   Вызывает Sequencer->PopToSequenceInstance(MovieSceneSequenceID::Root)
322   Объявляет — TArray<UMovieSceneSubSection*> SubSectionTrail;
323   Вызывает Item->GetSubSectionTrail(SubSectionTrail)
324   Перебор — for (UMovieSceneSubSection* SubSection : SubSectionTrail)
326     Вызывает Sequencer->FocusSequenceInstance(*SubSection)
330   Если (UMovieSceneTrack* TargetTrack = Cast<UMovieSceneTrack>(Target))
332     Вызывает Sequencer->SelectTrack(TargetTrack)
334   Иначе
334     Если (UMovieSceneSection* TargetSection = Cast<UMovieSceneSection>(Target))
336       Вызывает Sequencer->SelectSection(TargetSection)
339   Объявляет — FTargetKeys TargetKeys = Item->GetTargetKeys();
340   Если (TargetKeys.Channel != nullptr)
342     Объявляет — TSharedPtr<FChannelModel> ChannelModel;
344     Перебор — for (const FViewModelPtr TrackAreaItem : Selection->TrackArea)
346       Если (const TViewModelPtr<FSectionModel> SectionModel = TrackAreaItem.ImplicitCast())
348         Объявляет — TParentFirstChildIterator<FChannelGroupModel> KeyAreaNodes = SectionModel->GetParentSectionOwnerModel().AsModel()->GetDescendantsOfType<FChannelGroupModel>();
349         Перебор — for (const TViewModelPtr<FChannelGroupModel>& KeyAreaNode : KeyAreaNodes)
351           Объявляет — TSharedPtr<FChannelModel> KeyAreaChannelModel = KeyAreaNode->GetChannel(SectionModel);
352           Если (KeyAreaChannelModel && KeyAreaChannelModel->GetChannel() == TargetKeys.Channel)
354             Записывает в ChannelModel значение KeyAreaChannelModel
355             Выходит из ближайшего цикла или switch — break;
359       Если (ChannelModel)
361         Выходит из ближайшего цикла или switch — break;
365     Если (ChannelModel)
367       Перебор — for (FKeyHandle KeyHandle : TargetKeys.KeyHandles)
369         Вызывает Selection->KeySelection.Select(ChannelModel, KeyHandle)
375   Если (Item->HasLocalTime())
377     Вызывает Sequencer->SetLocalTime(Item->GetLocalTime())
```

<a id="sym-515718"></a>

## UE::Sequencer::SSequenceValidatorResults::GetEmptyResultsMessageVisibility

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 382 · function

```
EVisibility UE::Sequencer::SSequenceValidatorResults::GetEmptyResultsMessageVisibility() const
```

AST · строки 382–385

```
384 Возвращает ItemSource.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-515719"></a>

## UE::Sequencer::SSequenceValidatorResults::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 387 · function

```
void UE::Sequencer::SSequenceValidatorResults::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 387–419

```
389 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
391 Если (bUpdateItemSource)
393   Записывает в bUpdateItemSource значение false
395   Вызывает UpdateItemSource()
397   Вызывает TreeView->RequestTreeRefresh()
399   Перебор — for (FTreeItemPtr Item : ItemSource)
402     Объявляет — bool bPassed = true;
403     Если (Item->GetChildren().Num() > 0)
405       Перебор — for (TSharedPtr<FSequenceValidationResult> Child : Item->GetChildren())
407         Объявляет — const FSequenceValidationRuleInfo& RuleInfo = Child->GetRuleInfo();
408         Если (!RuleInfo.RuleName.IsEmpty())
410           Записывает в bPassed значение false
411           Выходит из ближайшего цикла или switch — break;
416     Вызывает TreeView->SetItemExpansion(Item, !bPassed)
```

<a id="sym-515720"></a>

## UE::Sequencer::SSequenceValidatorResults::RequestListRefresh

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 421 · function

```
void UE::Sequencer::SSequenceValidatorResults::RequestListRefresh()
```

Выполняет присваивание bUpdateItemSource из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–424

```
423 Записывает в bUpdateItemSource значение true
```

<a id="sym-515721"></a>

## UE::Sequencer::SSequenceValidatorResults::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.cpp, строка 426 · function

```
void UE::Sequencer::SSequenceValidatorResults::UpdateItemSource()
```

AST · строки 426–435

```
428 Вызывает ItemSource.Reset()
430 Объявляет — const FSequenceValidationResults& Results = Validator->GetResults();
431 Перебор — for (TSharedPtr<FSequenceValidationResult> Result : Results.GetResults())
433   Вызывает ItemSource.Add(Result)
```

<a id="sym-515722"></a>

## UE::Sequencer::SSequenceValidatorResults::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 18 · function

```
UE::Sequencer::SSequenceValidatorResults::SLATE_BEGIN_ARGS(SSequenceValidatorResults)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-515723"></a>

## UE::Sequencer::SSequenceValidatorResults::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 20 · prototype

```
UE::Sequencer::SSequenceValidatorResults::SLATE_ARGUMENT(TSharedPtr<FSequenceValidator>,Validator)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515724"></a>

## UE::Sequencer::SSequenceValidatorResults::RequestListRefresh

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 25 · prototype

```
void UE::Sequencer::SSequenceValidatorResults::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0516.md#sym-515720)

<a id="sym-515725"></a>

## UE::Sequencer::SSequenceValidatorResults::Tick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 30 · prototype

```
void UE::Sequencer::SSequenceValidatorResults::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515719)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-515726"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewGenerateRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 36 · prototype

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorResults::OnTreeViewGenerateRow(FTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-515727"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewGetChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 37 · prototype

```
void UE::Sequencer::SSequenceValidatorResults::OnTreeViewGetChildren(FTreeItemPtr Item,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0516.md#sym-515716)

<a id="sym-515728"></a>

## UE::Sequencer::SSequenceValidatorResults::OnTreeViewMouseButtonDoubleClick

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 38 · prototype

```
void UE::Sequencer::SSequenceValidatorResults::OnTreeViewMouseButtonDoubleClick(FTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0516.md#sym-515717)

<a id="sym-515729"></a>

## UE::Sequencer::SSequenceValidatorResults::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 40 · prototype

```
void UE::Sequencer::SSequenceValidatorResults::UpdateItemSource()
```

[Разбор связанной реализации](symbols-0516.md#sym-515721)

<a id="sym-515730"></a>

## UE::Sequencer::SSequenceValidatorResults::GetEmptyResultsMessageVisibility

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorResults.h, строка 42 · prototype

```
EVisibility UE::Sequencer::SSequenceValidatorResults::GetEmptyResultsMessageVisibility() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515718)

<a id="sym-515731"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 19 · function

```
UE::Sequencer::SSequenceValidatorRuleEntry::SLATE_BEGIN_ARGS(SSequenceValidatorRuleEntry)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-515732"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 21 · prototype

```
UE::Sequencer::SSequenceValidatorRuleEntry::SLATE_ARGUMENT(TWeakPtr<FSequenceValidationRuleInfo>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515733"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleName

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 28 · prototype

```
FText UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleName() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515739)

<a id="sym-515734"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleDescription

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 29 · prototype

```
FText UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleDescription() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515740)

<a id="sym-515735"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetColorAndOpacity

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 30 · prototype

```
FSlateColor UE::Sequencer::SSequenceValidatorRuleEntry::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515741)

<a id="sym-515736"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::IsRuleEnabled

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 31 · prototype

```
ECheckBoxState UE::Sequencer::SSequenceValidatorRuleEntry::IsRuleEnabled() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515742)

<a id="sym-515737"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::OnRuleEnabledChanged

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 32 · prototype

```
void UE::Sequencer::SSequenceValidatorRuleEntry::OnRuleEnabledChanged(ECheckBoxState CheckState) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515743)

<a id="sym-515738"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 39 · function

```
void UE::Sequencer::SSequenceValidatorRuleEntry::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 39–97

```
41 Операция — using FSuperRowType = STableRow<TSharedPtr<FSequenceValidationRuleInfo>>;
43 Записывает в WeakItem значение InArgs._Item
45 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
46 Объявляет — TSharedRef<const FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
48 Операция — ChildSlot .Padding(4.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(ValidatorStyle->GetBrush("ValidationRule.Rule")) .ColorAndOpacity(this, &SSequenceValidatorRuleEntry::GetColorAndOpacity) ] +SHorizontalBox::Slot() .Padding(8.f, 4.f) .FillWidth(1.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.f, 4.f) [ SNew(STextBlock) .Text(this, &SSequenceValidatorRuleEntry::GetRuleName) .TextStyle(ValidatorStyle, "ValidatorRule.RuleNameText") .ToolTipText(this, &SSequenceValidatorRuleEntry::GetRuleDescription) ] +SVerticalBox::Slot() .Padding(2.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(this, &SSequenceValidatorRuleEntry::GetRuleDescription) .TextStyle(ValidatorStyle, "ValidatorRule.RuleDescriptionText") .AutoWrapText(true) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SSequenceValidatorRuleEntry::IsRuleEnabled) .OnCheckStateChanged(this, &SSequenceValidatorRuleEntry::OnRuleEnabledChanged) .ToolTipText(LOCTEXT("ToggleValidationRule", "Toggle this validation rule")) ] ]
93 Вызывает FSuperRowType::ConstructInternal( FSuperRowType::FArguments() .Style(&ValidatorStyle->GetWidgetStyle<FTableRowStyle>("ValidationRule.RowStyle")), OwnerTable)
```

<a id="sym-515739"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleName

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 99 · function

```
FText UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleName() const
```

AST · строки 99–106

```
101 Если (TSharedPtr<FSequenceValidationRuleInfo> Item = WeakItem.Pin())
103   Возвращает Item->RuleName
105 Возвращает FText::GetEmpty()
```

<a id="sym-515740"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleDescription

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 108 · function

```
FText UE::Sequencer::SSequenceValidatorRuleEntry::GetRuleDescription() const
```

AST · строки 108–115

```
110 Если (TSharedPtr<FSequenceValidationRuleInfo> Item = WeakItem.Pin())
112   Возвращает Item->RuleDescription
114 Возвращает FText::GetEmpty()
```

<a id="sym-515741"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::GetColorAndOpacity

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 117 · function

```
FSlateColor UE::Sequencer::SSequenceValidatorRuleEntry::GetColorAndOpacity() const
```

AST · строки 117–124

```
119 Если (TSharedPtr<FSequenceValidationRuleInfo> Item = WeakItem.Pin())
121   Возвращает Item->RuleColor
123 Возвращает FSlateColor::UseForeground()
```

<a id="sym-515742"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::IsRuleEnabled

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 126 · function

```
ECheckBoxState UE::Sequencer::SSequenceValidatorRuleEntry::IsRuleEnabled() const
```

AST · строки 126–133

```
128 Если (TSharedPtr<FSequenceValidationRuleInfo> Item = WeakItem.Pin())
130   Возвращает Item->bIsEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
132 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-515743"></a>

## UE::Sequencer::SSequenceValidatorRuleEntry::OnRuleEnabledChanged

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 135 · function

```
void UE::Sequencer::SSequenceValidatorRuleEntry::OnRuleEnabledChanged(ECheckBoxState CheckState) const
```

AST · строки 135–141

```
137 Если (TSharedPtr<FSequenceValidationRuleInfo> Item = WeakItem.Pin())
139   Записывает в Item->bIsEnabled значение (CheckState == ECheckBoxState::Checked)
```

<a id="sym-515744"></a>

## UE::Sequencer::SSequenceValidatorRules::Construct

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 143 · function

```
void UE::Sequencer::SSequenceValidatorRules::Construct(const FArguments & InArgs)
```

AST · строки 143–189

```
145 Записывает в Validator значение InArgs._Validator
147 Объявляет — TSharedRef<FSequenceValidatorStyle> ValidatorStyle = FSequenceValidatorStyle::Get();
149 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 4.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ValidatorStyle->GetBrush("SequenceValidator.RulesTitleIcon")) ] + SHorizontalBox::Slot() .Padding(0.f, 4.f) .FillWidth(1.f) [ SNew(STextBlock) .Margin(4.f) .Text(LOCTEXT("RulesTitle", "Rules")) .TextStyle(ValidatorStyle, "SequenceValidator.PanelTitleText") ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ListView, SListView<FListItemPtr>) .ListItemsSource(&ItemSource) .OnGenerateRow(this, &SSequenceValidatorRules::OnListGenerateItemRow) ] ]
188 Вызывает UpdateItemSource()
```

<a id="sym-515745"></a>

## UE::Sequencer::SSequenceValidatorRules::OnListGenerateItemRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 191 · function

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorRules::OnListGenerateItemRow(FListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 191–195

```
193 Возвращает SNew(SSequenceValidatorRuleEntry, OwnerTable) .Item(Item)
```

<a id="sym-515746"></a>

## UE::Sequencer::SSequenceValidatorRules::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.cpp, строка 197 · function

```
void UE::Sequencer::SSequenceValidatorRules::UpdateItemSource()
```

AST · строки 197–208

```
199 Вызывает ItemSource.Reset()
201 Перебор — for (TSharedPtr<FSequenceValidationRuleInfo> RuleInfo : Validator->GetRules())
203   Если (RuleInfo)
205     Вызывает ItemSource.Add(RuleInfo)
```

<a id="sym-515747"></a>

## UE::Sequencer::SSequenceValidatorRules::SLATE_BEGIN_ARGS

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.h, строка 18 · function

```
UE::Sequencer::SSequenceValidatorRules::SLATE_BEGIN_ARGS(SSequenceValidatorRules)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-515748"></a>

## UE::Sequencer::SSequenceValidatorRules::SLATE_ARGUMENT

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.h, строка 20 · prototype

```
UE::Sequencer::SSequenceValidatorRules::SLATE_ARGUMENT(TSharedPtr<const FSequenceValidator>,Validator)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-515749"></a>

## UE::Sequencer::SSequenceValidatorRules::OnListGenerateItemRow

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.h, строка 29 · prototype

```
TSharedRef<ITableRow> UE::Sequencer::SSequenceValidatorRules::OnListGenerateItemRow(FListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0516.md#sym-515745)

<a id="sym-515750"></a>

## UE::Sequencer::SSequenceValidatorRules::UpdateItemSource

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Private/Widgets/SSequenceValidatorRules.h, строка 31 · prototype

```
void UE::Sequencer::SSequenceValidatorRules::UpdateItemSource()
```

[Разбор связанной реализации](symbols-0516.md#sym-515746)

<a id="sym-515751"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/ISequenceValidatorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSequenceValidator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-515752"></a>

## UE::Sequencer::ISequenceValidatorModule::RegisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/ISequenceValidatorModule.h, строка 27 · prototype

```
FSequenceValidationRuleID UE::Sequencer::ISequenceValidatorModule::RegisterValidationRule(FSequenceValidationRuleInfo && InRuleInfo)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-515753"></a>

## UE::Sequencer::ISequenceValidatorModule::GetValidationRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/ISequenceValidatorModule.h, строка 29 · prototype

```
TConstArrayView<FSequenceValidationRuleInfo> UE::Sequencer::ISequenceValidatorModule::GetValidationRules() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-515754"></a>

## UE::Sequencer::ISequenceValidatorModule::UnregisterValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/ISequenceValidatorModule.h, строка 31 · prototype

```
void UE::Sequencer::ISequenceValidatorModule::UnregisterValidationRule(FSequenceValidationRuleID InRuleID)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-515755"></a>

## UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 35 · prototype

```
UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515756"></a>

## UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 38 · function

```
UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult(UObject * InTarget)
```

AST · строки 38–40

```
39 Инициализирует — : WeakTarget(InTarget)
40 Пустое тело функции.
```

<a id="sym-515757"></a>

## UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 43 · function

```
UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult(EMessageSeverity::Type InSeverity,UObject * InTarget,const FSequenceValidationRuleInfo & InRuleInfo)
```

AST · строки 43–47

```
44 Инициализирует — : Severity(InSeverity) , WeakTarget(InTarget) , RuleInfo(InRuleInfo)
47 Пустое тело функции.
```

<a id="sym-515758"></a>

## UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 50 · function

```
UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult(EMessageSeverity::Type InSeverity,const FText & InUserMessage)
```

AST · строки 50–53

```
51 Инициализирует — : Severity(InSeverity) , UserMessage(InUserMessage)
53 Пустое тело функции.
```

<a id="sym-515759"></a>

## UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 56 · function

```
UE::Sequencer::FSequenceValidationResult::FSequenceValidationResult(EMessageSeverity::Type InSeverity,UObject * InTarget,const FText & InUserMessage,const FSequenceValidationRuleInfo & InRuleInfo)
```

AST · строки 56–61

```
57 Инициализирует — : Severity(InSeverity) , WeakTarget(InTarget) , UserMessage(InUserMessage) , RuleInfo(InRuleInfo)
61 Пустое тело функции.
```

<a id="sym-515760"></a>

## UE::Sequencer::FSequenceValidationResult::GetSeverity

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 65 · function

```
EMessageSeverity::Type UE::Sequencer::FSequenceValidationResult::GetSeverity() const
```

AST · строки 65–65

```
65 Возвращает Severity
```

<a id="sym-515761"></a>

## UE::Sequencer::FSequenceValidationResult::GetRuleInfo

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 66 · function

```
const FSequenceValidationRuleInfo & UE::Sequencer::FSequenceValidationResult::GetRuleInfo() const
```

Границы Ctags · строки 66–66

```
66 Возвращает RuleInfo
```

<a id="sym-515762"></a>

## UE::Sequencer::FSequenceValidationResult::GetSubSectionTrail

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 68 · prototype

```
bool UE::Sequencer::FSequenceValidationResult::GetSubSectionTrail(TArray<UMovieSceneSubSection * > & OutTrail) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515594)

<a id="sym-515763"></a>

## UE::Sequencer::FSequenceValidationResult::SetSubSectionTrail

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 69 · prototype

```
void UE::Sequencer::FSequenceValidationResult::SetSubSectionTrail(TArrayView<UMovieSceneSubSection * > InTrail)
```

[Разбор связанной реализации](symbols-0516.md#sym-515595)

<a id="sym-515764"></a>

## UE::Sequencer::FSequenceValidationResult::GetTarget

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 71 · function

```
UObject * UE::Sequencer::FSequenceValidationResult::GetTarget() const
```

Возвращает результат WeakTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает WeakTarget.Get()
```

<a id="sym-515765"></a>

## UE::Sequencer::FSequenceValidationResult::SetTarget

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 72 · function

```
void UE::Sequencer::FSequenceValidationResult::SetTarget(UObject * InTarget)
```

Выполняет присваивание WeakTarget из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в WeakTarget значение InTarget
```

<a id="sym-515766"></a>

## UE::Sequencer::FSequenceValidationResult::GetTargetKeys

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 74 · function

```
FTargetKeys UE::Sequencer::FSequenceValidationResult::GetTargetKeys() const
```

AST · строки 74–74

```
74 Возвращает TargetKeys
```

<a id="sym-515767"></a>

## UE::Sequencer::FSequenceValidationResult::SetTargetKeys

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 75 · function

```
void UE::Sequencer::FSequenceValidationResult::SetTargetKeys(FTargetKeys InTargetKeys)
```

Выполняет присваивание TargetKeys из InTargetKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в TargetKeys значение InTargetKeys
```

<a id="sym-515768"></a>

## UE::Sequencer::FSequenceValidationResult::GetUserMessage

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 77 · function

```
const FText & UE::Sequencer::FSequenceValidationResult::GetUserMessage() const
```

Границы Ctags · строки 77–77

```
77 Возвращает UserMessage
```

<a id="sym-515769"></a>

## UE::Sequencer::FSequenceValidationResult::SetUserMessage

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 78 · function

```
void UE::Sequencer::FSequenceValidationResult::SetUserMessage(const FText & InUserMessage)
```

Выполняет присваивание UserMessage из InUserMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в UserMessage значение InUserMessage
```

<a id="sym-515770"></a>

## UE::Sequencer::FSequenceValidationResult::HasLocalTime

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 80 · function

```
bool UE::Sequencer::FSequenceValidationResult::HasLocalTime() const
```

Возвращает результат LocalTime.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает LocalTime.IsSet()
```

<a id="sym-515771"></a>

## UE::Sequencer::FSequenceValidationResult::GetLocalTime

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 81 · function

```
FFrameTime UE::Sequencer::FSequenceValidationResult::GetLocalTime() const
```

AST · строки 81–81

```
81 Возвращает LocalTime.Get(FFrameTime(0))
```

<a id="sym-515772"></a>

## UE::Sequencer::FSequenceValidationResult::SetLocalTime

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 82 · function

```
void UE::Sequencer::FSequenceValidationResult::SetLocalTime(const FFrameTime InLocalTime)
```

Выполняет присваивание LocalTime из InLocalTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в LocalTime значение InLocalTime
```

<a id="sym-515773"></a>

## UE::Sequencer::FSequenceValidationResult::GetParent

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 86 · function

```
TSharedPtr<FSequenceValidationResult> UE::Sequencer::FSequenceValidationResult::GetParent() const
```

Возвращает результат WeakParent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает WeakParent.Pin()
```

<a id="sym-515774"></a>

## UE::Sequencer::FSequenceValidationResult::GetRoot

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 91 · prototype

```
TSharedPtr<FSequenceValidationResult> UE::Sequencer::FSequenceValidationResult::GetRoot()
```

[Разбор связанной реализации](symbols-0516.md#sym-515596)

<a id="sym-515775"></a>

## UE::Sequencer::FSequenceValidationResult::HasChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 93 · function

```
bool UE::Sequencer::FSequenceValidationResult::HasChildren() const
```

AST · строки 93–93

```
93 Возвращает !Children.IsEmpty()
```

<a id="sym-515776"></a>

## UE::Sequencer::FSequenceValidationResult::GetChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 95 · function

```
TArrayView<const TSharedPtr<FSequenceValidationResult>> UE::Sequencer::FSequenceValidationResult::GetChildren() const
```

AST · строки 95–98

```
97 Возвращает Children
```

<a id="sym-515777"></a>

## UE::Sequencer::FSequenceValidationResult::AddChild

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 100 · prototype

```
void UE::Sequencer::FSequenceValidationResult::AddChild(TSharedRef<FSequenceValidationResult> InChild)
```

[Разбор связанной реализации](symbols-0516.md#sym-515597)

<a id="sym-515778"></a>

## UE::Sequencer::FSequenceValidationResult::AppendChildren

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 102 · prototype

```
void UE::Sequencer::FSequenceValidationResult::AppendChildren(TConstArrayView<TSharedPtr<FSequenceValidationResult>> InChildren)
```

[Разбор связанной реализации](symbols-0516.md#sym-515598)

<a id="sym-515779"></a>

## UE::Sequencer::FSequenceValidationResults::AddResult

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 125 · prototype

```
void UE::Sequencer::FSequenceValidationResults::AddResult(TSharedRef<FSequenceValidationResult> InResult)
```

[Разбор связанной реализации](symbols-0516.md#sym-515599)

<a id="sym-515780"></a>

## UE::Sequencer::FSequenceValidationResults::AppendResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 126 · prototype

```
void UE::Sequencer::FSequenceValidationResults::AppendResults(const FSequenceValidationResults & InResults)
```

[Разбор связанной реализации](symbols-0516.md#sym-515600)

<a id="sym-515781"></a>

## UE::Sequencer::FSequenceValidationResults::AppendResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 127 · prototype

```
void UE::Sequencer::FSequenceValidationResults::AppendResults(TConstArrayView<TSharedPtr<FSequenceValidationResult>> InResults)
```

[Разбор связанной реализации](symbols-0516.md#sym-515601)

<a id="sym-515782"></a>

## UE::Sequencer::FSequenceValidationResults::GetResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 129 · prototype

```
TArrayView<const TSharedPtr<FSequenceValidationResult>> UE::Sequencer::FSequenceValidationResults::GetResults() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515602)

<a id="sym-515783"></a>

## UE::Sequencer::FSequenceValidationResults::Reset

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationResult.h, строка 131 · prototype

```
void UE::Sequencer::FSequenceValidationResults::Reset()
```

[Разбор связанной реализации](symbols-0516.md#sym-515603)

<a id="sym-515784"></a>

## UE::Sequencer::DECLARE_DELEGATE_RetVal

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 17 · prototype

```
UE::Sequencer::DECLARE_DELEGATE_RetVal(TSharedRef<FSequenceValidationRule>,FOnCreateSequenceValidationRule)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FSequenceValidationRule>,FOnCreateSequenceValidationRule). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-515785"></a>

## UE::Sequencer::FSequenceValidationRule::FSequenceValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 42 · prototype

```
UE::Sequencer::FSequenceValidationRule::FSequenceValidationRule()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515786"></a>

## UE::Sequencer::FSequenceValidationRule::~FSequenceValidationRule

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 43 · prototype

```
UE::Sequencer::FSequenceValidationRule::~FSequenceValidationRule()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-515787"></a>

## UE::Sequencer::FSequenceValidationRule::Run

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 47 · prototype

```
void UE::Sequencer::FSequenceValidationRule::Run(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

[Разбор связанной реализации](symbols-0516.md#sym-515605)

<a id="sym-515788"></a>

## UE::Sequencer::FSequenceValidationRule::GetRuleColor

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 50 · prototype

```
FSlateColor UE::Sequencer::FSequenceValidationRule::GetRuleColor(const FText & InRuleName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515604)

Комментарий исходника

```
Get the color for the rule from an internal palette
```

<a id="sym-515789"></a>

## UE::Sequencer::FSequenceValidationRule::OnRun

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidationRule.h, строка 54 · function

```
void UE::Sequencer::FSequenceValidationRule::OnRun(const UMovieSceneSequence * InSequence,FSequenceValidationResults & OutResults) const
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-515790"></a>

## UE::Sequencer::FSequenceValidator::FSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 32 · prototype

```
UE::Sequencer::FSequenceValidator::FSequenceValidator()
```

[Разбор связанной реализации](symbols-0516.md#sym-515628)

<a id="sym-515791"></a>

## UE::Sequencer::FSequenceValidator::~FSequenceValidator

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 33 · prototype

```
UE::Sequencer::FSequenceValidator::~FSequenceValidator()
```

[Разбор связанной реализации](symbols-0516.md#sym-515629)

<a id="sym-515792"></a>

## UE::Sequencer::FSequenceValidator::GetQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 38 · prototype

```
TArrayView<UMovieSceneSequence * const> UE::Sequencer::FSequenceValidator::GetQueue() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515630)

Комментарий исходника

```
The current queue of sequences to validate.
```

<a id="sym-515793"></a>

## UE::Sequencer::FSequenceValidator::GetRules

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 40 · prototype

```
TArray<TSharedPtr<FSequenceValidationRuleInfo>> UE::Sequencer::FSequenceValidator::GetRules() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515631)

Комментарий исходника

```
The list of validation rules to run on the queue.
```

<a id="sym-515794"></a>

## UE::Sequencer::FSequenceValidator::GetResults

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 42 · prototype

```
const FSequenceValidationResults & UE::Sequencer::FSequenceValidator::GetResults() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515632)

Комментарий исходника

```
The current list of results generated by the validation rules.
```

<a id="sym-515795"></a>

## UE::Sequencer::FSequenceValidator::Queue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 45 · prototype

```
void UE::Sequencer::FSequenceValidator::Queue(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515633)

Комментарий исходника

```
Add the given root sequence to the queue.
```

<a id="sym-515796"></a>

## UE::Sequencer::FSequenceValidator::Queue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 47 · prototype

```
void UE::Sequencer::FSequenceValidator::Queue(TArrayView<UMovieSceneSequence * > InSequences)
```

[Разбор связанной реализации](symbols-0516.md#sym-515634)

Комментарий исходника

```
Add the given root sequences to the queue.
```

<a id="sym-515797"></a>

## UE::Sequencer::FSequenceValidator::Delete

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 49 · prototype

```
void UE::Sequencer::FSequenceValidator::Delete(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515635)

Комментарий исходника

```
Remove a sequence from the queue.
```

<a id="sym-515798"></a>

## UE::Sequencer::FSequenceValidator::ClearQueue

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 51 · prototype

```
void UE::Sequencer::FSequenceValidator::ClearQueue()
```

[Разбор связанной реализации](symbols-0516.md#sym-515636)

Комментарий исходника

```
Clears the current queue.
```

<a id="sym-515799"></a>

## UE::Sequencer::FSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 58 · prototype

```
void UE::Sequencer::FSequenceValidator::StartValidation()
```

[Разбор связанной реализации](symbols-0516.md#sym-515639)

Комментарий исходника

```
Start validating the current queue.
This runs all validation rules on all queued-up sequences in an asynchronous manner.
Call the IsValidating() method to know when the validation has ended.
```

<a id="sym-515800"></a>

## UE::Sequencer::FSequenceValidator::IsValidating

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 61 · prototype

```
bool UE::Sequencer::FSequenceValidator::IsValidating() const
```

[Разбор связанной реализации](symbols-0516.md#sym-515640)

Комментарий исходника

```
Whether an asynchronous validation is in progress.
```

<a id="sym-515801"></a>

## UE::Sequencer::FSequenceValidator::GetOnValidationFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 64 · prototype

```
FSimpleMulticastDelegate & UE::Sequencer::FSequenceValidator::GetOnValidationFinished()
```

[Разбор связанной реализации](symbols-0516.md#sym-515641)

Комментарий исходника

```
Gets an event that will be triggered when an asynchronous validation ends.
```

<a id="sym-515802"></a>

## UE::Sequencer::FSequenceValidator::Validate

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 69 · prototype

```
void UE::Sequencer::FSequenceValidator::Validate(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515637)

Комментарий исходника

```
Validates the given sequence synchronously.
```

<a id="sym-515803"></a>

## UE::Sequencer::FSequenceValidator::Validate

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 71 · prototype

```
void UE::Sequencer::FSequenceValidator::Validate(TArrayView<UMovieSceneSequence * > InSequences)
```

[Разбор связанной реализации](symbols-0516.md#sym-515638)

Комментарий исходника

```
Validates the given sequences synchronously.
```

<a id="sym-515804"></a>

## UE::Sequencer::FSequenceValidator::CreateValidationRuleInfos

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 75 · prototype

```
void UE::Sequencer::FSequenceValidator::CreateValidationRuleInfos()
```

[Разбор связанной реализации](symbols-0516.md#sym-515642)

<a id="sym-515805"></a>

## UE::Sequencer::FSequenceValidator::StartValidation

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 76 · prototype

```
void UE::Sequencer::FSequenceValidator::StartValidation(bool bAsync)
```

[Разбор связанной реализации](symbols-0516.md#sym-515643)

<a id="sym-515806"></a>

## UE::Sequencer::FSequenceValidator::OnValidationFinished

Plugins/MovieScene/SequenceValidator/Source/SequenceValidator/Public/Validation/SequenceValidator.h, строка 77 · prototype

```
void UE::Sequencer::FSequenceValidator::OnValidationFinished()
```

[Разбор связанной реализации](symbols-0516.md#sym-515645)

<a id="sym-515807"></a>

## UMovieSceneBindingExtensions::IsValid

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 20 · function

```
bool UMovieSceneBindingExtensions::IsValid(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 20–29

```
22 Объявляет — UMovieScene* MovieScene = InBinding.Sequence ? InBinding.Sequence->GetMovieScene() : nullptr;
23 Если (MovieScene && InBinding.BindingID.IsValid())
25   Возвращает MovieScene->FindBinding(InBinding.BindingID) != nullptr
28 Возвращает false
```

<a id="sym-515808"></a>

## UMovieSceneBindingExtensions::EqualEqual_MovieSceneBindingProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 31 · function

```
bool UMovieSceneBindingExtensions::EqualEqual_MovieSceneBindingProxy(FMovieSceneBindingProxy A,FMovieSceneBindingProxy B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 31–34

```
33 Возвращает A == B
```

<a id="sym-515809"></a>

## UMovieSceneBindingExtensions::NotEqual_MovieSceneBindingProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 36 · function

```
bool UMovieSceneBindingExtensions::NotEqual_MovieSceneBindingProxy(FMovieSceneBindingProxy A,FMovieSceneBindingProxy B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 36–39

```
38 Возвращает A != B
```

<a id="sym-515810"></a>

## UMovieSceneBindingExtensions::GetId

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 41 · function

```
FGuid UMovieSceneBindingExtensions::GetId(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 41–44

```
43 Возвращает InBinding.BindingID
```

<a id="sym-515811"></a>

## UMovieSceneBindingExtensions::GetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 46 · function

```
FText UMovieSceneBindingExtensions::GetDisplayName(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 46–55

```
48 Объявляет — UMovieScene* MovieScene = InBinding.Sequence ? InBinding.Sequence->GetMovieScene() : nullptr;
49 Если (MovieScene && InBinding.BindingID.IsValid())
51   Возвращает MovieScene->GetObjectDisplayName(InBinding.BindingID)
54 Возвращает FText()
```

<a id="sym-515812"></a>

## UMovieSceneBindingExtensions::SetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 57 · function

```
void UMovieSceneBindingExtensions::SetDisplayName(const FMovieSceneBindingProxy & InBinding,const FText & InDisplayName)
```

AST · строки 57–67

```
59 Объявляет — UMovieScene* MovieScene = InBinding.Sequence ? InBinding.Sequence->GetMovieScene() : nullptr;
60 Если (MovieScene && InBinding.BindingID.IsValid())
62   Ветка препроцессора — #if WITH_EDITORONLY_DATA
63     Вызывает MovieScene->Modify()
64     Вызывает MovieScene->SetObjectDisplayName(InBinding.BindingID, InDisplayName)
```

<a id="sym-515813"></a>

## UMovieSceneBindingExtensions::GetName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 69 · function

```
FString UMovieSceneBindingExtensions::GetName(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 69–88

```
71 Объявляет — UMovieScene* MovieScene = InBinding.Sequence ? InBinding.Sequence->GetMovieScene() : nullptr;
72 Если (MovieScene && InBinding.BindingID.IsValid())
74   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(InBinding.BindingID);
75   Если (Spawnable)
77     Возвращает Spawnable->GetName()
80   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(InBinding.BindingID);
81   Если (Possessable)
83     Возвращает Possessable->GetName()
87 Возвращает FString()
```

<a id="sym-515814"></a>

## UMovieSceneBindingExtensions::SetName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 90 · function

```
void UMovieSceneBindingExtensions::SetName(const FMovieSceneBindingProxy & InBinding,const FString & InName)
```

AST · строки 90–109

```
92 Объявляет — UMovieScene* MovieScene = InBinding.Sequence ? InBinding.Sequence->GetMovieScene() : nullptr;
93 Если (MovieScene && InBinding.BindingID.IsValid())
95   Вызывает MovieScene->Modify()
97   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(InBinding.BindingID);
98   Если (Spawnable)
100     Вызывает Spawnable->SetName(InName)
103   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(InBinding.BindingID);
104   Если (Possessable)
106     Вызывает Possessable->SetName(InName)
```

<a id="sym-515815"></a>

## UMovieSceneBindingExtensions::GetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 111 · function

```
int32 UMovieSceneBindingExtensions::GetSortingOrder(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 111–126

```
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
115   Если (MovieScene)
117     Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(InBinding.BindingID))
119       Возвращает Binding->GetSortingOrder()
124 Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot find requested binding"), ELogVerbosity::Error)
125 Возвращает 0
```

<a id="sym-515816"></a>

## UMovieSceneBindingExtensions::SetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 128 · function

```
void UMovieSceneBindingExtensions::SetSortingOrder(const FMovieSceneBindingProxy & InBinding,int32 SortingOrder)
```

AST · строки 128–143

```
130 Ветка препроцессора — #if WITH_EDITORONLY_DATA
131   Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
132   Если (MovieScene)
134     Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(InBinding.BindingID);
135     Если (Binding)
137       Вызывает Binding->SetSortingOrder(SortingOrder)
138       Завершает вызов без значения
142 Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot find requested binding"), ELogVerbosity::Error)
```

<a id="sym-515817"></a>

## UMovieSceneBindingExtensions::GetTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 145 · function

```
TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::GetTracks(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 145–156

```
147 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
148 Если (MovieScene)
150   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(InBinding.BindingID))
152     Возвращает Binding->GetTracks()
155 Возвращает TArray<UMovieSceneTrack*>()
```

<a id="sym-515818"></a>

## UMovieSceneBindingExtensions::RemoveTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 158 · function

```
void UMovieSceneBindingExtensions::RemoveTrack(const FMovieSceneBindingProxy & InBinding,UMovieSceneTrack * TrackToRemove)
```

AST · строки 158–171

```
160 Если (!TrackToRemove)
162   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveTrack on a null track"), ELogVerbosity::Error)
163   Завершает вызов без значения
166 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
167 Если (TrackToRemove && MovieScene)
169   Вызывает MovieScene->RemoveTrack(*TrackToRemove)
```

<a id="sym-515819"></a>

## UMovieSceneBindingExtensions::Remove

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 173 · function

```
void UMovieSceneBindingExtensions::Remove(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 173–183

```
175 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
176 Если (MovieScene)
178   Если (!MovieScene->RemovePossessable(InBinding.BindingID))
180     Вызывает MovieScene->RemoveSpawnable(InBinding.BindingID)
```

<a id="sym-515820"></a>

## UMovieSceneBindingExtensions::FindTracksByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 185 · function

```
TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::FindTracksByType(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 185–199

```
187 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
188 Объявляет — UClass* DesiredClass = TrackType.Get();
190 Если (MovieScene)
192   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(InBinding.BindingID))
194     Объявляет — bool bExactMatch = false;
195     Возвращает UMovieSceneSequenceExtensions::FilterTracks(Binding->GetTracks(), DesiredClass, bExactMatch)
198 Возвращает TArray<UMovieSceneTrack*>()
```

<a id="sym-515821"></a>

## UMovieSceneBindingExtensions::FindTracksByExactType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 201 · function

```
TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::FindTracksByExactType(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 201–215

```
203 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
204 Объявляет — UClass* DesiredClass = TrackType.Get();
206 Если (MovieScene)
208   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(InBinding.BindingID))
210     Объявляет — bool bExactMatch = true;
211     Возвращает UMovieSceneSequenceExtensions::FilterTracks(Binding->GetTracks(), DesiredClass, bExactMatch)
214 Возвращает TArray<UMovieSceneTrack*>()
```

<a id="sym-515822"></a>

## UMovieSceneBindingExtensions::AddTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 217 · function

```
UMovieSceneTrack * UMovieSceneBindingExtensions::AddTrack(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 217–236

```
219 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
220 Объявляет — UClass* DesiredClass = TrackType.Get();
222 Если (MovieScene)
224   Объявляет — const bool bBindingExists = MovieScene->FindBinding(InBinding.BindingID) != nullptr;
225   Если (bBindingExists)
227     Объявляет — UMovieSceneTrack* NewTrack = NewObject<UMovieSceneTrack>(MovieScene, DesiredClass, NAME_None, RF_Transactional);
228     Если (NewTrack)
230       Вызывает MovieScene->AddGivenTrack(NewTrack, InBinding.BindingID)
231       Возвращает NewTrack
235 Возвращает nullptr
```

<a id="sym-515823"></a>

## UMovieSceneBindingExtensions::GetChildPossessables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 238 · function

```
TArray<FMovieSceneBindingProxy> UMovieSceneBindingExtensions::GetChildPossessables(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 238–266

```
240 Объявляет — TArray<FMovieSceneBindingProxy> Result;
242 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
243 Если (MovieScene)
245   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(InBinding.BindingID);
246   Если (Spawnable)
248     Перебор — for (const FGuid& ChildGuid : Spawnable->GetChildPossessables())
250       Вызывает Result.Emplace(ChildGuid, InBinding.Sequence)
252     Возвращает Result
255   Объявляет — const int32 Count = MovieScene->GetPossessableCount();
256   Цикл — for (int32 i = 0; i < Count; ++i)
258     Объявляет — FMovieScenePossessable& PossessableChild = MovieScene->GetPossessable(i);
259     Если (PossessableChild.GetParent() == InBinding.BindingID)
261       Вызывает Result.Emplace(PossessableChild.GetGuid(), InBinding.Sequence)
265 Возвращает Result
```

<a id="sym-515824"></a>

## UMovieSceneBindingExtensions::GetObjectTemplate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 268 · function

```
UObject * UMovieSceneBindingExtensions::GetObjectTemplate(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 268–281

```
270 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
271 Если (MovieScene)
273   Объявляет — UMovieSceneSequence* ThisSequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
274   Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(GWorld, ThisSequence);
278   Возвращает MovieSceneHelpers::GetObjectTemplate(MovieScene->GetTypedOuter<UMovieSceneSequence>(), InBinding.BindingID, TransientPlaybackState)
280 Возвращает nullptr
```

<a id="sym-515825"></a>

## UMovieSceneBindingExtensions::GetPossessedObjectClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 283 · function

```
UClass * UMovieSceneBindingExtensions::GetPossessedObjectClass(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 283–297

```
285 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
286 Если (MovieScene)
288   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(InBinding.BindingID);
289   Если (Possessable)
291     Ветка препроцессора — #if WITH_EDITORONLY_DATA
292       Возвращает const_cast<UClass*>(Possessable->GetPossessedObjectClass())
296 Возвращает nullptr
```

<a id="sym-515826"></a>

## UMovieSceneBindingExtensions::GetParent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 299 · function

```
FMovieSceneBindingProxy UMovieSceneBindingExtensions::GetParent(const FMovieSceneBindingProxy & InBinding)
```

AST · строки 299–311

```
301 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
302 Если (MovieScene)
304   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(InBinding.BindingID);
305   Если (Possessable)
307     Возвращает FMovieSceneBindingProxy(Possessable->GetParent(), InBinding.Sequence)
310 Возвращает FMovieSceneBindingProxy()
```

<a id="sym-515827"></a>

## UMovieSceneBindingExtensions::SetParent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 314 · function

```
void UMovieSceneBindingExtensions::SetParent(const FMovieSceneBindingProxy & InBinding,const FMovieSceneBindingProxy & InParentBinding)
```

AST · строки 314–326

```
316 Объявляет — UMovieScene* MovieScene = InBinding.GetMovieScene();
317 Если (MovieScene)
319   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(InBinding.BindingID);
320   Если (Possessable)
322     Вызывает MovieScene->Modify()
323     Вызывает Possessable->SetParent(InParentBinding.BindingID, MovieScene)
```

<a id="sym-515828"></a>

## UMovieSceneBindingExtensions::MoveBindingContents

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 328 · function

```
void UMovieSceneBindingExtensions::MoveBindingContents(const FMovieSceneBindingProxy & SourceBindingId,const FMovieSceneBindingProxy & DestinationBindingId)
```

AST · строки 328–358

```
330 Объявляет — UMovieScene* MovieScene = SourceBindingId.GetMovieScene();
331 Если (MovieScene)
333   Вызывает MovieScene->Modify()
335   Объявляет — FMovieScenePossessable* SourcePossessable = MovieScene->FindPossessable(SourceBindingId.BindingID);
336   Объявляет — FMovieSceneSpawnable* SourceSpawnable = MovieScene->FindSpawnable(SourceBindingId.BindingID);
338   Объявляет — FMovieScenePossessable* DestinationPossessable = MovieScene->FindPossessable(DestinationBindingId.BindingID);
339   Объявляет — FMovieSceneSpawnable* DestinationSpawnable = MovieScene->FindSpawnable(DestinationBindingId.BindingID);
341   Если (SourcePossessable && DestinationPossessable)
343     Вызывает MovieScene->MoveBindingContents(SourcePossessable->GetGuid(), DestinationPossessable->GetGuid())
345   Иначе
345     Если (SourcePossessable && DestinationSpawnable)
347       Вызывает MovieScene->MoveBindingContents(SourcePossessable->GetGuid(), DestinationSpawnable->GetGuid())
349     Иначе
349       Если (SourceSpawnable && DestinationPossessable)
351         Вызывает MovieScene->MoveBindingContents(SourceSpawnable->GetGuid(), DestinationPossessable->GetGuid())
353       Иначе
353         Если (SourceSpawnable && DestinationSpawnable)
355           Вызывает MovieScene->MoveBindingContents(SourceSpawnable->GetGuid(), DestinationSpawnable->GetGuid())
```

<a id="sym-515829"></a>

## UMovieSceneBindingExtensions::SetSpawnableBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingExtensions.cpp, строка 360 · function

```
void UMovieSceneBindingExtensions::SetSpawnableBindingID(const FMovieSceneBindingProxy & InBinding,const FMovieSceneObjectBindingID & SpawnableBindingID)
```

AST · строки 360–376

```
362 Если (!InBinding.Sequence)
364   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetSpawnableBindingID with a binding with a null sequence"), ELogVerbosity::Error)
365   Завершает вызов без значения
368 Объявляет — FMovieScenePossessable* Possessable = InBinding.Sequence->GetMovieScene()->FindPossessable(InBinding.BindingID);
369 Если (!Possessable)
371   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetSpawnableBindingID with a null possessable"), ELogVerbosity::Error)
372   Завершает вызов без значения
375 Вызывает Possessable->SetSpawnableObjectBindingID(SpawnableBindingID)
```

<a id="sym-515830"></a>

## UMovieSceneBindingTagExtensions::GetAllBindingTags

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingTagExtensions.cpp, строка 12 · function

```
TArray<FName> UMovieSceneBindingTagExtensions::GetAllBindingTags(UMovieSceneSequence * Sequence)
```

AST · строки 12–27

```
14 Объявляет — TArray<FName> Tags;
15 Если (!Sequence)
17   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get binding tags from a null sequence"), ELogVerbosity::Error)
18   Возвращает Tags
20 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
21 Если (!MovieScene)
23   Возвращает Tags
25 Вызывает MovieScene->AllTaggedBindings().GetKeys(Tags)
26 Возвращает Tags
```

<a id="sym-515831"></a>

## UMovieSceneBindingTagExtensions::GetBindingTags

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingTagExtensions.cpp, строка 29 · function

```
TArray<FName> UMovieSceneBindingTagExtensions::GetBindingTags(const FMovieSceneBindingProxy & Binding)
```

AST · строки 29–57

```
31 Объявляет — TArray<FName> Tags;
32 Если (!Binding.Sequence)
34   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get tags on a binding with a null sequence"), ELogVerbosity::Error)
35   Возвращает Tags
37 Объявляет — UMovieScene* MovieScene = Binding.Sequence->GetMovieScene();
38 Если (!MovieScene)
40   Возвращает Tags
42 Объявляет — const UE::MovieScene::FFixedObjectBindingID Target( Binding.BindingID, MovieSceneSequenceID::Root);
45 Перебор — for (const TPair<FName, FMovieSceneObjectBindingIDs>& Pair : MovieScene->AllTaggedBindings())
47   Перебор — for (const FMovieSceneObjectBindingID& ID : Pair.Value.IDs)
49     Если (ID.ReinterpretAsFixed() == Target)
51       Вызывает Tags.Add(Pair.Key)
52       Выходит из ближайшего цикла или switch — break;
56 Возвращает Tags
```

<a id="sym-515832"></a>

## UMovieSceneBindingTagExtensions::TagBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingTagExtensions.cpp, строка 59 · function

```
void UMovieSceneBindingTagExtensions::TagBinding(const FMovieSceneBindingProxy & Binding,FName TagName)
```

AST · строки 59–86

```
61 Если (!Binding.Sequence)
63   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot tag a binding with a null sequence"), ELogVerbosity::Error)
64   Завершает вызов без значения
66 Если (TagName.IsNone())
68   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot tag a binding with an empty tag name"), ELogVerbosity::Error)
69   Завершает вызов без значения
71 Объявляет — UMovieScene* MovieScene = Binding.Sequence->GetMovieScene();
72 Если (!MovieScene)
74   Завершает вызов без значения
77 Вызывает MovieScene->Modify()
79 Если (!MovieScene->AllTaggedBindings().Contains(TagName))
81   Вызывает MovieScene->AddNewBindingTag(TagName)
84 Вызывает MovieScene->TagBinding(TagName, UE::MovieScene::FFixedObjectBindingID( Binding.BindingID, MovieSceneSequenceID::Root))
```

<a id="sym-515833"></a>

## UMovieSceneBindingTagExtensions::UntagBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingTagExtensions.cpp, строка 88 · function

```
void UMovieSceneBindingTagExtensions::UntagBinding(const FMovieSceneBindingProxy & Binding,FName TagName)
```

AST · строки 88–109

```
90 Если (!Binding.Sequence)
92   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot untag a binding with a null sequence"), ELogVerbosity::Error)
93   Завершает вызов без значения
95 Если (TagName.IsNone())
97   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot untag a binding with an empty tag name"), ELogVerbosity::Error)
98   Завершает вызов без значения
100 Объявляет — UMovieScene* MovieScene = Binding.Sequence->GetMovieScene();
101 Если (!MovieScene)
103   Завершает вызов без значения
106 Вызывает MovieScene->Modify()
107 Вызывает MovieScene->UntagBinding(TagName, UE::MovieScene::FFixedObjectBindingID( Binding.BindingID, MovieSceneSequenceID::Root))
```

<a id="sym-515834"></a>

## UMovieSceneBindingTagExtensions::RemoveBindingTag

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneBindingTagExtensions.cpp, строка 111 · function

```
void UMovieSceneBindingTagExtensions::RemoveBindingTag(UMovieSceneSequence * Sequence,FName TagName)
```

AST · строки 111–131

```
113 Если (!Sequence)
115   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot remove tag from a null sequence"), ELogVerbosity::Error)
116   Завершает вызов без значения
118 Если (TagName.IsNone())
120   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot remove an empty tag name"), ELogVerbosity::Error)
121   Завершает вызов без значения
123 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
124 Если (!MovieScene)
126   Завершает вызов без значения
129 Вызывает MovieScene->Modify()
130 Вызывает MovieScene->RemoveTag(TagName)
```

<a id="sym-515835"></a>

## UMovieSceneConditionExtensions::GetSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 12 · function

```
UMovieSceneCondition * UMovieSceneConditionExtensions::GetSectionCondition(UMovieSceneSection * Section)
```

AST · строки 12–20

```
14 Если (!Section)
16   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get condition on a null section"), ELogVerbosity::Error)
17   Возвращает nullptr
19 Возвращает Section->ConditionContainer.Condition
```

<a id="sym-515836"></a>

## UMovieSceneConditionExtensions::SetSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 22 · function

```
void UMovieSceneConditionExtensions::SetSectionCondition(UMovieSceneSection * Section,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

AST · строки 22–39

```
24 Если (!Section)
26   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot set condition on a null section"), ELogVerbosity::Error)
27   Завершает вызов без значения
30 Вызывает Section->Modify()
32 Если (!ConditionClass)
34   Записывает в Section->ConditionContainer.Condition значение nullptr
35   Завершает вызов без значения
38 Записывает в Section->ConditionContainer.Condition значение NewObject<UMovieSceneCondition>(Section, ConditionClass)
```

<a id="sym-515837"></a>

## UMovieSceneConditionExtensions::ClearSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 41 · function

```
void UMovieSceneConditionExtensions::ClearSectionCondition(UMovieSceneSection * Section)
```

AST · строки 41–51

```
43 Если (!Section)
45   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot clear condition on a null section"), ELogVerbosity::Error)
46   Завершает вызов без значения
49 Вызывает Section->Modify()
50 Записывает в Section->ConditionContainer.Condition значение nullptr
```

<a id="sym-515838"></a>

## UMovieSceneConditionExtensions::GetTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 55 · function

```
UMovieSceneCondition * UMovieSceneConditionExtensions::GetTrackCondition(UMovieSceneTrack * Track)
```

AST · строки 55–63

```
57 Если (!Track)
59   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get condition on a null track"), ELogVerbosity::Error)
60   Возвращает nullptr
62 Возвращает Track->ConditionContainer.Condition
```

<a id="sym-515839"></a>

## UMovieSceneConditionExtensions::SetTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 65 · function

```
void UMovieSceneConditionExtensions::SetTrackCondition(UMovieSceneTrack * Track,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

AST · строки 65–82

```
67 Если (!Track)
69   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot set condition on a null track"), ELogVerbosity::Error)
70   Завершает вызов без значения
73 Вызывает Track->Modify()
75 Если (!ConditionClass)
77   Записывает в Track->ConditionContainer.Condition значение nullptr
78   Завершает вызов без значения
81 Записывает в Track->ConditionContainer.Condition значение NewObject<UMovieSceneCondition>(Track, ConditionClass)
```

<a id="sym-515840"></a>

## UMovieSceneConditionExtensions::ClearTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 84 · function

```
void UMovieSceneConditionExtensions::ClearTrackCondition(UMovieSceneTrack * Track)
```

AST · строки 84–94

```
86 Если (!Track)
88   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot clear condition on a null track"), ELogVerbosity::Error)
89   Завершает вызов без значения
92 Вызывает Track->Modify()
93 Записывает в Track->ConditionContainer.Condition значение nullptr
```

<a id="sym-515841"></a>

## UMovieSceneConditionExtensions::GetTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 98 · function

```
UMovieSceneCondition * UMovieSceneConditionExtensions::GetTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 98–112

```
100 Если (!Track)
102   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get track row condition on a null track"), ELogVerbosity::Error)
103   Возвращает nullptr
106 Объявляет — const FMovieSceneTrackRowMetadata* RowMetadata = Track->FindTrackRowMetadata(RowIndex);
107 Если (!RowMetadata)
109   Возвращает nullptr
111 Возвращает RowMetadata->ConditionContainer.Condition
```

<a id="sym-515842"></a>

## UMovieSceneConditionExtensions::SetTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 114 · function

```
void UMovieSceneConditionExtensions::SetTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

AST · строки 114–133

```
116 Если (!Track)
118   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot set track row condition on a null track"), ELogVerbosity::Error)
119   Завершает вызов без значения
122 Вызывает Track->Modify()
124 Объявляет — FMovieSceneTrackRowMetadata& RowMetadata = Track->FindOrAddTrackRowMetadata(RowIndex);
126 Если (!ConditionClass)
128   Записывает в RowMetadata.ConditionContainer.Condition значение nullptr
129   Завершает вызов без значения
132 Записывает в RowMetadata.ConditionContainer.Condition значение NewObject<UMovieSceneCondition>(Track, ConditionClass)
```

<a id="sym-515843"></a>

## UMovieSceneConditionExtensions::ClearTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneConditionExtensions.cpp, строка 135 · function

```
void UMovieSceneConditionExtensions::ClearTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 135–149

```
137 Если (!Track)
139   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot clear track row condition on a null track"), ELogVerbosity::Error)
140   Завершает вызов без значения
143 Объявляет — FMovieSceneTrackRowMetadata* RowMetadata = Track->FindTrackRowMetadata(RowIndex);
144 Если (RowMetadata)
146   Вызывает Track->Modify()
147   Записывает в RowMetadata->ConditionContainer.Condition значение nullptr
```

<a id="sym-515844"></a>

## UMovieSceneEventTrackExtensions::AddEventRepeaterSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneEventTrackExtensions.cpp, строка 10 · function

```
UMovieSceneEventRepeaterSection * UMovieSceneEventTrackExtensions::AddEventRepeaterSection(UMovieSceneEventTrack * Track)
```

AST · строки 10–28

```
12 Если (!Track)
14   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddEventRepeaterSection on a null track"), ELogVerbosity::Error)
15   Возвращает nullptr
18 Объявляет — UMovieSceneEventRepeaterSection* NewSection = NewObject<UMovieSceneEventRepeaterSection>(Track, NAME_None, RF_Transactional);
20 Если (NewSection)
22   Вызывает Track->Modify()
24   Вызывает Track->AddSection(*NewSection)
27 Возвращает NewSection
```

<a id="sym-515845"></a>

## UMovieSceneEventTrackExtensions::AddEventTriggerSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneEventTrackExtensions.cpp, строка 30 · function

```
UMovieSceneEventTriggerSection * UMovieSceneEventTrackExtensions::AddEventTriggerSection(UMovieSceneEventTrack * Track)
```

AST · строки 30–48

```
32 Если (!Track)
34   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddEventTriggerSection on a null track"), ELogVerbosity::Error)
35   Возвращает nullptr
38 Объявляет — UMovieSceneEventTriggerSection* NewSection = NewObject<UMovieSceneEventTriggerSection>(Track, NAME_None, RF_Transactional);
40 Если (NewSection)
42   Вызывает Track->Modify()
44   Вызывает Track->AddSection(*NewSection)
47 Возвращает NewSection
```

<a id="sym-515846"></a>

## UMovieSceneFolderExtensions::GetFolderName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 11 · function

```
FName UMovieSceneFolderExtensions::GetFolderName(UMovieSceneFolder * Folder)
```

AST · строки 11–20

```
13 Если (!Folder)
15   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetFolderName on a null folder"), ELogVerbosity::Error)
16   Возвращает FName()
19 Возвращает Folder->GetFolderName()
```

<a id="sym-515847"></a>

## UMovieSceneFolderExtensions::SetFolderName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 22 · function

```
bool UMovieSceneFolderExtensions::SetFolderName(UMovieSceneFolder * Folder,FName InFolderName)
```

AST · строки 22–32

```
24 Если (!Folder)
26   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetFolderName on a null folder"), ELogVerbosity::Error)
27   Возвращает false
30 Вызывает Folder->SetFolderName(InFolderName)
31 Возвращает true
```

<a id="sym-515848"></a>

## UMovieSceneFolderExtensions::GetFolderColor

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 34 · function

```
FColor UMovieSceneFolderExtensions::GetFolderColor(UMovieSceneFolder * Folder)
```

AST · строки 34–47

```
36 Если (!Folder)
38   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetFolderColor on a null folder"), ELogVerbosity::Error)
39   Возвращает FColor()
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Возвращает Folder->GetFolderColor()
44   Ветка препроцессора — #else
45     Возвращает FColor()
```

<a id="sym-515849"></a>

## UMovieSceneFolderExtensions::SetFolderColor

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 49 · function

```
bool UMovieSceneFolderExtensions::SetFolderColor(UMovieSceneFolder * Folder,FColor InFolderColor)
```

AST · строки 49–62

```
51 Если (!Folder)
53   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetFolderColor on a null folder"), ELogVerbosity::Error)
54   Возвращает false
57 Ветка препроцессора — #if WITH_EDITORONLY_DATA
58   Вызывает Folder->Modify()
59   Вызывает Folder->SetFolderColor(InFolderColor)
61 Возвращает true
```

<a id="sym-515850"></a>

## UMovieSceneFolderExtensions::GetChildFolders

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 64 · function

```
TArray<UMovieSceneFolder * > UMovieSceneFolderExtensions::GetChildFolders(UMovieSceneFolder * Folder)
```

AST · строки 64–74

```
66 Если (!Folder)
68   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetChildFolders on a null folder"), ELogVerbosity::Error)
69   Возвращает TArray<UMovieSceneFolder*>()
72 Объявляет — TArray<UMovieSceneFolder*> Result(Folder->GetChildFolders());
73 Возвращает Result
```

<a id="sym-515851"></a>

## UMovieSceneFolderExtensions::AddChildFolder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 76 · function

```
bool UMovieSceneFolderExtensions::AddChildFolder(UMovieSceneFolder * TargetFolder,UMovieSceneFolder * FolderToAdd)
```

AST · строки 76–92

```
78 Если (!TargetFolder)
80   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildFolder with a null parent folder"), ELogVerbosity::Error)
81   Возвращает false
84 Если (!FolderToAdd)
86   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildFolder with a null child folder"), ELogVerbosity::Error)
87   Возвращает false
90 Вызывает TargetFolder->AddChildFolder(FolderToAdd)
91 Возвращает true
```

<a id="sym-515852"></a>

## UMovieSceneFolderExtensions::RemoveChildFolder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 94 · function

```
bool UMovieSceneFolderExtensions::RemoveChildFolder(UMovieSceneFolder * TargetFolder,UMovieSceneFolder * FolderToRemove)
```

AST · строки 94–110

```
96 Если (!TargetFolder)
98   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveChildFolder with a null parent folder"), ELogVerbosity::Error)
99   Возвращает false
102 Если (!FolderToRemove)
104   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveChildFolder with a null child folder"), ELogVerbosity::Error)
105   Возвращает false
108 Вызывает TargetFolder->RemoveChildFolder(FolderToRemove)
109 Возвращает true
```

<a id="sym-515853"></a>

## UMovieSceneFolderExtensions::GetChildTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 112 · function

```
TArray<UMovieSceneTrack * > UMovieSceneFolderExtensions::GetChildTracks(UMovieSceneFolder * Folder)
```

AST · строки 112–121

```
114 Если (!Folder)
116   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetChildTracks with a null folder"), ELogVerbosity::Error)
117   Возвращает TArray<UMovieSceneTrack*>()
120 Возвращает Folder->GetChildTracks()
```

<a id="sym-515854"></a>

## UMovieSceneFolderExtensions::AddChildTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 123 · function

```
bool UMovieSceneFolderExtensions::AddChildTrack(UMovieSceneFolder * Folder,UMovieSceneTrack * InTrack)
```

AST · строки 123–139

```
125 Если (!Folder)
127   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildTrack with a null folder"), ELogVerbosity::Error)
128   Возвращает false
131 Если (!InTrack)
133   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildTrack with a null track"), ELogVerbosity::Error)
134   Возвращает false
137 Вызывает Folder->AddChildTrack(InTrack)
138 Возвращает true
```

<a id="sym-515855"></a>

## UMovieSceneFolderExtensions::RemoveChildTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 141 · function

```
bool UMovieSceneFolderExtensions::RemoveChildTrack(UMovieSceneFolder * Folder,UMovieSceneTrack * InTrack)
```

AST · строки 141–157

```
143 Если (!Folder)
145   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveChildTrack with a null folder"), ELogVerbosity::Error)
146   Возвращает false
149 Если (!InTrack)
151   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveChildTrack with a null track"), ELogVerbosity::Error)
152   Возвращает false
155 Вызывает Folder->RemoveChildTrack(InTrack)
156 Возвращает true
```

<a id="sym-515856"></a>

## UMovieSceneFolderExtensions::GetChildObjectBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 159 · function

```
TArray<FMovieSceneBindingProxy> UMovieSceneFolderExtensions::GetChildObjectBindings(UMovieSceneFolder * Folder)
```

AST · строки 159–179

```
161 Если (!Folder)
163   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetChildObjectBindings with a null folder"), ELogVerbosity::Error)
164   Возвращает TArray<FMovieSceneBindingProxy>()
167 Объявляет — TArray<FMovieSceneBindingProxy> Result;
170 Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(Folder->GetOuter());
171 Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(MovieScene->GetOuter());
173 Перебор — for (FGuid ID : Folder->GetChildObjectBindings())
175   Вызывает Result.Add(FMovieSceneBindingProxy(ID, Sequence))
178 Возвращает Result
```

<a id="sym-515857"></a>

## UMovieSceneFolderExtensions::AddChildObjectBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 181 · function

```
bool UMovieSceneFolderExtensions::AddChildObjectBinding(UMovieSceneFolder * Folder,FMovieSceneBindingProxy InObjectBinding)
```

AST · строки 181–196

```
183 Если (!Folder)
185   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildObjectBinding with a null folder"), ELogVerbosity::Error)
186   Возвращает false
189 Если (InObjectBinding.BindingID.IsValid())
191   Вызывает Folder->AddChildObjectBinding(InObjectBinding.BindingID)
192   Возвращает true
195 Возвращает false
```

<a id="sym-515858"></a>

## UMovieSceneFolderExtensions::RemoveChildObjectBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneFolderExtensions.cpp, строка 198 · function

```
bool UMovieSceneFolderExtensions::RemoveChildObjectBinding(UMovieSceneFolder * Folder,const FMovieSceneBindingProxy InObjectBinding)
```

AST · строки 198–213

```
200 Если (!Folder)
202   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveChildObjectBinding with a null folder"), ELogVerbosity::Error)
203   Возвращает false
206 Если (InObjectBinding.BindingID.IsValid())
208   Вызывает Folder->RemoveChildObjectBinding(InObjectBinding.BindingID)
209   Возвращает true
212 Возвращает false
```

<a id="sym-515859"></a>

## UMovieSceneMaterialTrackExtensions::SetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneMaterialTrackExtensions.cpp, строка 8 · function

```
void UMovieSceneMaterialTrackExtensions::SetMaterialIndex(UMovieSceneComponentMaterialTrack * Track,const int32 MaterialIndex)
```

AST · строки 8–18

```
10 Если (!Track)
12   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMaterialIndex on a null track"), ELogVerbosity::Error)
13   Завершает вызов без значения
16 Вызывает Track->Modify()
17 Вызывает Track->SetMaterialInfo(FComponentMaterialInfo{FName(), MaterialIndex, EComponentMaterialType::IndexedMaterial})
```

<a id="sym-515860"></a>

## UMovieSceneMaterialTrackExtensions::GetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneMaterialTrackExtensions.cpp, строка 20 · function

```
int32 UMovieSceneMaterialTrackExtensions::GetMaterialIndex(UMovieSceneComponentMaterialTrack * Track)
```

AST · строки 20–29

```
22 Если (!Track)
24   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMaterialIndex on a null track"), ELogVerbosity::Error)
25   Возвращает -1
28 Возвращает Track->GetMaterialInfo().MaterialSlotIndex
```

<a id="sym-515861"></a>

## UMovieSceneMaterialTrackExtensions::SetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneMaterialTrackExtensions.cpp, строка 31 · function

```
void UMovieSceneMaterialTrackExtensions::SetMaterialInfo(UMovieSceneComponentMaterialTrack * Track,const FComponentMaterialInfo & MaterialInfo)
```

AST · строки 31–41

```
33 Если (!Track)
35   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMaterialInfo on a null track"), ELogVerbosity::Error)
36   Завершает вызов без значения
39 Вызывает Track->Modify()
40 Вызывает Track->SetMaterialInfo(MaterialInfo)
```

<a id="sym-515862"></a>

## UMovieSceneMaterialTrackExtensions::GetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneMaterialTrackExtensions.cpp, строка 43 · function

```
FComponentMaterialInfo UMovieSceneMaterialTrackExtensions::GetMaterialInfo(UMovieSceneComponentMaterialTrack * Track)
```

AST · строки 43–52

```
45 Если (!Track)
47   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMaterialInfo on a null track"), ELogVerbosity::Error)
48   Возвращает FComponentMaterialInfo()
51 Возвращает Track->GetMaterialInfo()
```

<a id="sym-515863"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.cpp, строка 9 · function

```
void UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialIndex(UMovieScenePrimitiveMaterialTrack * Track,const int32 MaterialIndex)
```

AST · строки 9–19

```
11 Если (!Track)
13   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMaterialIndex on a null track"), ELogVerbosity::Error)
14   Завершает вызов без значения
17 Вызывает Track->Modify()
18 Вызывает Track->SetMaterialInfo(FComponentMaterialInfo{ FName(), MaterialIndex, EComponentMaterialType::IndexedMaterial })
```

<a id="sym-515864"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.cpp, строка 21 · function

```
int32 UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialIndex(UMovieScenePrimitiveMaterialTrack * Track)
```

AST · строки 21–30

```
23 Если (!Track)
25   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMaterialIndex on a null track"), ELogVerbosity::Error)
26   Возвращает -1
29 Возвращает Track->GetMaterialInfo().MaterialSlotIndex
```

<a id="sym-515865"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.cpp, строка 32 · function

```
void UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialInfo(UMovieScenePrimitiveMaterialTrack * Track,const FComponentMaterialInfo & MaterialInfo)
```

AST · строки 32–42

```
34 Если (!Track)
36   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMaterialInfo on a null track"), ELogVerbosity::Error)
37   Завершает вызов без значения
40 Вызывает Track->Modify()
41 Вызывает Track->SetMaterialInfo(MaterialInfo)
```

<a id="sym-515866"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.cpp, строка 44 · function

```
FComponentMaterialInfo UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialInfo(UMovieScenePrimitiveMaterialTrack * Track)
```

AST · строки 44–53

```
46 Если (!Track)
48   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMaterialInfo on a null track"), ELogVerbosity::Error)
49   Возвращает FComponentMaterialInfo()
52 Возвращает Track->GetMaterialInfo()
```

<a id="sym-515867"></a>

## UMovieScenePropertyTrackExtensions::SetPropertyNameAndPath

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 9 · function

```
void UMovieScenePropertyTrackExtensions::SetPropertyNameAndPath(UMovieScenePropertyTrack * Track,const FName & InPropertyName,const FString & InPropertyPath)
```

AST · строки 9–19

```
11 Если (!Track)
13   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPropertyNameAndPath on a null track"), ELogVerbosity::Error)
14   Завершает вызов без значения
17 Вызывает Track->Modify()
18 Вызывает Track->SetPropertyNameAndPath(InPropertyName, InPropertyPath)
```

<a id="sym-515868"></a>

## UMovieScenePropertyTrackExtensions::GetPropertyName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 21 · function

```
FName UMovieScenePropertyTrackExtensions::GetPropertyName(UMovieScenePropertyTrack * Track)
```

AST · строки 21–30

```
23 Если (!Track)
25   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPropertyName on a null track"), ELogVerbosity::Error)
26   Возвращает NAME_None
29 Возвращает Track->GetPropertyName()
```

<a id="sym-515869"></a>

## UMovieScenePropertyTrackExtensions::GetPropertyPath

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 32 · function

```
FString UMovieScenePropertyTrackExtensions::GetPropertyPath(UMovieScenePropertyTrack * Track)
```

AST · строки 32–41

```
34 Если (!Track)
36   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPropertyPath on a null track"), ELogVerbosity::Error)
37   Возвращает FString()
40 Возвращает Track->GetPropertyPath().ToString()
```

<a id="sym-515870"></a>

## UMovieScenePropertyTrackExtensions::GetUniqueTrackName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 43 · function

```
FName UMovieScenePropertyTrackExtensions::GetUniqueTrackName(UMovieScenePropertyTrack * Track)
```

AST · строки 43–56

```
45 Если (!Track)
47   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetUniqueTrackName on a null track"), ELogVerbosity::Error)
48   Возвращает NAME_None
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
52   Возвращает Track->GetTrackName()
53   Ветка препроцессора — #else
54     Возвращает NAME_None
```

<a id="sym-515871"></a>

## UMovieScenePropertyTrackExtensions::SetObjectPropertyClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 58 · function

```
void UMovieScenePropertyTrackExtensions::SetObjectPropertyClass(UMovieSceneObjectPropertyTrack * Track,UClass * PropertyClass,bool bInClassProperty)
```

AST · строки 58–71

```
60 Если (!Track)
62   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetObjectPropertyClass on a null track"), ELogVerbosity::Error)
63   Завершает вызов без значения
66 Вызывает Track->Modify()
67 Записывает в Track->PropertyClass значение PropertyClass
68 Ветка препроцессора — #if WITH_EDITORONLY_DATA
69   Записывает в Track->bClassProperty значение bInClassProperty
```

<a id="sym-515872"></a>

## UMovieScenePropertyTrackExtensions::GetObjectPropertyClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 73 · function

```
UClass * UMovieScenePropertyTrackExtensions::GetObjectPropertyClass(UMovieSceneObjectPropertyTrack * Track)
```

AST · строки 73–82

```
75 Если (!Track)
77   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddEventRepeaterSection on a null track"), ELogVerbosity::Error)
78   Возвращает nullptr
81 Возвращает Track->PropertyClass
```

<a id="sym-515873"></a>

## UMovieScenePropertyTrackExtensions::SetByteTrackEnum

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 84 · function

```
void UMovieScenePropertyTrackExtensions::SetByteTrackEnum(UMovieSceneByteTrack * Track,UEnum * InEnum)
```

AST · строки 84–94

```
86 Если (!Track)
88   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetByteTrackEnum on a null track"), ELogVerbosity::Error)
89   Завершает вызов без значения
92 Вызывает Track->Modify()
93 Вызывает Track->SetEnum(InEnum)
```

<a id="sym-515874"></a>

## UMovieScenePropertyTrackExtensions::GetByteTrackEnum

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieScenePropertyTrackExtensions.cpp, строка 96 · function

```
UEnum * UMovieScenePropertyTrackExtensions::GetByteTrackEnum(UMovieSceneByteTrack * Track)
```

AST · строки 96–105

```
98 Если (!Track)
100   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetByteTrackEnum on a null track"), ELogVerbosity::Error)
101   Возвращает nullptr
104 Возвращает Track->GetEnum()
```

<a id="sym-515875"></a>

## UMovieSceneSectionEasingExtensions::GetEaseInDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionEasingExtensions.cpp, строка 8 · function

```
int32 UMovieSceneSectionEasingExtensions::GetEaseInDuration(UMovieSceneSection * Section)
```

AST · строки 8–16

```
10 Если (!Section)
12   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get ease-in duration on a null section"), ELogVerbosity::Error)
13   Возвращает 0
15 Возвращает Section->Easing.GetEaseInDuration()
```

<a id="sym-515876"></a>

## UMovieSceneSectionEasingExtensions::GetEaseOutDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionEasingExtensions.cpp, строка 18 · function

```
int32 UMovieSceneSectionEasingExtensions::GetEaseOutDuration(UMovieSceneSection * Section)
```

AST · строки 18–26

```
20 Если (!Section)
22   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get ease-out duration on a null section"), ELogVerbosity::Error)
23   Возвращает 0
25 Возвращает Section->Easing.GetEaseOutDuration()
```

<a id="sym-515877"></a>

## UMovieSceneSectionEasingExtensions::SetEaseInDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionEasingExtensions.cpp, строка 28 · function

```
void UMovieSceneSectionEasingExtensions::SetEaseInDuration(UMovieSceneSection * Section,int32 InDuration)
```

AST · строки 28–38

```
30 Если (!Section)
32   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot set ease-in duration on a null section"), ELogVerbosity::Error)
33   Завершает вызов без значения
35 Вызывает Section->Modify()
36 Записывает в Section->Easing.bManualEaseIn значение true
37 Записывает в Section->Easing.ManualEaseInDuration значение InDuration
```

<a id="sym-515878"></a>

## UMovieSceneSectionEasingExtensions::SetEaseOutDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionEasingExtensions.cpp, строка 40 · function

```
void UMovieSceneSectionEasingExtensions::SetEaseOutDuration(UMovieSceneSection * Section,int32 InDuration)
```

AST · строки 40–50

```
42 Если (!Section)
44   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot set ease-out duration on a null section"), ELogVerbosity::Error)
45   Завершает вызов без значения
47 Вызывает Section->Modify()
48 Записывает в Section->Easing.bManualEaseOut значение true
49 Записывает в Section->Easing.ManualEaseOutDuration значение InDuration
```

<a id="sym-515879"></a>

## UMovieSceneSectionExtensions::HasStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 24 · function

```
bool UMovieSceneSectionExtensions::HasStartFrame(UMovieSceneSection * Section)
```

AST · строки 24–33

```
26 Если (!Section)
28   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call HasStartFrame on a null section"), ELogVerbosity::Error)
29   Возвращает false
32 Возвращает Section->HasStartFrame()
```

<a id="sym-515880"></a>

## UMovieSceneSectionExtensions::GetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 35 · function

```
int32 UMovieSceneSectionExtensions::GetStartFrame(UMovieSceneSection * Section)
```

AST · строки 35–59

```
37 Если (!Section)
39   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetStartFrame on a null section"), ELogVerbosity::Error)
40   Возвращает -1
43 Если (!Section->HasStartFrame())
45   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have a start frame"), ELogVerbosity::Error)
46   Возвращает -1
49 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
50 Если (MovieScene)
52   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
53   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(Section->GetRange()), MovieScene->GetTickResolution(), DisplayRate).FloorToFrame().Value
55 Иначе
57   Возвращает -1
```

<a id="sym-515881"></a>

## UMovieSceneSectionExtensions::GetStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 61 · function

```
float UMovieSceneSectionExtensions::GetStartFrameSeconds(UMovieSceneSection * Section)
```

AST · строки 61–83

```
63 Если (!Section)
65   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetStartFrameSeconds on a null section"), ELogVerbosity::Error)
66   Возвращает -1.f
69 Если (!Section->HasStartFrame())
71   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have a start frame"), ELogVerbosity::Error)
72   Возвращает -1.f
75 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
76 Если (MovieScene)
78   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
79   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(Section->GetRange()), MovieScene->GetTickResolution(), DisplayRate))
82 Возвращает -1.f
```

<a id="sym-515882"></a>

## UMovieSceneSectionExtensions::HasEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 85 · function

```
bool UMovieSceneSectionExtensions::HasEndFrame(UMovieSceneSection * Section)
```

AST · строки 85–94

```
87 Если (!Section)
89   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call HasEndFrame on a null section"), ELogVerbosity::Error)
90   Возвращает false
93 Возвращает Section->HasEndFrame()
```

<a id="sym-515883"></a>

## UMovieSceneSectionExtensions::GetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 97 · function

```
int32 UMovieSceneSectionExtensions::GetEndFrame(UMovieSceneSection * Section)
```

AST · строки 97–121

```
99 Если (!Section)
101   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetEndFrame on a null section"), ELogVerbosity::Error)
102   Возвращает -1
105 Если (!Section->HasEndFrame())
107   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an end frame"), ELogVerbosity::Error)
108   Возвращает -1
111 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
112 Если (MovieScene)
114   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
115   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(Section->GetRange()), MovieScene->GetTickResolution(), DisplayRate).FloorToFrame().Value
117 Иначе
119   Возвращает -1
```

<a id="sym-515884"></a>

## UMovieSceneSectionExtensions::GetEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 123 · function

```
float UMovieSceneSectionExtensions::GetEndFrameSeconds(UMovieSceneSection * Section)
```

AST · строки 123–145

```
125 Если (!Section)
127   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetEndFrameSeconds on a null section"), ELogVerbosity::Error)
128   Возвращает -1.f
131 Если (!Section->HasEndFrame())
133   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an end frame"), ELogVerbosity::Error)
134   Возвращает -1.f
137 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
138 Если (MovieScene)
140   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
141   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(Section->GetRange()), MovieScene->GetTickResolution(), DisplayRate))
144 Возвращает -1.f
```

<a id="sym-515885"></a>

## UMovieSceneSectionExtensions::GetAutoSizeHasStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 147 · function

```
bool UMovieSceneSectionExtensions::GetAutoSizeHasStartFrame(UMovieSceneSection * Section)
```

AST · строки 147–157

```
149 Если (!Section)
151   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeHasStartFrame on a null section"), ELogVerbosity::Error)
152   Возвращает false
155 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
156 Возвращает AutoSizeRange.IsSet() && AutoSizeRange->GetLowerBound().IsClosed()
```

<a id="sym-515886"></a>

## UMovieSceneSectionExtensions::GetAutoSizeStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 159 · function

```
int32 UMovieSceneSectionExtensions::GetAutoSizeStartFrame(UMovieSceneSection * Section)
```

AST · строки 159–182

```
161 Если (!Section)
163   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeStartFrame on a null section"), ELogVerbosity::Error)
164   Возвращает -1
167 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
168 Если (!AutoSizeRange.IsSet() || AutoSizeRange->GetLowerBound().IsOpen())
170   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an AutoSize start frame"), ELogVerbosity::Error)
171   Возвращает -1
174 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
175 Если (MovieScene)
177   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
178   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(AutoSizeRange.GetValue()), MovieScene->GetTickResolution(), DisplayRate).FloorToFrame().Value
181 Возвращает -1
```

<a id="sym-515887"></a>

## UMovieSceneSectionExtensions::GetAutoSizeStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 184 · function

```
float UMovieSceneSectionExtensions::GetAutoSizeStartFrameSeconds(UMovieSceneSection * Section)
```

AST · строки 184–207

```
186 Если (!Section)
188   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeStartFrameSeconds on a null section"), ELogVerbosity::Error)
189   Возвращает -1.f
192 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
193 Если (!AutoSizeRange.IsSet() || AutoSizeRange->GetLowerBound().IsOpen())
195   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an AutoSize start frame"), ELogVerbosity::Error)
196   Возвращает -1.f
199 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
200 Если (MovieScene)
202   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
203   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(AutoSizeRange.GetValue()), MovieScene->GetTickResolution(), DisplayRate))
206 Возвращает -1.f
```

<a id="sym-515888"></a>

## UMovieSceneSectionExtensions::GetAutoSizeHasEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 209 · function

```
bool UMovieSceneSectionExtensions::GetAutoSizeHasEndFrame(UMovieSceneSection * Section)
```

AST · строки 209–219

```
211 Если (!Section)
213   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeHasEndFrame on a null section"), ELogVerbosity::Error)
214   Возвращает false
217 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
218 Возвращает AutoSizeRange.IsSet() && AutoSizeRange->GetUpperBound().IsClosed()
```

<a id="sym-515889"></a>

## UMovieSceneSectionExtensions::GetAutoSizeEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 221 · function

```
int32 UMovieSceneSectionExtensions::GetAutoSizeEndFrame(UMovieSceneSection * Section)
```

AST · строки 221–244

```
223 Если (!Section)
225   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeEndFrame on a null section"), ELogVerbosity::Error)
226   Возвращает -1
229 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
230 Если (!AutoSizeRange.IsSet() || AutoSizeRange->GetUpperBound().IsOpen())
232   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an AutoSize end frame"), ELogVerbosity::Error)
233   Возвращает -1
236 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
237 Если (MovieScene)
239   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
240   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(AutoSizeRange.GetValue()), MovieScene->GetTickResolution(), DisplayRate).FloorToFrame().Value
243 Возвращает -1
```

<a id="sym-515890"></a>

## UMovieSceneSectionExtensions::GetAutoSizeEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 246 · function

```
float UMovieSceneSectionExtensions::GetAutoSizeEndFrameSeconds(UMovieSceneSection * Section)
```

AST · строки 246–269

```
248 Если (!Section)
250   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetAutoSizeEndFrameSeconds on a null section"), ELogVerbosity::Error)
251   Возвращает -1.f
254 Объявляет — TOptional<TRange<FFrameNumber>> AutoSizeRange = Section->GetAutoSizeRange();
255 Если (!AutoSizeRange.IsSet() || AutoSizeRange->GetUpperBound().IsOpen())
257   Вызывает FFrame::KismetExecutionMessage(TEXT("Section does not have an AutoSize end frame"), ELogVerbosity::Error)
258   Возвращает -1.f
261 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
262 Если (MovieScene)
264   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
265   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(AutoSizeRange.GetValue()), MovieScene->GetTickResolution(), DisplayRate))
268 Возвращает -1.f
```

<a id="sym-515891"></a>

## UMovieSceneSectionExtensions::SetRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 271 · function

```
void UMovieSceneSectionExtensions::SetRange(UMovieSceneSection * Section,int32 StartFrame,int32 EndFrame)
```

AST · строки 271–297

```
273 Если (!Section)
275   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetRange on a null section"), ELogVerbosity::Error)
276   Завершает вызов без значения
279 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
280 Если (MovieScene)
282   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
284   Объявляет — TRange<FFrameNumber> NewRange;
285   Вызывает NewRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(ConvertFrameTime(StartFrame, DisplayRate, MovieScene->GetTickResolution()).FrameNumber))
286   Вызывает NewRange.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(ConvertFrameTime(EndFrame, DisplayRate, MovieScene->GetTickResolution()).FrameNumber))
288   Если (NewRange.GetLowerBound().IsOpen() || NewRange.GetUpperBound().IsOpen() || NewRange.GetLowerBoundValue() <= NewRange.GetUpperBoundValue())
290     Вызывает Section->SetRange(NewRange)
292   Иначе
294     Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid range specified"), ELogVerbosity::Error)
```

<a id="sym-515892"></a>

## UMovieSceneSectionExtensions::SetRangeSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 299 · function

```
void UMovieSceneSectionExtensions::SetRangeSeconds(UMovieSceneSection * Section,float StartTime,float EndTime)
```

AST · строки 299–325

```
301 Если (!Section)
303   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetRangeSeconds on a null section"), ELogVerbosity::Error)
304   Завершает вызов без значения
307 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
308 Если (MovieScene)
310   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
312   Объявляет — TRange<FFrameNumber> NewRange;
313   Вызывает NewRange.SetLowerBound((StartTime * MovieScene->GetTickResolution()).RoundToFrame())
314   Вызывает NewRange.SetUpperBound((EndTime * MovieScene->GetTickResolution()).RoundToFrame())
316   Если (NewRange.GetLowerBound().IsOpen() || NewRange.GetUpperBound().IsOpen() || NewRange.GetLowerBoundValue() <= NewRange.GetUpperBoundValue())
318     Вызывает Section->SetRange(NewRange)
320   Иначе
322     Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid range specified"), ELogVerbosity::Error)
```

<a id="sym-515893"></a>

## UMovieSceneSectionExtensions::SetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 327 · function

```
void UMovieSceneSectionExtensions::SetStartFrame(UMovieSceneSection * Section,int32 StartFrame)
```

AST · строки 327–342

```
329 Если (!Section)
331   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetStartFrame on a null section"), ELogVerbosity::Error)
332   Завершает вызов без значения
335 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
336 Если (MovieScene)
338   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
340   Вызывает Section->SetStartFrame(ConvertFrameTime(StartFrame, DisplayRate, MovieScene->GetTickResolution()).FrameNumber)
```

<a id="sym-515894"></a>

## UMovieSceneSectionExtensions::SetStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 344 · function

```
void UMovieSceneSectionExtensions::SetStartFrameSeconds(UMovieSceneSection * Section,float StartTime)
```

AST · строки 344–357

```
346 Если (!Section)
348   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetStartFrameSeconds on a null section"), ELogVerbosity::Error)
349   Завершает вызов без значения
352 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
353 Если (MovieScene)
355   Вызывает Section->SetStartFrame((StartTime * MovieScene->GetTickResolution()).RoundToFrame())
```

<a id="sym-515895"></a>

## UMovieSceneSectionExtensions::SetStartFrameBounded

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 359 · function

```
void UMovieSceneSectionExtensions::SetStartFrameBounded(UMovieSceneSection * Section,bool bIsBounded)
```

AST · строки 359–385

```
361 Если (!Section)
363   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetStartFrameBounded on a null section"), ELogVerbosity::Error)
364   Завершает вызов без значения
367 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
368 Если (MovieScene)
370   Если (bIsBounded)
372     Объявляет — int32 NewFrameNumber = 0;
373     Если (!MovieScene->GetPlaybackRange().GetLowerBound().IsOpen())
375       Записывает в NewFrameNumber значение MovieScene->GetPlaybackRange().GetLowerBoundValue().Value
378     Вызывает Section->SectionRange.Value.SetLowerBound(TRangeBound<FFrameNumber>(FFrameNumber(NewFrameNumber)))
380   Иначе
382     Вызывает Section->SectionRange.Value.SetLowerBound(TRangeBound<FFrameNumber>())
```

<a id="sym-515896"></a>

## UMovieSceneSectionExtensions::SetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 387 · function

```
void UMovieSceneSectionExtensions::SetEndFrame(UMovieSceneSection * Section,int32 EndFrame)
```

AST · строки 387–402

```
389 Если (!Section)
391   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetEndFrame on a null section"), ELogVerbosity::Error)
392   Завершает вызов без значения
395 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
396 Если (MovieScene)
398   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
400   Вызывает Section->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(ConvertFrameTime(EndFrame, DisplayRate, MovieScene->GetTickResolution()).FrameNumber))
```

<a id="sym-515897"></a>

## UMovieSceneSectionExtensions::SetEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 404 · function

```
void UMovieSceneSectionExtensions::SetEndFrameSeconds(UMovieSceneSection * Section,float EndTime)
```

AST · строки 404–417

```
406 Если (!Section)
408   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetEndFrameSeconds on a null section"), ELogVerbosity::Error)
409   Завершает вызов без значения
412 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
413 Если (MovieScene)
415   Вызывает Section->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive((EndTime * MovieScene->GetTickResolution()).RoundToFrame()))
```

<a id="sym-515898"></a>

## UMovieSceneSectionExtensions::SetEndFrameBounded

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 419 · function

```
void UMovieSceneSectionExtensions::SetEndFrameBounded(UMovieSceneSection * Section,bool bIsBounded)
```

AST · строки 419–445

```
421 Если (!Section)
423   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetEndFrameBounded on a null section"), ELogVerbosity::Error)
424   Завершает вызов без значения
427 Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
428 Если (MovieScene)
430   Если (bIsBounded)
432     Объявляет — int32 NewFrameNumber = 0;
433     Если (!MovieScene->GetPlaybackRange().GetUpperBound().IsOpen())
435       Записывает в NewFrameNumber значение MovieScene->GetPlaybackRange().GetUpperBoundValue().Value
438     Вызывает Section->SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>(FFrameNumber(NewFrameNumber)))
440   Иначе
442     Вызывает Section->SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>())
```

<a id="sym-515899"></a>

## SetScriptingChannelHandle

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 448 · function

```
void SetScriptingChannelHandle(UMovieSceneScriptingFloatChannel * ScriptingChannel,FMovieSceneChannelProxy & ChannelProxy,int32 ChannelIndex)
```

AST · строки 448–451

```
450 Записывает в ScriptingChannel->FloatChannelHandle значение ChannelProxy.MakeHandle<FMovieSceneFloatChannel>(ChannelIndex)
```

<a id="sym-515900"></a>

## SetScriptingChannelHandle

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 453 · function

```
void SetScriptingChannelHandle(UMovieSceneScriptingFloatChannel * ScriptingChannel,FMovieSceneChannelProxy & ChannelProxy,int32 ChannelIndex)
```

AST · строки 453–456

```
455 Записывает в ScriptingChannel->DoubleChannelHandle значение ChannelProxy.MakeHandle<FMovieSceneDoubleChannel>(ChannelIndex)
```

<a id="sym-515901"></a>

## UMovieSceneSectionExtensions::SetGetCustomChannelsFunction

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 462 · function

```
FGuid UMovieSceneSectionExtensions::SetGetCustomChannelsFunction(TFunction<bool (UMovieSceneSection * Section,TSubclassOf<UMovieSceneScriptingChannel> ChannelType,TArray<UMovieSceneScriptingChannel * > & OutChannels)> CustommFunc)
```

AST · строки 462–467

```
464 Объявляет — FGuid NewGuid = FGuid::NewGuid();
465 Вызывает CustomChannelsCallbacks.Add(NewGuid,CustommFunc)
466 Возвращает NewGuid
```

<a id="sym-515902"></a>

## UMovieSceneSectionExtensions::RemoveGetCustomChannelsFunction

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 468 · function

```
void UMovieSceneSectionExtensions::RemoveGetCustomChannelsFunction(const FGuid & InGuid)
```

Передаёт управление CustomChannelsCallbacks.Remove с аргументами InGuid. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает CustomChannelsCallbacks.Remove(InGuid)
```

<a id="sym-515903"></a>

## UMovieSceneSectionExtensions::GetAllChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 473 · function

```
TArray<UMovieSceneScriptingChannel * > UMovieSceneSectionExtensions::GetAllChannels(UMovieSceneSection * Section)
```

AST · строки 473–506

```
475 Объявляет — TArray<UMovieSceneScriptingChannel*> Channels;
476 Если (!Section)
478   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get channels for null section"), ELogVerbosity::Error)
479   Возвращает Channels
481 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
486 Объявляет — TWeakObjectPtr<UMovieSceneSequence> Sequence = Section->GetTypedOuter<UMovieSceneSequence>();
487 Вызывает GetScriptingChannelsForChannel<FMovieSceneBoolChannel, UMovieSceneScriptingBoolChannel>(ChannelProxy, Sequence, Section, Channels)
488 Вызывает GetScriptingChannelsForChannel<FMovieSceneByteChannel, UMovieSceneScriptingByteChannel>(ChannelProxy, Sequence, Section, Channels)
489 Вызывает GetScriptingChannelsForChannel<FMovieSceneFloatChannel, UMovieSceneScriptingFloatChannel>(ChannelProxy, Sequence, Section, Channels)
490 Вызывает GetScriptingChannelsForChannel<FMovieSceneDoubleChannel, UMovieSceneScriptingDoubleChannel>(ChannelProxy, Sequence, Section, Channels)
491 Вызывает GetScriptingChannelsForChannel<FMovieSceneIntegerChannel, UMovieSceneScriptingIntegerChannel>(ChannelProxy, Sequence, Section, Channels)
492 Вызывает GetScriptingChannelsForChannel<FMovieSceneStringChannel, UMovieSceneScriptingStringChannel>(ChannelProxy, Sequence, Section, Channels)
493 Вызывает GetScriptingChannelsForChannel<FMovieSceneTextChannel, UMovieSceneScriptingTextChannel>(ChannelProxy, Sequence, Section, Channels)
494 Вызывает GetScriptingChannelsForChannel<FMovieSceneEventChannel, UMovieSceneScriptingEventChannel>(ChannelProxy, Sequence, Section, Channels)
495 Вызывает GetScriptingChannelsForChannel<FMovieSceneActorReferenceChannel, UMovieSceneScriptingActorReferenceChannel>(ChannelProxy, Sequence, Section, Channels)
496 Вызывает GetScriptingChannelsForChannel<FMovieSceneObjectPathChannel, UMovieSceneScriptingObjectPathChannel>(ChannelProxy, Sequence, Section, Channels)
497 Вызывает GetScriptingChannelsForChannel<FMovieSceneParticleChannel, UMovieSceneScriptingParticleChannel>(ChannelProxy, Sequence, Section, Channels)
500 Перебор — for (const TPair<FGuid,TFunction<bool(UMovieSceneSection* Section, TSubclassOf<UMovieSceneScriptingChannel> ChannelType, TArray<UMovieSceneScriptingChannel*>& OutChannels)>>& Function : CustomChannelsCallbacks)
503   Вызывает Function.Value(Section, UMovieSceneScriptingChannel::StaticClass(), Channels)
505 Возвращает Channels
```

<a id="sym-515904"></a>

## UMovieSceneSectionExtensions::GetChannelsByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 508 · function

```
TArray<UMovieSceneScriptingChannel * > UMovieSceneSectionExtensions::GetChannelsByType(UMovieSceneSection * Section,TSubclassOf<UMovieSceneScriptingChannel> ChannelType)
```

AST · строки 508–551

```
510 Объявляет — TArray<UMovieSceneScriptingChannel*> Channels;
511 Если (!Section)
513   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get channels for null section"), ELogVerbosity::Error)
514   Возвращает Channels
517 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
520 Объявляет — TWeakObjectPtr<UMovieSceneSequence> Sequence = Section->GetTypedOuter<UMovieSceneSequence>();
523 Перебор — for (const TPair<FGuid, TFunction<bool(UMovieSceneSection* Section, TSubclassOf<UMovieSceneScriptingChannel> ChannelType, TArray<UMovieSceneScriptingChannel*>& OutChannels)>>& Function : CustomChannelsCallbacks)
526   Если (Function.Value(Section, ChannelType, Channels))
528     Возвращает Channels
534 Если (ChannelType == UMovieSceneScriptingBoolChannel::StaticClass())
534   Вызывает GetScriptingChannelsForChannel<FMovieSceneBoolChannel, UMovieSceneScriptingBoolChannel>(ChannelProxy, Sequence, Section, Channels)
535 Иначе
535   Если (ChannelType == UMovieSceneScriptingByteChannel::StaticClass())
535     Вызывает GetScriptingChannelsForChannel<FMovieSceneByteChannel, UMovieSceneScriptingByteChannel>(ChannelProxy, Sequence, Section, Channels)
536   Иначе
536     Если (ChannelType == UMovieSceneScriptingFloatChannel::StaticClass())
536       Вызывает GetScriptingChannelsForChannel<FMovieSceneFloatChannel, UMovieSceneScriptingFloatChannel>(ChannelProxy, Sequence, Section, Channels)
537     Иначе
537       Если (ChannelType == UMovieSceneScriptingDoubleChannel::StaticClass())
537         Вызывает GetScriptingChannelsForChannel<FMovieSceneDoubleChannel, UMovieSceneScriptingDoubleChannel>(ChannelProxy, Sequence, Section, Channels)
538       Иначе
538         Если (ChannelType == UMovieSceneScriptingIntegerChannel::StaticClass())
538           Вызывает GetScriptingChannelsForChannel<FMovieSceneIntegerChannel, UMovieSceneScriptingIntegerChannel>(ChannelProxy, Sequence, Section, Channels)
539         Иначе
539           Если (ChannelType == UMovieSceneScriptingStringChannel::StaticClass())
539             Вызывает GetScriptingChannelsForChannel<FMovieSceneStringChannel, UMovieSceneScriptingStringChannel>(ChannelProxy, Sequence, Section, Channels)
540           Иначе
540             Если (ChannelType == UMovieSceneScriptingTextChannel::StaticClass())
540               Вызывает GetScriptingChannelsForChannel<FMovieSceneTextChannel, UMovieSceneScriptingTextChannel>(ChannelProxy, Sequence, Section, Channels)
541             Иначе
541               Если (ChannelType == UMovieSceneScriptingEventChannel::StaticClass())
541                 Вызывает GetScriptingChannelsForChannel<FMovieSceneEventChannel, UMovieSceneScriptingEventChannel>(ChannelProxy, Sequence, Section, Channels)
542               Иначе
542                 Если (ChannelType == UMovieSceneScriptingActorReferenceChannel::StaticClass())
542                   Вызывает GetScriptingChannelsForChannel<FMovieSceneActorReferenceChannel, UMovieSceneScriptingActorReferenceChannel>(ChannelProxy, Sequence, Section, Channels)
543                 Иначе
543                   Если (ChannelType == UMovieSceneScriptingObjectPathChannel::StaticClass())
543                     Вызывает GetScriptingChannelsForChannel<FMovieSceneObjectPathChannel, UMovieSceneScriptingObjectPathChannel>(ChannelProxy, Sequence, Section, Channels)
544                   Иначе
544                     Если (ChannelType == UMovieSceneScriptingParticleChannel::StaticClass())
544                       Вызывает GetScriptingChannelsForChannel<FMovieSceneParticleChannel, UMovieSceneScriptingParticleChannel>(ChannelProxy, Sequence, Section, Channels)
545                     Иначе
547                       Вызывает FFrame::KismetExecutionMessage(TEXT("Unsupported ChannelType for FindChannelsByType!"), ELogVerbosity::Error)
550 Возвращает Channels
```

<a id="sym-515905"></a>

## UMovieSceneSectionExtensions::GetChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 553 · function

```
UMovieSceneScriptingChannel * UMovieSceneSectionExtensions::GetChannel(UMovieSceneSection * Section,const FName & ChannelName)
```

AST · строки 553–619

```
555 Ветка препроцессора — #if WITH_EDITORONLY_DATA
557   Если (!Section)
559     Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get channel for null section"), ELogVerbosity::Error)
560     Возвращает nullptr
562   Объявляет — FMovieSceneChannel* MovieSceneChannel = UMovieSceneSectionExtensions::GetMovieSceneChannel(Section, ChannelName);
563   Если (!MovieSceneChannel)
565     Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get channel with this name"), ELogVerbosity::Error)
566     Возвращает nullptr
569   Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
570   Объявляет — FMovieSceneChannelHandle ChanneHandle = ChannelProxy.GetChannelByName(ChannelName);
571   Объявляет — TWeakObjectPtr<UMovieSceneSequence> Sequence = Section->GetTypedOuter<UMovieSceneSequence>();
572   Если (ChanneHandle.GetChannelTypeName() == FMovieSceneBoolChannel::StaticStruct()->GetFName())
574     Возвращает GetScriptingChannelForChannel<FMovieSceneBoolChannel, UMovieSceneScriptingBoolChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
576   Иначе
576     Если (ChanneHandle.GetChannelTypeName() == FMovieSceneByteChannel::StaticStruct()->GetFName())
578       Возвращает GetScriptingChannelForChannel<FMovieSceneByteChannel, UMovieSceneScriptingByteChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
580     Иначе
580       Если (ChanneHandle.GetChannelTypeName() == FMovieSceneFloatChannel::StaticStruct()->GetFName())
582         Возвращает GetScriptingChannelForChannel<FMovieSceneFloatChannel, UMovieSceneScriptingFloatChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
584       Иначе
584         Если (ChanneHandle.GetChannelTypeName() == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
586           Возвращает GetScriptingChannelForChannel<FMovieSceneDoubleChannel, UMovieSceneScriptingDoubleChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
588         Иначе
588           Если (ChanneHandle.GetChannelTypeName() == FMovieSceneIntegerChannel::StaticStruct()->GetFName())
590             Возвращает GetScriptingChannelForChannel<FMovieSceneIntegerChannel, UMovieSceneScriptingIntegerChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
592           Иначе
592             Если (ChanneHandle.GetChannelTypeName() == FMovieSceneStringChannel::StaticStruct()->GetFName())
594               Возвращает GetScriptingChannelForChannel<FMovieSceneStringChannel, UMovieSceneScriptingStringChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
596             Иначе
596               Если (ChanneHandle.GetChannelTypeName() == FMovieSceneTextChannel::StaticStruct()->GetFName())
598                 Возвращает GetScriptingChannelForChannel<FMovieSceneTextChannel, UMovieSceneScriptingTextChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
600               Иначе
600                 Если (ChanneHandle.GetChannelTypeName() == FMovieSceneEventChannel::StaticStruct()->GetFName())
602                   Возвращает GetScriptingChannelForChannel<FMovieSceneEventChannel, UMovieSceneScriptingEventChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
604                 Иначе
604                   Если (ChanneHandle.GetChannelTypeName() == FMovieSceneActorReferenceChannel::StaticStruct()->GetFName())
606                     Возвращает GetScriptingChannelForChannel<FMovieSceneActorReferenceChannel, UMovieSceneScriptingActorReferenceChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
608                   Иначе
608                     Если (ChanneHandle.GetChannelTypeName() == FMovieSceneObjectPathChannel::StaticStruct()->GetFName())
610                       Возвращает GetScriptingChannelForChannel<FMovieSceneObjectPathChannel, UMovieSceneScriptingObjectPathChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
612                     Иначе
612                       Если (ChanneHandle.GetChannelTypeName() == FMovieSceneParticleChannel::StaticStruct()->GetFName())
614                         Возвращает GetScriptingChannelForChannel<FMovieSceneParticleChannel, UMovieSceneScriptingParticleChannel>(MovieSceneChannel, ChannelProxy, ChanneHandle, Sequence, Section, ChannelName)
617 Вызывает FFrame::KismetExecutionMessage(TEXT("Could not find channel"), ELogVerbosity::Error)
618 Возвращает nullptr
```

<a id="sym-515906"></a>

## GetSubSectionChain

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 621 · function

```
bool GetSubSectionChain(UMovieSceneSubSection * InSubSection,UMovieSceneSequence * ParentSequence,TArray<UMovieSceneSubSection * > & SubSectionChain)
```

AST · строки 621–644

```
623 Объявляет — UMovieScene* ParentMovieScene = ParentSequence->GetMovieScene();
624 Перебор — for (UMovieSceneTrack* Track : ParentMovieScene->GetTracks())
626   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
628     Если (Section == InSubSection)
630       Вызывает SubSectionChain.Add(InSubSection)
631       Возвращает true
633     Если (Section->IsA(UMovieSceneSubSection::StaticClass()))
635       Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
636       Если (GetSubSectionChain(InSubSection, SubSection->GetSequence(), SubSectionChain))
638         Вызывает SubSectionChain.Add(SubSection)
643 Возвращает false
```

<a id="sym-515907"></a>

## UMovieSceneSectionExtensions::GetParentSequenceFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 647 · function

```
int32 UMovieSceneSectionExtensions::GetParentSequenceFrame(UMovieSceneSubSection * InSubSection,int32 InFrame,UMovieSceneSequence * ParentSequence)
```

AST · строки 647–676

```
649 Если (InSubSection == nullptr || ParentSequence == nullptr)
651   Вызывает UE_LOGF(LogMovieScene, Error, "UMovieSceneSectionExtension::GetParentSequenceFrame failed because either sub section or parent sequence is null! SubSection: %ls ParentSequence: %ls", InSubSection ? *InSubSection->GetFullName() : TEXT("None"), ParentSequence ? *ParentSequence->GetFullName() : TEXT("None"))
652   Возвращает InFrame
655 Объявляет — TArray<UMovieSceneSubSection*> SubSectionChain;
656 Вызывает GetSubSectionChain(InSubSection, ParentSequence, SubSectionChain)
658 Объявляет — FFrameRate LocalDisplayRate = InSubSection->GetSequence()->GetMovieScene()->GetDisplayRate();
659 Объявляет — FFrameRate LocalTickResolution = InSubSection->GetSequence()->GetMovieScene()->GetTickResolution();
660 Объявляет — FFrameTime LocalFrameTime = ConvertFrameTime(InFrame, LocalDisplayRate, LocalTickResolution);
662 Цикл — for (int32 SectionIndex = 0; SectionIndex < SubSectionChain.Num(); ++SectionIndex)
664   Объявляет — TOptional<FFrameTime> NewLocalTime = SubSectionChain[SectionIndex]->OuterToInnerTransform().Inverse().TryTransformTime(LocalFrameTime);
665   Если (NewLocalTime)
667     Записывает в LocalFrameTime значение NewLocalTime.GetValue()
671 Объявляет — FFrameRate ParentDisplayRate = ParentSequence->GetMovieScene()->GetDisplayRate();
672 Объявляет — FFrameRate ParentTickResolution = ParentSequence->GetMovieScene()->GetTickResolution();
674 Записывает в LocalFrameTime значение ConvertFrameTime(LocalFrameTime, ParentTickResolution, ParentDisplayRate)
675 Возвращает LocalFrameTime.GetFrame().Value
```

<a id="sym-515908"></a>

## UMovieSceneSectionExtensions::GetMovieSceneChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSectionExtensions.cpp, строка 678 · function

```
FMovieSceneChannel * UMovieSceneSectionExtensions::GetMovieSceneChannel(UMovieSceneSection * Section,const FName & Name)
```

AST · строки 678–701

```
680 Ветка препроцессора — #if WITH_EDITORONLY_DATA
682   Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
683   Перебор — for (const FMovieSceneChannelEntry& Entry : Section->GetChannelProxy().GetAllEntries())
685     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
686     Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry.GetMetaData();
687     Цикл — for (int32 Index = 0; Index < MetaData.Num(); ++Index)
689       Если (MetaData[Index].bEnabled)
691         Объявляет — const FName ChannelName = MetaData[Index].Name;
692         Если (ChannelName == Name)
694           Возвращает Channels[Index]
700 Возвращает nullptr
```

<a id="sym-515909"></a>

## UMovieSceneSequenceExtensions::FilterTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 19 · function

```
TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FilterTracks(TArrayView<UMovieSceneTrack * const> InTracks,UClass * DesiredClass,bool bExactMatch)
```

AST · строки 19–34

```
21 Объявляет — TArray<UMovieSceneTrack*> Tracks;
23 Перебор — for (UMovieSceneTrack* Track : InTracks)
25   Объявляет — UClass* TrackClass = Track->GetClass();
27   Если ( TrackClass == DesiredClass || (!bExactMatch && TrackClass->IsChildOf(DesiredClass)) )
29     Вызывает Tracks.Add(Track)
33 Возвращает Tracks
```

<a id="sym-515910"></a>

## UMovieSceneSequenceExtensions::GetMovieScene

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 36 · function

```
UMovieScene * UMovieSceneSequenceExtensions::GetMovieScene(UMovieSceneSequence * Sequence)
```

AST · строки 36–45

```
38 Если (!Sequence)
40   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMovieScene on a null sequence"), ELogVerbosity::Error)
41   Возвращает nullptr
44 Возвращает Sequence->GetMovieScene()
```

<a id="sym-515911"></a>

## UMovieSceneSequenceExtensions::GetTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 47 · function

```
TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::GetTracks(UMovieSceneSequence * Sequence)
```

AST · строки 47–69

```
49 Если (!Sequence)
51   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTracks on a null sequence"), ELogVerbosity::Error)
52   Возвращает TArray<UMovieSceneTrack*>()
55 Объявляет — TArray<UMovieSceneTrack*> Tracks;
57 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
58 Если (MovieScene)
60   Записывает в Tracks значение MovieScene->GetTracks()
62   Если (UMovieSceneTrack* CameraCutTrack = MovieScene->GetCameraCutTrack())
64     Вызывает Tracks.Add(CameraCutTrack)
68 Возвращает Tracks
```

<a id="sym-515912"></a>

## UMovieSceneSequenceExtensions::FindTracksByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 71 · function

```
TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FindTracksByType(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 71–98

```
73 Если (!Sequence)
75   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindTracksByType on a null sequence"), ELogVerbosity::Error)
76   Возвращает TArray<UMovieSceneTrack*>()
79 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
80 Объявляет — UClass* DesiredClass = TrackType.Get();
82 Если (MovieScene && DesiredClass)
84   Объявляет — bool bExactMatch = false;
85   Объявляет — TArray<UMovieSceneTrack*> MatchedTracks = FilterTracks(MovieScene->GetTracks(), TrackType.Get(), bExactMatch);
88   Объявляет — UMovieSceneTrack* CameraCutTrack = MovieScene->GetCameraCutTrack();
89   Если (CameraCutTrack && CameraCutTrack->GetClass()->IsChildOf(DesiredClass))
91     Вызывает MatchedTracks.Add(CameraCutTrack)
94   Возвращает MatchedTracks
97 Возвращает TArray<UMovieSceneTrack*>()
```

<a id="sym-515913"></a>

## UMovieSceneSequenceExtensions::FindTracksByExactType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 100 · function

```
TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FindTracksByExactType(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 100–127

```
102 Если (!Sequence)
104   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindTracksByExactType on a null sequence"), ELogVerbosity::Error)
105   Возвращает TArray<UMovieSceneTrack*>()
108 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
109 Объявляет — UClass* DesiredClass = TrackType.Get();
111 Если (MovieScene && DesiredClass)
113   Объявляет — bool bExactMatch = true;
114   Объявляет — TArray<UMovieSceneTrack*> MatchedTracks = FilterTracks(MovieScene->GetTracks(), TrackType.Get(), bExactMatch);
117   Объявляет — UMovieSceneTrack* CameraCutTrack = MovieScene->GetCameraCutTrack();
118   Если (CameraCutTrack && CameraCutTrack->GetClass() == DesiredClass)
120     Вызывает MatchedTracks.Add(CameraCutTrack)
123   Возвращает MatchedTracks
126 Возвращает TArray<UMovieSceneTrack*>()
```

<a id="sym-515914"></a>

## UMovieSceneSequenceExtensions::AddTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 129 · function

```
UMovieSceneTrack * UMovieSceneSequenceExtensions::AddTrack(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

AST · строки 129–152

```
131 Если (!Sequence)
133   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddTrack on a null sequence"), ELogVerbosity::Error)
134   Возвращает nullptr
138 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
139 Если (MovieScene)
141   Если (TrackType->IsChildOf(UMovieSceneCameraCutTrack::StaticClass()))
143     Возвращает MovieScene->AddCameraCutTrack(TrackType)
145   Иначе
147     Возвращает MovieScene->AddTrack(TrackType)
151 Возвращает nullptr
```

<a id="sym-515915"></a>

## UMovieSceneSequenceExtensions::RemoveTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 154 · function

```
bool UMovieSceneSequenceExtensions::RemoveTrack(UMovieSceneSequence * Sequence,UMovieSceneTrack * Track)
```

AST · строки 154–177

```
156 Если (!Sequence)
158   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveTrack on a null sequence"), ELogVerbosity::Error)
159   Возвращает false
162 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
163 Если (MovieScene)
165   Если (Track->IsA(UMovieSceneCameraCutTrack::StaticClass()))
167     Вызывает MovieScene->RemoveCameraCutTrack()
168     Возвращает true
170   Иначе
172     Возвращает MovieScene->RemoveTrack(*Track)
176 Возвращает false
```

<a id="sym-515916"></a>

## UMovieSceneSequenceExtensions::GetDisplayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 180 · function

```
FFrameRate UMovieSceneSequenceExtensions::GetDisplayRate(UMovieSceneSequence * Sequence)
```

AST · строки 180–190

```
182 Если (!Sequence)
184   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetDisplayRate on a null sequence"), ELogVerbosity::Error)
185   Возвращает FFrameRate()
188 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
189 Возвращает MovieScene ? MovieScene->GetDisplayRate() : FFrameRate()
```

<a id="sym-515917"></a>

## UMovieSceneSequenceExtensions::SetDisplayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 192 · function

```
void UMovieSceneSequenceExtensions::SetDisplayRate(UMovieSceneSequence * Sequence,FFrameRate DisplayRate)
```

AST · строки 192–207

```
194 Если (!Sequence)
196   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetDisplayRate on a null sequence"), ELogVerbosity::Error)
197   Завершает вызов без значения
200 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
201 Если (MovieScene)
203   Вызывает MovieScene->Modify()
205   Вызывает MovieScene->SetDisplayRate(DisplayRate)
```

<a id="sym-515918"></a>

## UMovieSceneSequenceExtensions::GetTickResolution

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 209 · function

```
FFrameRate UMovieSceneSequenceExtensions::GetTickResolution(UMovieSceneSequence * Sequence)
```

AST · строки 209–219

```
211 Если (!Sequence)
213   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTickResolution on a null sequence"), ELogVerbosity::Error)
214   Возвращает FFrameRate()
217 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
218 Возвращает MovieScene ? MovieScene->GetTickResolution() : FFrameRate()
```

<a id="sym-515919"></a>

## UMovieSceneSequenceExtensions::SetTickResolution

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 221 · function

```
void UMovieSceneSequenceExtensions::SetTickResolution(UMovieSceneSequence * Sequence,FFrameRate TickResolution)
```

AST · строки 221–236

```
223 Если (!Sequence)
225   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetTickResolution on a null sequence"), ELogVerbosity::Error)
226   Завершает вызов без значения
229 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
230 Если (MovieScene)
232   Вызывает MovieScene->Modify()
234   Вызывает UE::MovieScene::TimeHelpers::MigrateFrameTimes(MovieScene->GetTickResolution(), TickResolution, MovieScene)
```

<a id="sym-515920"></a>

## UMovieSceneSequenceExtensions::SetTickResolutionDirectly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 238 · function

```
void UMovieSceneSequenceExtensions::SetTickResolutionDirectly(UMovieSceneSequence * Sequence,FFrameRate TickResolution)
```

AST · строки 238–253

```
240 Если (!Sequence)
242   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetTickResolutionDirectly on a null sequence"), ELogVerbosity::Error)
243   Завершает вызов без значения
246 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
247 Если (MovieScene)
249   Вызывает MovieScene->Modify()
251   Вызывает MovieScene->SetTickResolutionDirectly(TickResolution)
```

<a id="sym-515921"></a>

## UMovieSceneSequenceExtensions::MakeRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 255 · function

```
FSequencerScriptingRange UMovieSceneSequenceExtensions::MakeRange(UMovieSceneSequence * Sequence,int32 StartFrame,int32 Duration)
```

AST · строки 255–265

```
257 Если (!Sequence)
259   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call MakeRange on a null sequence"), ELogVerbosity::Error)
260   Возвращает FSequencerScriptingRange()
263 Объявляет — FFrameRate FrameRate = GetDisplayRate(Sequence);
264 Возвращает FSequencerScriptingRange::FromNative(TRange<FFrameNumber>(StartFrame, StartFrame+Duration), FrameRate, FrameRate)
```

<a id="sym-515922"></a>

## UMovieSceneSequenceExtensions::MakeRangeSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 267 · function

```
FSequencerScriptingRange UMovieSceneSequenceExtensions::MakeRangeSeconds(UMovieSceneSequence * Sequence,float StartTime,float Duration)
```

AST · строки 267–277

```
269 Если (!Sequence)
271   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call MakeRangeSeconds on a null sequence"), ELogVerbosity::Error)
272   Возвращает FSequencerScriptingRange()
275 Объявляет — FFrameRate FrameRate = GetDisplayRate(Sequence);
276 Возвращает FSequencerScriptingRange::FromNative(TRange<FFrameNumber>((StartTime*FrameRate).FloorToFrame(), ((StartTime+Duration) * FrameRate).CeilToFrame()), FrameRate, FrameRate)
```

<a id="sym-515923"></a>

## UMovieSceneSequenceExtensions::GetPlaybackRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 279 · function

```
FSequencerScriptingRange UMovieSceneSequenceExtensions::GetPlaybackRange(UMovieSceneSequence * Sequence)
```

AST · строки 279–296

```
281 Если (!Sequence)
283   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPlaybackRange on a null sequence"), ELogVerbosity::Error)
284   Возвращает FSequencerScriptingRange()
287 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
288 Если (MovieScene)
290   Возвращает FSequencerScriptingRange::FromNative(MovieScene->GetPlaybackRange(), GetTickResolution(Sequence), GetDisplayRate(Sequence))
292 Иначе
294   Возвращает FSequencerScriptingRange()
```

<a id="sym-515924"></a>

## UMovieSceneSequenceExtensions::GetPlaybackStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 298 · function

```
int32 UMovieSceneSequenceExtensions::GetPlaybackStart(UMovieSceneSequence * Sequence)
```

AST · строки 298–316

```
300 Если (!Sequence)
302   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPlaybackStart on a null sequence"), ELogVerbosity::Error)
303   Возвращает -1
306 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
307 Если (MovieScene)
309   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
310   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()), GetTickResolution(Sequence), DisplayRate).FloorToFrame().Value
312 Иначе
314   Возвращает -1
```

<a id="sym-515925"></a>

## UMovieSceneSequenceExtensions::GetPlaybackStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 318 · function

```
float UMovieSceneSequenceExtensions::GetPlaybackStartSeconds(UMovieSceneSequence * Sequence)
```

AST · строки 318–334

```
320 Если (!Sequence)
322   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPlaybackStartSeconds on a null sequence"), ELogVerbosity::Error)
323   Возвращает -1.f
326 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
327 Если (MovieScene)
329   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
330   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()), GetTickResolution(Sequence), DisplayRate))
333 Возвращает -1.f
```

<a id="sym-515926"></a>

## UMovieSceneSequenceExtensions::GetPlaybackEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 336 · function

```
int32 UMovieSceneSequenceExtensions::GetPlaybackEnd(UMovieSceneSequence * Sequence)
```

AST · строки 336–354

```
338 Если (!Sequence)
340   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPlaybackEnd on a null sequence"), ELogVerbosity::Error)
341   Возвращает -1
344 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
345 Если (MovieScene)
347   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
348   Возвращает ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(MovieScene->GetPlaybackRange()), GetTickResolution(Sequence), DisplayRate).FloorToFrame().Value
350 Иначе
352   Возвращает -1
```

<a id="sym-515927"></a>

## UMovieSceneSequenceExtensions::GetPlaybackEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 356 · function

```
float UMovieSceneSequenceExtensions::GetPlaybackEndSeconds(UMovieSceneSequence * Sequence)
```

AST · строки 356–372

```
358 Если (!Sequence)
360   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPlaybackEndSeconds on a null sequence"), ELogVerbosity::Error)
361   Возвращает -1.f
364 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
365 Если (MovieScene)
367   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
368   Возвращает DisplayRate.AsSeconds(ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(MovieScene->GetPlaybackRange()), GetTickResolution(Sequence), DisplayRate))
371 Возвращает -1.f
```

<a id="sym-515928"></a>

## UMovieSceneSequenceExtensions::SetPlaybackStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 374 · function

```
void UMovieSceneSequenceExtensions::SetPlaybackStart(UMovieSceneSequence * Sequence,int32 StartFrame)
```

AST · строки 374–392

```
376 Если (!Sequence)
378   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPlaybackStart on a null sequence"), ELogVerbosity::Error)
379   Завершает вызов без значения
382 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
383 Если (MovieScene)
385   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
387   Объявляет — TRange<FFrameNumber> NewRange = MovieScene->GetPlaybackRange();
388   Вызывает NewRange.SetLowerBoundValue(ConvertFrameTime(StartFrame, DisplayRate, GetTickResolution(Sequence)).FrameNumber)
390   Вызывает MovieScene->SetPlaybackRange(NewRange)
```

<a id="sym-515929"></a>

## UMovieSceneSequenceExtensions::SetPlaybackStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 394 · function

```
void UMovieSceneSequenceExtensions::SetPlaybackStartSeconds(UMovieSceneSequence * Sequence,float StartTime)
```

AST · строки 394–410

```
396 Если (!Sequence)
398   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPlaybackStartSeconds on a null sequence"), ELogVerbosity::Error)
399   Завершает вызов без значения
402 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
403 Если (MovieScene)
405   Объявляет — TRange<FFrameNumber> NewRange = MovieScene->GetPlaybackRange();
406   Вызывает NewRange.SetLowerBoundValue((StartTime * GetTickResolution(Sequence)).RoundToFrame())
408   Вызывает MovieScene->SetPlaybackRange(NewRange)
```

<a id="sym-515930"></a>

## UMovieSceneSequenceExtensions::SetPlaybackEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 412 · function

```
void UMovieSceneSequenceExtensions::SetPlaybackEnd(UMovieSceneSequence * Sequence,int32 EndFrame)
```

AST · строки 412–430

```
414 Если (!Sequence)
416   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPlaybackEnd on a null sequence"), ELogVerbosity::Error)
417   Завершает вызов без значения
420 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
421 Если (MovieScene)
423   Объявляет — FFrameRate DisplayRate = GetDisplayRate(Sequence);
425   Объявляет — TRange<FFrameNumber> NewRange = MovieScene->GetPlaybackRange();
426   Вызывает NewRange.SetUpperBoundValue(ConvertFrameTime(EndFrame, DisplayRate, GetTickResolution(Sequence)).FrameNumber)
428   Вызывает MovieScene->SetPlaybackRange(NewRange)
```

<a id="sym-515931"></a>

## UMovieSceneSequenceExtensions::SetPlaybackEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 432 · function

```
void UMovieSceneSequenceExtensions::SetPlaybackEndSeconds(UMovieSceneSequence * Sequence,float EndTime)
```

AST · строки 432–448

```
434 Если (!Sequence)
436   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPlaybackEndSeconds on a null sequence"), ELogVerbosity::Error)
437   Завершает вызов без значения
440 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
441 Если (MovieScene)
443   Объявляет — TRange<FFrameNumber> NewRange = MovieScene->GetPlaybackRange();
444   Вызывает NewRange.SetUpperBoundValue((EndTime * GetTickResolution(Sequence)).RoundToFrame())
446   Вызывает MovieScene->SetPlaybackRange(NewRange)
```

<a id="sym-515932"></a>

## UMovieSceneSequenceExtensions::SetViewRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 450 · function

```
void UMovieSceneSequenceExtensions::SetViewRangeStart(UMovieSceneSequence * Sequence,double StartTimeInSeconds)
```

AST · строки 450–465

```
452 Если (!Sequence)
454   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetViewRangeStart on a null sequence"), ELogVerbosity::Error)
455   Завершает вызов без значения
458 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
459 Если (MovieScene)
461   Ветка препроцессора — #if WITH_EDITORONLY_DATA
462     Вызывает MovieScene->SetViewRange(StartTimeInSeconds, MovieScene->GetEditorData().ViewEnd)
```

<a id="sym-515933"></a>

## UMovieSceneSequenceExtensions::GetViewRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 467 · function

```
double UMovieSceneSequenceExtensions::GetViewRangeStart(UMovieSceneSequence * Sequence)
```

AST · строки 467–483

```
469 Если (!Sequence)
471   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetViewRangeStart on a null sequence"), ELogVerbosity::Error)
472   Возвращает 0
475 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
476 Если (MovieScene)
478   Ветка препроцессора — #if WITH_EDITORONLY_DATA
479     Возвращает MovieScene->GetEditorData().ViewStart
482 Возвращает 0
```

<a id="sym-515934"></a>

## UMovieSceneSequenceExtensions::SetViewRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 485 · function

```
void UMovieSceneSequenceExtensions::SetViewRangeEnd(UMovieSceneSequence * Sequence,double EndTimeInSeconds)
```

AST · строки 485–500

```
487 Если (!Sequence)
489   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetViewRangeEnd on a null sequence"), ELogVerbosity::Error)
490   Завершает вызов без значения
493 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
494 Если (MovieScene)
496   Ветка препроцессора — #if WITH_EDITORONLY_DATA
497     Вызывает MovieScene->SetViewRange(MovieScene->GetEditorData().ViewStart, EndTimeInSeconds)
```

<a id="sym-515935"></a>

## UMovieSceneSequenceExtensions::GetViewRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 502 · function

```
double UMovieSceneSequenceExtensions::GetViewRangeEnd(UMovieSceneSequence * Sequence)
```

AST · строки 502–518

```
504 Если (!Sequence)
506   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetViewRangeEnd on a null sequence"), ELogVerbosity::Error)
507   Возвращает 0
510 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
511 Если (MovieScene)
513   Ветка препроцессора — #if WITH_EDITORONLY_DATA
514     Возвращает MovieScene->GetEditorData().ViewEnd
517 Возвращает 0
```

<a id="sym-515936"></a>

## UMovieSceneSequenceExtensions::SetWorkRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 520 · function

```
void UMovieSceneSequenceExtensions::SetWorkRangeStart(UMovieSceneSequence * Sequence,double StartTimeInSeconds)
```

AST · строки 520–535

```
522 Если (!Sequence)
524   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetWorkRangeStart on a null sequence"), ELogVerbosity::Error)
525   Завершает вызов без значения
528 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
529 Если (MovieScene)
531   Ветка препроцессора — #if WITH_EDITORONLY_DATA
532     Вызывает MovieScene->SetWorkingRange(StartTimeInSeconds, MovieScene->GetEditorData().WorkEnd)
```

<a id="sym-515937"></a>

## UMovieSceneSequenceExtensions::GetWorkRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 537 · function

```
double UMovieSceneSequenceExtensions::GetWorkRangeStart(UMovieSceneSequence * Sequence)
```

AST · строки 537–553

```
539 Если (!Sequence)
541   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetWorkRangeStart on a null sequence"), ELogVerbosity::Error)
542   Возвращает 0
545 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
546 Если (MovieScene)
548   Ветка препроцессора — #if WITH_EDITORONLY_DATA
549     Возвращает MovieScene->GetEditorData().WorkStart
552 Возвращает 0
```

<a id="sym-515938"></a>

## UMovieSceneSequenceExtensions::SetWorkRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 555 · function

```
void UMovieSceneSequenceExtensions::SetWorkRangeEnd(UMovieSceneSequence * Sequence,double EndTimeInSeconds)
```

AST · строки 555–570

```
557 Если (!Sequence)
559   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetWorkRangeEnd on a null sequence"), ELogVerbosity::Error)
560   Завершает вызов без значения
563 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
564 Если (MovieScene)
566   Ветка препроцессора — #if WITH_EDITORONLY_DATA
567     Вызывает MovieScene->SetWorkingRange(MovieScene->GetEditorData().WorkStart, EndTimeInSeconds)
```

<a id="sym-515939"></a>

## UMovieSceneSequenceExtensions::GetWorkRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 572 · function

```
double UMovieSceneSequenceExtensions::GetWorkRangeEnd(UMovieSceneSequence * Sequence)
```

AST · строки 572–588

```
574 Если (!Sequence)
576   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetWorkRangeEnd on a null sequence"), ELogVerbosity::Error)
577   Возвращает 0
580 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
581 Если (MovieScene)
583   Ветка препроцессора — #if WITH_EDITORONLY_DATA
584     Возвращает MovieScene->GetEditorData().WorkEnd
587 Возвращает 0
```

<a id="sym-515940"></a>

## UMovieSceneSequenceExtensions::SetEvaluationType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 590 · function

```
void UMovieSceneSequenceExtensions::SetEvaluationType(UMovieSceneSequence * Sequence,EMovieSceneEvaluationType InEvaluationType)
```

AST · строки 590–603

```
592 Если (!Sequence)
594   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetEvaluationType on a null sequence"), ELogVerbosity::Error)
595   Завершает вызов без значения
598 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
599 Если (MovieScene)
601   Вызывает MovieScene->SetEvaluationType(InEvaluationType)
```

<a id="sym-515941"></a>

## UMovieSceneSequenceExtensions::GetEvaluationType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 605 · function

```
EMovieSceneEvaluationType UMovieSceneSequenceExtensions::GetEvaluationType(UMovieSceneSequence * Sequence)
```

AST · строки 605–620

```
607 Если (!Sequence)
609   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetEvaluationType on a null sequence"), ELogVerbosity::Error)
610   Возвращает EMovieSceneEvaluationType::WithSubFrames
613 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
614 Если (MovieScene)
616   Возвращает MovieScene->GetEvaluationType()
619 Возвращает EMovieSceneEvaluationType::WithSubFrames
```

<a id="sym-515942"></a>

## UMovieSceneSequenceExtensions::SetClockSource

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 622 · function

```
void UMovieSceneSequenceExtensions::SetClockSource(UMovieSceneSequence * Sequence,EUpdateClockSource InClockSource)
```

AST · строки 622–635

```
624 Если (!Sequence)
626   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetClockSource on a null sequence"), ELogVerbosity::Error)
627   Завершает вызов без значения
630 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
631 Если (MovieScene)
633   Вызывает MovieScene->SetClockSource(InClockSource)
```

<a id="sym-515943"></a>

## UMovieSceneSequenceExtensions::GetClockSource

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 637 · function

```
EUpdateClockSource UMovieSceneSequenceExtensions::GetClockSource(UMovieSceneSequence * Sequence)
```

AST · строки 637–652

```
639 Если (!Sequence)
641   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetClockSource on a null sequence"), ELogVerbosity::Error)
642   Возвращает EUpdateClockSource::Tick
645 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
646 Если (MovieScene)
648   Возвращает MovieScene->GetClockSource()
651 Возвращает EUpdateClockSource::Tick
```

<a id="sym-515944"></a>

## UMovieSceneSequenceExtensions::GetCustomClock

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 654 · function

```
UMovieSceneClock * UMovieSceneSequenceExtensions::GetCustomClock(UMovieSceneSequence * InSequence)
```

AST · строки 654–669

```
656 Если (!InSequence)
658   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetCustomClock on a null sequence"), ELogVerbosity::Error)
659   Возвращает nullptr
662 Объявляет — UMovieScene* MovieScene = GetMovieScene(InSequence);
663 Если (MovieScene)
665   Возвращает MovieScene->GetCustomClock()
668 Возвращает nullptr
```

<a id="sym-515945"></a>

## UMovieSceneSequenceExtensions::FindBindingByName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 671 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::FindBindingByName(UMovieSceneSequence * Sequence,FString Name)
```

AST · строки 671–701

```
673 Если (!Sequence)
675   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindBindingByName on a null sequence"), ELogVerbosity::Error)
676   Возвращает FMovieSceneBindingProxy()
679 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
680 Если (MovieScene)
682   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
684     Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
685     Если (Possessable.GetName() == Name)
687       Возвращает FMovieSceneBindingProxy(Possessable.GetGuid(), Sequence)
691   Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
693     Объявляет — const FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(Index);
694     Если (Spawnable.GetName() == Name)
696       Возвращает FMovieSceneBindingProxy(Spawnable.GetGuid(), Sequence)
700 Возвращает FMovieSceneBindingProxy()
```

<a id="sym-515946"></a>

## UMovieSceneSequenceExtensions::FindBindingById

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 703 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::FindBindingById(UMovieSceneSequence * Sequence,FGuid BindingId)
```

AST · строки 703–721

```
705 Если (!Sequence)
707   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindBindingById on a null sequence"), ELogVerbosity::Error)
708   Возвращает FMovieSceneBindingProxy()
711 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
712 Если (MovieScene)
714   Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingId);
715   Если (Binding)
717     Возвращает FMovieSceneBindingProxy(Binding->GetObjectGuid(), Sequence)
720 Возвращает FMovieSceneBindingProxy()
```

<a id="sym-515947"></a>

## UMovieSceneSequenceExtensions::GetBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 723 · function

```
TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetBindings(UMovieSceneSequence * Sequence)
```

AST · строки 723–743

```
725 Если (!Sequence)
727   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetBindings on a null sequence"), ELogVerbosity::Error)
728   Возвращает TArray<FMovieSceneBindingProxy>()
731 Объявляет — TArray<FMovieSceneBindingProxy> AllBindings;
733 Объявляет — const UMovieScene* MovieScene = GetMovieScene(Sequence);
734 Если (MovieScene)
736   Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
738     Вызывает AllBindings.Emplace(Binding.GetObjectGuid(), Sequence)
742 Возвращает AllBindings
```

<a id="sym-515948"></a>

## UMovieSceneSequenceExtensions::GetSpawnables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 745 · function

```
TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetSpawnables(UMovieSceneSequence * Sequence)
```

AST · строки 745–778

```
747 Если (!Sequence)
749   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetSpawnables on a null sequence"), ELogVerbosity::Error)
750   Возвращает TArray<FMovieSceneBindingProxy>()
753 Объявляет — TArray<FMovieSceneBindingProxy> AllSpawnables;
755 Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
756 Если (MovieScene)
758   Объявляет — int32 Count = MovieScene->GetSpawnableCount();
759   Вызывает AllSpawnables.Reserve(Count)
760   Цикл — for (int32 i=0; i < Count; ++i)
762     Вызывает AllSpawnables.Emplace(MovieScene->GetSpawnable(i).GetGuid(), Sequence)
766 Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
768   Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
770     Если (BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableActorBinding>())
772       Вызывает AllSpawnables.Emplace(BindingReference.ID, Sequence)
777 Возвращает AllSpawnables
```

<a id="sym-515949"></a>

## UMovieSceneSequenceExtensions::GetPossessables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 780 · function

```
TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetPossessables(UMovieSceneSequence * Sequence)
```

AST · строки 780–814

```
782 Если (!Sequence)
784   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetPossessables on a null sequence"), ELogVerbosity::Error)
785   Возвращает TArray<FMovieSceneBindingProxy>()
788 Объявляет — TArray<FMovieSceneBindingProxy> AllPossessables;
790 Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
792   Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
794     Если (!BindingReference.CustomBinding)
796       Вызывает AllPossessables.Emplace(BindingReference.ID, Sequence)
800 Иначе
802   Объявляет — UMovieScene* MovieScene = GetMovieScene(Sequence);
803   Если (MovieScene)
805     Объявляет — int32 Count = MovieScene->GetPossessableCount();
806     Цикл — for (int32 i = 0; i < Count; ++i)
808       Вызывает AllPossessables.Emplace(MovieScene->GetPossessable(i).GetGuid(), Sequence)
813 Возвращает AllPossessables
```

<a id="sym-515950"></a>

## UMovieSceneSequenceExtensions::AddPossessable

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 816 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddPossessable(UMovieSceneSequence * Sequence,UObject * ObjectToPossess)
```

AST · строки 816–832

```
818 Если (!Sequence)
820   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddPossessable on a null sequence"), ELogVerbosity::Error)
821   Возвращает FMovieSceneBindingProxy()
824 Если (!ObjectToPossess)
826   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddPossessable on a null object"), ELogVerbosity::Error)
827   Возвращает FMovieSceneBindingProxy()
830 Объявляет — FGuid NewGuid = Sequence->CreatePossessable(ObjectToPossess);
831 Возвращает FMovieSceneBindingProxy(NewGuid, Sequence)
```

<a id="sym-515951"></a>

## UMovieSceneSequenceExtensions::AddSpawnableFromInstance

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 834 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddSpawnableFromInstance(UMovieSceneSequence * Sequence,UObject * ObjectToSpawn)
```

AST · строки 834–850

```
836 Если (!Sequence)
838   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddSpawnableFromInstance on a null sequence"), ELogVerbosity::Error)
839   Возвращает FMovieSceneBindingProxy()
842 Если (!ObjectToSpawn)
844   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddSpawnableFromInstance on a null object"), ELogVerbosity::Error)
845   Возвращает FMovieSceneBindingProxy()
848 Объявляет — FGuid NewGuid = Sequence->AllowsSpawnableObjects() ? Sequence->CreateSpawnable(ObjectToSpawn) : FGuid();
849 Возвращает FMovieSceneBindingProxy(NewGuid, Sequence)
```

<a id="sym-515952"></a>

## UMovieSceneSequenceExtensions::AddSpawnableFromClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 852 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddSpawnableFromClass(UMovieSceneSequence * Sequence,UClass * ClassToSpawn)
```

AST · строки 852–868

```
854 Если (!Sequence)
856   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddSpawnableFromClass on a null sequence"), ELogVerbosity::Error)
857   Возвращает FMovieSceneBindingProxy()
860 Если (!ClassToSpawn)
862   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddSpawnableFromClass on a null class"), ELogVerbosity::Error)
863   Возвращает FMovieSceneBindingProxy()
866 Объявляет — FGuid NewGuid = Sequence->AllowsSpawnableObjects() ? Sequence->CreateSpawnable(ClassToSpawn) : FGuid();
867 Возвращает FMovieSceneBindingProxy(NewGuid, Sequence)
```

<a id="sym-515953"></a>

## UMovieSceneSequenceExtensions::LocateBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 870 · function

```
TArray<UObject * > UMovieSceneSequenceExtensions::LocateBoundObjects(UMovieSceneSequence * Sequence,const FMovieSceneBindingProxy & InBinding,UObject * Context)
```

AST · строки 870–899

```
872 Если (!Sequence)
874   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call LocateBoundObjects on a null sequence"), ELogVerbosity::Error)
875   Возвращает TArray<UObject*>()
878 Объявляет — using namespace UE::MovieScene;
880 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
881 Записывает в CreateParams.PlaybackContext значение Context
882 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*Sequence, CreateParams);
884 Объявляет — FMovieSceneEvaluationState State;
885 Вызывает TransientPlaybackState->AddCapabilityRaw(&State)
886 Вызывает State.AssignSequence(MovieSceneSequenceID::Root, *Sequence, TransientPlaybackState)
888 Объявляет — TArrayView<TWeakObjectPtr<>> Objects = State.FindBoundObjects(InBinding.BindingID, MovieSceneSequenceID::Root, TransientPlaybackState);
890 Объявляет — TArray<UObject*> Result;
891 Перебор — for (TWeakObjectPtr<> WeakObject : Objects)
893   Если (WeakObject.IsValid())
895     Вызывает Result.Add(WeakObject.Get())
898 Возвращает Result
```

<a id="sym-515954"></a>

## UMovieSceneSequenceExtensions::GetBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 901 · function

```
FMovieSceneObjectBindingID UMovieSceneSequenceExtensions::GetBindingID(UMovieSceneSequence * Sequence,const FMovieSceneBindingProxy & InBinding)
```

Возвращает результат UE::MovieScene::FRelativeObjectBindingID с аргументами InBinding.BindingID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает UE::MovieScene::FRelativeObjectBindingID(InBinding.BindingID)
```

<a id="sym-515955"></a>

## UMovieSceneSequenceExtensions::GetPortableBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 906 · function

```
FMovieSceneObjectBindingID UMovieSceneSequenceExtensions::GetPortableBindingID(UMovieSceneSequence * RootSequence,UMovieSceneSequence * DestinationSequence,const FMovieSceneBindingProxy & InBinding)
```

AST · строки 906–983

```
908 Если (!RootSequence || !DestinationSequence || !InBinding.Sequence)
910   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid sequence specified."), ELogVerbosity::Error)
911   Возвращает FMovieSceneObjectBindingID()
915 Если (RootSequence == DestinationSequence && RootSequence == InBinding.Sequence)
917   Возвращает UE::MovieScene::FRelativeObjectBindingID(InBinding.BindingID)
923 Объявляет — TOptional<FMovieSceneSequenceID> DestinationSequenceID;
924 Объявляет — TOptional<FMovieSceneSequenceID> TargetSequenceID;
926 Если (RootSequence == DestinationSequence)
928   Записывает в DestinationSequenceID значение MovieSceneSequenceID::Root
930 Если (RootSequence == InBinding.Sequence)
932   Записывает в TargetSequenceID значение MovieSceneSequenceID::Root
936 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
937 Объявляет — const FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence);
938 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID);
941 Если (!Hierarchy)
943   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Root Sequence ('%s') does not have any sub-sequences."), *RootSequence->GetPathName()), ELogVerbosity::Error)
944   Возвращает FMovieSceneObjectBindingID()
950 Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
952   Если (UMovieSceneSequence* SubSequence = Pair.Value.GetSequence())
954     Если (!TargetSequenceID.IsSet() && SubSequence == InBinding.Sequence)
956       Записывает в TargetSequenceID значение Pair.Key
958     Если (!DestinationSequenceID.IsSet() && SubSequence == DestinationSequence)
960       Записывает в DestinationSequenceID значение Pair.Key
963     Если (DestinationSequenceID.IsSet() && TargetSequenceID.IsSet())
965       Выходит из ближайшего цикла или switch — break;
970 Если (!DestinationSequenceID.IsSet())
972   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to locate DestinationSequence ('%s') within Root Sequence hierarchy ('%s')."), *DestinationSequence->GetPathName(), *RootSequence->GetPathName()), ELogVerbosity::Error)
973   Возвращает FMovieSceneObjectBindingID()
976 Если (!TargetSequenceID.IsSet())
978   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to locate Sequence for InBinding ('%s') within Root Sequence hierarchy ('%s')."), *InBinding.Sequence->GetPathName(), *RootSequence->GetPathName()), ELogVerbosity::Error)
979   Возвращает FMovieSceneObjectBindingID()
982 Возвращает UE::MovieScene::FRelativeObjectBindingID(DestinationSequenceID.GetValue(), TargetSequenceID.GetValue(), InBinding.BindingID, Hierarchy)
```

<a id="sym-515956"></a>

## UMovieSceneSequenceExtensions::ResolveBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 985 · function

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::ResolveBindingID(UMovieSceneSequence * RootSequence,FMovieSceneObjectBindingID InObjectBindingID)
```

AST · строки 985–1007

```
987 Если (!RootSequence)
989   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call ResolveBindingID on a null sequence"), ELogVerbosity::Error)
990   Возвращает FMovieSceneBindingProxy()
993 Объявляет — UMovieSceneSequence* Sequence = RootSequence;
995 Объявляет — FMovieSceneCompiledDataID DataID = UMovieSceneCompiledDataManager::GetPrecompiledData()->Compile(RootSequence);
997 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = UMovieSceneCompiledDataManager::GetPrecompiledData()->FindHierarchy(DataID);
998 Если (Hierarchy)
1000   Если (UMovieSceneSequence* SubSequence = Hierarchy->FindSubSequence(InObjectBindingID.ResolveSequenceID(MovieSceneSequenceID::Root, Hierarchy)))
1002     Записывает в Sequence значение SubSequence
1006 Возвращает FMovieSceneBindingProxy(InObjectBindingID.GetGuid(), Sequence)
```

<a id="sym-515957"></a>

## UMovieSceneSequenceExtensions::GetRootFoldersInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1009 · function

```
TArray<UMovieSceneFolder * > UMovieSceneSequenceExtensions::GetRootFoldersInSequence(UMovieSceneSequence * Sequence)
```

AST · строки 1009–1028

```
1011 Если (!Sequence)
1013   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetRootFoldersInSequence on a null sequence"), ELogVerbosity::Error)
1014   Возвращает TArray<UMovieSceneFolder*>()
1017 Объявляет — TArray<UMovieSceneFolder*> Result;
1019 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1020   Объявляет — UMovieScene* Scene = Sequence->GetMovieScene();
1021   Если (Scene)
1023     Записывает в Result значение Scene->GetRootFolders()
1027 Возвращает Result
```

<a id="sym-515958"></a>

## UMovieSceneSequenceExtensions::AddRootFolderToSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1030 · function

```
UMovieSceneFolder * UMovieSceneSequenceExtensions::AddRootFolderToSequence(UMovieSceneSequence * Sequence,FString NewFolderName)
```

AST · строки 1030–1053

```
1032 Если (!Sequence)
1034   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddRootFolderToSequence on a null sequence"), ELogVerbosity::Error)
1035   Возвращает nullptr
1038 Объявляет — UMovieSceneFolder* NewFolder = nullptr;
1040 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1042   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1043   Если (MovieScene)
1045     Вызывает MovieScene->Modify()
1046     Записывает в NewFolder значение NewObject<UMovieSceneFolder>(MovieScene, NAME_None, RF_Transactional)
1047     Вызывает NewFolder->SetFolderName(FName(*NewFolderName))
1048     Вызывает MovieScene->AddRootFolder(NewFolder)
1052 Возвращает NewFolder
```

<a id="sym-515959"></a>

## UMovieSceneSequenceExtensions::RemoveRootFolderFromSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1055 · function

```
void UMovieSceneSequenceExtensions::RemoveRootFolderFromSequence(UMovieSceneSequence * Sequence,UMovieSceneFolder * Folder)
```

AST · строки 1055–1083

```
1057 Если (!Sequence || !Folder)
1059   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveRootFolderFromSequence on a null sequence or folder"), ELogVerbosity::Error)
1060   Завершает вызов без значения
1063 Объявляет — UMovieScene* FolderMovieScene = Folder->GetTypedOuter<UMovieScene>();
1064 Если (FolderMovieScene != Sequence->GetMovieScene())
1066   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The folder '%s' does not belong to sequence '%s'"), *Folder->GetFolderName().ToString(), *Sequence->GetName()), ELogVerbosity::Error)
1068   Завершает вызов без значения
1071 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1072   Если (FolderMovieScene)
1074     Вызывает FolderMovieScene->Modify()
1075     Объявляет — const int32 NumFoldersRemoved = FolderMovieScene->RemoveRootFolder(Folder);
1076     Если (NumFoldersRemoved == 0)
1078       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The specified folder '%s' is not a root folder"), *Folder->GetFolderName().ToString()), ELogVerbosity::Error)
```

<a id="sym-515960"></a>

## UMovieSceneSequenceExtensions::GetMarkedFramesFromSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1085 · function

```
TArray<FMovieSceneMarkedFrame> UMovieSceneSequenceExtensions::GetMarkedFramesFromSequence(UMovieSceneSequence * Sequence,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 1085–1112

```
1087 Если (!Sequence)
1089   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetMarkedFrames on a null sequence"), ELogVerbosity::Error)
1090   Возвращает TArray<FMovieSceneMarkedFrame>()
1093 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1094 Если (MovieScene)
1096   Объявляет — TArray<FMovieSceneMarkedFrame> MarkedFrames = MovieScene->GetMarkedFrames();
1097   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
1099     Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
1100     Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
1102     Перебор — for (FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
1104       Записывает в MarkedFrame.FrameNumber значение FFrameRate::TransformTime(MarkedFrame.FrameNumber, TickResolution, DisplayRate).RoundToFrame()
1108   Возвращает MarkedFrames
1111 Возвращает TArray<FMovieSceneMarkedFrame>()
```

<a id="sym-515961"></a>

## UMovieSceneSequenceExtensions::AddMarkedFrameToSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1114 · function

```
int32 UMovieSceneSequenceExtensions::AddMarkedFrameToSequence(UMovieSceneSequence * Sequence,const FMovieSceneMarkedFrame & InMarkedFrame,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 1114–1136

```
1116 Если (!Sequence)
1118   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddMarkedFrame on a null sequence"), ELogVerbosity::Error)
1119   Возвращает INDEX_NONE
1122 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1123 Если (MovieScene)
1125   Вызывает MovieScene->Modify()
1127   Объявляет — FMovieSceneMarkedFrame MarkedFrame(InMarkedFrame);
1128   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
1130     Записывает в MarkedFrame.FrameNumber значение FFrameRate::TransformTime(MarkedFrame.FrameNumber, MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).RoundToFrame()
1133   Возвращает MovieScene->AddMarkedFrame(MarkedFrame)
1135 Возвращает INDEX_NONE
```

<a id="sym-515962"></a>

## UMovieSceneSequenceExtensions::SetMarkedFrameInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1139 · function

```
void UMovieSceneSequenceExtensions::SetMarkedFrameInSequence(UMovieSceneSequence * Sequence,int32 InMarkIndex,FFrameNumber InFrameNumber,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 1139–1157

```
1141 Если (!Sequence)
1143   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMarkedFrame on a null sequence"), ELogVerbosity::Error)
1144   Завершает вызов без значения
1147 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1148 Если (MovieScene)
1150   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
1152     Записывает в InFrameNumber значение FFrameRate::TransformTime(InFrameNumber, MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).RoundToFrame()
1155   Возвращает MovieScene->SetMarkedFrame(InMarkIndex, InFrameNumber)
```

<a id="sym-515963"></a>

## UMovieSceneSequenceExtensions::DeleteMarkedFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1160 · function

```
void UMovieSceneSequenceExtensions::DeleteMarkedFrame(UMovieSceneSequence * Sequence,int32 DeleteIndex)
```

AST · строки 1160–1175

```
1162 Если (!Sequence)
1164   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call DeleteMarkedFrame on a null sequence"), ELogVerbosity::Error)
1165   Завершает вызов без значения
1168 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1169 Если (MovieScene)
1171   Вызывает MovieScene->Modify()
1173   Вызывает MovieScene->DeleteMarkedFrame(DeleteIndex)
```

<a id="sym-515964"></a>

## UMovieSceneSequenceExtensions::DeleteMarkedFrames

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1177 · function

```
void UMovieSceneSequenceExtensions::DeleteMarkedFrames(UMovieSceneSequence * Sequence)
```

AST · строки 1177–1192

```
1179 Если (!Sequence)
1181   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call DeleteMarkedFrames on a null sequence"), ELogVerbosity::Error)
1182   Завершает вызов без значения
1185 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1186 Если (MovieScene)
1188   Вызывает MovieScene->Modify()
1190   Вызывает MovieScene->DeleteMarkedFrames()
```

<a id="sym-515965"></a>

## UMovieSceneSequenceExtensions::SortMarkedFrames

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1194 · function

```
void UMovieSceneSequenceExtensions::SortMarkedFrames(UMovieSceneSequence * Sequence)
```

AST · строки 1194–1207

```
1196 Если (!Sequence)
1198   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SortMarkedFrames on a null sequence"), ELogVerbosity::Error)
1199   Завершает вызов без значения
1202 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1203 Если (MovieScene)
1205   Возвращает MovieScene->SortMarkedFrames()
```

<a id="sym-515966"></a>

## UMovieSceneSequenceExtensions::FindMarkedFrameByLabel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1209 · function

```
int32 UMovieSceneSequenceExtensions::FindMarkedFrameByLabel(UMovieSceneSequence * Sequence,const FString & InLabel)
```

AST · строки 1209–1223

```
1211 Если (!Sequence)
1213   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindMarkedFrameByLabel on a null sequence"), ELogVerbosity::Error)
1214   Возвращает INDEX_NONE
1217 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1218 Если (MovieScene)
1220   Возвращает MovieScene->FindMarkedFrameByLabel(InLabel)
1222 Возвращает INDEX_NONE
```

<a id="sym-515967"></a>

## UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumberInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1225 · function

```
int32 UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumberInSequence(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 1225–1244

```
1227 Если (!Sequence)
1229   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindMarkedFrameByFrameNumber on a null sequence"), ELogVerbosity::Error)
1230   Возвращает INDEX_NONE
1233 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1234 Если (MovieScene)
1236   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
1238     Записывает в InFrameNumber значение FFrameRate::TransformTime(InFrameNumber, MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).RoundToFrame()
1241   Возвращает MovieScene->FindMarkedFrameByFrameNumber(InFrameNumber)
1243 Возвращает INDEX_NONE
```

<a id="sym-515968"></a>

## UMovieSceneSequenceExtensions::FindNextMarkedFrameInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1246 · function

```
int32 UMovieSceneSequenceExtensions::FindNextMarkedFrameInSequence(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber,bool bForward,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 1246–1265

```
1248 Если (!Sequence)
1250   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindNextMarkedFrame on a null sequence"), ELogVerbosity::Error)
1251   Возвращает INDEX_NONE
1254 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1255 Если (MovieScene)
1257   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
1259     Записывает в InFrameNumber значение FFrameRate::TransformTime(InFrameNumber, MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).RoundToFrame()
1262   Возвращает MovieScene->FindNextMarkedFrame(InFrameNumber, bForward)
1264 Возвращает INDEX_NONE
```

<a id="sym-515969"></a>

## UMovieSceneSequenceExtensions::SetReadOnly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1267 · function

```
void UMovieSceneSequenceExtensions::SetReadOnly(UMovieSceneSequence * Sequence,bool bInReadOnly)
```

AST · строки 1267–1282

```
1269 Если (!Sequence)
1271   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetReadOnly on a null sequence"), ELogVerbosity::Error)
1272   Завершает вызов без значения
1275 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1276   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1277   Если (MovieScene)
1279     Вызывает MovieScene->SetReadOnly(bInReadOnly)
```

<a id="sym-515970"></a>

## UMovieSceneSequenceExtensions::IsReadOnly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1284 · function

```
bool UMovieSceneSequenceExtensions::IsReadOnly(UMovieSceneSequence * Sequence)
```

AST · строки 1284–1302

```
1286 Если (!Sequence)
1288   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call IsReadOnly on a null sequence"), ELogVerbosity::Error)
1289   Возвращает false
1292 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1293   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1294   Если (MovieScene)
1297     Возвращает MovieScene->IsReadOnly()
1301 Возвращает false
```

<a id="sym-515971"></a>

## UMovieSceneSequenceExtensions::SetPlaybackRangeLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1304 · function

```
void UMovieSceneSequenceExtensions::SetPlaybackRangeLocked(UMovieSceneSequence * Sequence,bool bInLocked)
```

AST · строки 1304–1319

```
1306 Если (!Sequence)
1308   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetPlaybackRangeLocked on a null sequence"), ELogVerbosity::Error)
1309   Завершает вызов без значения
1312 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1313   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1314   Если (MovieScene)
1316     Вызывает MovieScene->SetPlaybackRangeLocked(bInLocked)
```

<a id="sym-515972"></a>

## UMovieSceneSequenceExtensions::IsPlaybackRangeLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1321 · function

```
bool UMovieSceneSequenceExtensions::IsPlaybackRangeLocked(UMovieSceneSequence * Sequence)
```

AST · строки 1321–1339

```
1323 Если (!Sequence)
1325   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call IsPlaybackRangeLocked on a null sequence"), ELogVerbosity::Error)
1326   Возвращает false
1329 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1330   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1331   Если (MovieScene)
1334     Возвращает MovieScene->IsPlaybackRangeLocked()
1338 Возвращает false
```

<a id="sym-515973"></a>

## UMovieSceneSequenceExtensions::SetMarkedFramesLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1341 · function

```
void UMovieSceneSequenceExtensions::SetMarkedFramesLocked(UMovieSceneSequence * Sequence,bool bInLocked)
```

AST · строки 1341–1356

```
1343 Если (!Sequence)
1345   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetMarkedFramesLocked on a null sequence"), ELogVerbosity::Error)
1346   Завершает вызов без значения
1349 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1350   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1351   Если (MovieScene)
1353     Вызывает MovieScene->SetMarkedFramesLocked(bInLocked)
```

<a id="sym-515974"></a>

## UMovieSceneSequenceExtensions::AreMarkedFramesLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneSequenceExtensions.cpp, строка 1358 · function

```
bool UMovieSceneSequenceExtensions::AreMarkedFramesLocked(UMovieSceneSequence * Sequence)
```

AST · строки 1358–1376

```
1360 Если (!Sequence)
1362   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AreMarkedFramesLocked on a null sequence"), ELogVerbosity::Error)
1363   Возвращает false
1366 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1367   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1368   Если (MovieScene)
1371     Возвращает MovieScene->AreMarkedFramesLocked()
1375 Возвращает false
```

<a id="sym-515975"></a>

## UMovieSceneTimeWarpExtensions::Conv_TimeWarpVariantToPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 10 · function

```
double UMovieSceneTimeWarpExtensions::Conv_TimeWarpVariantToPlayRate(const FMovieSceneTimeWarpVariant & TimeWarp)
```

AST · строки 10–19

```
12 Если (TimeWarp.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
14   Возвращает TimeWarp.AsFixedPlayRate()
17 Вызывает FFrame::KismetExecutionMessage(TEXT("The specified TimeWarp is not a fixed play rate"), ELogVerbosity::Error)
18 Возвращает 1.f
```

<a id="sym-515976"></a>

## UMovieSceneTimeWarpExtensions::Conv_PlayRateToTimeWarpVariant

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 21 · function

```
FMovieSceneTimeWarpVariant UMovieSceneTimeWarpExtensions::Conv_PlayRateToTimeWarpVariant(double ConstantPlayRate)
```

Возвращает результат FMovieSceneTimeWarpVariant с аргументами ConstantPlayRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FMovieSceneTimeWarpVariant(ConstantPlayRate)
```

<a id="sym-515977"></a>

## UMovieSceneTimeWarpExtensions::ToFixedPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 26 · function

```
double UMovieSceneTimeWarpExtensions::ToFixedPlayRate(const FMovieSceneTimeWarpVariant & TimeWarp)
```

Возвращает результат Conv_TimeWarpVariantToPlayRate с аргументами TimeWarp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Conv_TimeWarpVariantToPlayRate(TimeWarp)
```

<a id="sym-515978"></a>

## UMovieSceneTimeWarpExtensions::SetFixedPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 31 · function

```
void UMovieSceneTimeWarpExtensions::SetFixedPlayRate(FMovieSceneTimeWarpVariant & TimeWarp,double FixedPlayRate)
```

Передаёт управление TimeWarp.Set с аргументами FixedPlayRate. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает TimeWarp.Set(FixedPlayRate)
```

<a id="sym-515979"></a>

## UMovieSceneTimeWarpExtensions::BreakTimeWarp

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 36 · function

```
void UMovieSceneTimeWarpExtensions::BreakTimeWarp(const FMovieSceneTimeWarpVariant & TimeWarp,double & FixedPlayRate)
```

AST · строки 36–42

```
38 Если (TimeWarp.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
40   Записывает в FixedPlayRate значение TimeWarp.AsFixedPlayRate()
```

<a id="sym-515980"></a>

## UMovieSceneTimeWarpExtensions::MakeTimeWarp

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTimeWarpExtensions.cpp, строка 44 · function

```
FMovieSceneTimeWarpVariant UMovieSceneTimeWarpExtensions::MakeTimeWarp(double FixedPlayRate)
```

Возвращает результат FMovieSceneTimeWarpVariant с аргументами FixedPlayRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FMovieSceneTimeWarpVariant(FixedPlayRate)
```

<a id="sym-515981"></a>

## UMovieSceneTrackExtensions::SetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 8 · function

```
void UMovieSceneTrackExtensions::SetDisplayName(UMovieSceneTrack * Track,const FText & InName)
```

AST · строки 8–22

```
10 Если (!Track)
12   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetDisplayName on a null track"), ELogVerbosity::Error)
13   Завершает вызов без значения
16 Если (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track))
18   Ветка препроцессора — #if WITH_EDITORONLY_DATA
19     Вызывает NameableTrack->SetDisplayName(InName)
```

<a id="sym-515982"></a>

## UMovieSceneTrackExtensions::GetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 24 · function

```
FText UMovieSceneTrackExtensions::GetDisplayName(UMovieSceneTrack * Track)
```

AST · строки 24–37

```
26 Если (!Track)
28   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetDisplayName on a null track"), ELogVerbosity::Error)
29   Возвращает FText::GetEmpty()
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Возвращает Track->GetDisplayName()
34   Ветка препроцессора — #else
35     Возвращает FText::GetEmpty()
```

<a id="sym-515983"></a>

## UMovieSceneTrackExtensions::SetTrackRowDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 39 · function

```
void UMovieSceneTrackExtensions::SetTrackRowDisplayName(UMovieSceneTrack * Track,const FText & InName,int32 RowIndex)
```

AST · строки 39–53

```
41 Если (!Track)
43   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetTrackRowDisplayName on a null track"), ELogVerbosity::Error)
44   Завершает вызов без значения
47 Если (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track))
49   Ветка препроцессора — #if WITH_EDITORONLY_DATA
50     Вызывает NameableTrack->SetTrackRowDisplayName(InName, RowIndex)
```

<a id="sym-515984"></a>

## UMovieSceneTrackExtensions::GetTrackRowDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 55 · function

```
FText UMovieSceneTrackExtensions::GetTrackRowDisplayName(UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 55–68

```
57 Если (!Track)
59   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTrackRowDisplayName on a null track"), ELogVerbosity::Error)
60   Возвращает FText::GetEmpty()
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Возвращает Track->GetTrackRowDisplayName(RowIndex)
65   Ветка препроцессора — #else
66     Возвращает FText::GetEmpty()
```

<a id="sym-515985"></a>

## UMovieSceneTrackExtensions::AddSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 70 · function

```
UMovieSceneSection * UMovieSceneTrackExtensions::AddSection(UMovieSceneTrack * Track)
```

AST · строки 70–88

```
72 Если (!Track)
74   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddSection on a null track"), ELogVerbosity::Error)
75   Возвращает nullptr
78 Объявляет — UMovieSceneSection* NewSection = Track->CreateNewSection();
80 Если (NewSection)
82   Вызывает Track->Modify()
84   Вызывает Track->AddSection(*NewSection)
87 Возвращает NewSection
```

<a id="sym-515986"></a>

## UMovieSceneTrackExtensions::GetSections

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 90 · function

```
TArray<UMovieSceneSection * > UMovieSceneTrackExtensions::GetSections(UMovieSceneTrack * Track)
```

AST · строки 90–99

```
92 Если (!Track)
94   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetSections on a null track"), ELogVerbosity::Error)
95   Возвращает TArray<UMovieSceneSection*>()
98 Возвращает Track->GetAllSections()
```

<a id="sym-515987"></a>

## UMovieSceneTrackExtensions::RemoveSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 101 · function

```
void UMovieSceneTrackExtensions::RemoveSection(UMovieSceneTrack * Track,UMovieSceneSection * Section)
```

AST · строки 101–115

```
103 Если (!Track)
105   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveSection on a null track"), ELogVerbosity::Error)
106   Завершает вызов без значения
109 Если (Section)
111   Вызывает Track->Modify()
113   Вызывает Track->RemoveSection(*Section)
```

<a id="sym-515988"></a>

## UMovieSceneTrackExtensions::GetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 117 · function

```
int32 UMovieSceneTrackExtensions::GetSortingOrder(UMovieSceneTrack * Track)
```

AST · строки 117–130

```
119 Если (!Track)
121   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetSortingOrder on a null track"), ELogVerbosity::Error)
122   Возвращает -1
125 Ветка препроцессора — #if WITH_EDITORONLY_DATA
126   Возвращает Track->GetSortingOrder()
127   Ветка препроцессора — #else
128     Возвращает 0
```

<a id="sym-515989"></a>

## UMovieSceneTrackExtensions::SetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 132 · function

```
void UMovieSceneTrackExtensions::SetSortingOrder(UMovieSceneTrack * Track,int32 SortingOrder)
```

AST · строки 132–143

```
134 Если (!Track)
136   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetSortingOrder on a null track"), ELogVerbosity::Error)
137   Завершает вызов без значения
140 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Вызывает Track->SetSortingOrder(SortingOrder)
```

<a id="sym-515990"></a>

## UMovieSceneTrackExtensions::GetColorTint

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 145 · function

```
FColor UMovieSceneTrackExtensions::GetColorTint(UMovieSceneTrack * Track)
```

AST · строки 145–158

```
147 Если (!Track)
149   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetColorTint on a null track"), ELogVerbosity::Error)
150   Возвращает FColor()
153 Ветка препроцессора — #if WITH_EDITORONLY_DATA
154   Возвращает Track->GetColorTint()
155   Ветка препроцессора — #else
156     Возвращает FColor()
```

<a id="sym-515991"></a>

## UMovieSceneTrackExtensions::SetColorTint

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 160 · function

```
void UMovieSceneTrackExtensions::SetColorTint(UMovieSceneTrack * Track,const FColor & ColorTint)
```

AST · строки 160–171

```
162 Если (!Track)
164   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetColorTint on a null track"), ELogVerbosity::Error)
165   Завершает вызов без значения
168 Ветка препроцессора — #if WITH_EDITORONLY_DATA
169   Вызывает Track->SetColorTint(ColorTint)
```

<a id="sym-515992"></a>

## UMovieSceneTrackExtensions::GetSectionToKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 173 · function

```
UMovieSceneSection * UMovieSceneTrackExtensions::GetSectionToKey(UMovieSceneTrack * Track)
```

AST · строки 173–182

```
175 Если (!Track)
177   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetSectionToKey on a null track"), ELogVerbosity::Error)
178   Возвращает nullptr
181 Возвращает Track->GetSectionToKey()
```

<a id="sym-515993"></a>

## UMovieSceneTrackExtensions::SetSectionToKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneTrackExtensions.cpp, строка 184 · function

```
void UMovieSceneTrackExtensions::SetSectionToKey(UMovieSceneTrack * Track,UMovieSceneSection * Section)
```

AST · строки 184–193

```
186 Если (!Track)
188   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetSectionToKey on a null track"), ELogVerbosity::Error)
189   Завершает вызов без значения
192 Вызывает Track->SetSectionToKey(Section)
```

<a id="sym-515994"></a>

## UMovieSceneFloatVectorTrackExtensions::SetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneVectorTrackExtensions.cpp, строка 8 · function

```
void UMovieSceneFloatVectorTrackExtensions::SetNumChannelsUsed(UMovieSceneFloatVectorTrack * Track,int32 InNumChannelsUsed)
```

AST · строки 8–19

```
10 Если (!Track)
12   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetNumChannelsUsed on a null track"), ELogVerbosity::Error)
13   Завершает вызов без значения
16 Вызывает Track->Modify()
18 Вызывает Track->SetNumChannelsUsed(InNumChannelsUsed)
```

<a id="sym-515995"></a>

## UMovieSceneFloatVectorTrackExtensions::GetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneVectorTrackExtensions.cpp, строка 22 · function

```
int32 UMovieSceneFloatVectorTrackExtensions::GetNumChannelsUsed(UMovieSceneFloatVectorTrack * Track)
```

AST · строки 22–31

```
24 Если (!Track)
26   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetNumChannelsUsed on a null track"), ELogVerbosity::Error)
27   Возвращает -1
30 Возвращает Track->GetNumChannelsUsed()
```

<a id="sym-515996"></a>

## UMovieSceneDoubleVectorTrackExtensions::SetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneVectorTrackExtensions.cpp, строка 33 · function

```
void UMovieSceneDoubleVectorTrackExtensions::SetNumChannelsUsed(UMovieSceneDoubleVectorTrack * Track,int32 InNumChannelsUsed)
```

AST · строки 33–44

```
35 Если (!Track)
37   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetNumChannelsUsed on a null track"), ELogVerbosity::Error)
38   Завершает вызов без значения
41 Вызывает Track->Modify()
43 Вызывает Track->SetNumChannelsUsed(InNumChannelsUsed)
```

<a id="sym-515997"></a>

## UMovieSceneDoubleVectorTrackExtensions::GetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/MovieSceneVectorTrackExtensions.cpp, строка 47 · function

```
int32 UMovieSceneDoubleVectorTrackExtensions::GetNumChannelsUsed(UMovieSceneDoubleVectorTrack * Track)
```

AST · строки 47–56

```
49 Если (!Track)
51   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetNumChannelsUsed on a null track"), ELogVerbosity::Error)
52   Возвращает -1
55 Возвращает Track->GetNumChannelsUsed()
```

<a id="sym-515998"></a>

## USequencerScriptingRangeExtensions::HasStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 8 · function

```
bool USequencerScriptingRangeExtensions::HasStart(const FSequencerScriptingRange & Range)
```

AST · строки 8–11

```
10 Возвращает Range.bHasStart
```

<a id="sym-515999"></a>

## USequencerScriptingRangeExtensions::HasEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 13 · function

```
bool USequencerScriptingRangeExtensions::HasEnd(const FSequencerScriptingRange & Range)
```

AST · строки 13–16

```
15 Возвращает Range.bHasEnd
```

<a id="sym-516000"></a>

## USequencerScriptingRangeExtensions::RemoveStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 18 · function

```
void USequencerScriptingRangeExtensions::RemoveStart(FSequencerScriptingRange & Range)
```

AST · строки 18–22

```
20 Записывает в Range.bHasStart значение false
21 Записывает в Range.InclusiveStart значение TNumericLimits<int32>::Lowest()
```

