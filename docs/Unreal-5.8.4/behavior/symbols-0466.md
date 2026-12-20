# Записи 465001–466000

[По модулям](README.md) · [Предыдущий том](symbols-0465.md) · [Следующий том](symbols-0467.md)

<a id="sym-465001"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterCodecConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 467 · function

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterCodecConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 467–477

```
469 Вызывает MenuBuilder.BeginSection("Codec", LOCTEXT("PixelStreamingCodecSettings", "Codec"))
471 Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().H264)
472 Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().AV1)
473 Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().VP8)
474 Вызывает MenuBuilder.AddMenuEntry(FPixelStreamingCommands::Get().VP9)
476 Вызывает MenuBuilder.EndSection()
```

<a id="sym-465002"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::GeneratePixelStreamingMenuContent

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.cpp, строка 479 · function

```
TSharedRef<SWidget> UE::EditorPixelStreaming::FPixelStreamingToolbar::GeneratePixelStreamingMenuContent(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 479–483

```
481 Объявляет — FToolMenuContext MenuContext(InCommandList);
482 Возвращает UToolMenus::Get()->GenerateWidget("LevelEditor.LevelEditorToolBar.AddQuickMenu", MenuContext)
```

<a id="sym-465003"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 18 · prototype

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::FPixelStreamingToolbar()
```

[Разбор связанной реализации](symbols-0465.md#sym-464950)

<a id="sym-465004"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::~FPixelStreamingToolbar

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 19 · prototype

```
UE::EditorPixelStreaming::FPixelStreamingToolbar::~FPixelStreamingToolbar()
```

[Разбор связанной реализации](symbols-0465.md#sym-464978)

<a id="sym-465005"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 20 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::StartStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-465006"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 21 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::StopStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-465007"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::GeneratePixelStreamingMenuContent

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::EditorPixelStreaming::FPixelStreamingToolbar::GeneratePixelStreamingMenuContent(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0466.md#sym-465002)

<a id="sym-465008"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::GetActiveViewportName

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 23 · prototype

```
FText UE::EditorPixelStreaming::FPixelStreamingToolbar::GetActiveViewportName()
```

Реализация для этой записи пока не установлена.

<a id="sym-465009"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::GetActiveViewportIcon

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 24 · prototype

```
const FSlateBrush * UE::EditorPixelStreaming::FPixelStreamingToolbar::GetActiveViewportIcon()
```

Реализация для этой записи пока не установлена.

<a id="sym-465010"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 27 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterMenus()
```

[Разбор связанной реализации](symbols-0465.md#sym-464979)

<a id="sym-465011"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 28 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterEmbeddedSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0465.md#sym-464981)

<a id="sym-465012"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 29 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterRemoteSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0465.md#sym-464988)

<a id="sym-465013"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterSignallingServerURLs

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 30 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterSignallingServerURLs(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0465.md#sym-464996)

<a id="sym-465014"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 31 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterStreamerControls(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0465.md#sym-464997)

<a id="sym-465015"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterVCamControls

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 32 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterVCamControls(FMenuBuilder & MenuBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-465016"></a>

## UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterCodecConfig

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingToolbar.h, строка 33 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingToolbar::RegisterCodecConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0466.md#sym-465001)

<a id="sym-465017"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingBackBufferComposited,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-465018"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingBackBufferComposited)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-465019"></a>

## RDG_TEXTURE_ACCESS

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 23 · function

```
FExtractCompositedTextureParameters, RDG_TEXTURE_ACCESS(Input,ERHIAccess::CopySrc)
```

Границы Ctags · строки 23–46

```
34 Объявляет — TSharedPtr<FPixelStreamingVideoInputBackBufferComposited> NewInput = TSharedPtr<FPixelStreamingVideoInputBackBufferComposited>(new FPixelStreamingVideoInputBackBufferComposited());
35 Объявляет — TWeakPtr<FPixelStreamingVideoInputBackBufferComposited> WeakInput = NewInput;
37 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakInput]() { if (TSharedPtr<FPixelStreamingVideoInputBackBufferComposited> Input = WeakInput.Pin()) { FSlateApplication& SlateApplication = FSlateApplication::Get(); Input->OnBackBufferReadyToPresentHandle = SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady); Input->OnPreTickHandle = SlateApplication.OnPreTick().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBufferComposited::OnPreTick); } })
45 Возвращает NewInput
```

<a id="sym-465020"></a>

## RDG_TEXTURE_ACCESS::__anon68940f720102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 37 · function

```
RDG_TEXTURE_ACCESS::__anon68940f720102()
```

Лямбда AST · строки 37–43

```
37 Захват лямбды — [WeakInput]
38 Если (TSharedPtr<FPixelStreamingVideoInputBackBufferComposited> Input = WeakInput.Pin())
40   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
41   Записывает в Input->OnBackBufferReadyToPresentHandle значение SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady)
42   Записывает в Input->OnPreTickHandle значение SlateApplication.OnPreTick().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputBackBufferComposited::OnPreTick)
```

<a id="sym-465021"></a>

## FPixelStreamingVideoInputBackBufferComposited::FPixelStreamingVideoInputBackBufferComposited

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 48 · function

```
FPixelStreamingVideoInputBackBufferComposited::FPixelStreamingVideoInputBackBufferComposited()
```

AST · строки 48–51

```
49 Инициализирует — : SharedFrameRect(MakeShared<FIntRect>())
50 Пустое тело функции.
```

<a id="sym-465022"></a>

## FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 53 · function

```
FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited()
```

AST · строки 53–63

```
55 Если (!IsEngineExitRequested())
57   Вызывает AsyncTask(ENamedThreads::GameThread, [OnBackBufferReadyToPresentCopy = OnBackBufferReadyToPresentHandle, OnPreTickCopy = OnPreTickHandle]() { FSlateApplication& SlateApplication = FSlateApplication::Get(); SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresentCopy); SlateApplication.OnPreTick().Remove(OnPreTickCopy); })
```

<a id="sym-465023"></a>

## FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited::__anon68940f720202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 57 · function

```
FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited::__anon68940f720202()
```

Лямбда AST · строки 57–61

```
57 Захват лямбды — [OnBackBufferReadyToPresentCopy = OnBackBufferReadyToPresentHandle, OnPreTickCopy = OnPreTickHandle]
58 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
59 Вызывает SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresentCopy)
60 Вызывает SlateApplication.OnPreTick().Remove(OnPreTickCopy)
```

<a id="sym-465024"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnPreTick

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 65 · function

```
void FPixelStreamingVideoInputBackBufferComposited::OnPreTick(float DeltaTime)
```

AST · строки 65–106

```
67 Объявляет — FScopeLock Lock(&TopLevelWindowsCriticalSection);
68 Объявляет — TArray<TSharedRef<SWindow>> TopLevelSlateWindows;
69 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(TopLevelSlateWindows)
73 Объявляет — TArray<FTexturedWindow> TempWindows = TopLevelWindows;
74 Вызывает TopLevelWindows.Empty()
76 Перебор — for (TSharedRef<SWindow> CurrentWindow : TopLevelSlateWindows)
78   Объявляет — FVector2D WindowExtent = CurrentWindow->GetPositionInScreen() - CurrentWindow->GetSizeInScreen();
81   Если (CurrentWindow->GetOpacity() == 0.f || CurrentWindow->GetSizeInScreen() == FVector2D(0, 0) || CurrentWindow->GetPositionInScreen().X > 16384 || CurrentWindow->GetPositionInScreen().X < -16384 || CurrentWindow->GetPositionInScreen().Y > 16384 || CurrentWindow->GetPositionInScreen().Y < -16384)
88     Переходит к следующей итерации — continue;
91   Вызывает TopLevelWindows.Add(FTexturedWindow(CurrentWindow->GetPositionInScreen(), CurrentWindow->GetSizeInScreen(), CurrentWindow->GetOpacity(), CurrentWindow->GetType(), &CurrentWindow.Get()))
96   Объявляет — int32 Index = TempWindows.IndexOfByPredicate([&CurrentWindow](FTexturedWindow Window) { return Window.GetOwningWindow() == &CurrentWindow.Get(); });
100   Если (Index != INDEX_NONE)
103     Вызывает TopLevelWindows[TopLevelWindows.Num() - 1].SetTexture(TempWindows[Index].GetTexture())
```

<a id="sym-465025"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnPreTick::__anon68940f720302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 96 · function

```
FPixelStreamingVideoInputBackBufferComposited::OnPreTick::__anon68940f720302(FTexturedWindow Window)
```

Лямбда AST · строки 96–98

```
96 Захват лямбды — [&CurrentWindow]
97 Возвращает Window.GetOwningWindow() == &CurrentWindow.Get()
```

<a id="sym-465026"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 108 · function

```
void FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 108–183

```
110 Объявляет — FRHITexture* FrameBuffer = ViewportProvider.GetBackBufferResource();
126 Вызывает UE_LOGF(LogPixelStreamingBackBufferComposited, Verbose, "Type: %ls", *SlateWindow.GetTitle().ToString())
129 Объявляет — FScopeLock Lock(&TopLevelWindowsCriticalSection);
130 Если (TopLevelWindows.IsEmpty())
132   Завершает вызов без значения
136 Объявляет — int32 Index = TopLevelWindows.IndexOfByPredicate([&SlateWindow](FTexturedWindow Window) { return Window.GetOwningWindow() == &SlateWindow; });
138 Если (Index == INDEX_NONE)
141   Завершает вызов без значения
145 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
148 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(FrameBuffer, *SlateWindow.GetTitle().ToString()));
151 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(FrameBuffer->GetDesc().Extent, FrameBuffer->GetDesc().Format, FClearValueBinding::None, ETextureCreateFlags::Shared | ETextureCreateFlags::RenderTargetable), TEXT("VideoInputBackBufferCompositedStaging"));
153 Вызывает TopLevelWindows[Index].SetTexture(GraphBuilder.ConvertToExternalTexture(OutputTexture))
156 Объявляет — FCopyToStagingParameters* PassParameters = GraphBuilder.AllocParameters<FCopyToStagingParameters>();
157 Записывает в PassParameters->Input значение InputTexture
158 Записывает в PassParameters->Output значение OutputTexture
160 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VideoInputBackBufferCopyToStaging (%s)", *SlateWindow.GetTitle().ToString()), PassParameters, ERDGPassFlags::Readback, [InputTexture, OutputTexture, Index, this](FRHICommandList& RHICmdList) { // Simple texture copy as we know pixel format is the same RHICmdList.CopyTexture(InputTexture->GetRHI(), OutputTexture->GetRHI(), {}); })
169 Вызывает GraphBuilder.Execute()
174 Объявляет — bool bSkipComposite = TopLevelWindows.ContainsByPredicate([](FTexturedWindow Window) { return !Window.GetTexture(); });
176 Если (!bSkipComposite)
179   Вызывает CompositeWindows()
```

<a id="sym-465027"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720402

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 136 · function

```
FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720402(FTexturedWindow Window)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [&SlateWindow]
136 Возвращает Window.GetOwningWindow() == &SlateWindow
```

<a id="sym-465028"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720502

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 164 · function

```
FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 164–167

```
164 Захват лямбды — [InputTexture, OutputTexture, Index, this]
166 Вызывает RHICmdList.CopyTexture(InputTexture->GetRHI(), OutputTexture->GetRHI(), {})
```

<a id="sym-465029"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720602

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 174 · function

```
FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady::__anon68940f720602(FTexturedWindow Window)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает !Window.GetTexture()
```

<a id="sym-465030"></a>

## FPixelStreamingVideoInputBackBufferComposited::CompositeWindows

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 185 · function

```
void FPixelStreamingVideoInputBackBufferComposited::CompositeWindows()
```

AST · строки 185–289

```
189 Объявляет — FIntPoint TopLeft = FIntPoint(MAX_int32, MAX_int32);
190 Объявляет — FIntPoint BottomRight = FIntPoint(MIN_int32, MIN_int32);
191 Перебор — for (FTexturedWindow& CurrentWindow : TopLevelWindows)
193   Объявляет — FIntPoint TextureExtent = VectorMin(CurrentWindow.GetTexture()->GetDesc().Extent, CurrentWindow.GetSizeInScreen().IntPoint());
194   Объявляет — FIntPoint WindowPosition = FIntPoint(CurrentWindow.GetPositionInScreen().X, CurrentWindow.GetPositionInScreen().Y);
196   Записывает в TopLeft значение VectorMin(TopLeft, WindowPosition)
198   Записывает в BottomRight значение VectorMax(BottomRight, (WindowPosition + TextureExtent))
202 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
203 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
206 Объявляет — int32 ConversionOperation = 0;
207 Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
208 Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(ConversionOperation)
210 Объявляет — FTextureRHIRef OutTexture = nullptr;
214 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
218 Объявляет — FRDGTextureRef CompositedTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(VectorMin(BottomRight - TopLeft, FIntPoint(16384, 16384)), EPixelFormat::PF_B8G8R8A8, FClearValueBinding::None, ETextureCreateFlags::Shared | ETextureCreateFlags::RenderTargetable), TEXT("VideoInputBackBufferCompositedCompositedTexture"));
220 Перебор — for (FTexturedWindow& CurrentWindow : TopLevelWindows)
222   Объявляет — FIntPoint WindowPosition = FIntPoint(CurrentWindow.GetPositionInScreen().X, CurrentWindow.GetPositionInScreen().Y) - TopLeft;
224   Объявляет — FRHITexture* CurrentTexture = CurrentWindow.GetTexture()->GetRHI();
226   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(CurrentTexture, TEXT("VideoInputBackBufferCompositedStaging")));
230   Объявляет — FIntPoint Extent = VectorMin(CurrentTexture->GetDesc().Extent, CurrentWindow.GetSizeInScreen().IntPoint());
233   Если (Extent.X == 0 || Extent.Y == 0)
235     Переходит к следующей итерации — continue;
239   Объявляет — FScreenPassTextureViewport InputViewport(InputTexture, FIntRect(FIntPoint(0, 0), Extent));
240   Объявляет — FScreenPassTextureViewport OutputViewport(CompositedTexture, FIntRect(WindowPosition, WindowPosition + Extent));
243   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), Extent);
246   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
248   Объявляет — FSceneViewInitOptions ViewInitOptions;
249   Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
250   Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
251   Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
252   Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
253   Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
255   Вызывает GetRendererModule().CreateAndInitSingleView(GraphBuilder.RHICmdList, &ViewFamily, &ViewInitOptions)
256   Объявляет — const FSceneView& View = *ViewFamily.Views[0];
258   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
259   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = GraphBuilder.AllocParameters<FModifyAlphaSwizzleRgbaPS::FParameters>();
260   Записывает в PixelShaderParameters->InputTexture значение InputTexture
261   Записывает в PixelShaderParameters->InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
262   Записывает в PixelShaderParameters->RenderTargets[0] значение FRenderTargetBinding{ CompositedTexture, ERenderTargetLoadAction::ELoad }
266   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("VideoInputBackBufferCompositedSwizzle"), View, OutputViewport, InputViewport, VertexShader, PixelShader, PixelShaderParameters)
270 Объявляет — FExtractCompositedTextureParameters* PassParameters = GraphBuilder.AllocParameters<FExtractCompositedTextureParameters>();
271 Записывает в PassParameters->Input значение CompositedTexture
272 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("PushCompositedFrame"), PassParameters, ERDGPassFlags::Readback, [CompositedTexture, &OutTexture, this](FRHICommandList&) { // Our composition is complete out the underlying rhi resource OutTexture = CompositedTexture->GetRHI(); })
281 Вызывает GraphBuilder.Execute()
284 Вызывает OnFrame(FPixelCaptureInputFrameRHI(OutTexture))
287 Записывает в *SharedFrameRect.Get() значение FIntRect(TopLeft, BottomRight)
288 Вызывает OnFrameSizeChanged.Broadcast(SharedFrameRect)
```

<a id="sym-465031"></a>

## FPixelStreamingVideoInputBackBufferComposited::CompositeWindows::__anon68940f720702

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 276 · function

```
FPixelStreamingVideoInputBackBufferComposited::CompositeWindows::__anon68940f720702(FRHICommandList&)
```

Лямбда AST · строки 276–279

```
276 Захват лямбды — [CompositedTexture, &OutTexture, this]
278 Записывает в OutTexture значение CompositedTexture->GetRHI()
```

<a id="sym-465032"></a>

## FPixelStreamingVideoInputBackBufferComposited::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputBackBufferComposited.cpp, строка 291 · function

```
FString FPixelStreamingVideoInputBackBufferComposited::ToString()
```

Возвращает результат TEXT с аргументами "the Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает TEXT("the Editor")
```

<a id="sym-465033"></a>

## IsPIESessionRunning

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 19 · function

```
bool IsPIESessionRunning()
```

AST · строки 19–22

```
21 Возвращает GEditor && GEditor->PlayWorld && GEditor->PlayWorld->WorldType == EWorldType::PIE
```

<a id="sym-465034"></a>

## FPixelStreamingVideoInputViewport::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 24 · function

```
TSharedPtr<FPixelStreamingVideoInputViewport> FPixelStreamingVideoInputViewport::Create(TSharedPtr<IPixelStreamingStreamer> InAssociatedStreamer)
```

AST · строки 24–51

```
26 Объявляет — TSharedPtr<FPixelStreamingVideoInputViewport> NewInput = TSharedPtr<FPixelStreamingVideoInputViewport>(new FPixelStreamingVideoInputViewport());
27 Записывает в NewInput->AssociatedStreamer значение InAssociatedStreamer
28 Объявляет — TWeakPtr<FPixelStreamingVideoInputViewport> WeakInput = NewInput;
31 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakInput]() { if (TSharedPtr<FPixelStreamingVideoInputViewport> Input = WeakInput.Pin()) { // Bind to GameViewport delegate for PIE sessions Input->PIEDelegateHandle = UGameViewportClient::OnViewportRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputViewport::OnPIEViewportRendered); // For non-PIE cases (just using level editor) then bind to slate window rendered FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); if(!Renderer) { return; } Input->DelegateHandle = Renderer->OnSlateWindowRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputViewport::OnWindowRendered); } })
50 Возвращает NewInput
```

<a id="sym-465035"></a>

## FPixelStreamingVideoInputViewport::Create::__anon3fe2da700102

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 31 · function

```
FPixelStreamingVideoInputViewport::Create::__anon3fe2da700102()
```

Лямбда AST · строки 31–48

```
31 Захват лямбды — [WeakInput]
32 Если (TSharedPtr<FPixelStreamingVideoInputViewport> Input = WeakInput.Pin())
35   Записывает в Input->PIEDelegateHandle значение UGameViewportClient::OnViewportRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputViewport::OnPIEViewportRendered)
39   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
40   Если (!Renderer)
42     Завершает вызов без значения
45   Записывает в Input->DelegateHandle значение Renderer->OnSlateWindowRendered().AddSP(Input.ToSharedRef(), &FPixelStreamingVideoInputViewport::OnWindowRendered)
```

<a id="sym-465036"></a>

## FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 53 · function

```
FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport()
```

AST · строки 53–66

```
55 Если (!IsEngineExitRequested())
57   Вызывает AsyncTask(ENamedThreads::GameThread, [HandleCopy = DelegateHandle, PIEHandleCopy = PIEDelegateHandle]() { UGameViewportClient::OnViewportRendered().Remove(PIEHandleCopy); FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); if(Renderer) { Renderer->OnSlateWindowRendered().Remove(HandleCopy); } })
```

<a id="sym-465037"></a>

## FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport::__anon3fe2da700202

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 57 · function

```
FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport::__anon3fe2da700202()
```

Лямбда AST · строки 57–64

```
57 Захват лямбды — [HandleCopy = DelegateHandle, PIEHandleCopy = PIEDelegateHandle]
58 Вызывает UGameViewportClient::OnViewportRendered().Remove(PIEHandleCopy)
59 Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
60 Если (Renderer)
62   Вызывает Renderer->OnSlateWindowRendered().Remove(HandleCopy)
```

<a id="sym-465038"></a>

## FPixelStreamingVideoInputViewport::FilterWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 68 · function

```
bool FPixelStreamingVideoInputViewport::FilterWindow(SWindow & InWindow)
```

AST · строки 68–90

```
70 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = AssociatedStreamer.Pin();
71 Если (!Streamer || !Streamer->IsStreaming())
73   Возвращает false
76 Объявляет — TSharedPtr<SWindow> TargetWindow = Streamer->GetTargetWindow().Pin();
78 Если (!TargetWindow)
80   Возвращает false
84 Если (TargetWindow.Get() != &InWindow)
86   Возвращает false
89 Возвращает true
```

<a id="sym-465039"></a>

## FPixelStreamingVideoInputViewport::OnWindowRendered

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 92 · function

```
void FPixelStreamingVideoInputViewport::OnWindowRendered(SWindow & InWindow)
```

AST · строки 92–122

```
95 Если (IsPIESessionRunning())
97   Завершает вызов без значения
100 Если (!FilterWindow(InWindow))
102   Завершает вызов без значения
105 Объявляет — TSharedPtr<IPixelStreamingStreamer> Streamer = AssociatedStreamer.Pin();
106 Если (!Streamer || !Streamer->IsStreaming())
108   Завершает вызов без значения
111 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
112 Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
113 Если (!ActiveLevelViewport.IsValid())
115   Завершает вызов без значения
118 Объявляет — FLevelEditorViewportClient& LevelViewportClient = ActiveLevelViewport->GetLevelViewportClient();
119 Объявляет — FViewport* TargetViewport = LevelViewportClient.Viewport;
121 Вызывает SubmitViewport(TargetViewport)
```

<a id="sym-465040"></a>

## FPixelStreamingVideoInputViewport::OnPIEViewportRendered

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 124 · function

```
void FPixelStreamingVideoInputViewport::OnPIEViewportRendered(FViewport * InViewport)
```

AST · строки 124–133

```
127 Если (!IsPIESessionRunning() || !InViewport || !InViewport->IsPlayInEditorViewport())
129   Завершает вызов без значения
132 Вызывает SubmitViewport(InViewport)
```

<a id="sym-465041"></a>

## FPixelStreamingVideoInputViewport::SubmitViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 135 · function

```
void FPixelStreamingVideoInputViewport::SubmitViewport(FViewport * InViewport)
```

AST · строки 135–152

```
137 Если (!InViewport)
139   Завершает вызов без значения
142 Объявляет — const FTextureRHIRef& FrameBuffer = InViewport->GetRenderTargetTexture();
143 Если (!FrameBuffer)
145   Завершает вызов без значения
148 Вызывает ENQUEUE_RENDER_COMMAND(StreamViewportTextureCommand) ([this, FrameBuffer](FRHICommandList& RHICmdList) { OnFrame(FPixelCaptureInputFrameRHI(FrameBuffer)); })
```

<a id="sym-465042"></a>

## FPixelStreamingVideoInputViewport::SubmitViewport::__anon3fe2da700302

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 149 · function

```
FPixelStreamingVideoInputViewport::SubmitViewport::__anon3fe2da700302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — [this, FrameBuffer]
150 Вызывает OnFrame(FPixelCaptureInputFrameRHI(FrameBuffer))
```

<a id="sym-465043"></a>

## FPixelStreamingVideoInputViewport::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/PixelStreamingVideoInputViewport.cpp, строка 154 · function

```
FString FPixelStreamingVideoInputViewport::ToString()
```

Возвращает результат TEXT с аргументами "the Target Viewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает TEXT("the Target Viewport")
```

<a id="sym-465044"></a>

## UE::EditorPixelStreaming::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/Settings.cpp, строка 8 · function

```
void UE::EditorPixelStreaming::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 8–15

```
10 Объявляет — T Value;
11 Если (FParse::Value(FCommandLine::Get(), Match, Value))
13   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-465045"></a>

## UE::EditorPixelStreaming::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/Settings.cpp, строка 17 · function

```
void UE::EditorPixelStreaming::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar,bool bStopOnSeparator=false)
```

AST · строки 17–24

```
19 Объявляет — FString Value;
20 Если (FParse::Value(FCommandLine::Get(), Match, Value, bStopOnSeparator))
22   Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
```

<a id="sym-465046"></a>

## UE::EditorPixelStreaming::Settings::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/Settings.cpp, строка 26 · function

```
void UE::EditorPixelStreaming::Settings::CommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 26–46

```
28 Объявляет — FString ValueMatch(Match);
29 Вызывает ValueMatch.Append(TEXT("="))
30 Объявляет — FString Value;
31 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
33   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
35     Вызывает CVar->Set(true, ECVF_SetByCommandline)
37   Иначе
37     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
39       Вызывает CVar->Set(false, ECVF_SetByCommandline)
42 Иначе
42   Если (FParse::Param(FCommandLine::Get(), Match))
44     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-465047"></a>

## UE::EditorPixelStreaming::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/Settings.cpp, строка 66 · function

```
void UE::EditorPixelStreaming::Settings::InitialiseSettings()
```

AST · строки 66–73

```
69 Вызывает CommandLineParseOption(TEXT("EditorPixelStreamingStartOnLaunch"), CVarEditorPixelStreamingStartOnLaunch)
70 Вызывает CommandLineParseOption(TEXT("EditorPixelStreamingUseRemoteSignallingServer"), CVarEditorPixelStreamingUseRemoteSignallingServer)
72 Вызывает CommandLineParseValue(TEXT("EditorPixelStreamingSource="), CVarEditorPixelStreamingSource)
```

<a id="sym-465048"></a>

## UE::EditorPixelStreaming::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Private/Settings.h, строка 11 · prototype

```
void UE::EditorPixelStreaming::Settings::InitialiseSettings()
```

[Разбор связанной реализации](symbols-0466.md#sym-465047)

<a id="sym-465049"></a>

## IPixelStreamingEditorModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 23 · function

```
IPixelStreamingEditorModule & IPixelStreamingEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IPixelStreamingEditorModule>("PixelStreamingEditor")
```

<a id="sym-465050"></a>

## IPixelStreamingEditorModule::IsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 33 · function

```
bool IPixelStreamingEditorModule::IsAvailable()
```

AST · строки 33–33

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreamingEditor")
```

<a id="sym-465051"></a>

## IPixelStreamingEditorModule::StartStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 40 · prototype

```
void IPixelStreamingEditorModule::StartStreaming(UE::EditorPixelStreaming::EStreamTypes InStreamType)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465052"></a>

## IPixelStreamingEditorModule::StopStreaming

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 46 · prototype

```
void IPixelStreamingEditorModule::StopStreaming()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465053"></a>

## IPixelStreamingEditorModule::StartSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 52 · prototype

```
void IPixelStreamingEditorModule::StartSignalling()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465054"></a>

## IPixelStreamingEditorModule::StopSignalling

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 58 · prototype

```
void IPixelStreamingEditorModule::StopSignalling()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465055"></a>

## IPixelStreamingEditorModule::GetSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 65 · prototype

```
TSharedPtr<UE::PixelStreamingServers::IServer> IPixelStreamingEditorModule::GetSignallingServer()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465056"></a>

## IPixelStreamingEditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 72 · prototype

```
void IPixelStreamingEditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465057"></a>

## IPixelStreamingEditorModule::GetSignallingDomain

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 79 · prototype

```
FString IPixelStreamingEditorModule::GetSignallingDomain()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465058"></a>

## IPixelStreamingEditorModule::SetStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 86 · prototype

```
void IPixelStreamingEditorModule::SetStreamerPort(int32 InStreamerPort)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465059"></a>

## IPixelStreamingEditorModule::GetStreamerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 93 · prototype

```
int32 IPixelStreamingEditorModule::GetStreamerPort()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465060"></a>

## IPixelStreamingEditorModule::SetViewerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 100 · prototype

```
void IPixelStreamingEditorModule::SetViewerPort(int32 InViewerPort)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465061"></a>

## IPixelStreamingEditorModule::GetViewerPort

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 107 · prototype

```
int32 IPixelStreamingEditorModule::GetViewerPort()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465062"></a>

## IPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 115 · prototype

```
bool IPixelStreamingEditorModule::UseExternalSignallingServer()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465063"></a>

## IPixelStreamingEditorModule::UseExternalSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/IPixelStreamingEditorModule.h, строка 122 · prototype

```
void IPixelStreamingEditorModule::UseExternalSignallingServer(bool bUseExternalSignallingServer)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465064"></a>

## UE::EditorPixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingEditorUtils.h, строка 19 · prototype

```
FString UE::EditorPixelStreaming::ToString(EStreamTypes StreamType)
```

[Разбор связанной реализации](symbols-0465.md#sym-464939)

<a id="sym-465065"></a>

## UE::EditorPixelStreaming::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingEditorUtils.h, строка 20 · prototype

```
const TCHAR * UE::EditorPixelStreaming::ToString(EWindowType Type)
```

[Разбор связанной реализации](symbols-0465.md#sym-464940)

<a id="sym-465066"></a>

## UE::EditorPixelStreaming::HashWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingEditorUtils.h, строка 21 · prototype

```
const FString UE::EditorPixelStreaming::HashWindow(SWindow & SlateWindow,const FTextureRHIRef & FrameBuffer)
```

[Разбор связанной реализации](symbols-0465.md#sym-464941)

<a id="sym-465067"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Initialize

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 12 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::Initialize()
```

[Разбор связанной реализации](symbols-0465.md#sym-464942)

<a id="sym-465068"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Shutdown

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 13 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0465.md#sym-464943)

<a id="sym-465069"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::ReloadTextures

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 15 · prototype

```
void UE::EditorPixelStreaming::FPixelStreamingStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0465.md#sym-464946)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-465070"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 17 · prototype

```
FSlateStyleSet & UE::EditorPixelStreaming::FPixelStreamingStyle::Get()
```

[Разбор связанной реализации](symbols-0465.md#sym-464947)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-465071"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::GetStyleSetName

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 18 · prototype

```
FName UE::EditorPixelStreaming::FPixelStreamingStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0465.md#sym-464944)

<a id="sym-465072"></a>

## UE::EditorPixelStreaming::FPixelStreamingStyle::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingStyle.h, строка 21 · prototype

```
TSharedRef<class FSlateStyleSet> UE::EditorPixelStreaming::FPixelStreamingStyle::Create()
```

[Разбор связанной реализации](symbols-0465.md#sym-464945)

<a id="sym-465073"></a>

## FPixelStreamingVideoInputBackBufferComposited::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 18 · prototype

```
TSharedPtr<FPixelStreamingVideoInputBackBufferComposited> FPixelStreamingVideoInputBackBufferComposited::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-465074"></a>

## FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 19 · prototype

```
FPixelStreamingVideoInputBackBufferComposited::~FPixelStreamingVideoInputBackBufferComposited()
```

[Разбор связанной реализации](symbols-0466.md#sym-465022)

<a id="sym-465075"></a>

## FPixelStreamingVideoInputBackBufferComposited::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 21 · prototype

```
FString FPixelStreamingVideoInputBackBufferComposited::ToString()
```

[Разбор связанной реализации](symbols-0466.md#sym-465032)

<a id="sym-465076"></a>

## FPixelStreamingVideoInputBackBufferComposited::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 23 · prototype

```
FPixelStreamingVideoInputBackBufferComposited::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFrameSizeChanged,TWeakPtr<FIntRect>)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameSizeChanged,TWeakPtr<FIntRect>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-465077"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::FTexturedWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 32 · function

```
FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::FTexturedWindow(FVector2D InPositionInScreen,FVector2D InSizeInScreen,float InOpacity,EWindowType InType,SWindow * InOwningWindow)
```

AST · строки 32–35

```
33 Инициализирует — : PositionInScreen(InPositionInScreen), SizeInScreen(InSizeInScreen), Opacity(InOpacity), Type(InType), Texture(nullptr), OwningWindow(InOwningWindow)
34 Пустое тело функции.
```

<a id="sym-465078"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetPositionInScreen

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 37 · function

```
FVector2D FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetPositionInScreen()
```

AST · строки 37–37

```
37 Возвращает PositionInScreen
```

<a id="sym-465079"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetSizeInScreen

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 38 · function

```
FVector2D FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetSizeInScreen()
```

AST · строки 38–38

```
38 Возвращает SizeInScreen
```

<a id="sym-465080"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetOpacity

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 39 · function

```
float FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetOpacity()
```

AST · строки 39–39

```
39 Возвращает Opacity
```

<a id="sym-465081"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetType

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 40 · function

```
EWindowType FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetType()
```

AST · строки 40–40

```
40 Возвращает Type
```

<a id="sym-465082"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetOwningWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 41 · function

```
SWindow * FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetOwningWindow()
```

AST · строки 41–41

```
41 Возвращает OwningWindow
```

<a id="sym-465083"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetTexture

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 42 · function

```
TRefCountPtr<IPooledRenderTarget> & FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::GetTexture()
```

Границы Ctags · строки 42–42

```
42 Возвращает Texture
```

<a id="sym-465084"></a>

## FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::SetTexture

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 43 · function

```
void FPixelStreamingVideoInputBackBufferComposited::FTexturedWindow::SetTexture(TRefCountPtr<IPooledRenderTarget> InTexture)
```

Выполняет присваивание Texture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в Texture значение InTexture
```

<a id="sym-465085"></a>

## FPixelStreamingVideoInputBackBufferComposited::FPixelStreamingVideoInputBackBufferComposited

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 55 · prototype

```
FPixelStreamingVideoInputBackBufferComposited::FPixelStreamingVideoInputBackBufferComposited()
```

[Разбор связанной реализации](symbols-0466.md#sym-465021)

<a id="sym-465086"></a>

## FPixelStreamingVideoInputBackBufferComposited::CompositeWindows

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 56 · prototype

```
void FPixelStreamingVideoInputBackBufferComposited::CompositeWindows()
```

[Разбор связанной реализации](symbols-0466.md#sym-465030)

<a id="sym-465087"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 58 · prototype

```
void FPixelStreamingVideoInputBackBufferComposited::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0466.md#sym-465026)

<a id="sym-465088"></a>

## FPixelStreamingVideoInputBackBufferComposited::OnPreTick

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 59 · prototype

```
void FPixelStreamingVideoInputBackBufferComposited::OnPreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0466.md#sym-465024)

<a id="sym-465089"></a>

## FPixelStreamingVideoInputBackBufferComposited::VectorMax

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 73 · function

```
T FPixelStreamingVideoInputBackBufferComposited::VectorMax(const T A,const T B)
```

AST · строки 73–77

```
76 Возвращает T(FMath::Max(A.X, B.X), FMath::Max(A.Y, B.Y))
```

<a id="sym-465090"></a>

## FPixelStreamingVideoInputBackBufferComposited::VectorMin

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputBackBufferComposited.h, строка 80 · function

```
T FPixelStreamingVideoInputBackBufferComposited::VectorMin(const T A,const T B)
```

AST · строки 80–84

```
83 Возвращает T(FMath::Min(A.X, B.X), FMath::Min(A.Y, B.Y))
```

<a id="sym-465091"></a>

## FPixelStreamingVideoInputViewport::Create

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 16 · prototype

```
TSharedPtr<FPixelStreamingVideoInputViewport> FPixelStreamingVideoInputViewport::Create(TSharedPtr<IPixelStreamingStreamer> InAssociatedStreamer)
```

[Разбор связанной реализации](symbols-0466.md#sym-465034)

<a id="sym-465092"></a>

## FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 17 · prototype

```
FPixelStreamingVideoInputViewport::~FPixelStreamingVideoInputViewport()
```

[Разбор связанной реализации](symbols-0466.md#sym-465036)

<a id="sym-465093"></a>

## FPixelStreamingVideoInputViewport::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 19 · prototype

```
FString FPixelStreamingVideoInputViewport::ToString()
```

[Разбор связанной реализации](symbols-0466.md#sym-465043)

<a id="sym-465094"></a>

## FPixelStreamingVideoInputViewport::FPixelStreamingVideoInputViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 22 · prototype

```
FPixelStreamingVideoInputViewport::FPixelStreamingVideoInputViewport()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465095"></a>

## FPixelStreamingVideoInputViewport::FilterWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 24 · prototype

```
bool FPixelStreamingVideoInputViewport::FilterWindow(SWindow & Window)
```

[Разбор связанной реализации](symbols-0466.md#sym-465038)

<a id="sym-465096"></a>

## FPixelStreamingVideoInputViewport::OnWindowRendered

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 25 · prototype

```
void FPixelStreamingVideoInputViewport::OnWindowRendered(SWindow & Window)
```

[Разбор связанной реализации](symbols-0466.md#sym-465039)

<a id="sym-465097"></a>

## FPixelStreamingVideoInputViewport::OnPIEViewportRendered

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 26 · prototype

```
void FPixelStreamingVideoInputViewport::OnPIEViewportRendered(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0466.md#sym-465040)

<a id="sym-465098"></a>

## FPixelStreamingVideoInputViewport::SubmitViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingEditor/Public/PixelStreamingVideoInputViewport.h, строка 27 · prototype

```
void FPixelStreamingVideoInputViewport::SubmitViewport(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0466.md#sym-465041)

<a id="sym-465099"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingHMD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-465100"></a>

## FPixelStreamingHMD::FPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 19 · function

```
FPixelStreamingHMD::FPixelStreamingHMD(const FAutoRegister & AutoRegister)
```

AST · строки 19–27

```
20 Инициализирует — : FHeadMountedDisplayBase(nullptr) , FHMDSceneViewExtension(AutoRegister) , CurHmdTransform(FTransform::Identity) , WorldToMeters(100.0f) , InterpupillaryDistance(0.0f) , bStereoEnabled(true)
26 Пустое тело функции.
```

<a id="sym-465101"></a>

## FPixelStreamingHMD::~FPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 29 · function

```
FPixelStreamingHMD::~FPixelStreamingHMD()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-465102"></a>

## FPixelStreamingHMD::SetEyeViews

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 33 · function

```
void FPixelStreamingHMD::SetEyeViews(FTransform Left,FMatrix LeftProj,FTransform Right,FMatrix RightProj,FTransform HMD)
```

AST · строки 33–130

```
36 Если (BasePosition == FVector::ZeroVector)
38   Вызывает SetBasePosition(HMD.GetLocation())
42 Вызывает SetTransform(HMD)
45 Объявляет — FTransform HMDInv = HMD.Inverse();
46 Объявляет — FTransform LeftRelative = Left * HMDInv;
47 Объявляет — FTransform RightRelative = Right * HMDInv;
50 Записывает в LeftEyePosOffset значение LeftRelative.GetLocation()
51 Записывает в RightEyePosOffset значение RightRelative.GetLocation()
53 Объявляет — float IPD = FVector::Dist(RightEyePosOffset, LeftEyePosOffset);
55 Вызывает SetInterpupillaryDistance(IPD / 100.0f)
58 Записывает в LeftEyeRotOffset значение LeftRelative.GetRotation()
59 Записывает в RightEyeRotOffset значение RightRelative.GetRotation()
62 Записывает в HFoVRads значение 2.0f * FMath::Atan(1.0f / LeftProj.M[0][0])
63 Записывает в VFoVRads значение 2.0f * FMath::Atan(1.0f / LeftProj.M[1][1])
66 Записывает в CurLeftEyeProjOffsetX значение -LeftProj.M[0][2]
67 Записывает в CurLeftEyeProjOffsetY значение -LeftProj.M[1][2]
68 Записывает в CurRightEyeProjOffsetX значение -RightProj.M[0][2]
69 Записывает в CurRightEyeProjOffsetY значение -RightProj.M[1][2]
72 Записывает в NearClip значение LeftProj.M[3][2] / (LeftProj.M[2][2] - 1)
73 Записывает в FarClip значение LeftProj.M[3][2] / (LeftProj.M[2][2] + 1)
74 Вызывает SetClippingPlanes(NearClip, FarClip)
77 Записывает в TargetAspectRatio значение tan(HFoVRads * 0.5f) / tan(VFoVRads * 0.5f)
79 Объявляет — TSharedPtr<SWindow> TargetWindow = GEngine->GameViewport->GetWindow();
80 Объявляет — FVector2f SizeInScreen = TargetWindow->GetSizeInScreen();
81 Объявляет — const float InWidth = SizeInScreen.X / 2.f;
82 Объявляет — const float InHeight = SizeInScreen.Y;
83 Объявляет — const float AspectRatio = InWidth / InHeight;
86 Если (UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDMatchAspectRatio.GetValueOnAnyThread() && FMath::Abs(AspectRatio - TargetAspectRatio) > 0.01 && !bReceivedTransforms)
88   Объявляет — int TargetHeight = InHeight;
89   Объявляет — int TargetWidth = InHeight * TargetAspectRatio * 2.0f;
90   Вызывает UE_LOGF(LogPixelStreamingHMD, Warning, "XR Pixel Streaming streaming resolution not matching remote device aspect ratio. Changing resolution to %dx%d", TargetWidth, TargetHeight)
91   Объявляет — FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), TargetWidth, TargetHeight);
92   Вызывает GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand)
96 Если (!bReceivedTransforms)
99   Если (IConsoleVariable* DecoupleFramerateCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.DecoupleFramerate")))
101     Вызывает DecoupleFramerateCVar->Set(false)
105   Если (IConsoleVariable* StreamFPS = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.WebRTC.Fps")))
107     Вызывает StreamFPS->Set(90)
111   Если (IConsoleVariable* MinQP = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.Encoder.MinQP")))
113     Вызывает MinQP->Set(15)
117   Если (IConsoleVariable* CaptureUseFence = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.CaptureUseFence")))
119     Вызывает CaptureUseFence->Set(false)
123   Если (IConsoleVariable* KeyframeInterval = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.Encoder.KeyframeInterval")))
125     Вызывает KeyframeInterval->Set(0)
129 Записывает в bReceivedTransforms значение true
```

<a id="sym-465103"></a>

## FPixelStreamingHMD::GetWorldToMetersScale

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 132 · function

```
float FPixelStreamingHMD::GetWorldToMetersScale() const
```

AST · строки 132–135

```
134 Возвращает WorldToMeters
```

<a id="sym-465104"></a>

## FPixelStreamingHMD::IsHMDEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 137 · function

```
bool FPixelStreamingHMD::IsHMDEnabled() const
```

Возвращает результат UE::PixelStreamingHMD::Settings::CVarPixelStreamingEnableHMD.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает UE::PixelStreamingHMD::Settings::CVarPixelStreamingEnableHMD.GetValueOnAnyThread()
```

<a id="sym-465105"></a>

## FPixelStreamingHMD::EnableHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 142 · function

```
void FPixelStreamingHMD::EnableHMD(bool enable)
```

Передаёт управление UE::PixelStreamingHMD::Settings::CVarPixelStreamingEnableHMD->Set с аргументами enable, ECVF_SetByCode. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает UE::PixelStreamingHMD::Settings::CVarPixelStreamingEnableHMD->Set(enable, ECVF_SetByCode)
```

<a id="sym-465106"></a>

## FPixelStreamingHMD::GetHMDMonitorInfo

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 147 · function

```
bool FPixelStreamingHMD::GetHMDMonitorInfo(MonitorInfo & MonitorDesc)
```

AST · строки 147–153

```
149 Записывает в MonitorDesc.MonitorName значение "PixelStreamingHMD"
150 Записывает в MonitorDesc.MonitorId значение 0
151 Записывает в MonitorDesc.DesktopX значение MonitorDesc.DesktopY = MonitorDesc.ResolutionX = MonitorDesc.ResolutionY = 0
152 Возвращает false
```

<a id="sym-465107"></a>

## FPixelStreamingHMD::GetFieldOfView

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 155 · function

```
void FPixelStreamingHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

AST · строки 155–159

```
157 Записывает в OutHFOVInDegrees значение FMath::RadiansToDegrees(HFoVRads)
158 Записывает в OutVFOVInDegrees значение FMath::RadiansToDegrees(VFoVRads)
```

<a id="sym-465108"></a>

## FPixelStreamingHMD::GetRelativeEyePose

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 161 · function

```
bool FPixelStreamingHMD::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 161–181

```
163 Если (DeviceId != IXRTrackingSystem::HMDDeviceId)
165   Возвращает false
168 Если (UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDApplyEyePosition.GetValueOnAnyThread())
171   Записывает в OutPosition значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyePosOffset : RightEyePosOffset
175 Если (UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDApplyEyeRotation.GetValueOnAnyThread())
177   Записывает в OutOrientation значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyeRotOffset : RightEyeRotOffset
180 Возвращает false
```

<a id="sym-465109"></a>

## FPixelStreamingHMD::EnumerateTrackedDevices

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 183 · function

```
bool FPixelStreamingHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 183–191

```
185 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
187   Вызывает OutDevices.Add(IXRTrackingSystem::HMDDeviceId)
188   Возвращает true
190 Возвращает false
```

<a id="sym-465110"></a>

## FPixelStreamingHMD::SetInterpupillaryDistance

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 193 · function

```
void FPixelStreamingHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

Выполняет присваивание InterpupillaryDistance из NewInterpupillaryDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в InterpupillaryDistance значение NewInterpupillaryDistance
```

<a id="sym-465111"></a>

## FPixelStreamingHMD::GetInterpupillaryDistance

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 198 · function

```
float FPixelStreamingHMD::GetInterpupillaryDistance() const
```

AST · строки 198–201

```
200 Возвращает InterpupillaryDistance
```

<a id="sym-465112"></a>

## FPixelStreamingHMD::GetCurrentPose

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 203 · function

```
bool FPixelStreamingHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

AST · строки 203–212

```
205 Если (DeviceId != IXRTrackingSystem::HMDDeviceId)
207   Возвращает false
209 Записывает в CurrentOrientation значение CurHmdTransform.GetRotation()
210 Записывает в CurrentPosition значение CurHmdTransform.GetTranslation()
211 Возвращает true
```

<a id="sym-465113"></a>

## FPixelStreamingHMD::IsChromaAbCorrectionEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 214 · function

```
bool FPixelStreamingHMD::IsChromaAbCorrectionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–217

```
216 Возвращает false
```

<a id="sym-465114"></a>

## FPixelStreamingHMD::ResetOrientationAndPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 219 · function

```
void FPixelStreamingHMD::ResetOrientationAndPosition(float yaw)
```

AST · строки 219–223

```
221 Вызывает ResetOrientation(yaw)
222 Вызывает ResetPosition()
```

<a id="sym-465115"></a>

## FPixelStreamingHMD::DrawDistortionMesh_RenderThread

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 225 · function

```
void FPixelStreamingHMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

AST · строки 225–228

```
226 Пустое тело функции.
```

<a id="sym-465116"></a>

## FPixelStreamingHMD::IsStereoEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 230 · function

```
bool FPixelStreamingHMD::IsStereoEnabled() const
```

AST · строки 230–233

```
232 Возвращает bStereoEnabled
```

<a id="sym-465117"></a>

## FPixelStreamingHMD::EnableStereo

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 235 · function

```
bool FPixelStreamingHMD::EnableStereo(bool stereo)
```

AST · строки 235–239

```
237 Записывает в bStereoEnabled значение stereo
238 Возвращает bStereoEnabled
```

<a id="sym-465118"></a>

## FPixelStreamingHMD::AdjustViewRect

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 241 · function

```
void FPixelStreamingHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

AST · строки 241–245

```
243 Записывает в SizeX значение SizeX / 2
244 Обновляет X операцией += с SizeX * ViewIndex
```

<a id="sym-465119"></a>

## FPixelStreamingHMD::CalculateStereoViewOffset

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 247 · function

```
void FPixelStreamingHMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

AST · строки 247–283

```
249 Если (ViewIndex == INDEX_NONE)
251   Завершает вызов без значения
254 Объявляет — float OverrideIPD = UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDIPD.GetValueOnAnyThread();
257 Если (!bReceivedTransforms)
259   Объявляет — float IPDCentimeters = OverrideIPD > 0.0f ? OverrideIPD : InterpupillaryDistance * 100.0f;
260   Объявляет — const float PassOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? -IPDCentimeters * 0.5f : IPDCentimeters * 0.5f;
261   Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(0, PassOffset, 0))
263 Иначе
265   Если (OverrideIPD > 0.0f)
268     Объявляет — const float EyeTranslationOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? -OverrideIPD * 0.5f : OverrideIPD * 0.5f;
269     Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(0, EyeTranslationOffset, 0))
271   Иначе
271     Если (UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDApplyEyePosition.GetValueOnAnyThread())
274       Обновляет ViewLocation операцией += с (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? ViewRotation.Quaternion().RotateVector(LeftEyePosOffset) : ViewRotation.Quaternion().RotateVector(RightEyePosOffset)
278   Если (UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDApplyEyeRotation.GetValueOnAnyThread())
280     Обновляет ViewRotation операцией += с (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyeRotOffset.Rotator() : RightEyeRotOffset.Rotator()
```

<a id="sym-465120"></a>

## FPixelStreamingHMD::GetStereoProjectionMatrix

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 285 · function

```
FMatrix FPixelStreamingHMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

AST · строки 285–330

```
288 Объявляет — float ProjOffsetX = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? CurLeftEyeProjOffsetX : CurRightEyeProjOffsetX;
289 Объявляет — float ProjOffsetY = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? CurLeftEyeProjOffsetY : CurRightEyeProjOffsetY;
293 Объявляет — float OverrideProjectionOffsetX = UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDProjectionOffsetX.GetValueOnAnyThread();
294 Объявляет — float OverrideProjectionOffsetY = UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDProjectionOffsetY.GetValueOnAnyThread();
296 Если (OverrideProjectionOffsetX >= 0.0f)
298   Записывает в ProjOffsetX значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? OverrideProjectionOffsetX : -OverrideProjectionOffsetX
300 Если (OverrideProjectionOffsetY >= 0.0f)
302   Записывает в ProjOffsetY значение OverrideProjectionOffsetY
306 Объявляет — const float HFoVOverride = UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDHFOV.GetValueOnAnyThread();
307 Объявляет — const float VFoVOverride = UE::PixelStreamingHMD::Settings::CVarPixelStreamingHMDVFOV.GetValueOnAnyThread();
309 Объявляет — const float HalfVFov = VFoVOverride > 0.0f ? FMath::DegreesToRadians(VFoVOverride) * 0.5f : VFoVRads * 0.5f;
310 Объявляет — const float HalfHFov = HFoVOverride > 0.0f ? FMath::DegreesToRadians(HFoVOverride) * 0.5f : HFoVRads * 0.5f;
312 Объявляет — const float InNearZ = GNearClippingPlane;
313 Объявляет — const float TanHalfHFov = tan(HalfHFov);
314 Объявляет — const float TanHalfVFov = tan(HalfVFov);
315 Объявляет — const float XS = 1.0f / TanHalfHFov;
316 Объявляет — const float YS = 1.0f / TanHalfVFov;
319 Объявляет — const FTranslationMatrix OffCenterProjection = FTranslationMatrix(FVector(ProjOffsetX, ProjOffsetY, 0));
320 Объявляет — const float ZNear = GNearClippingPlane_RenderThread;
322 Объявляет — FMatrix ProjMatrix = FMatrix( FPlane(XS, 0.0f, 0.0f, 0.0f), FPlane(0.0f, YS, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0f), FPlane(0.0f, 0.0, ZNear, 0.0f));
328 Объявляет — const FMatrix OutMatrix = ProjMatrix * OffCenterProjection;
329 Возвращает OutMatrix
```

<a id="sym-465121"></a>

## FPixelStreamingHMD::GetEyeRenderParams_RenderThread

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 332 · function

```
void FPixelStreamingHMD::GetEyeRenderParams_RenderThread(const FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

AST · строки 332–336

```
334 Записывает в EyeToSrcUVOffsetValue значение FVector2D::ZeroVector
335 Записывает в EyeToSrcUVScaleValue значение FVector2D(1.0f, 1.0f)
```

<a id="sym-465122"></a>

## FPixelStreamingHMD::SetupViewFamily

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMD.cpp, строка 338 · function

```
void FPixelStreamingHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 338–349

```
340 Записывает в InViewFamily.EngineShowFlags.MotionBlur значение 0
342 Записывает в InViewFamily.EngineShowFlags.HMDDistortion значение false
343 Записывает в InViewFamily.EngineShowFlags.StereoRendering значение IsStereoEnabled()
345 Если (UWorld* World = GWorld)
347   Записывает в WorldToMeters значение World->GetWorldSettings()->WorldToMeters
```

<a id="sym-465123"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.cpp, строка 14 · function

```
void UE::PixelStreamingHMD::FPixelStreamingHMDModule::StartupModule()
```

AST · строки 14–19

```
16 Вызывает Settings::InitialiseSettings()
17 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
18 Записывает в ActiveXRSystem значение EPixelStreamingXRSystem::Unknown
```

<a id="sym-465124"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.cpp, строка 21 · function

```
void UE::PixelStreamingHMD::FPixelStreamingHMDModule::ShutdownModule()
```

AST · строки 21–26

```
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-465125"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::CreateTrackingSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.cpp, строка 34 · function

```
TSharedPtr<IXRTrackingSystem,ESPMode::ThreadSafe> UE::PixelStreamingHMD::FPixelStreamingHMDModule::CreateTrackingSystem()
```

AST · строки 34–48

```
36 Если (!Settings::CVarPixelStreamingEnableHMD.GetValueOnAnyThread())
38   Возвращает nullptr
41 Объявляет — TSharedRef<FPixelStreamingHMD> PixelStreamingHMD = FSceneViewExtensions::NewExtension<FPixelStreamingHMD>();
42 Если (PixelStreamingHMD->IsInitialized())
44   Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), TEXT("XR PixelStreaming"))
45   Возвращает PixelStreamingHMD
47 Возвращает nullptr
```

<a id="sym-465126"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.cpp, строка 50 · function

```
FPixelStreamingHMD * UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetPixelStreamingHMD() const
```

AST · строки 50–59

```
52 Объявляет — static FName SystemName(TEXT("PixelStreamingHMD"));
53 Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == SystemName))
55   Возвращает static_cast<FPixelStreamingHMD*>(GEngine->XRSystem.Get())
58 Возвращает nullptr
```

<a id="sym-465127"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 18 · prototype

```
FPixelStreamingHMD * UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetPixelStreamingHMD() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465126)

<a id="sym-465128"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetActiveXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 19 · function

```
EPixelStreamingXRSystem UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetActiveXRSystem()
```

AST · строки 19–19

```
19 Возвращает ActiveXRSystem
```

<a id="sym-465129"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::SetActiveXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 20 · function

```
void UE::PixelStreamingHMD::FPixelStreamingHMDModule::SetActiveXRSystem(EPixelStreamingXRSystem System)
```

Выполняет присваивание ActiveXRSystem из System. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в ActiveXRSystem значение System
```

<a id="sym-465130"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 24 · prototype

```
void UE::PixelStreamingHMD::FPixelStreamingHMDModule::StartupModule()
```

[Разбор связанной реализации](symbols-0466.md#sym-465123)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-465131"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 25 · prototype

```
void UE::PixelStreamingHMD::FPixelStreamingHMDModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0466.md#sym-465124)

<a id="sym-465132"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::CreateTrackingSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 29 · prototype

```
TSharedPtr<IXRTrackingSystem,ESPMode::ThreadSafe> UE::PixelStreamingHMD::FPixelStreamingHMDModule::CreateTrackingSystem()
```

[Разбор связанной реализации](symbols-0466.md#sym-465125)

Комментарий исходника

```
IHeadMountedDisplayModule implementation
```

<a id="sym-465133"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetModuleKeyName

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 30 · function

```
FString UE::PixelStreamingHMD::FPixelStreamingHMDModule::GetModuleKeyName() const
```

AST · строки 30–30

```
30 Возвращает FString(TEXT("PixelStreamingHMD"))
```

<a id="sym-465134"></a>

## UE::PixelStreamingHMD::FPixelStreamingHMDModule::IsHMDConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/PixelStreamingHMDModule.h, строка 31 · function

```
bool UE::PixelStreamingHMD::FPixelStreamingHMDModule::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-465135"></a>

## UE::PixelStreamingHMD::Settings::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.cpp, строка 8 · function

```
void UE::PixelStreamingHMD::Settings::CommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 8–28

```
10 Объявляет — FString ValueMatch(Match);
11 Вызывает ValueMatch.Append(TEXT("="))
12 Объявляет — FString Value;
13 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
15   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
17     Вызывает CVar->Set(true, ECVF_SetByCommandline)
19   Иначе
19     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
21       Вызывает CVar->Set(false, ECVF_SetByCommandline)
24 Иначе
24   Если (FParse::Param(FCommandLine::Get(), Match))
26     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-465136"></a>

## UE::PixelStreamingHMD::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.cpp, строка 31 · function

```
void UE::PixelStreamingHMD::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 31–38

```
33 Объявляет — T Value;
34 Если (FParse::Value(FCommandLine::Get(), Match, Value))
36   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-465137"></a>

## UE::PixelStreamingHMD::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.cpp, строка 40 · function

```
void UE::PixelStreamingHMD::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar,bool bStopOnSeparator=false)
```

AST · строки 40–47

```
42 Объявляет — FString Value;
43 Если (FParse::Value(FCommandLine::Get(), Match, Value, bStopOnSeparator))
45   Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
```

<a id="sym-465138"></a>

## UE::PixelStreamingHMD::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.cpp, строка 103 · function

```
void UE::PixelStreamingHMD::Settings::InitialiseSettings()
```

AST · строки 103–114

```
105 Вызывает CommandLineParseOption(TEXT("PixelStreamingEnableHMD"), CVarPixelStreamingEnableHMD)
106 Вызывает CommandLineParseOption(TEXT("PixelStreamingHMDMatchAspectRatio"), CVarPixelStreamingHMDMatchAspectRatio)
107 Вызывает CommandLineParseOption(TEXT("PixelStreamingHMDApplyEyeRotation"), CVarPixelStreamingHMDApplyEyeRotation)
108 Вызывает CommandLineParseOption(TEXT("PixelStreamingHMDApplyEyePosition"), CVarPixelStreamingHMDApplyEyePosition)
109 Вызывает CommandLineParseValue(TEXT("PixelStreamingHMDHFOV="), CVarPixelStreamingHMDHFOV)
110 Вызывает CommandLineParseValue(TEXT("PixelStreamingHMDVFOV="), CVarPixelStreamingHMDVFOV)
111 Вызывает CommandLineParseValue(TEXT("PixelStreamingHMDVIPD="), CVarPixelStreamingHMDIPD)
112 Вызывает CommandLineParseValue(TEXT("PixelStreamingHMDProjectionOffsetX="), CVarPixelStreamingHMDProjectionOffsetX)
113 Вызывает CommandLineParseValue(TEXT("PixelStreamingHMDProjectionOffsetY="), CVarPixelStreamingHMDProjectionOffsetY)
```

<a id="sym-465139"></a>

## UE::PixelStreamingHMD::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.h, строка 11 · prototype

```
void UE::PixelStreamingHMD::Settings::InitialiseSettings()
```

[Разбор связанной реализации](symbols-0466.md#sym-465138)

<a id="sym-465140"></a>

## UE::PixelStreamingHMD::Settings::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Private/Settings.h, строка 12 · prototype

```
void UE::PixelStreamingHMD::Settings::CommandLineParseOption()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-0466.md#sym-465138)

<a id="sym-465141"></a>

## IPixelStreamingHMDModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/IPixelStreamingHMDModule.h, строка 23 · function

```
IPixelStreamingHMDModule & IPixelStreamingHMDModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IPixelStreamingHMDModule>("PixelStreamingHMD")
```

<a id="sym-465142"></a>

## IPixelStreamingHMDModule::IsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/IPixelStreamingHMDModule.h, строка 33 · function

```
bool IPixelStreamingHMDModule::IsAvailable()
```

AST · строки 33–33

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreamingHMD")
```

<a id="sym-465143"></a>

## IPixelStreamingHMDModule::GetPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/IPixelStreamingHMDModule.h, строка 40 · prototype

```
FPixelStreamingHMD * IPixelStreamingHMDModule::GetPixelStreamingHMD() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465144"></a>

## IPixelStreamingHMDModule::GetActiveXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/IPixelStreamingHMDModule.h, строка 47 · prototype

```
EPixelStreamingXRSystem IPixelStreamingHMDModule::GetActiveXRSystem()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465145"></a>

## IPixelStreamingHMDModule::SetActiveXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/IPixelStreamingHMDModule.h, строка 49 · prototype

```
void IPixelStreamingHMDModule::SetActiveXRSystem(EPixelStreamingXRSystem System)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465146"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingHMD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-465147"></a>

## FPixelStreamingHMD::GetSystemName

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 24 · function

```
FName FPixelStreamingHMD::GetSystemName() const
```

AST · строки 24–28

```
26 Объявляет — static FName DefaultName(TEXT("PixelStreamingHMD"));
27 Возвращает DefaultName
```

<a id="sym-465148"></a>

## FPixelStreamingHMD::GetXRSystemFlags

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 30 · function

```
int32 FPixelStreamingHMD::GetXRSystemFlags() const
```

AST · строки 30–30

```
30 Возвращает EXRSystemFlags::IsHeadMounted
```

<a id="sym-465149"></a>

## FPixelStreamingHMD::GetRelativeEyePose

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 31 · prototype

```
bool FPixelStreamingHMD::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0466.md#sym-465108)

<a id="sym-465150"></a>

## FPixelStreamingHMD::SetBasePosition

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 32 · function

```
void FPixelStreamingHMD::SetBasePosition(const FVector & InBasePosition)
```

Выполняет присваивание BasePosition из InBasePosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в BasePosition значение InBasePosition
```

<a id="sym-465151"></a>

## FPixelStreamingHMD::GetBasePosition

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 33 · function

```
FVector FPixelStreamingHMD::GetBasePosition() const
```

AST · строки 33–33

```
33 Возвращает BasePosition
```

<a id="sym-465152"></a>

## FPixelStreamingHMD::EnumerateTrackedDevices

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 35 · prototype

```
bool FPixelStreamingHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0466.md#sym-465109)

<a id="sym-465153"></a>

## FPixelStreamingHMD::SetInterpupillaryDistance

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 37 · prototype

```
void FPixelStreamingHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

[Разбор связанной реализации](symbols-0466.md#sym-465110)

<a id="sym-465154"></a>

## FPixelStreamingHMD::GetInterpupillaryDistance

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 38 · prototype

```
float FPixelStreamingHMD::GetInterpupillaryDistance() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465111)

<a id="sym-465155"></a>

## FPixelStreamingHMD::ResetOrientationAndPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 40 · prototype

```
void FPixelStreamingHMD::ResetOrientationAndPosition(float yaw=0.f)
```

[Разбор связанной реализации](symbols-0466.md#sym-465114)

<a id="sym-465156"></a>

## FPixelStreamingHMD::ResetOrientation

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 41 · function

```
void FPixelStreamingHMD::ResetOrientation(float Yaw=0.f)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-465157"></a>

## FPixelStreamingHMD::ResetPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 42 · function

```
void FPixelStreamingHMD::ResetPosition()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-465158"></a>

## FPixelStreamingHMD::GetCurrentPose

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 44 · prototype

```
bool FPixelStreamingHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

[Разбор связанной реализации](symbols-0466.md#sym-465112)

<a id="sym-465159"></a>

## FPixelStreamingHMD::SetBaseRotation

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 45 · function

```
void FPixelStreamingHMD::SetBaseRotation(const FRotator & BaseRot)
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-465160"></a>

## FPixelStreamingHMD::GetBaseRotation

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 46 · function

```
FRotator FPixelStreamingHMD::GetBaseRotation() const
```

AST · строки 46–46

```
46 Возвращает FRotator::ZeroRotator
```

<a id="sym-465161"></a>

## FPixelStreamingHMD::SetBaseOrientation

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 48 · function

```
void FPixelStreamingHMD::SetBaseOrientation(const FQuat & BaseOrient)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-465162"></a>

## FPixelStreamingHMD::GetBaseOrientation

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 49 · function

```
FQuat FPixelStreamingHMD::GetBaseOrientation() const
```

AST · строки 49–49

```
49 Возвращает FQuat::Identity
```

<a id="sym-465163"></a>

## FPixelStreamingHMD::GetHMDDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 51 · function

```
class:IHeadMountedDisplay * FPixelStreamingHMD::GetHMDDevice()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 51–51

```
51 Возвращает this
```

<a id="sym-465164"></a>

## FPixelStreamingHMD::GetStereoRenderingDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 53 · function

```
class:TSharedPtr FPixelStreamingHMD::GetStereoRenderingDevice()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SharedThis(this)
```

<a id="sym-465165"></a>

## FPixelStreamingHMD::GetWorldToMetersScale

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 60 · prototype

```
float FPixelStreamingHMD::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465103)

Комментарий исходника

```
FXRTrackingSystemBase protected interface
```

<a id="sym-465166"></a>

## FPixelStreamingHMD::IsHMDConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 64 · function

```
bool FPixelStreamingHMD::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-465167"></a>

## FPixelStreamingHMD::IsHMDEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 65 · prototype

```
bool FPixelStreamingHMD::IsHMDEnabled() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465104)

<a id="sym-465168"></a>

## FPixelStreamingHMD::EnableHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 66 · prototype

```
void FPixelStreamingHMD::EnableHMD(bool allow=true)
```

[Разбор связанной реализации](symbols-0466.md#sym-465105)

<a id="sym-465169"></a>

## FPixelStreamingHMD::GetHMDMonitorInfo

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 67 · prototype

```
bool FPixelStreamingHMD::GetHMDMonitorInfo(MonitorInfo &)
```

[Разбор связанной реализации](symbols-0466.md#sym-465106)

<a id="sym-465170"></a>

## FPixelStreamingHMD::GetFieldOfView

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 68 · prototype

```
void FPixelStreamingHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465107)

<a id="sym-465171"></a>

## FPixelStreamingHMD::IsChromaAbCorrectionEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 69 · prototype

```
bool FPixelStreamingHMD::IsChromaAbCorrectionEnabled() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465113)

<a id="sym-465172"></a>

## FPixelStreamingHMD::GetHMDDistortionEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 70 · function

```
bool FPixelStreamingHMD::GetHMDDistortionEnabled(EShadingPath ShadingPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-465173"></a>

## FPixelStreamingHMD::DrawDistortionMesh_RenderThread

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 71 · prototype

```
void FPixelStreamingHMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

[Разбор связанной реализации](symbols-0466.md#sym-465115)

<a id="sym-465174"></a>

## FPixelStreamingHMD::IsStereoEnabled

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 74 · prototype

```
bool FPixelStreamingHMD::IsStereoEnabled() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465116)

Комментарий исходника

```
IStereoRendering interface
```

<a id="sym-465175"></a>

## FPixelStreamingHMD::EnableStereo

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 75 · prototype

```
bool FPixelStreamingHMD::EnableStereo(bool stereo=true)
```

[Разбор связанной реализации](symbols-0466.md#sym-465117)

<a id="sym-465176"></a>

## FPixelStreamingHMD::AdjustViewRect

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 76 · prototype

```
void FPixelStreamingHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465118)

<a id="sym-465177"></a>

## FPixelStreamingHMD::CalculateStereoViewOffset

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 77 · prototype

```
void FPixelStreamingHMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0466.md#sym-465119)

<a id="sym-465178"></a>

## FPixelStreamingHMD::GetStereoProjectionMatrix

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 81 · prototype

```
FMatrix FPixelStreamingHMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465120)

<a id="sym-465179"></a>

## FPixelStreamingHMD::GetEyeRenderParams_RenderThread

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 82 · prototype

```
void FPixelStreamingHMD::GetEyeRenderParams_RenderThread(const struct FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465121)

<a id="sym-465180"></a>

## FPixelStreamingHMD::SetupViewFamily

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 87 · prototype

```
void FPixelStreamingHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0466.md#sym-465122)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-465181"></a>

## FPixelStreamingHMD::FPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 90 · prototype

```
FPixelStreamingHMD::FPixelStreamingHMD(const FAutoRegister &)
```

[Разбор связанной реализации](symbols-0466.md#sym-465100)

Комментарий исходника

```
Constructor
```

<a id="sym-465182"></a>

## FPixelStreamingHMD::~FPixelStreamingHMD

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 93 · prototype

```
FPixelStreamingHMD::~FPixelStreamingHMD()
```

[Разбор связанной реализации](symbols-0466.md#sym-465101)

Комментарий исходника

```
Destructor
```

<a id="sym-465183"></a>

## FPixelStreamingHMD::IsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 96 · function

```
bool FPixelStreamingHMD::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-465184"></a>

## FPixelStreamingHMD::SetTransform

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 98 · function

```
void FPixelStreamingHMD::SetTransform(FTransform Transform)
```

Выполняет присваивание CurHmdTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в CurHmdTransform значение Transform
```

<a id="sym-465185"></a>

## FPixelStreamingHMD::SetEyeViews

Plugins/Media/PixelStreaming/Source/PixelStreamingHMD/Public/PixelStreamingHMD.h, строка 99 · prototype

```
void FPixelStreamingHMD::SetEyeViews(FTransform Left,FMatrix LeftProj,FTransform Right,FMatrix RightProj,FTransform HMD)
```

[Разбор связанной реализации](symbols-0466.md#sym-465102)

<a id="sym-465186"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::FPixelStreamingApplicationWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.cpp, строка 8 · function

```
UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::FPixelStreamingApplicationWrapper(TSharedPtr<GenericApplication> InWrappedApplication)
```

AST · строки 8–18

```
9 Инициализирует — : GenericApplication(MakeShareable(new FCursor())) , WrappedApplication(InWrappedApplication)
15 Объявляет — const UPixelStreamingSettings* Settings = GetDefault<UPixelStreamingSettings>();
16 Вызывает check(Settings)
17 Записывает в bMouseAlwaysAttached значение Settings->bMouseAlwaysAttached
```

<a id="sym-465187"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.cpp, строка 20 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

Выполняет присваивание TargetWindow из InTargetWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в TargetWindow значение InTargetWindow
```

<a id="sym-465188"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowUnderCursor

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.cpp, строка 25 · function

```
TSharedPtr<FGenericWindow> UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowUnderCursor()
```

AST · строки 25–44

```
27 Объявляет — TSharedPtr<SWindow> Window = TargetWindow.Pin();
28 Если (Window.IsValid())
30   Объявляет — FVector2D CursorPosition = Cursor->GetPosition();
31   Объявляет — FGeometry WindowGeometry = Window->GetWindowGeometryInScreen();
33   Объявляет — FVector2D WindowOffset = WindowGeometry.GetAbsolutePosition();
34   Объявляет — FVector2D WindowSize = WindowGeometry.GetAbsoluteSize();
36   Объявляет — FBox2D WindowRect(WindowOffset, WindowSize);
37   Если (WindowRect.IsInside(CursorPosition))
39     Возвращает Window->GetNativeWindow()
43 Возвращает WrappedApplication->GetWindowUnderCursor()
```

<a id="sym-465189"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::FPixelStreamingApplicationWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 17 · prototype

```
UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::FPixelStreamingApplicationWrapper(TSharedPtr<GenericApplication> InWrappedApplication)
```

[Разбор связанной реализации](symbols-0466.md#sym-465186)

<a id="sym-465190"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 22 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Передаёт управление WrappedApplication->SetMessageHandler с аргументами InMessageHandler. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает WrappedApplication->SetMessageHandler(InMessageHandler)
```

<a id="sym-465191"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::PollGameDeviceState

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 23 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::PollGameDeviceState(const float TimeDelta)
```

Передаёт управление WrappedApplication->PollGameDeviceState с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает WrappedApplication->PollGameDeviceState(TimeDelta)
```

<a id="sym-465192"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::PumpMessages

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 24 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::PumpMessages(const float TimeDelta)
```

Передаёт управление WrappedApplication->PumpMessages с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает WrappedApplication->PumpMessages(TimeDelta)
```

<a id="sym-465193"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ProcessDeferredEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 25 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ProcessDeferredEvents(const float TimeDelta)
```

Передаёт управление WrappedApplication->ProcessDeferredEvents с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает WrappedApplication->ProcessDeferredEvents(TimeDelta)
```

<a id="sym-465194"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 26 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::Tick(const float TimeDelta)
```

Передаёт управление WrappedApplication->Tick с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает WrappedApplication->Tick(TimeDelta)
```

<a id="sym-465195"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::MakeWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 27 · function

```
TSharedRef<FGenericWindow> UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::MakeWindow()
```

Возвращает результат WrappedApplication->MakeWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает WrappedApplication->MakeWindow()
```

<a id="sym-465196"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::InitializeWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 28 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

Передаёт управление WrappedApplication->InitializeWindow с аргументами Window, InDefinition, InParent, bShowImmediately. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает WrappedApplication->InitializeWindow(Window, InDefinition, InParent, bShowImmediately)
```

<a id="sym-465197"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetCapture

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 29 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

Передаёт управление WrappedApplication->SetCapture с аргументами InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает WrappedApplication->SetCapture(InWindow)
```

<a id="sym-465198"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetCapture

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 30 · function

```
void * UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetCapture(void) const
```

Возвращает результат WrappedApplication->GetCapture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает WrappedApplication->GetCapture()
```

<a id="sym-465199"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetModifierKeys

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 31 · function

```
FModifierKeysState UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetModifierKeys() const
```

Возвращает результат WrappedApplication->GetModifierKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает WrappedApplication->GetModifierKeys()
```

<a id="sym-465200"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetHighPrecisionMouseMode

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 32 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

Передаёт управление WrappedApplication->SetHighPrecisionMouseMode с аргументами Enable, InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает WrappedApplication->SetHighPrecisionMouseMode(Enable, InWindow)
```

<a id="sym-465201"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsUsingHighPrecisionMouseMode

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 33 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsUsingHighPrecisionMouseMode() const
```

Возвращает результат WrappedApplication->IsUsingHighPrecisionMouseMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает WrappedApplication->IsUsingHighPrecisionMouseMode()
```

<a id="sym-465202"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsUsingTrackpad

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 34 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsUsingTrackpad() const
```

Возвращает результат WrappedApplication->IsUsingTrackpad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает WrappedApplication->IsUsingTrackpad()
```

<a id="sym-465203"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsGamepadAttached

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 35 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsGamepadAttached() const
```

Возвращает результат WrappedApplication->IsGamepadAttached без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает WrappedApplication->IsGamepadAttached()
```

<a id="sym-465204"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::RegisterConsoleCommandListener

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 36 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::RegisterConsoleCommandListener(const FOnConsoleCommandListener & InListener)
```

Передаёт управление WrappedApplication->RegisterConsoleCommandListener с аргументами InListener. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает WrappedApplication->RegisterConsoleCommandListener(InListener)
```

<a id="sym-465205"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::AddPendingConsoleCommand

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 37 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::AddPendingConsoleCommand(const FString & InCommand)
```

Передаёт управление WrappedApplication->AddPendingConsoleCommand с аргументами InCommand. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает WrappedApplication->AddPendingConsoleCommand(InCommand)
```

<a id="sym-465206"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWorkArea

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 38 · function

```
FPlatformRect UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

Возвращает результат WrappedApplication->GetWorkArea с аргументами CurrentWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает WrappedApplication->GetWorkArea(CurrentWindow)
```

<a id="sym-465207"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::TryCalculatePopupWindowPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 39 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::TryCalculatePopupWindowPosition(const FPlatformRect & InAnchor,const FVector2D & InSize,const FVector2D & ProposedPlacement,const EPopUpOrientation::Type Orientation,FVector2D * const CalculatedPopUpPosition) const
```

Возвращает результат WrappedApplication->TryCalculatePopupWindowPosition с аргументами InAnchor, InSize, ProposedPlacement, Orientation, CalculatedPopUpPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает WrappedApplication->TryCalculatePopupWindowPosition(InAnchor, InSize, ProposedPlacement, Orientation, CalculatedPopUpPosition)
```

<a id="sym-465208"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetInitialDisplayMetrics

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 40 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetInitialDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

Передаёт управление WrappedApplication->GetInitialDisplayMetrics с аргументами OutDisplayMetrics. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает WrappedApplication->GetInitialDisplayMetrics(OutDisplayMetrics)
```

<a id="sym-465209"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowTitleAlignment

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 41 · function

```
EWindowTitleAlignment::Type UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowTitleAlignment() const
```

Возвращает результат WrappedApplication->GetWindowTitleAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает WrappedApplication->GetWindowTitleAlignment()
```

<a id="sym-465210"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowTransparencySupport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 42 · function

```
EWindowTransparency UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowTransparencySupport() const
```

Возвращает результат WrappedApplication->GetWindowTransparencySupport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает WrappedApplication->GetWindowTransparencySupport()
```

<a id="sym-465211"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::DestroyApplication

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 43 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::DestroyApplication()
```

Передаёт управление WrappedApplication->DestroyApplication без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает WrappedApplication->DestroyApplication()
```

<a id="sym-465212"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetInputInterface

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 44 · function

```
IInputInterface * UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetInputInterface()
```

Возвращает результат WrappedApplication->GetInputInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает WrappedApplication->GetInputInterface()
```

<a id="sym-465213"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetTextInputMethodSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 45 · function

```
ITextInputMethodSystem * UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetTextInputMethodSystem()
```

Возвращает результат WrappedApplication->GetTextInputMethodSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает WrappedApplication->GetTextInputMethodSystem()
```

<a id="sym-465214"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SendAnalytics

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 46 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SendAnalytics(IAnalyticsProvider * Provider)
```

Передаёт управление WrappedApplication->SendAnalytics с аргументами Provider. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает WrappedApplication->SendAnalytics(Provider)
```

<a id="sym-465215"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SupportsSystemHelp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 47 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SupportsSystemHelp() const
```

Возвращает результат WrappedApplication->SupportsSystemHelp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает WrappedApplication->SupportsSystemHelp()
```

<a id="sym-465216"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ShowSystemHelp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 48 · function

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ShowSystemHelp()
```

Передаёт управление WrappedApplication->ShowSystemHelp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает WrappedApplication->ShowSystemHelp()
```

<a id="sym-465217"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ApplicationLicenseValid

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 49 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::ApplicationLicenseValid(FPlatformUserId PlatformUser=PLATFORMUSERID_NONE)
```

Возвращает результат WrappedApplication->ApplicationLicenseValid с аргументами PlatformUser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает WrappedApplication->ApplicationLicenseValid(PlatformUser)
```

<a id="sym-465218"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsMouseAttached

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 54 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsMouseAttached() const
```

AST · строки 54–54

```
54 Возвращает bMouseAlwaysAttached ? true : WrappedApplication->IsMouseAttached()
```

<a id="sym-465219"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsCursorDirectlyOverSlateWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 55 · function

```
bool UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::IsCursorDirectlyOverSlateWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-465220"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowUnderCursor

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 56 · prototype

```
TSharedPtr<FGenericWindow> UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::GetWindowUnderCursor()
```

[Разбор связанной реализации](symbols-0466.md#sym-465188)

<a id="sym-465221"></a>

## UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 61 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingApplicationWrapper::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

[Разбор связанной реализации](symbols-0466.md#sym-465187)

Комментарий исходника

```
Custom functions
```

<a id="sym-465222"></a>

## UE::PixelStreamingInput::FCursor::FCursor

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 77 · function

```
UE::PixelStreamingInput::FCursor::FCursor()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-465223"></a>

## UE::PixelStreamingInput::FCursor::~FCursor

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 78 · prototype

```
UE::PixelStreamingInput::FCursor::~FCursor()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465224"></a>

## UE::PixelStreamingInput::FCursor::GetPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 79 · function

```
FVector2D UE::PixelStreamingInput::FCursor::GetPosition() const
```

AST · строки 79–79

```
79 Возвращает Position
```

<a id="sym-465225"></a>

## UE::PixelStreamingInput::FCursor::SetPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 80 · function

```
void UE::PixelStreamingInput::FCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 80–80

```
80 Записывает в Position значение FVector2D(X, Y)
```

<a id="sym-465226"></a>

## UE::PixelStreamingInput::FCursor::SetType

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 81 · function

```
void UE::PixelStreamingInput::FCursor::SetType(const EMouseCursor::Type InNewCursor)
```

Границы Ctags · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-465227"></a>

## UE::PixelStreamingInput::FCursor::GetType

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 82 · function

```
EMouseCursor::Type UE::PixelStreamingInput::FCursor::GetType() const
```

AST · строки 82–82

```
82 Возвращает EMouseCursor::Type::Default
```

<a id="sym-465228"></a>

## UE::PixelStreamingInput::FCursor::GetSize

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 83 · function

```
void UE::PixelStreamingInput::FCursor::GetSize(int32 & Width,int32 & Height) const
```

Границы Ctags · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-465229"></a>

## UE::PixelStreamingInput::FCursor::Show

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 84 · function

```
void UE::PixelStreamingInput::FCursor::Show(bool bShow)
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-465230"></a>

## UE::PixelStreamingInput::FCursor::Lock

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 85 · function

```
void UE::PixelStreamingInput::FCursor::Lock(const RECT * const Bounds)
```

Границы Ctags · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-465231"></a>

## UE::PixelStreamingInput::FCursor::SetTypeShape

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/ApplicationWrapper.h, строка 86 · function

```
void UE::PixelStreamingInput::FCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

Границы Ctags · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-465232"></a>

## UPixelStreamingSettings::UPixelStreamingSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/EditorPixelStreamingSettings.cpp, строка 5 · function

```
UPixelStreamingSettings::UPixelStreamingSettings(const FObjectInitializer & ObjectInitlaizer)
```

AST · строки 5–8

```
6 Инициализирует — : Super(ObjectInitlaizer)
7 Пустое тело функции.
```

<a id="sym-465233"></a>

## UPixelStreamingSettings::GetCategoryName

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/EditorPixelStreamingSettings.cpp, строка 10 · function

```
FName UPixelStreamingSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("Plugins")
```

<a id="sym-465234"></a>

## UPixelStreamingSettings::GetSectionText

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/EditorPixelStreamingSettings.cpp, строка 16 · function

```
FText UPixelStreamingSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "PixelStreamingPlugin", "PixelStreamingSettingsSection", "PixelStreaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает NSLOCTEXT("PixelStreamingPlugin", "PixelStreamingSettingsSection", "PixelStreaming")
```

<a id="sym-465235"></a>

## UPixelStreamingSettings::PostEditChangeProperty

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/EditorPixelStreamingSettings.cpp, строка 23 · function

```
void UPixelStreamingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-465236"></a>

## UE::PixelStreamingInput::TPayloadNoParam::TPayloadNoParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 13 · function

```
UE::PixelStreamingInput::TPayloadNoParam::TPayloadNoParam()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-465237"></a>

## UE::PixelStreamingInput::TPayloadNoParam::TPayloadNoParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 17 · function

```
UE::PixelStreamingInput::TPayloadNoParam::TPayloadNoParam(FArchive & Ar)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-465238"></a>

## UE::PixelStreamingInput::TPayloadNoParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 21 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadNoParam::AsData()
```

AST · строки 21–25

```
23 Объявляет — FBufferArchive MemAr;
24 Возвращает MoveTemp(MemAr)
```

<a id="sym-465239"></a>

## UE::PixelStreamingInput::TPayloadOneParam::TPayloadOneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 33 · function

```
UE::PixelStreamingInput::TPayloadOneParam::TPayloadOneParam(FArchive & Ar)
```

AST · строки 33–37

```
35 Записывает в Param1 значение ParamOneType()
36 Операция — Ar << Param1
```

<a id="sym-465240"></a>

## UE::PixelStreamingInput::TPayloadOneParam::TPayloadOneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 39 · function

```
UE::PixelStreamingInput::TPayloadOneParam::TPayloadOneParam(ParamOneType InParam1)
```

Выполняет присваивание Param1 из InParam1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Param1 значение InParam1
```

<a id="sym-465241"></a>

## UE::PixelStreamingInput::TPayloadOneParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 44 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadOneParam::AsData()
```

AST · строки 44–49

```
46 Объявляет — FBufferArchive MemAr;
47 Операция — MemAr << Param1
48 Возвращает MoveTemp(MemAr)
```

<a id="sym-465242"></a>

## UE::PixelStreamingInput::TPayloadTwoParam::TPayloadTwoParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 58 · function

```
UE::PixelStreamingInput::TPayloadTwoParam::TPayloadTwoParam(FArchive & Ar)
```

AST · строки 58–64

```
60 Записывает в Param1 значение ParamOneType()
61 Записывает в Param2 значение ParamTwoType()
62 Операция — Ar << Param1
63 Операция — Ar << Param2
```

<a id="sym-465243"></a>

## UE::PixelStreamingInput::TPayloadTwoParam::TPayloadTwoParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 66 · function

```
UE::PixelStreamingInput::TPayloadTwoParam::TPayloadTwoParam(ParamOneType InParam1,ParamTwoType InParam2)
```

AST · строки 66–70

```
68 Записывает в Param1 значение InParam1
69 Записывает в Param2 значение InParam2
```

<a id="sym-465244"></a>

## UE::PixelStreamingInput::TPayloadTwoParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 72 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadTwoParam::AsData()
```

AST · строки 72–77

```
74 Объявляет — FBufferArchive MemAr;
75 Операция — MemAr << Param1 << Param2
76 Возвращает MoveTemp(MemAr)
```

<a id="sym-465245"></a>

## UE::PixelStreamingInput::TPayloadThreeParam::TPayloadThreeParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 87 · function

```
UE::PixelStreamingInput::TPayloadThreeParam::TPayloadThreeParam(FArchive & Ar)
```

AST · строки 87–95

```
89 Записывает в Param1 значение ParamOneType()
90 Записывает в Param2 значение ParamTwoType()
91 Записывает в Param3 значение ParamThreeType()
92 Операция — Ar << Param1
93 Операция — Ar << Param2
94 Операция — Ar << Param3
```

<a id="sym-465246"></a>

## UE::PixelStreamingInput::TPayloadThreeParam::TPayloadThreeParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 97 · function

```
UE::PixelStreamingInput::TPayloadThreeParam::TPayloadThreeParam(ParamOneType InParam1,ParamTwoType InParam2,ParamThreeType InParam3)
```

AST · строки 97–102

```
99 Записывает в Param1 значение InParam1
100 Записывает в Param2 значение InParam2
101 Записывает в Param3 значение InParam3
```

<a id="sym-465247"></a>

## UE::PixelStreamingInput::TPayloadThreeParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 104 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadThreeParam::AsData()
```

AST · строки 104–109

```
106 Объявляет — FBufferArchive MemAr;
107 Операция — MemAr << Param1 << Param2 << Param3
108 Возвращает MoveTemp(MemAr)
```

<a id="sym-465248"></a>

## UE::PixelStreamingInput::TPayloadFourParam::TPayloadFourParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 120 · function

```
UE::PixelStreamingInput::TPayloadFourParam::TPayloadFourParam(FArchive & Ar)
```

AST · строки 120–130

```
122 Записывает в Param1 значение ParamOneType()
123 Записывает в Param2 значение ParamTwoType()
124 Записывает в Param3 значение ParamThreeType()
125 Записывает в Param4 значение ParamFourType()
126 Операция — Ar << Param1
127 Операция — Ar << Param2
128 Операция — Ar << Param3
129 Операция — Ar << Param4
```

<a id="sym-465249"></a>

## UE::PixelStreamingInput::TPayloadFourParam::TPayloadFourParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 132 · function

```
UE::PixelStreamingInput::TPayloadFourParam::TPayloadFourParam(ParamOneType InParam1,ParamTwoType InParam2,ParamThreeType InParam3,ParamFourType InParam4)
```

AST · строки 132–138

```
134 Записывает в Param1 значение InParam1
135 Записывает в Param2 значение InParam2
136 Записывает в Param3 значение InParam3
137 Записывает в Param4 значение InParam4
```

<a id="sym-465250"></a>

## UE::PixelStreamingInput::TPayloadFourParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 140 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadFourParam::AsData()
```

AST · строки 140–145

```
142 Объявляет — FBufferArchive MemAr;
143 Операция — MemAr << Param1 << Param2 << Param3 << Param4
144 Возвращает MoveTemp(MemAr)
```

<a id="sym-465251"></a>

## UE::PixelStreamingInput::TPayloadFiveParam::TPayloadFiveParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 157 · function

```
UE::PixelStreamingInput::TPayloadFiveParam::TPayloadFiveParam(FArchive & Ar)
```

AST · строки 157–169

```
159 Записывает в Param1 значение ParamOneType()
160 Записывает в Param2 значение ParamTwoType()
161 Записывает в Param3 значение ParamThreeType()
162 Записывает в Param4 значение ParamFourType()
163 Записывает в Param5 значение ParamFiveType()
164 Операция — Ar << Param1
165 Операция — Ar << Param2
166 Операция — Ar << Param3
167 Операция — Ar << Param4
168 Операция — Ar << Param5
```

<a id="sym-465252"></a>

## UE::PixelStreamingInput::TPayloadFiveParam::TPayloadFiveParam

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 171 · function

```
UE::PixelStreamingInput::TPayloadFiveParam::TPayloadFiveParam(ParamOneType InParam1,ParamTwoType InParam2,ParamThreeType InParam3,ParamFourType InParam4,ParamFiveType InParam5)
```

AST · строки 171–178

```
173 Записывает в Param1 значение InParam1
174 Записывает в Param2 значение InParam2
175 Записывает в Param3 значение InParam3
176 Записывает в Param4 значение InParam4
177 Записывает в Param5 значение InParam5
```

<a id="sym-465253"></a>

## UE::PixelStreamingInput::TPayloadFiveParam::AsData

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/InputStructures.h, строка 180 · function

```
TArray<uint8> UE::PixelStreamingInput::TPayloadFiveParam::AsData()
```

AST · строки 180–185

```
182 Объявляет — FBufferArchive MemAr;
183 Операция — MemAr << Param1 << Param2 << Param3 << Param4 << Param5
184 Возвращает MoveTemp(MemAr)
```

<a id="sym-465254"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::GetInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 10 · function

```
TSharedPtr<FPixelStreamingInputDevice> UE::PixelStreamingInput::FPixelStreamingInputDevice::GetInputDevice()
```

AST · строки 10–23

```
12 Если (InputDevice)
14   Возвращает InputDevice
17 Объявляет — TSharedPtr<FPixelStreamingInputDevice> Device = TSharedPtr<FPixelStreamingInputDevice>(new FPixelStreamingInputDevice());
18 Если (Device)
20   Записывает в InputDevice значение Device
22 Возвращает InputDevice
```

<a id="sym-465255"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::FPixelStreamingInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 25 · function

```
UE::PixelStreamingInput::FPixelStreamingInputDevice::FPixelStreamingInputDevice()
```

AST · строки 25–29

```
28 Вызывает FSlateApplication::Get().OnPreTick().AddRaw(this, &FPixelStreamingInputDevice::Tick)
```

<a id="sym-465256"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::AddInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 31 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::AddInputHandler(TSharedPtr<IPixelStreamingInputHandler> InputHandler)
```

Передаёт управление InputHandlers.Add с аргументами InputHandler. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает InputHandlers.Add(InputHandler)
```

<a id="sym-465257"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 36 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::Tick(float DeltaTime)
```

AST · строки 36–45

```
38 Перебор — for (TWeakPtr<IPixelStreamingInputHandler> WeakHandler : InputHandlers)
40   Если (TSharedPtr<IPixelStreamingInputHandler> Handler = WeakHandler.Pin())
42     Вызывает Handler->Tick(DeltaTime)
```

<a id="sym-465258"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 47 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InTargetHandler)
```

AST · строки 47–56

```
49 Перебор — for (TWeakPtr<IPixelStreamingInputHandler> WeakHandler : InputHandlers)
51   Если (TSharedPtr<IPixelStreamingInputHandler> Handler = WeakHandler.Pin())
53     Вызывает Handler->SetMessageHandler(InTargetHandler)
```

<a id="sym-465259"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::Exec

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 58 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 58–69

```
60 Объявляет — bool bRetVal = true;
61 Перебор — for (TWeakPtr<IPixelStreamingInputHandler> WeakHandler : InputHandlers)
63   Если (TSharedPtr<IPixelStreamingInputHandler> Handler = WeakHandler.Pin())
65     Обновляет bRetVal операцией &= с Handler->Exec(InWorld, Cmd, Ar)
68 Возвращает bRetVal
```

<a id="sym-465260"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 71 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 71–80

```
73 Перебор — for (TWeakPtr<IPixelStreamingInputHandler> WeakHandler : InputHandlers)
75   Если (TSharedPtr<IPixelStreamingInputHandler> Handler = WeakHandler.Pin())
77     Вызывает Handler->SetChannelValue(ControllerId, ChannelType, Value)
```

<a id="sym-465261"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValues

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 82 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 82–91

```
84 Перебор — for (TWeakPtr<IPixelStreamingInputHandler> WeakHandler : InputHandlers)
86   Если (TSharedPtr<IPixelStreamingInputHandler> Handler = WeakHandler.Pin())
88     Вызывает Handler->SetChannelValues(ControllerId, Values)
```

<a id="sym-465262"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 93 · function

```
uint8 UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerConnected()
```

AST · строки 93–103

```
95 Объявляет — uint8 NextControllerId = 0;
96 Цикл с условием — while (ConnectedControllers.Contains(NextControllerId))
98   Операция — NextControllerId++
101 Вызывает ConnectedControllers.Add(NextControllerId)
102 Возвращает NextControllerId
```

<a id="sym-465263"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.cpp, строка 105 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerDisconnected(uint8 DeleteControllerId)
```

Передаёт управление ConnectedControllers.Remove с аргументами DeleteControllerId. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает ConnectedControllers.Remove(DeleteControllerId)
```

<a id="sym-465264"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 17 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0466.md#sym-465257)

<a id="sym-465265"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SendControllerEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 19 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SendControllerEvents()
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-465266"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 22 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465258)

Комментарий исходника

```
Set which MessageHandler will route input
```

<a id="sym-465267"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::Exec

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 25 · prototype

```
bool UE::PixelStreamingInput::FPixelStreamingInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465259)

Комментарий исходника

```
Exec handler to allow console commands to be passed through for debugging
```

<a id="sym-465268"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 26 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0466.md#sym-465260)

<a id="sym-465269"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValues

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 27 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-0466.md#sym-465261)

<a id="sym-465270"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::AddInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 29 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::AddInputHandler(TSharedPtr<IPixelStreamingInputHandler> InputHandler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465256)

<a id="sym-465271"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 30 · prototype

```
uint8 UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerConnected()
```

[Разбор связанной реализации](symbols-0466.md#sym-465262)

<a id="sym-465272"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 31 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputDevice::OnControllerDisconnected(uint8 DeleteControllerId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465263)

<a id="sym-465273"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::GetInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 33 · prototype

```
TSharedPtr<FPixelStreamingInputDevice> UE::PixelStreamingInput::FPixelStreamingInputDevice::GetInputDevice()
```

[Разбор связанной реализации](symbols-0466.md#sym-465254)

<a id="sym-465274"></a>

## UE::PixelStreamingInput::FPixelStreamingInputDevice::FPixelStreamingInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputDevice.h, строка 36 · prototype

```
UE::PixelStreamingInput::FPixelStreamingInputDevice::FPixelStreamingInputDevice()
```

[Разбор связанной реализации](symbols-0466.md#sym-465255)

<a id="sym-465275"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 33 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingInputHandler,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-465276"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingInputHandler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-465277"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 44 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler(TSharedPtr<FPixelStreamingApplicationWrapper> InApplicationWrapper,const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

AST · строки 44–183

```
45 Инициализирует — : TargetViewport(nullptr) , NumActiveTouches(0) , bIsMouseActive(false) , MessageHandler(InTargetHandler) , PixelStreamerApplicationWrapper(InApplicationWrapper)
52 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
54 Вызывает RegisterMessageHandler("KeyPress", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyChar(Ar); })
55 Вызывает RegisterMessageHandler("KeyUp", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyUp(Ar); })
56 Вызывает RegisterMessageHandler("KeyDown", [this](FString SourceId, FMemoryReader Ar) { HandleOnKeyDown(Ar); })
58 Вызывает RegisterMessageHandler("TouchStart", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchStarted(Ar); })
59 Вызывает RegisterMessageHandler("TouchMove", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchMoved(Ar); })
60 Вызывает RegisterMessageHandler("TouchEnd", [this](FString SourceId, FMemoryReader Ar) { HandleOnTouchEnded(Ar); })
62 Вызывает RegisterMessageHandler("GamepadConnected", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerConnected(Ar); })
63 Вызывает RegisterMessageHandler("GamepadAnalog", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerAnalog(Ar); })
64 Вызывает RegisterMessageHandler("GamepadButtonPressed", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerButtonPressed(Ar); })
65 Вызывает RegisterMessageHandler("GamepadButtonReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerButtonReleased(Ar); })
66 Вызывает RegisterMessageHandler("GamepadDisconnected", [this](FString SourceId, FMemoryReader Ar) { HandleOnControllerDisconnected(Ar); })
68 Вызывает RegisterMessageHandler("MouseEnter", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseEnter(Ar); })
69 Вызывает RegisterMessageHandler("MouseLeave", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseLeave(Ar); })
70 Вызывает RegisterMessageHandler("MouseUp", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseUp(Ar); })
71 Вызывает RegisterMessageHandler("MouseDown", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseDown(Ar); })
72 Вызывает RegisterMessageHandler("MouseMove", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseMove(Ar); })
73 Вызывает RegisterMessageHandler("MouseWheel", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseWheel(Ar); })
74 Вызывает RegisterMessageHandler("MouseDouble", [this](FString SourceId, FMemoryReader Ar) { HandleOnMouseDoubleClick(Ar); })
76 Вызывает RegisterMessageHandler("XREyeViews", [this](FString SourceId, FMemoryReader Ar) { HandleOnXREyeViews(Ar); })
77 Вызывает RegisterMessageHandler("XRHMDTransform", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRHMDTransform(Ar); })
78 Вызывает RegisterMessageHandler("XRControllerTransform", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRControllerTransform(Ar); })
79 Вызывает RegisterMessageHandler("XRButtonPressed", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonPressed(Ar); })
80 Вызывает RegisterMessageHandler("XRButtonTouched", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonTouched(Ar); })
81 Вызывает RegisterMessageHandler("XRButtonTouchReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonTouchReleased(Ar); })
82 Вызывает RegisterMessageHandler("XRButtonReleased", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRButtonReleased(Ar); })
83 Вызывает RegisterMessageHandler("XRAnalog", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRAnalog(Ar); })
84 Вызывает RegisterMessageHandler("XRSystem", [this](FString SourceId, FMemoryReader Ar) { HandleOnXRSystem(Ar); })
86 Вызывает RegisterMessageHandler("Command", [this](FString SourceId, FMemoryReader Ar) { HandleOnCommand(SourceId, Ar); })
87 Вызывает RegisterMessageHandler("UIInteraction", [this](FString SourceId, FMemoryReader Ar) { HandleUIInteraction(Ar); })
88 Вызывает RegisterMessageHandler("TextboxEntry", [this](FString SourceId, FMemoryReader Ar) { HandleOnTextboxEntry(Ar); })
94 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 0, Action::Click), EKeys::Vive_Left_Trigger_Click)
95 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 0, Action::Axis), EKeys::Vive_Left_Trigger_Axis)
96 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 1, Action::Click), EKeys::Vive_Left_Grip_Click)
97 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 2, Action::Click), EKeys::Vive_Left_Trackpad_Click)
98 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 2, Action::Touch), EKeys::Vive_Left_Trackpad_Touch)
100 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 0, Action::X), EKeys::Vive_Left_Trackpad_X)
101 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Left, 1, Action::Y), EKeys::Vive_Left_Trackpad_Y)
104 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 0, Action::Click), EKeys::Vive_Right_Trigger_Click)
105 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 0, Action::Axis), EKeys::Vive_Right_Trigger_Axis)
106 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 1, Action::Click), EKeys::Vive_Right_Grip_Click)
107 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 2, Action::Click), EKeys::Vive_Right_Trackpad_Click)
108 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 2, Action::Touch), EKeys::Vive_Right_Trackpad_Touch)
110 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 0, Action::X), EKeys::Vive_Right_Trackpad_X)
111 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::HTCVive, EControllerHand::Right, 1, Action::Y), EKeys::Vive_Right_Trackpad_Y)
115 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 0, Action::Click), EKeys::OculusTouch_Left_Trigger_Click)
116 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 0, Action::Axis), EKeys::OculusTouch_Left_Trigger_Axis)
117 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 0, Action::Touch), EKeys::OculusTouch_Left_Trigger_Touch)
118 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 1, Action::Click), EKeys::OculusTouch_Left_Grip_Click)
119 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 1, Action::Axis), EKeys::OculusTouch_Left_Grip_Axis)
122 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 3, Action::Click), EKeys::OculusTouch_Left_Thumbstick_Click)
123 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 3, Action::Touch), EKeys::OculusTouch_Left_Thumbstick_Touch)
124 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 4, Action::Click), EKeys::OculusTouch_Left_X_Click)
125 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 4, Action::Touch), EKeys::OculusTouch_Left_X_Touch)
126 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 5, Action::Click), EKeys::OculusTouch_Left_Y_Click)
127 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 5, Action::Touch), EKeys::OculusTouch_Left_Y_Touch)
132 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 2, Action::X), EKeys::OculusTouch_Left_Thumbstick_X)
133 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Left, 3, Action::Y), EKeys::OculusTouch_Left_Thumbstick_Y)
137 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 0, Action::Click), EKeys::OculusTouch_Right_Trigger_Click)
138 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 0, Action::Axis), EKeys::OculusTouch_Right_Trigger_Axis)
139 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 0, Action::Touch), EKeys::OculusTouch_Right_Trigger_Touch)
140 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 1, Action::Click), EKeys::OculusTouch_Right_Grip_Click)
141 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 1, Action::Axis), EKeys::OculusTouch_Right_Grip_Axis)
144 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 3, Action::Click), EKeys::OculusTouch_Right_Thumbstick_Click)
145 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 3, Action::Touch), EKeys::OculusTouch_Right_Thumbstick_Touch)
146 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 4, Action::Click), EKeys::OculusTouch_Right_A_Click)
147 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 4, Action::Touch), EKeys::OculusTouch_Right_A_Touch)
148 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 5, Action::Click), EKeys::OculusTouch_Right_B_Click)
149 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 5, Action::Touch), EKeys::OculusTouch_Right_B_Touch)
154 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 2, Action::X), EKeys::OculusTouch_Right_Thumbstick_X)
155 Вызывает FPixelStreamingInputConverter::XRInputToFKey.Add(MakeTuple(XRSystem::Quest, EControllerHand::Right, 3, Action::Y), EKeys::OculusTouch_Right_Thumbstick_Y)
158 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(1, Action::Axis), EKeys::Gamepad_LeftX)
159 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(2, Action::Axis), EKeys::Gamepad_LeftY)
160 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(3, Action::Axis), EKeys::Gamepad_RightX)
161 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(4, Action::Axis), EKeys::Gamepad_RightY)
162 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(5, Action::Axis), EKeys::Gamepad_LeftTriggerAxis)
163 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(6, Action::Axis), EKeys::Gamepad_RightTriggerAxis)
165 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(0, Action::Click), EKeys::Gamepad_FaceButton_Bottom)
166 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(1, Action::Click), EKeys::Gamepad_FaceButton_Right)
167 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(2, Action::Click), EKeys::Gamepad_FaceButton_Left)
168 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(3, Action::Click), EKeys::Gamepad_FaceButton_Top)
169 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(4, Action::Click), EKeys::Gamepad_LeftShoulder)
170 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(5, Action::Click), EKeys::Gamepad_RightShoulder)
171 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(6, Action::Click), EKeys::Gamepad_LeftTrigger)
172 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(7, Action::Click), EKeys::Gamepad_RightTrigger)
173 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(8, Action::Click), EKeys::Gamepad_Special_Left)
174 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(9, Action::Click), EKeys::Gamepad_Special_Right)
175 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(10, Action::Click), EKeys::Gamepad_LeftThumbstick)
176 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(11, Action::Click), EKeys::Gamepad_RightThumbstick)
177 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(12, Action::Click), EKeys::Gamepad_DPad_Up)
178 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(13, Action::Click), EKeys::Gamepad_DPad_Down)
179 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(14, Action::Click), EKeys::Gamepad_DPad_Left)
180 Вызывает FPixelStreamingInputConverter::GamepadInputToFKey.Add(MakeTuple(15, Action::Click), EKeys::Gamepad_DPad_Right)
182 Вызывает PopulateDefaultCommandHandlers()
```

<a id="sym-465278"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200102

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 54 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200102(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Вызывает HandleOnKeyChar(Ar)
```

<a id="sym-465279"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200202

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 55 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200202(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Вызывает HandleOnKeyUp(Ar)
```

<a id="sym-465280"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200302

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 56 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200302(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Вызывает HandleOnKeyDown(Ar)
```

<a id="sym-465281"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200402

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 58 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200402(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this]
58 Вызывает HandleOnTouchStarted(Ar)
```

<a id="sym-465282"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200502

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 59 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200502(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает HandleOnTouchMoved(Ar)
```

<a id="sym-465283"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200602

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 60 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200602(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает HandleOnTouchEnded(Ar)
```

<a id="sym-465284"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200702

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 62 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200702(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Вызывает HandleOnControllerConnected(Ar)
```

<a id="sym-465285"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200802

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 63 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200802(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Вызывает HandleOnControllerAnalog(Ar)
```

<a id="sym-465286"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200902

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 64 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200902(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Вызывает HandleOnControllerButtonPressed(Ar)
```

<a id="sym-465287"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200a02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 65 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200a02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает HandleOnControllerButtonReleased(Ar)
```

<a id="sym-465288"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200b02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 66 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200b02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Вызывает HandleOnControllerDisconnected(Ar)
```

<a id="sym-465289"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200c02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 68 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200c02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Вызывает HandleOnMouseEnter(Ar)
```

<a id="sym-465290"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200d02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 69 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200d02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [this]
69 Вызывает HandleOnMouseLeave(Ar)
```

<a id="sym-465291"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200e02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 70 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200e02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Вызывает HandleOnMouseUp(Ar)
```

<a id="sym-465292"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200f02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 71 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb200f02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Вызывает HandleOnMouseDown(Ar)
```

<a id="sym-465293"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201002

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 72 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201002(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Вызывает HandleOnMouseMove(Ar)
```

<a id="sym-465294"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201102

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 73 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201102(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Вызывает HandleOnMouseWheel(Ar)
```

<a id="sym-465295"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201202

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 74 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201202(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Вызывает HandleOnMouseDoubleClick(Ar)
```

<a id="sym-465296"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201302

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 76 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201302(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Вызывает HandleOnXREyeViews(Ar)
```

<a id="sym-465297"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201402

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 77 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201402(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Вызывает HandleOnXRHMDTransform(Ar)
```

<a id="sym-465298"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201502

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 78 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201502(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Вызывает HandleOnXRControllerTransform(Ar)
```

<a id="sym-465299"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201602

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 79 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201602(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Вызывает HandleOnXRButtonPressed(Ar)
```

<a id="sym-465300"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201702

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 80 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201702(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Вызывает HandleOnXRButtonTouched(Ar)
```

<a id="sym-465301"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201802

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 81 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201802(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this]
81 Вызывает HandleOnXRButtonTouchReleased(Ar)
```

<a id="sym-465302"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201902

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 82 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201902(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [this]
82 Вызывает HandleOnXRButtonReleased(Ar)
```

<a id="sym-465303"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201a02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 83 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201a02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Вызывает HandleOnXRAnalog(Ar)
```

<a id="sym-465304"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201b02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 84 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201b02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Вызывает HandleOnXRSystem(Ar)
```

<a id="sym-465305"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201c02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 86 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201c02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Вызывает HandleOnCommand(SourceId, Ar)
```

<a id="sym-465306"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201d02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 87 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201d02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Вызывает HandleUIInteraction(Ar)
```

<a id="sym-465307"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201e02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 88 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler::__anon2e8ebb201e02(FString SourceId, FMemoryReader Ar)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Вызывает HandleOnTextboxEntry(Ar)
```

<a id="sym-465308"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::~FPixelStreamingInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 185 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::~FPixelStreamingInputHandler()
```

AST · строки 185–187

```
186 Пустое тело функции.
```

<a id="sym-465309"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::RegisterMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 189 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::RegisterMessageHandler(const FString & MessageType,const MessageHandlerFn & Handler)
```

AST · строки 189–192

```
191 Вызывает DispatchTable.Add(FPixelStreamingInputProtocol::ToStreamerProtocol.Find(MessageType)->GetID(), Handler)
```

<a id="sym-465310"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 194 · function

```
IPixelStreamingInputHandler::MessageHandlerFn UE::PixelStreamingInput::FPixelStreamingInputHandler::FindMessageHandler(const FString & MessageType)
```

AST · строки 194–197

```
196 Возвращает DispatchTable.FindRef(FPixelStreamingInputProtocol::ToStreamerProtocol.Find(MessageType)->GetID())
```

<a id="sym-465311"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetMotionControllerDeviceTypeName

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 199 · function

```
FName UE::PixelStreamingInput::FPixelStreamingInputHandler::GetMotionControllerDeviceTypeName() const
```

AST · строки 199–202

```
201 Возвращает FName(TEXT("PixelStreamingXRController"))
```

<a id="sym-465312"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerOrientationAndPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 204 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

AST · строки 204–220

```
206 Если (FPixelStreamingHMD* HMD = IPixelStreamingHMDModule::Get().GetPixelStreamingHMD(); (HMD == nullptr || ControllerIndex == INDEX_NONE))
208   Возвращает false
211 Объявляет — EControllerHand DeviceHand;
212 Если (GetHandEnumForSourceName(MotionSource, DeviceHand))
214   Объявляет — FPixelStreamingXRController Controller = XRControllers.FindRef(DeviceHand);
215   Записывает в OutOrientation значение Controller.Transform.Rotator()
216   Записывает в OutPosition значение Controller.Transform.GetTranslation()
217   Возвращает true
219 Возвращает false
```

<a id="sym-465313"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerTrackingStatus

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 222 · function

```
ETrackingStatus UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 222–231

```
224 Объявляет — EControllerHand DeviceHand;
225 Если (GetHandEnumForSourceName(MotionSource, DeviceHand))
227   Объявляет — const FPixelStreamingXRController* Controller = XRControllers.Find(DeviceHand);
228   Возвращает (Controller != nullptr) ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
230 Возвращает ETrackingStatus::NotTracked
```

<a id="sym-465314"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::EnumerateSources

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 233 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

AST · строки 233–242

```
235 Вызывает SourcesOut.Add(FName(TEXT("AnyHand")))
236 Вызывает SourcesOut.Add(FName(TEXT("Left")))
237 Вызывает SourcesOut.Add(FName(TEXT("Right")))
238 Вызывает SourcesOut.Add(FName(TEXT("LeftGrip")))
239 Вызывает SourcesOut.Add(FName(TEXT("RightGrip")))
240 Вызывает SourcesOut.Add(FName(TEXT("LeftAim")))
241 Вызывает SourcesOut.Add(FName(TEXT("RightAim")))
```

<a id="sym-465315"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 244 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::Tick(const float InDeltaTime)
```

AST · строки 244–280

```
246 Ветка препроцессора — #if WITH_EDITOR
263   Если (UE::IsSavingPackage())
265     Завершает вызов без значения
269 Вызывает TouchIndicesProcessedThisFrame.Reset()
271 Объявляет — FMessage Message;
272 Цикл с условием — while (Messages.Dequeue(Message))
274   Объявляет — FMemoryReader Ar(Message.Data);
275   Вызывает (*Message.Handler)(Message.SourceId, Ar)
278 Вызывает ProcessLatestAnalogInputFromThisTick()
279 Вызывает BroadcastActiveTouchMoveEvents()
```

<a id="sym-465316"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 282 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::OnMessage(FString SourceId,TArray<uint8> Buffer)
```

AST · строки 282–303

```
284 Объявляет — uint8 MessageType = Buffer[0];
287 Вызывает Buffer.RemoveAt(0)
289 Объявляет — TFunction<void(FString, FMemoryReader)>* Handler = DispatchTable.Find(MessageType);
290 Если (Handler != nullptr)
292   Объявляет — FMessage Message = { SourceId, // Who sent this message Handler, // The function to call Buffer // The message data };
297   Вызывает Messages.Enqueue(Message)
299 Иначе
301   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Warning, "No handler registered for message with id %d", MessageType)
```

<a id="sym-465317"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 305 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetWindow(TWeakPtr<SWindow> InWindow)
```

AST · строки 305–309

```
307 Записывает в TargetWindow значение InWindow
308 Вызывает PixelStreamerApplicationWrapper->SetTargetWindow(InWindow)
```

<a id="sym-465318"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 311 · function

```
TWeakPtr<SWindow> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetWindow()
```

AST · строки 311–314

```
313 Возвращает TargetWindow
```

<a id="sym-465319"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 316 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetScreenRect(TWeakPtr<FIntRect> InScreenRect)
```

Выполняет присваивание TargetScreenRect из InScreenRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–319

```
318 Записывает в TargetScreenRect значение InScreenRect
```

<a id="sym-465320"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 321 · function

```
TWeakPtr<FIntRect> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetScreenRect()
```

AST · строки 321–324

```
323 Возвращает TargetScreenRect
```

<a id="sym-465321"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 326 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetViewport(TWeakPtr<SViewport> InViewport)
```

Выполняет присваивание TargetViewport из InViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в TargetViewport значение InViewport
```

<a id="sym-465322"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 331 · function

```
TWeakPtr<SViewport> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetViewport()
```

AST · строки 331–334

```
333 Возвращает TargetViewport
```

<a id="sym-465323"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 336 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InTargetHandler)
```

Выполняет присваивание MessageHandler из InTargetHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в MessageHandler значение InTargetHandler
```

<a id="sym-465324"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::Exec

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 341 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат GEngine->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает GEngine->Exec(InWorld, Cmd, Ar)
```

<a id="sym-465325"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 346 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 346–349

```
347 Пустое тело функции.
```

<a id="sym-465326"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValues

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 351 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 351–354

```
352 Пустое тело функции.
```

<a id="sym-465327"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyChar

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 356 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyChar(FMemoryReader Ar)
```

AST · строки 356–363

```
358 Объявляет — TPayloadOneParam<TCHAR> Payload(Ar);
359 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "KEY_PRESSED: Character = '%c'", Payload.Param1)
362 Вызывает MessageHandler->OnKeyChar(Payload.Param1, false)
```

<a id="sym-465328"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyDown

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 365 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyDown(FMemoryReader Ar)
```

AST · строки 365–382

```
367 Объявляет — TPayloadTwoParam<uint8, uint8> Payload(Ar);
369 Объявляет — bool bIsRepeat = Payload.Param2 != 0;
370 Объявляет — const FKey* AgnosticKey = JavaScriptKeyCodeToFKey[Payload.Param1];
371 Если (FilterKey(*AgnosticKey))
373   Объявляет — const uint32* KeyPtr;
374   Объявляет — const uint32* CharacterPtr;
375   Вызывает FInputKeyManager::Get().GetCodesFromKey(*AgnosticKey, KeyPtr, CharacterPtr)
376   Объявляет — uint32 Key = KeyPtr ? *KeyPtr : 0;
377   Объявляет — uint32 Character = CharacterPtr ? *CharacterPtr : 0;
379   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "KEY_DOWN: Key = %d; Character = %d; IsRepeat = %ls", Key, Character, bIsRepeat ? TEXT("True") : TEXT("False"))
380   Вызывает MessageHandler->OnKeyDown((int32)Key, (int32)Character, bIsRepeat)
```

<a id="sym-465329"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyUp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 384 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyUp(FMemoryReader Ar)
```

AST · строки 384–399

```
386 Объявляет — TPayloadOneParam<uint8> Payload(Ar);
387 Объявляет — const FKey* AgnosticKey = JavaScriptKeyCodeToFKey[Payload.Param1];
388 Если (FilterKey(*AgnosticKey))
390   Объявляет — const uint32* KeyPtr;
391   Объявляет — const uint32* CharacterPtr;
392   Вызывает FInputKeyManager::Get().GetCodesFromKey(*AgnosticKey, KeyPtr, CharacterPtr)
393   Объявляет — uint32 Key = KeyPtr ? *KeyPtr : 0;
394   Объявляет — uint32 Character = CharacterPtr ? *CharacterPtr : 0;
396   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "KEY_UP: Key = %d; Character = %d", Key, Character)
397   Вызывает MessageHandler->OnKeyUp((int32)Key, (int32)Character, false)
```

<a id="sym-465330"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchStarted

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 401 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchStarted(FMemoryReader Ar)
```

AST · строки 401–460

```
403 Объявляет — TPayloadOneParam<uint8> Payload(Ar);
405 Объявляет — uint8 NumTouches = Payload.Param1;
406 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
409   Объявляет — TPayloadFiveParam<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
411   Если (Touch.Param5 != 0)
414     Объявляет — FVector2D TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Param1 / uint16_MAX, Touch.Param2 / uint16_MAX));
415     Объявляет — const int32 TouchIndex = Touch.Param3;
416     Объявляет — const float TouchForce = Touch.Param4 / 255.0f;
417     Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "TOUCH_START: TouchIndex = %d; Pos = (%d, %d); CursorPos = (%d, %d); Force = %.3f", TouchIndex, Touch.Param1, Touch.Param2, static_cast<int>(TouchLocation.X), static_cast<int>(TouchLocation.Y), TouchForce)
419     Если (InputType == EPixelStreamingInputType::RouteToWidget)
422       Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(TouchLocation);
424       Если (WidgetPath.IsValid())
426         Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
427         Объявляет — FPointerEvent PointerEvent(0, TouchIndex, TouchLocation, TouchLocation, TouchForce, true);
428         Вызывает FSlateApplication::Get().RoutePointerDownEvent(WidgetPath, PointerEvent)
431     Иначе
431       Если (InputType == EPixelStreamingInputType::RouteToWindow)
433         Если (NumActiveTouches == 0 && !bIsMouseActive)
435           Вызывает FSlateApplication::Get().OnCursorSet()
437           Вызывает FSlateApplication::Get().ProcessApplicationActivationEvent(true)
439           Объявляет — FVector2D OldCursorLocation = PixelStreamerApplicationWrapper->WrappedApplication->Cursor->GetPosition();
440           Вызывает PixelStreamerApplicationWrapper->Cursor->SetPosition(OldCursorLocation.X, OldCursorLocation.Y)
441           Вызывает FSlateApplication::Get().OverridePlatformApplication(PixelStreamerApplicationWrapper)
447         Объявляет — TSharedPtr<FSlateUser> User = FSlateApplication::Get().GetCursorUser();
448         Вызывает User->SetCursorPosition(TouchLocation)
449         Вызывает PixelStreamerApplicationWrapper->Cursor->SetPosition(TouchLocation.X, TouchLocation.Y)
450         Вызывает PixelStreamerApplicationWrapper->WrappedApplication->Cursor->SetPosition(TouchLocation.X, TouchLocation.Y)
452         Вызывает MessageHandler->OnTouchStarted(PixelStreamerApplicationWrapper->GetWindowUnderCursor(), TouchLocation, TouchForce, TouchIndex, 0)
455     Операция — NumActiveTouches++
459 Вызывает FindFocusedWidget()
```

<a id="sym-465331"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchMoved

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 462 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchMoved(FMemoryReader Ar)
```

AST · строки 462–507

```
464 Объявляет — TPayloadOneParam<uint8> Payload(Ar);
466 Объявляет — uint8 NumTouches = Payload.Param1;
467 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
470   Объявляет — TPayloadFiveParam<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
472   Если (Touch.Param5 != 0)
475     Объявляет — FVector2D TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Param1 / uint16_MAX, Touch.Param2 / uint16_MAX));
476     Объявляет — const int32 TouchIndex = Touch.Param3;
477     Объявляет — const float TouchForce = Touch.Param4 / 255.0f;
478     Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "TOUCH_MOVE: TouchIndex = %d; Pos = (%d, %d); CursorPos = (%d, %d); Force = %.3f", TouchIndex, Touch.Param1, Touch.Param2, static_cast<int>(TouchLocation.X), static_cast<int>(TouchLocation.Y), TouchForce)
480     Объявляет — FCachedTouchEvent& TouchEvent = CachedTouchEvents.FindOrAdd(TouchIndex);
481     Записывает в TouchEvent.Force значение TouchForce
482     Записывает в TouchEvent.ControllerIndex значение 0
484     Если (InputType == EPixelStreamingInputType::RouteToWidget)
487       Записывает в TouchEvent.Location значение TouchLocation
488       Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(TouchLocation);
490       Если (WidgetPath.IsValid())
492         Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
493         Объявляет — FPointerEvent PointerEvent(0, TouchIndex, TouchLocation, LastTouchLocation, TouchForce, true);
494         Вызывает FSlateApplication::Get().RoutePointerMoveEvent(WidgetPath, PointerEvent, false)
497       Записывает в LastTouchLocation значение TouchLocation
499     Иначе
499       Если (InputType == EPixelStreamingInputType::RouteToWindow)
501         Записывает в TouchEvent.Location значение TouchLocation
502         Вызывает MessageHandler->OnTouchMoved(TouchEvent.Location, TouchEvent.Force, TouchIndex, TouchEvent.ControllerIndex)
504     Вызывает TouchIndicesProcessedThisFrame.Add(TouchIndex)
```

<a id="sym-465332"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchEnded

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 509 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchEnded(FMemoryReader Ar)
```

AST · строки 509–559

```
511 Объявляет — TPayloadOneParam<uint8> Payload(Ar);
512 Объявляет — uint8 NumTouches = Payload.Param1;
513 Цикл — for (uint8 TouchIdx = 0; TouchIdx < NumTouches; TouchIdx++)
516   Объявляет — TPayloadFiveParam<uint16, uint16, uint8, uint8, uint8> Touch(Ar);
522   Объявляет — FVector2D TouchLocation = ConvertFromNormalizedScreenLocation(FVector2D(Touch.Param1 / uint16_MAX, Touch.Param2 / uint16_MAX));
523   Объявляет — const int32 TouchIndex = Touch.Param3;
524   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "TOUCH_END: TouchIndex = %d; Pos = (%d, %d); CursorPos = (%d, %d)", Touch.Param3, Touch.Param1, Touch.Param2, static_cast<int>(TouchLocation.X), static_cast<int>(TouchLocation.Y))
526   Если (InputType == EPixelStreamingInputType::RouteToWidget)
529     Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(TouchLocation);
531     Если (WidgetPath.IsValid())
533       Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
534       Объявляет — float TouchForce = 0.0f;
535       Объявляет — FPointerEvent PointerEvent(0, TouchIndex, TouchLocation, TouchLocation, TouchForce, true);
536       Вызывает FSlateApplication::Get().RoutePointerUpEvent(WidgetPath, PointerEvent)
539   Иначе
539     Если (InputType == EPixelStreamingInputType::RouteToWindow)
541       Вызывает MessageHandler->OnTouchEnded(TouchLocation, TouchIndex, 0)
544   Вызывает CachedTouchEvents.Remove(TouchIndex)
545   Записывает в NumActiveTouches значение (NumActiveTouches > 0) ? NumActiveTouches - 1 : NumActiveTouches
553 Если (NumActiveTouches == 0 && !bIsMouseActive && InputType == EPixelStreamingInputType::RouteToWindow)
555   Объявляет — FVector2D OldCursorLocation = PixelStreamerApplicationWrapper->Cursor->GetPosition();
556   Вызывает PixelStreamerApplicationWrapper->WrappedApplication->Cursor->SetPosition(OldCursorLocation.X, OldCursorLocation.Y)
557   Вызывает FSlateApplication::Get().OverridePlatformApplication(PixelStreamerApplicationWrapper->WrappedApplication)
```

<a id="sym-465333"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 561 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerConnected(FMemoryReader Ar)
```

AST · строки 561–575

```
563 Объявляет — TSharedPtr<FPixelStreamingInputDevice> InputDevice = FPixelStreamingInputDevice::GetInputDevice();
564 Объявляет — uint8 NextControllerId = InputDevice->OnControllerConnected();
566 Объявляет — FString Descriptor = FString::Printf(TEXT("{ \"controllerId\": %d }"), NextControllerId);
568 Объявляет — FBufferArchive Buffer;
569 Операция — Buffer << Descriptor
570 Объявляет — TArray<uint8> Data(Buffer.GetData(), Buffer.Num());
572 Вызывает OnSendMessage.Broadcast("GamepadResponse", FMemoryReader(Data))
574 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "GAMEPAD_CONNECTED: ControllerId = %d", NextControllerId)
```

<a id="sym-465334"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerAnalog

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 577 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerAnalog(FMemoryReader Ar)
```

AST · строки 577–598

```
579 Объявляет — const TPayloadThreeParam<uint8, uint8, double> Payload(Ar);
580 Объявляет — const FInputDeviceId ControllerId = FInputDeviceId::CreateFromInternalId((int32)Payload.Param1);
582 Объявляет — FKeyId KeyId = Payload.Param2;
583 Объявляет — double AxisValue = Payload.Param3;
585 Объявляет — FKey* AnalogKeyPtr = FPixelStreamingInputConverter::GamepadInputToFKey.Find(MakeTuple(KeyId, Action::Axis));
586 Если (!AnalogKeyPtr)
588   Завершает вызов без значения
591 Объявляет — FAnalogValue AnalogValue;
592 Записывает в AnalogValue.Value значение AxisValue
594 Записывает в AnalogValue.bKeepUnlessZero значение (KeyId == 5 || KeyId == 6)
597 Записывает в AnalogEventsReceivedThisTick.FindOrAdd(ControllerId).FindOrAdd(AnalogKeyPtr) значение AnalogValue
```

<a id="sym-465335"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonPressed

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 600 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonPressed(FMemoryReader Ar)
```

AST · строки 600–626

```
602 Объявляет — TPayloadThreeParam<uint8, uint8, uint8> Payload(Ar);
603 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::GamepadInputToFKey.Find(MakeTuple(Payload.Param2, Action::Click));
604 Если (ButtonPtr == nullptr)
606   Завершает вызов без значения
609 Объявляет — FInputDeviceId ControllerId = FInputDeviceId::CreateFromInternalId((int32)Payload.Param1);
610 Объявляет — bool bIsRepeat = Payload.Param3 != 0;
611 Объявляет — FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser();
613 Объявляет — FKeyEvent KeyEvent( *ButtonPtr, /* InKey */ FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys(), /* InModifierKeys */ ControllerId, /* InDeviceId */ bIsRepeat, /* bInIsRepeat */ 0, /* InCharacterCode */ 0, /* InKeyCode */ // TODO (william.belcher): This user idx should be the playerId 0 /* InUserIndex*/ );
623 Вызывает FSlateApplication::Get().ProcessKeyDownEvent(KeyEvent)
625 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "GAMEPAD_PRESSED: ControllerId = %d; KeyName = %ls; IsRepeat = %ls;", ControllerId.GetId(), *ButtonPtr->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"))
```

<a id="sym-465336"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 628 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonReleased(FMemoryReader Ar)
```

AST · строки 628–653

```
630 Объявляет — TPayloadTwoParam<uint8, uint8> Payload(Ar);
631 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::GamepadInputToFKey.Find(MakeTuple(Payload.Param2, Action::Click));
632 Если (ButtonPtr == nullptr)
634   Завершает вызов без значения
637 Объявляет — FInputDeviceId ControllerId = FInputDeviceId::CreateFromInternalId((int32)Payload.Param1);
638 Объявляет — FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser();
640 Объявляет — FKeyEvent KeyEvent( *ButtonPtr, /* InKey */ FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys(), /* InModifierKeys */ ControllerId, /* InDeviceId */ false, /* bInIsRepeat */ 0, /* InCharacterCode */ 0, /* InKeyCode */ // TODO (william.belcher): This user idx should be the playerId 0 /* InUserIndex*/ );
650 Вызывает FSlateApplication::Get().ProcessKeyUpEvent(KeyEvent)
652 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "GAMEPAD_RELEASED: ControllerId = %d; KeyName = %ls;", ControllerId.GetId(), *ButtonPtr->ToString())
```

<a id="sym-465337"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 655 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerDisconnected(FMemoryReader Ar)
```

AST · строки 655–665

```
657 Объявляет — TPayloadOneParam<uint8> Payload(Ar);
659 Объявляет — uint8 DisconnectedControllerId = Payload.Param1;
661 Объявляет — TSharedPtr<FPixelStreamingInputDevice> InputDevice = FPixelStreamingInputDevice::GetInputDevice();
662 Вызывает InputDevice->OnControllerDisconnected(DisconnectedControllerId)
664 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "GAMEPAD_DISCONNECTED: ControllerId = %d", DisconnectedControllerId)
```

<a id="sym-465338"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseEnter

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 670 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseEnter(FMemoryReader Ar)
```

AST · строки 670–682

```
672 Если (NumActiveTouches == 0 && !bIsMouseActive)
674   Вызывает FSlateApplication::Get().OnCursorSet()
675   Вызывает FSlateApplication::Get().OverridePlatformApplication(PixelStreamerApplicationWrapper)
677   Вызывает FSlateApplication::Get().ProcessApplicationActivationEvent(true)
680 Записывает в bIsMouseActive значение true
681 Вызывает UE_LOG(LogPixelStreamingInputHandler, Verbose, TEXT("MOUSE_ENTER"))
```

<a id="sym-465339"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseLeave

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 684 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseLeave(FMemoryReader Ar)
```

AST · строки 684–693

```
686 Если (NumActiveTouches == 0)
689   Вызывает FSlateApplication::Get().OverridePlatformApplication(PixelStreamerApplicationWrapper->WrappedApplication)
691 Записывает в bIsMouseActive значение false
692 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_LEAVE")
```

<a id="sym-465340"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseUp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 695 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseUp(FMemoryReader Ar)
```

AST · строки 695–738

```
698 Если (!bIsMouseActive)
700   Вызывает HandleOnMouseEnter(Ar)
703 Объявляет — TPayloadThreeParam<uint8, uint16, uint16> Payload(Ar);
705 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Param1);
706 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_UP: Button = %d", Button)
708 Если (InputType == EPixelStreamingInputType::RouteToWidget)
710   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
711   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(SlateApplication.GetCursorPos());
713   Если (WidgetPath.IsValid())
715     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
716     Объявляет — FKey Key = TranslateMouseButtonToKey(Button);
718     Объявляет — FPointerEvent MouseEvent( SlateApplication.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, SlateApplication.GetCursorPos(), SlateApplication.GetLastCursorPos(), SlateApplication.GetPressedMouseButtons(), Key, 0, SlateApplication.GetPlatformApplication()->GetModifierKeys());
728     Вызывает SlateApplication.RoutePointerUpEvent(WidgetPath, MouseEvent)
731 Иначе
731   Если (InputType == EPixelStreamingInputType::RouteToWindow)
733     Если (Button != EMouseButtons::Type::Invalid)
735       Вызывает MessageHandler->OnMouseUp(Button)
```

<a id="sym-465341"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDown

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 740 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDown(FMemoryReader Ar)
```

AST · строки 740–787

```
743 Если (!bIsMouseActive)
745   Вызывает HandleOnMouseEnter(Ar)
748 Объявляет — TPayloadThreeParam<uint8, uint16, uint16> Payload(Ar);
750 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Param2 / uint16_MAX, Payload.Param3 / uint16_MAX));
751 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Param1);
752 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_DOWN: Button = %d; Pos = (%.4f, %.4f)", Button, ScreenLocation.X, ScreenLocation.Y)
754 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
755 Вызывает SlateApplication.OnCursorSet()
756 Вызывает PixelStreamerApplicationWrapper->Cursor->SetPosition(ScreenLocation.X, ScreenLocation.Y)
758 Вызывает SlateApplication.ProcessApplicationActivationEvent(true)
760 Если (InputType == EPixelStreamingInputType::RouteToWidget)
762   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(ScreenLocation);
764   Если (WidgetPath.IsValid())
766     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
768     Объявляет — FKey Key = TranslateMouseButtonToKey(Button);
770     Объявляет — FPointerEvent MouseEvent( SlateApplication.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, ScreenLocation, SlateApplication.GetLastCursorPos(), SlateApplication.GetPressedMouseButtons(), Key, 0, SlateApplication.GetPlatformApplication()->GetModifierKeys());
780     Вызывает SlateApplication.RoutePointerDownEvent(WidgetPath, MouseEvent)
783 Иначе
783   Если (InputType == EPixelStreamingInputType::RouteToWindow)
785     Вызывает MessageHandler->OnMouseDown(PixelStreamerApplicationWrapper->GetWindowUnderCursor(), Button, ScreenLocation)
```

<a id="sym-465342"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseMove

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 789 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseMove(FMemoryReader Ar)
```

AST · строки 789–825

```
791 Объявляет — TPayloadFourParam<uint16, uint16, int16, int16> Payload(Ar);
793 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Param1 / uint16_MAX, Payload.Param2 / uint16_MAX));
795 Объявляет — FIntPoint Delta = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Param3 / int16_MAX, Payload.Param4 / int16_MAX), false);
796 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_MOVE: Pos = (%d, %d); Delta = (%d, %d)", ScreenLocation.X, ScreenLocation.Y, Delta.X, Delta.Y)
797 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
798 Вызывает SlateApplication.OnCursorSet()
799 Вызывает PixelStreamerApplicationWrapper->Cursor->SetPosition(ScreenLocation.X, ScreenLocation.Y)
801 Если (InputType == EPixelStreamingInputType::RouteToWidget)
803   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(ScreenLocation);
805   Если (WidgetPath.IsValid())
807     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
809     Объявляет — FPointerEvent MouseEvent( SlateApplication.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, SlateApplication.GetCursorPos(), SlateApplication.GetLastCursorPos(), FVector2D(Delta.X, Delta.Y), SlateApplication.GetPressedMouseButtons(), SlateApplication.GetPlatformApplication()->GetModifierKeys());
818     Вызывает SlateApplication.RoutePointerMoveEvent(WidgetPath, MouseEvent, false)
821 Иначе
821   Если (InputType == EPixelStreamingInputType::RouteToWindow)
823     Вызывает MessageHandler->OnRawMouseMove(Delta.X, Delta.Y)
```

<a id="sym-465343"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseWheel

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 827 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseWheel(FMemoryReader Ar)
```

AST · строки 827–862

```
829 Объявляет — TPayloadThreeParam<int16, uint16, uint16> Payload(Ar);
831 Объявляет — FIntPoint ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Param2 / uint16_MAX, Payload.Param3 / uint16_MAX));
832 Объявляет — const float SpinFactor = 1 / 120.0f;
833 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_WHEEL: Delta = %d; Pos = (%d, %d)", Payload.Param1, ScreenLocation.X, ScreenLocation.Y)
835 Если (InputType == EPixelStreamingInputType::RouteToWidget)
837   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(ScreenLocation);
839   Если (WidgetPath.IsValid())
841     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
843     Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
845     Объявляет — FPointerEvent MouseEvent( SlateApplication.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, SlateApplication.GetCursorPos(), SlateApplication.GetCursorPos(), SlateApplication.GetPressedMouseButtons(), EKeys::Invalid, Payload.Param1 * SpinFactor, SlateApplication.GetPlatformApplication()->GetModifierKeys());
855     Вызывает SlateApplication.RouteMouseWheelOrGestureEvent(WidgetPath, MouseEvent, nullptr)
858 Иначе
858   Если (InputType == EPixelStreamingInputType::RouteToWindow)
860     Вызывает MessageHandler->OnMouseWheel(Payload.Param1 * SpinFactor, ScreenLocation)
```

<a id="sym-465344"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDoubleClick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 864 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDoubleClick(FMemoryReader Ar)
```

AST · строки 864–901

```
866 Объявляет — TPayloadThreeParam<uint8, uint16, uint16> Payload(Ar);
868 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(FVector2D(Payload.Param2 / uint16_MAX, Payload.Param3 / uint16_MAX));
869 Объявляет — EMouseButtons::Type Button = static_cast<EMouseButtons::Type>(Payload.Param1);
870 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "MOUSE_DOWN: Button = %d; Pos = (%.4f, %.4f)", Button, ScreenLocation.X, ScreenLocation.Y)
872 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
873 Вызывает SlateApplication.ProcessApplicationActivationEvent(true)
875 Если (InputType == EPixelStreamingInputType::RouteToWidget)
877   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(ScreenLocation);
879   Если (WidgetPath.IsValid())
881     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
882     Объявляет — FKey Key = TranslateMouseButtonToKey(Button);
884     Объявляет — FPointerEvent MouseEvent( SlateApplication.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, SlateApplication.GetCursorPos(), SlateApplication.GetLastCursorPos(), SlateApplication.GetPressedMouseButtons(), Key, 0, SlateApplication.GetPlatformApplication()->GetModifierKeys());
894     Вызывает SlateApplication.RoutePointerDoubleClickEvent(WidgetPath, MouseEvent)
897 Иначе
897   Если (InputType == EPixelStreamingInputType::RouteToWindow)
899     Вызывает MessageHandler->OnMouseDoubleClick(PixelStreamerApplicationWrapper->GetWindowUnderCursor(), Button, ScreenLocation)
```

<a id="sym-465345"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ExtractWebXRMatrix

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 903 · function

```
FMatrix UE::PixelStreamingInput::FPixelStreamingInputHandler::ExtractWebXRMatrix(FMemoryReader & Ar)
```

AST · строки 903–918

```
905 Объявляет — FMatrix OutMat;
906 Цикл — for (int32 Row = 0; Row < 4; ++Row)
909   Объявляет — float Col0 = 0.0f, Col1 = 0.0f, Col2 = 0.0f, Col3 = 0.0f;
910   Операция — Ar << Col0 << Col1 << Col2 << Col3
911   Записывает в OutMat.M[Row][0] значение Col0
912   Записывает в OutMat.M[Row][1] значение Col1
913   Записывает в OutMat.M[Row][2] значение Col2
914   Записывает в OutMat.M[Row][3] значение Col3
916 Вызывает OutMat.DiagnosticCheckNaN()
917 Возвращает OutMat
```

<a id="sym-465346"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::WebXRMatrixToUETransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 920 · function

```
FTransform UE::PixelStreamingInput::FPixelStreamingInputHandler::WebXRMatrixToUETransform(FMatrix Mat)
```

AST · строки 920–944

```
923 Объявляет — FMatrix UEMatrix = FMatrix( FPlane(Mat.M[0][0], Mat.M[1][0], Mat.M[2][0], Mat.M[3][0]), FPlane(Mat.M[0][1], Mat.M[1][1], Mat.M[2][1], Mat.M[3][1]), FPlane(Mat.M[0][2], Mat.M[1][2], Mat.M[2][2], Mat.M[3][2]), FPlane(Mat.M[0][3], Mat.M[1][3], Mat.M[2][3], Mat.M[3][3]));
930 Объявляет — FVector ScaleVectorRaw = UEMatrix.GetScaleVector();
932 Объявляет — FVector ScaleVector = FVector(ScaleVectorRaw.Z, ScaleVectorRaw.X, ScaleVectorRaw.Y);
935 Вызывает UEMatrix.RemoveScaling()
938 Объявляет — FVector Translation = FVector(-UEMatrix.M[3][2], UEMatrix.M[3][0], UEMatrix.M[3][1]) * 100.0f;
941 Объявляет — FQuat RawRotation(UEMatrix);
942 Объявляет — FQuat Rotation(-RawRotation.Z, RawRotation.X, RawRotation.Y, -RawRotation.W);
943 Возвращает FTransform(Rotation, Translation, ScaleVector)
```

<a id="sym-465347"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXREyeViews

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 949 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXREyeViews(FMemoryReader Ar)
```

AST · строки 949–970

```
952 Объявляет — FTransform LeftEyeTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
955 Объявляет — FMatrix LeftEyeProjectionMatrix = ExtractWebXRMatrix(Ar);
958 Объявляет — FTransform RightEyeTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
961 Объявляет — FMatrix RightEyeProjectionMatrix = ExtractWebXRMatrix(Ar);
964 Объявляет — FTransform HMDTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
966 Если (FPixelStreamingHMD* HMD = IPixelStreamingHMDModule::Get().GetPixelStreamingHMD(); HMD != nullptr)
968   Вызывает HMD->SetEyeViews(LeftEyeTransform, LeftEyeProjectionMatrix, RightEyeTransform, RightEyeProjectionMatrix, HMDTransform)
```

<a id="sym-465348"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRHMDTransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 972 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRHMDTransform(FMemoryReader Ar)
```

AST · строки 972–981

```
975 Объявляет — FTransform HMDTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
977 Если (FPixelStreamingHMD* HMD = IPixelStreamingHMDModule::Get().GetPixelStreamingHMD(); HMD != nullptr)
979   Вызывает HMD->SetTransform(HMDTransform)
```

<a id="sym-465349"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRControllerTransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 983 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRControllerTransform(FMemoryReader Ar)
```

AST · строки 983–996

```
986 Объявляет — FTransform ControllerTransform = WebXRMatrixToUETransform(ExtractWebXRMatrix(Ar));
989 Объявляет — EControllerHand Handedness = EControllerHand::Left;
990 Операция — Ar << Handedness
992 Объявляет — FPixelStreamingXRController Controller;
993 Записывает в Controller.Transform значение ControllerTransform
994 Записывает в Controller.Handedness значение Handedness
995 Вызывает XRControllers.Add(Handedness, Controller)
```

<a id="sym-465350"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouched

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 998 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouched(FMemoryReader Ar)
```

AST · строки 998–1017

```
1000 Объявляет — TPayloadThreeParam<uint8, uint8, uint8> Payload(Ar);
1001 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1002 Объявляет — FInputDeviceId ControllerId = DeviceMapper.GetDefaultInputDevice();
1004 Объявляет — XRSystem System = IPixelStreamingHMDModule::Get().GetActiveXRSystem();
1005 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Param1);
1006 Объявляет — uint8 ButtonIdx = Payload.Param2;
1007 Объявляет — bool bIsRepeat = Payload.Param3 != 0;
1009 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Touch));
1010 Если (ButtonPtr == nullptr)
1012   Завершает вызов без значения
1015 Вызывает MessageHandler->OnControllerButtonPressed(ButtonPtr->GetFName(), DeviceMapper.GetPrimaryPlatformUser(), ControllerId, bIsRepeat)
1016 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_TOUCHED: ControllerId = %d; KeyName = %ls; IsRepeat = %ls;", ControllerId.GetId(), *ButtonPtr->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"))
```

<a id="sym-465351"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouchReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1019 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouchReleased(FMemoryReader Ar)
```

AST · строки 1019–1038

```
1021 Объявляет — TPayloadThreeParam<uint8, uint8, uint8> Payload(Ar);
1022 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1023 Объявляет — FInputDeviceId ControllerId = DeviceMapper.GetDefaultInputDevice();
1025 Объявляет — XRSystem System = IPixelStreamingHMDModule::Get().GetActiveXRSystem();
1026 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Param1);
1027 Объявляет — uint8 ButtonIdx = Payload.Param2;
1028 Объявляет — bool bIsRepeat = Payload.Param3 != 0;
1030 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Touch));
1031 Если (ButtonPtr == nullptr)
1033   Завершает вызов без значения
1036 Вызывает MessageHandler->OnControllerButtonReleased(ButtonPtr->GetFName(), DeviceMapper.GetPrimaryPlatformUser(), ControllerId, bIsRepeat)
1037 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_TOUCH_RELEASED: ControllerId = %d; KeyName = %ls; IsRepeat = %ls;", ControllerId.GetId(), *ButtonPtr->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"))
```

<a id="sym-465352"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonPressed

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1040 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonPressed(FMemoryReader Ar)
```

AST · строки 1040–1077

```
1042 Объявляет — TPayloadFourParam<uint8, uint8, uint8, double> Payload(Ar);
1043 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1044 Объявляет — FInputDeviceId ControllerId = DeviceMapper.GetDefaultInputDevice();
1046 Объявляет — XRSystem System = IPixelStreamingHMDModule::Get().GetActiveXRSystem();
1047 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Param1);
1048 Объявляет — uint8 ButtonIdx = Payload.Param2;
1049 Объявляет — bool bIsRepeat = Payload.Param3 != 0;
1051 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Click));
1054 Объявляет — FKey* AxisPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Axis));
1057 Если (ButtonPtr)
1059   Вызывает MessageHandler->OnControllerButtonPressed(ButtonPtr->GetFName(), DeviceMapper.GetPrimaryPlatformUser(), ControllerId, bIsRepeat)
1060   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_PRESSED: ControllerId = %d; KeyName = %ls; IsRepeat = %ls", ControllerId.GetId(), *ButtonPtr->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"))
1064 Если (AxisPtr)
1070   Объявляет — FAnalogValue AnalogValue;
1071   Записывает в AnalogValue.bKeepUnlessZero значение true
1072   Записывает в AnalogValue.Value значение Payload.Param4
1073   Записывает в AnalogValue.bIsRepeat значение false
1074   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_ANALOG: ControllerId = %d; KeyName = %ls; IsRepeat = False; AnalogValue = %.4f; [Queued for Tick()]", ControllerId.GetId(), *AxisPtr->ToString(), AnalogValue.Value)
1075   Записывает в AnalogEventsReceivedThisTick.FindOrAdd(ControllerId).FindOrAdd(AxisPtr) значение AnalogValue
```

<a id="sym-465353"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1079 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonReleased(FMemoryReader Ar)
```

AST · строки 1079–1113

```
1081 Объявляет — TPayloadThreeParam<uint8, uint8, uint8> Payload(Ar);
1082 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1083 Объявляет — FInputDeviceId ControllerId = DeviceMapper.GetDefaultInputDevice();
1085 Объявляет — XRSystem System = IPixelStreamingHMDModule::Get().GetActiveXRSystem();
1086 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Param1);
1087 Объявляет — uint8 ButtonIdx = Payload.Param2;
1088 Объявляет — bool bIsRepeat = Payload.Param3 != 0;
1091 Объявляет — FKey* AxisPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Axis));
1094 Если (AxisPtr)
1098   Объявляет — FAnalogValue AnalogValue;
1099   Записывает в AnalogValue.bKeepUnlessZero значение true
1100   Записывает в AnalogValue.Value значение 0.0
1101   Записывает в AnalogValue.bIsRepeat значение false
1102   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_ANALOG: ControllerId = %d; KeyName = %ls; IsRepeat = False; AnalogValue = %.4f; [Queued for Tick()]", ControllerId.GetId(), *AxisPtr->ToString(), AnalogValue.Value)
1103   Записывает в AnalogEventsReceivedThisTick.FindOrAdd(ControllerId).FindOrAdd(AxisPtr) значение AnalogValue
1107 Объявляет — FKey* ButtonPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, ButtonIdx, Action::Click));
1108 Если (ButtonPtr)
1110   Вызывает MessageHandler->OnControllerButtonReleased(ButtonPtr->GetFName(), DeviceMapper.GetPrimaryPlatformUser(), ControllerId, bIsRepeat)
1111   Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_RELEASED: ControllerId = %d; KeyName = %ls; IsRepeat = %ls;", ControllerId.GetId(), *ButtonPtr->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"))
```

<a id="sym-465354"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRAnalog

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1115 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRAnalog(FMemoryReader Ar)
```

AST · строки 1115–1141

```
1117 Объявляет — TPayloadThreeParam<uint8, uint8, double> Payload(Ar);
1118 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1119 Объявляет — FInputDeviceId ControllerId = DeviceMapper.GetDefaultInputDevice();
1121 Объявляет — XRSystem System = IPixelStreamingHMDModule::Get().GetActiveXRSystem();
1122 Объявляет — EControllerHand Handedness = static_cast<EControllerHand>(Payload.Param1);
1123 Объявляет — Action InputAction = static_cast<Action>(Payload.Param2 % 2);
1124 Объявляет — int AxisIndex = Payload.Param2;
1125 Объявляет — FKey* AnalogKeyPtr = FPixelStreamingInputConverter::XRInputToFKey.Find(MakeTuple(System, Handedness, AxisIndex, InputAction));
1126 Если (AnalogKeyPtr == nullptr)
1128   Завершает вызов без значения
1133 Объявляет — FAnalogValue AnalogValue;
1134 Записывает в AnalogValue.bKeepUnlessZero значение false
1136 Записывает в AnalogValue.Value значение AxisIndex % 2 == 0 ? Payload.Param3 : -Payload.Param3
1137 Записывает в AnalogValue.bIsRepeat значение false
1139 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "XR_ANALOG: ControllerId = %d; KeyName = %ls; IsRepeat = False; AnalogValue = %.4f; [Queued for Tick()]", ControllerId.GetId(), *AnalogKeyPtr->ToString(), AnalogValue.Value)
1140 Записывает в AnalogEventsReceivedThisTick.FindOrAdd(ControllerId).FindOrAdd(AnalogKeyPtr) значение AnalogValue
```

<a id="sym-465355"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1143 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRSystem(FMemoryReader Ar)
```

AST · строки 1143–1148

```
1145 Объявляет — uint8 ActiveSystem = (uint8)EPixelStreamingXRSystem::Unknown;
1146 Операция — Ar << ActiveSystem
1147 Вызывает IPixelStreamingHMDModule::Get().SetActiveXRSystem(static_cast<XRSystem>(ActiveSystem))
```

<a id="sym-465356"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetCommandHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1150 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetCommandHandler(const FString & CommandName,const CommandHandlerFn & Handler)
```

Передаёт управление CommandHandlers.Add с аргументами CommandName, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1153

```
1152 Вызывает CommandHandlers.Add(CommandName, Handler)
```

<a id="sym-465357"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetElevatedCheck

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1155 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetElevatedCheck(const TFunction<bool (FString)> & CheckFn)
```

Выполняет присваивание ElevatedCheck из CheckFn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1155–1158

```
1157 Записывает в ElevatedCheck значение CheckFn
```

<a id="sym-465358"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::IsElevated

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1160 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::IsElevated(const FString & Id)
```

AST · строки 1160–1163

```
1162 Возвращает !ElevatedCheck || ElevatedCheck(Id)
```

<a id="sym-465359"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1165 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers()
```

AST · строки 1165–1201

```
1168 Вызывает CommandHandlers.Add(TEXT("ConsoleCommand"), [this](FString SourceId, FString Descriptor, FString ConsoleCommand) { if (!UE::PixelStreamingInput::Settings::CVarPixelStreamingInputAllowConsoleCommands.GetValueOnAnyThread() || !IsElevated(SourceId)) { return; } GEngine->Exec(GEngine->GetWorld(), *ConsoleCommand); })
1178 Вызывает CommandHandlers.Add(TEXT("Resolution.Width"), [this](FString SourceId, FString Descriptor, FString WidthString) { bool bSuccess = false; FString HeightString; UE::PixelStreamingInput::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess); if (bSuccess && IsElevated(SourceId)) { int Width = FCString::Atoi(*WidthString); int Height = FCString::Atoi(*HeightString); if (Width < 1 || Height < 1) { return; } FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), Width, Height); GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand); } })
1197 Вызывает CommandHandlers.Add(TEXT("Stat.FPS"), [](FString SourceId, FString Descriptor, FString FPSCommand) { FString StatFPSCommand = FString::Printf(TEXT("stat fps")); GEngine->Exec(GEngine->GetWorld(), *StatFPSCommand); })
```

<a id="sym-465360"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb201f02

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1168 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb201f02(FString SourceId, FString Descriptor, FString ConsoleCommand)
```

Лямбда AST · строки 1168–1175

```
1168 Захват лямбды — [this]
1169 Если (!UE::PixelStreamingInput::Settings::CVarPixelStreamingInputAllowConsoleCommands.GetValueOnAnyThread() || !IsElevated(SourceId))
1172   Завершает вызов без значения
1174 Вызывает GEngine->Exec(GEngine->GetWorld(), *ConsoleCommand)
```

<a id="sym-465361"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb202002

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1178 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb202002(FString SourceId, FString Descriptor, FString WidthString)
```

Лямбда AST · строки 1178–1194

```
1178 Захват лямбды — [this]
1179 Объявляет — bool bSuccess = false;
1180 Объявляет — FString HeightString;
1181 Вызывает UE::PixelStreamingInput::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess)
1182 Если (bSuccess && IsElevated(SourceId))
1184   Объявляет — int Width = FCString::Atoi(*WidthString);
1185   Объявляет — int Height = FCString::Atoi(*HeightString);
1186   Если (Width < 1 || Height < 1)
1188     Завершает вызов без значения
1191   Объявляет — FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), Width, Height);
1192   Вызывает GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand)
```

<a id="sym-465362"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb202102

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1197 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers::__anon2e8ebb202102(FString SourceId, FString Descriptor, FString FPSCommand)
```

Лямбда AST · строки 1197–1200

```
1197 Захват лямбды — []
1198 Объявляет — FString StatFPSCommand = FString::Printf(TEXT("stat fps"));
1199 Вызывает GEngine->Exec(GEngine->GetWorld(), *StatFPSCommand)
```

<a id="sym-465363"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnCommand

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1206 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnCommand(FString SourceId,FMemoryReader Ar)
```

AST · строки 1206–1228

```
1208 Объявляет — FString Res;
1209 Вызывает Res.GetCharArray().SetNumUninitialized(Ar.TotalSize() / 2 + 1)
1210 Вызывает Ar.Serialize(Res.GetCharArray().GetData(), Ar.TotalSize())
1212 Объявляет — FString Descriptor = Res.Mid(MessageHeaderOffset);
1213 Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "Command: %ls", *Descriptor)
1216 Перебор — for (auto& CommandHandlersPair : CommandHandlers)
1218   Объявляет — FString CommandValue;
1219   Объявляет — bool bSuccess = false;
1220   Вызывает UE::PixelStreamingInput::ExtractJsonFromDescriptor(Descriptor, CommandHandlersPair.Key, CommandValue, bSuccess)
1221   Если (bSuccess)
1224     Вызывает CommandHandlersPair.Value(SourceId, Descriptor, CommandValue)
1225     Завершает вызов без значения
```

<a id="sym-465364"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleUIInteraction

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1233 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleUIInteraction(FMemoryReader Ar)
```

AST · строки 1233–1236

```
1234 Пустое тело функции.
```

<a id="sym-465365"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1241 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry(FMemoryReader Ar)
```

AST · строки 1241–1281

```
1243 Объявляет — FString Res;
1244 Вызывает Res.GetCharArray().SetNumUninitialized(Ar.TotalSize() / 2 + 1)
1245 Вызывает Ar.Serialize(Res.GetCharArray().GetData(), Ar.TotalSize())
1246 Объявляет — FString Text = Res.Mid(1);
1248 Вызывает FSlateApplication::Get().ForEachUser([this, Text](FSlateUser& User) { TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget(); bool bIsEditableTextType = FocusedWidget->GetType() == TEXT("SEditableText"); bool bIsMultiLineEditableTextType = FocusedWidget->GetType() == TEXT("SMultiLineEditableText"); bool bEditable = FocusedWidget && (bIsEditableTextType || bIsMultiLineEditableTextType); if (bEditable) { if (bIsEditableTextType) { SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get()); TextBox->SetText(FText::FromString(Text)); } else if (bIsMultiLineEditableTextType) { SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get()); TextBox->SetText(FText::FromString(Text)); } // We need to manually trigger an Enter key press so that the OnTextCommitted delegate gets fired const uint32* KeyPtr = nullptr; const uint32* CharacterPtr = nullptr; FInputKeyManager::Get().GetCodesFromKey(EKeys::Enter, KeyPtr, CharacterPtr); uint32 Key = KeyPtr ? *KeyPtr : 0; uint32 Character = CharacterPtr ? *CharacterPtr : 0; if(Key != 0 || Character != 0) { MessageHandler->OnKeyDown((int32)Key, (int32)Character, false); MessageHandler->OnKeyUp((int32)Key, (int32)Character, false); } } })
```

<a id="sym-465366"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry::__anon2e8ebb202202

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1248 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry::__anon2e8ebb202202(FSlateUser& User)
```

Лямбда AST · строки 1248–1280

```
1248 Захват лямбды — [this, Text]
1249 Объявляет — TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget();
1251 Объявляет — bool bIsEditableTextType = FocusedWidget->GetType() == TEXT("SEditableText");
1252 Объявляет — bool bIsMultiLineEditableTextType = FocusedWidget->GetType() == TEXT("SMultiLineEditableText");
1253 Объявляет — bool bEditable = FocusedWidget && (bIsEditableTextType || bIsMultiLineEditableTextType);
1255 Если (bEditable)
1257   Если (bIsEditableTextType)
1259     Объявляет — SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get());
1260     Вызывает TextBox->SetText(FText::FromString(Text))
1262   Иначе
1262     Если (bIsMultiLineEditableTextType)
1264       Объявляет — SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get());
1265       Вызывает TextBox->SetText(FText::FromString(Text))
1269   Объявляет — const uint32* KeyPtr = nullptr;
1270   Объявляет — const uint32* CharacterPtr = nullptr;
1271   Вызывает FInputKeyManager::Get().GetCodesFromKey(EKeys::Enter, KeyPtr, CharacterPtr)
1272   Объявляет — uint32 Key = KeyPtr ? *KeyPtr : 0;
1273   Объявляет — uint32 Character = CharacterPtr ? *CharacterPtr : 0;
1274   Если (Key != 0 || Character != 0)
1276     Вызывает MessageHandler->OnKeyDown((int32)Key, (int32)Character, false)
1277     Вызывает MessageHandler->OnKeyUp((int32)Key, (int32)Character, false)
```

<a id="sym-465367"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ConvertFromNormalizedScreenLocation

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1283 · function

```
FIntPoint UE::PixelStreamingInput::FPixelStreamingInputHandler::ConvertFromNormalizedScreenLocation(const FVector2D & ScreenLocation,bool bIncludeOffset)
```

AST · строки 1283–1338

```
1285 Объявляет — FIntPoint OutVector((int32)ScreenLocation.X, (int32)ScreenLocation.Y);
1287 Если (TSharedPtr<SWindow> ApplicationWindow = TargetWindow.Pin())
1289   Объявляет — FVector2D WindowOrigin = ApplicationWindow->GetPositionInScreen();
1290   Если (TSharedPtr<SViewport> ViewportWidget = TargetViewport.Pin())
1292     Объявляет — FGeometry InnerWindowGeometry = ApplicationWindow->GetWindowGeometryInWindow();
1295     Объявляет — FArrangedChildren JustWindow(EVisibility::Visible);
1296     Вызывает JustWindow.AddWidget(FArrangedWidget(ApplicationWindow.ToSharedRef(), InnerWindowGeometry))
1298     Объявляет — FWidgetPath PathToWidget(ApplicationWindow.ToSharedRef(), JustWindow);
1299     Если (PathToWidget.ExtendPathTo(FWidgetMatcher(ViewportWidget.ToSharedRef()), EVisibility::Visible))
1301       Объявляет — FArrangedWidget ArrangedWidget = PathToWidget.FindArrangedWidget(ViewportWidget.ToSharedRef()).Get(FArrangedWidget::GetNullWidget());
1303       Объявляет — FVector2D WindowClientOffset = ArrangedWidget.Geometry.GetAbsolutePosition();
1304       Объявляет — FVector2D WindowClientSize = ArrangedWidget.Geometry.GetAbsoluteSize();
1306       Объявляет — FVector2D OutTemp = bIncludeOffset ? (ScreenLocation * WindowClientSize) + WindowOrigin + WindowClientOffset : (ScreenLocation * WindowClientSize);
1309       Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "%.4f, %.4f", ScreenLocation.X, ScreenLocation.Y)
1310       Записывает в OutVector значение FIntPoint((int32)OutTemp.X, (int32)OutTemp.Y)
1313   Иначе
1315     Объявляет — FVector2D SizeInScreen = ApplicationWindow->GetSizeInScreen();
1316     Объявляет — FVector2D OutTemp = bIncludeOffset ? (SizeInScreen * ScreenLocation) + ApplicationWindow->GetPositionInScreen() : (SizeInScreen * ScreenLocation);
1319     Записывает в OutVector значение FIntPoint((int32)OutTemp.X, (int32)OutTemp.Y)
1322 Иначе
1322   Если (TSharedPtr<FIntRect> ScreenRectPtr = TargetScreenRect.Pin())
1324     Объявляет — FIntRect ScreenRect = *ScreenRectPtr;
1325     Объявляет — FIntPoint SizeInScreen = ScreenRect.Max - ScreenRect.Min;
1326     Объявляет — FVector2D OutTemp = FVector2D(SizeInScreen.X, SizeInScreen.Y) * ScreenLocation + (bIncludeOffset ? FVector2D(ScreenRect.Min.X, ScreenRect.Min.Y) : FVector2D(0, 0));
1327     Записывает в OutVector значение FIntPoint((int32)OutTemp.X, (int32)OutTemp.Y)
1329   Иначе
1329     Если (TSharedPtr<FIntPoint> ScreenSize = TargetScreenSize.Pin())
1331       Вызывает UE_LOGF(LogPixelStreamingInputHandler, Warning, "You're using deprecated functionality by setting a target screen size. This functionality will be removed in later versions. Please use SetTargetScreenRect instead!")
1332       Объявляет — FIntPoint SizeInScreen = *ScreenSize;
1333       Объявляет — FVector2D OutTemp = FVector2D(SizeInScreen) * ScreenLocation;
1334       Записывает в OutVector значение FIntPoint((int32)OutTemp.X, (int32)OutTemp.Y)
1337 Возвращает OutVector
```

<a id="sym-465368"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FilterKey

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1340 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::FilterKey(const FKey & Key)
```

AST · строки 1340–1348

```
1342 Перебор — for (auto&& FilteredKey : Settings::FilteredKeys)
1344   Если (FilteredKey == Key)
1345     Возвращает false
1347 Возвращает true
```

<a id="sym-465369"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ProcessLatestAnalogInputFromThisTick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1350 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::ProcessLatestAnalogInputFromThisTick()
```

AST · строки 1350–1408

```
1352 Цикл — for (auto AnalogInputIt = AnalogEventsReceivedThisTick.CreateIterator(); AnalogInputIt; ++AnalogInputIt)
1354   Цикл — for (auto FKeyIt = AnalogInputIt->Value.CreateIterator(); FKeyIt; ++FKeyIt)
1356     Объявляет — const FInputDeviceId& ControllerId = AnalogInputIt->Key;
1357     Объявляет — FKey* Key = FKeyIt->Key;
1358     Объявляет — FAnalogValue AnalogValue = FKeyIt->Value;
1359     Объявляет — bool bIsRepeat = AnalogValue.bIsRepeat;
1361     Если (!Key)
1363       Завершает вызов без значения
1367     Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
1368     Объявляет — const FAnalogInputEvent AnalogInputEvent( *Key, /* InKey */ SlateApplication.GetPlatformApplication()->GetModifierKeys(), /* InModifierKeys */ ControllerId, /* InDeviceId */ bIsRepeat, /* bInIsRepeat*/ 0, /* InCharacterCode */ 0, /* InKeyCode */ AnalogValue.Value, /* InAnalogValue */ // TODO (william.belcher): This user idx should be the playerId 0 /* InUserIndex */ );
1380     Объявляет — bool bHandled = FSlateApplication::Get().ProcessAnalogInputEvent(AnalogInputEvent);
1381     Вызывает UE_LOGF(LogPixelStreamingInputHandler, Verbose, "TICKED ANALOG Input: ControllerId = %d; KeyName = %ls; IsRepeat = %ls; AnalogValue = %.4f; Handled = %ls; [Queued for Tick()]", ControllerId.GetId(), *Key->ToString(), bIsRepeat ? TEXT("True") : TEXT("False"), AnalogValue.Value, bHandled ? TEXT("True") : TEXT("False"))
1390     Если (!AnalogValue.bKeepUnlessZero)
1392       Вызывает FKeyIt.RemoveCurrent()
1394     Иначе
1394       Если (AnalogValue.bKeepUnlessZero && AnalogValue.Value == 0.0)
1398         Записывает в FKeyIt->Value.bIsRepeat значение true
1399         Записывает в FKeyIt->Value.bKeepUnlessZero значение false
1401       Иначе
1404         Записывает в FKeyIt->Value.bIsRepeat значение true
```

<a id="sym-465370"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::BroadcastActiveTouchMoveEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1410 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::BroadcastActiveTouchMoveEvents()
```

AST · строки 1410–1442

```
1412 Если (!ensure(MessageHandler))
1414   Завершает вызов без значения
1417 Перебор — for (TPair<int32, FCachedTouchEvent> CachedTouchEvent : CachedTouchEvents)
1419   Объявляет — const int32& TouchIndex = CachedTouchEvent.Key;
1420   Объявляет — const FCachedTouchEvent& TouchEvent = CachedTouchEvent.Value;
1423   Если (!TouchIndicesProcessedThisFrame.Contains(TouchIndex))
1425     Если (InputType == EPixelStreamingInputType::RouteToWidget)
1427       Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(TouchEvent.Location);
1429       Если (WidgetPath.IsValid())
1431         Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
1432         Объявляет — FPointerEvent PointerEvent(0, TouchIndex, TouchEvent.Location, LastTouchLocation, TouchEvent.Force, true);
1433         Вызывает FSlateApplication::Get().RoutePointerMoveEvent(WidgetPath, PointerEvent, false)
1436     Иначе
1436       Если (InputType == EPixelStreamingInputType::RouteToWindow)
1438         Вызывает MessageHandler->OnTouchMoved(TouchEvent.Location, TouchEvent.Force, TouchIndex, TouchEvent.ControllerIndex)
```

<a id="sym-465371"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::TranslateMouseButtonToKey

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1444 · function

```
FKey UE::PixelStreamingInput::FPixelStreamingInputHandler::TranslateMouseButtonToKey(const EMouseButtons::Type Button)
```

AST · строки 1444–1468

```
1446 Объявляет — FKey Key = EKeys::Invalid;
1448 Выбор ветви — switch (Button)
1450   Ветка EMouseButtons::Left
1451     Записывает в Key значение EKeys::LeftMouseButton
1452     Выходит из ближайшего цикла или switch — break;
1453   Ветка EMouseButtons::Middle
1454     Записывает в Key значение EKeys::MiddleMouseButton
1455     Выходит из ближайшего цикла или switch — break;
1456   Ветка EMouseButtons::Right
1457     Записывает в Key значение EKeys::RightMouseButton
1458     Выходит из ближайшего цикла или switch — break;
1459   Ветка EMouseButtons::Thumb01
1460     Записывает в Key значение EKeys::ThumbMouseButton
1461     Выходит из ближайшего цикла или switch — break;
1462   Ветка EMouseButtons::Thumb02
1463     Записывает в Key значение EKeys::ThumbMouseButton2
1464     Выходит из ближайшего цикла или switch — break;
1467 Возвращает Key
```

<a id="sym-465372"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1470 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget()
```

AST · строки 1470–1573

```
1472 Вызывает FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget(); static FName SEditableTextType(TEXT("SEditableText")); static FName SMultiLineEditableTextType(TEXT("SMultiLineEditableText")); bool bEditable = FocusedWidget && (FocusedWidget->GetType() == SEditableTextType || FocusedWidget->GetType() == SMultiLineEditableTextType); if (bEditable) { if (FocusedWidget->GetType() == TEXT("SEditableText")) { SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get()); bEditable = !TextBox->IsTextReadOnly(); } else if (FocusedWidget->GetType() == TEXT("SMultiLineEditableText")) { SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get()); bEditable = !TextBox->IsTextReadOnly(); } } // Tell the browser that the focus has changed. TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject); JsonObject->SetStringField(TEXT("command"), TEXT("onScreenKeyboard")); JsonObject->SetBoolField(TEXT("showOnScreenKeyboard"), bEditable); if (bEditable) { FVector2D NormalizedLocation = FVector2D::ZeroVector; TSharedPtr<SWindow> ApplicationWindow = TargetWindow.Pin(); if (ApplicationWindow.IsValid()) { FVector2D WindowOrigin = ApplicationWindow->GetPositionInScreen(); FVector2D Pos = FocusedWidget->GetCachedGeometry().GetAbsolutePosition(); if (TargetViewport.IsValid()) { TSharedPtr<SViewport> ViewportWidget = TargetViewport.Pin(); if (ViewportWidget.IsValid()) { FGeometry InnerWindowGeometry = ApplicationWindow->GetWindowGeometryInWindow(); // Find the widget path relative to the window FArrangedChildren JustWindow(EVisibility::Visible); JustWindow.AddWidget(FArrangedWidget(ApplicationWindow.ToSharedRef(), InnerWindowGeometry)); FWidgetPath PathToWidget(ApplicationWindow.ToSharedRef(), JustWindow); if (PathToWidget.ExtendPathTo(FWidgetMatcher(ViewportWidget.ToSharedRef()), EVisibility::Visible)) { FArrangedWidget ArrangedWidget = PathToWidget.FindArrangedWidget(ViewportWidget.ToSharedRef()).Get(FArrangedWidget::GetNullWidget()); FVector2D WindowClientOffset = ArrangedWidget.Geometry.GetAbsolutePosition(); FVector2D WindowClientSize = ArrangedWidget.Geometry.GetAbsoluteSize(); Pos = Pos - WindowClientOffset; NormalizedLocation = FVector2D(Pos / WindowClientSize); } } } else { FVector2D SizeInScreen = ApplicationWindow->GetSizeInScreen(); NormalizedLocation = FVector2D(Pos / SizeInScreen); } } else if (TSharedPtr<FIntRect> ScreenRectPtr = TargetScreenRect.Pin()) { FIntRect ScreenRect = *ScreenRectPtr; FIntPoint SizeInScreen = ScreenRect.Max - ScreenRect.Min; NormalizedLocation = FocusedWidget->GetCachedGeometry().GetAbsolutePosition() / SizeInScreen; } NormalizedLocation *= uint16_MAX; // ConvertToNormalizedScreenLocation(Pos, NormalizedLocation); JsonObject->SetNumberField(TEXT("x"), static_cast<uint16>(NormalizedLocation.X)); JsonObject->SetNumberField(TEXT("y"), static_cast<uint16>(NormalizedLocation.Y)); FText TextboxContents; if (FocusedWidget->GetType() == TEXT("SEditableText")) { SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get()); TextboxContents = TextBox->GetText(); } else if (FocusedWidget->GetType() == TEXT("SMultiLineEditableText")) { SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get()); TextboxContents = TextBox->GetText(); } JsonObject->SetStringField(TEXT("contents"), TextboxContents.ToString()); } FString Descriptor; TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Descriptor); FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter); FBufferArchive Buffer; Buffer << Descriptor; TArray<uint8> Data(Buffer.GetData(), Buffer.Num()); // Specific implementation for this method is handled per streamer OnSendMessage.Broadcast("Command", FMemoryReader(Data)); })
```

<a id="sym-465373"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget::__anon2e8ebb202302

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1472 · function

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget::__anon2e8ebb202302(FSlateUser& User)
```

Лямбда AST · строки 1472–1572

```
1472 Захват лямбды — [this]
1473 Объявляет — TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget();
1475 Объявляет — static FName SEditableTextType(TEXT("SEditableText"));
1476 Объявляет — static FName SMultiLineEditableTextType(TEXT("SMultiLineEditableText"));
1477 Объявляет — bool bEditable = FocusedWidget && (FocusedWidget->GetType() == SEditableTextType || FocusedWidget->GetType() == SMultiLineEditableTextType);
1478 Если (bEditable)
1480   Если (FocusedWidget->GetType() == TEXT("SEditableText"))
1482     Объявляет — SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get());
1483     Записывает в bEditable значение !TextBox->IsTextReadOnly()
1485   Иначе
1485     Если (FocusedWidget->GetType() == TEXT("SMultiLineEditableText"))
1487       Объявляет — SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get());
1488       Записывает в bEditable значение !TextBox->IsTextReadOnly()
1493 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
1494 Вызывает JsonObject->SetStringField(TEXT("command"), TEXT("onScreenKeyboard"))
1495 Вызывает JsonObject->SetBoolField(TEXT("showOnScreenKeyboard"), bEditable)
1497 Если (bEditable)
1499   Объявляет — FVector2D NormalizedLocation = FVector2D::ZeroVector;
1500   Объявляет — TSharedPtr<SWindow> ApplicationWindow = TargetWindow.Pin();
1501   Если (ApplicationWindow.IsValid())
1503     Объявляет — FVector2D WindowOrigin = ApplicationWindow->GetPositionInScreen();
1504     Объявляет — FVector2D Pos = FocusedWidget->GetCachedGeometry().GetAbsolutePosition();
1505     Если (TargetViewport.IsValid())
1507       Объявляет — TSharedPtr<SViewport> ViewportWidget = TargetViewport.Pin();
1509       Если (ViewportWidget.IsValid())
1511         Объявляет — FGeometry InnerWindowGeometry = ApplicationWindow->GetWindowGeometryInWindow();
1514         Объявляет — FArrangedChildren JustWindow(EVisibility::Visible);
1515         Вызывает JustWindow.AddWidget(FArrangedWidget(ApplicationWindow.ToSharedRef(), InnerWindowGeometry))
1517         Объявляет — FWidgetPath PathToWidget(ApplicationWindow.ToSharedRef(), JustWindow);
1518         Если (PathToWidget.ExtendPathTo(FWidgetMatcher(ViewportWidget.ToSharedRef()), EVisibility::Visible))
1520           Объявляет — FArrangedWidget ArrangedWidget = PathToWidget.FindArrangedWidget(ViewportWidget.ToSharedRef()).Get(FArrangedWidget::GetNullWidget());
1522           Объявляет — FVector2D WindowClientOffset = ArrangedWidget.Geometry.GetAbsolutePosition();
1523           Объявляет — FVector2D WindowClientSize = ArrangedWidget.Geometry.GetAbsoluteSize();
1525           Записывает в Pos значение Pos - WindowClientOffset
1526           Записывает в NormalizedLocation значение FVector2D(Pos / WindowClientSize)
1530     Иначе
1532       Объявляет — FVector2D SizeInScreen = ApplicationWindow->GetSizeInScreen();
1533       Записывает в NormalizedLocation значение FVector2D(Pos / SizeInScreen)
1536   Иначе
1536     Если (TSharedPtr<FIntRect> ScreenRectPtr = TargetScreenRect.Pin())
1538       Объявляет — FIntRect ScreenRect = *ScreenRectPtr;
1539       Объявляет — FIntPoint SizeInScreen = ScreenRect.Max - ScreenRect.Min;
1540       Записывает в NormalizedLocation значение FocusedWidget->GetCachedGeometry().GetAbsolutePosition() / SizeInScreen
1543   Обновляет NormalizedLocation операцией *= с uint16_MAX
1545   Вызывает JsonObject->SetNumberField(TEXT("x"), static_cast<uint16>(NormalizedLocation.X))
1546   Вызывает JsonObject->SetNumberField(TEXT("y"), static_cast<uint16>(NormalizedLocation.Y))
1548   Объявляет — FText TextboxContents;
1549   Если (FocusedWidget->GetType() == TEXT("SEditableText"))
1551     Объявляет — SEditableText* TextBox = static_cast<SEditableText*>(FocusedWidget.Get());
1552     Записывает в TextboxContents значение TextBox->GetText()
1554   Иначе
1554     Если (FocusedWidget->GetType() == TEXT("SMultiLineEditableText"))
1556       Объявляет — SMultiLineEditableText* TextBox = static_cast<SMultiLineEditableText*>(FocusedWidget.Get());
1557       Записывает в TextboxContents значение TextBox->GetText()
1560   Вызывает JsonObject->SetStringField(TEXT("contents"), TextboxContents.ToString())
1563 Объявляет — FString Descriptor;
1564 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Descriptor);
1565 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
1567 Объявляет — FBufferArchive Buffer;
1568 Операция — Buffer << Descriptor
1569 Объявляет — TArray<uint8> Data(Buffer.GetData(), Buffer.Num());
1571 Вызывает OnSendMessage.Broadcast("Command", FMemoryReader(Data))
```

<a id="sym-465374"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindRoutingMessageWidget

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.cpp, строка 1575 · function

```
FWidgetPath UE::PixelStreamingInput::FPixelStreamingInputHandler::FindRoutingMessageWidget(const FVector2D & Location) const
```

AST · строки 1575–1587

```
1577 Если (TSharedPtr<SWindow> PlaybackWindowPinned = TargetWindow.Pin())
1579   Если (PlaybackWindowPinned->AcceptsInput())
1581     Объявляет — bool bIgnoreEnabledStatus = false;
1582     Объявляет — TArray<FWidgetAndPointer> WidgetsAndCursors = PlaybackWindowPinned->GetHittestGrid().GetBubblePath(Location, FSlateApplication::Get().GetCursorRadius(), bIgnoreEnabledStatus);
1583     Возвращает FWidgetPath(MoveTemp(WidgetsAndCursors))
1586 Возвращает FWidgetPath()
```

<a id="sym-465375"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 21 · prototype

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::FPixelStreamingInputHandler(TSharedPtr<FPixelStreamingApplicationWrapper> InApplicationWrapper,const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465277)

<a id="sym-465376"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::~FPixelStreamingInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 23 · prototype

```
UE::PixelStreamingInput::FPixelStreamingInputHandler::~FPixelStreamingInputHandler()
```

[Разбор связанной реализации](symbols-0466.md#sym-465308)

<a id="sym-465377"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 25 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0466.md#sym-465315)

<a id="sym-465378"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SendControllerEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 28 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SendControllerEvents()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-465379"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 31 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465323)

Комментарий исходника

```
Set which MessageHandler will route input
```

<a id="sym-465380"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetCommandHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 34 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetCommandHandler(const FString & CommandName,const CommandHandlerFn & Handler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465356)

Комментарий исходника

```
Register a custom function to execute when command JSON is received.
```

<a id="sym-465381"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetElevatedCheck

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 36 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetElevatedCheck(const TFunction<bool (FString)> & CheckFn)
```

[Разбор связанной реализации](symbols-0466.md#sym-465357)

<a id="sym-465382"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::IsElevated

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 37 · prototype

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::IsElevated(const FString & Id)
```

[Разбор связанной реализации](symbols-0466.md#sym-465358)

<a id="sym-465383"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::Exec

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 40 · prototype

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465324)

Комментарий исходника

```
Exec handler to allow console commands to be passed through for debugging
```

<a id="sym-465384"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 44 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0466.md#sym-465325)

Комментарий исходника

```
IInputInterface pass through functions
```

<a id="sym-465385"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValues

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 45 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0466.md#sym-465326)

<a id="sym-465386"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 46 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::OnMessage(FString SourceId,TArray<uint8> Buffer)
```

[Разбор связанной реализации](symbols-0466.md#sym-465316)

<a id="sym-465387"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 47 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetWindow(TWeakPtr<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-0466.md#sym-465317)

<a id="sym-465388"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 48 · prototype

```
TWeakPtr<SWindow> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetWindow()
```

[Разбор связанной реализации](symbols-0466.md#sym-465318)

<a id="sym-465389"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 49 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetViewport(TWeakPtr<SViewport> InViewport)
```

[Разбор связанной реализации](symbols-0466.md#sym-465321)

<a id="sym-465390"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 50 · prototype

```
TWeakPtr<SViewport> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetViewport()
```

[Разбор связанной реализации](symbols-0466.md#sym-465322)

<a id="sym-465391"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 51 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetTargetScreenRect(TWeakPtr<FIntRect> InScreenRect)
```

[Разбор связанной реализации](symbols-0466.md#sym-465319)

<a id="sym-465392"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 52 · prototype

```
TWeakPtr<FIntRect> UE::PixelStreamingInput::FPixelStreamingInputHandler::GetTargetScreenRect()
```

[Разбор связанной реализации](symbols-0466.md#sym-465320)

<a id="sym-465393"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::IsFakingTouchEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 53 · function

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::IsFakingTouchEvents() const
```

AST · строки 53–53

```
53 Возвращает bFakingTouchEvents
```

<a id="sym-465394"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::RegisterMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 54 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::RegisterMessageHandler(const FString & MessageType,const MessageHandlerFn & Handler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465309)

<a id="sym-465395"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 55 · prototype

```
MessageHandlerFn UE::PixelStreamingInput::FPixelStreamingInputHandler::FindMessageHandler(const FString & MessageType)
```

[Разбор связанной реализации](symbols-0466.md#sym-465310)

<a id="sym-465396"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::SetInputType

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 56 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::SetInputType(EPixelStreamingInputType InInputType)
```

Выполняет присваивание InputType из InInputType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в InputType значение InInputType
```

<a id="sym-465397"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetMotionControllerDeviceTypeName

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 58 · prototype

```
FName UE::PixelStreamingInput::FPixelStreamingInputHandler::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465311)

Комментарий исходника

```
IMotionController Interface
```

<a id="sym-465398"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerOrientationAndPosition

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 59 · prototype

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465312)

<a id="sym-465399"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerTrackingStatus

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 60 · prototype

```
ETrackingStatus UE::PixelStreamingInput::FPixelStreamingInputHandler::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465313)

<a id="sym-465400"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::EnumerateSources

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 61 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465314)

<a id="sym-465401"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyChar

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 69 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyChar(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465327)

Комментарий исходника

```
Key press handling
```

<a id="sym-465402"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyDown

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 70 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyDown(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465328)

<a id="sym-465403"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyUp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 71 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnKeyUp(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465329)

<a id="sym-465404"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchStarted

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 75 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchStarted(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465330)

Комментарий исходника

```
Touch handling
```

<a id="sym-465405"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchMoved

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 76 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchMoved(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465331)

<a id="sym-465406"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchEnded

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 77 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTouchEnded(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465332)

<a id="sym-465407"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 81 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerConnected(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465333)

Комментарий исходника

```
Controller handling
```

<a id="sym-465408"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerAnalog

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 82 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerAnalog(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465334)

<a id="sym-465409"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonPressed

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 83 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonPressed(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465335)

<a id="sym-465410"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 84 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerButtonReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465336)

<a id="sym-465411"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 85 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnControllerDisconnected(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465337)

<a id="sym-465412"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseEnter

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 89 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseEnter(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465338)

Комментарий исходника

```
Mouse handling
```

<a id="sym-465413"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseLeave

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 90 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseLeave(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465339)

<a id="sym-465414"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseUp

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 91 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseUp(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465340)

<a id="sym-465415"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDown

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 92 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDown(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465341)

<a id="sym-465416"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseMove

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 93 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseMove(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465342)

<a id="sym-465417"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseWheel

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 94 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseWheel(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465343)

<a id="sym-465418"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDoubleClick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 95 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnMouseDoubleClick(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465344)

<a id="sym-465419"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXREyeViews

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 99 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXREyeViews(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465347)

Комментарий исходника

```
XR handling
```

<a id="sym-465420"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRHMDTransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 100 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRHMDTransform(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465348)

<a id="sym-465421"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRControllerTransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 101 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRControllerTransform(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465349)

<a id="sym-465422"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonPressed

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 102 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonPressed(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465352)

<a id="sym-465423"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouched

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 103 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouched(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465350)

<a id="sym-465424"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouchReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 104 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonTouchReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465351)

<a id="sym-465425"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonReleased

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 105 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRButtonReleased(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465353)

<a id="sym-465426"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRAnalog

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 106 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRAnalog(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465354)

<a id="sym-465427"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRSystem

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 107 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnXRSystem(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465355)

<a id="sym-465428"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnCommand

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 111 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnCommand(FString SourceId,FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465363)

Комментарий исходника

```
Command handling
```

<a id="sym-465429"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleUIInteraction

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 115 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleUIInteraction(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465364)

Комментарий исходника

```
UI Interaction handling
```

<a id="sym-465430"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 119 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::HandleOnTextboxEntry(FMemoryReader Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465365)

Комментарий исходника

```
Textbox Entry handling
```

<a id="sym-465431"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 124 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::PopulateDefaultCommandHandlers()
```

[Разбор связанной реализации](symbols-0466.md#sym-465359)

Комментарий исходника

```
Populate default command handlers for data channel messages sent with "{ type: "Command" }".
```

<a id="sym-465432"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ExtractWebXRMatrix

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 129 · prototype

```
FMatrix UE::PixelStreamingInput::FPixelStreamingInputHandler::ExtractWebXRMatrix(FMemoryReader & Ar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465345)

Комментарий исходника

```
Extract 4x4 WebXR ordered matrix and convert to FMatrix.
```

<a id="sym-465433"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::WebXRMatrixToUETransform

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 137 · prototype

```
FTransform UE::PixelStreamingInput::FPixelStreamingInputHandler::WebXRMatrixToUETransform(FMatrix Mat)
```

[Разбор связанной реализации](symbols-0466.md#sym-465346)

Комментарий исходника

```
Converts the 'Y up' 'right handed' WebXR coordinate system transform to Unreal's 'Z up'
'left handed' coordinate system. Note: Ignores scale.
Assumes WebXR conforms to the following: (https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Geometry)
@return A 4x4 z-up transform matrix for use with UE.
```

<a id="sym-465434"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ConvertFromNormalizedScreenLocation

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 139 · prototype

```
FIntPoint UE::PixelStreamingInput::FPixelStreamingInputHandler::ConvertFromNormalizedScreenLocation(const FVector2D & ScreenLocation,bool bIncludeOffset=true)
```

[Разбор связанной реализации](symbols-0466.md#sym-465367)

<a id="sym-465435"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindRoutingMessageWidget

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 140 · prototype

```
FWidgetPath UE::PixelStreamingInput::FPixelStreamingInputHandler::FindRoutingMessageWidget(const FVector2D & Location) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465374)

<a id="sym-465436"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::TranslateMouseButtonToKey

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 141 · prototype

```
FKey UE::PixelStreamingInput::FPixelStreamingInputHandler::TranslateMouseButtonToKey(const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0466.md#sym-465371)

<a id="sym-465437"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::ProcessLatestAnalogInputFromThisTick

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 182 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::ProcessLatestAnalogInputFromThisTick()
```

[Разбор связанной реализации](symbols-0466.md#sym-465369)

Комментарий исходника

```
Forwards the latest analog input received for each key this tick.
```

<a id="sym-465438"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::BroadcastActiveTouchMoveEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 188 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::BroadcastActiveTouchMoveEvents()
```

[Разбор связанной реализации](symbols-0466.md#sym-465370)

Комментарий исходника

```
Sends Touch Moved events for any touch index which is currently down but wasn't already updated this frame
```

<a id="sym-465439"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 190 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputHandler::FindFocusedWidget()
```

[Разбор связанной реализации](symbols-0466.md#sym-465372)

<a id="sym-465440"></a>

## UE::PixelStreamingInput::FPixelStreamingInputHandler::FilterKey

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputHandler.h, строка 191 · prototype

```
bool UE::PixelStreamingInput::FPixelStreamingInputHandler::FilterKey(const FKey & Key)
```

[Разбор связанной реализации](symbols-0466.md#sym-465368)

<a id="sym-465441"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputMessage.cpp, строка 8 · function

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage()
```

AST · строки 8–12

```
9 Инициализирует — : Id(++CurrentId) , Structure({})
11 Пустое тело функции.
```

<a id="sym-465442"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputMessage.cpp, строка 14 · function

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(uint8 InId)
```

AST · строки 14–24

```
15 Инициализирует — : Id(InId) , Structure({})
20 Если (InId > CurrentId && InId != 255)
22   Записывает в CurrentId значение InId
```

<a id="sym-465443"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputMessage.cpp, строка 26 · function

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(TArray<EPixelStreamingMessageTypes> InStructure)
```

AST · строки 26–30

```
27 Инициализирует — : Id(++CurrentId) , Structure(InStructure)
29 Пустое тело функции.
```

<a id="sym-465444"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputMessage.cpp, строка 32 · function

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(uint8 InId,TArray<EPixelStreamingMessageTypes> InStructure)
```

AST · строки 32–42

```
33 Инициализирует — : Id(InId) , Structure(InStructure)
38 Если (InId > CurrentId && InId != 255)
40   Записывает в CurrentId значение InId
```

<a id="sym-465445"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.cpp, строка 14 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::StartupModule()
```

AST · строки 14–28

```
16 Если (!FSlateApplication::IsInitialized())
18   Завершает вызов без значения
21 Вызывает PopulateProtocol()
23 Записывает в InputDevice значение FPixelStreamingInputDevice::GetInputDevice()
25 Вызывает Settings::InitialiseSettings()
27 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-465446"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.cpp, строка 30 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::ShutdownModule()
```

AST · строки 30–33

```
32 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-465447"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.cpp, строка 35 · function

```
TSharedPtr<IPixelStreamingInputHandler> UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputHandler()
```

AST · строки 35–45

```
37 Объявляет — TSharedPtr<FPixelStreamingApplicationWrapper> PixelStreamerApplicationWrapper = MakeShareable(new FPixelStreamingApplicationWrapper(FSlateApplication::Get().GetPlatformApplication()));
38 Объявляет — TSharedPtr<FGenericApplicationMessageHandler> BaseHandler = FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler();
39 Объявляет — TSharedPtr<IPixelStreamingInputHandler> InputHandler = MakeShared<FPixelStreamingInputHandler>(PixelStreamerApplicationWrapper, BaseHandler);
42 Вызывает InputDevice->AddInputHandler(InputHandler)
44 Возвращает InputHandler
```

<a id="sym-465448"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.cpp, строка 47 · function

```
TSharedPtr<IInputDevice> UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 47–50

```
49 Возвращает InputDevice
```

<a id="sym-465449"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::PopulateProtocol

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.cpp, строка 52 · function

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::PopulateProtocol()
```

AST · строки 52–181

```
61 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("IFrameRequest", FPixelStreamingInputMessage(0))
62 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("RequestQualityControl", FPixelStreamingInputMessage(1))
63 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("FpsRequest", FPixelStreamingInputMessage(2))
64 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("AverageBitrateRequest", FPixelStreamingInputMessage(3))
65 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("StartStreaming", FPixelStreamingInputMessage(4))
66 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("StopStreaming", FPixelStreamingInputMessage(5))
67 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("LatencyTest", FPixelStreamingInputMessage(6, { EType::String }))
68 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("RequestInitialSettings", FPixelStreamingInputMessage(7))
69 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("TestEcho", FPixelStreamingInputMessage(8, { EType::String }))
75 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("UIInteraction", FPixelStreamingInputMessage(50, { EType::String }))
76 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("Command", FPixelStreamingInputMessage(51, { EType::String }))
77 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("TextboxEntry", FPixelStreamingInputMessage(52, { EType::String }))
81 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("KeyDown", FPixelStreamingInputMessage(60, { EType::Uint8, EType::Uint8 }))
82 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("KeyUp", FPixelStreamingInputMessage(61, { EType::Uint8 }))
83 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("KeyPress", FPixelStreamingInputMessage(62, { EType::Uint16 }))
86 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseEnter", FPixelStreamingInputMessage(70))
87 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseLeave", FPixelStreamingInputMessage(71))
88 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseDown", FPixelStreamingInputMessage(72, { EType::Uint8, EType::Uint16, EType::Uint16 }))
89 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseUp", FPixelStreamingInputMessage(73, { EType::Uint8, EType::Uint16, EType::Uint16 }))
90 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseMove", FPixelStreamingInputMessage(74, { EType::Uint16, EType::Uint16, EType::Uint16, EType::Uint16 }))
91 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseWheel", FPixelStreamingInputMessage(75, { EType::Int16, EType::Uint16, EType::Uint16 }))
92 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("MouseDouble", FPixelStreamingInputMessage(76, { EType::Uint8, EType::Uint16, EType::Uint16 }))
95 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("TouchStart", FPixelStreamingInputMessage(80, { EType::Uint8, EType::Uint16, EType::Uint16, EType::Uint8, EType::Uint8, EType::Uint8 }))
96 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("TouchEnd", FPixelStreamingInputMessage(81, { EType::Uint8, EType::Uint16, EType::Uint16, EType::Uint8, EType::Uint8, EType::Uint8 }))
97 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("TouchMove", FPixelStreamingInputMessage(82, { EType::Uint8, EType::Uint16, EType::Uint16, EType::Uint8, EType::Uint8, EType::Uint8 }))
100 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("GamepadButtonPressed", FPixelStreamingInputMessage(90, { EType::Uint8, EType::Uint8, EType::Uint8 }))
101 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("GamepadButtonReleased", FPixelStreamingInputMessage(91, { EType::Uint8, EType::Uint8, EType::Uint8 }))
102 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("GamepadAnalog", FPixelStreamingInputMessage(92, { EType::Uint8, EType::Uint8, EType::Double }))
103 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("GamepadConnected", FPixelStreamingInputMessage(93))
104 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("GamepadDisconnected", FPixelStreamingInputMessage(94, { EType::Uint8 }))
108 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XREyeViews", FPixelStreamingInputMessage(109, { // Left eye transform (4x4 matrix) EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, // Left eye perspective projection (4x4 matrix) EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, // Right eye transform (4x4 matrix) EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, // Right eye perspective projection (4x4 matrix) EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, // HMD 4x4 Transform EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, }))
135 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRHMDTransform", FPixelStreamingInputMessage(110, { // 4x4 Transform EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, }))
142 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRControllerTransform", FPixelStreamingInputMessage(111, {// 4x4 Transform EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, EType::Float, // Handedness (L, R, Any) EType::Uint8 }))
151 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRButtonPressed", FPixelStreamingInputMessage(112,// Handedness, ButtonIdx, IsRepeat, PressedAmount { EType::Uint8, EType::Uint8, EType::Uint8, EType::Double }))
153 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRButtonTouched", FPixelStreamingInputMessage(113,// Handedness, ButtonIdx, IsRepeat { EType::Uint8, EType::Uint8, EType::Uint8 }))
155 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRButtonReleased", FPixelStreamingInputMessage(114,// Handedness, ButtonIdx, IsRepeat { EType::Uint8, EType::Uint8, EType::Uint8 }))
159 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRAnalog", FPixelStreamingInputMessage(115, { EType::Uint8, EType::Uint8, EType::Double }))
161 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRSystem", FPixelStreamingInputMessage(116, { EType::Uint8 }))
162 Вызывает FPixelStreamingInputProtocol::ToStreamerProtocol.Add("XRButtonTouchReleased", FPixelStreamingInputMessage(117,// Handedness, ButtonIdx, IsRepeat { EType::Uint8, EType::Uint8, EType::Uint8 }))
166 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("QualityControlOwnership", FPixelStreamingInputMessage(0))
167 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("Response", FPixelStreamingInputMessage(1))
168 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("Command", FPixelStreamingInputMessage(2))
169 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("FreezeFrame", FPixelStreamingInputMessage(3))
170 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("UnfreezeFrame", FPixelStreamingInputMessage(4))
171 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("VideoEncoderAvgQP", FPixelStreamingInputMessage(5))
172 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("LatencyTest", FPixelStreamingInputMessage(6))
173 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("InitialSettings", FPixelStreamingInputMessage(7))
174 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("FileExtension", FPixelStreamingInputMessage(8))
175 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("FileMimeType", FPixelStreamingInputMessage(9))
176 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("FileContents", FPixelStreamingInputMessage(10))
177 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("TestEcho", FPixelStreamingInputMessage(11))
178 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("InputControlOwnership", FPixelStreamingInputMessage(12))
179 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("GamepadResponse", FPixelStreamingInputMessage(13))
180 Вызывает FPixelStreamingInputProtocol::FromStreamerProtocol.Add("Protocol", FPixelStreamingInputMessage(255))
```

<a id="sym-465450"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.h, строка 13 · prototype

```
TSharedPtr<IPixelStreamingInputHandler> UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputHandler()
```

[Разбор связанной реализации](symbols-0466.md#sym-465447)

<a id="sym-465451"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.h, строка 17 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::StartupModule()
```

[Разбор связанной реализации](symbols-0466.md#sym-465445)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-465452"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::ShutdownModule

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.h, строка 18 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0466.md#sym-465446)

<a id="sym-465453"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.h, строка 22 · prototype

```
TSharedPtr<IInputDevice> UE::PixelStreamingInput::FPixelStreamingInputModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0466.md#sym-465448)

Комментарий исходника

```
IInputDeviceModule implementation
```

<a id="sym-465454"></a>

## UE::PixelStreamingInput::FPixelStreamingInputModule::PopulateProtocol

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputModule.h, строка 27 · prototype

```
void UE::PixelStreamingInput::FPixelStreamingInputModule::PopulateProtocol()
```

[Разбор связанной реализации](symbols-0466.md#sym-465449)

<a id="sym-465455"></a>

## FPixelStreamingInputProtocol::ToJson

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocol.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FJsonObject> FPixelStreamingInputProtocol::ToJson(EPixelStreamingMessageDirection Direction)
```

AST · строки 11–64

```
13 Объявляет — TSharedPtr<FJsonObject> ProtocolJson = MakeShareable(new FJsonObject());
14 Объявляет — FInputProtocolMap MessageProtocol = (Direction == EPixelStreamingMessageDirection::ToStreamer) ? FPixelStreamingInputProtocol::ToStreamerProtocol : FPixelStreamingInputProtocol::FromStreamerProtocol;
19 Вызывает ProtocolJson->SetField(TEXT("Direction"), MakeShared<FJsonValueNumber>(static_cast<uint8>(Direction)))
20 Вызывает MessageProtocol.Apply([ProtocolJson](FString Key, FPixelStreamingInputMessage Value) { TSharedPtr<FJsonObject> MessageJson = MakeShareable(new FJsonObject()); MessageJson->SetField(TEXT("id"), MakeShared<FJsonValueNumber>(Value.GetID())); TArray<EPixelStreamingMessageTypes> Structure = Value.GetStructure(); TArray<TSharedPtr<FJsonValue>> StructureJson; for (auto It = Structure.CreateIterator(); It; ++It) { FString Text; switch (*It) { case EPixelStreamingMessageTypes::Uint8: Text = "uint8"; break; case EPixelStreamingMessageTypes::Uint16: Text = "uint16"; break; case EPixelStreamingMessageTypes::Int16: Text = "int16"; break; case EPixelStreamingMessageTypes::Float: Text = "float"; break; case EPixelStreamingMessageTypes::Double: Text = "double"; break; case EPixelStreamingMessageTypes::String: Text = "string"; break; case EPixelStreamingMessageTypes::Undefined: case EPixelStreamingMessageTypes::Variable: default: Text = ""; } TSharedRef<FJsonValueString> JsonValue = MakeShareable(new FJsonValueString(*Text)); StructureJson.Add(JsonValue); } MessageJson->SetArrayField(TEXT("structure"), StructureJson); ProtocolJson->SetField(*Key, MakeShared<FJsonValueObject>(MessageJson)); })
63 Возвращает ProtocolJson
```

<a id="sym-465456"></a>

## FPixelStreamingInputProtocol::ToJson::__anond710e8340102

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocol.cpp, строка 20 · function

```
FPixelStreamingInputProtocol::ToJson::__anond710e8340102(FString Key, FPixelStreamingInputMessage Value)
```

Лямбда AST · строки 20–61

```
20 Захват лямбды — [ProtocolJson]
21 Объявляет — TSharedPtr<FJsonObject> MessageJson = MakeShareable(new FJsonObject());
23 Вызывает MessageJson->SetField(TEXT("id"), MakeShared<FJsonValueNumber>(Value.GetID()))
25 Объявляет — TArray<EPixelStreamingMessageTypes> Structure = Value.GetStructure();
26 Объявляет — TArray<TSharedPtr<FJsonValue>> StructureJson;
27 Цикл — for (auto It = Structure.CreateIterator(); It; ++It)
29   Объявляет — FString Text;
30   Выбор ветви — switch (*It)
32     Ветка EPixelStreamingMessageTypes::Uint8
33       Записывает в Text значение "uint8"
34       Выходит из ближайшего цикла или switch — break;
35     Ветка EPixelStreamingMessageTypes::Uint16
36       Записывает в Text значение "uint16"
37       Выходит из ближайшего цикла или switch — break;
38     Ветка EPixelStreamingMessageTypes::Int16
39       Записывает в Text значение "int16"
40       Выходит из ближайшего цикла или switch — break;
41     Ветка EPixelStreamingMessageTypes::Float
42       Записывает в Text значение "float"
43       Выходит из ближайшего цикла или switch — break;
44     Ветка EPixelStreamingMessageTypes::Double
45       Записывает в Text значение "double"
46       Выходит из ближайшего цикла или switch — break;
47     Ветка EPixelStreamingMessageTypes::String
48       Записывает в Text значение "string"
49       Выходит из ближайшего цикла или switch — break;
50     Ветка EPixelStreamingMessageTypes::Undefined
51     Ветка EPixelStreamingMessageTypes::Variable
52     Ветка default
53       Записывает в Text значение ""
55   Объявляет — TSharedRef<FJsonValueString> JsonValue = MakeShareable(new FJsonValueString(*Text));
56   Вызывает StructureJson.Add(JsonValue)
58 Вызывает MessageJson->SetArrayField(TEXT("structure"), StructureJson)
60 Вызывает ProtocolJson->SetField(*Key, MakeShared<FJsonValueObject>(MessageJson))
```

<a id="sym-465457"></a>

## FInputProtocolMap::Add

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 6 · function

```
FPixelStreamingInputMessage & FInputProtocolMap::Add(FString Key,const FPixelStreamingInputMessage & Value)
```

Границы Ctags · строки 6–10

```
8 Вызывает IPixelStreamingInputModule::Get().OnProtocolUpdated.Broadcast()
9 Возвращает InnerMap.Add(Key, Value)
```

<a id="sym-465458"></a>

## FInputProtocolMap::Remove

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 12 · function

```
int FInputProtocolMap::Remove(FString Key)
```

AST · строки 12–16

```
14 Вызывает IPixelStreamingInputModule::Get().OnProtocolUpdated.Broadcast()
15 Возвращает InnerMap.Remove(Key)
```

<a id="sym-465459"></a>

## FInputProtocolMap::GetOrAdd

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 18 · function

```
FPixelStreamingInputMessage & FInputProtocolMap::GetOrAdd(FString Key)
```

Границы Ctags · строки 18–27

```
20 Если (InnerMap.Contains(Key))
22   Возвращает InnerMap[Key]
25 Вызывает IPixelStreamingInputModule::Get().OnProtocolUpdated.Broadcast()
26 Возвращает InnerMap.Add(Key)
```

<a id="sym-465460"></a>

## FInputProtocolMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 29 · function

```
FPixelStreamingInputMessage * FInputProtocolMap::Find(FString Key)
```

Возвращает результат InnerMap.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает InnerMap.Find(Key)
```

<a id="sym-465461"></a>

## FInputProtocolMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 34 · function

```
const FPixelStreamingInputMessage * FInputProtocolMap::Find(FString Key) const
```

Возвращает результат InnerMap.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает InnerMap.Find(Key)
```

<a id="sym-465462"></a>

## FInputProtocolMap::Clear

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 39 · function

```
void FInputProtocolMap::Clear()
```

AST · строки 39–43

```
41 Вызывает IPixelStreamingInputModule::Get().OnProtocolUpdated.Broadcast()
42 Вызывает InnerMap.Empty()
```

<a id="sym-465463"></a>

## FInputProtocolMap::IsEmpty

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 45 · function

```
bool FInputProtocolMap::IsEmpty() const
```

Возвращает результат InnerMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает InnerMap.IsEmpty()
```

<a id="sym-465464"></a>

## FInputProtocolMap::Apply

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/PixelStreamingInputProtocolMap.cpp, строка 50 · function

```
void FInputProtocolMap::Apply(const TFunction<void (FString,FPixelStreamingInputMessage)> & Visitor)
```

AST · строки 50–56

```
52 Перебор — for (auto&& [Key, Value] : InnerMap)
54   Вызывает Visitor(Key, Value)
```

<a id="sym-465465"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.cpp, строка 22 · function

```
void UE::PixelStreamingInput::Settings::CommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 22–42

```
24 Объявляет — FString ValueMatch(Match);
25 Вызывает ValueMatch.Append(TEXT("="))
26 Объявляет — FString Value;
27 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
29   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
31     Вызывает CVar->Set(true, ECVF_SetByCommandline)
33   Иначе
33     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
35       Вызывает CVar->Set(false, ECVF_SetByCommandline)
38 Иначе
38   Если (FParse::Param(FCommandLine::Get(), Match))
40     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-465466"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.cpp, строка 45 · function

```
void UE::PixelStreamingInput::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 45–50

```
47 Объявляет — T Value;
48 Если (FParse::Value(FCommandLine::Get(), Match, Value))
49   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-465467"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.cpp, строка 52 · function

```
void UE::PixelStreamingInput::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar,bool bStopOnSeparator)
```

AST · строки 52–57

```
54 Объявляет — FString Value;
55 Если (FParse::Value(FCommandLine::Get(), Match, Value, bStopOnSeparator))
56   Вызывает CVar->Set(*Value, ECVF_SetByCommandline)
```

<a id="sym-465468"></a>

## UE::PixelStreamingInput::Settings::OnFilteredKeysChanged

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.cpp, строка 59 · function

```
void UE::PixelStreamingInput::Settings::OnFilteredKeysChanged(IConsoleVariable * Var)
```

AST · строки 59–69

```
61 Объявляет — FString CommaList = Var->GetString();
62 Объявляет — TArray<FString> KeyStringArray;
63 Вызывает CommaList.ParseIntoArray(KeyStringArray, TEXT(","), true)
64 Вызывает FilteredKeys.Empty()
65 Перебор — for (auto&& KeyString : KeyStringArray)
67   Вызывает FilteredKeys.Add(FKey(*KeyString))
```

<a id="sym-465469"></a>

## UE::PixelStreamingInput::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.cpp, строка 71 · function

```
void UE::PixelStreamingInput::Settings::InitialiseSettings()
```

AST · строки 71–80

```
73 Вызывает CVarPixelStreamingInputKeyFilter.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnFilteredKeysChanged))
76 Вызывает CommandLineParseValue(TEXT("PixelStreamingKeyFilter="), CVarPixelStreamingInputKeyFilter)
79 Вызывает CommandLineParseOption(TEXT("AllowPixelStreamingCommands"), CVarPixelStreamingInputAllowConsoleCommands)
```

<a id="sym-465470"></a>

## UE::PixelStreamingInput::Settings::InitialiseSettings

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.h, строка 18 · prototype

```
void UE::PixelStreamingInput::Settings::InitialiseSettings()
```

[Разбор связанной реализации](symbols-0466.md#sym-465469)

<a id="sym-465471"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseOption

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.h, строка 19 · prototype

```
void UE::PixelStreamingInput::Settings::CommandLineParseOption()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 79](symbols-0466.md#sym-465469)

<a id="sym-465472"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.h, строка 21 · prototype

```
void UE::PixelStreamingInput::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

[Разбор связанной реализации](symbols-0466.md#sym-465466)

<a id="sym-465473"></a>

## UE::PixelStreamingInput::Settings::CommandLineParseValue

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Settings.h, строка 22 · prototype

```
void UE::PixelStreamingInput::Settings::CommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<FString> & CVar,bool bStopOnSeparator=false)
```

[Разбор связанной реализации](symbols-0466.md#sym-465467)

<a id="sym-465474"></a>

## UE::PixelStreamingInput::ExtendJsonWithField

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Utils.h, строка 13 · function

```
void UE::PixelStreamingInput::ExtendJsonWithField(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

AST · строки 13–32

```
15 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
17 Если (!Descriptor.IsEmpty())
19   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
20   Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
22     Записывает в Success значение false
23     Завершает вызов без значения
27 Объявляет — TSharedRef<FJsonValueString> JsonValueObject = MakeShareable(new FJsonValueString(StringValue));
28 Вызывает JsonObject->SetField(FieldName, JsonValueObject)
30 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&NewDescriptor);
31 Записывает в Success значение FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
```

<a id="sym-465475"></a>

## UE::PixelStreamingInput::ExtractJsonFromDescriptor

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Private/Utils.h, строка 34 · function

```
void UE::PixelStreamingInput::ExtractJsonFromDescriptor(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

AST · строки 34–75

```
43 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
45 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
46 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
48   Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr = &JsonObject;
51   Объявляет — FString OriginalFieldName = FieldName;
52   Если (FieldName.Contains(TEXT(".")))
54     Объявляет — TArray<FString> FieldComponents;
55     Вызывает FieldName.ParseIntoArray(FieldComponents, TEXT("."))
56     Записывает в FieldName значение FieldComponents.Pop()
58     Перебор — for (const FString& FieldComponent : FieldComponents)
60       Если (!(*JsonObjectPtr)->TryGetObjectField(FieldComponent, JsonObjectPtr))
63         Записывает в Success значение (*JsonObjectPtr)->TryGetStringField(OriginalFieldName, StringValue)
64         Завершает вызов без значения
69   Записывает в Success значение (*JsonObjectPtr)->TryGetStringField(FieldName, StringValue)
71 Иначе
73   Записывает в Success значение false
```

<a id="sym-465476"></a>

## UPixelStreamingSettings::GetCategoryName

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/EditorPixelStreamingSettings.h, строка 52 · prototype

```
FName UPixelStreamingSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465233)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-465477"></a>

## UPixelStreamingSettings::GetSectionText

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/EditorPixelStreamingSettings.h, строка 54 · prototype

```
FText UPixelStreamingSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465234)

<a id="sym-465478"></a>

## UPixelStreamingSettings::PostEditChangeProperty

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/EditorPixelStreamingSettings.h, строка 59 · prototype

```
void UPixelStreamingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0466.md#sym-465235)

<a id="sym-465479"></a>

## IPixelStreamingInputHandler::OnMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 26 · prototype

```
void IPixelStreamingInputHandler::OnMessage(FString SourceId,TArray<uint8> Buffer)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465480"></a>

## IPixelStreamingInputHandler::SetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 32 · prototype

```
void IPixelStreamingInputHandler::SetTargetViewport(TWeakPtr<SViewport> InTargetViewport)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465481"></a>

## IPixelStreamingInputHandler::GetTargetViewport

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 38 · prototype

```
TWeakPtr<SViewport> IPixelStreamingInputHandler::GetTargetViewport()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465482"></a>

## IPixelStreamingInputHandler::SetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 44 · prototype

```
void IPixelStreamingInputHandler::SetTargetWindow(TWeakPtr<SWindow> InTargetWindow)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465483"></a>

## IPixelStreamingInputHandler::GetTargetWindow

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 50 · prototype

```
TWeakPtr<SWindow> IPixelStreamingInputHandler::GetTargetWindow()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465484"></a>

## IPixelStreamingInputHandler::SetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 57 · prototype

```
void IPixelStreamingInputHandler::SetTargetScreenRect(TWeakPtr<FIntRect> InTargetScreenRect)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465485"></a>

## IPixelStreamingInputHandler::GetTargetScreenRect

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 63 · prototype

```
TWeakPtr<FIntRect> IPixelStreamingInputHandler::GetTargetScreenRect()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465486"></a>

## IPixelStreamingInputHandler::IsFakingTouchEvents

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 70 · prototype

```
bool IPixelStreamingInputHandler::IsFakingTouchEvents() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465487"></a>

## IPixelStreamingInputHandler::RegisterMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 86 · prototype

```
void IPixelStreamingInputHandler::RegisterMessageHandler(const FString & MessageType,const MessageHandlerFn & Handler)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465488"></a>

## IPixelStreamingInputHandler::SetCommandHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 101 · prototype

```
void IPixelStreamingInputHandler::SetCommandHandler(const FString & CommandName,const CommandHandlerFn & Handler)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465489"></a>

## IPixelStreamingInputHandler::SetElevatedCheck

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 108 · prototype

```
void IPixelStreamingInputHandler::SetElevatedCheck(const TFunction<bool (FString)> & CheckFn)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465490"></a>

## IPixelStreamingInputHandler::IsElevated

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 116 · prototype

```
bool IPixelStreamingInputHandler::IsElevated(const FString & Id)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465491"></a>

## IPixelStreamingInputHandler::FindMessageHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 124 · prototype

```
MessageHandlerFn IPixelStreamingInputHandler::FindMessageHandler(const FString & MessageType)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465492"></a>

## IPixelStreamingInputHandler::SetInputType

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 129 · prototype

```
void IPixelStreamingInputHandler::SetInputType(EPixelStreamingInputType InputType)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465493"></a>

## IPixelStreamingInputHandler::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputHandler.h, строка 131 · prototype

```
IPixelStreamingInputHandler::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSendMessage,FString,FMemoryReader)
```

Явное объявление · строки 131–131

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSendMessage,FString,FMemoryReader). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-465494"></a>

## IPixelStreamingInputModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputModule.h, строка 22 · function

```
IPixelStreamingInputModule & IPixelStreamingInputModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IPixelStreamingInputModule>("PixelStreamingInput")
```

<a id="sym-465495"></a>

## IPixelStreamingInputModule::IsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputModule.h, строка 32 · function

```
bool IPixelStreamingInputModule::IsAvailable()
```

AST · строки 32–32

```
32 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreamingInput")
```

<a id="sym-465496"></a>

## IPixelStreamingInputModule::CreateInputHandler

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputModule.h, строка 39 · prototype

```
TSharedPtr<IPixelStreamingInputHandler> IPixelStreamingInputModule::CreateInputHandler()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465497"></a>

## IPixelStreamingInputModule::CreateInputDevice

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputModule.h, строка 46 · prototype

```
TSharedPtr<class IInputDevice> IPixelStreamingInputModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465498"></a>

## IPixelStreamingInputModule::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/IPixelStreamingInputModule.h, строка 48 · prototype

```
IPixelStreamingInputModule::DECLARE_MULTICAST_DELEGATE(FOnProtocolUpdated)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProtocolUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-465499"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 14 · prototype

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage()
```

[Разбор связанной реализации](symbols-0466.md#sym-465441)

Комментарий исходника

```
Emtpy constructor. Sets ID to next available ID, and Structure to []
```

<a id="sym-465500"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 17 · prototype

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(uint8 InId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465442)

Комментарий исходника

```
Constructor taking an ID. Sets Structure to []
```

<a id="sym-465501"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 20 · prototype

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(TArray<EPixelStreamingMessageTypes> InStructure)
```

[Разбор связанной реализации](symbols-0466.md#sym-465443)

Комментарий исходника

```
Constructor taking a Structure. Sets ID to next available ID
```

<a id="sym-465502"></a>

## FPixelStreamingInputMessage::FPixelStreamingInputMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 23 · prototype

```
FPixelStreamingInputMessage::FPixelStreamingInputMessage(uint8 InId,TArray<EPixelStreamingMessageTypes> InStructure)
```

[Разбор связанной реализации](symbols-0466.md#sym-465444)

Комментарий исходника

```
Constructor taking an ID and a Structure
```

<a id="sym-465503"></a>

## FPixelStreamingInputMessage::GetByteLength

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 26 · function

```
uint8 FPixelStreamingInputMessage::GetByteLength() const
```

AST · строки 26–26

```
26 Возвращает 0
```

<a id="sym-465504"></a>

## FPixelStreamingInputMessage::GetID

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 27 · function

```
uint8 FPixelStreamingInputMessage::GetID() const
```

AST · строки 27–27

```
27 Возвращает Id
```

<a id="sym-465505"></a>

## FPixelStreamingInputMessage::GetStructure

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputMessage.h, строка 28 · function

```
TArray<EPixelStreamingMessageTypes> FPixelStreamingInputMessage::GetStructure() const
```

AST · строки 28–28

```
28 Возвращает Structure
```

<a id="sym-465506"></a>

## FPixelStreamingInputProtocol::ToJson

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocol.h, строка 19 · prototype

```
TSharedPtr<FJsonObject> FPixelStreamingInputProtocol::ToJson(EPixelStreamingMessageDirection Direction)
```

[Разбор связанной реализации](symbols-0466.md#sym-465455)

<a id="sym-465507"></a>

## FInputProtocolMap::Add

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 16 · prototype

```
FPixelStreamingInputMessage & FInputProtocolMap::Add(FString Key,const FPixelStreamingInputMessage & Value)
```

[Разбор связанной реализации](symbols-0466.md#sym-465457)

<a id="sym-465508"></a>

## FInputProtocolMap::Remove

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 17 · prototype

```
int FInputProtocolMap::Remove(FString Key)
```

[Разбор связанной реализации](symbols-0466.md#sym-465458)

<a id="sym-465509"></a>

## FInputProtocolMap::GetOrAdd

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 18 · prototype

```
FPixelStreamingInputMessage & FInputProtocolMap::GetOrAdd(FString Key)
```

[Разбор связанной реализации](symbols-0466.md#sym-465459)

<a id="sym-465510"></a>

## FInputProtocolMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 19 · prototype

```
FPixelStreamingInputMessage * FInputProtocolMap::Find(FString Key)
```

[Разбор связанной реализации](symbols-0466.md#sym-465460)

<a id="sym-465511"></a>

## FInputProtocolMap::Find

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 20 · prototype

```
const FPixelStreamingInputMessage * FInputProtocolMap::Find(FString Key) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465461)

<a id="sym-465512"></a>

## FInputProtocolMap::Clear

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 22 · prototype

```
void FInputProtocolMap::Clear()
```

[Разбор связанной реализации](symbols-0466.md#sym-465462)

<a id="sym-465513"></a>

## FInputProtocolMap::IsEmpty

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 23 · prototype

```
bool FInputProtocolMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465463)

<a id="sym-465514"></a>

## FInputProtocolMap::Apply

Plugins/Media/PixelStreaming/Source/PixelStreamingInput/Public/PixelStreamingInputProtocolMap.h, строка 25 · prototype

```
void FInputProtocolMap::Apply(const TFunction<void (FString,FPixelStreamingInputMessage)> & Visitor)
```

[Разбор связанной реализации](symbols-0466.md#sym-465464)

<a id="sym-465515"></a>

## UE::PixelStreaming::GetNextAvailablePort

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Internal/SocketUtils.h, строка 9 · prototype

```
int UE::PixelStreaming::GetNextAvailablePort(TOptional<int> StartingPort=FNullOpt (0))
```

[Разбор связанной реализации](symbols-0466.md#sym-465664)

<a id="sym-465516"></a>

## UE::PixelStreamingServers::FCirrusWrapper::GetServerResourceDirectory

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.cpp, строка 13 · function

```
FString UE::PixelStreamingServers::FCirrusWrapper::GetServerResourceDirectory()
```

AST · строки 13–16

```
15 Возвращает FString(TEXT("SignallingWebServer"))
```

<a id="sym-465517"></a>

## UE::PixelStreamingServers::FCirrusWrapper::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.cpp, строка 18 · function

```
void UE::PixelStreamingServers::FCirrusWrapper::Stop()
```

AST · строки 18–22

```
20 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Stopping Cirrus signalling server.")
21 Вызывает FMonitoredServerBase::Stop()
```

<a id="sym-465518"></a>

## UE::PixelStreamingServers::FCirrusWrapper::LaunchServerProcess

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.cpp, строка 24 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::FCirrusWrapper::LaunchServerProcess(FLaunchArgs & InLaunchArgs,FString ServerAbsPath,TMap<EEndpoint,FURL> & OutEndPoints)
```

AST · строки 24–48

```
26 Вызывает Utils::PopulateCirrusEndPoints(LaunchArgs, OutEndPoints)
32 Объявляет — bool bUseServerBinary = InLaunchArgs.ServerBinaryOverridePath.IsSet();
34 Объявляет — TSharedPtr<FMonitoredProcess> CirrusProcess = Utils::LaunchChildProcess( ServerAbsPath, LaunchArgs.ProcessArgs, FPaths::GetPathLeaf(ServerAbsPath), !bUseServerBinary);
40 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Cirrus signalling server running at: %ls", *OutEndPoints[EEndpoint::Signalling_Webserver].ToString(true))
42 Если (bPollUntilReady)
44   Записывает в Probe значение MakeUnique<FWebSocketProbe>(OutEndPoints[EEndpoint::Signalling_Streamer])
47 Возвращает CirrusProcess
```

<a id="sym-465519"></a>

## UE::PixelStreamingServers::FCirrusWrapper::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.cpp, строка 50 · function

```
bool UE::PixelStreamingServers::FCirrusWrapper::TestConnection()
```

AST · строки 50–70

```
52 Если (bIsReady)
54   Возвращает true
56 Иначе
58   Объявляет — bool bConnected = Probe->Probe();
59   Если (bConnected)
62     Вызывает Probe.Reset()
63     Возвращает true
65   Иначе
67     Возвращает false
```

<a id="sym-465520"></a>

## UE::PixelStreamingServers::FCirrusWrapper::FCirrusWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 15 · prototype

```
UE::PixelStreamingServers::FCirrusWrapper::FCirrusWrapper()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465521"></a>

## UE::PixelStreamingServers::FCirrusWrapper::~FCirrusWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 16 · prototype

```
UE::PixelStreamingServers::FCirrusWrapper::~FCirrusWrapper()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465522"></a>

## UE::PixelStreamingServers::FCirrusWrapper::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 23 · prototype

```
void UE::PixelStreamingServers::FCirrusWrapper::Stop()
```

[Разбор связанной реализации](symbols-0466.md#sym-465517)

Комментарий исходника

```
Begin FMonitoredServerBase interface
```

<a id="sym-465523"></a>

## UE::PixelStreamingServers::FCirrusWrapper::LaunchServerProcess

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 24 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::FCirrusWrapper::LaunchServerProcess(FLaunchArgs & InLaunchArgs,FString ServerAbsPath,TMap<EEndpoint,FURL> & OutEndPoints)
```

[Разбор связанной реализации](symbols-0466.md#sym-465518)

<a id="sym-465524"></a>

## UE::PixelStreamingServers::FCirrusWrapper::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 25 · prototype

```
bool UE::PixelStreamingServers::FCirrusWrapper::TestConnection()
```

[Разбор связанной реализации](symbols-0466.md#sym-465519)

<a id="sym-465525"></a>

## UE::PixelStreamingServers::FCirrusWrapper::GetServerResourceDirectory

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/CirrusWrapper.h, строка 26 · prototype

```
FString UE::PixelStreamingServers::FCirrusWrapper::GetServerResourceDirectory()
```

[Разбор связанной реализации](symbols-0466.md#sym-465516)

<a id="sym-465526"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::~FMonitoredServerBase

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 13 · function

```
UE::PixelStreamingServers::FMonitoredServerBase::~FMonitoredServerBase()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Stop()
```

<a id="sym-465527"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::FindServerAbsPath

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 18 · function

```
bool UE::PixelStreamingServers::FMonitoredServerBase::FindServerAbsPath(FLaunchArgs & InLaunchArgs,FString & OutServerAbsPath)
```

AST · строки 18–42

```
20 Объявляет — bool bUseServerBinary = InLaunchArgs.ServerBinaryOverridePath.IsSet();
22 Если (!bUseServerBinary)
24   Объявляет — bool bFoundServer = Utils::GetDownloadedServer(OutServerAbsPath, GetServerResourceDirectory());
25   Если (bFoundServer)
27     Возвращает true
29   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Downloaded server not found at - %ls", *OutServerAbsPath)
31 Иначе
33   Записывает в OutServerAbsPath значение InLaunchArgs.ServerBinaryOverridePath.GetValue()
34   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
35   Если (PlatformFile.FileExists(*OutServerAbsPath))
37     Возвращает true
39   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Server binary not found at - %ls", *OutServerAbsPath)
41 Возвращает false
```

<a id="sym-465528"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::LaunchImpl

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 44 · function

```
bool UE::PixelStreamingServers::FMonitoredServerBase::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

AST · строки 44–57

```
47 Записывает в EngineShutdownHandle значение FCoreDelegates::OnEnginePreExit.AddSP(this, &FMonitoredServerBase::Stop)
49 Объявляет — bool bFoundServerPath = FindServerAbsPath(InLaunchArgs, ServerRootAbsPath);
50 Если (!bFoundServerPath)
52   Возвращает false
55 Записывает в ServerProcess значение LaunchServerProcess(InLaunchArgs, ServerRootAbsPath, Endpoints)
56 Возвращает ServerProcess.IsValid()
```

<a id="sym-465529"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::GetPathOnDisk

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 59 · function

```
FString UE::PixelStreamingServers::FMonitoredServerBase::GetPathOnDisk()
```

AST · строки 59–62

```
61 Возвращает ServerRootAbsPath
```

<a id="sym-465530"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 64 · function

```
void UE::PixelStreamingServers::FMonitoredServerBase::Stop()
```

AST · строки 64–72

```
66 Если (ServerProcess)
68   Вызывает ServerProcess->Cancel()
69   Вызывает ServerProcess.Reset()
71 Вызывает FCoreDelegates::OnEnginePreExit.Remove(EngineShutdownHandle)
```

<a id="sym-465531"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.cpp, строка 74 · function

```
void UE::PixelStreamingServers::FMonitoredServerBase::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–82

```
81 Вызывает unimplemented()
```

<a id="sym-465532"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::~FMonitoredServerBase

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 18 · prototype

```
UE::PixelStreamingServers::FMonitoredServerBase::~FMonitoredServerBase()
```

[Разбор связанной реализации](symbols-0466.md#sym-465526)

<a id="sym-465533"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 21 · prototype

```
void UE::PixelStreamingServers::FMonitoredServerBase::Stop()
```

[Разбор связанной реализации](symbols-0466.md#sym-465530)

Комментарий исходника

```
Begin IServer
```

<a id="sym-465534"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::GetPathOnDisk

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 22 · prototype

```
FString UE::PixelStreamingServers::FMonitoredServerBase::GetPathOnDisk()
```

[Разбор связанной реализации](symbols-0466.md#sym-465529)

<a id="sym-465535"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 23 · prototype

```
void UE::PixelStreamingServers::FMonitoredServerBase::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

[Разбор связанной реализации](symbols-0466.md#sym-465531)

<a id="sym-465536"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::LaunchImpl

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 28 · prototype

```
bool UE::PixelStreamingServers::FMonitoredServerBase::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

[Разбор связанной реализации](symbols-0466.md#sym-465528)

<a id="sym-465537"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::LaunchServerProcess

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 29 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::FMonitoredServerBase::LaunchServerProcess(FLaunchArgs & InLaunchArgs,FString ServerAbsPath,TMap<EEndpoint,FURL> & OutEndpoints)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465538"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 35 · prototype

```
bool UE::PixelStreamingServers::FMonitoredServerBase::TestConnection()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465539"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::GetServerResourceDirectory

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 40 · prototype

```
FString UE::PixelStreamingServers::FMonitoredServerBase::GetServerResourceDirectory()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465540"></a>

## UE::PixelStreamingServers::FMonitoredServerBase::FindServerAbsPath

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/MonitoredServerBase.h, строка 42 · prototype

```
bool UE::PixelStreamingServers::FMonitoredServerBase::FindServerAbsPath(FLaunchArgs & InLaunchArgs,FString & OutServerAbsPath)
```

[Разбор связанной реализации](symbols-0466.md#sym-465527)

<a id="sym-465541"></a>

## UE::PixelStreamingServers::MakeCirrusServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServers.cpp, строка 10 · function

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeCirrusServer()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FCirrusWrapper>()
```

<a id="sym-465542"></a>

## UE::PixelStreamingServers::MakeSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServers.cpp, строка 15 · function

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeSignallingServer()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FSignallingServer>()
```

<a id="sym-465543"></a>

## UE::PixelStreamingServers::DownloadPixelStreamingServers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServers.cpp, строка 20 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::DownloadPixelStreamingServers(bool bSkipIfPresent)
```

Возвращает результат Utils::DownloadPixelStreamingServers с аргументами bSkipIfPresent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Utils::DownloadPixelStreamingServers(bSkipIfPresent)
```

<a id="sym-465544"></a>

## UE::PixelStreamingServers::MakeLegacySignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServers.cpp, строка 25 · function

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeLegacySignallingServer()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FSignallingServerLegacy>()
```

<a id="sym-465545"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingServers)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-465546"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingServers,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-465547"></a>

## FPixelStreamingServersModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersModule.cpp, строка 5 · function

```
FPixelStreamingServersModule & FPixelStreamingServersModule::Get()
```

Границы Ctags · строки 5–8

```
7 Возвращает FModuleManager::LoadModuleChecked<FPixelStreamingServersModule>("PixelStreamingServers")
```

<a id="sym-465548"></a>

## FPixelStreamingServersModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersModule.cpp, строка 10 · function

```
void FPixelStreamingServersModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-465549"></a>

## FPixelStreamingServersModule::~FPixelStreamingServersModule

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersModule.h, строка 12 · prototype

```
FPixelStreamingServersModule::~FPixelStreamingServersModule()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465550"></a>

## FPixelStreamingServersModule::StartupModule

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersModule.h, строка 13 · prototype

```
void FPixelStreamingServersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0466.md#sym-465548)

<a id="sym-465551"></a>

## FPixelStreamingServersModule::Get

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/PixelStreamingServersModule.h, строка 16 · prototype

```
FPixelStreamingServersModule & FPixelStreamingServersModule::Get()
```

[Разбор связанной реализации](symbols-0466.md#sym-465547)

<a id="sym-465552"></a>

## UE::PixelStreamingServers::FServerBase::FServerBase

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 8 · function

```
UE::PixelStreamingServers::FServerBase::FServerBase()
```

AST · строки 8–11

```
9 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
10 Пустое тело функции.
```

<a id="sym-465553"></a>

## UE::PixelStreamingServers::FServerBase::~FServerBase

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 13 · function

```
UE::PixelStreamingServers::FServerBase::~FServerBase()
```

Передаёт управление SetTickableTickType с аргументами ETickableTickType::Never. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-465554"></a>

## UE::PixelStreamingServers::FServerBase::Launch

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 18 · function

```
bool UE::PixelStreamingServers::FServerBase::Launch(FLaunchArgs & InLaunchArgs)
```

AST · строки 18–28

```
20 Вызывает SetTickableTickType(ETickableTickType::Always)
22 Записывает в LaunchArgs значение InLaunchArgs
23 Записывает в bPollUntilReady значение InLaunchArgs.bPollUntilReady
25 Записывает в bHasLaunched значение LaunchImpl(InLaunchArgs, Endpoints)
26 Записывает в PollingStartedSeconds значение FPlatformTime::Seconds()
27 Возвращает bHasLaunched
```

<a id="sym-465555"></a>

## UE::PixelStreamingServers::FServerBase::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 30 · function

```
bool UE::PixelStreamingServers::FServerBase::IsReady()
```

AST · строки 30–33

```
32 Возвращает bIsReady
```

<a id="sym-465556"></a>

## UE::PixelStreamingServers::FServerBase::IsTickableWhenPaused

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 35 · function

```
bool UE::PixelStreamingServers::FServerBase::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-465557"></a>

## UE::PixelStreamingServers::FServerBase::IsTickableInEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 40 · function

```
bool UE::PixelStreamingServers::FServerBase::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-465558"></a>

## UE::PixelStreamingServers::FServerBase::IsTickable

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 45 · function

```
bool UE::PixelStreamingServers::FServerBase::IsTickable() const
```

AST · строки 45–48

```
47 Возвращает bAllowedToTick
```

<a id="sym-465559"></a>

## UE::PixelStreamingServers::FServerBase::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 50 · function

```
void UE::PixelStreamingServers::FServerBase::Tick(float DeltaTime)
```

AST · строки 50–97

```
53 Если (!bPollUntilReady)
55   Завершает вызов без значения
59 Если (!bHasLaunched || bIsReady)
61   Завершает вызов без значения
64 Объявляет — float SecondsElapsedPolling = FPlatformTime::Seconds() - PollingStartedSeconds;
65 Объявляет — float SecondsSinceReconnect = FPlatformTime::Seconds() - LastReconnectionTimeSeconds;
67 Если (SecondsElapsedPolling < LaunchArgs.ReconnectionTimeoutSeconds)
69   Если (SecondsSinceReconnect < LaunchArgs.ReconnectionIntervalSeconds)
71     Завершает вызов без значения
74   Если (TestConnection())
76     Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Connected to the server. Server is now ready.  - Broadcasting OnReady event...")
77     Вызывает OnReady.Broadcast(Endpoints)
79     Записывает в bAllowedToTick значение false
80     Записывает в bIsReady значение true
81     Завершает вызов без значения
83   Иначе
85     Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Polling again in another %.f seconds for server to become ready...", LaunchArgs.ReconnectionIntervalSeconds)
86     Записывает в LastReconnectionTimeSeconds значение FPlatformTime::Seconds()
89 Иначе
92   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Server was not ready after %.f seconds, polling timed out.", LaunchArgs.ReconnectionTimeoutSeconds)
93   Записывает в bAllowedToTick значение false
94   Записывает в bTimedOut значение true
95   Вызывает OnFailedToReady.Broadcast()
```

<a id="sym-465560"></a>

## UE::PixelStreamingServers::FServerBase::HasLaunched

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 99 · function

```
bool UE::PixelStreamingServers::FServerBase::HasLaunched()
```

AST · строки 99–102

```
101 Возвращает bHasLaunched
```

<a id="sym-465561"></a>

## UE::PixelStreamingServers::FServerBase::IsTimedOut

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.cpp, строка 104 · function

```
bool UE::PixelStreamingServers::FServerBase::IsTimedOut()
```

AST · строки 104–107

```
106 Возвращает bTimedOut
```

<a id="sym-465562"></a>

## UE::PixelStreamingServers::FServerBase::FServerBase

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 16 · prototype

```
UE::PixelStreamingServers::FServerBase::FServerBase()
```

[Разбор связанной реализации](symbols-0466.md#sym-465552)

<a id="sym-465563"></a>

## UE::PixelStreamingServers::FServerBase::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 20 · prototype

```
void UE::PixelStreamingServers::FServerBase::Stop()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465564"></a>

## UE::PixelStreamingServers::FServerBase::HasLaunched

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 21 · prototype

```
bool UE::PixelStreamingServers::FServerBase::HasLaunched()
```

[Разбор связанной реализации](symbols-0466.md#sym-465560)

<a id="sym-465565"></a>

## UE::PixelStreamingServers::FServerBase::Launch

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 22 · prototype

```
bool UE::PixelStreamingServers::FServerBase::Launch(FLaunchArgs & InLaunchArgs)
```

[Разбор связанной реализации](symbols-0466.md#sym-465554)

<a id="sym-465566"></a>

## UE::PixelStreamingServers::FServerBase::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 23 · prototype

```
bool UE::PixelStreamingServers::FServerBase::IsReady()
```

[Разбор связанной реализации](symbols-0466.md#sym-465555)

<a id="sym-465567"></a>

## UE::PixelStreamingServers::FServerBase::IsTimedOut

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 24 · prototype

```
bool UE::PixelStreamingServers::FServerBase::IsTimedOut()
```

[Разбор связанной реализации](symbols-0466.md#sym-465561)

<a id="sym-465568"></a>

## UE::PixelStreamingServers::FServerBase::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 25 · prototype

```
void UE::PixelStreamingServers::FServerBase::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465569"></a>

## UE::PixelStreamingServers::FServerBase::IsTickableWhenPaused

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 29 · prototype

```
bool UE::PixelStreamingServers::FServerBase::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465556)

Комментарий исходника

```
Begin FTickableGameObject
```

<a id="sym-465570"></a>

## UE::PixelStreamingServers::FServerBase::IsTickableInEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 30 · prototype

```
bool UE::PixelStreamingServers::FServerBase::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465557)

<a id="sym-465571"></a>

## UE::PixelStreamingServers::FServerBase::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 31 · prototype

```
void UE::PixelStreamingServers::FServerBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0466.md#sym-465559)

<a id="sym-465572"></a>

## UE::PixelStreamingServers::FServerBase::IsTickable

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 32 · prototype

```
bool UE::PixelStreamingServers::FServerBase::IsTickable() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465558)

<a id="sym-465573"></a>

## UE::PixelStreamingServers::FServerBase::GetStatId

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 33 · function

```
TStatId UE::PixelStreamingServers::FServerBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PixelStreamingServers, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PixelStreamingServers, STATGROUP_Tickables)
```

<a id="sym-465574"></a>

## UE::PixelStreamingServers::FServerBase::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 41 · prototype

```
bool UE::PixelStreamingServers::FServerBase::TestConnection()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465575"></a>

## UE::PixelStreamingServers::FServerBase::LaunchImpl

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerBase.h, строка 49 · prototype

```
bool UE::PixelStreamingServers::FServerBase::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465576"></a>

## UE::PixelStreamingServers::Utils::LaunchChildProcess

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 20 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::Utils::LaunchChildProcess(FString ExecutableAbsPath,FString Args,FString LogPrefix,bool bRunAsScript)
```

AST с фрагментами · строки 20–68

```
23 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
24 Если (!FileManager.FileExists(*ExecutableAbsPath))
26   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Cannot start child process - the specified file did not exist. File=%ls", *ExecutableAbsPath)
27   Возвращает TSharedPtr<FMonitoredProcess>()
30 Если (bRunAsScript)
33   Ветка препроцессора — #if PLATFORM_WINDOWS
34     Записывает в Args значение FString::Printf(TEXT("/c \"\"%s\" %s\""), *ExecutableAbsPath, *Args)
35     Записывает в ExecutableAbsPath значение TEXT("cmd.exe")
37     Ветка препроцессора — #elif PLATFORM_LINUX
38       Записывает в Args значение FString::Printf(TEXT(" -- \"%s\" %s --nosudo"), *ExecutableAbsPath, *Args)
39       Записывает в ExecutableAbsPath значение TEXT("/usr/bin/bash")
40       Ветка препроцессора — #elif PLATFORM_MAC
41         Записывает в Args значение FString::Printf(TEXT(" -- \"%s\" %s --nosudo"), *ExecutableAbsPath, *Args)
42         Записывает в ExecutableAbsPath значение TEXT("/bin/bash")
43         Ветка препроцессора — #else
44           Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported platform for Pixel Streaming.")
45           Возвращает TSharedPtr<FMonitoredProcess>()
49 Объявляет — TSharedPtr<FMonitoredProcess> ChildProcess = MakeShared<FMonitoredProcess>( ExecutableAbsPath, Args, true, #if PLATFORM_MAC // Pipes cause UE to lockup when destroying on Mac false #else true #endif );
61 Вызывает ChildProcess->OnOutput().BindLambda([LogPrefix](FString Output) { UE_LOGF(LogPixelStreamingServers, Log, "%ls - %ls", *LogPrefix, *Output); })
65 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Launch child process - %ls %ls", *ExecutableAbsPath, *Args)
66 Вызывает ChildProcess->Launch()
67 Возвращает ChildProcess
```

<a id="sym-465577"></a>

## UE::PixelStreamingServers::Utils::LaunchChildProcess::__anon2fffade80102

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 61 · function

```
UE::PixelStreamingServers::Utils::LaunchChildProcess::__anon2fffade80102(FString Output)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — [LogPrefix]
62 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "%ls - %ls", *LogPrefix, *Output)
```

<a id="sym-465578"></a>

## UE::PixelStreamingServers::Utils::ExtractValueFromArgs

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 70 · function

```
bool UE::PixelStreamingServers::Utils::ExtractValueFromArgs(FString ArgsString,FString ArgKey,FString FallbackValue,FString & OutValue)
```

AST · строки 70–97

```
73 Объявляет — TArray<FString> ArgTokens;
74 Вызывает ArgsString.ParseIntoArray(ArgTokens, TEXT(" "), true)
76 Перебор — for (FString& Token : ArgTokens)
78   Вызывает Token.TrimStartAndEndInline()
80   Если (!Token.StartsWith(ArgKey, ESearchCase::Type::CaseSensitive))
82     Переходит к следующей итерации — continue;
86   Объявляет — FString RightStr;
87   Если (!Token.Split(TEXT("="), nullptr, &RightStr))
89     Переходит к следующей итерации — continue;
92   Записывает в OutValue значение RightStr
93   Возвращает true
95 Записывает в OutValue значение FallbackValue
96 Возвращает false
```

<a id="sym-465579"></a>

## UE::PixelStreamingServers::Utils::QueryOrSetProcessArgs

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 99 · function

```
FString UE::PixelStreamingServers::Utils::QueryOrSetProcessArgs(FLaunchArgs & LaunchArgs,FString ArgKey,FString FallbackArgValue)
```

AST · строки 99–111

```
101 Объявляет — FString OutValue;
102 Объявляет — bool bExtractedValue = ExtractValueFromArgs(LaunchArgs.ProcessArgs, ArgKey, FallbackArgValue, OutValue);
105 Если (!bExtractedValue)
107   Обновляет LaunchArgs.ProcessArgs операцией += с FString::Printf(TEXT(" %s%s"), *ArgKey, *FallbackArgValue)
110 Возвращает OutValue
```

<a id="sym-465580"></a>

## UE::PixelStreamingServers::Utils::GetResourcesDir

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 113 · function

```
bool UE::PixelStreamingServers::Utils::GetResourcesDir(FString & OutResourcesDir)
```

AST · строки 113–128

```
115 Ветка препроцессора — #if WITH_EDITOR
116   Записывает в OutResourcesDir значение FPaths::EnginePluginsDir() / TEXT("Media") / TEXT("PixelStreaming") / TEXT("Resources")
117   Ветка препроцессора — #else
118     Записывает в OutResourcesDir значение FPaths::ProjectDir() / TEXT("Samples") / TEXT("PixelStreaming")
121 Записывает в OutResourcesDir значение FPaths::ConvertRelativePathToFull(OutResourcesDir)
123 Если (FPaths::DirectoryExists(OutResourcesDir))
125   Возвращает true
127 Возвращает false
```

<a id="sym-465581"></a>

## UE::PixelStreamingServers::Utils::GetWebServersDir

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 130 · function

```
bool UE::PixelStreamingServers::Utils::GetWebServersDir(FString & OutWebServersAbsPath)
```

AST · строки 130–146

```
132 Объявляет — bool bResourceDirExists = GetResourcesDir(OutWebServersAbsPath);
134 Если (!bResourceDirExists)
136   Возвращает false
139 Записывает в OutWebServersAbsPath значение OutWebServersAbsPath / TEXT("WebServers")
141 Если (FPaths::DirectoryExists(OutWebServersAbsPath))
143   Возвращает true
145 Возвращает false
```

<a id="sym-465582"></a>

## UE::PixelStreamingServers::Utils::GetDownloadedServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 148 · function

```
bool UE::PixelStreamingServers::Utils::GetDownloadedServer(FString & OutAbsPath,FString ServerDirectoryName)
```

AST · строки 148–174

```
150 Объявляет — bool bServersDirExists = GetWebServersDir(OutAbsPath);
152 Если (!bServersDirExists)
154   Возвращает false
158 Записывает в OutAbsPath значение OutAbsPath / ServerDirectoryName / TEXT("platform_scripts")
159 Ветка препроцессора — #if PLATFORM_WINDOWS
160   Записывает в OutAbsPath значение OutAbsPath / TEXT("cmd") / TEXT("run_local.bat")
161   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
162     Записывает в OutAbsPath значение OutAbsPath / TEXT("bash") / TEXT("run_local.sh")
163     Ветка препроцессора — #else
164       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported platform for Pixel Streaming scripts.")
165       Возвращает false
168 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
169 Если (PlatformFile.FileExists(*OutAbsPath))
171   Возвращает true
173 Возвращает false
```

<a id="sym-465583"></a>

## UE::PixelStreamingServers::Utils::DownloadPixelStreamingServers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 176 · function

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::Utils::DownloadPixelStreamingServers(bool bSkipIfPresent)
```

AST · строки 176–206

```
178 Объявляет — FString OutScriptPath;
179 Если (bSkipIfPresent && GetDownloadedServer(OutScriptPath, FString(TEXT("SignallingWebServer"))))
181   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Found pixel streaming servers, skipping download.")
183   Возвращает TSharedPtr<FMonitoredProcess>()
186 Объявляет — bool bHasWebServersDir = GetWebServersDir(OutScriptPath);
188 Если (!bHasWebServersDir)
190   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Could not download ps servers, no PixelStreaming/Resources/WebServers directory found.")
193 Объявляет — FString Args = TEXT("");
195 Ветка препроцессора — #if PLATFORM_WINDOWS
196   Записывает в OutScriptPath значение OutScriptPath / TEXT("get_ps_servers.bat")
197   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
198     Записывает в OutScriptPath значение OutScriptPath / TEXT("get_ps_servers.sh")
199     Ветка препроцессора — #else
200       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported platform for Pixel Streaming scripts.")
202       Возвращает TSharedPtr<FMonitoredProcess>()
205 Возвращает LaunchChildProcess(OutScriptPath, Args, FString(TEXT("Download ps servers")), true /*bRunAsScript*/)
```

<a id="sym-465584"></a>

## UE::PixelStreamingServers::Utils::PopulateCirrusEndPoints

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 208 · function

```
bool UE::PixelStreamingServers::Utils::PopulateCirrusEndPoints(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndPoints)
```

AST · строки 208–287

```
210 Объявляет — FPixelStreamingServersModule& Module = FPixelStreamingServersModule::Get();
213 Объявляет — int FallbackStreamerPort = UE::PixelStreaming::GetNextAvailablePort();
214 Объявляет — int FallbackSFUPort = UE::PixelStreaming::GetNextAvailablePort();
215 Объявляет — int FallbackHttpPort = UE::PixelStreaming::GetNextAvailablePort();
216 Объявляет — int FallbackMatchmakerPort = UE::PixelStreaming::GetNextAvailablePort();
217 Если (FallbackStreamerPort == -1)
219   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Failed to find an available port for streamer connections")
220   Возвращает false
222 Если (FallbackSFUPort == -1)
224   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Failed to find an available port for SFU connections")
225   Возвращает false
227 Если (FallbackHttpPort == -1)
229   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Failed to find an available port for http connections")
230   Возвращает false
232 Если (FallbackMatchmakerPort == -1)
234   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Failed to find an available port for matchmaker connections")
235   Возвращает false
238 Объявляет — FString StreamerPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--StreamerPort="), FString::FromInt(FallbackStreamerPort));
239 Объявляет — FString SFUPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--SFUPort="), FString::FromInt(FallbackSFUPort));
240 Объявляет — FString MatchmakerPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--MatchmakerPort="), FString::FromInt(FallbackMatchmakerPort));
241 Объявляет — FString HttpPort = Utils::QueryOrSetProcessArgs(InLaunchArgs, TEXT("--HttpPort="), FString::FromInt(FallbackHttpPort));
246 Объявляет — FURL SignallingStreamerUrl;
247 Записывает в SignallingStreamerUrl.Protocol значение TEXT("ws")
248 Записывает в SignallingStreamerUrl.Host значение TEXT("127.0.0.1")
249 Записывает в SignallingStreamerUrl.Port значение FCString::Atoi(*StreamerPort)
250 Записывает в SignallingStreamerUrl.Map значение FString()
253 Объявляет — FURL PlayersUrl;
254 Записывает в PlayersUrl.Protocol значение TEXT("ws")
255 Записывает в PlayersUrl.Host значение TEXT("127.0.0.1")
256 Записывает в PlayersUrl.Port значение FCString::Atoi(*HttpPort)
257 Записывает в PlayersUrl.Map значение FString()
260 Объявляет — FURL WebServerUrl;
261 Записывает в WebServerUrl.Protocol значение TEXT("http")
262 Записывает в WebServerUrl.Host значение TEXT("127.0.0.1")
263 Записывает в WebServerUrl.Port значение FCString::Atoi(*HttpPort)
264 Записывает в WebServerUrl.Map значение FString()
267 Объявляет — FURL SFUUrl;
268 Записывает в SFUUrl.Protocol значение TEXT("ws")
269 Записывает в SFUUrl.Host значение TEXT("127.0.0.1")
270 Записывает в SFUUrl.Port значение FCString::Atoi(*SFUPort)
271 Записывает в SFUUrl.Map значение FString()
274 Объявляет — FURL MatchmakerUrl;
275 Записывает в MatchmakerUrl.Protocol значение TEXT("ws")
276 Записывает в MatchmakerUrl.Host значение TEXT("127.0.0.1")
277 Записывает в MatchmakerUrl.Port значение FCString::Atoi(*MatchmakerPort)
278 Записывает в MatchmakerUrl.Map значение FString()
280 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Streamer, SignallingStreamerUrl)
281 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Players, PlayersUrl)
282 Вызывает OutEndPoints.Add(EEndpoint::Signalling_SFU, SFUUrl)
283 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Matchmaker, MatchmakerUrl)
284 Вызывает OutEndPoints.Add(EEndpoint::Signalling_Webserver, WebServerUrl)
286 Возвращает true
```

<a id="sym-465585"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 289 · function

```
FString UE::PixelStreamingServers::Utils::ToString(FURL Url)
```

AST · строки 289–292

```
291 Возвращает FString::Printf(TEXT("%s://%s:%d"), *(Url.Protocol), *(Url.Host), Url.Port)
```

<a id="sym-465586"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 294 · function

```
FString UE::PixelStreamingServers::Utils::ToString(TArrayView<uint8> UTF8Bytes)
```

AST · строки 294–299

```
296 Объявляет — FUTF8ToTCHAR Converted((const ANSICHAR*)UTF8Bytes.GetData(), UTF8Bytes.Num());
297 Объявляет — FString OutString = FString::ConstructFromPtrSize(Converted.Get(), Converted.Length());
298 Возвращает OutString
```

<a id="sym-465587"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 301 · function

```
FString UE::PixelStreamingServers::Utils::ToString(TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 301–311

```
303 Объявляет — FString Res;
304 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Res);
305 Объявляет — bool bSerialized = FJsonSerializer::Serialize(JSONObj.ToSharedRef(), JsonWriter);
306 Если (!bSerialized)
308   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to stringify JSON object.")
310 Возвращает Res
```

<a id="sym-465588"></a>

## UE::PixelStreamingServers::Utils::ToJSON

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.cpp, строка 313 · function

```
TSharedPtr<FJsonObject> UE::PixelStreamingServers::Utils::ToJSON(const FString & InString)
```

AST · строки 313–322

```
315 Объявляет — TSharedPtr<FJsonObject> OutJSON = MakeShared<FJsonObject>();
316 Объявляет — const auto JsonReader = TJsonReaderFactory<TCHAR>::Create(InString);
317 Если (FJsonSerializer::Deserialize(JsonReader, OutJSON))
319   Возвращает OutJSON
321 Возвращает nullptr
```

<a id="sym-465589"></a>

## UE::PixelStreamingServers::Utils::QueryOrSetProcessArgs

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 23 · prototype

```
FString UE::PixelStreamingServers::Utils::QueryOrSetProcessArgs(FLaunchArgs & LaunchArgs,FString ArgKey,FString FallbackArgValue)
```

[Разбор связанной реализации](symbols-0466.md#sym-465579)

Комментарий исходника

```
Inspects the `LaunchArgs.ProcessArgs` for a string key matching `ArgKey`.
We assume `LaunchArgs.ProcessArgs` are passed as `--key=value` in a String.
@param LaunchArgs The launch args to get/set the ProcessArgs of.
@param ArgKey The key to look for in the `LaunchArgs.ProcessArgs`
@param FallbackArgValue If the key does not exist in the `LaunchArgs.ProcessArgs` this value to set for it in-place.
@return The extracted/set process arg.
```

<a id="sym-465590"></a>

## UE::PixelStreamingServers::Utils::LaunchChildProcess

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 33 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::Utils::LaunchChildProcess(FString ExecutableAbsPath,FString Args,FString LogPrefix,bool bRunAsScript)
```

[Разбор связанной реализации](symbols-0466.md#sym-465576)

Комментарий исходника

```
Launches an executable or script as a child process of Unreal Engine.
Note: When running scripts they must be launchable through cmd.exe on Windows or bash on Linux.
@param ExecutableAbsPath The absolute path to the executable or script we want to run.
@param Args The argument to pass to the child process we are launching.
@param LogPrefix If the child process has output the prefix to put on the UE log message for that output.
@param bRunAsScript If true the `ExecutableAbsPath` will be passed to cmd/bash.
```

<a id="sym-465591"></a>

## UE::PixelStreamingServers::Utils::GetResourcesDir

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 41 · prototype

```
bool UE::PixelStreamingServers::Utils::GetResourcesDir(FString & OutResourcesDir)
```

[Разбор связанной реализации](symbols-0466.md#sym-465580)

Комментарий исходника

```
Get the absolute path to the Pixel Streaming resources dir (changes based on whether called in editor or not.)
In editor this PixelStreaming/Resources in a game this is Samples/PixelStreaming
@param OutResourcesDir The absolute path to "resources" dir.
@return True if the returned path exists.
```

<a id="sym-465592"></a>

## UE::PixelStreamingServers::Utils::GetWebServersDir

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 48 · prototype

```
bool UE::PixelStreamingServers::Utils::GetWebServersDir(FString & OutWebServersAbsPath)
```

[Разбор связанной реализации](symbols-0466.md#sym-465581)

Комментарий исходника

```
Get the absolute path to the webservers (changes based on whether called in editor or not.)
@param OutWebServersAbsPath The absolute path to the webservers.
@return True if the returned path exists.
```

<a id="sym-465593"></a>

## UE::PixelStreamingServers::Utils::GetDownloadedServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 57 · prototype

```
bool UE::PixelStreamingServers::Utils::GetDownloadedServer(FString & OutAbsPath,FString ServerDirectoryName)
```

[Разбор связанной реализации](symbols-0466.md#sym-465582)

Комментарий исходника

```
Attempts to get the absolute path to a downloaded server residing in the /Resources directory
of the Pixel Streaming plugin, if it exists.
@param OutAbsPath The absolute path of the downloaded server.
@param ServerDirectoryName The directory name of the server we should look for under /Resources
@return True if the scripts to launch the server exist at this location.
```

<a id="sym-465594"></a>

## UE::PixelStreamingServers::Utils::DownloadPixelStreamingServers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 64 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::Utils::DownloadPixelStreamingServers(bool bSkipIfPresent)
```

[Разбор связанной реализации](symbols-0466.md#sym-465583)

Комментарий исходника

```
Download the Pixel Streaming servers using the `get_ps_servers` scripts.
@param bSkipIfPresent Servers will not be downloaded if they are already present.
@return The child process that is used to download the servers.
```

<a id="sym-465595"></a>

## UE::PixelStreamingServers::Utils::PopulateCirrusEndPoints

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 72 · prototype

```
bool UE::PixelStreamingServers::Utils::PopulateCirrusEndPoints(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndPoints)
```

[Разбор связанной реализации](symbols-0466.md#sym-465584)

Комментарий исходника

```
Populates the cirrus endpoints by extracting endpoint information from the `InLaunchArgs.ProcessArgs`, and if not found, using defaults.
@param InLaunchArgs The launch args containing the process args that we will be inspecting.
@param OutEndPoints The end points for the server if we launch it with these launch args.
@param return True if the end point was added.
```

<a id="sym-465596"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 79 · prototype

```
FString UE::PixelStreamingServers::Utils::ToString(FURL Url)
```

[Разбор связанной реализации](symbols-0466.md#sym-465585)

Комментарий исходника

```
Convert a `FURL` into a `FString`. `FURL::ToString()` already exists; however, it appends a problematic trailing slash to the output string.
@param Url The url to format into a string.
@return The url formatted without a trailing slash (the trailing slash messes up the Websocket clients).
```

<a id="sym-465597"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 86 · prototype

```
FString UE::PixelStreamingServers::Utils::ToString(TArrayView<uint8> UTF8Bytes)
```

[Разбор связанной реализации](symbols-0466.md#sym-465586)

Комментарий исходника

```
Convert a UTF8 byte array to an FString
@param UTF8Bytes Byte array of UTF8 characters.
@return A string representation of the byte array.
```

<a id="sym-465598"></a>

## UE::PixelStreamingServers::Utils::ToString

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 93 · prototype

```
FString UE::PixelStreamingServers::Utils::ToString(TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465587)

Комментарий исходника

```
Convert JSON object to FString.
@param JSONObj A JSON object.
@return The stringified JSON object.
```

<a id="sym-465599"></a>

## UE::PixelStreamingServers::Utils::ToJSON

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/ServerUtils.h, строка 100 · prototype

```
TSharedPtr<FJsonObject> UE::PixelStreamingServers::Utils::ToJSON(const FString & InString)
```

[Разбор связанной реализации](symbols-0466.md#sym-465588)

Комментарий исходника

```
Convert a JSON formatted string into a JSON object, if possible.
@param InString The JSON object expressed as a string.
@return The output json object or null on failure.
```

<a id="sym-465600"></a>

## UE::PixelStreamingServers::FSignallingServer::FSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 12 · function

```
UE::PixelStreamingServers::FSignallingServer::FSignallingServer()
```

AST · строки 12–23

```
14 Вызывает StreamerMessageHandlers.Add("endpointId").BindRaw(this, &FSignallingServer::OnStreamerIdMessage)
15 Вызывает StreamerMessageHandlers.Add("ping").BindRaw(this, &FSignallingServer::OnStreamerPingMessage)
16 Вызывает StreamerMessageHandlers.Add("disconnectPlayer").BindRaw(this, &FSignallingServer::OnStreamerDisconnectMessage)
18 Вызывает PlayerMessageHandlers.Add("listStreamers").BindRaw(this, &FSignallingServer::OnPlayerListStreamersMessage)
19 Вызывает PlayerMessageHandlers.Add("subscribe").BindRaw(this, &FSignallingServer::OnPlayerSubscribeMessage)
20 Вызывает PlayerMessageHandlers.Add("unsubscribe").BindRaw(this, &FSignallingServer::OnPlayerUnsubscribeMessage)
21 Вызывает PlayerMessageHandlers.Add("stats").BindRaw(this, &FSignallingServer::OnPlayerStatsMessage)
22 Вызывает PlayerMessageHandlers.Add("ping").BindRaw(this, &FSignallingServer::OnPlayerPingMessage)
```

<a id="sym-465601"></a>

## UE::PixelStreamingServers::FSignallingServer::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 25 · function

```
void UE::PixelStreamingServers::FSignallingServer::Stop()
```

AST · строки 25–36

```
27 Если (StreamersWS)
29   Вызывает StreamersWS->Stop()
30   Вызывает StreamersWS.Reset()
32 Если (Probe)
34   Вызывает Probe.Reset()
```

<a id="sym-465602"></a>

## UE::PixelStreamingServers::FSignallingServer::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 38 · function

```
bool UE::PixelStreamingServers::FSignallingServer::TestConnection()
```

AST · строки 38–61

```
40 Если (bIsReady)
42   Возвращает true
44 Иначе
46   Объявляет — bool bConnected = Probe && Probe->Probe();
47   Если (bConnected)
50     Вызывает Probe->Close()
51     Вызывает Probe.Reset()
54     Возвращает true
56   Иначе
58     Возвращает false
```

<a id="sym-465603"></a>

## UE::PixelStreamingServers::FSignallingServer::LaunchImpl

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 63 · function

```
bool UE::PixelStreamingServers::FSignallingServer::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

AST · строки 63–112

```
65 Вызывает Utils::PopulateCirrusEndPoints(InLaunchArgs, OutEndpoints)
66 Объявляет — FURL PlayersURL = OutEndpoints[EEndpoint::Signalling_Players];
67 Объявляет — FURL StreamerURL = OutEndpoints[EEndpoint::Signalling_Streamer];
72 Записывает в StreamersWS значение MakeUnique<FWebSocketServerWrapper>()
73 Вызывает StreamersWS->OnMessage.AddRaw(this, &FSignallingServer::OnStreamerMessage)
74 Вызывает StreamersWS->OnOpenConnection.AddRaw(this, &FSignallingServer::OnStreamerConnected)
75 Вызывает StreamersWS->OnClosedConnection.AddRaw(this, &FSignallingServer::OnStreamerDisconnected)
76 Объявляет — bool bLaunchedStreamerServer = StreamersWS->Launch(StreamerURL.Port);
78 Если (!bLaunchedStreamerServer)
80   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to launch websocket server for streamers on port=%d", StreamerURL.Port)
81   Возвращает false
87 Записывает в PlayersWS значение MakeUnique<FWebSocketServerWrapper>()
88 Вызывает PlayersWS->EnableWebServer(GenerateDirectoriesToServe())
89 Вызывает PlayersWS->OnMessage.AddRaw(this, &FSignallingServer::OnPlayerMessage)
90 Вызывает PlayersWS->OnOpenConnection.AddRaw(this, &FSignallingServer::OnPlayerConnected)
91 Вызывает PlayersWS->OnClosedConnection.AddRaw(this, &FSignallingServer::OnPlayerDisconnected)
92 Объявляет — bool bLaunchedPlayerServer = PlayersWS->Launch(PlayersURL.Port);
94 Если (!bLaunchedPlayerServer)
96   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to launch websocket server for players on port=%d", PlayersURL.Port)
97   Возвращает false
104 Если (bPollUntilReady)
106   Объявляет — TArray<FString> Protocols;
107   Вызывает Protocols.Add(FString(TEXT("binary")))
108   Записывает в Probe значение MakeUnique<FWebSocketProbe>(StreamerURL, Protocols)
111 Возвращает true
```

<a id="sym-465604"></a>

## UE::PixelStreamingServers::FSignallingServer::GetPathOnDisk

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 114 · function

```
FString UE::PixelStreamingServers::FSignallingServer::GetPathOnDisk()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FString()
```

<a id="sym-465605"></a>

## UE::PixelStreamingServers::FSignallingServer::GenerateDirectoriesToServe

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 119 · function

```
TArray<FWebSocketHttpMount> UE::PixelStreamingServers::FSignallingServer::GenerateDirectoriesToServe() const
```

AST · строки 119–162

```
121 Объявляет — FString ServersDir;
122 Объявляет — bool bServersDirExists = Utils::GetWebServersDir(ServersDir);
123 Если (bServersDirExists)
125   Записывает в ServersDir значение ServersDir / TEXT("SignallingWebServer")
126   Записывает в bServersDirExists значение FPaths::DirectoryExists(ServersDir)
129 Объявляет — TArray<FWebSocketHttpMount> MountsArr;
131 Ветка препроцессора — #if WITH_EDITOR
134   Если (!bServersDirExists)
136     Объявляет — FString OutResourcesDir;
137     Объявляет — bool bResourcesDirExists = Utils::GetResourcesDir(OutResourcesDir);
138     Объявляет — FString NotFoundDir = OutResourcesDir / TEXT("NotFound");
140     Если (bResourcesDirExists && FPaths::DirectoryExists(NotFoundDir))
142       Объявляет — FWebSocketHttpMount Mount;
143       Вызывает Mount.SetPathOnDisk(NotFoundDir)
144       Вызывает Mount.SetWebPath(FString(TEXT("/")))
145       Вызывает Mount.SetDefaultFile(FString(TEXT("not_found.html")))
146       Вызывает MountsArr.Add(Mount)
147       Возвращает MountsArr
153 Объявляет — FWebSocketHttpMount PublicMount;
154 Вызывает PublicMount.SetPathOnDisk(ServersDir / TEXT("www"))
155 Вызывает PublicMount.SetWebPath(FString(TEXT("/")))
156 Вызывает PublicMount.SetDefaultFile(FString(TEXT("player.html")))
157 Вызывает MountsArr.Add(PublicMount)
161 Возвращает MountsArr
```

<a id="sym-465606"></a>

## UE::PixelStreamingServers::FSignallingServer::CreateConfigJSON

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 164 · function

```
TSharedRef<FJsonObject> UE::PixelStreamingServers::FSignallingServer::CreateConfigJSON() const
```

AST · строки 164–176

```
167 Объявляет — TArray<TSharedPtr<FJsonValue>> IceServersArr;
169 Объявляет — TSharedPtr<FJsonObject> PeerConnectionOptionsJSON = MakeShared<FJsonObject>();
170 Вызывает PeerConnectionOptionsJSON->SetArrayField(FString(TEXT("iceServers")), IceServersArr)
172 Объявляет — TSharedRef<FJsonObject> ConfigJSON = MakeShared<FJsonObject>();
173 Вызывает ConfigJSON->SetStringField(FString(TEXT("type")), FString(TEXT("config")))
174 Вызывает ConfigJSON->SetObjectField(FString(TEXT("peerConnectionOptions")), PeerConnectionOptionsJSON)
175 Возвращает ConfigJSON
```

<a id="sym-465607"></a>

## UE::PixelStreamingServers::FSignallingServer::ParseMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 178 · function

```
TSharedPtr<FJsonObject> UE::PixelStreamingServers::FSignallingServer::ParseMessage(const FString & InMessage,FString & OutMessageType) const
```

AST · строки 178–194

```
180 Объявляет — TSharedPtr<FJsonObject> JSONObj = Utils::ToJSON(InMessage);
181 Если (!JSONObj)
183   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to parse message: %ls", *InMessage)
184   Возвращает nullptr
187 Если (!JSONObj->TryGetStringField(TEXT("type"), OutMessageType))
189   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Incoming message did not contain a 'type' field: %ls", *InMessage)
190   Возвращает nullptr
193 Возвращает JSONObj
```

<a id="sym-465608"></a>

## UE::PixelStreamingServers::FSignallingServer::SubscribePlayer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 196 · function

```
void UE::PixelStreamingServers::FSignallingServer::SubscribePlayer(uint16 PlayerConnectionId,const FString & StreamerName)
```

AST · строки 196–233

```
198 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Subscribing player %d to streamer %ls", PlayerConnectionId, *StreamerName)
200 Объявляет — uint16 StreamerConnectionId;
201 Если (!StreamersWS->GetNamedConnection(StreamerName, StreamerConnectionId))
203   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Streamer name %ls does not exist", *StreamerName)
204   Завершает вызов без значения
207 Если (!StreamersWS->GetConnections().Contains(StreamerConnectionId))
209   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Streamer %d does not exist", StreamerConnectionId)
210   Завершает вызов без значения
213 Если (PlayerSubscriptions.Contains(PlayerConnectionId))
216   Вызывает UnsubscribePlayer(PlayerConnectionId)
220 Объявляет — FWebSocketConnection* PlayerWS = (*PlayersWS->GetConnections().Find(PlayerConnectionId)).Get();
221 Объявляет — bool bUESendsOffer = !PlayerWS->GetUrlArgs().Contains(TEXT("OfferToReceive=true"));
224 Объявляет — TSharedRef<FJsonObject> OnPlayerConnectedJSON = MakeShared<FJsonObject>();
225 Вызывает OnPlayerConnectedJSON->SetStringField(TEXT("type"), "playerConnected")
226 Вызывает OnPlayerConnectedJSON->SetStringField(TEXT("playerId"), FString::FromInt(PlayerConnectionId))
227 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("dataChannel"), true)
228 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("sfu"), false)
229 Вызывает OnPlayerConnectedJSON->SetBoolField(TEXT("sendOffer"), bUESendsOffer)
230 Вызывает SendStreamerMessage(StreamerConnectionId, OnPlayerConnectedJSON)
232 Вызывает PlayerSubscriptions.Add(PlayerConnectionId, StreamerConnectionId)
```

<a id="sym-465609"></a>

## UE::PixelStreamingServers::FSignallingServer::UnsubscribePlayer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 235 · function

```
void UE::PixelStreamingServers::FSignallingServer::UnsubscribePlayer(uint16 PlayerConnectionId)
```

AST · строки 235–250

```
237 Если (PlayerSubscriptions.Contains(PlayerConnectionId))
239   Объявляет — const uint16 StreamerConnectionId = PlayerSubscriptions[PlayerConnectionId];
240   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Unsubscribing player %d from streamer %d", PlayerConnectionId, StreamerConnectionId)
243   Объявляет — TSharedRef<FJsonObject> OnPlayerDisconnectedJSON = MakeShared<FJsonObject>();
244   Вызывает OnPlayerDisconnectedJSON->SetStringField(TEXT("type"), "playerDisconnected")
245   Вызывает OnPlayerDisconnectedJSON->SetStringField(TEXT("playerId"), FString::FromInt(PlayerConnectionId))
246   Вызывает SendStreamerMessage(StreamerConnectionId, OnPlayerDisconnectedJSON)
248   Вызывает PlayerSubscriptions.Remove(PlayerConnectionId)
```

<a id="sym-465610"></a>

## UE::PixelStreamingServers::FSignallingServer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 252 · function

```
void UE::PixelStreamingServers::FSignallingServer::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 252–257

```
254 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
255 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Sending to player id=%d: %ls", PlayerId, *MessageString)
256 Вызывает PlayersWS->Send(PlayerId, MessageString)
```

<a id="sym-465611"></a>

## UE::PixelStreamingServers::FSignallingServer::SendStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 259 · function

```
void UE::PixelStreamingServers::FSignallingServer::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 259–264

```
261 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
262 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Sending to streamer id=%d: %ls", StreamerId, *MessageString)
263 Вызывает StreamersWS->Send(StreamerId, MessageString)
```

<a id="sym-465612"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 266 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerConnected(uint16 ConnectionId)
```

AST · строки 266–278

```
268 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Streamer websocket connected, id=%d", ConnectionId)
271 Объявляет — TSharedPtr<FJsonObject> JSONObj = CreateConfigJSON();
272 Вызывает SendStreamerMessage(ConnectionId, JSONObj)
275 Объявляет — TSharedRef<FJsonObject> idJSON = MakeShared<FJsonObject>();
276 Вызывает idJSON->SetStringField(TEXT("type"), "identify")
277 Вызывает SendStreamerMessage(ConnectionId, idJSON)
```

<a id="sym-465613"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 280 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnected(uint16 ConnectionId)
```

AST · строки 280–293

```
282 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Streamer websocket disconnected, id=%d", ConnectionId)
284 Перебор — for (auto& ConnectionPair : PlayerSubscriptions)
286   Объявляет — const uint16 StreamerConnectionId = ConnectionPair.Key;
287   Объявляет — const uint16 PlayerConnectionId = ConnectionPair.Value;
288   Если (StreamerConnectionId == ConnectionId)
290     Вызывает UnsubscribePlayer(PlayerConnectionId)
```

<a id="sym-465614"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 295 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

AST · строки 295–327

```
297 Объявляет — const FString Msg = Utils::ToString(Message);
298 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "From Streamer id=%d: %ls", ConnectionId, *Msg)
300 Объявляет — FString MsgType;
301 Объявляет — TSharedPtr<FJsonObject> JSONObj = ParseMessage(Msg, MsgType);
302 Если (!JSONObj)
304   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to parse incoming streamer message.")
305   Завершает вызов без значения
308 Если (auto* Handler = StreamerMessageHandlers.Find(MsgType))
310   Вызывает Handler->Execute(ConnectionId, JSONObj)
312 Иначе
315   Объявляет — uint16 PlayerConnectionId;
316   Если (!JSONObj->TryGetNumberField(TEXT("playerId"), PlayerConnectionId))
318     Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Message did not contain a field called 'playerId' - message=%ls", *Msg)
319     Завершает вызов без значения
323   Вызывает JSONObj->RemoveField(TEXT("playerId"))
325   Вызывает SendPlayerMessage(PlayerConnectionId, JSONObj)
```

<a id="sym-465615"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 329 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerConnected(uint16 ConnectionId)
```

AST · строки 329–334

```
332 Объявляет — TSharedPtr<FJsonObject> ConfigJSON = CreateConfigJSON();
333 Вызывает SendPlayerMessage(ConnectionId, ConfigJSON)
```

<a id="sym-465616"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 336 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerDisconnected(uint16 ConnectionId)
```

Передаёт управление UnsubscribePlayer с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает UnsubscribePlayer(ConnectionId)
```

<a id="sym-465617"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 341 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

AST · строки 341–377

```
343 Объявляет — const FString Msg = Utils::ToString(Message);
344 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "From Player id=%d: %ls", ConnectionId, *Msg)
346 Объявляет — FString MsgType;
347 Объявляет — TSharedPtr<FJsonObject> JSONObj = ParseMessage(Msg, MsgType);
348 Если (!JSONObj)
350   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to parse incoming player message.")
351   Завершает вызов без значения
354 Если (auto* Handler = PlayerMessageHandlers.Find(MsgType))
356   Вызывает Handler->Execute(ConnectionId, JSONObj)
358 Иначе
360   Если (!PlayerSubscriptions.Contains(ConnectionId))
362     Объявляет — TArray<FString> StreamerConnections = StreamersWS->GetConnectionNames();
363     Если (StreamerConnections.Num() == 0)
365       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Player %d sent a message, but no streamers were connected", ConnectionId)
366       Завершает вызов без значения
369     Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Player %d attempted to send an outgoing message without having subscribed first. Defaulting to %ls", ConnectionId, *StreamerConnections[0])
370     Вызывает SubscribePlayer(ConnectionId, StreamerConnections[0])
374   Вызывает JSONObj->SetStringField(TEXT("playerId"), FString::FromInt(ConnectionId))
375   Вызывает SendStreamerMessage(PlayerSubscriptions[ConnectionId], JSONObj)
```

<a id="sym-465618"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerIdMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 379 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerIdMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 379–387

```
381 Объявляет — FString StreamerName;
382 Если (JSONObj->TryGetStringField(TEXT("id"), StreamerName))
384   Вызывает StreamersWS->NameConnection(ConnectionId, StreamerName)
385   Вызывает StreamersWS->RemoveName(LEGACY_NAME)
```

<a id="sym-465619"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerPingMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 389 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 389–396

```
391 Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
392 Объявляет — TSharedRef<FJsonObject> PongJSON = MakeShared<FJsonObject>();
393 Вызывает PongJSON->SetStringField(TEXT("type"), "pong")
394 Вызывает PongJSON->SetNumberField(TEXT("time"), UnixTime)
395 Вызывает SendStreamerMessage(ConnectionId, PongJSON)
```

<a id="sym-465620"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnectMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 398 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnectMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 398–410

```
400 Объявляет — uint16 PlayerConnectionId;
401 Если (!JSONObj->TryGetNumberField(TEXT("playerId"), PlayerConnectionId))
403   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Disconnect message did not contain a field called 'playerId'")
404   Завершает вызов без значения
408 Вызывает UnsubscribePlayer(PlayerConnectionId)
409 Вызывает PlayersWS->Close(PlayerConnectionId)
```

<a id="sym-465621"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerListStreamersMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 412 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerListStreamersMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 412–424

```
414 Объявляет — TSharedRef<FJsonObject> listJSON = MakeShared<FJsonObject>();
415 Объявляет — const TArray<FString> Names = StreamersWS->GetConnectionNames();
416 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonNames;
417 Перебор — for (const FString& Name : Names)
419   Вызывает JsonNames.Add(MakeShared<FJsonValueString>(Name))
421 Вызывает listJSON->SetStringField(TEXT("type"), TEXT("streamerList"))
422 Вызывает listJSON->SetArrayField(TEXT("ids"), JsonNames)
423 Вызывает SendPlayerMessage(ConnectionId, listJSON)
```

<a id="sym-465622"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerSubscribeMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 426 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerSubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 426–437

```
428 Объявляет — FString StreamerName;
429 Если (!JSONObj->TryGetStringField(TEXT("streamerId"), StreamerName))
431   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Player %d subscribe message missing streamerId.", ConnectionId)
433 Иначе
435   Вызывает SubscribePlayer(ConnectionId, StreamerName)
```

<a id="sym-465623"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerUnsubscribeMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 439 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerUnsubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

Передаёт управление UnsubscribePlayer с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает UnsubscribePlayer(ConnectionId)
```

<a id="sym-465624"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerStatsMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 444 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerStatsMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 444–447

```
446 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Player %d stats = \n %ls", ConnectionId, *Utils::ToString(JSONObj.ToSharedRef()))
```

<a id="sym-465625"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerPingMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 449 · function

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 449–456

```
451 Объявляет — const double UnixTime = FDateTime::UtcNow().ToUnixTimestamp();
452 Объявляет — TSharedRef<FJsonObject> PongJSON = MakeShared<FJsonObject>();
453 Вызывает PongJSON->SetStringField(TEXT("type"), "pong")
454 Вызывает PongJSON->SetNumberField(TEXT("time"), UnixTime)
455 Вызывает SendPlayerMessage(ConnectionId, PongJSON)
```

<a id="sym-465626"></a>

## UE::PixelStreamingServers::FSignallingServer::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.cpp, строка 458 · function

```
void UE::PixelStreamingServers::FSignallingServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

AST · строки 458–476

```
460 Если (StreamersWS)
462   Объявляет — int NConnections = StreamersWS->Count();
465   Если (Probe && Probe->IsConnected())
466     Записывает в NConnections значение NConnections - 1
469   Вызывает OnNumStreamersReceived(NConnections)
471 Иначе
474   Вызывает OnNumStreamersReceived(0)
```

<a id="sym-465627"></a>

## UE::PixelStreamingServers::FSignallingServer::FSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 23 · prototype

```
UE::PixelStreamingServers::FSignallingServer::FSignallingServer()
```

[Разбор связанной реализации](symbols-0466.md#sym-465600)

<a id="sym-465628"></a>

## UE::PixelStreamingServers::FSignallingServer::~FSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 24 · prototype

```
UE::PixelStreamingServers::FSignallingServer::~FSignallingServer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465629"></a>

## UE::PixelStreamingServers::FSignallingServer::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 27 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::Stop()
```

[Разбор связанной реализации](symbols-0466.md#sym-465601)

Комментарий исходника

```
Begin FServerBase
```

<a id="sym-465630"></a>

## UE::PixelStreamingServers::FSignallingServer::TestConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 28 · prototype

```
bool UE::PixelStreamingServers::FSignallingServer::TestConnection()
```

[Разбор связанной реализации](symbols-0466.md#sym-465602)

<a id="sym-465631"></a>

## UE::PixelStreamingServers::FSignallingServer::LaunchImpl

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 29 · prototype

```
bool UE::PixelStreamingServers::FSignallingServer::LaunchImpl(FLaunchArgs & InLaunchArgs,TMap<EEndpoint,FURL> & OutEndpoints)
```

[Разбор связанной реализации](symbols-0466.md#sym-465603)

<a id="sym-465632"></a>

## UE::PixelStreamingServers::FSignallingServer::GetPathOnDisk

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 30 · prototype

```
FString UE::PixelStreamingServers::FSignallingServer::GetPathOnDisk()
```

[Разбор связанной реализации](symbols-0466.md#sym-465604)

<a id="sym-465633"></a>

## UE::PixelStreamingServers::FSignallingServer::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 31 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

[Разбор связанной реализации](symbols-0466.md#sym-465626)

<a id="sym-465634"></a>

## UE::PixelStreamingServers::FSignallingServer::GenerateDirectoriesToServe

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 35 · prototype

```
TArray<FWebSocketHttpMount> UE::PixelStreamingServers::FSignallingServer::GenerateDirectoriesToServe() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465605)

<a id="sym-465635"></a>

## UE::PixelStreamingServers::FSignallingServer::CreateConfigJSON

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 36 · prototype

```
TSharedRef<FJsonObject> UE::PixelStreamingServers::FSignallingServer::CreateConfigJSON() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465606)

<a id="sym-465636"></a>

## UE::PixelStreamingServers::FSignallingServer::ParseMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 37 · prototype

```
TSharedPtr<FJsonObject> UE::PixelStreamingServers::FSignallingServer::ParseMessage(const FString & InMessage,FString & OutMessageType) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465607)

<a id="sym-465637"></a>

## UE::PixelStreamingServers::FSignallingServer::SubscribePlayer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 39 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::SubscribePlayer(uint16 PlayerConnectionId,const FString & StreamerName)
```

[Разбор связанной реализации](symbols-0466.md#sym-465608)

<a id="sym-465638"></a>

## UE::PixelStreamingServers::FSignallingServer::UnsubscribePlayer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 40 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::UnsubscribePlayer(uint16 PlayerConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465609)

<a id="sym-465639"></a>

## UE::PixelStreamingServers::FSignallingServer::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 42 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465610)

<a id="sym-465640"></a>

## UE::PixelStreamingServers::FSignallingServer::SendStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 43 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465611)

<a id="sym-465641"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 46 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerConnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465612)

Комментарий исходника

```
event handlers
```

<a id="sym-465642"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 47 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465613)

<a id="sym-465643"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 48 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

[Разбор связанной реализации](symbols-0466.md#sym-465614)

<a id="sym-465644"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 49 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerConnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465615)

<a id="sym-465645"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerDisconnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 50 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerDisconnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465616)

<a id="sym-465646"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 51 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

[Разбор связанной реализации](symbols-0466.md#sym-465617)

<a id="sym-465647"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerIdMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 54 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerIdMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465618)

Комментарий исходника

```
message handlers
```

<a id="sym-465648"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerPingMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 55 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465619)

<a id="sym-465649"></a>

## UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnectMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 56 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnStreamerDisconnectMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465620)

<a id="sym-465650"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerListStreamersMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 57 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerListStreamersMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465621)

<a id="sym-465651"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerSubscribeMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 58 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerSubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465622)

<a id="sym-465652"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerUnsubscribeMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 59 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerUnsubscribeMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465623)

<a id="sym-465653"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerStatsMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 60 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerStatsMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465624)

<a id="sym-465654"></a>

## UE::PixelStreamingServers::FSignallingServer::OnPlayerPingMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 61 · prototype

```
void UE::PixelStreamingServers::FSignallingServer::OnPlayerPingMessage(uint16 ConnectionId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465625)

<a id="sym-465655"></a>

## UE::PixelStreamingServers::FSignallingServer::DECLARE_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServer.h, строка 70 · prototype

```
UE::PixelStreamingServers::FSignallingServer::DECLARE_DELEGATE_TwoParams(FMessageHandler,uint16,TSharedPtr<FJsonObject>)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FMessageHandler,uint16,TSharedPtr<FJsonObject>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-465656"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.cpp, строка 7 · function

```
void UE::PixelStreamingServers::FSignallingServerLegacy::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 7–44

```
11 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
12 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Sending to player id=%d: %ls", PlayerId, *MessageString)
14 Объявляет — FString MessageType;
15 Если (!JSONObj->TryGetStringField(TEXT("type"), MessageType))
17   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "No message type on message sent to player %d", PlayerId)
18   Завершает вызов без значения
21 Объявляет — static const TSet<FString> ForwardMessages = { "offer", "answer", "iceCandidate", "config", };
28 Если (ForwardMessages.Contains(MessageType))
30   Вызывает PlayersWS->Send(PlayerId, MessageString)
31   Завершает вызов без значения
33 Иначе
33   Если (MessageType == FString(TEXT("disconnectPlayer")))
35     Вызывает PlayersWS->Close(PlayerId)
36     Завершает вызов без значения
38   Иначе
41     Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported message type sent to player")
42     Завершает вызов без значения
```

<a id="sym-465657"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::SendStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.cpp, строка 46 · function

```
void UE::PixelStreamingServers::FSignallingServerLegacy::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj)
```

AST · строки 46–91

```
50 Объявляет — const FString MessageString = Utils::ToString(JSONObj);
51 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Sending to streamer id=%d: %ls", StreamerId, *MessageString)
53 Объявляет — FString MessageType;
54 Если (!JSONObj->TryGetStringField(TEXT("type"), MessageType))
56   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "No message type on message sent to streamer %d", StreamerId)
57   Завершает вызов без значения
60 Объявляет — static const TSet<FString> ForwardMessages = { "offer", "answer", "iceCandidate", "config", "identify", "playerConnected", "playerDisconnected" };
70 Если (ForwardMessages.Contains(MessageType))
72   Вызывает StreamersWS->Send(StreamerId, MessageString)
73   Завершает вызов без значения
75 Иначе
75   Если (MessageType == FString(TEXT("stats")))
77     Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Player stats = \n %ls", *MessageString)
78     Завершает вызов без значения
80   Иначе
80     Если (MessageType == FString(TEXT("kick")))
83       Завершает вызов без значения
85     Иначе
88       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported message type sent to streamer")
89       Завершает вызов без значения
```

<a id="sym-465658"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::OnStreamerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.cpp, строка 93 · function

```
void UE::PixelStreamingServers::FSignallingServerLegacy::OnStreamerConnected(uint16 ConnectionId)
```

AST · строки 93–113

```
95 Если (StreamersWS->GetConnections().Num() > 1)
97   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Streamer (id=%d) attempted to connect to the signalling server, but we already have a streamer connected", ConnectionId)
98   Завершает вызов без значения
101 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Streamer websocket connected, id=%d", ConnectionId)
104 Объявляет — TSharedPtr<FJsonObject> JSONObj = CreateConfigJSON();
105 Вызывает SendStreamerMessage(ConnectionId, JSONObj)
108 Объявляет — TSharedRef<FJsonObject> idJSON = MakeShared<FJsonObject>();
109 Вызывает idJSON->SetStringField(TEXT("type"), "identify")
110 Вызывает SendStreamerMessage(ConnectionId, idJSON)
112 Вызывает StreamersWS->NameConnection(ConnectionId, TEXT("_LEGACY_"))
```

<a id="sym-465659"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::OnPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.cpp, строка 115 · function

```
void UE::PixelStreamingServers::FSignallingServerLegacy::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

AST · строки 115–149

```
117 Объявляет — const FString Msg = Utils::ToString(Message);
118 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "From Player id=%d: %ls", ConnectionId, *Msg)
120 Объявляет — FString MsgType;
121 Объявляет — TSharedPtr<FJsonObject> JSONObj = ParseMessage(Msg, MsgType);
122 Если (!JSONObj)
124   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to parse incoming player message.")
125   Завершает вызов без значения
128 Если (auto* Handler = PlayerMessageHandlers.Find(MsgType))
130   Вызывает Handler->Execute(ConnectionId, JSONObj)
132 Иначе
134   Объявляет — TArray<FString> StreamerConnections = StreamersWS->GetConnectionNames();
135   Если (StreamerConnections.Num() == 0)
137     Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Player %d sent a message, but no streamers were connected", ConnectionId)
138     Завершает вызов без значения
141   Объявляет — uint16 StreamerConnectionId = INDEX_NONE;
142   Если (StreamersWS->GetNamedConnection(StreamerConnections[0], StreamerConnectionId))
145     Вызывает JSONObj->SetStringField(TEXT("playerId"), FString::FromInt(ConnectionId))
146     Вызывает SendStreamerMessage(StreamerConnectionId, JSONObj)
```

<a id="sym-465660"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::SendPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.h, строка 18 · prototype

```
void UE::PixelStreamingServers::FSignallingServerLegacy::SendPlayerMessage(uint16 PlayerId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465656)

<a id="sym-465661"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::SendStreamerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.h, строка 19 · prototype

```
void UE::PixelStreamingServers::FSignallingServerLegacy::SendStreamerMessage(uint16 StreamerId,TSharedPtr<FJsonObject> JSONObj)
```

[Разбор связанной реализации](symbols-0466.md#sym-465657)

<a id="sym-465662"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::OnStreamerConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.h, строка 21 · prototype

```
void UE::PixelStreamingServers::FSignallingServerLegacy::OnStreamerConnected(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465658)

<a id="sym-465663"></a>

## UE::PixelStreamingServers::FSignallingServerLegacy::OnPlayerMessage

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SignallingServerLegacy.h, строка 22 · prototype

```
void UE::PixelStreamingServers::FSignallingServerLegacy::OnPlayerMessage(uint16 ConnectionId,TArrayView<uint8> Message)
```

[Разбор связанной реализации](symbols-0466.md#sym-465659)

<a id="sym-465664"></a>

## UE::PixelStreaming::GetNextAvailablePort

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/SocketUtils.cpp, строка 12 · function

```
int UE::PixelStreaming::GetNextAvailablePort(TOptional<int> StartingPort)
```

AST · строки 12–32

```
14 Объявляет — int32 CandidateNextPort = StartingPort.Get((4000 + NextGeneratedPort.Increment()) % 65535);
15 Объявляет — int32 NumRemainingPorts = 65535 - CandidateNextPort;
16 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
17 Объявляет — TSharedRef<FInternetAddr> LocalHostAddr = SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv4);
18 Вызывает LocalHostAddr->SetPort(CandidateNextPort)
22 Объявляет — FUniqueSocket Socket = SocketSubsystem->CreateUniqueSocket(NAME_Stream, TEXT("DummySocket"), FNetworkProtocolTypes::IPv4);
23 Объявляет — int32 BoundPort = SocketSubsystem->BindNextPort(Socket.Get(), LocalHostAddr.Get(), NumRemainingPorts, 1);
24 Если (BoundPort == 0)
26   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Failed to find an available port!")
27   Возвращает -1
29 Записывает в CandidateNextPort значение BoundPort
31 Возвращает CandidateNextPort
```

<a id="sym-465665"></a>

## UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 30 · prototype

```
UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForServerOrTimeout,TSharedPtr<UE::PixelStreamingServers::IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-465666"></a>

## UE::PixelStreamingServers::FWaitForServerOrTimeout::Update

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 31 · function

```
bool UE::PixelStreamingServers::FWaitForServerOrTimeout::Update()
```

AST · строки 31–38

```
33 Если (Server)
35   Возвращает Server->IsTimedOut() || Server->IsReady()
37 Возвращает true
```

<a id="sym-465667"></a>

## UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 40 · prototype

```
UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCleanupServer,TSharedPtr<IServer>,Server)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-465668"></a>

## UE::PixelStreamingServers::FCleanupServer::Update

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 41 · function

```
bool UE::PixelStreamingServers::FCleanupServer::Update()
```

AST · строки 41–48

```
43 Если (Server)
45   Вызывает Server->Stop()
47 Возвращает true
```

<a id="sym-465669"></a>

## UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 50 · prototype

```
UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCheckNumStreamers,TSharedPtr<IServer>,Server,uint16,ExpectedNumStreamers)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-465670"></a>

## UE::PixelStreamingServers::FCheckNumStreamers::Update

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 51 · function

```
bool UE::PixelStreamingServers::FCheckNumStreamers::Update()
```

AST · строки 51–75

```
53 Если (Server && Server->IsReady())
55   Объявляет — uint16 ActualNumberOfStreamers = 0;
57   Вызывает Server->GetNumStreamers([&ActualNumberOfStreamers](uint16 NumStreamers) { ActualNumberOfStreamers = NumStreamers; })
61   Объявляет — bool bTestPassed = ActualNumberOfStreamers == ExpectedNumStreamers;
62   Объявляет — FString LogString = FString::Printf(TEXT("Testing num ws connections. Actual=%d | Expected=%d"), ActualNumberOfStreamers, ExpectedNumStreamers);
63   Если (bTestPassed)
65     Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Success: %ls", *LogString)
66     Возвращает true
68   Иначе
68     Если (GetCurrentRunTime() > 2.0f)
70       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed (timed out after 2s): %ls", *LogString)
71       Возвращает true
74 Возвращает false
```

<a id="sym-465671"></a>

## UE::PixelStreamingServers::FCheckNumStreamers::Update::__anon8cb6b70c0102

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 57 · function

```
UE::PixelStreamingServers::FCheckNumStreamers::Update::__anon8cb6b70c0102(uint16 NumStreamers)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — [&ActualNumberOfStreamers]
58 Записывает в ActualNumberOfStreamers значение NumStreamers
```

<a id="sym-465672"></a>

## UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 77 · prototype

```
UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FStartWebsocketClient,TSharedPtr<IServer>,Server,TSharedPtr<FWebSocketProbe>,Probe,FURL,WSStreamerURL)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-465673"></a>

## UE::PixelStreamingServers::FStartWebsocketClient::Update

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 78 · function

```
bool UE::PixelStreamingServers::FStartWebsocketClient::Update()
```

AST · строки 78–106

```
80 Если (GetCurrentRunTime() > 2.0f)
82   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Timed out after 2s of waiting for websocket to connect")
83   Возвращает true
87 Если (!Server || !Server->IsReady())
89   Возвращает false
92 Если (!Probe)
94   Возвращает false
97 Если (Probe->Probe())
99   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket client probe connected.")
100   Возвращает true
102 Иначе
104   Возвращает false
```

<a id="sym-465674"></a>

## UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 108 · prototype

```
UE::PixelStreamingServers::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCloseWebsocketClient,TSharedPtr<IServer>,Server,TSharedPtr<FWebSocketProbe>,Probe)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-465675"></a>

## UE::PixelStreamingServers::FCloseWebsocketClient::Update

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 109 · function

```
bool UE::PixelStreamingServers::FCloseWebsocketClient::Update()
```

AST · строки 109–140

```
111 Если (GetCurrentRunTime() > 2.0f)
113   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Timed out after 2s of waiting for websocket to close")
114   Возвращает true
118 Если (!Server || !Server->IsReady())
120   Возвращает false
124 Если (!Probe)
126   Возвращает false
129 Если (Probe->IsConnected())
131   Вызывает Probe->Close()
132   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Asked websocket client probe to close.")
133   Возвращает false
135 Иначе
137   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket client probe closed.")
138   Возвращает true
```

<a id="sym-465676"></a>

## UE::PixelStreamingServers::GetCirrusBinaryAbsPath

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 142 · function

```
FString UE::PixelStreamingServers::GetCirrusBinaryAbsPath()
```

AST · строки 142–165

```
145 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
146   Объявляет — FString ServerPath = FPaths::EnginePluginsDir() / TEXT("Media") / TEXT("PixelStreaming") / TEXT("Resources") / TEXT("WebServers") / TEXT("SignallingWebServer");
149   Ветка препроцессора — #if PLATFORM_WINDOWS
150     Записывает в ServerPath значение ServerPath / TEXT("cirrus.exe")
151     Ветка препроцессора — #else
152       Записывает в ServerPath значение ServerPath / TEXT("cirrus")
154   Записывает в ServerPath значение FPaths::ConvertRelativePathToFull(ServerPath)
156   Возвращает ServerPath
158   Ветка препроцессора — #elif PLATFORM_MAC
159     Вызывает UE_LOGF(LogPixelStreamingServers, Error, "No cirrus binaries exist for Mac!")
160     Возвращает ""
161     Ветка препроцессора — #else
162       Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Unsupported platform for Pixel Streaming.")
163       Возвращает ""
```

<a id="sym-465677"></a>

## UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 168 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLaunchDownloadedCirrusTest,"System.Plugins.PixelStreaming.LaunchDownloadedCirrus",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest(const FString & Parameters)
```

AST · строки 168–231

```
170 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "----------- LaunchDownloadedCirrusTest -----------")
172 Объявляет — TSharedPtr<IServer> SignallingServer = MakeCirrusServer();
173 Объявляет — FLaunchArgs LaunchArgs;
174 Записывает в LaunchArgs.bPollUntilReady значение true
175 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
176 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
177 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --SFUPort=%d --StreamerPort=%d --MatchmakerPort=%d"), HttpPort, SFUPort, StreamerPort, MatchmakerPort)
179 Если (bTestServerBinary)
181   Записывает в LaunchArgs.ServerBinaryOverridePath значение GetCirrusBinaryAbsPath()
184 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
186 Если (!bLaunched)
191   Возвращает true
194 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]); UE_LOGF(LogPixelStreamingServers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress); TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress); FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress); TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress); FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress); TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress); FString ActualSFUUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_SFU]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for SFU messages. Actual=%ls | Expected=%ls", *ActualSFUUrl, *ExpectedSFUAddress); TestTrue(FString::Printf(TEXT("Websocket address for SFU messages. Actual=%s | Expected=%s"), *ActualSFUUrl, *ExpectedSFUAddress), ActualSFUUrl == ExpectedSFUAddress); FString ActualMatchmakerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Matchmaker]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for matchmaker messages. Actual=%ls | Expected=%ls", *ActualMatchmakerUrl, *ExpectedMatchmakerAddress); TestTrue(FString::Printf(TEXT("Websocket address for matchmaker messages. Actual=%s | Expected=%s"), *ActualMatchmakerUrl, *ExpectedMatchmakerAddress), ActualMatchmakerUrl == ExpectedMatchmakerAddress); })
223 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
227 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
228 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
230 Возвращает true
```

<a id="sym-465678"></a>

## UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest::__anon8cb6b70c0202

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 194 · function

```
UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest::__anon8cb6b70c0202(TMap<EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 194–221

```
194 Захват лямбды — [this]
195 Вызывает TestTrue("Got server OnReady.", true)
197 Объявляет — FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]);
198 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress)
199 Вызывает TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress)
202 Объявляет — FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]);
203 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress)
204 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress)
207 Объявляет — FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]);
208 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress)
209 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress)
212 Объявляет — FString ActualSFUUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_SFU]);
213 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for SFU messages. Actual=%ls | Expected=%ls", *ActualSFUUrl, *ExpectedSFUAddress)
214 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for SFU messages. Actual=%s | Expected=%s"), *ActualSFUUrl, *ExpectedSFUAddress), ActualSFUUrl == ExpectedSFUAddress)
217 Объявляет — FString ActualMatchmakerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Matchmaker]);
218 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for matchmaker messages. Actual=%ls | Expected=%ls", *ActualMatchmakerUrl, *ExpectedMatchmakerAddress)
219 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for matchmaker messages. Actual=%s | Expected=%s"), *ActualMatchmakerUrl, *ExpectedMatchmakerAddress), ActualMatchmakerUrl == ExpectedMatchmakerAddress)
```

<a id="sym-465679"></a>

## UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest::__anon8cb6b70c0302

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 223 · function

```
UE::PixelStreamingServers::FLaunchDownloadedCirrusTest::RunTest::__anon8cb6b70c0302()
```

Лямбда AST · строки 223–225

```
223 Захват лямбды — [this]
224 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-465680"></a>

## UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 234 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLaunchEmbeddedCirrusTest,"System.Plugins.PixelStreaming.LaunchEmbeddedCirrus",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest(const FString & Parameters)
```

AST · строки 234–281

```
236 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "----------- LaunchEmbeddedCirrusTest -----------")
238 Объявляет — TSharedPtr<IServer> SignallingServer = MakeSignallingServer();
239 Объявляет — FLaunchArgs LaunchArgs;
240 Записывает в LaunchArgs.bPollUntilReady значение true
241 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
242 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
243 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
245 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
246 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
247 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
249 Если (!bLaunched)
251   Возвращает false
254 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]); UE_LOGF(LogPixelStreamingServers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress); TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress); FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress); TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress); FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]); UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress); TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress); })
273 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
277 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
278 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
280 Возвращает true
```

<a id="sym-465681"></a>

## UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest::__anon8cb6b70c0402

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 254 · function

```
UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest::__anon8cb6b70c0402(TMap<EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 254–271

```
254 Захват лямбды — [this]
255 Вызывает TestTrue("Got server OnReady.", true)
257 Объявляет — FString ActualWebserverUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Webserver]);
258 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Http address for webserver. Actual=%ls | Expected=%ls", *ActualWebserverUrl, *ExpectedWebserverAddress)
259 Вызывает TestTrue(FString::Printf(TEXT("Http address for webserver. Actual=%s | Expected=%s"), *ActualWebserverUrl, *ExpectedWebserverAddress), ActualWebserverUrl == ExpectedWebserverAddress)
262 Объявляет — FString ActualStreamerUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Streamer]);
263 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for streamer messages. Actual=%ls | Expected=%ls", *ActualStreamerUrl, *ExpectedStreamerAddress)
264 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for streamer messages. Actual=%s | Expected=%s"), *ActualStreamerUrl, *ExpectedStreamerAddress), ActualStreamerUrl == ExpectedStreamerAddress)
267 Объявляет — FString ActualPlayersUrl = Utils::ToString(Endpoints[EEndpoint::Signalling_Players]);
268 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket address for player messages. Actual=%ls | Expected=%ls", *ActualPlayersUrl, *ExpectedPlayerWSAddress)
269 Вызывает TestTrue(FString::Printf(TEXT("Websocket address for player messages. Actual=%s | Expected=%s"), *ActualPlayersUrl, *ExpectedPlayerWSAddress), ActualPlayersUrl == ExpectedPlayerWSAddress)
```

<a id="sym-465682"></a>

## UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest::__anon8cb6b70c0502

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 273 · function

```
UE::PixelStreamingServers::FLaunchEmbeddedCirrusTest::RunTest::__anon8cb6b70c0502()
```

Лямбда AST · строки 273–275

```
273 Захват лямбды — [this]
274 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-465683"></a>

## UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 284 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTwoWebsocketToEmbeddedCirrusTest,"System.Plugins.PixelStreaming.TwoWebsocketToEmbeddedCirrus",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest(const FString & Parameters)
```

AST · строки 284–346

```
286 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "----------- TwoWebsocketToEmbeddedCirrus -----------")
288 Объявляет — TSharedPtr<IServer> SignallingServer = MakeSignallingServer();
289 Объявляет — FLaunchArgs LaunchArgs;
290 Записывает в LaunchArgs.bPollUntilReady значение true
291 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
292 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
293 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d"), HttpPort, StreamerPort)
295 Объявляет — bool bLaunched = SignallingServer->Launch(LaunchArgs);
296 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Embedded cirrus launched: %ls", bLaunched ? TEXT("true") : TEXT("false"))
297 Вызывает TestTrue("Embedded cirrus launched.", bLaunched)
299 Если (!bLaunched)
301   Возвращает false
304 Объявляет — FURL WSStreamerURL;
305 Записывает в WSStreamerURL.Protocol значение TEXT("ws")
306 Записывает в WSStreamerURL.Host значение TEXT("127.0.0.1")
307 Записывает в WSStreamerURL.Port значение StreamerPort
308 Записывает в WSStreamerURL.Map значение FString()
310 Вызывает SignallingServer->OnReady.AddLambda([this](TMap<EEndpoint, FURL> Endpoints) { TestTrue("Got server OnReady.", true); })
314 Вызывает SignallingServer->OnFailedToReady.AddLambda([this]() { TestTrue("Server was not ready.", false); })
319 Объявляет — TArray<FString> Protocols;
320 Вызывает Protocols.Add(FString(TEXT("binary")))
321 Объявляет — TSharedPtr<FWebSocketProbe> Client1 = TSharedPtr<FWebSocketProbe>(new FWebSocketProbe(WSStreamerURL, Protocols));
322 Объявляет — TSharedPtr<FWebSocketProbe> Client2 = TSharedPtr<FWebSocketProbe>(new FWebSocketProbe(WSStreamerURL, Protocols));
324 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForServerOrTimeout(SignallingServer))
326 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 0))
328 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartWebsocketClient(SignallingServer, Client1, WSStreamerURL))
330 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 1))
332 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartWebsocketClient(SignallingServer, Client2, WSStreamerURL))
334 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 2))
336 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCloseWebsocketClient(SignallingServer, Client1))
338 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 1))
340 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCloseWebsocketClient(SignallingServer, Client2))
342 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckNumStreamers(SignallingServer, 0))
344 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCleanupServer(SignallingServer))
345 Возвращает true
```

<a id="sym-465684"></a>

## UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest::__anon8cb6b70c0602

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 310 · function

```
UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest::__anon8cb6b70c0602(TMap<EEndpoint, FURL> Endpoints)
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [this]
311 Вызывает TestTrue("Got server OnReady.", true)
```

<a id="sym-465685"></a>

## UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest::__anon8cb6b70c0702

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/Tests/ServerTests.cpp, строка 314 · function

```
UE::PixelStreamingServers::FTwoWebsocketToEmbeddedCirrusTest::RunTest::__anon8cb6b70c0702()
```

Лямбда AST · строки 314–316

```
314 Захват лямбды — [this]
315 Вызывает TestTrue("Server was not ready.", false)
```

<a id="sym-465686"></a>

## UE::PixelStreamingServers::FWebSocketProbe::FWebSocketProbe

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketProbe.h, строка 28 · function

```
UE::PixelStreamingServers::FWebSocketProbe::FWebSocketProbe(FURL Url,TArray<FString> Protocols=TArray<FString> ())
```

AST · строки 28–37

```
29 Инициализирует — : WebSocket(FWebSocketsModule::Get().CreateWebSocket(Utils::ToString(Url), Protocols)) , bShouldAttemptReconnect(true) , bIsClosing(false)
33 Вызывает WebSocket->OnConnectionError().AddLambda([Url, &bShouldAttemptReconnect = bShouldAttemptReconnect](const FString& Error) { UE_LOGF(LogPixelStreamingServers, Log, "Probing websocket %ls | Msg= \"%ls\" | Retrying...", *Utils::ToString(Url), *Error); bShouldAttemptReconnect = true; })
```

<a id="sym-465687"></a>

## UE::PixelStreamingServers::FWebSocketProbe::FWebSocketProbe::__anon2f30c9e40102

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketProbe.h, строка 33 · function

```
UE::PixelStreamingServers::FWebSocketProbe::FWebSocketProbe::__anon2f30c9e40102(const FString& Error)
```

Лямбда AST · строки 33–36

```
33 Захват лямбды — [Url, &bShouldAttemptReconnect = bShouldAttemptReconnect]
34 Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Probing websocket %ls | Msg= \"%ls\" | Retrying...", *Utils::ToString(Url), *Error)
35 Записывает в bShouldAttemptReconnect значение true
```

<a id="sym-465688"></a>

## UE::PixelStreamingServers::FWebSocketProbe::Close

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketProbe.h, строка 39 · function

```
void UE::PixelStreamingServers::FWebSocketProbe::Close()
```

AST · строки 39–46

```
41 Если (WebSocket->IsConnected() && !bIsClosing)
43   Вызывает WebSocket->Close()
45 Записывает в bIsClosing значение true
```

<a id="sym-465689"></a>

## UE::PixelStreamingServers::FWebSocketProbe::IsConnected

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketProbe.h, строка 48 · function

```
bool UE::PixelStreamingServers::FWebSocketProbe::IsConnected() const
```

Возвращает результат WebSocket->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает WebSocket->IsConnected()
```

<a id="sym-465690"></a>

## UE::PixelStreamingServers::FWebSocketProbe::Probe

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketProbe.h, строка 53 · function

```
bool UE::PixelStreamingServers::FWebSocketProbe::Probe()
```

AST · строки 53–65

```
55 Объявляет — bool bIsConnected = WebSocket->IsConnected();
57 Если (!bIsConnected && bShouldAttemptReconnect)
59   Вызывает WebSocket->Connect()
60   Записывает в bShouldAttemptReconnect значение false
61   Записывает в bIsClosing значение false
64 Возвращает bIsConnected
```

<a id="sym-465691"></a>

## UE::PixelStreamingServers::FWebSocketConnection::FWebSocketConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 17 · function

```
UE::PixelStreamingServers::FWebSocketConnection::FWebSocketConnection(INetworkingWebSocket * InSocketConnection)
```

AST · строки 17–22

```
18 Инициализирует — : Id(IdGenerator.Increment()) , SocketConnection(InSocketConnection)
21 Записывает в UrlArgs значение SocketConnection->GetUrlArgs()
```

<a id="sym-465692"></a>

## UE::PixelStreamingServers::FWebSocketConnection::~FWebSocketConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 24 · function

```
UE::PixelStreamingServers::FWebSocketConnection::~FWebSocketConnection()
```

AST · строки 24–31

```
26 Если (SocketConnection)
28   Операция — delete SocketConnection
29   Записывает в SocketConnection значение nullptr
```

<a id="sym-465693"></a>

## UE::PixelStreamingServers::FWebSocketConnection::GetId

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 33 · function

```
uint16 UE::PixelStreamingServers::FWebSocketConnection::GetId() const
```

AST · строки 33–36

```
35 Возвращает Id
```

<a id="sym-465694"></a>

## UE::PixelStreamingServers::FWebSocketConnection::GetUrlArgs

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 38 · function

```
TArray<FString> UE::PixelStreamingServers::FWebSocketConnection::GetUrlArgs() const
```

AST · строки 38–41

```
40 Возвращает UrlArgs
```

<a id="sym-465695"></a>

## UE::PixelStreamingServers::FWebSocketConnection::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 43 · function

```
bool UE::PixelStreamingServers::FWebSocketConnection::Send(FString Message) const
```

AST · строки 43–51

```
46 Объявляет — FTCHARToUTF8 UTF8String(*Message);
50 Возвращает SocketConnection->Send((const uint8*) UTF8String.Get(), UTF8String.Length(), false)
```

<a id="sym-465696"></a>

## UE::PixelStreamingServers::FWebSocketConnection::SetCallbacks

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 53 · function

```
void UE::PixelStreamingServers::FWebSocketConnection::SetCallbacks()
```

AST · строки 53–60

```
55 Если (SocketConnection)
57   Вызывает SocketConnection->SetReceiveCallBack(OnPacketReceivedCallback)
58   Вызывает SocketConnection->SetSocketClosedCallBack(OnClosedCallback)
```

<a id="sym-465697"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::FWebSocketServerWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 66 · function

```
UE::PixelStreamingServers::FWebSocketServerWrapper::FWebSocketServerWrapper()
```

AST · строки 66–71

```
67 Инициализирует — : FTickableGameObject(ETickableTickType::Never) , bLaunched(false)
69 Пустое тело функции.
```

<a id="sym-465698"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::~FWebSocketServerWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 73 · function

```
UE::PixelStreamingServers::FWebSocketServerWrapper::~FWebSocketServerWrapper()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Stop()
```

<a id="sym-465699"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::EnableWebServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 78 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::EnableWebServer(TArray<FWebSocketHttpMount> InDirectoriesToServe)
```

AST · строки 78–82

```
80 Записывает в bEnableWebServer значение true
81 Записывает в DirectoriesToServe значение InDirectoriesToServe
```

<a id="sym-465700"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Launch

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 84 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Launch(uint16 Port)
```

AST · строки 84–108

```
86 Вызывает SetTickableTickType(ETickableTickType::Always)
88 Записывает в WSServer значение FModuleManager::Get().LoadModuleChecked<IWebSocketNetworkingModule>(TEXT("WebSocketNetworking")).CreateServer()
90 Если (bEnableWebServer)
92   Вызывает WSServer->EnableHTTPServer(DirectoriesToServe)
95 Вызывает OnClientConnectedCallback.BindRaw(this, &FWebSocketServerWrapper::OnConnectionOpened)
96 Записывает в bLaunched значение WSServer->Init(Port, OnClientConnectedCallback)
97 Если (!bLaunched)
99   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Failed to launch Websocket server at ws://127.0.0.1:%d", Port)
100   Вызывает WSServer.Reset()
101   Вызывает OnClientConnectedCallback.Unbind()
103 Иначе
105   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Started Websocket server at ws://127.0.0.1:%d", Port)
107 Возвращает bLaunched
```

<a id="sym-465701"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::IsLaunched

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 110 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::IsLaunched() const
```

AST · строки 110–113

```
112 Возвращает bLaunched
```

<a id="sym-465702"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::HasConnections

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 115 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::HasConnections() const
```

AST · строки 115–118

```
117 Возвращает Connections.Num() > 0
```

<a id="sym-465703"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetFirstConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 120 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::GetFirstConnection(uint16 & OutConnectionId) const
```

AST · строки 120–128

```
122 Если (Connections.Num() > 0)
124   Записывает в OutConnectionId значение Connections.CreateConstIterator().Key()
125   Возвращает true
127 Возвращает false
```

<a id="sym-465704"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::NameConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 130 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::NameConnection(uint16 ConnectionId,const FString & Name)
```

AST · строки 130–136

```
132 Если (auto* Connection = Connections.Find(ConnectionId))
134   Записывает в NamedConnections.FindOrAdd(Name) значение ConnectionId
```

<a id="sym-465705"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::RemoveName

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 138 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::RemoveName(const FString & Name)
```

Передаёт управление NamedConnections.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает NamedConnections.Remove(Name)
```

<a id="sym-465706"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetNamedConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 143 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::GetNamedConnection(const FString & Name,uint16 & OutConnectionId) const
```

AST · строки 143–151

```
145 Если (auto* ConnectionId = NamedConnections.Find(Name))
147   Записывает в OutConnectionId значение *ConnectionId
148   Возвращает true
150 Возвращает false
```

<a id="sym-465707"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnectionNames

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 153 · function

```
TArray<FString> UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnectionNames() const
```

AST · строки 153–161

```
155 Объявляет — TArray<FString> Names;
156 Перебор — for (auto [Name, ConnectionId] : NamedConnections)
158   Вызывает Names.Add(Name)
160 Возвращает Names
```

<a id="sym-465708"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 163 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::Stop()
```

AST · строки 163–171

```
165 Вызывает SetTickableTickType(ETickableTickType::Never)
167 Записывает в bLaunched значение false
168 Вызывает Connections.Empty()
169 Вызывает OnClientConnectedCallback.Unbind()
170 Вызывает WSServer.Reset()
```

<a id="sym-465709"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Close

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 173 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Close(uint16 ConnectionId)
```

AST · строки 173–189

```
175 Цикл — for (const FString* Key = NamedConnections.FindKey(ConnectionId); Key; Key = NamedConnections.FindKey(ConnectionId))
177   Вызывает NamedConnections.Remove(*Key)
180 Если (Connections.Contains(ConnectionId))
182   Возвращает Connections.Remove(ConnectionId) > 0
184 Иначе
186   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Could not close websocket connection because there was no connection=%d.", ConnectionId)
187   Возвращает false
```

<a id="sym-465710"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 191 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Send(uint16 ConnectionId,FString Message) const
```

AST · строки 191–202

```
193 Если (Connections.Contains(ConnectionId))
195   Возвращает Connections[ConnectionId]->Send(Message)
197 Иначе
199   Вызывает UE_LOGF(LogPixelStreamingServers, Warning, "Did not send websocket message because there was no connection=%d.", ConnectionId)
200   Возвращает false
```

<a id="sym-465711"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 204 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Send(const FString & ConnectionName,FString Message) const
```

AST · строки 204–211

```
206 Если (auto* ConnectionId = NamedConnections.Find(ConnectionName))
208   Возвращает Send(*ConnectionId, Message)
210 Возвращает false
```

<a id="sym-465712"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionOpened

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 213 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionOpened(INetworkingWebSocket * Socket)
```

AST · строки 213–238

```
215 Если (!Socket)
217   Вызывает UE_LOGF(LogPixelStreamingServers, Error, "Websocket client connected with a null socket.")
218   Завершает вызов без значения
220 Иначе
222   Вызывает UE_LOGF(LogPixelStreamingServers, Log, "Websocket client connected. Remote=%ls | Local=%ls", *Socket->RemoteEndPoint(true), *Socket->LocalEndPoint(true))
226 Объявляет — TUniquePtr<FWebSocketConnection> Connection = MakeUnique<FWebSocketConnection>(Socket);
227 Объявляет — const uint16 Id = Connection->GetId();
230 Вызывает Connection->OnPacketReceivedCallback.BindRaw(this, &FWebSocketServerWrapper::OnPacketReceived, Id)
231 Вызывает Connection->OnClosedCallback.BindRaw(this, &FWebSocketServerWrapper::OnConnectionClosed, Id)
232 Вызывает Connection->SetCallbacks()
234 Вызывает Connections.Add(Id, MoveTemp(Connection))
237 Вызывает OnOpenConnection.Broadcast(Id)
```

<a id="sym-465713"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnPacketReceived

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 240 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnPacketReceived(void * Data,int32 Size,uint16 ConnectionId)
```

AST · строки 240–247

```
242 Если (Size > 0)
244   Объявляет — TArrayView<uint8> DataView = MakeArrayView(static_cast<uint8*>(Data), Size);
245   Вызывает OnMessage.Broadcast(ConnectionId, DataView)
```

<a id="sym-465714"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionClosed

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 249 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionClosed(uint16 ConnectionId)
```

AST · строки 249–258

```
251 Цикл — for (const FString* Key = NamedConnections.FindKey(ConnectionId); Key; Key = NamedConnections.FindKey(ConnectionId))
253   Вызывает NamedConnections.Remove(*Key)
256 Вызывает Connections.Remove(ConnectionId)
257 Вызывает OnClosedConnection.Broadcast(ConnectionId)
```

<a id="sym-465715"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.cpp, строка 260 · function

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::Tick(float DeltaTime)
```

AST · строки 260–272

```
262 Если (!IsLaunched())
264   Завершает вызов без значения
267 Если (WSServer)
270   Вызывает WSServer->Tick()
```

<a id="sym-465716"></a>

## UE::PixelStreamingServers::FWebSocketConnection::FWebSocketConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 21 · prototype

```
UE::PixelStreamingServers::FWebSocketConnection::FWebSocketConnection(INetworkingWebSocket * InSocketConnection)
```

[Разбор связанной реализации](symbols-0466.md#sym-465691)

<a id="sym-465717"></a>

## UE::PixelStreamingServers::FWebSocketConnection::~FWebSocketConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 22 · prototype

```
UE::PixelStreamingServers::FWebSocketConnection::~FWebSocketConnection()
```

[Разбор связанной реализации](symbols-0466.md#sym-465692)

<a id="sym-465718"></a>

## UE::PixelStreamingServers::FWebSocketConnection::GetId

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 23 · prototype

```
uint16 UE::PixelStreamingServers::FWebSocketConnection::GetId() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465693)

<a id="sym-465719"></a>

## UE::PixelStreamingServers::FWebSocketConnection::GetUrlArgs

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 24 · prototype

```
TArray<FString> UE::PixelStreamingServers::FWebSocketConnection::GetUrlArgs() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465694)

<a id="sym-465720"></a>

## UE::PixelStreamingServers::FWebSocketConnection::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 25 · prototype

```
bool UE::PixelStreamingServers::FWebSocketConnection::Send(FString Message) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465695)

<a id="sym-465721"></a>

## UE::PixelStreamingServers::FWebSocketConnection::SetCallbacks

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 26 · prototype

```
void UE::PixelStreamingServers::FWebSocketConnection::SetCallbacks()
```

[Разбор связанной реализации](symbols-0466.md#sym-465696)

<a id="sym-465722"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::FWebSocketServerWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 42 · prototype

```
UE::PixelStreamingServers::FWebSocketServerWrapper::FWebSocketServerWrapper()
```

[Разбор связанной реализации](symbols-0466.md#sym-465697)

<a id="sym-465723"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::~FWebSocketServerWrapper

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 43 · prototype

```
UE::PixelStreamingServers::FWebSocketServerWrapper::~FWebSocketServerWrapper()
```

[Разбор связанной реализации](symbols-0466.md#sym-465698)

<a id="sym-465724"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::EnableWebServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 44 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::EnableWebServer(TArray<FWebSocketHttpMount> InDirectoriesToServe)
```

[Разбор связанной реализации](symbols-0466.md#sym-465699)

<a id="sym-465725"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Launch

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 45 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Launch(uint16 Port)
```

[Разбор связанной реализации](symbols-0466.md#sym-465700)

<a id="sym-465726"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 46 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::Stop()
```

[Разбор связанной реализации](symbols-0466.md#sym-465708)

<a id="sym-465727"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::IsLaunched

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 47 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::IsLaunched() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465701)

<a id="sym-465728"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::HasConnections

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 48 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::HasConnections() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465702)

<a id="sym-465729"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Close

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 49 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Close(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465709)

<a id="sym-465730"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 55 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Send(uint16 ConnectionId,FString Message) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465710)

Комментарий исходника

```
Send message to a particular websocket connection.
Note: This message is sent as binary using the websocket protocol because of the WS implementation that is used.
@return True if the message able to be sent.
```

<a id="sym-465731"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Send

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 56 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::Send(const FString & ConnectionName,FString Message) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465711)

<a id="sym-465732"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetFirstConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 57 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::GetFirstConnection(uint16 & OutConnectionId) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465703)

<a id="sym-465733"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnections

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 58 · function

```
TMap<uint16,TUniquePtr<FWebSocketConnection>> & UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnections()
```

Границы Ctags · строки 58–58

```
58 Возвращает Connections
```

<a id="sym-465734"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::NameConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 60 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::NameConnection(uint16 ConnectionId,const FString & Name)
```

[Разбор связанной реализации](symbols-0466.md#sym-465704)

<a id="sym-465735"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::RemoveName

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 61 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::RemoveName(const FString & Name)
```

[Разбор связанной реализации](symbols-0466.md#sym-465705)

<a id="sym-465736"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetNamedConnection

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 62 · prototype

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::GetNamedConnection(const FString & Name,uint16 & OutConnectionId) const
```

[Разбор связанной реализации](symbols-0466.md#sym-465706)

<a id="sym-465737"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnectionNames

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 63 · prototype

```
TArray<FString> UE::PixelStreamingServers::FWebSocketServerWrapper::GetConnectionNames() const
```

[Разбор связанной реализации](symbols-0466.md#sym-465707)

<a id="sym-465738"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::IsTickableWhenPaused

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 66 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-465739"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::IsTickableInEditor

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 67 · function

```
bool UE::PixelStreamingServers::FWebSocketServerWrapper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-465740"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetTickableTickType

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 68 · function

```
ETickableTickType UE::PixelStreamingServers::FWebSocketServerWrapper::GetTickableTickType() const
```

AST · строки 68–68

```
68 Возвращает ETickableTickType::Always
```

<a id="sym-465741"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Tick

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 69 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0466.md#sym-465715)

<a id="sym-465742"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::GetStatId

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 70 · function

```
TStatId UE::PixelStreamingServers::FWebSocketServerWrapper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FWebSocketServerWrapper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FWebSocketServerWrapper, STATGROUP_Tickables)
```

<a id="sym-465743"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::Count

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 73 · function

```
int32 UE::PixelStreamingServers::FWebSocketServerWrapper::Count() const
```

Возвращает результат Connections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Connections.Num()
```

<a id="sym-465744"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 76 · prototype

```
UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewWebSocketConnection,uint16)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewWebSocketConnection,uint16). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-465745"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 79 · prototype

```
UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClosedWebSocketConnection,uint16)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClosedWebSocketConnection,uint16). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-465746"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 82 · prototype

```
UE::PixelStreamingServers::FWebSocketServerWrapper::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMessageWebSocketConnection,uint16,TArrayView<uint8>)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageWebSocketConnection,uint16,TArrayView<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-465747"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionOpened

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 86 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionOpened(INetworkingWebSocket * Socket)
```

[Разбор связанной реализации](symbols-0466.md#sym-465712)

<a id="sym-465748"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnPacketReceived

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 87 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnPacketReceived(void * Data,int32 Size,uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465713)

<a id="sym-465749"></a>

## UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionClosed

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Private/WebSocketServerWrapper.h, строка 88 · prototype

```
void UE::PixelStreamingServers::FWebSocketServerWrapper::OnConnectionClosed(uint16 ConnectionId)
```

[Разбор связанной реализации](symbols-0466.md#sym-465714)

<a id="sym-465750"></a>

## UE::PixelStreamingServers::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 65 · prototype

```
UE::PixelStreamingServers::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReady,const FEndpoints &)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReady,const FEndpoints &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-465751"></a>

## UE::PixelStreamingServers::IServer::~IServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 74 · prototype

```
UE::PixelStreamingServers::IServer::~IServer()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465752"></a>

## UE::PixelStreamingServers::IServer::Stop

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 77 · prototype

```
void UE::PixelStreamingServers::IServer::Stop()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465753"></a>

## UE::PixelStreamingServers::IServer::GetPathOnDisk

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 82 · prototype

```
FString UE::PixelStreamingServers::IServer::GetPathOnDisk()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465754"></a>

## UE::PixelStreamingServers::IServer::HasLaunched

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 87 · prototype

```
bool UE::PixelStreamingServers::IServer::HasLaunched()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465755"></a>

## UE::PixelStreamingServers::IServer::Launch

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 94 · prototype

```
bool UE::PixelStreamingServers::IServer::Launch(FLaunchArgs & InLaunchArgs)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465756"></a>

## UE::PixelStreamingServers::IServer::IsReady

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 99 · prototype

```
bool UE::PixelStreamingServers::IServer::IsReady()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465757"></a>

## UE::PixelStreamingServers::IServer::IsTimedOut

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 104 · prototype

```
bool UE::PixelStreamingServers::IServer::IsTimedOut()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465758"></a>

## UE::PixelStreamingServers::IServer::GetNumStreamers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 110 · prototype

```
void UE::PixelStreamingServers::IServer::GetNumStreamers(TFunction<void (uint16)> OnNumStreamersReceived)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465759"></a>

## UE::PixelStreamingServers::IServer::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 116 · prototype

```
UE::PixelStreamingServers::IServer::DECLARE_MULTICAST_DELEGATE(FOnFailedToReady)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFailedToReady). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-465760"></a>

## UE::PixelStreamingServers::MakeCirrusServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 129 · prototype

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeCirrusServer()
```

[Разбор связанной реализации](symbols-0466.md#sym-465541)

Комментарий исходника

```
Creates a NodeJS Cirrus signalling server by launching it as a child process.
Note: Calling this method does not launch the server. You should call Launch() yourself
once you have bound to appropriate delegates such as OnReady.
@return	The Cirrus signalling server wrapped in a server object for simple management.
```

<a id="sym-465761"></a>

## UE::PixelStreamingServers::MakeSignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 137 · prototype

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeSignallingServer()
```

[Разбор связанной реализации](symbols-0466.md#sym-465542)

Комментарий исходника

```
Creates a native C++ signalling server (similar to cirrus.js) with no dependencies launched inside the Unreal Engine process.
Note: Calling this method does not launch the server. You should call Launch() yourself
once you have bound to appropriate delegates such as OnReady.
@return	The embedded signalling server.
```

<a id="sym-465762"></a>

## UE::PixelStreamingServers::MakeLegacySignallingServer

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 145 · prototype

```
TSharedPtr<IServer> UE::PixelStreamingServers::MakeLegacySignallingServer()
```

[Разбор связанной реализации](symbols-0466.md#sym-465544)

Комментарий исходника

```
Creates a native C++ signalling server (matching signalling functionality of cirrus.js from legacy versions, pre UE5) with no dependencies launched inside the Unreal Engine process.
Note: Calling this method does not launch the server. You should call Launch() yourself
once you have bound to appropriate delegates such as OnReady.
@return	The embedded signalling server.
```

<a id="sym-465763"></a>

## UE::PixelStreamingServers::DownloadPixelStreamingServers

Plugins/Media/PixelStreaming/Source/PixelStreamingServers/Public/PixelStreamingServers.h, строка 152 · prototype

```
TSharedPtr<FMonitoredProcess> UE::PixelStreamingServers::DownloadPixelStreamingServers(bool bSkipIfPresent)
```

[Разбор связанной реализации](symbols-0466.md#sym-465543)

Комментарий исходника

```
Download the Pixel Streaming servers using the `get_ps_servers` scripts.
@param bSkipIfPresent Servers will not be downloaded if they are already present.
@return The child process that is used to download the servers.
```

<a id="sym-465764"></a>

## UE::PixelStreaming2::FMixAudioTask::FMixAudioTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 22 · prototype

```
UE_API UE::PixelStreaming2::FMixAudioTask::FMixAudioTask(TSharedPtr<FAudioCapturer> Capturer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466004)

<a id="sym-465765"></a>

## UE::PixelStreaming2::FMixAudioTask::~FMixAudioTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 24 · prototype

```
UE::PixelStreaming2::FMixAudioTask::~FMixAudioTask()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465766"></a>

## UE::PixelStreaming2::FMixAudioTask::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 27 · prototype

```
UE_API void UE::PixelStreaming2::FMixAudioTask::Tick(float DeltaMs)
```

[Разбор связанной реализации](symbols-0467.md#sym-466005)

Комментарий исходника

```
Begin FPixelStreamingTickableTask
```

<a id="sym-465767"></a>

## UE::PixelStreaming2::FMixAudioTask::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 28 · prototype

```
UE_API const FString & UE::PixelStreaming2::FMixAudioTask::GetName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466006)

<a id="sym-465768"></a>

## UE::PixelStreaming2::FAudioCapturer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 39 · prototype

```
TSharedPtr<T> UE::PixelStreaming2::FAudioCapturer::Create(const int32 InSampleRate=48000,const int32 InNumChannels=2,const float InSampleSizeInSeconds=0.5f)
```

[Разбор связанной реализации](symbols-0466.md#sym-465785)

<a id="sym-465769"></a>

## UE::PixelStreaming2::FAudioCapturer::~FAudioCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 41 · prototype

```
UE::PixelStreaming2::FAudioCapturer::~FAudioCapturer()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465770"></a>

## UE::PixelStreaming2::FAudioCapturer::CreateAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 44 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::CreateAudioProducer(Audio::FDeviceId AudioDeviceId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466010)

Комментарий исходника

```
AudioProducer lifecycle methods triggered by engine delegates
```

<a id="sym-465771"></a>

## UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 45 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer(Audio::FDeviceId AudioDeviceId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466011)

<a id="sym-465772"></a>

## UE::PixelStreaming2::FAudioCapturer::AddAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 48 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::AddAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466012)

Комментарий исходника

```
Methods for managing custom audio producers that will have their audio mixed in with engine audio
```

<a id="sym-465773"></a>

## UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 49 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466013)

<a id="sym-465774"></a>

## UE::PixelStreaming2::FAudioCapturer::PushAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 52 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::PushAudio(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

[Разбор связанной реализации](symbols-0467.md#sym-466014)

Комментарий исходника

```
Called when mixed audio has been produced (and optionally dumped) and is ready to be sent for encoding
```

<a id="sym-465775"></a>

## UE::PixelStreaming2::FAudioCapturer::DECLARE_TS_MULTICAST_DELEGATE_FourParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 57 · prototype

```
UE::PixelStreaming2::FAudioCapturer::DECLARE_TS_MULTICAST_DELEGATE_FourParams(FOnAudioBuffer,const int16_t *,int32,int32,const int32)
```

[Одноимённые определения макроса](macros.md#macro-376)

Комментарий исходника

```
This is broadcast each time audio is captured. Tracks should bind to this and push the audio into the track
```

<a id="sym-465776"></a>

## UE::PixelStreaming2::FAudioCapturer::ProcessAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 61 · prototype

```
void UE::PixelStreaming2::FAudioCapturer::ProcessAudio()
```

[Разбор связанной реализации](symbols-0467.md#sym-466021)

<a id="sym-465777"></a>

## UE::PixelStreaming2::FAudioCapturer::FAudioCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 65 · prototype

```
UE_API UE::PixelStreaming2::FAudioCapturer::FAudioCapturer(const int32 SampleRate=48000,const int32 NumChannels=2,const float SampleSizeInSeconds=0.5f)
```

[Разбор связанной реализации](symbols-0467.md#sym-466009)

<a id="sym-465778"></a>

## UE::PixelStreaming2::FAudioCapturer::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 69 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::Initialize()
```

[Разбор связанной реализации](symbols-0467.md#sym-466007)

Комментарий исходника

```
Required to be called by derived classes if the class is not constructed with FAudioCapturer::Create.
It initializes members that require TSharedPtr to FAudioCapturer
```

<a id="sym-465779"></a>

## UE::PixelStreaming2::FAudioCapturer::OnDebugDumpAudioChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 71 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::OnDebugDumpAudioChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466015)

<a id="sym-465780"></a>

## UE::PixelStreaming2::FAudioCapturer::OnEnginePreExit

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 72 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0467.md#sym-466016)

<a id="sym-465781"></a>

## UE::PixelStreaming2::FAudioCapturer::WriteDebugAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 73 · prototype

```
UE_API void UE::PixelStreaming2::FAudioCapturer::WriteDebugAudio()
```

[Разбор связанной реализации](symbols-0467.md#sym-466017)

<a id="sym-465782"></a>

## UE::PixelStreaming2::FAudioCapturer::GetSampleRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 76 · prototype

```
UE_API int32 UE::PixelStreaming2::FAudioCapturer::GetSampleRate() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466018)

<a id="sym-465783"></a>

## UE::PixelStreaming2::FAudioCapturer::GetNumChannels

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 77 · prototype

```
UE_API int32 UE::PixelStreaming2::FAudioCapturer::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466019)

<a id="sym-465784"></a>

## UE::PixelStreaming2::FAudioCapturer::GetMaxBufferSize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 78 · prototype

```
UE_API int32 UE::PixelStreaming2::FAudioCapturer::GetMaxBufferSize() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466020)

<a id="sym-465785"></a>

## UE::PixelStreaming2::FAudioCapturer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 97 · function

```
TSharedPtr<T> UE::PixelStreaming2::FAudioCapturer::Create(const int32 InSampleRate,const int32 InNumChannels,const float InSampleSizeInSeconds)
```

AST · строки 97–120

```
99 Операция — static_assert(std::is_base_of_v<FAudioCapturer, T>);
100 Объявляет — TSharedPtr<T> AudioCapturer(new T(InSampleRate, InNumChannels, InSampleSizeInSeconds));
101 Вызывает AudioCapturer->Initialize()
103 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddSP(AudioCapturer.ToSharedRef(), &T::CreateAudioProducer)
104 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddSP(AudioCapturer.ToSharedRef(), &T::RemoveAudioProducer)
106 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
108   Вызывает Delegates->OnDebugDumpAudioChanged.AddSP(AudioCapturer.ToSharedRef(), &T::OnDebugDumpAudioChanged)
110   Объявляет — TWeakPtr<T> WeakAudioMixingCapturer = AudioCapturer;
111   Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([WeakAudioMixingCapturer]() { if (TSharedPtr<T> AudioCapturer = WeakAudioMixingCapturer.Pin()) { AudioCapturer->OnEnginePreExit(); } })
119 Возвращает AudioCapturer
```

<a id="sym-465786"></a>

## UE::PixelStreaming2::FAudioCapturer::Create::__anon351ef6790102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioCapturer.h, строка 111 · function

```
UE::PixelStreaming2::FAudioCapturer::Create::__anon351ef6790102()
```

Лямбда AST · строки 111–116

```
111 Захват лямбды — [WeakAudioMixingCapturer]
112 Если (TSharedPtr<T> AudioCapturer = WeakAudioMixingCapturer.Pin())
114   Вызывает AudioCapturer->OnEnginePreExit()
```

<a id="sym-465787"></a>

## UE::PixelStreaming2::FAudioProducer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 24 · prototype

```
UE_API TSharedPtr<FAudioProducer> UE::PixelStreaming2::FAudioProducer::Create(Audio::FDeviceId AudioDeviceId,int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

[Разбор связанной реализации](symbols-0467.md#sym-466022)

<a id="sym-465788"></a>

## UE::PixelStreaming2::FAudioProducer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 25 · prototype

```
UE_API TSharedPtr<FAudioProducer> UE::PixelStreaming2::FAudioProducer::Create(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer,int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

[Разбор связанной реализации](symbols-0467.md#sym-466023)

<a id="sym-465789"></a>

## UE::PixelStreaming2::FAudioProducer::~FAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 26 · prototype

```
UE::PixelStreaming2::FAudioProducer::~FAudioProducer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465790"></a>

## UE::PixelStreaming2::FAudioProducer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FAudioProducer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0467.md#sym-466025)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-465791"></a>

## UE::PixelStreaming2::FAudioProducer::OnPushedAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 32 · prototype

```
UE_API void UE::PixelStreaming2::FAudioProducer::OnPushedAudio(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

[Разбор связанной реализации](symbols-0467.md#sym-466026)

Комментарий исходника

```
Listener for audio pushed from custom IPixelStreaming2AudioProducer implementations
```

<a id="sym-465792"></a>

## UE::PixelStreaming2::FAudioProducer::FAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 35 · prototype

```
UE_API UE::PixelStreaming2::FAudioProducer::FAudioProducer(int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

[Разбор связанной реализации](symbols-0467.md#sym-466024)

<a id="sym-465793"></a>

## UE::PixelStreaming2::FAudioProducer::OnRawAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioProducer.h, строка 43 · prototype

```
void UE::PixelStreaming2::FAudioProducer::OnRawAudio(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

[Разбор связанной реализации](symbols-0467.md#sym-466027)

<a id="sym-465794"></a>

## UE::PixelStreaming2::FAudioSink::~FAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 15 · prototype

```
UE_API UE::PixelStreaming2::FAudioSink::~FAudioSink()
```

[Разбор связанной реализации](symbols-0467.md#sym-466028)

Комментарий исходника

```
Note: destructor will call destroy on any attached audio consumers
```

<a id="sym-465795"></a>

## UE::PixelStreaming2::FAudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 17 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSink::AddAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466029)

<a id="sym-465796"></a>

## UE::PixelStreaming2::FAudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 18 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSink::RemoveAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466030)

<a id="sym-465797"></a>

## UE::PixelStreaming2::FAudioSink::HasAudioConsumers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 20 · prototype

```
UE_API bool UE::PixelStreaming2::FAudioSink::HasAudioConsumers()
```

[Разбор связанной реализации](symbols-0467.md#sym-466031)

<a id="sym-465798"></a>

## UE::PixelStreaming2::FAudioSink::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 22 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSink::SetMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0467.md#sym-466033)

<a id="sym-465799"></a>

## UE::PixelStreaming2::FAudioSink::OnAudioData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSink.h, строка 24 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSink::OnAudioData(int16_t * AudioData,uint32 NumFrames,uint32 NumChannels,uint32 SampleRate)
```

[Разбор связанной реализации](symbols-0467.md#sym-466032)

<a id="sym-465800"></a>

## UE::PixelStreaming2::FAudioSource::~FAudioSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSource.h, строка 14 · prototype

```
UE::PixelStreaming2::FAudioSource::~FAudioSource()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465801"></a>

## UE::PixelStreaming2::FAudioSource::OnAudioBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSource.h, строка 16 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSource::OnAudioBuffer(const int16_t * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate)
```

[Разбор связанной реализации](symbols-0467.md#sym-466034)

<a id="sym-465802"></a>

## UE::PixelStreaming2::FAudioSource::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/AudioSource.h, строка 18 · prototype

```
UE_API void UE::PixelStreaming2::FAudioSource::SetMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0467.md#sym-466035)

<a id="sym-465803"></a>

## UPixelStreaming2Input::UPixelStreaming2Input

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 20 · prototype

```
UPixelStreaming2Input::UPixelStreaming2Input(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466105)

<a id="sym-465804"></a>

## UPixelStreaming2Input::BeginPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 21 · prototype

```
void UPixelStreaming2Input::BeginPlay()
```

[Разбор связанной реализации](symbols-0467.md#sym-466106)

<a id="sym-465805"></a>

## UPixelStreaming2Input::EndPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 22 · prototype

```
void UPixelStreaming2Input::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0467.md#sym-466107)

<a id="sym-465806"></a>

## UPixelStreaming2Input::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 25 · prototype

```
UPixelStreaming2Input::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnInput,const FString &,Descriptor)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInput,const FString &,Descriptor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-465807"></a>

## UPixelStreaming2Input::SendPixelStreaming2Response

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 34 · prototype

```
void UPixelStreaming2Input::SendPixelStreaming2Response(const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0467.md#sym-466108)

Комментарий исходника

```
Send a response back to the source of the UI interactions.
@param Descriptor - A generic descriptor string.
```

<a id="sym-465808"></a>

## UPixelStreaming2Input::GetJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 48 · prototype

```
void UPixelStreaming2Input::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

[Разбор связанной реализации](symbols-0467.md#sym-466110)

Комментарий исходника

```
Helper function to extract a string field from a JSON descriptor of a
UI interaction given its field name.
The field name may be hierarchical, delimited by a period. For example,
to access the Width value of a Resolution command above you should use
"Resolution.Width" to get the width value.
@param Descriptor - The UI interaction JSON descriptor.
@param FieldName - The name of the field to look for in the JSON.
@param StringValue - The string value associated with the field name.
@param Success - True if the field exists in the JSON data.
```

<a id="sym-465809"></a>

## UPixelStreaming2Input::AddJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2InputComponent.h, строка 60 · prototype

```
void UPixelStreaming2Input::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

[Разбор связанной реализации](symbols-0467.md#sym-466111)

Комментарий исходника

```
Helper function to add a string field to a JSON descriptor. This produces
a new descriptor which may then be chained to add further string fields.
@param Descriptor - The initial JSON descriptor which may be blank initially.
@param FieldName - The name of the field to add to the JSON.
@param StringValue - The string value associated with the field name.
@param NewDescriptor - The JSON descriptor with the string field added.
@param Success - True if the string field could be added successfully.
```

<a id="sym-465810"></a>

## UPixelStreaming2MediaTexture::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 27 · prototype

```
UE_API void UPixelStreaming2MediaTexture::ConsumeFrame(FTextureRHIRef Frame)
```

[Разбор связанной реализации](symbols-0467.md#sym-466123)

Комментарий исходника

```
IPixelStreamingVideoConsumer implementation
```

<a id="sym-465811"></a>

## UPixelStreaming2MediaTexture::GetResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 29 · prototype

```
UE_API const FTextureResource * UPixelStreaming2MediaTexture::GetResource() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466125)

<a id="sym-465812"></a>

## UPixelStreaming2MediaTexture::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 33 · prototype

```
UE_API void UPixelStreaming2MediaTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0467.md#sym-466120)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-465813"></a>

## UPixelStreaming2MediaTexture::GetResourceSizeEx

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 34 · prototype

```
UE_API void UPixelStreaming2MediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0467.md#sym-466121)

<a id="sym-465814"></a>

## UPixelStreaming2MediaTexture::CreateResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 37 · prototype

```
UE_API FTextureResource * UPixelStreaming2MediaTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0467.md#sym-466122)

Комментарий исходника

```
UTexture implementation
```

<a id="sym-465815"></a>

## UPixelStreaming2MediaTexture::InitializeResources

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 40 · prototype

```
UE_API void UPixelStreaming2MediaTexture::InitializeResources()
```

[Разбор связанной реализации](symbols-0467.md#sym-466126)

<a id="sym-465816"></a>

## UPixelStreaming2MediaTexture::UpdateTextureReference

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2MediaTexture.h, строка 43 · prototype

```
UE_API void UPixelStreaming2MediaTexture::UpdateTextureReference(FRHICommandList & RHICmdList,FTextureRHIRef Reference)
```

[Разбор связанной реализации](symbols-0467.md#sym-466128)

Комментарий исходника

```
updates the internal texture resource after each frame.
```

<a id="sym-465817"></a>

## UPixelStreaming2VideoProducerBase::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2VideoProducer.h, строка 21 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerBase::GetVideoProducer()
```

AST · строки 21–21

```
21 Возвращает VideoProducer
```

<a id="sym-465818"></a>

## UPixelStreaming2VideoProducerBackBuffer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2VideoProducer.h, строка 36 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerBackBuffer::GetVideoProducer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466187)

<a id="sym-465819"></a>

## UPixelStreaming2VideoProducerMediaCapture::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2VideoProducer.h, строка 48 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerMediaCapture::GetVideoProducer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466189)

<a id="sym-465820"></a>

## UPixelStreaming2VideoProducerRenderTarget::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/Blueprints/PixelStreaming2VideoProducer.h, строка 63 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerRenderTarget::GetVideoProducer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466191)

<a id="sym-465821"></a>

## UPixelStreaming2MediaIOCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 24 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

Комментарий исходника

```
GPU copy methods
```

<a id="sym-465822"></a>

## UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 33 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

[Разбор связанной реализации](symbols-0467.md#sym-466197)

Комментарий исходника

```
Custom conversion operation for Mac
```

<a id="sym-465823"></a>

## UPixelStreaming2MediaIOCapture::InitializeCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 43 · prototype

```
UE_API bool UPixelStreaming2MediaIOCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0467.md#sym-466199)

<a id="sym-465824"></a>

## UPixelStreaming2MediaIOCapture::PostInitializeCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 44 · prototype

```
UE_API bool UPixelStreaming2MediaIOCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0467.md#sym-466204)

<a id="sym-465825"></a>

## UPixelStreaming2MediaIOCapture::ShouldCaptureRHIResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 45 · function

```
bool UPixelStreaming2MediaIOCapture::ShouldCaptureRHIResource() const
```

AST · строки 45–45

```
45 Возвращает bDoGPUCopy
```

<a id="sym-465826"></a>

## UPixelStreaming2MediaIOCapture::StopCaptureImpl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 46 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0467.md#sym-466200)

<a id="sym-465827"></a>

## UPixelStreaming2MediaIOCapture::GetOutputTextureFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 48 · prototype

```
UE_API ETextureCreateFlags UPixelStreaming2MediaIOCapture::GetOutputTextureFlags() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466201)

Комментарий исходника

```
We override the texture flags because on Mac we want the texture to have the CPU_Readback flag
```

<a id="sym-465828"></a>

## UPixelStreaming2MediaIOCapture::WaitForGPU

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 49 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466202)

<a id="sym-465829"></a>

## UPixelStreaming2MediaIOCapture::GetCaptureFrameUserData_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 50 · prototype

```
UE_API TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UPixelStreaming2MediaIOCapture::GetCaptureFrameUserData_GameThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466203)

<a id="sym-465830"></a>

## UPixelStreaming2MediaIOCapture::GetViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 53 · function

```
TSharedPtr<FSceneViewport> UPixelStreaming2MediaIOCapture::GetViewport() const
```

Возвращает результат SceneViewport.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает SceneViewport.Pin()
```

<a id="sym-465831"></a>

## UPixelStreaming2MediaIOCapture::ViewportResized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 54 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::ViewportResized(FViewport * Viewport,uint32 ResizeCode)
```

[Разбор связанной реализации](symbols-0467.md#sym-466205)

<a id="sym-465832"></a>

## UPixelStreaming2MediaIOCapture::WasViewportResized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 55 · function

```
bool UPixelStreaming2MediaIOCapture::WasViewportResized() const
```

AST · строки 55–55

```
55 Возвращает bViewportResized
```

<a id="sym-465833"></a>

## UPixelStreaming2MediaIOCapture::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 56 · function

```
void UPixelStreaming2MediaIOCapture::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> InVideoProducer)
```

Выполняет присваивание VideoProducer из InVideoProducer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в VideoProducer значение InVideoProducer
```

<a id="sym-465834"></a>

## UPixelStreaming2MediaIOCapture::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 57 · function

```
TWeakPtr<IPixelStreaming2VideoProducer> UPixelStreaming2MediaIOCapture::GetVideoProducer()
```

AST · строки 57–57

```
57 Возвращает VideoProducer
```

<a id="sym-465835"></a>

## UPixelStreaming2MediaIOCapture::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 59 · prototype

```
UPixelStreaming2MediaIOCapture::DECLARE_MULTICAST_DELEGATE(FOnCaptureViewportInitialized)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureViewportInitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-465836"></a>

## UPixelStreaming2MediaIOCapture::HandleCapturedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 63 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::HandleCapturedFrame(FTextureRHIRef InTexture,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData)
```

[Разбор связанной реализации](symbols-0467.md#sym-466206)

<a id="sym-465837"></a>

## UPixelStreaming2MediaIOCapture::UpdateCaptureResolution

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/PixelStreaming2MediaIOCapture.h, строка 64 · prototype

```
UE_API void UPixelStreaming2MediaIOCapture::UpdateCaptureResolution(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0467.md#sym-466207)

<a id="sym-465838"></a>

## UE::PixelStreaming2::FSoundGenerator::FSoundGenerator

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 19 · prototype

```
UE_API UE::PixelStreaming2::FSoundGenerator::FSoundGenerator()
```

[Разбор связанной реализации](symbols-0467.md#sym-466281)

<a id="sym-465839"></a>

## UE::PixelStreaming2::FSoundGenerator::~FSoundGenerator

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 20 · prototype

```
UE::PixelStreaming2::FSoundGenerator::~FSoundGenerator()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465840"></a>

## UE::PixelStreaming2::FSoundGenerator::OnGenerateAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 23 · prototype

```
UE_API int32 UE::PixelStreaming2::FSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0467.md#sym-466290)

Комментарий исходника

```
Called when a new buffer is required.
```

<a id="sym-465841"></a>

## UE::PixelStreaming2::FSoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 26 · prototype

```
UE_API int32 UE::PixelStreaming2::FSoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466283)

Комментарий исходника

```
Returns the number of samples to render per callback
```

<a id="sym-465842"></a>

## UE::PixelStreaming2::FSoundGenerator::OnBeginGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FSoundGenerator::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-0467.md#sym-466284)

Комментарий исходника

```
Optional. Called on audio generator thread right when the generator begins generating.
```

<a id="sym-465843"></a>

## UE::PixelStreaming2::FSoundGenerator::OnEndGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 32 · prototype

```
UE_API void UE::PixelStreaming2::FSoundGenerator::OnEndGenerate()
```

[Разбор связанной реализации](symbols-0467.md#sym-466285)

Комментарий исходника

```
Optional. Called on audio generator thread right when the generator ends generating.
```

<a id="sym-465844"></a>

## UE::PixelStreaming2::FSoundGenerator::IsFinished

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 35 · prototype

```
UE_API bool UE::PixelStreaming2::FSoundGenerator::IsFinished() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466286)

Комментарий исходника

```
Optional. Can be overridden to end the sound when generating is finished.
```

<a id="sym-465845"></a>

## UE::PixelStreaming2::FSoundGenerator::AddAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 37 · prototype

```
UE_API void UE::PixelStreaming2::FSoundGenerator::AddAudio(const int16 * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

[Разбор связанной реализации](symbols-0467.md#sym-466289)

<a id="sym-465846"></a>

## UE::PixelStreaming2::FSoundGenerator::IsInitialized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 39 · prototype

```
UE_API bool UE::PixelStreaming2::FSoundGenerator::IsInitialized()
```

[Разбор связанной реализации](symbols-0467.md#sym-466287)

<a id="sym-465847"></a>

## UE::PixelStreaming2::FSoundGenerator::EmptyBuffers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 40 · prototype

```
UE_API void UE::PixelStreaming2::FSoundGenerator::EmptyBuffers()
```

[Разбор связанной реализации](symbols-0467.md#sym-466288)

<a id="sym-465848"></a>

## UE::PixelStreaming2::FSoundGenerator::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/SoundGenerator.h, строка 41 · prototype

```
UE_API void UE::PixelStreaming2::FSoundGenerator::Initialize(const FSoundGeneratorInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0467.md#sym-466282)

<a id="sym-465849"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::FStreamerReconnectTimer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 22 · prototype

```
UE::PixelStreaming2::FStreamerReconnectTimer::FStreamerReconnectTimer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465850"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::~FStreamerReconnectTimer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 23 · prototype

```
UE::PixelStreaming2::FStreamerReconnectTimer::~FStreamerReconnectTimer()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465851"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Start

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 24 · prototype

```
UE_API void UE::PixelStreaming2::FStreamerReconnectTimer::Start(TWeakPtr<IPixelStreaming2Streamer> InWeakStreamer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466291)

<a id="sym-465852"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 25 · prototype

```
UE_API void UE::PixelStreaming2::FStreamerReconnectTimer::Stop()
```

[Разбор связанной реализации](symbols-0467.md#sym-466292)

<a id="sym-465853"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 26 · prototype

```
UE_API void UE::PixelStreaming2::FStreamerReconnectTimer::Reset()
```

[Разбор связанной реализации](symbols-0467.md#sym-466293)

<a id="sym-465854"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FStreamerReconnectTimer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0467.md#sym-466294)

Комментарий исходника

```
Begin FTickableGameObject
```

<a id="sym-465855"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::IsTickableInEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 30 · function

```
bool UE::PixelStreaming2::FStreamerReconnectTimer::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-465856"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::IsTickableWhenPaused

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 31 · function

```
bool UE::PixelStreaming2::FStreamerReconnectTimer::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-465857"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::GetStatId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 32 · function

```
TStatId UE::PixelStreaming2::FStreamerReconnectTimer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PixelStreaming2StreamerReconnectTimer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PixelStreaming2StreamerReconnectTimer, STATGROUP_Tickables)
```

<a id="sym-465858"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::DECLARE_EVENT

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/StreamerReconnectTimer.h, строка 35 · prototype

```
UE::PixelStreaming2::FStreamerReconnectTimer::DECLARE_EVENT(FStreamerReconnectTimer,FOnExceededMaxReconnectAttempts)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (FStreamerReconnectTimer,FOnExceededMaxReconnectAttempts). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-465859"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 34 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465860"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 35 · prototype

```
UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap(TThreadSafeMap &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465861"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 36 · prototype

```
UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap(const TThreadSafeMap &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465862"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator =

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 37 · prototype

```
TThreadSafeMap & UE::PixelStreaming2::TThreadSafeMap::operator =(TThreadSafeMap &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-465863"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator =

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 38 · prototype

```
TThreadSafeMap & UE::PixelStreaming2::TThreadSafeMap::operator =(const TThreadSafeMap &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-465864"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 42 · function

```
UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap(TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

AST · строки 42–45

```
43 Инициализирует — : Super(MoveTemp(Other))
44 Пустое тело функции.
```

<a id="sym-465865"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 49 · function

```
UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap(const TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

AST · строки 49–52

```
50 Инициализирует — : Super(Other)
51 Пустое тело функции.
```

<a id="sym-465866"></a>

## UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 55 · function

```
UE::PixelStreaming2::TThreadSafeMap::TThreadSafeMap(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

AST · строки 55–64

```
57 Объявляет — FScopeLock Lock(&Mutex);
59 Вызывает this->Reserve((int32)InitList.size())
60 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
62   Вызывает this->Add(Element.Key, Element.Value)
```

<a id="sym-465867"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator =

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 68 · function

```
TThreadSafeMap & UE::PixelStreaming2::TThreadSafeMap::operator =(TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

Границы Ctags · строки 68–80

```
71 Объявляет — TSet<TPair<KeyType, ValueType>, KeyFuncs, SetAllocator> MovedPairs;
73 Объявляет — FScopeLock Lock(&Mutex);
74 Записывает в MovedPairs значение MoveTemp(Super::Pairs)
76 Операция — (Super&)* this = MoveTemp(Other)
78 Вызывает MovedPairs.Empty()
79 Возвращает *this
```

<a id="sym-465868"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator =

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 84 · function

```
TThreadSafeMap & UE::PixelStreaming2::TThreadSafeMap::operator =(const TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

Границы Ctags · строки 84–96

```
87 Объявляет — TSet<TPair<KeyType, ValueType>, KeyFuncs, SetAllocator> MovedPairs;
89 Объявляет — FScopeLock Lock(&Mutex);
90 Записывает в MovedPairs значение MoveTemp(Super::Pairs)
92 Операция — (Super&)* this = Other
94 Вызывает MovedPairs.Empty()
95 Возвращает *this
```

<a id="sym-465869"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator =

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 99 · function

```
TThreadSafeMap & UE::PixelStreaming2::TThreadSafeMap::operator =(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

Границы Ctags · строки 99–109

```
101 Объявляет — FScopeLock Lock(&Mutex);
103 Вызывает this->Empty((int32)InitList.size())
104 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
106   Вызывает this->Add(Element.Key, Element.Value)
108 Возвращает *this
```

<a id="sym-465870"></a>

## UE::PixelStreaming2::TThreadSafeMap::RemoveAndCopyValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 119 · function

```
bool UE::PixelStreaming2::TThreadSafeMap::RemoveAndCopyValue(KeyInitType Key,ValueType & OutRemovedValue)
```

AST · строки 119–132

```
121 Объявляет — FScopeLock Lock(&Mutex);
123 Объявляет — const FSetElementId PairId = Super::Pairs.FindId(Key);
124 Если (!PairId.IsValidId())
126   Возвращает false
129 Записывает в OutRemovedValue значение MoveTempIfPossible(Super::Pairs[PairId].Value)
130 Вызывает Super::Pairs.Remove(PairId)
131 Возвращает true
```

<a id="sym-465871"></a>

## UE::PixelStreaming2::TThreadSafeMap::RemoveAndCopyValueByHash

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 136 · function

```
bool UE::PixelStreaming2::TThreadSafeMap::RemoveAndCopyValueByHash(uint32 KeyHash,const ComparableKey & Key,ValueType & OutRemovedValue)
```

AST · строки 136–149

```
138 Объявляет — FScopeLock Lock(&Mutex);
140 Объявляет — const FSetElementId PairId = Super::Pairs.FindIdByHash(KeyHash, Key);
141 Если (!PairId.IsValidId())
143   Возвращает false
146 Записывает в OutRemovedValue значение MoveTempIfPossible(Super::Pairs[PairId].Value)
147 Вызывает Super::Pairs.Remove(PairId)
148 Возвращает true
```

<a id="sym-465872"></a>

## UE::PixelStreaming2::TThreadSafeMap::FindAndRemoveChecked

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 159 · function

```
ValueType UE::PixelStreaming2::TThreadSafeMap::FindAndRemoveChecked(KeyInitType Key)
```

AST · строки 159–168

```
161 Объявляет — FScopeLock Lock(&Mutex);
163 Объявляет — const FSetElementId PairId = Super::Pairs.FindId(Key);
164 Вызывает check(PairId.IsValidId())
165 Объявляет — ValueType Result = MoveTempIfPossible(Super::Pairs[PairId].Value);
166 Вызывает Super::Pairs.Remove(PairId)
167 Возвращает Result
```

<a id="sym-465873"></a>

## UE::PixelStreaming2::TThreadSafeMap::Append

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 177 · function

```
void UE::PixelStreaming2::TThreadSafeMap::Append(TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && OtherMap)
```

AST · строки 177–188

```
179 Объявляет — FScopeLock Lock(&Mutex);
181 Вызывает this->Reserve(this->Num() + OtherMap.Num())
182 Перебор — for (auto& Pair : OtherMap)
184   Вызывает this->Add(MoveTempIfPossible(Pair.Key), MoveTempIfPossible(Pair.Value))
187 Вызывает OtherMap.Reset()
```

<a id="sym-465874"></a>

## UE::PixelStreaming2::TThreadSafeMap::Append

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 197 · function

```
void UE::PixelStreaming2::TThreadSafeMap::Append(const TThreadSafeMap<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & OtherMap)
```

AST · строки 197–206

```
199 Объявляет — FScopeLock Lock(&Mutex);
201 Вызывает this->Reserve(this->Num() + OtherMap.Num())
202 Перебор — for (auto& Pair : OtherMap)
204   Вызывает this->Add(Pair.Key, Pair.Value)
```

<a id="sym-465875"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator []

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 208 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::operator [](KeyInitType Key)
```

Границы Ctags · строки 208–213

```
210 Объявляет — FScopeLock Lock(&Mutex);
212 Возвращает static_cast<Super*>(this)->FindChecked(Key)
```

<a id="sym-465876"></a>

## UE::PixelStreaming2::TThreadSafeMap::operator []

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 215 · function

```
const ValueType & UE::PixelStreaming2::TThreadSafeMap::operator [](KeyInitType Key) const
```

Границы Ctags · строки 215–220

```
217 Объявляет — FScopeLock Lock(&Mutex);
219 Возвращает static_cast<Super*>(this)->FindChecked(Key)
```

<a id="sym-465877"></a>

## UE::PixelStreaming2::TThreadSafeMap::Apply

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 224 · function

```
void UE::PixelStreaming2::TThreadSafeMap::Apply(T && Visitor)
```

AST · строки 224–231

```
226 Объявляет — FScopeLock Lock(&Mutex);
227 Цикл — for (typename Super::ElementSetType::TIterator It(Super::Pairs); It; ++It)
229   Вызывает Visitor(It->Key, It->Value)
```

<a id="sym-465878"></a>

## UE::PixelStreaming2::TThreadSafeMap::ApplyUntil

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 235 · function

```
void UE::PixelStreaming2::TThreadSafeMap::ApplyUntil(T && Visitor)
```

AST · строки 235–245

```
237 Объявляет — FScopeLock Lock(&Mutex);
238 Цикл — for (typename Super::ElementSetType::TIterator It(Super::Pairs); It; ++It)
240   Если (Visitor(It->Key, It->Value))
242     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-465879"></a>

## UE::PixelStreaming2::TThreadSafeMap::FindOrAdd

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 247 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::FindOrAdd(KeyInitType Key)
```

Границы Ctags · строки 247–252

```
249 Объявляет — FScopeLock Lock(&Mutex);
251 Возвращает static_cast<Super*>(this)->FindOrAdd(Key)
```

<a id="sym-465880"></a>

## UE::PixelStreaming2::TThreadSafeMap::Find

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 254 · function

```
ValueType * UE::PixelStreaming2::TThreadSafeMap::Find(KeyInitType Key)
```

AST · строки 254–259

```
256 Объявляет — FScopeLock Lock(&Mutex);
258 Возвращает static_cast<Super*>(this)->Find(Key)
```

<a id="sym-465881"></a>

## UE::PixelStreaming2::TThreadSafeMap::FindRef

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 261 · function

```
ValueType UE::PixelStreaming2::TThreadSafeMap::FindRef(KeyInitType Key)
```

AST · строки 261–266

```
263 Объявляет — FScopeLock Lock(&Mutex);
265 Возвращает static_cast<Super*>(this)->FindRef(Key)
```

<a id="sym-465882"></a>

## UE::PixelStreaming2::TThreadSafeMap::Remove

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 268 · function

```
int32 UE::PixelStreaming2::TThreadSafeMap::Remove(KeyInitType Key)
```

AST · строки 268–273

```
270 Объявляет — FScopeLock Lock(&Mutex);
272 Возвращает static_cast<Super*>(this)->Remove(Key)
```

<a id="sym-465883"></a>

## UE::PixelStreaming2::TThreadSafeMap::IsEmpty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 275 · function

```
bool UE::PixelStreaming2::TThreadSafeMap::IsEmpty()
```

AST · строки 275–280

```
277 Объявляет — FScopeLock Lock(&Mutex);
279 Возвращает static_cast<Super*>(this)->IsEmpty()
```

<a id="sym-465884"></a>

## UE::PixelStreaming2::TThreadSafeMap::Empty

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 282 · function

```
void UE::PixelStreaming2::TThreadSafeMap::Empty(int32 ExpectedNumElements=0)
```

AST · строки 282–291

```
285 Объявляет — TSet<TPair<KeyType, ValueType>, KeyFuncs, SetAllocator> MovedPairs;
287 Объявляет — FScopeLock Lock(&Mutex);
288 Записывает в MovedPairs значение MoveTemp(Super::Pairs)
290 Вызывает MovedPairs.Empty(ExpectedNumElements)
```

<a id="sym-465885"></a>

## UE::PixelStreaming2::TThreadSafeMap::GetKeys

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 294 · function

```
int32 UE::PixelStreaming2::TThreadSafeMap::GetKeys(TSet<KeyType,InSetKeyFuncs,InSetAllocator> & OutKeys)
```

AST · строки 294–299

```
296 Объявляет — FScopeLock Lock(&Mutex);
298 Возвращает static_cast<Super*>(this)->GetKeys(OutKeys)
```

<a id="sym-465886"></a>

## UE::PixelStreaming2::TThreadSafeMap::Contains

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 301 · function

```
bool UE::PixelStreaming2::TThreadSafeMap::Contains(KeyInitType Key)
```

AST · строки 301–306

```
303 Объявляет — FScopeLock Lock(&Mutex);
305 Возвращает static_cast<Super*>(this)->Contains(Key)
```

<a id="sym-465887"></a>

## UE::PixelStreaming2::TThreadSafeMap::Add

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 308 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::Add(const KeyType & InKey,const ValueType & InValue)
```

Границы Ctags · строки 308–313

```
310 Объявляет — FScopeLock Lock(&Mutex);
312 Возвращает static_cast<Super*>(this)->Emplace(InKey, InValue)
```

<a id="sym-465888"></a>

## UE::PixelStreaming2::TThreadSafeMap::Add

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 315 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::Add(const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 315–320

```
317 Объявляет — FScopeLock Lock(&Mutex);
319 Возвращает static_cast<Super*>(this)->Emplace(InKey, MoveTempIfPossible(InValue))
```

<a id="sym-465889"></a>

## UE::PixelStreaming2::TThreadSafeMap::Add

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 322 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::Add(KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 322–327

```
324 Объявляет — FScopeLock Lock(&Mutex);
326 Возвращает static_cast<Super*>(this)->Emplace(MoveTempIfPossible(InKey), InValue)
```

<a id="sym-465890"></a>

## UE::PixelStreaming2::TThreadSafeMap::Add

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/ThreadSafeMap.h, строка 329 · function

```
ValueType & UE::PixelStreaming2::TThreadSafeMap::Add(KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 329–334

```
331 Объявляет — FScopeLock Lock(&Mutex);
333 Возвращает static_cast<Super*>(this)->Emplace(MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-465891"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 28 · prototype

```
TSharedPtr<T> UE::PixelStreaming2::FPixelStreamingTickableTask::Create(Args &&...InArgs)
```

[Разбор связанной реализации](symbols-0466.md#sym-465899)

Комментарий исходника

```
Classes derived from FPixelStreamingTickableTask must construct themselves using this Create method.
Using this Create method ensures the class is fully constructed at the time it is added to
the PixelStreaming thread.
```

<a id="sym-465892"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::~FPixelStreamingTickableTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 31 · prototype

```
UE::PixelStreaming2::FPixelStreamingTickableTask::~FPixelStreamingTickableTask()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465893"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 33 · function

```
void UE::PixelStreaming2::FPixelStreamingTickableTask::Tick(float DeltaMs)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-465894"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 35 · prototype

```
const FString & UE::PixelStreaming2::FPixelStreamingTickableTask::GetName() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-465895"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::FPixelStreamingTickableTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 38 · prototype

```
UE::PixelStreaming2::FPixelStreamingTickableTask::FPixelStreamingTickableTask()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465896"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Register

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 41 · prototype

```
UE_API void UE::PixelStreaming2::FPixelStreamingTickableTask::Register()
```

[Разбор связанной реализации](symbols-0467.md#sym-466276)

<a id="sym-465897"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Unregister

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 42 · prototype

```
UE_API void UE::PixelStreaming2::FPixelStreamingTickableTask::Unregister()
```

[Разбор связанной реализации](symbols-0467.md#sym-466277)

<a id="sym-465898"></a>

## UE::PixelStreaming2::FPixelStreamingTaskDeleter::operator ()

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 55 · function

```
void UE::PixelStreaming2::FPixelStreamingTaskDeleter::operator ()(T * Ptr) const
```

AST · строки 55–60

```
57 Операция — static_assert(std::is_base_of_v<FPixelStreamingTickableTask, T>);
58 Вызывает Ptr->Unregister()
59 Операция — delete Ptr
```

<a id="sym-465899"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/TickableTask.h, строка 64 · function

```
TSharedPtr<T> UE::PixelStreaming2::FPixelStreamingTickableTask::Create(Args &&...InArgs)
```

AST · строки 64–72

```
66 Операция — static_assert(std::is_base_of_v<FPixelStreamingTickableTask, T>);
68 Объявляет — TSharedPtr<T> Task(new T(Forward<Args>(InArgs)...), FPixelStreamingTaskDeleter());
69 Вызывает Task->Register()
71 Возвращает Task
```

<a id="sym-465900"></a>

## UE::PixelStreaming2::DoOnGameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsAsync.h, строка 10 · function

```
void UE::PixelStreaming2::DoOnGameThread(T && Func)
```

AST · строки 10–20

```
12 Если (IsInGameThread())
14   Вызывает Func()
16 Иначе
18   Вызывает AsyncTask(ENamedThreads::GameThread, [Func]() { Func(); })
```

<a id="sym-465901"></a>

## UE::PixelStreaming2::DoOnGameThread::__anon404022100102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsAsync.h, строка 18 · function

```
UE::PixelStreaming2::DoOnGameThread::__anon404022100102()
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — [Func]
18 Вызывает Func()
```

<a id="sym-465902"></a>

## UE::PixelStreaming2::DoOnGameThreadAndWait

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsAsync.h, строка 23 · function

```
void UE::PixelStreaming2::DoOnGameThreadAndWait(uint32 Timeout,T && Func)
```

AST · строки 23–39

```
25 Если (IsInGameThread())
27   Вызывает Func()
29 Иначе
31   Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool();
32   Вызывает AsyncTask(ENamedThreads::GameThread, [Func, TaskEvent]() { Func(); TaskEvent->Trigger(); })
36   Вызывает TaskEvent->Wait(Timeout)
37   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
```

<a id="sym-465903"></a>

## UE::PixelStreaming2::DoOnGameThreadAndWait::__anon404022100202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsAsync.h, строка 32 · function

```
UE::PixelStreaming2::DoOnGameThreadAndWait::__anon404022100202()
```

Лямбда AST · строки 32–35

```
32 Захват лямбды — [Func, TaskEvent]
33 Вызывает Func()
34 Вызывает TaskEvent->Trigger()
```

<a id="sym-465904"></a>

## UE::PixelStreaming2::ProcessAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsAudio.h, строка 34 · function

```
bool UE::PixelStreaming2::ProcessAudio(const TRawAudio<T> & RawAudio,FProcessedAudio & OutProcessedAudio)
```

AST · строки 34–129

```
36 Операция — static_assert(std::is_same_v<std::decay_t<T>, int16> || std::is_same_v<std::decay_t<T>, float>, "Unsupported audio sample type");
38 Если (RawAudio.Data == nullptr || RawAudio.NumChannels <= 0 || RawAudio.SampleRate <= 0 || RawAudio.NumSamples <= 0 || RawAudio.Gain <= 0.f)
40   Возвращает false
43 Если (OutProcessedAudio.SampleRate <= 0 || OutProcessedAudio.NumChannels <= 0 || OutProcessedAudio.Gain < 0.f)
45   Возвращает false
48 Объявляет — TArray<float> RawAudioData;
49 Вызывает RawAudioData.SetNumUninitialized(RawAudio.NumSamples)
50 Если (std::is_same_v<std::decay_t<T>, int16>)
52   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(RawAudio.Data, RawAudio.NumSamples), RawAudioData)
54 Иначе
56   Вызывает FMemory::Memcpy(RawAudioData.GetData(), RawAudio.Data, RawAudio.NumSamples * sizeof(float))
59 Если (RawAudio.SampleRate == OutProcessedAudio.SampleRate && RawAudio.NumChannels == OutProcessedAudio.NumChannels && RawAudio.Gain == OutProcessedAudio.Gain)
62   Объявляет — int32 NumOutSamples = RawAudioData.Num();
63   Вызывает OutProcessedAudio.Data.SetNumUninitialized(NumOutSamples)
64   Вызывает FMemory::Memcpy(OutProcessedAudio.Data.GetData(), RawAudioData.GetData(), NumOutSamples * sizeof(float))
65   Записывает в OutProcessedAudio.NumSamples значение NumOutSamples
66   Возвращает true
69 Объявляет — TUniquePtr<Audio::IConvertDeinterleave> Converter = Audio::IConvertDeinterleave::Create({ .NumInputChannels = RawAudio.NumChannels, .NumOutputChannels = OutProcessedAudio.NumChannels });
70 Если (!Converter)
72   Возвращает false
75 Объявляет — Audio::FMultichannelBuffer MultichannelBuffer;
76 Вызывает Audio::SetMultichannelBufferSize(OutProcessedAudio.NumChannels, RawAudio.NumSamples / RawAudio.NumChannels, MultichannelBuffer)
78 Вызывает Converter->ProcessAudio(RawAudioData, MultichannelBuffer)
80 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < OutProcessedAudio.NumChannels; ChannelIndex++)
83   Объявляет — Audio::FAlignedFloatBuffer& ChannelBuffer = MultichannelBuffer[ChannelIndex];
86   Если (RawAudio.SampleRate != OutProcessedAudio.SampleRate)
88     Объявляет — Audio::FResamplingParameters ResamplerParameters = { .ResamplerMethod = Audio::EResamplingMethod::Linear, .NumChannels = 1, .SourceSampleRate = static_cast<float>(RawAudio.SampleRate), .DestinationSampleRate = static_cast<float>(OutProcessedAudio.SampleRate), .InputBuffer = ChannelBuffer };
96     Объявляет — Audio::FAlignedFloatBuffer ResamplerOutputData;
97     Вызывает ResamplerOutputData.AddUninitialized(Audio::GetOutputBufferSize(ResamplerParameters))
99     Объявляет — Audio::FResamplerResults ResamplerResults;
100     Записывает в ResamplerResults.OutBuffer значение &ResamplerOutputData
102     Если (!Audio::Resample(ResamplerParameters, ResamplerResults))
104       Возвращает false
107     Объявляет — int32 NumSamplesGenerated = ResamplerResults.OutputFramesGenerated;
108     Вызывает ChannelBuffer.SetNumZeroed(NumSamplesGenerated)
109     Вызывает FMemory::Memcpy(ChannelBuffer.GetData(), ResamplerOutputData.GetData(), NumSamplesGenerated * sizeof(float))
112   Если (RawAudio.Gain != OutProcessedAudio.Gain)
115     Вызывает Audio::ArrayMultiplyByConstantInPlace(ChannelBuffer, OutProcessedAudio.Gain / RawAudio.Gain)
116     Вызывает Audio::ArrayClampInPlace(ChannelBuffer, -1.f, 1.f)
120 Объявляет — Audio::FAlignedFloatBuffer InterleavedBuffer;
121 Вызывает Audio::ArrayInterleave(MultichannelBuffer, InterleavedBuffer)
123 Объявляет — int32 NumOutSamples = InterleavedBuffer.Num();
124 Вызывает OutProcessedAudio.Data.SetNumUninitialized(NumOutSamples)
125 Вызывает FMemory::Memcpy(OutProcessedAudio.Data.GetData(), InterleavedBuffer.GetData(), NumOutSamples * sizeof(float))
126 Записывает в OutProcessedAudio.NumSamples значение NumOutSamples
128 Возвращает true
```

<a id="sym-465905"></a>

## UE::PixelStreaming2::IsHardwareEncoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 32 · function

```
bool UE::PixelStreaming2::IsHardwareEncoderSupported()
```

AST · строки 32–55

```
34 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
35 Ветка препроцессора — #if PLATFORM_WINDOWS
36   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
37   Выбор ветви — switch (RHIType)
39     Ветка ERHIInterfaceType::D3D11
40       Возвращает FVideoEncoder::IsSupported<FVideoResourceD3D11, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
41     Ветка ERHIInterfaceType::D3D12
42       Возвращает FVideoEncoder::IsSupported<FVideoResourceD3D12, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
43     Ветка ERHIInterfaceType::Vulkan
44       Возвращает FVideoEncoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
45     Ветка default
46       Возвращает false
48   Ветка препроцессора — #elif PLATFORM_LINUX
49     Возвращает FVideoEncoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
50     Ветка препроцессора — #elif PLATFORM_APPLE
51       Возвращает FVideoEncoder::IsSupported<FVideoResourceMetal, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
52       Ветка препроцессора — #else
53         Возвращает false
```

<a id="sym-465906"></a>

## UE::PixelStreaming2::IsSoftwareEncoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 58 · function

```
bool UE::PixelStreaming2::IsSoftwareEncoderSupported()
```

AST · строки 58–62

```
60 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
61 Возвращает FVideoEncoder::IsSupported<FVideoResourceCPU, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
```

<a id="sym-465907"></a>

## UE::PixelStreaming2::IsEncoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 65 · function

```
bool UE::PixelStreaming2::IsEncoderSupported()
```

AST · строки 65–68

```
67 Возвращает IsHardwareEncoderSupported<TCodec>() || IsSoftwareEncoderSupported<TCodec>()
```

<a id="sym-465908"></a>

## UE::PixelStreaming2::IsHardwareDecoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 82 · function

```
bool UE::PixelStreaming2::IsHardwareDecoderSupported()
```

AST · строки 82–105

```
84 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
85 Ветка препроцессора — #if PLATFORM_WINDOWS
86   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
87   Выбор ветви — switch (RHIType)
89     Ветка ERHIInterfaceType::D3D11
90       Возвращает FVideoDecoder::IsSupported<FVideoResourceD3D11, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
91     Ветка ERHIInterfaceType::D3D12
92       Возвращает FVideoDecoder::IsSupported<FVideoResourceD3D12, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
93     Ветка ERHIInterfaceType::Vulkan
94       Возвращает FVideoDecoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
95     Ветка default
96       Возвращает false
98   Ветка препроцессора — #elif PLATFORM_LINUX
99     Возвращает FVideoDecoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
100     Ветка препроцессора — #elif PLATFORM_APPLE
101       Возвращает FVideoDecoder::IsSupported<FVideoResourceMetal, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
102       Ветка препроцессора — #else
103         Возвращает false
```

<a id="sym-465909"></a>

## UE::PixelStreaming2::IsSoftwareDecoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 108 · function

```
bool UE::PixelStreaming2::IsSoftwareDecoderSupported()
```

AST · строки 108–112

```
110 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
111 Возвращает FVideoDecoder::IsSupported<FVideoResourceCPU, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
```

<a id="sym-465910"></a>

## UE::PixelStreaming2::IsDecoderSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCoder.h, строка 115 · function

```
bool UE::PixelStreaming2::IsDecoderSupported()
```

AST · строки 115–118

```
117 Возвращает IsHardwareDecoderSupported<TCodec>() || IsSoftwareDecoderSupported<TCodec>()
```

<a id="sym-465911"></a>

## UE::PixelStreaming2::TFakeDeleter::operator ()

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCore.h, строка 23 · function

```
void UE::PixelStreaming2::TFakeDeleter::operator ()(T * Object) const
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-465912"></a>

## UE::PixelStreaming2::IsStreamingSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCore.h, строка 28 · function

```
bool UE::PixelStreaming2::IsStreamingSupported()
```

AST · строки 28–37

```
31 Если (IsRunningCommandlet() && !IsAllowCommandletRendering())
33   Возвращает false
36 Возвращает true
```

<a id="sym-465913"></a>

## UE::PixelStreaming2::IsPlatformSupported

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCore.h, строка 39 · function

```
bool UE::PixelStreaming2::IsPlatformSupported()
```

AST · строки 39–57

```
41 Объявляет — bool bCompatible = true;
43 Ветка препроцессора — #if PLATFORM_WINDOWS
44   Объявляет — bool bWin8OrHigher = IsWindows8OrGreater();
45   Если (!bWin8OrHigher)
47     Записывает в bCompatible значение false
48     Вызывает UE_CALL_ONCE([]() { FString ErrorString(TEXT("Failed to initialize Pixel Streaming plugin because minimum requirement is Windows 8")); FText ErrorText = FText::FromString(ErrorString); FText TitleText = FText::FromString(TEXT("Pixel Streaming Plugin")); FMessageDialog::Open(EAppMsgType::Ok, ErrorText, TitleText); })
56 Возвращает bCompatible
```

<a id="sym-465914"></a>

## UE::PixelStreaming2::IsPlatformSupported::__anonf6cc785b0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsCore.h, строка 48 · function

```
UE::PixelStreaming2::IsPlatformSupported::__anonf6cc785b0102()
```

Лямбда AST · строки 48–53

```
48 Захват лямбды — []
49 Объявляет — FString ErrorString(TEXT("Failed to initialize Pixel Streaming plugin because minimum requirement is Windows 8"));
50 Объявляет — FText ErrorText = FText::FromString(ErrorString);
51 Объявляет — FText TitleText = FText::FromString(TEXT("Pixel Streaming Plugin"));
52 Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText, TitleText)
```

<a id="sym-465915"></a>

## UE::PixelStreaming2::GetSimulcastParameters

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/UtilsVideo.h, строка 28 · function

```
TArray<FPixelStreaming2SimulcastLayer> UE::PixelStreaming2::GetSimulcastParameters()
```

AST · строки 28–79

```
30 Объявляет — TArray<FPixelStreaming2SimulcastLayer> SimulcastParams;
32 Если (UPixelStreaming2PluginSettings::CVarEncoderEnableSimulcast.GetValueOnAnyThread())
34   Объявляет — int MinBps = UPixelStreaming2PluginSettings::CVarWebRTCMinBitrate.GetValueOnAnyThread();
37   Объявляет — int MaxBps = UPixelStreaming2PluginSettings::CVarWebRTCMaxBitrate.GetValueOnAnyThread() / 2;
39   Объявляет — int OneThird = MaxBps / 3;
40   Объявляет — int TwoThird = 2 * MaxBps / 3;
45   Объявляет — TArray<TTuple<int, int>> Bitrates = { { TwoThird, MaxBps }, { OneThird, TwoThird }, { MinBps, OneThird } };
51   Цикл — for (int i = 0; i < NumSimulcastLayers; i++)
56     Объявляет — float Scaling = ScalingFactor * i;
59     Вызывает SimulcastParams.Add({ .Scaling = Scaling > 0 ? Scaling : 1.f, .MinBitrate = Bitrates[i].Get<0>(), .MaxBitrate = Bitrates[i].Get<1>(), })
67 Иначе
70   Вызывает SimulcastParams.Add({ .Scaling = 1.f, .MinBitrate = UPixelStreaming2PluginSettings::CVarWebRTCMinBitrate.GetValueOnAnyThread(), .MaxBitrate = UPixelStreaming2PluginSettings::CVarWebRTCMaxBitrate.GetValueOnAnyThread() })
78 Возвращает SimulcastParams
```

<a id="sym-465916"></a>

## UE::PixelStreaming2::FVideoCapturer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 20 · prototype

```
UE_API TSharedPtr<FVideoCapturer> UE::PixelStreaming2::FVideoCapturer::Create(bool bIsSRGB=false)
```

[Разбор связанной реализации](symbols-0467.md#sym-466306)

<a id="sym-465917"></a>

## UE::PixelStreaming2::FVideoCapturer::~FVideoCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 21 · prototype

```
UE_API UE::PixelStreaming2::FVideoCapturer::~FVideoCapturer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466308)

<a id="sym-465918"></a>

## UE::PixelStreaming2::FVideoCapturer::CreateCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 24 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturer> UE::PixelStreaming2::FVideoCapturer::CreateCapturer(int32 FinalFormat,FIntPoint OutputResolution)
```

[Разбор связанной реализации](symbols-0467.md#sym-466319)

Комментарий исходника

```
Begin IPixelCaptureCapturerSource Interface
```

<a id="sym-465919"></a>

## UE::PixelStreaming2::FVideoCapturer::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 27 · function

```
bool UE::PixelStreaming2::FVideoCapturer::IsReady() const
```

AST · строки 27–27

```
27 Возвращает bReady
```

<a id="sym-465920"></a>

## UE::PixelStreaming2::FVideoCapturer::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> InVideoProducer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466309)

<a id="sym-465921"></a>

## UE::PixelStreaming2::FVideoCapturer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 31 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::FVideoCapturer::GetVideoProducer()
```

AST · строки 31–31

```
31 Возвращает VideoProducer
```

<a id="sym-465922"></a>

## UE::PixelStreaming2::FVideoCapturer::WaitForFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 33 · prototype

```
UE_API TSharedPtr<IPixelCaptureOutputFrame> UE::PixelStreaming2::FVideoCapturer::WaitForFormat(int32 Format,TOptional<FIntPoint> Resolution=TOptional<FIntPoint> (),uint32 MaxWaitTime=5000)
```

[Разбор связанной реализации](symbols-0467.md#sym-466311)

<a id="sym-465923"></a>

## UE::PixelStreaming2::FVideoCapturer::RequestFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 35 · prototype

```
UE_API TSharedPtr<IPixelCaptureOutputFrame> UE::PixelStreaming2::FVideoCapturer::RequestFormat(int32 Format,TOptional<FIntPoint> Resolution=TOptional<FIntPoint> ())
```

[Разбор связанной реализации](symbols-0467.md#sym-466312)

<a id="sym-465924"></a>

## UE::PixelStreaming2::FVideoCapturer::ResetFrameCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 37 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::ResetFrameCapturer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466313)

<a id="sym-465925"></a>

## UE::PixelStreaming2::FVideoCapturer::OnFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 39 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::OnFrame(const IPixelCaptureInputFrame & InputFrame)
```

[Разбор связанной реализации](symbols-0467.md#sym-466310)

<a id="sym-465926"></a>

## UE::PixelStreaming2::FVideoCapturer::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 45 · prototype

```
UE::PixelStreaming2::FVideoCapturer::DECLARE_MULTICAST_DELEGATE(FOnFrameCaptured)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameCaptured). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-465927"></a>

## UE::PixelStreaming2::FVideoCapturer::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 52 · prototype

```
UE::PixelStreaming2::FVideoCapturer::DECLARE_MULTICAST_DELEGATE(FOnFrameCapturerCreated)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameCapturerCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-465928"></a>

## UE::PixelStreaming2::FVideoCapturer::FVideoCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 56 · prototype

```
UE_API UE::PixelStreaming2::FVideoCapturer::FVideoCapturer(bool bIsSRGB)
```

[Разбор связанной реализации](symbols-0467.md#sym-466307)

<a id="sym-465929"></a>

## UE::PixelStreaming2::FVideoCapturer::CreateFrameCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 73 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::CreateFrameCapturer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466317)

<a id="sym-465930"></a>

## UE::PixelStreaming2::FVideoCapturer::OnSimulcastEnabledChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 74 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::OnSimulcastEnabledChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466314)

<a id="sym-465931"></a>

## UE::PixelStreaming2::FVideoCapturer::OnCaptureUseFenceChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 75 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::OnCaptureUseFenceChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466315)

<a id="sym-465932"></a>

## UE::PixelStreaming2::FVideoCapturer::OnUseMediaCaptureChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 76 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::OnUseMediaCaptureChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466316)

<a id="sym-465933"></a>

## UE::PixelStreaming2::FVideoCapturer::OnCaptureComplete

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoCapturer.h, строка 77 · prototype

```
UE_API void UE::PixelStreaming2::FVideoCapturer::OnCaptureComplete()
```

[Разбор связанной реализации](symbols-0467.md#sym-466318)

<a id="sym-465934"></a>

## UE::PixelStreaming2::FVideoProducerUserData::FVideoProducerUserData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 24 · prototype

```
UE::PixelStreaming2::FVideoProducerUserData::FVideoProducerUserData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465935"></a>

## UE::PixelStreaming2::FVideoProducerBase::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 37 · prototype

```
UE_API TSharedPtr<FVideoProducerBase> UE::PixelStreaming2::FVideoProducerBase::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466320)

<a id="sym-465936"></a>

## UE::PixelStreaming2::FVideoProducerBase::~FVideoProducerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 38 · prototype

```
UE::PixelStreaming2::FVideoProducerBase::~FVideoProducerBase()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465937"></a>

## UE::PixelStreaming2::FVideoProducerBase::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 40 · prototype

```
UE_API FString UE::PixelStreaming2::FVideoProducerBase::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466321)

<a id="sym-465938"></a>

## UE::PixelStreaming2::FVideoProducerBase::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 42 · function

```
EVideoProducerCapabilities UE::PixelStreaming2::FVideoProducerBase::GetCapabilities()
```

AST · строки 42–42

```
42 Возвращает EVideoProducerCapabilities::Default
```

<a id="sym-465939"></a>

## UE::PixelStreaming2::FVideoProducerBase::FVideoProducerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 45 · prototype

```
UE::PixelStreaming2::FVideoProducerBase::FVideoProducerBase()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465940"></a>

## UE::PixelStreaming2::FVideoProducerBase::GetTexCreateFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducer.h, строка 47 · prototype

```
UE_API ETextureCreateFlags UE::PixelStreaming2::FVideoProducerBase::GetTexCreateFlags()
```

[Разбор связанной реализации](symbols-0467.md#sym-466322)

<a id="sym-465941"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerBackBuffer.h, строка 19 · prototype

```
UE_API TSharedPtr<FVideoProducerBackBuffer> UE::PixelStreaming2::FVideoProducerBackBuffer::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466323)

<a id="sym-465942"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerBackBuffer.h, строка 20 · prototype

```
UE_API UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466325)

<a id="sym-465943"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerBackBuffer.h, строка 22 · prototype

```
UE_API FString UE::PixelStreaming2::FVideoProducerBackBuffer::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466328)

<a id="sym-465944"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::FVideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerBackBuffer.h, строка 25 · prototype

```
UE::PixelStreaming2::FVideoProducerBackBuffer::FVideoProducerBackBuffer()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465945"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::OnBackBufferReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerBackBuffer.h, строка 27 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerBackBuffer::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0467.md#sym-466327)

<a id="sym-465946"></a>

## UPixelStreaming2MediaIOOutput::GetRequestedSize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 19 · function

```
FIntPoint UPixelStreaming2MediaIOOutput::GetRequestedSize() const
```

AST · строки 19–19

```
19 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-465947"></a>

## UPixelStreaming2MediaIOOutput::GetRequestedPixelFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 20 · function

```
EPixelFormat UPixelStreaming2MediaIOOutput::GetRequestedPixelFormat() const
```

AST · строки 20–20

```
20 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-465948"></a>

## UPixelStreaming2MediaIOOutput::GetConversionOperation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 21 · function

```
EMediaCaptureConversionOperation UPixelStreaming2MediaIOOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 21–21

```
21 Возвращает EMediaCaptureConversionOperation::CUSTOM
```

<a id="sym-465949"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 41 · prototype

```
UE_API TSharedPtr<FVideoProducerMediaCapture> UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0467.md#sym-466329)

Комментарий исходника

```
@brief Creates a MediaIO capture of the active viewport and starts capturing as soon as possible.
@return A video input backed by the created MediaIO capture that sends frames from the active viewport.
```

<a id="sym-465950"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 50 · prototype

```
UE_API TSharedPtr<FVideoProducerMediaCapture> UE::PixelStreaming2::FVideoProducerMediaCapture::Create(TObjectPtr<UPixelStreaming2MediaIOCapture> MediaCapture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466330)

Комментарий исходника

```
@brief Creates a video input where the user can specify their own MediaIO output and capture.
This method does not does not configure or start capturing, this is left to the user.
Use this constructor if you know how to configure the MediaIOCapture yourself or don't want to capture the active viewport.
@param MediaCapture The custom MediaIOCapture that will pass its captured frames as video input.
@return A video input backed by the passed in MediaIO capture.
```

<a id="sym-465951"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::~FVideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 52 · prototype

```
UE_API UE::PixelStreaming2::FVideoProducerMediaCapture::~FVideoProducerMediaCapture()
```

[Разбор связанной реализации](symbols-0467.md#sym-466332)

<a id="sym-465952"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 54 · prototype

```
UE_API FString UE::PixelStreaming2::FVideoProducerMediaCapture::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466335)

<a id="sym-465953"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 56 · function

```
EVideoProducerCapabilities UE::PixelStreaming2::FVideoProducerMediaCapture::GetCapabilities()
```

AST · строки 56–56

```
56 Возвращает EVideoProducerCapabilities::ProducesPreprocessedFrames
```

<a id="sym-465954"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::StartActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 59 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerMediaCapture::StartActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0467.md#sym-466333)

<a id="sym-465955"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::LateStartActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 60 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerMediaCapture::LateStartActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0467.md#sym-466334)

<a id="sym-465956"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 63 · prototype

```
UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465957"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 64 · prototype

```
UE_API UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture(TObjectPtr<UPixelStreaming2MediaIOCapture> MediaCapture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466331)

<a id="sym-465958"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::OnCaptureActiveViewportStateChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerMediaCapture.h, строка 66 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerMediaCapture::OnCaptureActiveViewportStateChanged()
```

[Разбор связанной реализации](symbols-0467.md#sym-466336)

<a id="sym-465959"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 18 · prototype

```
UE_API TSharedPtr<FVideoProducerPIEViewport> UE::PixelStreaming2::FVideoProducerPIEViewport::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466337)

<a id="sym-465960"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::~FVideoProducerPIEViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 19 · prototype

```
UE::PixelStreaming2::FVideoProducerPIEViewport::~FVideoProducerPIEViewport()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465961"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 21 · prototype

```
UE_API FString UE::PixelStreaming2::FVideoProducerPIEViewport::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466339)

<a id="sym-465962"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 24 · prototype

```
UE_API bool UE::PixelStreaming2::FVideoProducerPIEViewport::ShouldCaptureViewport()
```

[Разбор связанной реализации](symbols-0467.md#sym-466340)

<a id="sym-465963"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::FVideoProducerPIEViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 27 · prototype

```
UE::PixelStreaming2::FVideoProducerPIEViewport::FVideoProducerPIEViewport()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465964"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerPIEViewport.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerPIEViewport::OnPreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0467.md#sym-466341)

<a id="sym-465965"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerRenderTarget.h, строка 19 · prototype

```
UE_API TSharedPtr<FVideoProducerRenderTarget> UE::PixelStreaming2::FVideoProducerRenderTarget::Create(UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0467.md#sym-466342)

<a id="sym-465966"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::~FVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerRenderTarget.h, строка 20 · prototype

```
UE_API UE::PixelStreaming2::FVideoProducerRenderTarget::~FVideoProducerRenderTarget()
```

[Разбор связанной реализации](symbols-0467.md#sym-466343)

<a id="sym-465967"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerRenderTarget.h, строка 22 · prototype

```
UE_API FString UE::PixelStreaming2::FVideoProducerRenderTarget::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466346)

<a id="sym-465968"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::FVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerRenderTarget.h, строка 25 · prototype

```
UE_API UE::PixelStreaming2::FVideoProducerRenderTarget::FVideoProducerRenderTarget(UTextureRenderTarget2D * InTarget)
```

[Разбор связанной реализации](symbols-0467.md#sym-466344)

<a id="sym-465969"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::OnEndFrameRenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerRenderTarget.h, строка 26 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerRenderTarget::OnEndFrameRenderThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466345)

<a id="sym-465970"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::~FVideoProducerViewportBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 25 · prototype

```
UE::PixelStreaming2::FVideoProducerViewportBase::~FVideoProducerViewportBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465971"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 27 · prototype

```
UE_API EVideoProducerCapabilities UE::PixelStreaming2::FVideoProducerViewportBase::GetCapabilities()
```

[Разбор связанной реализации](symbols-0467.md#sym-466347)

<a id="sym-465972"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::FVideoProducerViewportBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 30 · prototype

```
UE::PixelStreaming2::FVideoProducerViewportBase::FVideoProducerViewportBase()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465973"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 33 · prototype

```
UE_API bool UE::PixelStreaming2::FVideoProducerViewportBase::ShouldCaptureViewport()
```

[Разбор связанной реализации](symbols-0467.md#sym-466348)

Комментарий исходника

```
Viewport specific implementations should override this method with their own check
```

<a id="sym-465974"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::CalculateCaptureRegion

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 35 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerViewportBase::CalculateCaptureRegion(TSharedRef<SViewport> Viewport,TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-0467.md#sym-466349)

<a id="sym-465975"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::OnBackBufferReadyToPresent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoProducerViewportBase.h, строка 36 · prototype

```
UE_API void UE::PixelStreaming2::FVideoProducerViewportBase::OnBackBufferReadyToPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0467.md#sym-466350)

<a id="sym-465976"></a>

## UE::PixelStreaming2::FVideoSink::~FVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 18 · prototype

```
UE_API UE::PixelStreaming2::FVideoSink::~FVideoSink()
```

[Разбор связанной реализации](symbols-0467.md#sym-466351)

<a id="sym-465977"></a>

## UE::PixelStreaming2::FVideoSink::AddVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 20 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSink::AddVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466352)

<a id="sym-465978"></a>

## UE::PixelStreaming2::FVideoSink::RemoveVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 21 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSink::RemoveVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466353)

<a id="sym-465979"></a>

## UE::PixelStreaming2::FVideoSink::HasVideoConsumers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 23 · prototype

```
UE_API bool UE::PixelStreaming2::FVideoSink::HasVideoConsumers()
```

[Разбор связанной реализации](symbols-0467.md#sym-466354)

<a id="sym-465980"></a>

## UE::PixelStreaming2::FVideoSink::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 25 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSink::SetMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0467.md#sym-466356)

<a id="sym-465981"></a>

## UE::PixelStreaming2::FVideoSink::OnVideoData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSink.h, строка 27 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSink::OnVideoData(FTextureRHIRef Frame)
```

[Разбор связанной реализации](symbols-0467.md#sym-466355)

<a id="sym-465982"></a>

## UE::PixelStreaming2::FVideoSource::~FVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSource.h, строка 15 · prototype

```
UE::PixelStreaming2::FVideoSource::~FVideoSource()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-465983"></a>

## UE::PixelStreaming2::FVideoSource::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSource.h, строка 17 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSource::PushFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466357)

<a id="sym-465984"></a>

## UE::PixelStreaming2::FVideoSource::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSource.h, строка 18 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSource::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466358)

<a id="sym-465985"></a>

## UE::PixelStreaming2::FVideoSource::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSource.h, строка 19 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSource::SetMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0467.md#sym-466359)

<a id="sym-465986"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 17 · prototype

```
UE_API TSharedPtr<FVideoSourceGroup> UE::PixelStreaming2::FVideoSourceGroup::Create(TSharedPtr<FVideoCapturer> InVideoCapturer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466370)

<a id="sym-465987"></a>

## UE::PixelStreaming2::FVideoSourceGroup::~FVideoSourceGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 18 · prototype

```
UE_API UE::PixelStreaming2::FVideoSourceGroup::~FVideoSourceGroup()
```

[Разбор связанной реализации](symbols-0467.md#sym-466372)

<a id="sym-465988"></a>

## UE::PixelStreaming2::FVideoSourceGroup::SetFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 20 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::SetFPS(int32 InFramesPerSecond)
```

[Разбор связанной реализации](symbols-0467.md#sym-466373)

<a id="sym-465989"></a>

## UE::PixelStreaming2::FVideoSourceGroup::GetFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 21 · prototype

```
UE_API int32 UE::PixelStreaming2::FVideoSourceGroup::GetFPS()
```

[Разбор связанной реализации](symbols-0467.md#sym-466374)

<a id="sym-465990"></a>

## UE::PixelStreaming2::FVideoSourceGroup::SetDecoupleFramerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 23 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::SetDecoupleFramerate(bool bDecouple)
```

[Разбор связанной реализации](symbols-0467.md#sym-466376)

<a id="sym-465991"></a>

## UE::PixelStreaming2::FVideoSourceGroup::AddVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 25 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::AddVideoSource(TSharedPtr<FVideoSource> VideoSource)
```

[Разбор связанной реализации](symbols-0467.md#sym-466378)

<a id="sym-465992"></a>

## UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 26 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource(const FVideoSource * ToRemove)
```

[Разбор связанной реализации](symbols-0467.md#sym-466379)

<a id="sym-465993"></a>

## UE::PixelStreaming2::FVideoSourceGroup::RemoveAllVideoSources

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 27 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::RemoveAllVideoSources()
```

[Разбор связанной реализации](symbols-0467.md#sym-466381)

<a id="sym-465994"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Start

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::Start()
```

[Разбор связанной реализации](symbols-0467.md#sym-466382)

<a id="sym-465995"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 30 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::Stop()
```

[Разбор связанной реализации](symbols-0467.md#sym-466383)

<a id="sym-465996"></a>

## UE::PixelStreaming2::FVideoSourceGroup::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 31 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::PushFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466384)

<a id="sym-465997"></a>

## UE::PixelStreaming2::FVideoSourceGroup::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 33 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466388)

<a id="sym-465998"></a>

## UE::PixelStreaming2::FVideoSourceGroup::FVideoSourceGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 36 · prototype

```
UE_API UE::PixelStreaming2::FVideoSourceGroup::FVideoSourceGroup()
```

[Разбор связанной реализации](symbols-0467.md#sym-466371)

<a id="sym-465999"></a>

## UE::PixelStreaming2::FVideoSourceGroup::StartThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 38 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::StartThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466386)

<a id="sym-466000"></a>

## UE::PixelStreaming2::FVideoSourceGroup::StopThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 39 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::StopThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466387)

