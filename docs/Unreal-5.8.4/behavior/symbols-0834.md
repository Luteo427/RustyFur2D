# Записи 833001–834000

[По модулям](README.md) · [Предыдущий том](symbols-0833.md) · [Следующий том](symbols-0835.md)

<a id="sym-833001"></a>

## SAvaLevelViewportActorColorMenu::SetColorStyle_Direct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportActorColorMenu.h, строка 231 · prototype

```
void SAvaLevelViewportActorColorMenu::SetColorStyle_Direct(EAvaColorStyle InStyle)
```

[Разбор связанной реализации](symbols-0833.md#sym-832842)

<a id="sym-833002"></a>

## SAvaLevelViewportCameraBounds::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.cpp, строка 10 · function

```
void SAvaLevelViewportCameraBounds::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 10–14

```
12 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
13 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-833003"></a>

## SAvaLevelViewportCameraBounds::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.cpp, строка 16 · function

```
int32 SAvaLevelViewportCameraBounds::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 16–32

```
20 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
22 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
24   Если (!GEditor->PlayWorld)
26     Вызывает DrawCameraBounds(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, AvaViewportSettings->CameraBoundsShadeColor)
31 Возвращает InLayerId
```

<a id="sym-833004"></a>

## SAvaLevelViewportCameraBounds::DrawCameraBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.cpp, строка 34 · function

```
void SAvaLevelViewportCameraBounds::DrawCameraBounds(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FLinearColor & InQuadColor) const
```

AST · строки 34–123

```
37 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
39 Если (!AvaLevelViewportClient.IsValid())
41   Завершает вызов без значения
44 Операция — ++InOutLayerId
46 Объявляет — const FVector2f Offset = AvaLevelViewportClient->GetCachedViewportOffset();
47 Объявляет — const FAvaVisibleArea& VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
49 Если (!VisibleArea.IsValid())
51   Завершает вызов без значения
54 Объявляет — const FVector2f QuadTopTopLeft = VisibleArea.GetVisiblePosition(-VisibleArea.AbsoluteSize) - Offset;
55 Объявляет — const FVector2f QuadTopBottomRight = VisibleArea.GetVisiblePosition({VisibleArea.AbsoluteSize.X * 2.f, 0.f}) + FVector2f(Offset.X, 0.f);
57 Объявляет — const FVector2f QuadLeftTopLeft = VisibleArea.GetVisiblePosition({-VisibleArea.AbsoluteSize.X, 0.f}) - FVector2f(Offset.X, 0.f);
58 Объявляет — const FVector2f QuadLeftBottomRight = VisibleArea.GetVisiblePosition({0.f, VisibleArea.AbsoluteSize.Y});
60 Объявляет — const FVector2f QuadRightTopLeft = VisibleArea.GetVisiblePosition({VisibleArea.AbsoluteSize.X, 0.f});
61 Объявляет — const FVector2f QuadRightBottomRight = VisibleArea.GetVisiblePosition({VisibleArea.AbsoluteSize.X * 2.f, VisibleArea.AbsoluteSize.Y}) + FVector2f(Offset.X, 0.f);
63 Объявляет — const FVector2f QuadBottomTopLeft = VisibleArea.GetVisiblePosition({-VisibleArea.AbsoluteSize.X, VisibleArea.AbsoluteSize.Y}) - FVector2f(Offset.X, 0.f);
64 Объявляет — const FVector2f QuadBottomBottomRight = VisibleArea.GetVisiblePosition({VisibleArea.AbsoluteSize.X * 2.f, VisibleArea.AbsoluteSize.Y * 2.f}) + Offset;
66 Объявляет — const FPaintGeometry TopRect = InAllottedGeometry.ToPaintGeometry( QuadTopBottomRight - QuadTopTopLeft, FSlateLayoutTransform(QuadTopTopLeft + Offset) );
71 Объявляет — const FPaintGeometry LeftRect = InAllottedGeometry.ToPaintGeometry( QuadLeftBottomRight - QuadLeftTopLeft, FSlateLayoutTransform(QuadLeftTopLeft + Offset) );
76 Объявляет — const FPaintGeometry RightRect = InAllottedGeometry.ToPaintGeometry( QuadRightBottomRight - QuadRightTopLeft, FSlateLayoutTransform(QuadRightTopLeft + Offset) );
81 Объявляет — const FPaintGeometry BottomRect = InAllottedGeometry.ToPaintGeometry( QuadBottomBottomRight - QuadBottomTopLeft, FSlateLayoutTransform(QuadBottomTopLeft + Offset) );
86 Объявляет — static const FSlateBrush* White = FAppStyle::Get().GetBrush("Brushes.White");
88 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InOutLayerId, TopRect, White, ESlateDrawEffect::NoPixelSnapping, InQuadColor )
97 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InOutLayerId, LeftRect, White, ESlateDrawEffect::NoPixelSnapping, InQuadColor )
106 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InOutLayerId, RightRect, White, ESlateDrawEffect::NoPixelSnapping, InQuadColor )
115 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InOutLayerId, BottomRect, White, ESlateDrawEffect::NoPixelSnapping, InQuadColor )
```

<a id="sym-833005"></a>

## SAvaLevelViewportCameraBounds::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.h, строка 13 · function

```
SAvaLevelViewportCameraBounds::SLATE_BEGIN_ARGS(SAvaLevelViewportCameraBounds)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-833006"></a>

## SAvaLevelViewportCameraBounds::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.h, строка 15 · prototype

```
SAvaLevelViewportCameraBounds::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833007"></a>

## SAvaLevelViewportCameraBounds::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.h, строка 20 · prototype

```
int32 SAvaLevelViewportCameraBounds::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833003)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833008"></a>

## SAvaLevelViewportCameraBounds::DrawCameraBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportCameraBounds.h, строка 27 · prototype

```
void SAvaLevelViewportCameraBounds::DrawCameraBounds(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FLinearColor & InQuadColor) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833004)

<a id="sym-833009"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 28 · function

```
void UE::AvaViewport::Private::AddGuidePositionWidgetEntry(FToolMenuSection & InSection)
```

AST · строки 28–164

```
30 Объявляет — UAvaLevelViewportGuideContext* GuideContext = InSection.Context.FindContext<UAvaLevelViewportGuideContext>();
32 Если (!GuideContext)
34   Завершает вызов без значения
37 Объявляет — TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin();
39 Если (!Guide.IsValid())
41   Завершает вызов без значения
44 Объявляет — TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = Guide->GetViewportFrame();
46 Если (!ViewportFrame.IsValid())
48   Завершает вызов без значения
51 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrame);
53 Если (!FrameAndClient.IsValid())
55   Завершает вызов без значения
58 Объявляет — const FVector2f ViewportSize = FrameAndClient.ViewportClient->GetCachedViewportSize();
59 Объявляет — float MinValue = MinimumViewportEdgeDistance;
59 Операция — ;
60 Объявляет — float MaxValue;
62 Выбор ветви — switch (Guide->GetGuideInfo().Orientation)
64   Ветка Orient_Horizontal
65     Записывает в MaxValue значение ViewportSize.Y - MinimumViewportEdgeDistance
66     Выходит из ближайшего цикла или switch — break;
68   Ветка Orient_Vertical
69     Записывает в MaxValue значение ViewportSize.X - MinimumViewportEdgeDistance
70     Выходит из ближайшего цикла или switch — break;
72   Ветка default
74     Завершает вызов без значения
77 Объявляет — float Offset = FMath::Clamp(Guide->GetOffset(), MinValue, MaxValue);
79 Объявляет — TWeakObjectPtr<UAvaLevelViewportGuideContext> GuideContextWeak(GuideContext);
81 Объявляет — auto SaveGuides = [GuideContextWeak]() { if (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get()) { if (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin()) { if (TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = Guide->GetViewportFrame()) { const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrame); if (FrameAndWidget.IsValid()) { FrameAndWidget.ViewportWidget->SaveGuides(); } } } } };
100 Объявляет — auto SetOffset = [GuideContextWeak](float InValue) { if (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get()) { if (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin()) { if (!Guide->GetGuideInfo().bLocked) { Guide->SetOffset(InValue); } } } };
114 Объявляет — auto GetLockedState = [GuideContextWeak]() { if (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get()) { if (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin()) { return Guide->GetGuideInfo().bLocked; } } return true; };
127 Объявляет — TSharedRef<SSpinBox<int32>> PositionWidget = SNew(SSpinBox<int32>) .Value(Offset) .IsEnabled(TAttribute<bool>::CreateLambda( [GetLockedState]() { return !GetLockedState(); })) .EnableSlider(true) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .MinDesiredWidth(50.f) .OnEndSliderMovement(SSpinBox<int32>::FOnValueChanged::CreateLambda( [SetOffset, SaveGuides](int32 InValue) { SetOffset(InValue); SaveGuides(); })) .OnValueChanged(SSpinBox<int32>::FOnValueChanged::CreateLambda( [SetOffset](int32 InValue) { SetOffset(InValue); })) .OnValueCommitted(SSpinBox<int32>::FOnValueCommitted::CreateLambda( [SetOffset, SaveGuides](int32 InValue, ETextCommit::Type InCommitType) { SetOffset(InValue); SaveGuides(); })) .PreventThrottling(false);
159 Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget( "PositionWidget", PositionWidget, FText::GetEmpty() ))
```

<a id="sym-833010"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410102

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 82 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410102()
```

Лямбда AST · строки 82–98

```
81 Захват лямбды — [GuideContextWeak]
83 Если (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get())
85   Если (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin())
87     Если (TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = Guide->GetViewportFrame())
89       Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrame);
91       Если (FrameAndWidget.IsValid())
93         Вызывает FrameAndWidget.ViewportWidget->SaveGuides()
```

<a id="sym-833011"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410202

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 101 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410202(float InValue)
```

Лямбда AST · строки 101–112

```
100 Захват лямбды — [GuideContextWeak]
102 Если (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get())
104   Если (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin())
106     Если (!Guide->GetGuideInfo().bLocked)
108       Вызывает Guide->SetOffset(InValue)
```

<a id="sym-833012"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410302

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 115 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410302()
```

Лямбда AST · строки 115–125

```
114 Захват лямбды — [GuideContextWeak]
116 Если (UAvaLevelViewportGuideContext* GuideContext = GuideContextWeak.Get())
118   Если (TSharedPtr<SAvaLevelViewportGuide> Guide = GuideContext->GuideWeak.Pin())
120     Возвращает Guide->GetGuideInfo().bLocked
124 Возвращает true
```

<a id="sym-833013"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410402

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 131 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410402()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [GetLockedState]
132 Возвращает !GetLockedState()
```

<a id="sym-833014"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410502

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 142 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410502(int32 InValue)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [SetOffset, SaveGuides]
143 Вызывает SetOffset(InValue)
144 Вызывает SaveGuides()
```

<a id="sym-833015"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410602

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 148 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410602(int32 InValue)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [SetOffset]
149 Вызывает SetOffset(InValue)
```

<a id="sym-833016"></a>

## UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410702

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 153 · function

```
UE::AvaViewport::Private::AddGuidePositionWidgetEntry::__anond787e3410702(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [SetOffset, SaveGuides]
154 Вызывает SetOffset(InValue)
155 Вызывает SaveGuides()
```

<a id="sym-833017"></a>

## UE::AvaViewport::Private::CreateGuideMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 166 · function

```
void UE::AvaViewport::Private::CreateGuideMenu(UToolMenu * InToolMenu)
```

AST · строки 166–193

```
168 Объявляет — UAvaLevelViewportGuideContext* Context = InToolMenu->FindContext<UAvaLevelViewportGuideContext>();
170 Если (!Context)
172   Завершает вызов без значения
175 Объявляет — TSharedPtr<SAvaLevelViewportGuide> Guide = Context->GuideWeak.Pin();
177 Если (!Guide.IsValid())
179   Завершает вызов без значения
182 Объявляет — const FAvaLevelViewportCommands& ViewportCommands = FAvaLevelViewportCommands::GetInternal();
184 Объявляет — FToolMenuSection& Section = InToolMenu->AddSection("Guide", LOCTEXT("GuideOptions", "Guide Options"));
185 Вызывает Section.AddMenuEntryWithCommandList(ViewportCommands.ToggleGuideEnabled, Guide->GetGetCommandList())
186 Вызывает Section.AddMenuEntryWithCommandList(ViewportCommands.ToggleGuideLocked, Guide->GetGetCommandList())
187 Вызывает Section.AddMenuEntryWithCommandList(ViewportCommands.RemoveGuide, Guide->GetGetCommandList())
189 Вызывает Section.AddDynamicEntry( "Position", FNewToolMenuSectionDelegate::CreateStatic(&AddGuidePositionWidgetEntry) )
```

<a id="sym-833018"></a>

## UE::AvaViewport::Private::RegisterGuideMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 195 · function

```
void UE::AvaViewport::Private::RegisterGuideMenu()
```

AST · строки 195–204

```
197 Если (UToolMenus::Get()->IsMenuRegistered(GuideMenuName))
199   Завершает вызов без значения
202 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(GuideMenuName);
203 Вызывает Menu->AddDynamicSection("Guide", FNewSectionConstructChoice(FNewToolMenuDelegate::CreateStatic(&CreateGuideMenu)))
```

<a id="sym-833019"></a>

## FAvaLevelViewportGuideDragDropOperation::FAvaLevelViewportGuideDragDropOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 207 · function

```
FAvaLevelViewportGuideDragDropOperation::FAvaLevelViewportGuideDragDropOperation(TSharedPtr<SAvaLevelViewportGuide> InGuide)
```

AST · строки 207–238

```
209 Записывает в GuideWeak значение InGuide
211 Если (InGuide.IsValid())
213   Если (TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = InGuide->GetViewportFrame())
215     Если (TSharedPtr<FAvaLevelViewportClient> ViewportClient = ViewportFrame->GetViewportClient())
217       Если (UAvaViewportSettings* AvaViewportSettings = GetMutableDefault<UAvaViewportSettings>())
219         Если (EnumHasAnyFlags(AvaViewportSettings->GetSnapState(), EAvaViewportSnapState::Global))
221           Записывает в SnapStateGuard значение MakeShared<TGuardValue<int32>>( AvaViewportSettings->SnapState, AvaViewportSettings->SnapState & ~static_cast<int32>(EAvaViewportSnapState::Screen) )
226           Записывает в SnapOperation значение ViewportClient->StartSnapOperation()
228           Если (SnapOperation.IsValid())
230             Вызывает SnapOperation->GenerateActorSnapPoints({}, {})
231             Вызывает SnapOperation->FinaliseSnapPoints()
```

<a id="sym-833020"></a>

## FAvaLevelViewportGuideDragDropOperation::~FAvaLevelViewportGuideDragDropOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 240 · function

```
FAvaLevelViewportGuideDragDropOperation::~FAvaLevelViewportGuideDragDropOperation()
```

AST · строки 240–248

```
242 Объявляет — TSharedPtr<SAvaLevelViewportGuide> Guide = GuideWeak.Pin();
244 Если (Guide.IsValid())
246   Вызывает Guide->DragEnd()
```

<a id="sym-833021"></a>

## FAvaLevelViewportGuideDragDropOperation::OnDragged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 250 · function

```
void FAvaLevelViewportGuideDragDropOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 250–258

```
252 Объявляет — TSharedPtr<SAvaLevelViewportGuide> Guide = GuideWeak.Pin();
254 Если (Guide.IsValid())
256   Вызывает Guide->DragUpdate()
```

<a id="sym-833022"></a>

## SAvaLevelViewportGuide::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 260 · function

```
void SAvaLevelViewportGuide::Construct(const FArguments & InArgs,TSharedPtr<SAvaLevelViewportFrame> InViewportFrame,int32 InIndex)
```

AST · строки 260–293

```
262 Вызывает check(InViewportFrame.IsValid())
264 Записывает в ViewportFrameWeak значение InViewportFrame
265 Записывает в Index значение InIndex
266 Записывает в Info.Orientation значение InArgs._Orientation
267 Записывает в Info.OffsetFraction значение InArgs._OffsetFraction
268 Записывает в Info.State значение InArgs._InitialState
269 Записывает в bBeingDragged значение false
270 Записывает в bDragRemove значение false
271 Записывает в LastMouseDownLocation значение FVector2f::ZeroVector
272 Записывает в LastClickTime значение FDateTime(0)
273 Записывает в LastClickLocation значение FVector2f::ZeroVector
275 Объявляет — using namespace UE::AvaViewport::Private;
277 Если (Info.Orientation == Orient_Horizontal)
279   Вызывает SBox::Construct(SBox::FArguments().Padding(FMargin(0.f, Padding, 0.f, Padding)))
281 Иначе
283   Вызывает SBox::Construct(SBox::FArguments().Padding(FMargin(Padding, 0.f, Padding, 0.f)))
286 Вызывает SetOnMouseButtonDown(FPointerEventHandler::CreateSP(this, &SAvaLevelViewportGuide::OnMouseButtonDown))
287 Вызывает SetOnMouseButtonUp(FPointerEventHandler::CreateSP(this, &SAvaLevelViewportGuide::OnMouseButtonUp))
289 Вызывает SetCursor(TAttribute<TOptional<EMouseCursor::Type>>::Create(TAttribute<TOptional<EMouseCursor::Type>>::FGetter::CreateSP( this, &SAvaLevelViewportGuide::GetCursor)))
292 Вызывает BindCommands()
```

<a id="sym-833023"></a>

## SAvaLevelViewportGuide::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 295 · function

```
FReply SAvaLevelViewportGuide::OnMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 295–351

```
297 Если (IAvalancheInteractiveToolsModule::Get().HasActiveTool())
299   Возвращает FReply::Unhandled()
302 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
304 Если (!FrameAndClient.IsValid() || FrameAndClient.ViewportClient->IsInGameView())
306   Возвращает FReply::Unhandled()
309 Если (PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
311   Если (PointerEvent.GetModifierKeys().IsShiftDown())
313     Если (Info.State == EAvaViewportGuideState::Disabled)
315       Записывает в Info.State значение EAvaViewportGuideState::Enabled
317     Иначе
319       Записывает в Info.State значение EAvaViewportGuideState::Disabled
322     Возвращает FReply::Handled()
325   Если (PointerEvent.GetModifierKeys().IsAltDown())
327     Записывает в Info.bLocked значение !Info.bLocked
328     Вызывает UpdateGuideData()
330     Возвращает FReply::Handled()
333   Если (!Info.bLocked)
335     Записывает в LastMouseDownLocation значение PointerEvent.GetLastScreenSpacePosition()
336     Вызывает DragStart()
338     Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
341   Возвращает FReply::Handled()
344 Если (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
346   Вызывает OpenRightClickMenu()
347   Возвращает FReply::Handled()
350 Возвращает FReply::Unhandled()
```

<a id="sym-833024"></a>

## SAvaLevelViewportGuide::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 353 · function

```
FReply SAvaLevelViewportGuide::OnMouseButtonUp(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 353–388

```
355 Если (IAvalancheInteractiveToolsModule::Get().HasActiveTool())
357   Возвращает FReply::Unhandled()
360 Объявляет — const FAvaLevelViewportGuideFrameClientAndWidget FrameClientAndWidget(ViewportFrameWeak);
362 Если (!FrameClientAndWidget.IsValid() || FrameClientAndWidget.ViewportClient->IsInGameView())
364   Возвращает FReply::Unhandled()
367 Вызывает DragEnd()
369 Объявляет — const FDateTime CurrentTime = FDateTime::Now();
371 Объявляет — using namespace UE::AvaViewport::Private;
373 Если ((PointerEvent.GetScreenSpacePosition() - LastMouseDownLocation).Size() < ClickMaxDistance)
375   Если ((CurrentTime - LastClickTime) < DoubleClickMaxDelay && (PointerEvent.GetScreenSpacePosition() - LastClickLocation).Size() < ClickMaxDistance)
378     Вызывает FrameClientAndWidget.ViewportWidget->RemoveGuide(SharedThis(this))
380   Иначе
382     Записывает в LastClickTime значение CurrentTime
383     Записывает в LastClickLocation значение PointerEvent.GetScreenSpacePosition()
387 Возвращает FReply::Handled()
```

<a id="sym-833025"></a>

## SAvaLevelViewportGuide::OnMouseMove

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 390 · function

```
FReply SAvaLevelViewportGuide::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 390–404

```
392 Если (IAvalancheInteractiveToolsModule::Get().HasActiveTool())
394   Вызывает DragEnd()
395   Возвращает FReply::Unhandled()
398 Если (bBeingDragged && DragUpdate())
400   Возвращает FReply::Handled()
403 Возвращает FReply::Unhandled()
```

<a id="sym-833026"></a>

## SAvaLevelViewportGuide::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 406 · function

```
FReply SAvaLevelViewportGuide::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 406–410

```
408 Объявляет — TSharedRef<FAvaLevelViewportGuideDragDropOperation> Operation = MakeShared<FAvaLevelViewportGuideDragDropOperation>(SharedThis(this));
409 Возвращает FReply::Handled().BeginDragDrop(Operation)
```

<a id="sym-833027"></a>

## SAvaLevelViewportGuide::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 412 · function

```
int32 SAvaLevelViewportGuide::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 412–482

```
416 Записывает в InLayerId значение SBox::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
418 Объявляет — const EVisibility GuideVisibility = GetGuideVisibility();
420 Если (GuideVisibility == EVisibility::Collapsed || GuideVisibility == EVisibility::Hidden)
422   Возвращает InLayerId
425 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
427 Если (!FrameAndClient.IsValid() || FrameAndClient.ViewportClient->IsInGameView())
429   Возвращает InLayerId
432 Объявляет — UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>();
434 Если (!AvaViewportSettings)
436   Возвращает InLayerId
439 Объявляет — const FLinearColor Color = GetColor();
440 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
442 Объявляет — TArray<FVector2f> LinePoints;
443 Вызывает LinePoints.SetNumUninitialized(2)
445 Выбор ветви — switch (Info.Orientation)
447   Ветка Orient_Horizontal
449     Объявляет — const float LocalOffset = LocalSize.Y * 0.5f;
450     Записывает в LinePoints[0] значение {0, LocalOffset}
451     Записывает в LinePoints[1] значение {LocalSize.X, LocalOffset}
452     Выходит из ближайшего цикла или switch — break;
455   Ветка Orient_Vertical
457     Объявляет — const float LocalOffset = LocalSize.X * 0.5f;
458     Записывает в LinePoints[0] значение {LocalOffset, 0}
459     Записывает в LinePoints[1] значение {LocalOffset, LocalSize.Y}
460     Выходит из ближайшего цикла или switch — break;
463   Ветка default
465     Возвращает InLayerId
468 Операция — ++InLayerId
470 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, Color, false, AvaViewportSettings->GuideThickness )
481 Возвращает InLayerId
```

<a id="sym-833028"></a>

## SAvaLevelViewportGuide::DragStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 484 · function

```
void SAvaLevelViewportGuide::DragStart()
```

AST · строки 484–488

```
486 Записывает в bBeingDragged значение true
487 Записывает в bDragRemove значение false
```

<a id="sym-833029"></a>

## SAvaLevelViewportGuide::DragUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 490 · function

```
bool SAvaLevelViewportGuide::DragUpdate()
```

AST · строки 490–548

```
492 Если (!bBeingDragged)
494   Возвращает false
497 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
499 Если (!FrameAndClient.IsValid())
501   Возвращает false
504 Объявляет — FVector2f MousePosition = FrameAndClient.ViewportClient->GetConstrainedZoomedViewportMousePosition();
505 Объявляет — FVector2f NewSlotPosition = FVector2f::ZeroVector;
507 Если (TSharedPtr<FAvaSnapOperation> SnapOperation = FrameAndClient.ViewportClient->GetSnapOperation())
509   Вызывает SnapOperation->SnapScreenLocation(MousePosition, Info.Orientation == EOrientation::Orient_Vertical, Info.Orientation == EOrientation::Orient_Horizontal)
512 Объявляет — using namespace UE::AvaViewport::Private;
514 Выбор ветви — switch (Info.Orientation)
516   Ветка Orient_Horizontal
517     Записывает в NewSlotPosition.Y значение MousePosition.Y
519     Записывает в bDragRemove значение NewSlotPosition.Y < 0 || NewSlotPosition.Y >= FrameAndClient.ViewportClient->GetCachedViewportSize().Y
521     Записывает в NewSlotPosition.Y значение FMath::Clamp( NewSlotPosition.Y, MinimumViewportEdgeDistance, FrameAndClient.ViewportClient->GetCachedViewportSize().Y - MinimumViewportEdgeDistance )
527     Записывает в Info.OffsetFraction значение NewSlotPosition.Y / FrameAndClient.ViewportClient->GetCachedViewportSize().Y
528     Выходит из ближайшего цикла или switch — break;
530   Ветка Orient_Vertical
531     Записывает в NewSlotPosition.X значение MousePosition.X
533     Записывает в bDragRemove значение NewSlotPosition.X < 0 || NewSlotPosition.X >= FrameAndClient.ViewportClient->GetCachedViewportSize().X
535     Записывает в NewSlotPosition.X значение FMath::Clamp( NewSlotPosition.X, MinimumViewportEdgeDistance, FrameAndClient.ViewportClient->GetCachedViewportSize().X - MinimumViewportEdgeDistance )
540     Записывает в Info.OffsetFraction значение NewSlotPosition.X / FrameAndClient.ViewportClient->GetCachedViewportSize().X
541     Выходит из ближайшего цикла или switch — break;
543   Ветка default
544     Выходит из ближайшего цикла или switch — break;
547 Возвращает true
```

<a id="sym-833030"></a>

## SAvaLevelViewportGuide::DragEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 550 · function

```
void SAvaLevelViewportGuide::DragEnd()
```

AST · строки 550–568

```
552 Записывает в bBeingDragged значение false
554 Если (bDragRemove)
556   Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
558   Если (FrameAndWidget.IsValid())
560     Вызывает FrameAndWidget.ViewportWidget->RemoveGuide(SharedThis(this))
563   Записывает в bDragRemove значение false
567 Вызывает UpdateGuideData()
```

<a id="sym-833031"></a>

## SAvaLevelViewportGuide::GetViewportFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 570 · function

```
TSharedPtr<SAvaLevelViewportFrame> SAvaLevelViewportGuide::GetViewportFrame() const
```

Возвращает результат ViewportFrameWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает ViewportFrameWeak.Pin()
```

<a id="sym-833032"></a>

## SAvaLevelViewportGuide::GetGetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 575 · function

```
TSharedPtr<FUICommandList> SAvaLevelViewportGuide::GetGetCommandList()
```

Возвращает результат CommandList.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает CommandList.ToSharedRef()
```

<a id="sym-833033"></a>

## SAvaLevelViewportGuide::GetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 580 · function

```
float SAvaLevelViewportGuide::GetOffset() const
```

AST · строки 580–595

```
582 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
584 Если (!FrameAndClient.IsValid())
586   Возвращает TNumericLimits<float>::Max()
589 Объявляет — const FVector2f ViewportSize = FrameAndClient.ViewportClient->GetCachedViewportSize();
591 Объявляет — float Offset = Info.Orientation == Orient_Horizontal ? ViewportSize.Y : ViewportSize.X;
592 Обновляет Offset операцией *= с Info.OffsetFraction
594 Возвращает Offset
```

<a id="sym-833034"></a>

## SAvaLevelViewportGuide::SetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 597 · function

```
bool SAvaLevelViewportGuide::SetOffset(float InOffset)
```

AST · строки 597–646

```
599 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
601 Если (!FrameAndClient.IsValid())
603   Возвращает false
606 Объявляет — const FVector2f ViewportSize = FrameAndClient.ViewportClient->GetCachedViewportSize();
607 Объявляет — float NewOffsetFraction;
609 Объявляет — using namespace UE::AvaViewport::Private;
611 Выбор ветви — switch (Info.Orientation)
613   Ветка Orient_Horizontal
614     Записывает в InOffset значение FMath::Clamp( InOffset, MinimumViewportEdgeDistance, ViewportSize.Y - MinimumViewportEdgeDistance )
620     Записывает в NewOffsetFraction значение InOffset / ViewportSize.Y
621     Выходит из ближайшего цикла или switch — break;
623   Ветка Orient_Vertical
624     Записывает в InOffset значение FMath::Clamp( InOffset, MinimumViewportEdgeDistance, ViewportSize.X - MinimumViewportEdgeDistance )
630     Записывает в NewOffsetFraction значение InOffset / ViewportSize.X
631     Выходит из ближайшего цикла или switch — break;
633   Ветка default
635     Возвращает false
638 Если (FMath::IsNearlyEqual(Info.OffsetFraction, NewOffsetFraction))
640   Возвращает false
643 Записывает в Info.OffsetFraction значение NewOffsetFraction
645 Возвращает true
```

<a id="sym-833035"></a>

## SAvaLevelViewportGuide::GetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 648 · function

```
FVector2D SAvaLevelViewportGuide::GetSize() const
```

AST · строки 648–673

```
650 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
652 Если (!FrameAndClient.IsValid())
654   Возвращает FVector2D::ZeroVector
657 Объявляет — const FVector2f ViewportSize = FrameAndClient.ViewportClient->GetCachedViewportSize();
659 Объявляет — using namespace UE::AvaViewport::Private;
661 Выбор ветви — switch (Info.Orientation)
663   Ветка Orient_Horizontal
664     Возвращает FVector2D(ViewportSize.X, 1.0 + Padding * 2.0)
666   Ветка Orient_Vertical
667     Возвращает FVector2D(1.0 + Padding * 2.0, ViewportSize.Y)
669   Ветка default
671     Возвращает FVector2D::ZeroVector
```

<a id="sym-833036"></a>

## SAvaLevelViewportGuide::GetPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 675 · function

```
FVector2D SAvaLevelViewportGuide::GetPosition() const
```

AST · строки 675–704

```
677 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
679 Если (!FrameAndClient.IsValid())
681   Возвращает FVector2D::ZeroVector
684 Объявляет — const FAvaVisibleArea VisibleArea = FrameAndClient.ViewportClient->GetZoomedVisibleArea();
685 Объявляет — const FVector2f Offset = FrameAndClient.ViewportClient->GetCachedViewportOffset();
686 Объявляет — FVector2f GuidePosition;
688 Объявляет — using namespace UE::AvaViewport::Private;
690 Если (Info.Orientation == Orient_Horizontal)
692   Записывает в GuidePosition значение VisibleArea.GetVisiblePosition(FVector2f(0.f, GetOffset()))
693   Записывает в GuidePosition.X значение 0.f
694   Обновляет GuidePosition.Y операцией -= с Padding
696 Иначе
698   Записывает в GuidePosition значение VisibleArea.GetVisiblePosition(FVector2f(GetOffset(), 0.f))
699   Записывает в GuidePosition.Y значение 0.f
700   Обновляет GuidePosition.X операцией -= с Padding
703 Возвращает static_cast<FVector2D>(GuidePosition + Offset)
```

<a id="sym-833037"></a>

## SAvaLevelViewportGuide::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 706 · function

```
FLinearColor SAvaLevelViewportGuide::GetColor() const
```

AST · строки 706–738

```
708 Объявляет — UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>();
710 Если (!AvaViewportSettings)
712   Возвращает FLinearColor::Black
715 Если (bBeingDragged)
717   Возвращает AvaViewportSettings->DraggedGuideColor
720 Выбор ветви — switch (Info.State)
722   Ветка EAvaViewportGuideState::Disabled
723     Возвращает Info.bLocked ? AvaViewportSettings->DisabledLockedGuideColor : AvaViewportSettings->DisabledGuideColor
727   Ветка EAvaViewportGuideState::Enabled
728     Возвращает Info.bLocked ? AvaViewportSettings->EnabledLockedGuideColor : AvaViewportSettings->EnabledGuideColor
732   Ветка EAvaViewportGuideState::SnappedTo
733     Возвращает AvaViewportSettings->SnappedToGuideColor
735   Ветка default
736     Возвращает AvaViewportSettings->EnabledGuideColor
```

<a id="sym-833038"></a>

## SAvaLevelViewportGuide::GetGuideVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 740 · function

```
EVisibility SAvaLevelViewportGuide::GetGuideVisibility() const
```

AST · строки 740–779

```
742 Если (bDragRemove)
744   Возвращает EVisibility::Hidden
747 Объявляет — const float Position = GetOffset();
749 Если (Position < 0)
751   Возвращает EVisibility::Collapsed
754 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
756 Если (!FrameAndClient.IsValid())
758   Возвращает EVisibility::Collapsed
761 Объявляет — const FAvaVisibleArea VisibleArea = FrameAndClient.ViewportClient->GetZoomedVisibleArea();
763 Если (Info.Orientation == Orient_Horizontal)
765   Если (Position < VisibleArea.Offset.Y || Position >= VisibleArea.Offset.Y + VisibleArea.VisibleSize.Y)
767     Возвращает EVisibility::Collapsed
770 Иначе
772   Если (Position < VisibleArea.Offset.X || Position >= VisibleArea.Offset.X + VisibleArea.VisibleSize.X)
774     Возвращает EVisibility::Collapsed
778 Возвращает EVisibility::Visible
```

<a id="sym-833039"></a>

## SAvaLevelViewportGuide::GetCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 781 · function

```
TOptional<EMouseCursor::Type> SAvaLevelViewportGuide::GetCursor() const
```

AST · строки 781–804

```
783 Если (IAvalancheInteractiveToolsModule::Get().HasActiveTool())
785   Возвращает EMouseCursor::Crosshairs
788 Если (Info.bLocked)
790   Возвращает EMouseCursor::Default
793 Выбор ветви — switch (Info.Orientation)
795   Ветка Orient_Horizontal
796     Возвращает EMouseCursor::ResizeUpDown
798   Ветка Orient_Vertical
799     Возвращает EMouseCursor::ResizeLeftRight
801   Ветка default
802     Возвращает EMouseCursor::Crosshairs
```

<a id="sym-833040"></a>

## SAvaLevelViewportGuide::UpdateGuideData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 806 · function

```
void SAvaLevelViewportGuide::UpdateGuideData() const
```

AST · строки 806–816

```
808 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
810 Если (!FrameAndWidget.IsValid())
812   Завершает вызов без значения
815 Вызывает FrameAndWidget.ViewportWidget->SaveGuides()
```

<a id="sym-833041"></a>

## SAvaLevelViewportGuide::OpenRightClickMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 818 · function

```
void SAvaLevelViewportGuide::OpenRightClickMenu()
```

AST · строки 818–838

```
820 Объявляет — using namespace UE::AvaViewport::Private;
822 Вызывает RegisterGuideMenu()
824 Объявляет — TSharedRef<SAvaLevelViewportGuide> This = SharedThis(this);
826 Объявляет — UAvaLevelViewportGuideContext* GuideContext = NewObject<UAvaLevelViewportGuideContext>(GetTransientPackage());
827 Записывает в GuideContext->GuideWeak значение This
829 Объявляет — FToolMenuContext MenuContext(GuideContext);
831 Вызывает FSlateApplication::Get().PushMenu( This, FWidgetPath(), UToolMenus::Get()->GenerateWidget(GuideMenuName, GuideContext), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu )
```

<a id="sym-833042"></a>

## SAvaLevelViewportGuide::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 840 · function

```
void SAvaLevelViewportGuide::BindCommands()
```

AST · строки 840–864

```
842 Объявляет — const FAvaLevelViewportCommands& ViewportCommands = FAvaLevelViewportCommands::GetInternal();
844 Записывает в CommandList значение MakeShared<FUICommandList>()
846 Вызывает CommandList->MapAction( ViewportCommands.ToggleGuideEnabled, FExecuteAction::CreateSP(this, &SAvaLevelViewportGuide::ToggleEnabled), FCanExecuteAction::CreateSP(this, &SAvaLevelViewportGuide::CanToggleEnable), FGetActionCheckState::CreateSP(this, &SAvaLevelViewportGuide::GetEnabledCheckState) )
853 Вызывает CommandList->MapAction( ViewportCommands.ToggleGuideLocked, FExecuteAction::CreateSP(this, &SAvaLevelViewportGuide::ToggleLocked), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SAvaLevelViewportGuide::GetLockedCheckState) )
860 Вызывает CommandList->MapAction( ViewportCommands.RemoveGuide, FExecuteAction::CreateSP(this, &SAvaLevelViewportGuide::RemoveGuide) )
```

<a id="sym-833043"></a>

## SAvaLevelViewportGuide::GetEnabledCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 866 · function

```
ECheckBoxState SAvaLevelViewportGuide::GetEnabledCheckState() const
```

AST · строки 866–871

```
868 Возвращает Info.State == EAvaViewportGuideState::Disabled ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-833044"></a>

## SAvaLevelViewportGuide::CanToggleEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 873 · function

```
bool SAvaLevelViewportGuide::CanToggleEnable() const
```

Результат определяет оператор != для левого операнда Info.State и правого операнда EAvaViewportGuideState::SnappedTo.

AST · строки 873–876

```
875 Возвращает Info.State != EAvaViewportGuideState::SnappedTo
```

<a id="sym-833045"></a>

## SAvaLevelViewportGuide::ToggleEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 878 · function

```
void SAvaLevelViewportGuide::ToggleEnabled()
```

AST · строки 878–895

```
880 Выбор ветви — switch (Info.State)
882   Ветка default
883   Ветка EAvaViewportGuideState::SnappedTo
885     Выходит из ближайшего цикла или switch — break;
887   Ветка EAvaViewportGuideState::Disabled
888     Вызывает SetState(EAvaViewportGuideState::Enabled)
889     Выходит из ближайшего цикла или switch — break;
891   Ветка EAvaViewportGuideState::Enabled
892     Вызывает SetState(EAvaViewportGuideState::Disabled)
893     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-833046"></a>

## SAvaLevelViewportGuide::SetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 897 · function

```
void SAvaLevelViewportGuide::SetState(EAvaViewportGuideState InNewState,bool bInSaveGuides)
```

AST · строки 897–921

```
899 Записывает в Info.State значение InNewState
901 Если (!bInSaveGuides)
903   Завершает вызов без значения
906 Объявляет — TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = GetViewportFrame();
908 Если (!ViewportFrame.IsValid())
910   Завершает вызов без значения
913 Объявляет — TSharedPtr<SAvaLevelViewport> ViewportWidget = ViewportFrame->GetViewportWidget();
915 Если (!ViewportWidget.IsValid())
917   Завершает вызов без значения
920 Вызывает ViewportWidget->SaveGuides()
```

<a id="sym-833047"></a>

## SAvaLevelViewportGuide::GetLockedCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 923 · function

```
ECheckBoxState SAvaLevelViewportGuide::GetLockedCheckState() const
```

Выбирает возвращаемое выражение по условию Info.bLocked. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 923–928

```
925 Возвращает Info.bLocked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-833048"></a>

## SAvaLevelViewportGuide::ToggleLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 930 · function

```
void SAvaLevelViewportGuide::ToggleLocked()
```

Передаёт управление SetLocked с аргументами !Info.bLocked. Сам вызов записан как отдельная инструкция.

AST · строки 930–933

```
932 Вызывает SetLocked(!Info.bLocked)
```

<a id="sym-833049"></a>

## SAvaLevelViewportGuide::RemoveGuide

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.cpp, строка 935 · function

```
void SAvaLevelViewportGuide::RemoveGuide()
```

AST · строки 935–945

```
937 Объявляет — const FAvaLevelViewportGuideFrameClientAndWidget FrameClientAndWidget(ViewportFrameWeak);
939 Если (!FrameClientAndWidget.IsValid())
941   Завершает вызов без значения
944 Вызывает FrameClientAndWidget.ViewportWidget->RemoveGuide(SharedThis(this))
```

<a id="sym-833050"></a>

## FAvaLevelViewportGuideDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 29 · prototype

```
FAvaLevelViewportGuideDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FAvaLevelViewportGuideDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-833051"></a>

## FAvaLevelViewportGuideDragDropOperation::OnDragged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 35 · prototype

```
void FAvaLevelViewportGuideDragDropOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833021)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-833052"></a>

## FAvaLevelViewportGuideDragDropOperation::GetSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 38 · function

```
TSharedPtr<FAvaSnapOperation> FAvaLevelViewportGuideDragDropOperation::GetSnapOperation() const
```

AST · строки 38–38

```
38 Возвращает SnapOperation
```

<a id="sym-833053"></a>

## SAvaLevelViewportGuide::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 49 · function

```
SAvaLevelViewportGuide::SLATE_BEGIN_ARGS(SAvaLevelViewportGuide)
```

AST · строки 49–53

```
50 Инициализирует — : _Orientation(EOrientation::Orient_Horizontal) , _OffsetFraction(0.5f) , _InitialState(EAvaViewportGuideState::Enabled)
53 Пустое тело функции.
```

<a id="sym-833054"></a>

## SAvaLevelViewportGuide::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 54 · prototype

```
SAvaLevelViewportGuide::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-833055"></a>

## SAvaLevelViewportGuide::GetGuideInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 61 · function

```
const FAvaViewportGuideInfo & SAvaLevelViewportGuide::GetGuideInfo() const
```

Границы Ctags · строки 61–61

```
61 Возвращает Info
```

<a id="sym-833056"></a>

## SAvaLevelViewportGuide::SetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 62 · prototype

```
void SAvaLevelViewportGuide::SetState(EAvaViewportGuideState InNewState,bool bInSaveGuides=true)
```

[Разбор связанной реализации](symbols-0834.md#sym-833046)

<a id="sym-833057"></a>

## SAvaLevelViewportGuide::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 63 · function

```
void SAvaLevelViewportGuide::SetLocked(bool bInLocked)
```

Выполняет присваивание Info.bLocked из bInLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Info.bLocked значение bInLocked
```

<a id="sym-833058"></a>

## SAvaLevelViewportGuide::IsBeingDragged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 64 · function

```
bool SAvaLevelViewportGuide::IsBeingDragged() const
```

AST · строки 64–64

```
64 Возвращает bBeingDragged
```

<a id="sym-833059"></a>

## SAvaLevelViewportGuide::GetGuideVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 65 · prototype

```
EVisibility SAvaLevelViewportGuide::GetGuideVisibility() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833038)

<a id="sym-833060"></a>

## SAvaLevelViewportGuide::GetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 66 · prototype

```
float SAvaLevelViewportGuide::GetOffset() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833033)

<a id="sym-833061"></a>

## SAvaLevelViewportGuide::SetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 67 · prototype

```
bool SAvaLevelViewportGuide::SetOffset(float InOffset)
```

[Разбор связанной реализации](symbols-0834.md#sym-833034)

<a id="sym-833062"></a>

## SAvaLevelViewportGuide::GetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 68 · prototype

```
FVector2D SAvaLevelViewportGuide::GetSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833035)

<a id="sym-833063"></a>

## SAvaLevelViewportGuide::GetPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 69 · prototype

```
FVector2D SAvaLevelViewportGuide::GetPosition() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833036)

<a id="sym-833064"></a>

## SAvaLevelViewportGuide::SetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 70 · function

```
void SAvaLevelViewportGuide::SetIndex(int32 InNewIndex)
```

Выполняет присваивание Index из InNewIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в Index значение InNewIndex
```

<a id="sym-833065"></a>

## SAvaLevelViewportGuide::DragStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 72 · prototype

```
void SAvaLevelViewportGuide::DragStart()
```

[Разбор связанной реализации](symbols-0834.md#sym-833028)

<a id="sym-833066"></a>

## SAvaLevelViewportGuide::DragUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 73 · prototype

```
bool SAvaLevelViewportGuide::DragUpdate()
```

[Разбор связанной реализации](symbols-0834.md#sym-833029)

<a id="sym-833067"></a>

## SAvaLevelViewportGuide::DragEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 74 · prototype

```
void SAvaLevelViewportGuide::DragEnd()
```

[Разбор связанной реализации](symbols-0834.md#sym-833030)

<a id="sym-833068"></a>

## SAvaLevelViewportGuide::GetViewportFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 76 · prototype

```
TSharedPtr<SAvaLevelViewportFrame> SAvaLevelViewportGuide::GetViewportFrame() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833031)

<a id="sym-833069"></a>

## SAvaLevelViewportGuide::GetGetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 78 · prototype

```
TSharedPtr<FUICommandList> SAvaLevelViewportGuide::GetGetCommandList()
```

[Разбор связанной реализации](symbols-0834.md#sym-833032)

<a id="sym-833070"></a>

## SAvaLevelViewportGuide::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 81 · prototype

```
FReply SAvaLevelViewportGuide::OnMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833023)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833071"></a>

## SAvaLevelViewportGuide::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 82 · prototype

```
FReply SAvaLevelViewportGuide::OnMouseButtonUp(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833024)

<a id="sym-833072"></a>

## SAvaLevelViewportGuide::OnMouseMove

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 83 · prototype

```
FReply SAvaLevelViewportGuide::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833025)

<a id="sym-833073"></a>

## SAvaLevelViewportGuide::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 84 · prototype

```
FReply SAvaLevelViewportGuide::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833026)

<a id="sym-833074"></a>

## SAvaLevelViewportGuide::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 85 · prototype

```
int32 SAvaLevelViewportGuide::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833027)

<a id="sym-833075"></a>

## SAvaLevelViewportGuide::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 100 · prototype

```
FLinearColor SAvaLevelViewportGuide::GetColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833037)

<a id="sym-833076"></a>

## SAvaLevelViewportGuide::GetCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 103 · prototype

```
TOptional<EMouseCursor::Type> SAvaLevelViewportGuide::GetCursor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833039)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833077"></a>

## SAvaLevelViewportGuide::UpdateGuideData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 106 · prototype

```
void SAvaLevelViewportGuide::UpdateGuideData() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833040)

<a id="sym-833078"></a>

## SAvaLevelViewportGuide::OpenRightClickMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 108 · prototype

```
void SAvaLevelViewportGuide::OpenRightClickMenu()
```

[Разбор связанной реализации](symbols-0834.md#sym-833041)

<a id="sym-833079"></a>

## SAvaLevelViewportGuide::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 110 · prototype

```
void SAvaLevelViewportGuide::BindCommands()
```

[Разбор связанной реализации](symbols-0834.md#sym-833042)

<a id="sym-833080"></a>

## SAvaLevelViewportGuide::GetEnabledCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 112 · prototype

```
ECheckBoxState SAvaLevelViewportGuide::GetEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833043)

<a id="sym-833081"></a>

## SAvaLevelViewportGuide::CanToggleEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 113 · prototype

```
bool SAvaLevelViewportGuide::CanToggleEnable() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833044)

<a id="sym-833082"></a>

## SAvaLevelViewportGuide::ToggleEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 114 · prototype

```
void SAvaLevelViewportGuide::ToggleEnabled()
```

[Разбор связанной реализации](symbols-0834.md#sym-833045)

<a id="sym-833083"></a>

## SAvaLevelViewportGuide::GetLockedCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 116 · prototype

```
ECheckBoxState SAvaLevelViewportGuide::GetLockedCheckState() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833047)

<a id="sym-833084"></a>

## SAvaLevelViewportGuide::ToggleLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 117 · prototype

```
void SAvaLevelViewportGuide::ToggleLocked()
```

[Разбор связанной реализации](symbols-0834.md#sym-833048)

<a id="sym-833085"></a>

## SAvaLevelViewportGuide::RemoveGuide

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportGuide.h, строка 119 · prototype

```
void SAvaLevelViewportGuide::RemoveGuide()
```

[Разбор связанной реализации](symbols-0834.md#sym-833049)

<a id="sym-833086"></a>

## SAvaLevelViewportPixelGrid::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.cpp, строка 8 · function

```
void SAvaLevelViewportPixelGrid::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 8–12

```
10 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
11 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-833087"></a>

## SAvaLevelViewportPixelGrid::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.cpp, строка 14 · function

```
int32 SAvaLevelViewportPixelGrid::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 14–33

```
18 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
20 Объявляет — TSharedPtr<FAvaLevelViewportClient> ViewportClient = AvaLevelViewportClientWeak.Pin();
22 Если (!ViewportClient.IsValid() || ViewportClient->IsInGameView())
24   Возвращает InLayerId
27 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
29   Вызывает DrawGrid(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, AvaViewportSettings->PixelGridColor, 1.f)
32 Возвращает InLayerId
```

<a id="sym-833088"></a>

## SAvaLevelViewportPixelGrid::DrawGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.cpp, строка 35 · function

```
void SAvaLevelViewportPixelGrid::DrawGrid(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FLinearColor & InGridColor,const float InGridThickness) const
```

AST · строки 35–134

```
39 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
41 Если (!AvaLevelViewportClient.IsValid())
43   Завершает вызов без значения
46 Объявляет — const FAvaVisibleArea VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
47 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
48 Объявляет — const FVector2f Offset = (LocalSize - VisibleArea.AbsoluteSize) * 0.5f;
49 Объявляет — const float GridSeparation = 1.f / VisibleArea.GetVisibleAreaFraction();
51 Если (GridSeparation < 6)
53   Завершает вызов без значения
56 Операция — ++InOutLayerId
58 Объявляет — auto DrawLine = [&InAllottedGeometry, &OutDrawElements, InOutLayerId, &InGridColor, InGridThickness, &VisibleArea](const FVector2f& InStart, const FVector2f& InEnd) { const TArray<FVector2f> LinePoints = {InStart, InEnd}; FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InGridColor, false, InGridThickness ); };
74 Объявляет — FVector2f TopLeftCornerVisible = VisibleArea.GetVisiblePosition({ FMath::Floor(VisibleArea.Offset.X + 1.f), FMath::Floor(VisibleArea.Offset.Y + 1.f) });
80 Цикл — for (float GridVerticalPosition = TopLeftCornerVisible.Y + Offset.Y; GridVerticalPosition > 0; GridVerticalPosition -= GridSeparation)
82   Если (GridVerticalPosition >= LocalSize.Y)
84     Переходит к следующей итерации — continue;
87   Вызывает DrawLine( {0, GridVerticalPosition}, {LocalSize.X, GridVerticalPosition} )
94 Цикл — for (float GridVerticalPosition = TopLeftCornerVisible.Y + Offset.Y + GridSeparation; GridVerticalPosition < LocalSize.Y; GridVerticalPosition += GridSeparation)
96   Если (GridVerticalPosition <= 0)
98     Переходит к следующей итерации — continue;
101   Вызывает DrawLine( {0, GridVerticalPosition}, {LocalSize.X, GridVerticalPosition} )
108 Цикл — for (float GridHorizontalPosition = TopLeftCornerVisible.X + Offset.X; GridHorizontalPosition > 0; GridHorizontalPosition -= GridSeparation)
110   Если (GridHorizontalPosition >= LocalSize.X)
112     Переходит к следующей итерации — continue;
115   Вызывает DrawLine( {GridHorizontalPosition, 0}, {GridHorizontalPosition, LocalSize.Y} )
122 Цикл — for (float GridHorizontalPosition = TopLeftCornerVisible.X + Offset.X + GridSeparation; GridHorizontalPosition < LocalSize.X; GridHorizontalPosition += GridSeparation)
124   Если (GridHorizontalPosition <= 0)
126     Переходит к следующей итерации — continue;
129   Вызывает DrawLine( {GridHorizontalPosition, 0}, {GridHorizontalPosition, LocalSize.Y} )
```

<a id="sym-833089"></a>

## SAvaLevelViewportPixelGrid::DrawGrid::__anon5a2ddbfb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.cpp, строка 59 · function

```
SAvaLevelViewportPixelGrid::DrawGrid::__anon5a2ddbfb0102(const FVector2f& InStart, const FVector2f& InEnd)
```

Лямбда AST · строки 59–72

```
58 Захват лямбды — [&InAllottedGeometry, &OutDrawElements, InOutLayerId, &InGridColor, InGridThickness, &VisibleArea]
60 Объявляет — const TArray<FVector2f> LinePoints = {InStart, InEnd};
62 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InGridColor, false, InGridThickness )
```

<a id="sym-833090"></a>

## SAvaLevelViewportPixelGrid::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.h, строка 13 · function

```
SAvaLevelViewportPixelGrid::SLATE_BEGIN_ARGS(SAvaLevelViewportPixelGrid)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-833091"></a>

## SAvaLevelViewportPixelGrid::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.h, строка 15 · prototype

```
SAvaLevelViewportPixelGrid::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833092"></a>

## SAvaLevelViewportPixelGrid::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.h, строка 20 · prototype

```
int32 SAvaLevelViewportPixelGrid::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833087)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833093"></a>

## SAvaLevelViewportPixelGrid::DrawGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportPixelGrid.h, строка 27 · prototype

```
void SAvaLevelViewportPixelGrid::DrawGrid(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FLinearColor & InGridColor,const float InGridThickness) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833088)

<a id="sym-833094"></a>

## SAvaLevelViewportRuler::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.cpp, строка 13 · function

```
void SAvaLevelViewportRuler::Construct(const FArguments & InArgs,TSharedPtr<SAvaLevelViewportFrame> InViewportFrame)
```

AST · строки 13–22

```
15 Записывает в ViewportFrameWeak значение InViewportFrame
16 Записывает в AccessibleOrientation значение InArgs._Orientation
18 Вызывает SRuler::Construct( SRuler::FArguments() .Orientation(AccessibleOrientation) )
```

<a id="sym-833095"></a>

## SAvaLevelViewportRuler::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.cpp, строка 24 · function

```
FReply SAvaLevelViewportRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 24–36

```
26 Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
28   Если (AvaViewportSettings->bEnableViewportOverlay && AvaViewportSettings->bGuidesEnabled && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
31     Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
35 Возвращает FReply::Unhandled()
```

<a id="sym-833096"></a>

## SAvaLevelViewportRuler::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.cpp, строка 38 · function

```
FReply SAvaLevelViewportRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FReply::Handled()
```

<a id="sym-833097"></a>

## SAvaLevelViewportRuler::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.cpp, строка 43 · function

```
FReply SAvaLevelViewportRuler::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 43–70

```
45 Если (!MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
47   Возвращает FReply::Unhandled()
50 Объявляет — TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = ViewportFrameWeak.Pin();
52 Если (!ViewportFrame.IsValid())
54   Возвращает FReply::Unhandled()
57 Объявляет — TSharedPtr<SAvaLevelViewport> ViewportWidget = ViewportFrame->GetViewportWidget();
59 Если (!ViewportWidget.IsValid())
61   Возвращает FReply::Unhandled()
64 Объявляет — TSharedPtr<SAvaLevelViewportGuide> NewGuide = ViewportWidget->AddGuide(AccessibleOrientation, 0.f);
65 Вызывает NewGuide->DragStart()
66 Вызывает NewGuide->DragUpdate()
68 Объявляет — TSharedRef<FAvaLevelViewportGuideDragDropOperation> Operation = MakeShared<FAvaLevelViewportGuideDragDropOperation>(NewGuide);
69 Возвращает FReply::Handled().BeginDragDrop(Operation)
```

<a id="sym-833098"></a>

## SAvaLevelViewportRuler::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.cpp, строка 72 · function

```
int32 SAvaLevelViewportRuler::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 72–138

```
75 Если (InAllottedGeometry.Size.X < 0 || InAllottedGeometry.Size.Y < 0)
77   Возвращает InLayerId
80 Записывает в InLayerId значение SRuler::OnPaint(InArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
82 Если (TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = ViewportFrameWeak.Pin())
84   Объявляет — const FAvaVisibleArea& VisibleArea = ViewportFrame->GetViewportClient()->GetZoomedVisibleArea();
86   Если (VisibleArea.IsValid() && VisibleArea.IsZoomedView())
88     Объявляет — static const FLinearColor BarColor = FStyleColors::AccentBlue.GetSpecifiedColor();
89     Объявляет — static constexpr float BarThickness = 2.f;
91     Объявляет — TArray<FVector2f> LinePoints;
92     Вызывает LinePoints.Reserve(2)
94     Выбор ветви — switch (AccessibleOrientation)
96       Ветка EOrientation::Orient_Horizontal
98         Объявляет — const float TotalWidth = InAllottedGeometry.GetLocalSize().X;
99         Объявляет — const float Width = FMath::RoundToFloat(FMath::Max(1.f, TotalWidth * VisibleArea.GetVisibleAreaFraction() - BarThickness));
100         Объявляет — const float StartX = FMath::RoundToFloat(VisibleArea.Offset.X / VisibleArea.AbsoluteSize.X * TotalWidth - BarThickness * 0.5f);
101         Объявляет — const float StartY = FMath::RoundToFloat(BarThickness * 0.5f);
102         Вызывает LinePoints.Add({StartX, StartY})
103         Вызывает LinePoints.Add({StartX + Width, StartY})
104         Выходит из ближайшего цикла или switch — break;
107       Ветка EOrientation::Orient_Vertical
109         Объявляет — const float TotalHeight = InAllottedGeometry.GetLocalSize().Y;
110         Объявляет — const float Height = FMath::RoundToFloat(FMath::Max(1.f, TotalHeight * VisibleArea.GetVisibleAreaFraction() - BarThickness));
111         Объявляет — const float StartY = FMath::RoundToFloat(VisibleArea.Offset.Y / VisibleArea.AbsoluteSize.Y * TotalHeight - BarThickness * 0.5f);
112         Объявляет — const float StartX = FMath::RoundToFloat(BarThickness * 0.5f);
113         Вызывает LinePoints.Add({StartX, StartY})
114         Вызывает LinePoints.Add({StartX, StartY + Height})
115         Выходит из ближайшего цикла или switch — break;
118       Ветка default
119         Возвращает InLayerId
122     Операция — ++InLayerId
124     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, BarColor, false, BarThickness )
137 Возвращает InLayerId
```

<a id="sym-833099"></a>

## SAvaLevelViewportRuler::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 12 · function

```
SAvaLevelViewportRuler::SLATE_BEGIN_ARGS(SAvaLevelViewportRuler)
```

AST · строки 12–16

```
13 Инициализирует — : _Orientation(Orient_Horizontal)
15 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-833100"></a>

## SAvaLevelViewportRuler::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 17 · prototype

```
SAvaLevelViewportRuler::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-833101"></a>

## SAvaLevelViewportRuler::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 23 · prototype

```
FReply SAvaLevelViewportRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833095)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833102"></a>

## SAvaLevelViewportRuler::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 24 · prototype

```
FReply SAvaLevelViewportRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833096)

<a id="sym-833103"></a>

## SAvaLevelViewportRuler::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 25 · prototype

```
FReply SAvaLevelViewportRuler::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833097)

<a id="sym-833104"></a>

## SAvaLevelViewportRuler::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportRuler.h, строка 26 · prototype

```
int32 SAvaLevelViewportRuler::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833098)

<a id="sym-833105"></a>

## SAvaLevelViewportSafeFrames::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.cpp, строка 8 · function

```
void SAvaLevelViewportSafeFrames::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 8–12

```
10 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
11 Вызывает SetVisibility(EVisibility::Collapsed)
```

<a id="sym-833106"></a>

## SAvaLevelViewportSafeFrames::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.cpp, строка 14 · function

```
int32 SAvaLevelViewportSafeFrames::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 14–41

```
18 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
20 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
22   Если (AvaViewportSettings->SafeFrames.IsEmpty() == false)
24     Если (TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin())
26       Если (!AvaLevelViewportClient->IsInGameView())
28         Операция — ++InLayerId
30         Перебор — for (const FAvaLevelViewportSafeFrame& SafeFrame : AvaViewportSettings->SafeFrames)
32           Вызывает DrawSafeFrame(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, SafeFrame.ScreenPercentage, SafeFrame.Color, SafeFrame.Thickness)
40 Возвращает InLayerId
```

<a id="sym-833107"></a>

## SAvaLevelViewportSafeFrames::DrawSafeFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.cpp, строка 43 · function

```
void SAvaLevelViewportSafeFrames::DrawSafeFrame(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InScreenPercentage,const FLinearColor & InLineColor,const float InLineThickness) const
```

AST · строки 43–87

```
47 Если (InScreenPercentage <= 0 || InScreenPercentage > 300)
49   Завершает вызов без значения
52 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
54 Если (!AvaLevelViewportClient.IsValid())
56   Завершает вызов без значения
59 Объявляет — const FAvaVisibleArea& VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
61 Если (!VisibleArea.IsValid())
63   Завершает вызов без значения
66 Объявляет — const FVector2f Offset = AvaLevelViewportClient->GetCachedViewportOffset();
67 Объявляет — const FVector2f Border = VisibleArea.AbsoluteSize * (100.f - InScreenPercentage) * 0.01f * 0.5f;
69 Объявляет — const TArray<FVector2f> LinePoints = { VisibleArea.GetVisiblePosition(Border) + Offset, VisibleArea.GetVisiblePosition(FVector2f(VisibleArea.AbsoluteSize.X - Border.X, Border.Y)) + Offset, VisibleArea.GetVisiblePosition(VisibleArea.AbsoluteSize - Border) + Offset, VisibleArea.GetVisiblePosition(FVector2f(Border.X, VisibleArea.AbsoluteSize.Y - Border.Y)) + Offset, VisibleArea.GetVisiblePosition(Border) + Offset };
77 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InLineColor, false, InLineThickness )
```

<a id="sym-833108"></a>

## SAvaLevelViewportSafeFrames::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.h, строка 13 · function

```
SAvaLevelViewportSafeFrames::SLATE_BEGIN_ARGS(SAvaLevelViewportSafeFrames)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-833109"></a>

## SAvaLevelViewportSafeFrames::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.h, строка 15 · prototype

```
SAvaLevelViewportSafeFrames::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833110"></a>

## SAvaLevelViewportSafeFrames::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.h, строка 20 · prototype

```
int32 SAvaLevelViewportSafeFrames::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833106)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833111"></a>

## SAvaLevelViewportSafeFrames::DrawSafeFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSafeFrames.h, строка 27 · prototype

```
void SAvaLevelViewportSafeFrames::DrawSafeFrame(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InScreenPercentage,const FLinearColor & InLineColor,const float InLineThickness) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833107)

<a id="sym-833112"></a>

## SAvaLevelViewportScreenGrid::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.cpp, строка 8 · function

```
void SAvaLevelViewportScreenGrid::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 8–12

```
10 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
11 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-833113"></a>

## SAvaLevelViewportScreenGrid::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.cpp, строка 14 · function

```
int32 SAvaLevelViewportScreenGrid::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 14–37

```
18 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
20 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
22   Если (TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin())
24     Если (!AvaLevelViewportClient->IsInGameView() && (AvaViewportSettings->bGridAlwaysVisible || AvaLevelViewportClient->GetSnapOperation().IsValid()))
27       Если (AvaViewportSettings->GridSize >= 1)
29         Вызывает DrawGrid(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, AvaViewportSettings->GridSize, AvaViewportSettings->GridColor, AvaViewportSettings->GridThickness)
36 Возвращает InLayerId
```

<a id="sym-833114"></a>

## SAvaLevelViewportScreenGrid::DrawGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.cpp, строка 39 · function

```
void SAvaLevelViewportScreenGrid::DrawGrid(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InGridSizeSeparation,const FLinearColor & InGridColor,const float InGridThickness) const
```

AST · строки 39–157

```
43 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
45 Если (!AvaLevelViewportClient.IsValid())
47   Завершает вызов без значения
50 Операция — ++InOutLayerId
52 Объявляет — const FAvaVisibleArea VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
53 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
54 Объявляет — const FVector2f Offset = (LocalSize - VisibleArea.AbsoluteSize) * 0.5f;
55 Объявляет — const float GridSeparation = InGridSizeSeparation / VisibleArea.GetVisibleAreaFraction();
57 Объявляет — const FVector2f MidPointAbsolute = VisibleArea.AbsoluteSize * 0.5f;
58 Объявляет — const FVector2f MidPointVisible = VisibleArea.GetVisiblePosition(MidPointAbsolute);
60 Объявляет — auto DrawLine = [&InAllottedGeometry, &OutDrawElements, InOutLayerId, &InGridColor, InGridThickness](const FVector2f& InStart, const FVector2f& InEnd) { const TArray<FVector2f> LinePoints = { InStart, InEnd }; FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InGridColor, false, InGridThickness ); };
80 Цикл — for (float GridVerticalPosition = MidPointVisible.Y + Offset.Y; GridVerticalPosition > 0; GridVerticalPosition -= GridSeparation)
82   Если (GridVerticalPosition >= LocalSize.Y)
84     Переходит к следующей итерации — continue;
87   Вызывает DrawLine( {0, GridVerticalPosition}, {LocalSize.X, GridVerticalPosition} )
94 Цикл — for (float GridVerticalPosition = MidPointVisible.Y + Offset.Y + GridSeparation; GridVerticalPosition < LocalSize.Y; GridVerticalPosition += GridSeparation)
96   Если (GridVerticalPosition <= 0)
98     Переходит к следующей итерации — continue;
101   Вызывает DrawLine( {0, GridVerticalPosition}, {LocalSize.X, GridVerticalPosition} )
108 Цикл — for (float GridHorizontalPosition = MidPointVisible.X + Offset.X; GridHorizontalPosition > 0; GridHorizontalPosition -= GridSeparation)
110   Если (GridHorizontalPosition >= LocalSize.X)
112     Переходит к следующей итерации — continue;
115   Вызывает DrawLine( {GridHorizontalPosition, 0}, {GridHorizontalPosition, LocalSize.Y} )
122 Цикл — for (float GridHorizontalPosition = MidPointVisible.X + Offset.X + GridSeparation; GridHorizontalPosition < LocalSize.X; GridHorizontalPosition += GridSeparation)
124   Если (GridHorizontalPosition <= 0)
126     Переходит к следующей итерации — continue;
129   Вызывает DrawLine( {GridHorizontalPosition, 0}, {GridHorizontalPosition, LocalSize.Y} )
135 Если (GridSeparation > 4)
137   Вызывает DrawLine( FVector2f(MidPointVisible.X, MidPointVisible.Y + GridSeparation) + Offset, FVector2f(MidPointVisible.X + GridSeparation, MidPointVisible.Y) + Offset )
142   Вызывает DrawLine( FVector2f(MidPointVisible.X, MidPointVisible.Y - GridSeparation) + Offset, FVector2f(MidPointVisible.X + GridSeparation, MidPointVisible.Y) + Offset )
147   Вызывает DrawLine( FVector2f(MidPointVisible.X, MidPointVisible.Y + GridSeparation) + Offset, FVector2f(MidPointVisible.X - GridSeparation, MidPointVisible.Y) + Offset )
152   Вызывает DrawLine( FVector2f(MidPointVisible.X, MidPointVisible.Y - GridSeparation) + Offset, FVector2f(MidPointVisible.X - GridSeparation, MidPointVisible.Y) + Offset )
```

<a id="sym-833115"></a>

## SAvaLevelViewportScreenGrid::DrawGrid::__anon0781ee990102

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.cpp, строка 61 · function

```
SAvaLevelViewportScreenGrid::DrawGrid::__anon0781ee990102(const FVector2f& InStart, const FVector2f& InEnd)
```

Лямбда AST · строки 61–77

```
60 Захват лямбды — [&InAllottedGeometry, &OutDrawElements, InOutLayerId, &InGridColor, InGridThickness]
62 Объявляет — const TArray<FVector2f> LinePoints = { InStart, InEnd };
67 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InGridColor, false, InGridThickness )
```

<a id="sym-833116"></a>

## SAvaLevelViewportScreenGrid::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.h, строка 13 · function

```
SAvaLevelViewportScreenGrid::SLATE_BEGIN_ARGS(SAvaLevelViewportScreenGrid)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-833117"></a>

## SAvaLevelViewportScreenGrid::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.h, строка 15 · prototype

```
SAvaLevelViewportScreenGrid::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833118"></a>

## SAvaLevelViewportScreenGrid::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.h, строка 20 · prototype

```
int32 SAvaLevelViewportScreenGrid::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833113)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833119"></a>

## SAvaLevelViewportScreenGrid::DrawGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportScreenGrid.h, строка 27 · prototype

```
void SAvaLevelViewportScreenGrid::DrawGrid(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InGridSizeSeparation,const FLinearColor & InGridColor,const float InGridThickness) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833114)

<a id="sym-833120"></a>

## SAvaLevelViewportSnapIndicators::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.cpp, строка 9 · function

```
void SAvaLevelViewportSnapIndicators::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 9–13

```
11 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
12 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-833121"></a>

## SAvaLevelViewportSnapIndicators::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.cpp, строка 15 · function

```
int32 SAvaLevelViewportSnapIndicators::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 15–53

```
19 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
21 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
23   Если (TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin())
25     Если (!AvaLevelViewportClient->IsInGameView())
27       Если (TSharedPtr<FAvaSnapOperation> SnapOperation = AvaLevelViewportClient->GetSnapOperation())
29         Если (SnapOperation->WasSnappedTo())
31           Операция — ++InLayerId
33           Если (SnapOperation->WasSnappedToX())
35             Вызывает DrawIndicator(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, SnapOperation->GetSnappedToLocation().X, Orient_Horizontal, AvaViewportSettings->SnapIndicatorColor, AvaViewportSettings->SnapIndicatorThickness)
40           Если (SnapOperation->WasSnappedToY())
42             Вызывает DrawIndicator(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, SnapOperation->GetSnappedToLocation().Y, Orient_Vertical, AvaViewportSettings->SnapIndicatorColor, AvaViewportSettings->SnapIndicatorThickness)
52 Возвращает InLayerId
```

<a id="sym-833122"></a>

## SAvaLevelViewportSnapIndicators::DrawIndicator

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.cpp, строка 55 · function

```
void SAvaLevelViewportSnapIndicators::DrawIndicator(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InPosition,EOrientation InLineOrientation,const FLinearColor & InLineColor,const float InLineThickness) const
```

AST · строки 55–112

```
59 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
61 Если (!AvaLevelViewportClient.IsValid())
63   Завершает вызов без значения
66 Операция — ++InOutLayerId
68 Объявляет — const FAvaVisibleArea& VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
70 Если (!VisibleArea.IsValid())
72   Завершает вызов без значения
75 Объявляет — const FVector2f Offset = AvaLevelViewportClient->GetCachedViewportOffset();
76 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
78 Объявляет — TArray<FVector2f> LinePoints;
79 Вызывает LinePoints.SetNumUninitialized(2)
81 Выбор ветви — switch (InLineOrientation)
83   Ветка Orient_Horizontal
84     Записывает в LinePoints[0] значение VisibleArea.GetVisiblePosition({InPosition, 0}) + Offset
85     Записывает в LinePoints[1] значение VisibleArea.GetVisiblePosition({InPosition, VisibleArea.AbsoluteSize.Y}) + Offset
86     Записывает в LinePoints[0].Y значение 0
87     Записывает в LinePoints[1].Y значение LocalSize.Y
88     Выходит из ближайшего цикла или switch — break;
90   Ветка Orient_Vertical
91     Записывает в LinePoints[0] значение VisibleArea.GetVisiblePosition({0, InPosition}) + Offset
92     Записывает в LinePoints[1] значение VisibleArea.GetVisiblePosition({VisibleArea.AbsoluteSize.X, InPosition}) + Offset
93     Записывает в LinePoints[0].X значение 0
94     Записывает в LinePoints[1].X значение LocalSize.X
95     Выходит из ближайшего цикла или switch — break;
97   Ветка default
99     Завершает вызов без значения
102 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::NoPixelSnapping, InLineColor, false, InLineThickness )
```

<a id="sym-833123"></a>

## SAvaLevelViewportSnapIndicators::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.h, строка 13 · function

```
SAvaLevelViewportSnapIndicators::SLATE_BEGIN_ARGS(SAvaLevelViewportSnapIndicators)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-833124"></a>

## SAvaLevelViewportSnapIndicators::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.h, строка 15 · prototype

```
SAvaLevelViewportSnapIndicators::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833125"></a>

## SAvaLevelViewportSnapIndicators::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.h, строка 20 · prototype

```
int32 SAvaLevelViewportSnapIndicators::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833121)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833126"></a>

## SAvaLevelViewportSnapIndicators::DrawIndicator

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportSnapIndicators.h, строка 27 · prototype

```
void SAvaLevelViewportSnapIndicators::DrawIndicator(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,float InPosition,EOrientation InLineOrientation,const FLinearColor & InLineColor,const float InLineThickness) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833122)

<a id="sym-833127"></a>

## SAvaLevelViewportStatusBar::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.cpp, строка 9 · function

```
void SAvaLevelViewportStatusBar::Construct(const FArguments & InArgs,TSharedPtr<SAvaLevelViewportFrame> InViewportFrame)
```

AST · строки 9–40

```
11 Записывает в ViewportFrameWeak значение InViewportFrame
13 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) .MinDesiredWidth(250.f) [ SNew(SAvaLevelViewportStatusBarTransformSettings, InViewportFrame) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SAvaLevelViewportStatusBarButtons, InViewportFrame) ] ] ]
```

<a id="sym-833128"></a>

## UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 35 · function

```
TSharedRef<SButton> UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeButton(InWidgetType * InWidget,TSharedPtr<FUICommandInfo> InCommandInfo,const FSlateBrush * InBrush,FOnClicked::TMethodPtr<InWidgetType> InCallback,TAttribute<bool>::FGetter::TConstMethodPtr<InWidgetType> InEnabledFunc,TAttribute<FSlateColor>::FGetter::TConstMethodPtr<InWidgetType> InColorFunc)
```

AST · строки 35–55

```
43 Возвращает SNew(SButton) .ButtonStyle(Style) .ContentPadding(Margin) .OnClicked(InWidget, InCallback) .IsEnabled(InWidget, InEnabledFunc) .ToolTipText_Static(&FAvaEditorWidgetUtils::AddKeybindToTooltip, InCommandInfo->GetLabel(), InCommandInfo) [ SNew(SImage) .Image(InBrush) .ColorAndOpacity(InWidget, InColorFunc) .DesiredSizeOverride(ImageSize) ]
```

<a id="sym-833129"></a>

## UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeMenuButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 58 · function

```
TSharedRef<SComboButton> UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeMenuButton(const FText & InTooltip,InGetType InGetMenuContent,InBrushType InBrush,InColorType InColor)
```

AST · строки 58–77

```
64 Возвращает SNew(SComboButton) .ButtonStyle(Style) .ContentPadding(Margin) .ToolTipText(InTooltip) .HasDownArrow(false) .OnGetMenuContent(InGetMenuContent) .ButtonContent() [ SNew(SImage) .Image(InBrush) .ColorAndOpacity(InColor) .DesiredSizeOverride(ImageSize) ]
```

<a id="sym-833130"></a>

## UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeMultiMenuButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 80 · function

```
TSharedRef<SAvaMultiComboButton> UE::AvaLevelViewport::Private::ViewportStatusBarButton::MakeMultiMenuButton(const FText & InTooltip,InGetType InGetMenuContent,InBrushType InBrush,InColorType InColor,FOnClicked InClicked)
```

AST · строки 80–114

```
87 Возвращает SNew(SAvaMultiComboButton) .ButtonStyle(Style) .ContentPadding(Margin) .ToolTipText(InTooltip) .HasDownArrow(false) .OnGetMenuContent(InGetMenuContent) .OnButtonClicked(InClicked) .ButtonContent() [ SNew(SOverlay) + SOverlay::Slot() .Padding(0.f, 0.f, ImageSize.X - 1.f, 0.f) [ SNew(SImage) .Image(InBrush) .ColorAndOpacity(InColor) .DesiredSizeOverride(ImageSize) ] + SOverlay::Slot() .Padding(ImageSize.X - 1.f, 0.f, 0.f, 0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronDown")) .DesiredSizeOverride(ImageSize) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.f))) ] ]
```

<a id="sym-833131"></a>

## SAvaLevelViewportStatusBar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 121 · function

```
SAvaLevelViewportStatusBar::SLATE_BEGIN_ARGS(SAvaLevelViewportStatusBar)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-833132"></a>

## SAvaLevelViewportStatusBar::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 122 · prototype

```
SAvaLevelViewportStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833133"></a>

## SAvaLevelViewportStatusBar::GetViewportFrameWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBar.h, строка 126 · function

```
TSharedPtr<SAvaLevelViewportFrame> SAvaLevelViewportStatusBar::GetViewportFrameWeak() const
```

Возвращает результат ViewportFrameWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает ViewportFrameWeak.Pin()
```

<a id="sym-833134"></a>

## UE::Ava::LevelViewportStatusBarButtons::Private::TogglePostProcess

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 57 · function

```
void UE::Ava::LevelViewportStatusBarButtons::Private::TogglePostProcess(const TWeakPtr<SAvaLevelViewportFrame> & InViewportFrameWeak,EAvaViewportPostProcessType InPostProcessType)
```

AST · строки 57–84

```
59 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(InViewportFrameWeak);
61 Если (FrameAndClient.IsValid())
63   Если (const TSharedPtr<FAvaViewportPostProcessManager> PostProcessManager = FrameAndClient.ViewportClient->GetPostProcessManager())
66     Если (InPostProcessType == EAvaViewportPostProcessType::None || PostProcessManager->GetType() == InPostProcessType)
68       Вызывает PostProcessManager->SetType(EAvaViewportPostProcessType::None)
70     Иначе
72       Вызывает PostProcessManager->SetType(InPostProcessType)
75   Иначе
77     Вызывает UE_LOGF(AvaLevelViewportLog, Warning, "TogglePostProcess: Unable to find post process manager.")
80 Иначе
82   Вызывает UE_LOGF(AvaLevelViewportLog, Warning, "TogglePostProcess: Invalid viewport frame/client.")
```

<a id="sym-833135"></a>

## SAvaLevelViewportStatusBarButtons::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 87 · function

```
void SAvaLevelViewportStatusBarButtons::Construct(const FArguments & InArgs,TSharedPtr<SAvaLevelViewportFrame> InViewportFrame)
```

AST · строки 87–157

```
89 Записывает в ViewportFrameWeak значение InViewportFrame
91 Объявляет — constexpr float Padding = 5.f;
93 Объявляет — TSharedPtr<SHorizontalBox> ActorButtons;
94 Объявляет — TSharedPtr<SHorizontalBox> ViewportButtons;
96 Объявляет — TSharedPtr<SWidget> StatusBarWidget = nullptr;
98 Объявляет — static FName MenuName = UE::AvaLevelViewport::Internal::StatusBarMenuName;
99 Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(MenuName);
100 Записывает в StatusBarWidget значение UToolMenus::Get()->GenerateWidget(Menu)
103 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, Padding, Padding, Padding) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, Padding, 0) [ StatusBarWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, Padding, Padding, Padding) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, Padding, 0) [ SAssignNew(ActorButtons, SHorizontalBox) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, Padding, Padding, Padding) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, Padding, 0) [ SAssignNew(ViewportButtons, SHorizontalBox) ] ]
153 Вызывает CreateContextMenuWigets()
155 Вызывает PopulateActorButtons(ActorButtons)
156 Вызывает PopulateViewportButtons(ViewportButtons)
```

<a id="sym-833136"></a>

## SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 159 · function

```
void SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets()
```

AST · строки 159–259

```
161 Объявляет — FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
163 Если (!FrameAndWidget.IsValid())
165   Завершает вызов без значения
168 Объявляет — SAvaLevelViewport* LevelViewport = FrameAndWidget.ViewportWidget.Get();
170 Если (!PostProcessOpacitySlider.IsValid())
172   Записывает в PostProcessOpacitySlider значение SNew(SSpinBox<float>) .ClearKeyboardFocusOnCommit(true) .MaxFractionalDigits(3) .MinDesiredWidth(50.f) .OnBeginSliderMovement(LevelViewport, &SAvaLevelViewport::OnBackgroundOpacitySliderBegin) .OnEndSliderMovement(LevelViewport, &SAvaLevelViewport::OnBackgroundOpacitySliderEnd) .OnValueCommitted(LevelViewport, &SAvaLevelViewport::OnBackgroundOpacityCommitted) .OnValueChanged(LevelViewport, &SAvaLevelViewport::OnBackgroundOpacityCommitted, ETextCommit::Default) .Value(LevelViewport, &SAvaLevelViewport::GetBackgroundOpacity) .MinValue(0.f) .MinSliderValue(0.f) .MaxValue(1.f) .MaxSliderValue(1.f)
187 Если (!BackgroundTextureSelector.IsValid())
189   Записывает в BackgroundTextureSelector значение SNew(SObjectPropertyEntryBox) .AllowClear(true) .AllowedClass(UTexture::StaticClass()) .DisplayBrowse(true) .DisplayThumbnail(true) .DisplayCompactSize(true) .DisplayUseSelected(true) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .EnableContentPicker(true) .ObjectPath(LevelViewport, &SAvaLevelViewport::GetBackgroundTextureObjectPath) .OnObjectChanged(LevelViewport, &SAvaLevelViewport::OnBackgroundTextureChanged) .OnShouldSetAsset(FOnShouldSetAsset::CreateLambda([](const FAssetData& InAssetData) { return false; }))
203 Если (!GridSizeSlider.IsValid())
205   Записывает в GridSizeSlider значение SNew(SBox) .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SSpinBox<int32>) .Justification(ETextJustify::Center) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAppStyle::GetFontStyle("TinyText")) .MinValue(1) .MaxValue(256) .Value_Lambda([]() { return GetDefault<UAvaViewportSettings>()->GridSize; }) .IsEnabled(this, &SAvaLevelViewportStatusBarButtons::CanChangeGridSize) .OnValueChanged(this, &SAvaLevelViewportStatusBarButtons::OnGridSizeChanged) .OnValueCommitted(this, &SAvaLevelViewportStatusBarButtons::OnGridSizeCommitted) ]
221 Если (!TextureOverlayOpacitySlider.IsValid())
223   Записывает в TextureOverlayOpacitySlider значение SNew(SSpinBox<float>) .ClearKeyboardFocusOnCommit(true) .MaxFractionalDigits(3) .MinDesiredWidth(50.f) .OnEndSliderMovement(LevelViewport, &SAvaLevelViewport::OnTextureOverlayOpacitySliderEnd) .OnValueCommitted(LevelViewport, &SAvaLevelViewport::OnTextureOverlayOpacityCommitted) .OnValueChanged(LevelViewport, &SAvaLevelViewport::OnTextureOverlayOpacityChanged) .Value(LevelViewport, &SAvaLevelViewport::GetTextureOverlayOpacity) .MinValue(0.f) .MinSliderValue(0.f) .MaxValue(1.f) .MaxSliderValue(1.f)
237 Если (!TextureOverlayTextureSelector.IsValid())
239   Записывает в TextureOverlayTextureSelector значение SNew(SObjectPropertyEntryBox) .AllowClear(true) .AllowedClass(UTexture::StaticClass()) .DisplayBrowse(true) .DisplayThumbnail(true) .DisplayCompactSize(true) .DisplayUseSelected(true) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .EnableContentPicker(true) .ObjectPath(LevelViewport, &SAvaLevelViewport::GetTextureOverlayTextureObjectPath) .OnObjectChanged(LevelViewport, &SAvaLevelViewport::OnTextureOverlayTextureChanged) .OnShouldSetAsset(FOnShouldSetAsset::CreateLambda([](const FAssetData& InAssetData) { return false; }))
253 Если (!TextureOverlayStretchCheckBox.IsValid())
255   Записывает в TextureOverlayStretchCheckBox значение SNew(SCheckBox) .IsChecked(LevelViewport, &SAvaLevelViewport::GetTextureOverlayStretchEnabledCheckBoxState) .OnCheckStateChanged(LevelViewport, &SAvaLevelViewport::OnTextureOverlayStretchEnabledCheckBoxChanged)
```

<a id="sym-833137"></a>

## SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 200 · function

```
SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0102(const FAssetData& InAssetData)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает false
```

<a id="sym-833138"></a>

## SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 214 · function

```
SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0202()
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает GetDefault<UAvaViewportSettings>()->GridSize
```

<a id="sym-833139"></a>

## SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 250 · function

```
SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets::__anone48eb4fb0302(const FAssetData& InAssetData)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Возвращает false
```

<a id="sym-833140"></a>

## SAvaLevelViewportStatusBarButtons::PopulateActorButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 261 · function

```
void SAvaLevelViewportStatusBarButtons::PopulateActorButtons(TSharedPtr<SHorizontalBox> InContainer)
```

AST · строки 261–327

```
263 Объявляет — using namespace UE::AvaLevelViewport::Private;
265 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
267 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeMenuButton( LOCTEXT("ActorColor", "Actor Color"), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetActorColorMenuContent), FAppStyle::Get().GetBrush(TEXT("ColorPicker.Mode")), FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) ) ]
279 Объявляет — TSharedRef<SComboButton> AlignmentButton = ViewportStatusBarButton::MakeMenuButton( LOCTEXT("ActorAlign", "Align Actors"), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetActorAlignmentMenuContent), FAvaLevelViewportStyle::Get().GetBrush(TEXT("Icons.Alignment.Center_Y")), TAttribute<FSlateColor>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetActorAlignmentColor) );
286 Вызывает AlignmentButton->SetEnabled(TAttribute<bool>::CreateSP( this, &SAvaLevelViewportStatusBarButtons::GetActorAlignmentEnabled ))
291 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ AlignmentButton ]
298 Объявляет — const FSlateBrush* AnimatorBrush = FSlateIconFinder::FindIconBrushForClass(UPropertyAnimatorCoreBase::StaticClass());
300 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.EnableAnimators, AnimatorBrush, &SAvaLevelViewportStatusBarButtons::EnableAnimators, &SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled, &SAvaLevelViewportStatusBarButtons::GetAnimatorButtonUnmuteColor ) ]
314 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.DisableAnimators, AnimatorBrush, &SAvaLevelViewportStatusBarButtons::DisableAnimators, &SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled, &SAvaLevelViewportStatusBarButtons::GetAnimatorButtonMuteColor ) ]
```

<a id="sym-833141"></a>

## SAvaLevelViewportStatusBarButtons::PopulateViewportButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 329 · function

```
void SAvaLevelViewportStatusBarButtons::PopulateViewportButtons(TSharedPtr<SHorizontalBox> InContainer)
```

AST · строки 329–568

```
331 Объявляет — using namespace UE::AvaLevelViewport::Private;
332 Объявляет — using namespace UE::Ava::LevelViewportStatusBarButtons::Private;
334 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
335 Объявляет — const FLevelViewportCommands& ViewportActionsRef = FLevelViewportCommands::Get();
336 Объявляет — const FAvaInteractiveToolsCommands* IFCommands = FAvaInteractiveToolsCommands::GetExternal();
338 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, IFCommands->ToggleViewportToolbar, IFCommands->ToggleViewportToolbar->GetIcon().GetIcon(), &SAvaLevelViewportStatusBarButtons::ToggleViewportToolbar, &SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarColor ) ]
352 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, ViewportActionsRef.ToggleGameView, FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.GameView")), &SAvaLevelViewportStatusBarButtons::ToggleGameView, &SAvaLevelViewportStatusBarButtons::GetToggleGameViewEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleGameViewColor ) ]
366 Объявляет — TSharedRef<SComboButton> PostProcessButton = ViewportStatusBarButton::MakeMenuButton( LOCTEXT("PostProcessEffects", "Post Process Effects"), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessMenuContent), RGBChannelIcon.GetIcon(), FLinearColor::White );
373 Вызывает PostProcessButton->SetEnabled(TAttribute<bool>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabled))
375 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ PostProcessButton ]
382 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleIsolateActors, FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.IsolateActors")), &SAvaLevelViewportStatusBarButtons::ToggleIsolateActors, &SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsColor ) ]
396 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleBoundingBoxes, FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.BoundingBoxes")), &SAvaLevelViewportStatusBarButtons::ToggleBoundingBoxes, &SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesColor ) ]
410 Операция — InContainer->AddSlot() .AutoWidth() .Padding(5.f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ]
418 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleOverlay, FAppStyle::GetBrush("Icons.Visible"), &SAvaLevelViewportStatusBarButtons::ToggleOverlay, &SAvaLevelViewportStatusBarButtons::GetToggleOverlayEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleOverlayColor ) ]
432 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleSafeFrames, FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.SafeFrames")), &SAvaLevelViewportStatusBarButtons::ToggleSafeFrames, &SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesColor ) ]
446 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleGuides, FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.Guides")), &SAvaLevelViewportStatusBarButtons::ToggleGuides, &SAvaLevelViewportStatusBarButtons::GetToggleGuidesEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleGuidesColor ) ]
460 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ToggleShapeEditorOverlay, FAppStyle::Get().GetBrush(TEXT("Icons.Filter")), &SAvaLevelViewportStatusBarButtons::ToggleShapeEditorOverlay, &SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayEnabled, &SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayColor ) ]
474 Объявляет — TSharedRef<SAvaMultiComboButton> TextureOverlayButton = ViewportStatusBarButton::MakeMultiMenuButton( CommandsRef.ToggleTextureOverlay->GetDescription(), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetTextureOverlayMenuContent), FAppStyle::Get().GetBrush(TEXT("GenericCommands.Paste")), TAttribute<FSlateColor>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetTextureOverlayColor), FOnClicked::CreateSP(this, &SAvaLevelViewportStatusBarButtons::ToggleTextureOverlay) );
482 Вызывает TextureOverlayButton->SetEnabled(TAttribute<bool>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetTextureOverlayEnabled))
484 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ TextureOverlayButton ]
491 Операция — InContainer->AddSlot() .AutoWidth() .Padding(5.f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ]
499 Объявляет — TSharedRef<SAvaMultiComboButton> GridButton = ViewportStatusBarButton::MakeMultiMenuButton( CommandsRef.ToggleGrid->GetDescription(), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetGridMenuContent), FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.ToggleGrid")), TAttribute<FSlateColor>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetToggleGridColor), FOnClicked::CreateSP(this, &SAvaLevelViewportStatusBarButtons::ToggleGrid) );
507 Вызывает GridButton->SetEnabled(TAttribute<bool>::CreateSP( this, &SAvaLevelViewportStatusBarButtons::GetToggleGridEnabled ))
512 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ GridButton ]
519 Объявляет — TSharedRef<SAvaMultiComboButton> SnapButton = ViewportStatusBarButton::MakeMultiMenuButton( CommandsRef.ToggleSnapping->GetDescription(), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetSnappingMenuContent), FAvaLevelViewportStyle::Get().GetBrush(TEXT("Button.ToggleSnap")), TAttribute<FSlateColor>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetToggleSnapColor), FOnClicked::CreateSP(this, &SAvaLevelViewportStatusBarButtons::ToggleSnap) );
527 Вызывает SnapButton->SetEnabled(TAttribute<bool>::CreateSP( this, &SAvaLevelViewportStatusBarButtons::GetToggleSnapEnabled ))
532 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ SnapButton ]
539 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, ViewportActionsRef.HighResScreenshot, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.HighResScreenshot").GetIcon(), &SAvaLevelViewportStatusBarButtons::HighResScreenshot, &SAvaLevelViewportStatusBarButtons::GetHighResScreenshotEnabled, &SAvaLevelViewportStatusBarButtons::GetHighResScreenshotColor ) ]
553 Объявляет — TSharedRef<SComboButton> ViewportInfoButton = ViewportStatusBarButton::MakeMenuButton( LOCTEXT("ViewportInfomation", "Viewport Information"), FOnGetContent::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetViewportInfoWidget), FAppStyle::Get().GetBrush(TEXT("Icons.AutoFilter")), TAttribute<FSlateColor>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetViewportInfoColor) );
560 Вызывает ViewportInfoButton->SetEnabled(TAttribute<bool>::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetViewportInfoEnabled))
562 Операция — InContainer->AddSlot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportInfoButton ]
```

<a id="sym-833142"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 570 · function

```
bool SAvaLevelViewportStatusBarButtons::GetPostProcessEnabled() const
```

AST · строки 570–580

```
572 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
574 Если (FrameAndClient.IsValid())
576   Возвращает FrameAndClient.ViewportClient->GetPostProcessManager().IsValid()
579 Возвращает false
```

<a id="sym-833143"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 582 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetPostProcessMenuContent()
```

AST · строки 582–729

```
584 Объявляет — UToolMenus* Menus = UToolMenus::Get();
586 Вызывает check(Menus)
588 Объявляет — static const FName BackgroundMenuName = TEXT("AvaLevelViewport.StatusBar.PostProcess.Background");
590 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(BackgroundMenuName);
592 Если (!ContextMenu)
594   Записывает в ContextMenu значение Menus->RegisterMenu(BackgroundMenuName, NAME_None, EMultiBoxType::Menu)
596   Если (!ContextMenu)
598     Возвращает SNullWidget::NullWidget
602 Объявляет — using namespace UE::Ava::LevelViewportStatusBarButtons::Private;
604 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
606 Объявляет — FToolMenuSection& EffectsSection = ContextMenu->FindOrAddSection("Effects", LOCTEXT("Effects", "Effects"));
608 Объявляет — FToolUIAction RGBAction;
609 Записывает в RGBAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::None)
610 Записывает в RGBAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::None)
611 Записывает в RGBAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
613 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "RGB", LOCTEXT("RGB", "RGB"), CommandsRef.TogglePostProcessNone->GetDescription(), RGBChannelIcon, FToolUIActionChoice(RGBAction), EUserInterfaceActionType::Check ))
622 Объявляет — FToolUIAction BackgroundAction;
623 Записывает в BackgroundAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::Background)
624 Записывает в BackgroundAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::Background)
625 Записывает в BackgroundAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
627 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Background", LOCTEXT("Background", "Background"), CommandsRef.TogglePostProcessBackground->GetDescription(), BackgroundIcon, FToolUIActionChoice(BackgroundAction), EUserInterfaceActionType::Check ))
636 Объявляет — FToolUIAction RedAction;
637 Записывает в RedAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::RedChannel)
638 Записывает в RedAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::RedChannel)
639 Записывает в RedAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
641 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Red", LOCTEXT("Red", "Red"), CommandsRef.TogglePostProcessChannelRed->GetDescription(), RedChannelIcon, FToolUIActionChoice(RedAction), EUserInterfaceActionType::Check ))
650 Объявляет — FToolUIAction GreenAction;
651 Записывает в GreenAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::GreenChannel)
652 Записывает в GreenAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::GreenChannel)
653 Записывает в GreenAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
655 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Green", LOCTEXT("Green", "Green"), CommandsRef.TogglePostProcessChannelGreen->GetDescription(), GreenChannelIcon, FToolUIActionChoice(GreenAction), EUserInterfaceActionType::Check ))
664 Объявляет — FToolUIAction BlueAction;
665 Записывает в BlueAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::BlueChannel)
666 Записывает в BlueAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::BlueChannel)
667 Записывает в BlueAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
669 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Blue", LOCTEXT("Blue", "Blue"), CommandsRef.TogglePostProcessChannelBlue->GetDescription(), BlueChannelIcon, FToolUIActionChoice(BlueAction), EUserInterfaceActionType::Check ))
678 Объявляет — FToolUIAction AlphaAction;
679 Записывает в AlphaAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::AlphaChannel)
680 Записывает в AlphaAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::AlphaChannel)
681 Записывает в AlphaAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
683 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Alpha", LOCTEXT("Alpha", "Alpha"), CommandsRef.TogglePostProcessChannelAlpha->GetDescription(), AlphaChannelIcon, FToolUIActionChoice(AlphaAction), EUserInterfaceActionType::Check ))
692 Объявляет — FToolUIAction CheckerboardAction;
693 Записывает в CheckerboardAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu, EAvaViewportPostProcessType::Checkerboard)
694 Записывает в CheckerboardAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu, EAvaViewportPostProcessType::Checkerboard)
695 Записывает в CheckerboardAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateSP(this, &SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu)
697 Вызывает EffectsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Checkerboard", LOCTEXT("Checkerboard", "Checkerboard"), CommandsRef.TogglePostProcessCheckerboard->GetDescription(), CheckerboardIcon, FToolUIActionChoice(CheckerboardAction), EUserInterfaceActionType::Check ))
706 Объявляет — FToolMenuSection& OptionsSection = ContextMenu->AddSection("Options", LOCTEXT("Options", "Options"));
708 Если (PostProcessOpacitySlider.IsValid())
710   Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitWidget( "PostProcessOpacity", PostProcessOpacitySlider.ToSharedRef(), LOCTEXT("PostProcessOpacity", "Opacity"), true ))
718 Если (BackgroundTextureSelector.IsValid())
720   Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitWidget( "PostProcessTexture", BackgroundTextureSelector.ToSharedRef(), LOCTEXT("PostProcessTexture", "Texture"), true ))
728 Возвращает Menus->GenerateWidget(ContextMenu)
```

<a id="sym-833144"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 731 · function

```
bool SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu(const FToolMenuContext & InContext) const
```

Возвращает результат GetPostProcessEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает GetPostProcessEnabled()
```

<a id="sym-833145"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 736 · function

```
ECheckBoxState SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu(const FToolMenuContext & InContext,EAvaViewportPostProcessType InPostProcessType) const
```

AST · строки 736–752

```
738 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
740 Если (FrameAndClient.IsValid())
742   Если (const TSharedPtr<FAvaViewportPostProcessManager> PostProcessManager = FrameAndClient.ViewportClient->GetPostProcessManager())
744     Если (PostProcessManager->GetType() == InPostProcessType)
746       Возвращает ECheckBoxState::Checked
751 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-833146"></a>

## SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 754 · function

```
void SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu(const FToolMenuContext & InContext,EAvaViewportPostProcessType InPostProcessType)
```

AST · строки 754–758

```
756 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeViewportPostProcess", "Change Viewport Post Process"));
757 Вызывает UE::Ava::LevelViewportStatusBarButtons::Private::TogglePostProcess(ViewportFrameWeak, InPostProcessType)
```

<a id="sym-833147"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 760 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarColor() const
```

AST · строки 760–774

```
762 Если (const UAvaInteractiveToolsSettings* ITSettings = UAvaInteractiveToolsSettings::Get())
764   Если (ITSettings->IsViewportToolbarSupported())
766     Объявляет — const bool bIsVisible = ITSettings->GetViewportToolbarVisible();
767     Возвращает bIsVisible ? UE::AvaLevelViewport::Private::ViewportStatusBarButton::ActiveColor : UE::AvaLevelViewport::Private::ViewportStatusBarButton::EnabledColor
773 Возвращает UE::AvaLevelViewport::Private::ViewportStatusBarButton::DisabledColor
```

<a id="sym-833148"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 776 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarEnabled() const
```

AST · строки 776–784

```
778 Если (const UAvaInteractiveToolsSettings* ITSettings = UAvaInteractiveToolsSettings::Get())
780   Возвращает ITSettings->IsViewportToolbarSupported()
783 Возвращает false
```

<a id="sym-833149"></a>

## SAvaLevelViewportStatusBarButtons::ToggleViewportToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 786 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleViewportToolbar()
```

AST · строки 786–796

```
788 Если (const UAvaInteractiveToolsSettings* ITSettings = UAvaInteractiveToolsSettings::Get())
790   Объявляет — const bool bIsVisible = ITSettings->GetViewportToolbarVisible();
791   Вызывает ITSettings->SetViewportToolbarVisible(!bIsVisible)
792   Возвращает FReply::Handled()
795 Возвращает FReply::Unhandled()
```

<a id="sym-833150"></a>

## SAvaLevelViewportStatusBarButtons::GetHighResScreenshotColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 798 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetHighResScreenshotColor() const
```

Возвращает результат FSlateColor с аргументами EStyleColor::Foreground. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает FSlateColor(EStyleColor::Foreground)
```

<a id="sym-833151"></a>

## SAvaLevelViewportStatusBarButtons::GetHighResScreenshotEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 803 · function

```
bool SAvaLevelViewportStatusBarButtons::GetHighResScreenshotEnabled() const
```

AST · строки 803–818

```
805 Если (GIsHighResScreenshot)
807   Возвращает false
810 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
812 Если (FrameAndClient.IsValid())
814   Возвращает !!FrameAndClient.ViewportClient->Viewport
817 Возвращает false
```

<a id="sym-833152"></a>

## SAvaLevelViewportStatusBarButtons::HighResScreenshot

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 820 · function

```
FReply SAvaLevelViewportStatusBarButtons::HighResScreenshot()
```

AST · строки 820–835

```
822 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
824 Если (FrameAndClient.IsValid() && !!FrameAndClient.ViewportClient->Viewport)
826   Записывает в GScreenshotResolutionX значение 0
827   Записывает в GScreenshotResolutionY значение 0
829   Вызывает FrameAndClient.ViewportClient->Viewport->TakeHighResScreenShot()
831   Возвращает FReply::Handled()
834 Возвращает FReply::Unhandled()
```

<a id="sym-833153"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 837 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetActorAlignmentColor() const
```

AST · строки 837–848

```
839 Объявляет — static const FSlateColor Active = FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f));
840 Объявляет — static const FSlateColor Inactive = FSlateColor(FLinearColor(0.3f, 0.3f, 0.3f, 1.0f));
842 Если (GetActorAlignmentEnabled())
844   Возвращает Active
847 Возвращает Inactive
```

<a id="sym-833154"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 850 · function

```
bool SAvaLevelViewportStatusBarButtons::GetActorAlignmentEnabled() const
```

AST · строки 850–866

```
852 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
854 Если (FrameAndClient.IsValid())
856   Если (FEditorModeTools* ModeTools = FrameAndClient.ViewportClient->GetModeTools())
858     Если (USelection* ActorSelection = ModeTools->GetSelectedActors())
860       Возвращает ActorSelection->Num() > 0
865 Возвращает false
```

<a id="sym-833155"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 868 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetActorAlignmentMenuContent() const
```

AST · строки 868–890

```
870 Если (!GetActorAlignmentEnabled())
872   Возвращает SNullWidget::NullWidget
875 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
877 Если (!FrameAndWidget.IsValid())
879   Возвращает SNullWidget::NullWidget
882 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = FrameAndWidget.ViewportWidget->GetParentLevelEditor().Pin();
884 Если (!LevelEditor.IsValid())
886   Возвращает SNullWidget::NullWidget
889 Возвращает SAvaLevelViewportActorAlignmentMenu::CreateMenu(LevelEditor.ToSharedRef())
```

<a id="sym-833156"></a>

## SAvaLevelViewportStatusBarButtons::GetActorColorMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 892 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetActorColorMenuContent() const
```

AST · строки 892–909

```
894 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
896 Если (!FrameAndWidget.IsValid())
898   Возвращает SNullWidget::NullWidget
901 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = FrameAndWidget.ViewportWidget->GetParentLevelEditor().Pin();
903 Если (!LevelEditor.IsValid())
905   Возвращает SNullWidget::NullWidget
908 Возвращает SAvaLevelViewportActorColorMenu::CreateMenu(LevelEditor.ToSharedRef())
```

<a id="sym-833157"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonMuteColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 911 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetAnimatorButtonMuteColor() const
```

AST · строки 911–914

```
913 Возвращает UE::AvaLevelViewport::Private::ViewportStatusBarButton::EnabledColor
```

<a id="sym-833158"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonUnmuteColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 916 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetAnimatorButtonUnmuteColor() const
```

AST · строки 916–919

```
918 Возвращает UE::AvaLevelViewport::Private::ViewportStatusBarButton::ActiveColor
```

<a id="sym-833159"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 921 · function

```
bool SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 921–924

```
923 Возвращает true
```

<a id="sym-833160"></a>

## SAvaLevelViewportStatusBarButtons::EnableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 926 · function

```
FReply SAvaLevelViewportStatusBarButtons::EnableAnimators()
```

AST · строки 926–970

```
928 Объявляет — const TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = ViewportFrameWeak.Pin();
930 Если (!ViewportFrame.IsValid())
932   Возвращает FReply::Handled()
935 Объявляет — const TSharedPtr<FAvaLevelViewportClient> ViewportClient = ViewportFrame->GetViewportClient();
937 Если (!ViewportClient.IsValid())
939   Возвращает FReply::Handled()
942 Объявляет — const FEditorModeTools* ModeTools = ViewportClient->GetModeTools();
944 Если (!ModeTools)
946   Возвращает FReply::Handled()
949 Объявляет — UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
950 Объявляет — const UWorld* World = ModeTools->GetWorld();
951 Объявляет — const UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
953 Если (!World || !SelectionSet || !AnimatorSubsystem)
955   Возвращает FReply::Handled()
958 Объявляет — const TSet<AActor*> SelectedActors(SelectionSet->GetSelectedObjects<AActor>());
960 Если (SelectedActors.IsEmpty())
962   Вызывает AnimatorSubsystem->SetLevelAnimatorsEnabled(World, /** Enabled */true, /** Transact */true)
964 Иначе
966   Вызывает AnimatorSubsystem->SetActorAnimatorsEnabled(SelectedActors, /** Enabled */true, /** Transact */true)
969 Возвращает FReply::Handled()
```

<a id="sym-833161"></a>

## SAvaLevelViewportStatusBarButtons::DisableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 972 · function

```
FReply SAvaLevelViewportStatusBarButtons::DisableAnimators()
```

AST · строки 972–1016

```
974 Объявляет — const TSharedPtr<SAvaLevelViewportFrame> ViewportFrame = ViewportFrameWeak.Pin();
976 Если (!ViewportFrame.IsValid())
978   Возвращает FReply::Handled()
981 Объявляет — const TSharedPtr<FAvaLevelViewportClient> ViewportClient = ViewportFrame->GetViewportClient();
983 Если (!ViewportClient.IsValid())
985   Возвращает FReply::Handled()
988 Объявляет — const FEditorModeTools* ModeTools = ViewportClient->GetModeTools();
990 Если (!ModeTools)
992   Возвращает FReply::Handled()
995 Объявляет — UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
996 Объявляет — const UWorld* World = ModeTools->GetWorld();
997 Объявляет — const UTypedElementSelectionSet* SelectionSet = ModeTools->GetEditorSelectionSet();
999 Если (!World || !SelectionSet || !AnimatorSubsystem)
1001   Возвращает FReply::Handled()
1004 Объявляет — const TSet<AActor*> SelectedActors(SelectionSet->GetSelectedObjects<AActor>());
1006 Если (SelectedActors.IsEmpty())
1008   Вызывает AnimatorSubsystem->SetLevelAnimatorsEnabled(World, /** Enabled */false, /** Transact */true)
1010 Иначе
1012   Вызывает AnimatorSubsystem->SetActorAnimatorsEnabled(SelectedActors, /** Enabled */false, /** Transact */true)
1015 Возвращает FReply::Handled()
```

<a id="sym-833162"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSnapColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1018 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleSnapColor() const
```

AST · строки 1018–1035

```
1020 Объявляет — using namespace UE::AvaLevelViewport::Private;
1022 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1024 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleSnapping())
1026   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1028     Возвращает EnumHasAllFlags(AvaViewportSettings->GetSnapState(), EAvaViewportSnapState::Global) ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1034 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833163"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSnapEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1037 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleSnapEnabled() const
```

AST · строки 1037–1047

```
1039 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1041 Если (FrameAndWidget.IsValid())
1043   Возвращает FrameAndWidget.ViewportWidget->CanToggleSnapping()
1046 Возвращает false
```

<a id="sym-833164"></a>

## SAvaLevelViewportStatusBarButtons::ToggleSnap

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1049 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleSnap()
```

AST · строки 1049–1060

```
1051 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1053 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleSnapping())
1055   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleSnapping()
1056   Возвращает FReply::Handled()
1059 Возвращает FReply::Unhandled()
```

<a id="sym-833165"></a>

## SAvaLevelViewportStatusBarButtons::GetSnappingMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1062 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetSnappingMenuContent() const
```

AST · строки 1062–1112

```
1064 Объявляет — UToolMenus* Menus = UToolMenus::Get();
1066 Вызывает check(Menus)
1068 Объявляет — static const FName SnapMenuName = TEXT("AvaLevelViewport.StatusBar.Snapping");
1070 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(SnapMenuName);
1072 Если (!ContextMenu)
1074   Записывает в ContextMenu значение Menus->RegisterMenu(SnapMenuName, NAME_None, EMultiBoxType::Menu)
1076   Если (!ContextMenu)
1078     Возвращает SNullWidget::NullWidget
1082 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1084 Если (!FrameAndWidget.IsValid())
1086   Возвращает SNullWidget::NullWidget
1089 Объявляет — FToolMenuSection& SnapToSection = ContextMenu->FindOrAddSection("SnapTo", LOCTEXT("SnapTo", "Snap To"));
1091 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
1093 Вызывает SnapToSection.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList( CommandsRef.ToggleGridSnapping, FrameAndWidget.ViewportWidget->GetCommandList(), LOCTEXT("GridSnapping", "Grid") ))
1099 Вызывает SnapToSection.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList( CommandsRef.ToggleScreenSnapping, FrameAndWidget.ViewportWidget->GetCommandList(), LOCTEXT("ScreenSnapping", "Screen & Guide") ))
1105 Вызывает SnapToSection.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList( CommandsRef.ToggleActorSnapping, FrameAndWidget.ViewportWidget->GetCommandList(), LOCTEXT("ActorSnapping", "Actor") ))
1111 Возвращает Menus->GenerateWidget(ContextMenu)
```

<a id="sym-833166"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1114 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayColor() const
```

AST · строки 1114–1127

```
1116 Объявляет — using namespace UE::AvaLevelViewport::Private;
1118 Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1120   Если (AvaViewportSettings->bEnableViewportOverlay)
1122     Возвращает AvaViewportSettings->bEnableShapesEditorOverlay ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1126 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833167"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1129 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayEnabled() const
```

AST · строки 1129–1137

```
1131 Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1133   Возвращает AvaViewportSettings->bEnableViewportOverlay
1136 Возвращает false
```

<a id="sym-833168"></a>

## SAvaLevelViewportStatusBarButtons::ToggleShapeEditorOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1139 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleShapeEditorOverlay()
```

AST · строки 1139–1153

```
1141 Объявляет — using namespace UE::AvaLevelViewport::Private;
1143 Если (UAvaViewportSettings* AvaViewportSettings = GetMutableDefault<UAvaViewportSettings>())
1145   Записывает в AvaViewportSettings->bEnableShapesEditorOverlay значение !AvaViewportSettings->bEnableShapesEditorOverlay
1146   Вызывает AvaViewportSettings->SaveConfig()
1147   Вызывает AvaViewportSettings->BroadcastSettingChanged(GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, bEnableShapesEditorOverlay))
1149   Возвращает FReply::Handled()
1152 Возвращает FReply::Unhandled()
```

<a id="sym-833169"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGuidesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1155 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGuidesColor() const
```

AST · строки 1155–1170

```
1157 Объявляет — using namespace UE::AvaLevelViewport::Private;
1159 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1161 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleGuides())
1163   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1165     Возвращает AvaViewportSettings->bGuidesEnabled ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1169 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833170"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGuidesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1172 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGuidesEnabled() const
```

AST · строки 1172–1182

```
1174 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1176 Если (FrameAndWidget.IsValid())
1178   Возвращает FrameAndWidget.ViewportWidget->CanToggleGuides()
1181 Возвращает false
```

<a id="sym-833171"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGuides

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1184 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGuides()
```

AST · строки 1184–1195

```
1186 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1188 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleGuides())
1190   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleGuides()
1191   Возвращает FReply::Handled()
1194 Возвращает FReply::Unhandled()
```

<a id="sym-833172"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGridColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1197 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGridColor() const
```

AST · строки 1197–1212

```
1199 Объявляет — using namespace UE::AvaLevelViewport::Private;
1201 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1203 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleGrid())
1205   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1207     Возвращает AvaViewportSettings->bGridEnabled ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1211 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833173"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGridEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1214 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGridEnabled() const
```

AST · строки 1214–1224

```
1216 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1218 Если (FrameAndWidget.IsValid())
1220   Возвращает FrameAndWidget.ViewportWidget->CanToggleGrid()
1223 Возвращает false
```

<a id="sym-833174"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1226 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGrid()
```

AST · строки 1226–1237

```
1228 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1230 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleGrid())
1232   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleGrid()
1233   Возвращает FReply::Handled()
1236 Возвращает FReply::Unhandled()
```

<a id="sym-833175"></a>

## SAvaLevelViewportStatusBarButtons::GetGridMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1239 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetGridMenuContent() const
```

AST · строки 1239–1285

```
1241 Объявляет — UToolMenus* Menus = UToolMenus::Get();
1243 Вызывает check(Menus)
1245 Объявляет — static const FName GridMenuName = TEXT("AvaLevelViewport.StatusBar.Grid");
1247 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(GridMenuName);
1249 Если (!ContextMenu)
1251   Записывает в ContextMenu значение Menus->RegisterMenu(GridMenuName, NAME_None, EMultiBoxType::Menu)
1253   Если (!ContextMenu)
1255     Возвращает SNullWidget::NullWidget
1259 Объявляет — FToolMenuSection& GridSection = ContextMenu->FindOrAddSection("Grid", LOCTEXT("Grid", "Grid"));
1261 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
1263 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1265 Если (FrameAndWidget.IsValid())
1267   Вызывает GridSection.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList( CommandsRef.ToggleGridAlwaysVisible, FrameAndWidget.ViewportWidget->GetCommandList(), LOCTEXT("AlwaysShowGrid", "Always On") ))
1274 Если (GridSizeSlider.IsValid())
1276   Вызывает GridSection.AddEntry(FToolMenuEntry::InitWidget( "GridSize", GridSizeSlider.ToSharedRef(), LOCTEXT("GridSize", "Size"), true ))
1284 Возвращает Menus->GenerateWidget(ContextMenu)
```

<a id="sym-833176"></a>

## SAvaLevelViewportStatusBarButtons::OnGridSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1287 · function

```
void SAvaLevelViewportStatusBarButtons::OnGridSizeChanged(int32 InNewValue) const
```

AST · строки 1287–1295

```
1289 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1291 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanChangeGridSize())
1293   Вызывает FrameAndWidget.ViewportWidget->ExecuteSetGridSize(InNewValue, false)
```

<a id="sym-833177"></a>

## SAvaLevelViewportStatusBarButtons::OnGridSizeCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1297 · function

```
void SAvaLevelViewportStatusBarButtons::OnGridSizeCommitted(int32 InNewValue,ETextCommit::Type InCommitType) const
```

AST · строки 1297–1305

```
1299 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1301 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanChangeGridSize())
1303   Вызывает FrameAndWidget.ViewportWidget->ExecuteSetGridSize(InNewValue, true)
```

<a id="sym-833178"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1307 · function

```
bool SAvaLevelViewportStatusBarButtons::GetViewportInfoEnabled() const
```

AST · строки 1307–1322

```
1309 Объявляет — using namespace UE::AvaLevelViewport::Private;
1311 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1313 Если (FrameAndClient.IsValid())
1315   Если (FEditorModeTools* ModeTools = FrameAndClient.ViewportClient->GetModeTools())
1317     Возвращает ModeTools->GetToolkitHost().IsValid()
1321 Возвращает false
```

<a id="sym-833179"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1324 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetViewportInfoColor() const
```

AST · строки 1324–1342

```
1326 Объявляет — using namespace UE::AvaLevelViewport::Private;
1328 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1330 Если (FrameAndClient.IsValid())
1332   Если (FEditorModeTools* ModeTools = FrameAndClient.ViewportClient->GetModeTools())
1334     Если (ModeTools->GetToolkitHost().IsValid())
1336       Возвращает ViewportStatusBarButton::EnabledColor
1341 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833180"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1344 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetViewportInfoWidget() const
```

AST · строки 1344–1362

```
1346 Объявляет — using namespace UE::AvaLevelViewport::Private;
1348 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1350 Если (FrameAndClient.IsValid())
1352   Если (FEditorModeTools* ModeTools = FrameAndClient.ViewportClient->GetModeTools())
1354     Если (TSharedPtr<IToolkitHost> ToolkitHost = ModeTools->GetToolkitHost())
1356       Возвращает SAvaViewportInfo::CreateInstance(ToolkitHost.ToSharedRef())
1361 Возвращает SNullWidget::NullWidget
```

<a id="sym-833181"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1364 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetTextureOverlayColor() const
```

AST · строки 1364–1379

```
1366 Объявляет — using namespace UE::AvaLevelViewport::Private;
1368 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1370 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleTextureOverlay())
1372   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1374     Возвращает AvaViewportSettings->bEnableTextureOverlay ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1378 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833182"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1381 · function

```
bool SAvaLevelViewportStatusBarButtons::GetTextureOverlayEnabled() const
```

AST · строки 1381–1391

```
1383 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1385 Если (FrameAndWidget.IsValid())
1387   Возвращает FrameAndWidget.ViewportWidget->CanToggleTextureOverlay()
1390 Возвращает false
```

<a id="sym-833183"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1393 · function

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetTextureOverlayMenuContent()
```

AST · строки 1393–1448

```
1395 Объявляет — UToolMenus* Menus = UToolMenus::Get();
1397 Вызывает check(Menus)
1399 Объявляет — static const FName TextureOverlayMenuName = TEXT("AvaLevelViewport.StatusBar.TextureOverlay");
1401 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(TextureOverlayMenuName);
1403 Если (!ContextMenu)
1405   Объявляет — using namespace UE::Ava::LevelViewportStatusBarButtons::Private;
1407   Записывает в ContextMenu значение Menus->RegisterMenu(TextureOverlayMenuName, NAME_None, EMultiBoxType::Menu)
1409   Если (!ContextMenu)
1411     Возвращает SNullWidget::NullWidget
1415 Объявляет — FToolMenuSection& OptionsSection = ContextMenu->FindOrAddSection("TextureOverlay", LOCTEXT("TextureOverlay", "Texture Overlay"));
1417 Если (TextureOverlayOpacitySlider.IsValid())
1419   Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitWidget( "TextureOverlayOpacity", TextureOverlayOpacitySlider.ToSharedRef(), LOCTEXT("TextureOverlayOpacity", "Opacity"), true ))
1427 Если (TextureOverlayTextureSelector.IsValid())
1429   Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitWidget( "TextureOverlayTexture", TextureOverlayTextureSelector.ToSharedRef(), LOCTEXT("TextureOverlayTexture", "Texture"), true ))
1437 Если (TextureOverlayStretchCheckBox.IsValid())
1439   Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitWidget( "TextureOverlayStretch", TextureOverlayStretchCheckBox.ToSharedRef(), LOCTEXT("TextureOverlayStretch", "Stretch Texture"), true ))
1447 Возвращает Menus->GenerateWidget(ContextMenu)
```

<a id="sym-833184"></a>

## SAvaLevelViewportStatusBarButtons::ToggleTextureOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1450 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleTextureOverlay()
```

AST · строки 1450–1461

```
1452 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1454 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleSnapping())
1456   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleTextureOverlay()
1457   Возвращает FReply::Handled()
1460 Возвращает FReply::Unhandled()
```

<a id="sym-833185"></a>

## SAvaLevelViewportStatusBarButtons::CanChangeGridSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1463 · function

```
bool SAvaLevelViewportStatusBarButtons::CanChangeGridSize() const
```

AST · строки 1463–1473

```
1465 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1467 Если (FrameAndWidget.IsValid())
1469   Возвращает FrameAndWidget.ViewportWidget->CanChangeGridSize()
1472 Возвращает false
```

<a id="sym-833186"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1475 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleOverlayColor() const
```

AST · строки 1475–1490

```
1477 Объявляет — using namespace UE::AvaLevelViewport::Private;
1479 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1481 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleOverlay())
1483   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1485     Возвращает AvaViewportSettings->bEnableViewportOverlay ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1489 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833187"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1492 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleOverlayEnabled() const
```

AST · строки 1492–1502

```
1494 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1496 Если (FrameAndWidget.IsValid())
1498   Возвращает FrameAndWidget.ViewportWidget->CanToggleOverlay()
1501 Возвращает false
```

<a id="sym-833188"></a>

## SAvaLevelViewportStatusBarButtons::ToggleOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1504 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleOverlay()
```

AST · строки 1504–1515

```
1506 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1508 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleOverlay())
1510   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleOverlay()
1511   Возвращает FReply::Handled()
1514 Возвращает FReply::Unhandled()
```

<a id="sym-833189"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1517 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesColor() const
```

AST · строки 1517–1532

```
1519 Объявляет — using namespace UE::AvaLevelViewport::Private;
1521 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1523 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleBoundingBox())
1525   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1527     Возвращает AvaViewportSettings->bEnableBoundingBoxes ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1531 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833190"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1534 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesEnabled() const
```

AST · строки 1534–1544

```
1536 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1538 Если (FrameAndWidget.IsValid())
1540   Возвращает FrameAndWidget.ViewportWidget->CanToggleBoundingBox()
1543 Возвращает false
```

<a id="sym-833191"></a>

## SAvaLevelViewportStatusBarButtons::ToggleBoundingBoxes

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1546 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleBoundingBoxes()
```

AST · строки 1546–1557

```
1548 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1550 Если (FrameAndWidget.IsValid())
1552   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleBoundingBox()
1553   Возвращает FReply::Handled()
1556 Возвращает FReply::Unhandled()
```

<a id="sym-833192"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1559 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsColor() const
```

AST · строки 1559–1571

```
1561 Объявляет — using namespace UE::AvaLevelViewport::Private;
1563 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1565 Если (FrameAndClient.IsValid() && FrameAndClient.ViewportClient->GetIsolateActorsOperation()->CanToggleIsolateActors())
1567   Возвращает FrameAndClient.ViewportClient->GetIsolateActorsOperation()->IsIsolatingActors() ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1570 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833193"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1573 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsEnabled() const
```

AST · строки 1573–1585

```
1575 Объявляет — using namespace UE::AvaLevelViewport::Private;
1577 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1579 Если (FrameAndClient.IsValid())
1581   Возвращает FrameAndClient.ViewportClient->GetIsolateActorsOperation()->CanToggleIsolateActors()
1584 Возвращает false
```

<a id="sym-833194"></a>

## SAvaLevelViewportStatusBarButtons::ToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1587 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleIsolateActors()
```

AST · строки 1587–1600

```
1589 Объявляет — using namespace UE::AvaLevelViewport::Private;
1591 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1593 Если (FrameAndClient.IsValid())
1595   Вызывает FrameAndClient.ViewportClient->GetIsolateActorsOperation()->ToggleIsolateActors()
1596   Возвращает FReply::Handled()
1599 Возвращает FReply::Unhandled()
```

<a id="sym-833195"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1602 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesColor() const
```

AST · строки 1602–1622

```
1604 Объявляет — using namespace UE::AvaLevelViewport::Private;
1606 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1608 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleSafeFrames())
1610   Если (!FrameAndWidget.ViewportWidget->CanToggleSafeFrames())
1612     Возвращает ViewportStatusBarButton::DisabledColor
1615   Если (const UAvaViewportSettings* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
1617     Возвращает AvaViewportSettings->bSafeFramesEnabled ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1621 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833196"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1624 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesEnabled() const
```

AST · строки 1624–1634

```
1626 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1628 Если (FrameAndWidget.IsValid())
1630   Возвращает FrameAndWidget.ViewportWidget->CanToggleSafeFrames()
1633 Возвращает false
```

<a id="sym-833197"></a>

## SAvaLevelViewportStatusBarButtons::ToggleSafeFrames

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1636 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleSafeFrames()
```

AST · строки 1636–1647

```
1638 Объявляет — const FAvaLevelViewportGuideFrameAndWidget FrameAndWidget(ViewportFrameWeak);
1640 Если (FrameAndWidget.IsValid() && FrameAndWidget.ViewportWidget->CanToggleSafeFrames())
1642   Вызывает FrameAndWidget.ViewportWidget->ExecuteToggleSafeFrames()
1643   Возвращает FReply::Handled()
1646 Возвращает FReply::Unhandled()
```

<a id="sym-833198"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGameViewColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1649 · function

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGameViewColor() const
```

AST · строки 1649–1661

```
1651 Объявляет — using namespace UE::AvaLevelViewport::Private;
1653 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1655 Если (FrameAndClient.IsValid())
1657   Возвращает FrameAndClient.ViewportClient->IsInGameView() ? ViewportStatusBarButton::ActiveColor : ViewportStatusBarButton::EnabledColor
1660 Возвращает ViewportStatusBarButton::DisabledColor
```

<a id="sym-833199"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGameViewEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1663 · function

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGameViewEnabled() const
```

AST · строки 1663–1668

```
1665 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1667 Возвращает FrameAndClient.IsValid()
```

<a id="sym-833200"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGameView

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.cpp, строка 1670 · function

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGameView()
```

AST · строки 1670–1689

```
1672 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
1674 Если (FrameAndClient.IsValid())
1676   Объявляет — const bool bNewGameModeValue = !FrameAndClient.ViewportClient->IsInGameView();
1678   Вызывает FrameAndClient.ViewportClient->SetGameView(bNewGameModeValue)
1680   Если (!bNewGameModeValue)
1682     Вызывает FrameAndClient.ViewportClient->ShowWidget(true)
1685   Возвращает FReply::Handled()
1688 Возвращает FReply::Unhandled()
```

<a id="sym-833201"></a>

## SAvaLevelViewportStatusBarButtons::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 17 · function

```
SAvaLevelViewportStatusBarButtons::SLATE_BEGIN_ARGS(SAvaLevelViewportStatusBarButtons)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-833202"></a>

## SAvaLevelViewportStatusBarButtons::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 18 · prototype

```
SAvaLevelViewportStatusBarButtons::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833203"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportFrameWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 22 · function

```
TSharedPtr<SAvaLevelViewportFrame> SAvaLevelViewportStatusBarButtons::GetViewportFrameWeak() const
```

Возвращает результат ViewportFrameWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает ViewportFrameWeak.Pin()
```

<a id="sym-833204"></a>

## SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 39 · prototype

```
void SAvaLevelViewportStatusBarButtons::CreateContextMenuWigets()
```

[Разбор связанной реализации](symbols-0834.md#sym-833136)

<a id="sym-833205"></a>

## SAvaLevelViewportStatusBarButtons::PopulateActorButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 41 · prototype

```
void SAvaLevelViewportStatusBarButtons::PopulateActorButtons(TSharedPtr<SHorizontalBox> InContainer)
```

[Разбор связанной реализации](symbols-0834.md#sym-833140)

<a id="sym-833206"></a>

## SAvaLevelViewportStatusBarButtons::PopulateViewportButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 42 · prototype

```
void SAvaLevelViewportStatusBarButtons::PopulateViewportButtons(TSharedPtr<SHorizontalBox> InContainer)
```

[Разбор связанной реализации](symbols-0834.md#sym-833141)

<a id="sym-833207"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 45 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetActorAlignmentColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833153)

Комментарий исходника

```
Actor
```

<a id="sym-833208"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 46 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetActorAlignmentEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833154)

<a id="sym-833209"></a>

## SAvaLevelViewportStatusBarButtons::GetActorAlignmentMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 47 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetActorAlignmentMenuContent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833155)

<a id="sym-833210"></a>

## SAvaLevelViewportStatusBarButtons::GetActorColorMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 48 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetActorColorMenuContent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833156)

<a id="sym-833211"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonMuteColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 50 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetAnimatorButtonMuteColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833157)

<a id="sym-833212"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonUnmuteColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 51 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetAnimatorButtonUnmuteColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833158)

<a id="sym-833213"></a>

## SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 52 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetAnimatorButtonEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833159)

<a id="sym-833214"></a>

## SAvaLevelViewportStatusBarButtons::EnableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 53 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::EnableAnimators()
```

[Разбор связанной реализации](symbols-0834.md#sym-833160)

<a id="sym-833215"></a>

## SAvaLevelViewportStatusBarButtons::DisableAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 54 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::DisableAnimators()
```

[Разбор связанной реализации](symbols-0834.md#sym-833161)

<a id="sym-833216"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 57 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetPostProcessEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833142)

Комментарий исходника

```
Post Process
```

<a id="sym-833217"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 58 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetPostProcessMenuContent()
```

[Разбор связанной реализации](symbols-0834.md#sym-833143)

<a id="sym-833218"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 60 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetPostProcessEnabledMenu(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833144)

<a id="sym-833219"></a>

## SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 61 · prototype

```
ECheckBoxState SAvaLevelViewportStatusBarButtons::GetPostProcessActiveMenu(const FToolMenuContext & InContext,EAvaViewportPostProcessType InPostProcessType) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833145)

<a id="sym-833220"></a>

## SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 62 · prototype

```
void SAvaLevelViewportStatusBarButtons::TogglePostProcessMenu(const FToolMenuContext & InContext,EAvaViewportPostProcessType InPostProcessType)
```

[Разбор связанной реализации](symbols-0834.md#sym-833146)

<a id="sym-833221"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 65 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833147)

Комментарий исходника

```
Viewport
```

<a id="sym-833222"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 66 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleViewportToolbarEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833148)

<a id="sym-833223"></a>

## SAvaLevelViewportStatusBarButtons::ToggleViewportToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 67 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleViewportToolbar()
```

[Разбор связанной реализации](symbols-0834.md#sym-833149)

<a id="sym-833224"></a>

## SAvaLevelViewportStatusBarButtons::GetHighResScreenshotColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 69 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetHighResScreenshotColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833150)

<a id="sym-833225"></a>

## SAvaLevelViewportStatusBarButtons::GetHighResScreenshotEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 70 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetHighResScreenshotEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833151)

<a id="sym-833226"></a>

## SAvaLevelViewportStatusBarButtons::HighResScreenshot

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 71 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::HighResScreenshot()
```

[Разбор связанной реализации](symbols-0834.md#sym-833152)

<a id="sym-833227"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGuidesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 73 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGuidesColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833169)

<a id="sym-833228"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGuidesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 74 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGuidesEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833170)

<a id="sym-833229"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGuides

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 75 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGuides()
```

[Разбор связанной реализации](symbols-0834.md#sym-833171)

<a id="sym-833230"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 77 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleOverlayColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833186)

<a id="sym-833231"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 78 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833187)

<a id="sym-833232"></a>

## SAvaLevelViewportStatusBarButtons::ToggleOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 79 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleOverlay()
```

[Разбор связанной реализации](symbols-0834.md#sym-833188)

<a id="sym-833233"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 81 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833189)

<a id="sym-833234"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 82 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleBoundingBoxesEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833190)

<a id="sym-833235"></a>

## SAvaLevelViewportStatusBarButtons::ToggleBoundingBoxes

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 83 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleBoundingBoxes()
```

[Разбор связанной реализации](symbols-0834.md#sym-833191)

<a id="sym-833236"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 85 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833192)

<a id="sym-833237"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 86 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleIsolateActorsEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833193)

<a id="sym-833238"></a>

## SAvaLevelViewportStatusBarButtons::ToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 87 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleIsolateActors()
```

[Разбор связанной реализации](symbols-0834.md#sym-833194)

<a id="sym-833239"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 89 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833195)

<a id="sym-833240"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 90 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleSafeFramesEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833196)

<a id="sym-833241"></a>

## SAvaLevelViewportStatusBarButtons::ToggleSafeFrames

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 91 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleSafeFrames()
```

[Разбор связанной реализации](symbols-0834.md#sym-833197)

<a id="sym-833242"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGameViewColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 93 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGameViewColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833198)

<a id="sym-833243"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGameViewEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 94 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGameViewEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833199)

<a id="sym-833244"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGameView

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 95 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGameView()
```

[Разбор связанной реализации](symbols-0834.md#sym-833200)

<a id="sym-833245"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSnapColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 97 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleSnapColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833162)

<a id="sym-833246"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleSnapEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 98 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleSnapEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833163)

<a id="sym-833247"></a>

## SAvaLevelViewportStatusBarButtons::ToggleSnap

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 99 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleSnap()
```

[Разбор связанной реализации](symbols-0834.md#sym-833164)

<a id="sym-833248"></a>

## SAvaLevelViewportStatusBarButtons::GetSnappingMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 101 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetSnappingMenuContent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833165)

<a id="sym-833249"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 103 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833166)

<a id="sym-833250"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 104 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleShapeEditorOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833167)

<a id="sym-833251"></a>

## SAvaLevelViewportStatusBarButtons::ToggleShapeEditorOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 105 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleShapeEditorOverlay()
```

[Разбор связанной реализации](symbols-0834.md#sym-833168)

<a id="sym-833252"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGridColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 107 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetToggleGridColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833172)

<a id="sym-833253"></a>

## SAvaLevelViewportStatusBarButtons::GetToggleGridEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 108 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetToggleGridEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833173)

<a id="sym-833254"></a>

## SAvaLevelViewportStatusBarButtons::ToggleGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 109 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleGrid()
```

[Разбор связанной реализации](symbols-0834.md#sym-833174)

<a id="sym-833255"></a>

## SAvaLevelViewportStatusBarButtons::GetGridMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 111 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetGridMenuContent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833175)

<a id="sym-833256"></a>

## SAvaLevelViewportStatusBarButtons::CanChangeGridSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 113 · prototype

```
bool SAvaLevelViewportStatusBarButtons::CanChangeGridSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833185)

<a id="sym-833257"></a>

## SAvaLevelViewportStatusBarButtons::OnGridSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 114 · prototype

```
void SAvaLevelViewportStatusBarButtons::OnGridSizeChanged(int32 InNewValue) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833176)

<a id="sym-833258"></a>

## SAvaLevelViewportStatusBarButtons::OnGridSizeCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 115 · prototype

```
void SAvaLevelViewportStatusBarButtons::OnGridSizeCommitted(int32 InNewValue,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833177)

<a id="sym-833259"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 117 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetViewportInfoEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833178)

<a id="sym-833260"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 118 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetViewportInfoColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833179)

<a id="sym-833261"></a>

## SAvaLevelViewportStatusBarButtons::GetViewportInfoWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 119 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetViewportInfoWidget() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833180)

<a id="sym-833262"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 121 · prototype

```
FSlateColor SAvaLevelViewportStatusBarButtons::GetTextureOverlayColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833181)

<a id="sym-833263"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 122 · prototype

```
bool SAvaLevelViewportStatusBarButtons::GetTextureOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833182)

<a id="sym-833264"></a>

## SAvaLevelViewportStatusBarButtons::GetTextureOverlayMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 123 · prototype

```
TSharedRef<SWidget> SAvaLevelViewportStatusBarButtons::GetTextureOverlayMenuContent()
```

[Разбор связанной реализации](symbols-0834.md#sym-833183)

<a id="sym-833265"></a>

## SAvaLevelViewportStatusBarButtons::ToggleTextureOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarButtons.h, строка 124 · prototype

```
FReply SAvaLevelViewportStatusBarButtons::ToggleTextureOverlay()
```

[Разбор связанной реализации](symbols-0834.md#sym-833184)

<a id="sym-833266"></a>

## UE::AvaLevelViewport::Private::GetKeyframeHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 21 · function

```
TSharedPtr<IDetailKeyframeHandler> UE::AvaLevelViewport::Private::GetKeyframeHandler()
```

AST · строки 21–43

```
23 Объявляет — static FName PropertyEditorModuleName("PropertyEditor");
24 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
26 Объявляет — TSharedPtr<IDetailsView> DetailView = nullptr;
28 Перебор — for (const FName& DetailViewId : FAvaLevelEditorUtils::GetDetailsViewNames())
30   Если (const TSharedPtr<IDetailsView> DetailViewIter = PropertyEditor.FindDetailView(DetailViewId))
32     Записывает в DetailView значение DetailViewIter
33     Выходит из ближайшего цикла или switch — break;
37 Если (!DetailView.IsValid())
39   Возвращает nullptr
42 Возвращает DetailView->GetKeyframeHandler()
```

<a id="sym-833267"></a>

## SAvaLevelViewportStatusBarTransformSettings::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 46 · function

```
void SAvaLevelViewportStatusBarTransformSettings::Construct(const FArguments & InArgs,TSharedPtr<SAvaLevelViewportFrame> InViewportFrame)
```

AST · строки 46–135

```
48 Записывает в ViewportFrameWeak значение InViewportFrame
49 Записывает в TransformDetails значение MakeShared<FAvaLevelViewportComponentTransformDetails>(InViewportFrame.IsValid() ? InViewportFrame->GetViewportClient() : nullptr)
50 Вызывает SetCanTick(true)
52 Объявляет — using namespace UE::AvaLevelViewport::Private;
54 Объявляет — auto CreateKeyframeButton = [this](int32 InIndex) { return SNew(SBox) .WidthOverride(ViewportStatusBarButton::ImageSize.X + 6.f) [ SNew(SButton) .ButtonStyle(ViewportStatusBarButton::Style) .ContentPadding(ViewportStatusBarButton::Margin) .OnClicked(this, &SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked, InIndex) .IsEnabled(this, &SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled, InIndex) .ToolTipText(this, &SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip, InIndex) [ SNew(SImage) .Image(this, &SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon, InIndex) .DesiredSizeOverride(ViewportStatusBarButton::ImageSize) ] ]; };
73 Операция — ChildSlot [ SNew(SBox) .WidthOverride(280.f) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(Switcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(EVerticalAlignment::VAlign_Center) [ CreateLocationWidgets() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ CreateKeyframeButton(0) ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(EVerticalAlignment::VAlign_Center) [ CreateRotationWidgets() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ CreateKeyframeButton(1) ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .FillWidth(1.f) [ CreateScaleWidgets() ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ CreateKeyframeButton(2) ] ] ] ]
134 Вызывает Switcher->SetActiveWidgetIndex(0)
```

<a id="sym-833268"></a>

## SAvaLevelViewportStatusBarTransformSettings::Construct::__anon762ab5d90102

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 55 · function

```
SAvaLevelViewportStatusBarTransformSettings::Construct::__anon762ab5d90102(int32 InIndex)
```

Лямбда AST · строки 55–71

```
54 Захват лямбды — [this]
56 Возвращает SNew(SBox) .WidthOverride(ViewportStatusBarButton::ImageSize.X + 6.f) [ SNew(SButton) .ButtonStyle(ViewportStatusBarButton::Style) .ContentPadding(ViewportStatusBarButton::Margin) .OnClicked(this, &SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked, InIndex) .IsEnabled(this, &SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled, InIndex) .ToolTipText(this, &SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip, InIndex) [ SNew(SImage) .Image(this, &SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon, InIndex) .DesiredSizeOverride(ViewportStatusBarButton::ImageSize) ] ]
```

<a id="sym-833269"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateLocationWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 137 · function

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateLocationWidgets()
```

AST · строки 137–175

```
139 Объявляет — using namespace UE::AvaLevelViewport::Private;
141 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
143 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ResetLocation, FAppStyle::GetBrush("EditorViewport.TranslateMode"), &SAvaLevelViewportStatusBarTransformSettings::OnResetLocationClicked, &SAvaLevelViewportStatusBarTransformSettings::IsResetLocationEnabled, &SAvaLevelViewportStatusBarTransformSettings::GetResetLocationColor ) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ TransformDetails->GetTransformBody().ToSharedRef() ] // "Spacer" for the scale button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(ViewportStatusBarButton::Padding) .WidthOverride(18.f) .HeightOverride(16.f) ]
```

<a id="sym-833270"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateRotationWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 177 · function

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateRotationWidgets()
```

AST · строки 177–214

```
179 Объявляет — using namespace UE::AvaLevelViewport::Private;
181 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
183 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ResetLocation, FAppStyle::GetBrush("EditorViewport.RotateMode"), &SAvaLevelViewportStatusBarTransformSettings::OnResetRotationClicked, &SAvaLevelViewportStatusBarTransformSettings::IsResetRotationEnabled, &SAvaLevelViewportStatusBarTransformSettings::GetResetRotationColor ) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ TransformDetails->GetRotationBody().ToSharedRef() ] // "Spacer" for the scale button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(ViewportStatusBarButton::Padding) .WidthOverride(18.f) .HeightOverride(16.f) ]
```

<a id="sym-833271"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateScaleWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 216 · function

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateScaleWidgets()
```

AST · строки 216–257

```
218 Объявляет — using namespace UE::AvaLevelViewport::Private;
220 Объявляет — const FAvaLevelViewportCommands& CommandsRef = FAvaLevelViewportCommands::GetInternal();
222 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ViewportStatusBarButton::Padding) [ ViewportStatusBarButton::MakeButton( this, CommandsRef.ResetScale, FAppStyle::GetBrush("EditorViewport.ScaleMode"), &SAvaLevelViewportStatusBarTransformSettings::OnResetScaleClicked, &SAvaLevelViewportStatusBarTransformSettings::IsResetScaleEnabled, &SAvaLevelViewportStatusBarTransformSettings::GetResetScaleColor ) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ TransformDetails->GetScaleBody().ToSharedRef() ] // Taken from + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(ViewportStatusBarButton::Padding) .VAlign(EVerticalAlignment::VAlign_Center) .WidthOverride(18.f) .HeightOverride(16.f) [ TransformDetails->GetPreserveScaleRatioWidget() ] ]
```

<a id="sym-833272"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateKeyframeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 259 · function

```
void SAvaLevelViewportStatusBarTransformSettings::CreateKeyframeButtons()
```

AST · строки 259–283

```
261 Если (KeyframeButtons.Num() == 3)
263   Завершает вызов без значения
266 Объявляет — using namespace UE::AvaLevelViewport::Private;
268 Объявляет — TConstArrayView<TSharedPtr<IPropertyHandle>> PropertyHandles = TransformDetails->GetPropertyHandles();
270 Если (PropertyHandles.Num() != 3)
272   Завершает вызов без значения
275 Вызывает KeyframeButtons.Reserve(3)
277 Объявляет — static const FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate KeyframeHandlerDelegate = FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate::CreateStatic(&GetKeyframeHandler);
280 Вызывает FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(KeyframeHandlerDelegate, PropertyHandles[0], KeyframeButtons)
281 Вызывает FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(KeyframeHandlerDelegate, PropertyHandles[1], KeyframeButtons)
282 Вызывает FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(KeyframeHandlerDelegate, PropertyHandles[2], KeyframeButtons)
```

<a id="sym-833273"></a>

## SAvaLevelViewportStatusBarTransformSettings::UpdateKeyframeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 285 · function

```
void SAvaLevelViewportStatusBarTransformSettings::UpdateKeyframeButtons()
```

AST · строки 285–315

```
287 Если (!TransformDetails.IsValid())
289   Вызывает KeyframeButtons.Reset()
290   Завершает вызов без значения
293 Объявляет — TConstArrayView<TWeakObjectPtr<UObject>> SelectedObjects = TransformDetails->GetSelectedObjects();
295 Если (SelectedObjects.Num() != 1)
297   Вызывает KeyframeButtons.Reset()
298   Завершает вызов без значения
301 Объявляет — UObject* SelectedObject = SelectedObjects[0].Get();
303 Если (!IsValid(SelectedObject) || SelectedObject == USceneComponent::StaticClass()->GetDefaultObject())
305   Вызывает KeyframeButtons.Reset()
306   Завершает вызов без значения
309 Если (KeyframeButtons.Num() == 3)
311   Завершает вызов без значения
314 Вызывает CreateKeyframeButtons()
```

<a id="sym-833274"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetLocationEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 317 · function

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetLocationEnabled() const
```

AST · строки 317–320

```
319 Возвращает TransformDetails.IsValid() && TransformDetails->GetSelectedActorCount() > 0
```

<a id="sym-833275"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetLocationColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 322 · function

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetLocationColor() const
```

AST · строки 322–326

```
324 Объявляет — using namespace UE::AvaLevelViewport::Private;
325 Возвращает IsResetLocationEnabled() ? ViewportStatusBarButton::EnabledColor : ViewportStatusBarButton::DisabledColor
```

<a id="sym-833276"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetLocationClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 328 · function

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetLocationClicked()
```

AST · строки 328–337

```
330 Если (TransformDetails.IsValid())
332   Вызывает TransformDetails->OnLocationResetClicked()
333   Возвращает FReply::Handled()
336 Возвращает FReply::Unhandled()
```

<a id="sym-833277"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetRotationEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 339 · function

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetRotationEnabled() const
```

AST · строки 339–342

```
341 Возвращает TransformDetails.IsValid() && TransformDetails->GetSelectedActorCount() > 0
```

<a id="sym-833278"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetRotationColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 344 · function

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetRotationColor() const
```

AST · строки 344–348

```
346 Объявляет — using namespace UE::AvaLevelViewport::Private;
347 Возвращает IsResetRotationEnabled() ? ViewportStatusBarButton::EnabledColor : ViewportStatusBarButton::DisabledColor
```

<a id="sym-833279"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetRotationClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 350 · function

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetRotationClicked()
```

AST · строки 350–359

```
352 Если (TransformDetails.IsValid())
354   Вызывает TransformDetails->OnRotationResetClicked()
355   Возвращает FReply::Handled()
358 Возвращает FReply::Unhandled()
```

<a id="sym-833280"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetScaleEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 361 · function

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetScaleEnabled() const
```

AST · строки 361–364

```
363 Возвращает TransformDetails.IsValid() && TransformDetails->GetSelectedActorCount() > 0
```

<a id="sym-833281"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetScaleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 366 · function

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetScaleColor() const
```

AST · строки 366–370

```
368 Объявляет — using namespace UE::AvaLevelViewport::Private;
369 Возвращает IsResetScaleEnabled() ? ViewportStatusBarButton::EnabledColor : ViewportStatusBarButton::DisabledColor
```

<a id="sym-833282"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetScaleClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 372 · function

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetScaleClicked()
```

AST · строки 372–381

```
374 Если (TransformDetails.IsValid())
376   Вызывает TransformDetails->OnScaleResetClicked()
377   Возвращает FReply::Handled()
380 Возвращает FReply::Unhandled()
```

<a id="sym-833283"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 383 · function

```
bool SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled(int32 InButtonIndex) const
```

AST · строки 383–391

```
385 Если (!KeyframeButtons.IsValidIndex(InButtonIndex))
387   Возвращает false
390 Возвращает KeyframeButtons[InButtonIndex].UIAction.CanExecute()
```

<a id="sym-833284"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 393 · function

```
const FSlateBrush * SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon(int32 InButtonIndex) const
```

AST · строки 393–406

```
395 Если (!KeyframeButtons.IsValidIndex(InButtonIndex))
397   Возвращает nullptr
400 Если (!KeyframeButtons[InButtonIndex].Icon.IsSet())
402   Возвращает nullptr
405 Возвращает KeyframeButtons[InButtonIndex].Icon.Get().GetIcon()
```

<a id="sym-833285"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 408 · function

```
FText SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip(int32 InButtonIndex) const
```

AST · строки 408–421

```
410 Если (!KeyframeButtons.IsValidIndex(InButtonIndex))
412   Возвращает FText::GetEmpty()
415 Если (!KeyframeButtons[InButtonIndex].Icon.IsSet())
417   Возвращает FText::GetEmpty()
420 Возвращает KeyframeButtons[InButtonIndex].ToolTip.Get()
```

<a id="sym-833286"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 423 · function

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked(int32 InButtonIndex)
```

AST · строки 423–438

```
425 Если (!KeyframeButtons.IsValidIndex(InButtonIndex))
427   Возвращает FReply::Handled()
430 Если (!KeyframeButtons[InButtonIndex].UIAction.CanExecute())
432   Возвращает FReply::Handled()
435 Вызывает KeyframeButtons[InButtonIndex].UIAction.Execute()
437 Возвращает FReply::Handled()
```

<a id="sym-833287"></a>

## SAvaLevelViewportStatusBarTransformSettings::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.cpp, строка 440 · function

```
void SAvaLevelViewportStatusBarTransformSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 440–474

```
442 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
444 Объявляет — const FAvaLevelViewportGuideFrameAndClient FrameAndClient(ViewportFrameWeak);
446 Если (FrameAndClient.IsValid())
448   Объявляет — UE::Widget::EWidgetMode Mode = FrameAndClient.ViewportClient->GetWidgetMode();
450   Если (Mode == UE::Widget::WM_None)
452     Вызывает Switcher->SetActiveWidgetIndex(0)
454   Иначе
454     Если (EnumHasAnyFlags(Mode, UE::Widget::WM_Rotate))
456       Вызывает Switcher->SetActiveWidgetIndex(1)
458     Иначе
458       Если (EnumHasAnyFlags(Mode, UE::Widget::WM_Scale))
460         Вызывает Switcher->SetActiveWidgetIndex(2)
462       Иначе
464         Вызывает Switcher->SetActiveWidgetIndex(0)
468 Если (TransformDetails.IsValid())
470   Вызывает TransformDetails->CacheTransform()
473 Вызывает UpdateKeyframeButtons()
```

<a id="sym-833288"></a>

## SAvaLevelViewportStatusBarTransformSettings::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 17 · function

```
SAvaLevelViewportStatusBarTransformSettings::SLATE_BEGIN_ARGS(SAvaLevelViewportStatusBarTransformSettings)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-833289"></a>

## SAvaLevelViewportStatusBarTransformSettings::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 18 · prototype

```
SAvaLevelViewportStatusBarTransformSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-833290"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetViewportFrameWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 21 · function

```
TSharedPtr<SAvaLevelViewportFrame> SAvaLevelViewportStatusBarTransformSettings::GetViewportFrameWeak() const
```

Возвращает результат ViewportFrameWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает ViewportFrameWeak.Pin()
```

<a id="sym-833291"></a>

## SAvaLevelViewportStatusBarTransformSettings::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 24 · prototype

```
void SAvaLevelViewportStatusBarTransformSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0834.md#sym-833287)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833292"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateLocationWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 33 · prototype

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateLocationWidgets()
```

[Разбор связанной реализации](symbols-0834.md#sym-833269)

<a id="sym-833293"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateRotationWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 34 · prototype

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateRotationWidgets()
```

[Разбор связанной реализации](symbols-0834.md#sym-833270)

<a id="sym-833294"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateScaleWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 35 · prototype

```
TSharedRef<SHorizontalBox> SAvaLevelViewportStatusBarTransformSettings::CreateScaleWidgets()
```

[Разбор связанной реализации](symbols-0834.md#sym-833271)

<a id="sym-833295"></a>

## SAvaLevelViewportStatusBarTransformSettings::CreateKeyframeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 37 · prototype

```
void SAvaLevelViewportStatusBarTransformSettings::CreateKeyframeButtons()
```

[Разбор связанной реализации](symbols-0834.md#sym-833272)

<a id="sym-833296"></a>

## SAvaLevelViewportStatusBarTransformSettings::UpdateKeyframeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 38 · prototype

```
void SAvaLevelViewportStatusBarTransformSettings::UpdateKeyframeButtons()
```

[Разбор связанной реализации](symbols-0834.md#sym-833273)

<a id="sym-833297"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetLocationEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 40 · prototype

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetLocationEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833274)

<a id="sym-833298"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetLocationColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 41 · prototype

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetLocationColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833275)

<a id="sym-833299"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetLocationClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 42 · prototype

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetLocationClicked()
```

[Разбор связанной реализации](symbols-0834.md#sym-833276)

<a id="sym-833300"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetRotationEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 44 · prototype

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetRotationEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833277)

<a id="sym-833301"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetRotationColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 45 · prototype

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetRotationColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833278)

<a id="sym-833302"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetRotationClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 46 · prototype

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetRotationClicked()
```

[Разбор связанной реализации](symbols-0834.md#sym-833279)

<a id="sym-833303"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsResetScaleEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 48 · prototype

```
bool SAvaLevelViewportStatusBarTransformSettings::IsResetScaleEnabled() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833280)

<a id="sym-833304"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetResetScaleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 49 · prototype

```
FSlateColor SAvaLevelViewportStatusBarTransformSettings::GetResetScaleColor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833281)

<a id="sym-833305"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnResetScaleClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 50 · prototype

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnResetScaleClicked()
```

[Разбор связанной реализации](symbols-0834.md#sym-833282)

<a id="sym-833306"></a>

## SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 52 · prototype

```
bool SAvaLevelViewportStatusBarTransformSettings::IsKeyframeEnabled(int32 InButtonIndex) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833283)

<a id="sym-833307"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 53 · prototype

```
const FSlateBrush * SAvaLevelViewportStatusBarTransformSettings::GetKeyframeIcon(int32 InButtonIndex) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833284)

<a id="sym-833308"></a>

## SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 54 · prototype

```
FText SAvaLevelViewportStatusBarTransformSettings::GetKeyframeToolTip(int32 InButtonIndex) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833285)

<a id="sym-833309"></a>

## SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportStatusBarTransformSettings.h, строка 55 · prototype

```
FReply SAvaLevelViewportStatusBarTransformSettings::OnKeyframeClicked(int32 InButtonIndex)
```

[Разбор связанной реализации](symbols-0834.md#sym-833286)

<a id="sym-833310"></a>

## SAvaLevelViewportTextureOverlay::SAvaLevelViewportTextureOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 11 · function

```
SAvaLevelViewportTextureOverlay::SAvaLevelViewportTextureOverlay()
```

AST · строки 11–14

```
12 Инициализирует — : TextureBrush((UObject*)nullptr, FVector2f::ZeroVector)
13 Пустое тело функции.
```

<a id="sym-833311"></a>

## SAvaLevelViewportTextureOverlay::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 16 · function

```
void SAvaLevelViewportTextureOverlay::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

AST · строки 16–28

```
18 Записывает в AvaLevelViewportClientWeak значение InAvaLevelViewportClient
19 Вызывает SetVisibility(EVisibility::HitTestInvisible)
20 Вызывает TextureStrong.Reset(nullptr)
22 Если (UAvaViewportSettings* AvaViewportSettings = GetMutableDefault<UAvaViewportSettings>())
24   Вызывает AvaViewportSettings->OnChange.AddSP(this, &SAvaLevelViewportTextureOverlay::OnAvaViewportSettingsChanged)
25   Вызывает SetTexture(AvaViewportSettings->TextureOverlayTexture.LoadSynchronous())
26   Вызывает SetOpacity(AvaViewportSettings->TextureOverlayOpacity)
```

<a id="sym-833312"></a>

## SAvaLevelViewportTextureOverlay::~SAvaLevelViewportTextureOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 30 · function

```
SAvaLevelViewportTextureOverlay::~SAvaLevelViewportTextureOverlay()
```

AST · строки 30–39

```
32 Если (UObjectInitialized())
34   Если (UAvaViewportSettings* AvaViewportSettings = GetMutableDefault<UAvaViewportSettings>())
36     Вызывает AvaViewportSettings->OnChange.RemoveAll(this)
```

<a id="sym-833313"></a>

## SAvaLevelViewportTextureOverlay::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 41 · function

```
int32 SAvaLevelViewportTextureOverlay::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 41–66

```
45 Записывает в InLayerId значение SCompoundWidget::OnPaint(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
48 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
50   Если (AvaViewportSettings->bEnableTextureOverlay)
52     Объявляет — UTexture* Texture = TextureStrong.Get();
54     Если (IsValid(Texture))
56       Если (TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin())
58         Вызывает DrawOverlay(InPaintArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, Texture, AvaViewportSettings->TextureOverlayOpacity, AvaViewportSettings->bTextureOverlayStretch)
65 Возвращает InLayerId
```

<a id="sym-833314"></a>

## SAvaLevelViewportTextureOverlay::DrawOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 68 · function

```
void SAvaLevelViewportTextureOverlay::DrawOverlay(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,UTexture * InTexture,float InOpacity,bool bInStretch) const
```

AST · строки 68–128

```
72 Объявляет — TSharedPtr<FAvaLevelViewportClient> AvaLevelViewportClient = AvaLevelViewportClientWeak.Pin();
74 Если (!AvaLevelViewportClient.IsValid())
76   Завершает вызов без значения
79 Объявляет — const FAvaVisibleArea& VisibleArea = AvaLevelViewportClient->GetZoomedVisibleArea();
81 Если (!VisibleArea.IsValid())
83   Завершает вызов без значения
86 Операция — ++InOutLayerId
88 Объявляет — const FVector2f Offset = AvaLevelViewportClient->GetCachedViewportOffset();
89 Объявляет — FVector2f DrawSize = VisibleArea.AbsoluteSize;
91 Если (!bInStretch)
93   Объявляет — const FVector2f TextureSize = TextureBrush.GetImageSize();
95   Если (!TextureSize.Equals(DrawSize))
97     Объявляет — const float VisibleAreaAspectRatio = DrawSize.X / DrawSize.Y;
98     Объявляет — const float TextureAspectRatio = TextureSize.X / TextureSize.Y;
100     Если (VisibleAreaAspectRatio > TextureAspectRatio)
102       Обновляет DrawSize.X операцией *= с TextureAspectRatio / VisibleAreaAspectRatio
104     Иначе
104       Если (VisibleAreaAspectRatio < TextureAspectRatio)
106         Обновляет DrawSize.Y операцией *= с VisibleAreaAspectRatio / TextureAspectRatio
111 Объявляет — const FVector2f TextureOffset = (VisibleArea.AbsoluteSize - DrawSize) * 0.5f;
112 Объявляет — const FVector2f TopLeft = VisibleArea.GetVisiblePosition(TextureOffset);
113 Объявляет — const FVector2f BottomRight = VisibleArea.GetVisiblePosition(VisibleArea.AbsoluteSize - TextureOffset);
115 Объявляет — const FPaintGeometry TextureGeometry = InAllottedGeometry.ToPaintGeometry( BottomRight - TopLeft, FSlateLayoutTransform(TopLeft + Offset) );
120 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InOutLayerId, TextureGeometry, &TextureBrush, ESlateDrawEffect::NoGamma, TextureBrush.TintColor.GetSpecifiedColor() )
```

<a id="sym-833315"></a>

## SAvaLevelViewportTextureOverlay::OnAvaViewportSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 130 · function

```
void SAvaLevelViewportTextureOverlay::OnAvaViewportSettingsChanged(const UAvaViewportSettings * InSettings,FName InSetting)
```

AST · строки 130–143

```
132 Объявляет — static const FName OverlayTextureName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, TextureOverlayTexture);
133 Объявляет — static const FName OverlayOpacity = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, TextureOverlayOpacity);
135 Если (InSetting == OverlayTextureName)
137   Вызывает SetTexture(InSettings->TextureOverlayTexture.LoadSynchronous())
139 Иначе
139   Если (InSetting == OverlayOpacity)
141     Вызывает SetOpacity(InSettings->TextureOverlayOpacity)
```

<a id="sym-833316"></a>

## SAvaLevelViewportTextureOverlay::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 145 · function

```
void SAvaLevelViewportTextureOverlay::SetTexture(UTexture * InTexture)
```

AST · строки 145–155

```
147 Вызывает TextureStrong.Reset(InTexture)
148 Вызывает TextureBrush.SetResourceObject(InTexture)
150 Если (InTexture)
152   Вызывает FTextureCompilingManager::Get().FinishCompilation({InTexture})
153   Вызывает TextureBrush.SetImageSize(FVector2f((float)InTexture->GetSurfaceWidth(), (float)InTexture->GetSurfaceHeight()))
```

<a id="sym-833317"></a>

## SAvaLevelViewportTextureOverlay::SetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.cpp, строка 157 · function

```
void SAvaLevelViewportTextureOverlay::SetOpacity(float InOpacity)
```

AST · строки 157–160

```
159 Записывает в TextureBrush.TintColor значение FSlateColor(FLinearColor(1.f, 1.f, 1.f, FMath::Clamp(InOpacity, 0.f, 1.f)))
```

<a id="sym-833318"></a>

## SAvaLevelViewportTextureOverlay::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 17 · function

```
SAvaLevelViewportTextureOverlay::SLATE_BEGIN_ARGS(SAvaLevelViewportTextureOverlay)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-833319"></a>

## SAvaLevelViewportTextureOverlay::SAvaLevelViewportTextureOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 21 · prototype

```
SLATE_END_ARGS () SAvaLevelViewportTextureOverlay::SAvaLevelViewportTextureOverlay()
```

Реализация для этой записи пока не установлена.

<a id="sym-833320"></a>

## SAvaLevelViewportTextureOverlay::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 24 · prototype

```
void SAvaLevelViewportTextureOverlay::Construct(const FArguments & InArgs,TSharedRef<FAvaLevelViewportClient> InAvaLevelViewportClient)
```

[Разбор связанной реализации](symbols-0834.md#sym-833311)

<a id="sym-833321"></a>

## SAvaLevelViewportTextureOverlay::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 27 · prototype

```
int32 SAvaLevelViewportTextureOverlay::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833313)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-833322"></a>

## SAvaLevelViewportTextureOverlay::DrawOverlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 36 · prototype

```
void SAvaLevelViewportTextureOverlay::DrawOverlay(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,UTexture * InTexture,float InOpacity,bool bInStretch) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833314)

<a id="sym-833323"></a>

## SAvaLevelViewportTextureOverlay::OnAvaViewportSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 39 · prototype

```
void SAvaLevelViewportTextureOverlay::OnAvaViewportSettingsChanged(const UAvaViewportSettings * InSettings,FName InSetting)
```

[Разбор связанной реализации](symbols-0834.md#sym-833315)

<a id="sym-833324"></a>

## SAvaLevelViewportTextureOverlay::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 41 · prototype

```
void SAvaLevelViewportTextureOverlay::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0834.md#sym-833316)

<a id="sym-833325"></a>

## SAvaLevelViewportTextureOverlay::SetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaLevelViewportTextureOverlay.h, строка 43 · prototype

```
void SAvaLevelViewportTextureOverlay::SetOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0834.md#sym-833317)

<a id="sym-833326"></a>

## UE::AvaLevelViewport::Private::GetEmptyXYDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 19 · function

```
const FText & UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static const FText EmptyXY = LOCTEXT("NoXY", "-");
22 Возвращает EmptyXY
```

<a id="sym-833327"></a>

## UE::AvaLevelViewport::Private::MakeXYDisplayText_By

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 25 · function

```
FText UE::AvaLevelViewport::Private::MakeXYDisplayText_By(float InX,float InY)
```

AST · строки 25–28

```
27 Возвращает FText::Format(LOCTEXT("XYDash", "{0} x {1}"), FMath::RoundToInt(InX), FMath::RoundToInt(InY))
```

<a id="sym-833328"></a>

## UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 30 · function

```
FText UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma(float InX,float InY)
```

AST · строки 30–33

```
32 Возвращает FText::Format(LOCTEXT("XYComma", "{0}, {1}"), FMath::RoundToInt(InX), FMath::RoundToInt(InY))
```

<a id="sym-833329"></a>

## SAvaViewportInfo::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 36 · function

```
TSharedRef<SAvaViewportInfo> SAvaViewportInfo::CreateInstance(const TSharedRef<IToolkitHost> & InToolkitHost)
```

Возвращает результат SNew с аргументами SAvaViewportInfo, InToolkitHost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает SNew(SAvaViewportInfo, InToolkitHost)
```

<a id="sym-833330"></a>

## SAvaViewportInfo::PrivateRegisterAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 41 · function

```
void SAvaViewportInfo::PrivateRegisterAttributes(struct FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-833331"></a>

## SAvaViewportInfo::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 45 · function

```
void SAvaViewportInfo::Construct(const FArguments & Args,const TSharedRef<IToolkitHost> & InToolkitHost)
```

AST · строки 45–172

```
47 Записывает в ToolkitHostWeak значение InToolkitHost
49 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(3.f, 3.f, 3.f, 10.f)) [ SNew(SGridPanel) +SGridPanel::Slot(1, 0) .Padding(FMargin(3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Viewport","Viewport")) ] +SGridPanel::Slot(2, 0) .Padding(FMargin(3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Virtual","Virtual")) ] +SGridPanel::Slot(0, 1) .Padding(FMargin(3.f)) [ SNew(STextBlock) .Text(LOCTEXT("Size","Size:")) ] +SGridPanel::Slot(1, 1) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetViewportSize) .ColorAndOpacity(FStyleColors::AccentBlue.GetSpecifiedColor()) ] +SGridPanel::Slot(2, 1) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetVirtualViewportSize) .ColorAndOpacity(FStyleColors::AccentGreen.GetSpecifiedColor()) ] +SGridPanel::Slot(0, 2) .Padding(FMargin(3.f)) [ SNew(STextBlock) .Text(LOCTEXT("VisibleArea","Visible Area:")) ] +SGridPanel::Slot(1, 2) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetViewportVisibleAreaSize) .ColorAndOpacity(FStyleColors::AccentBlue.GetSpecifiedColor()) ] +SGridPanel::Slot(2, 2) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetCanvasVisibleAreaSize) .ColorAndOpacity(FStyleColors::AccentGreen.GetSpecifiedColor()) ] +SGridPanel::Slot(0, 3) .Padding(FMargin(3.f)) [ SNew(STextBlock) .Text(LOCTEXT("CenterOffset","Center Offset:")) ] +SGridPanel::Slot(1, 3) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetViewportZoomOffset) .ColorAndOpacity(FStyleColors::AccentBlue.GetSpecifiedColor()) ] +SGridPanel::Slot(2, 3) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetCanvasZoomOffset) .ColorAndOpacity(FStyleColors::AccentGreen.GetSpecifiedColor()) ] +SGridPanel::Slot(0, 4) .Padding(FMargin(3.f)) [ SNew(STextBlock) .Text(LOCTEXT("Cursor","Cursor:")) ] +SGridPanel::Slot(1, 4) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetMouseLocation) .ColorAndOpacity(FStyleColors::AccentBlue.GetSpecifiedColor()) ] +SGridPanel::Slot(2, 4) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetVirtualMouseLocation) .ColorAndOpacity(FStyleColors::AccentGreen.GetSpecifiedColor()) ] +SGridPanel::Slot(0, 5) .Padding(FMargin(3.f)) [ SNew(STextBlock) .Text(LOCTEXT("Zoom","Zoom:")) ] +SGridPanel::Slot(1, 5) .Padding(FMargin(3.f)) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaViewportInfo::GetZoomLevel) ] ] ]
```

<a id="sym-833332"></a>

## SAvaViewportInfo::GetViewportSizeForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 174 · function

```
FVector2f SAvaViewportInfo::GetViewportSizeForActiveViewport() const
```

AST · строки 174–193

```
176 Объявляет — static const FVector2f Invalid = FVector2f::ZeroVector;
178 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin();
180 Если (!ToolkitHost.IsValid())
182   Возвращает Invalid
185 Объявляет — FEditorViewportClient* EditorViewportClient = ToolkitHost->GetEditorModeManager().GetFocusedViewportClient();
187 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
189   Возвращает AvaViewportClient->GetViewportSize()
192 Возвращает Invalid
```

<a id="sym-833333"></a>

## SAvaViewportInfo::GetVirtualSizeForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 195 · function

```
FIntPoint SAvaViewportInfo::GetVirtualSizeForActiveViewport() const
```

AST · строки 195–214

```
197 Объявляет — static const FIntPoint Invalid = FIntPoint::ZeroValue;
199 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin();
201 Если (!ToolkitHost.IsValid())
203   Возвращает Invalid
206 Объявляет — FEditorViewportClient* EditorViewportClient = ToolkitHost->GetEditorModeManager().GetFocusedViewportClient();
208 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
210   Возвращает AvaViewportClient->GetVirtualViewportSize()
213 Возвращает Invalid
```

<a id="sym-833334"></a>

## SAvaViewportInfo::GetVisibleAreaForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 216 · function

```
FAvaVisibleArea SAvaViewportInfo::GetVisibleAreaForActiveViewport() const
```

AST · строки 216–235

```
218 Объявляет — static const FAvaVisibleArea Invalid = FAvaVisibleArea();
220 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin();
222 Если (!ToolkitHost.IsValid())
224   Возвращает Invalid
227 Объявляет — FEditorViewportClient* EditorViewportClient = ToolkitHost->GetEditorModeManager().GetFocusedViewportClient();
229 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
231   Возвращает AvaViewportClient->GetZoomedVisibleArea()
234 Возвращает Invalid
```

<a id="sym-833335"></a>

## SAvaViewportInfo::GetMouseLocationOnViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 237 · function

```
FVector2f SAvaViewportInfo::GetMouseLocationOnViewport() const
```

AST · строки 237–256

```
239 Объявляет — static const FVector2f Invalid = FVector2f(-1, -1);
241 Объявляет — TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin();
243 Если (!ToolkitHost.IsValid())
245   Возвращает Invalid
248 Объявляет — FEditorViewportClient* EditorViewportClient = ToolkitHost->GetEditorModeManager().GetFocusedViewportClient();
250 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
252   Возвращает AvaViewportClient->GetConstrainedViewportMousePosition()
255 Возвращает Invalid
```

<a id="sym-833336"></a>

## SAvaViewportInfo::GetViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 258 · function

```
FText SAvaViewportInfo::GetViewportSize() const
```

AST · строки 258–268

```
260 Объявляет — const FVector2f& ViewportSize = GetViewportSizeForActiveViewport();
262 Если (FAvaViewportUtils::IsValidViewportSize(ViewportSize))
264   Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_By(FMath::RoundToInt(ViewportSize.X), FMath::RoundToInt(ViewportSize.Y))
267 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833337"></a>

## SAvaViewportInfo::GetVirtualViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 270 · function

```
FText SAvaViewportInfo::GetVirtualViewportSize() const
```

AST · строки 270–280

```
272 Объявляет — const FIntPoint VirtualSize = GetVirtualSizeForActiveViewport();
274 Если (FAvaViewportUtils::IsValidViewportSize(VirtualSize))
276   Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_By(VirtualSize.X, VirtualSize.Y)
279 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833338"></a>

## SAvaViewportInfo::GetViewportVisibleAreaSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 282 · function

```
FText SAvaViewportInfo::GetViewportVisibleAreaSize() const
```

AST · строки 282–292

```
284 Объявляет — const FAvaVisibleArea VisibleArea = GetVisibleAreaForActiveViewport();
286 Если (VisibleArea.IsValid() && VisibleArea.IsZoomedView())
288   Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_By(VisibleArea.VisibleSize.X, VisibleArea.VisibleSize.Y)
291 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833339"></a>

## SAvaViewportInfo::GetCanvasVisibleAreaSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 294 · function

```
FText SAvaViewportInfo::GetCanvasVisibleAreaSize() const
```

AST · строки 294–311

```
296 Объявляет — const FAvaVisibleArea VisibleArea = GetVisibleAreaForActiveViewport();
298 Если (VisibleArea.IsValid() && VisibleArea.IsZoomedView())
300   Объявляет — const FIntPoint CanvasSize = GetVirtualSizeForActiveViewport();
302   Если (FAvaViewportUtils::IsValidViewportSize(CanvasSize))
304     Объявляет — const FVector2f VisibleSize = VisibleArea.VisibleSize * static_cast<float>(CanvasSize.X) / VisibleArea.AbsoluteSize.X;
306     Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_By(VisibleSize.X, VisibleSize.Y)
310 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833340"></a>

## SAvaViewportInfo::GetViewportZoomOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 313 · function

```
FText SAvaViewportInfo::GetViewportZoomOffset() const
```

AST · строки 313–323

```
315 Объявляет — const FAvaVisibleArea VisibleArea = GetVisibleAreaForActiveViewport();
317 Если (VisibleArea.IsValid() && VisibleArea.IsOffset())
319   Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma(VisibleArea.Offset.X, VisibleArea.Offset.Y)
322 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833341"></a>

## SAvaViewportInfo::GetCanvasZoomOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 325 · function

```
FText SAvaViewportInfo::GetCanvasZoomOffset() const
```

AST · строки 325–342

```
327 Объявляет — const FAvaVisibleArea VisibleArea = GetVisibleAreaForActiveViewport();
329 Если (VisibleArea.IsValid() && VisibleArea.IsOffset())
331   Объявляет — const FIntPoint CanvasSize = GetVirtualSizeForActiveViewport();
333   Если (FAvaViewportUtils::IsValidViewportSize(CanvasSize))
335     Объявляет — const FVector2f CanvasOffset = VisibleArea.Offset * static_cast<float>(CanvasSize.X) / VisibleArea.AbsoluteSize.X;
337     Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma(CanvasOffset.X, CanvasOffset.Y)
341 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833342"></a>

## SAvaViewportInfo::GetMouseLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 344 · function

```
FText SAvaViewportInfo::GetMouseLocation() const
```

AST · строки 344–355

```
346 Объявляет — const FVector2f MouseLocation = GetMouseLocationOnViewport();
349 Если (MouseLocation.X < 0 || MouseLocation.Y < 0)
351   Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
354 Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma(MouseLocation.X, MouseLocation.Y)
```

<a id="sym-833343"></a>

## SAvaViewportInfo::GetVirtualMouseLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 357 · function

```
FText SAvaViewportInfo::GetVirtualMouseLocation() const
```

AST · строки 357–386

```
359 Объявляет — static const FText& Default = UE::AvaLevelViewport::Private::GetEmptyXYDisplayText();
361 Объявляет — FVector2f MouseLocation = GetMouseLocationOnViewport();
364 Если (MouseLocation.X < 0 || MouseLocation.Y < 0)
366   Возвращает Default
369 Объявляет — const FVector2f ViewportSize = GetViewportSizeForActiveViewport();
371 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
373   Возвращает Default
376 Объявляет — const FIntPoint CanvasSize = GetVirtualSizeForActiveViewport();
378 Если (!FAvaViewportUtils::IsValidViewportSize(CanvasSize))
380   Возвращает Default
383 Обновляет MouseLocation операцией *= с static_cast<float>(CanvasSize.X) / ViewportSize.X
385 Возвращает UE::AvaLevelViewport::Private::MakeXYDisplayText_Comma(MouseLocation.X, MouseLocation.Y)
```

<a id="sym-833344"></a>

## SAvaViewportInfo::GetZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.cpp, строка 388 · function

```
FText SAvaViewportInfo::GetZoomLevel() const
```

AST · строки 388–403

```
390 Объявляет — const FAvaVisibleArea VisibleArea = GetVisibleAreaForActiveViewport();
392 Если (VisibleArea.IsValid())
394   Объявляет — const int32 Percentage = FMath::RoundToInt(100.f / VisibleArea.GetVisibleAreaFraction());
396   Возвращает FText::Format( LOCTEXT("PercentFormat", "{0}%"), FText::AsNumber(Percentage) )
402 Возвращает UE::AvaLevelViewport::Private::GetEmptyXYDisplayText()
```

<a id="sym-833345"></a>

## SAvaViewportInfo::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 15 · function

```
SAvaViewportInfo::SLATE_DECLARE_WIDGET(SAvaViewportInfo,SCompoundWidget)
```

Границы Ctags · строки 15–17

```
17 Пустое тело функции.
```

<a id="sym-833346"></a>

## SAvaViewportInfo::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 21 · prototype

```
TSharedRef<SAvaViewportInfo> SAvaViewportInfo::CreateInstance(const TSharedRef<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0834.md#sym-833329)

<a id="sym-833347"></a>

## SAvaViewportInfo::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 23 · prototype

```
void SAvaViewportInfo::Construct(const FArguments & Args,const TSharedRef<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0834.md#sym-833331)

<a id="sym-833348"></a>

## SAvaViewportInfo::GetViewportSizeForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 28 · prototype

```
FVector2f SAvaViewportInfo::GetViewportSizeForActiveViewport() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833332)

<a id="sym-833349"></a>

## SAvaViewportInfo::GetVirtualSizeForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 29 · prototype

```
FIntPoint SAvaViewportInfo::GetVirtualSizeForActiveViewport() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833333)

<a id="sym-833350"></a>

## SAvaViewportInfo::GetVisibleAreaForActiveViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 30 · prototype

```
FAvaVisibleArea SAvaViewportInfo::GetVisibleAreaForActiveViewport() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833334)

<a id="sym-833351"></a>

## SAvaViewportInfo::GetMouseLocationOnViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 31 · prototype

```
FVector2f SAvaViewportInfo::GetMouseLocationOnViewport() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833335)

<a id="sym-833352"></a>

## SAvaViewportInfo::GetViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 33 · prototype

```
FText SAvaViewportInfo::GetViewportSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833336)

<a id="sym-833353"></a>

## SAvaViewportInfo::GetVirtualViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 34 · prototype

```
FText SAvaViewportInfo::GetVirtualViewportSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833337)

<a id="sym-833354"></a>

## SAvaViewportInfo::GetViewportVisibleAreaSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 35 · prototype

```
FText SAvaViewportInfo::GetViewportVisibleAreaSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833338)

<a id="sym-833355"></a>

## SAvaViewportInfo::GetCanvasVisibleAreaSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 36 · prototype

```
FText SAvaViewportInfo::GetCanvasVisibleAreaSize() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833339)

<a id="sym-833356"></a>

## SAvaViewportInfo::GetViewportZoomOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 37 · prototype

```
FText SAvaViewportInfo::GetViewportZoomOffset() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833340)

<a id="sym-833357"></a>

## SAvaViewportInfo::GetCanvasZoomOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 38 · prototype

```
FText SAvaViewportInfo::GetCanvasZoomOffset() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833341)

<a id="sym-833358"></a>

## SAvaViewportInfo::GetMouseLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 39 · prototype

```
FText SAvaViewportInfo::GetMouseLocation() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833342)

<a id="sym-833359"></a>

## SAvaViewportInfo::GetVirtualMouseLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 40 · prototype

```
FText SAvaViewportInfo::GetVirtualMouseLocation() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833343)

<a id="sym-833360"></a>

## SAvaViewportInfo::GetZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Private/Widgets/SAvaViewportInfo.h, строка 41 · prototype

```
FText SAvaViewportInfo::GetZoomLevel() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833344)

<a id="sym-833361"></a>

## FAvaLevelViewportCommands::GetExternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 10 · prototype

```
const FAvaLevelViewportCommands & FAvaLevelViewportCommands::GetExternal()
```

[Разбор связанной реализации](symbols-0833.md#sym-832085)

<a id="sym-833362"></a>

## FAvaLevelViewportCommands::GetInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 12 · prototype

```
const FAvaLevelViewportCommands & FAvaLevelViewportCommands::GetInternal()
```

[Разбор связанной реализации](symbols-0833.md#sym-832086)

<a id="sym-833363"></a>

## FAvaLevelViewportCommands::FAvaLevelViewportCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 14 · prototype

```
FAvaLevelViewportCommands::FAvaLevelViewportCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832087)

<a id="sym-833364"></a>

## FAvaLevelViewportCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 17 · prototype

```
void FAvaLevelViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832088)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-833365"></a>

## FAvaLevelViewportCommands::RegisterViewportCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 90 · prototype

```
void FAvaLevelViewportCommands::RegisterViewportCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832089)

<a id="sym-833366"></a>

## FAvaLevelViewportCommands::RegisterCameraCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 91 · prototype

```
void FAvaLevelViewportCommands::RegisterCameraCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832090)

<a id="sym-833367"></a>

## FAvaLevelViewportCommands::RegisterGridCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 92 · prototype

```
void FAvaLevelViewportCommands::RegisterGridCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832091)

<a id="sym-833368"></a>

## FAvaLevelViewportCommands::RegisterSnappingCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 93 · prototype

```
void FAvaLevelViewportCommands::RegisterSnappingCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832092)

<a id="sym-833369"></a>

## FAvaLevelViewportCommands::RegisterVirtualSizeCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 94 · prototype

```
void FAvaLevelViewportCommands::RegisterVirtualSizeCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832093)

<a id="sym-833370"></a>

## FAvaLevelViewportCommands::RegisterGuideCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 95 · prototype

```
void FAvaLevelViewportCommands::RegisterGuideCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832094)

<a id="sym-833371"></a>

## FAvaLevelViewportCommands::RegisterTransformCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 96 · prototype

```
void FAvaLevelViewportCommands::RegisterTransformCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832095)

<a id="sym-833372"></a>

## FAvaLevelViewportCommands::RegisterAnimatorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportCommands.h, строка 97 · prototype

```
void FAvaLevelViewportCommands::RegisterAnimatorCommands()
```

[Разбор связанной реализации](symbols-0833.md#sym-832096)

<a id="sym-833373"></a>

## FAvaLevelViewportLayoutEntity::FAvaLevelViewportLayoutEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 15 · prototype

```
FAvaLevelViewportLayoutEntity::FAvaLevelViewportLayoutEntity(const FAssetEditorViewportConstructionArgs & InArgs,TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0833.md#sym-832097)

<a id="sym-833374"></a>

## FAvaLevelViewportLayoutEntity::GetStaticType

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 17 · prototype

```
FName FAvaLevelViewportLayoutEntity::GetStaticType()
```

[Разбор связанной реализации](symbols-0833.md#sym-832098)

<a id="sym-833375"></a>

## FAvaLevelViewportLayoutEntity::AsLevelViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 20 · prototype

```
TSharedPtr<SLevelViewport> FAvaLevelViewportLayoutEntity::AsLevelViewport() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832099)

Комментарий исходника

```
~ Begin ILevelViewportLayoutEntity
```

<a id="sym-833376"></a>

## FAvaLevelViewportLayoutEntity::AsWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 21 · prototype

```
TSharedRef<SWidget> FAvaLevelViewportLayoutEntity::AsWidget() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832100)

<a id="sym-833377"></a>

## FAvaLevelViewportLayoutEntity::SetKeyboardFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 22 · prototype

```
void FAvaLevelViewportLayoutEntity::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-0833.md#sym-832101)

<a id="sym-833378"></a>

## FAvaLevelViewportLayoutEntity::OnLayoutDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 23 · prototype

```
void FAvaLevelViewportLayoutEntity::OnLayoutDestroyed()
```

[Разбор связанной реализации](symbols-0833.md#sym-832102)

<a id="sym-833379"></a>

## FAvaLevelViewportLayoutEntity::SaveConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 24 · prototype

```
void FAvaLevelViewportLayoutEntity::SaveConfig(const FString & InConfigSection)
```

[Разбор связанной реализации](symbols-0833.md#sym-832103)

<a id="sym-833380"></a>

## FAvaLevelViewportLayoutEntity::GetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 25 · prototype

```
FName FAvaLevelViewportLayoutEntity::GetType() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832104)

<a id="sym-833381"></a>

## FAvaLevelViewportLayoutEntity::TakeHighResScreenShot

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 26 · prototype

```
void FAvaLevelViewportLayoutEntity::TakeHighResScreenShot() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832105)

<a id="sym-833382"></a>

## FAvaLevelViewportLayoutEntity::GetLevelViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 27 · prototype

```
FLevelEditorViewportClient & FAvaLevelViewportLayoutEntity::GetLevelViewportClient() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832106)

<a id="sym-833383"></a>

## FAvaLevelViewportLayoutEntity::IsPlayInEditorViewportActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 28 · prototype

```
bool FAvaLevelViewportLayoutEntity::IsPlayInEditorViewportActive() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832107)

<a id="sym-833384"></a>

## FAvaLevelViewportLayoutEntity::RegisterGameViewportIfPIE

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 29 · prototype

```
void FAvaLevelViewportLayoutEntity::RegisterGameViewportIfPIE()
```

[Разбор связанной реализации](symbols-0833.md#sym-832108)

<a id="sym-833385"></a>

## FAvaLevelViewportLayoutEntity::GetViewportWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/AvaLevelViewportLayoutEntity.h, строка 33 · prototype

```
TSharedPtr<SLevelViewport> FAvaLevelViewportLayoutEntity::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-0833.md#sym-832109)

<a id="sym-833386"></a>

## FAvaViewportColorPickerActorClassRegistry::RegisterDefaultClassAdapter

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerActorClassRegistry.h, строка 17 · function

```
void FAvaViewportColorPickerActorClassRegistry::RegisterDefaultClassAdapter()
```

AST · строки 17–20

```
19 Вызывает RegisterClassAdapter<InClassType, TAvaViewportColorPickerActorAdapter<InClassType>>()
```

<a id="sym-833387"></a>

## FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerActorClassRegistry.h, строка 24 · function

```
void FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter(InArgTypes &&...InArgs)
```

AST · строки 24–27

```
26 Вызывает RegisterClassAdapter(InClassType::StaticClass(), MakeShared<InAdapterType>(Forward<InArgTypes>(InArgs)...))
```

<a id="sym-833388"></a>

## FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerActorClassRegistry.h, строка 29 · prototype

```
void FAvaViewportColorPickerActorClassRegistry::RegisterClassAdapter(UClass * InClass,const TSharedRef<IAvaViewportColorPickerAdapter> & InAdapter)
```

[Разбор связанной реализации](symbols-0833.md#sym-832173)

<a id="sym-833389"></a>

## FAvaViewportColorPickerActorClassRegistry::GetColorDataFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerActorClassRegistry.h, строка 31 · prototype

```
bool FAvaViewportColorPickerActorClassRegistry::GetColorDataFromActor(const AActor * InActor,FAvaColorChangeData & OutColorData)
```

[Разбор связанной реализации](symbols-0833.md#sym-832174)

<a id="sym-833390"></a>

## FAvaViewportColorPickerActorClassRegistry::ApplyColorDataToActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerActorClassRegistry.h, строка 33 · prototype

```
bool FAvaViewportColorPickerActorClassRegistry::ApplyColorDataToActor(AActor * InActor,const FAvaColorChangeData & InColorData)
```

[Разбор связанной реализации](symbols-0833.md#sym-832175)

<a id="sym-833391"></a>

## CAvaViewportColorPickable::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerAdapter.h, строка 16 · prototype

```
decltype(OutColorData=InConstActor.GetColorData (),InMutableActor.SetColorData (InColorData)) CAvaViewportColorPickable::Requires(const T & InConstActor,FAvaColorChangeData & OutColorData,T & InMutableActor,const FAvaColorChangeData & InColorData)
```

Реализация для этой записи пока не установлена.

<a id="sym-833392"></a>

## TAvaViewportColorPickerActorAdapter::~TAvaViewportColorPickerActorAdapter

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerAdapter.h, строка 27 · prototype

```
TAvaViewportColorPickerActorAdapter::~TAvaViewportColorPickerActorAdapter()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833393"></a>

## TAvaViewportColorPickerActorAdapter::GetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerAdapter.h, строка 30 · function

```
bool TAvaViewportColorPickerActorAdapter::GetColorData(const AActor & InActor,FAvaColorChangeData & OutColorData) const
```

AST · строки 30–38

```
32 Если (const T* CastedActor = Cast<T>(&InActor))
34   Записывает в OutColorData значение CastedActor->GetColorData()
35   Возвращает true
37 Возвращает false
```

<a id="sym-833394"></a>

## TAvaViewportColorPickerActorAdapter::SetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/AvaViewportColorPickerAdapter.h, строка 40 · function

```
void TAvaViewportColorPickerActorAdapter::SetColorData(AActor & InActor,const FAvaColorChangeData & InColorData) const
```

AST · строки 40–46

```
42 Если (T* CastedActor = Cast<T>(&InActor))
44   Вызывает CastedActor->SetColorData(InColorData)
```

<a id="sym-833395"></a>

## IAvaViewportColorPickerAdapter::~IAvaViewportColorPickerAdapter

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/IAvaViewportColorPickerAdapter.h, строка 10 · prototype

```
IAvaViewportColorPickerAdapter::~IAvaViewportColorPickerAdapter()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833396"></a>

## IAvaViewportColorPickerAdapter::GetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/IAvaViewportColorPickerAdapter.h, строка 12 · prototype

```
bool IAvaViewportColorPickerAdapter::GetColorData(const AActor & InActor,FAvaColorChangeData & OutColorData) const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833397"></a>

## IAvaViewportColorPickerAdapter::SetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/Public/ColorPicker/IAvaViewportColorPickerAdapter.h, строка 14 · prototype

```
void IAvaViewportColorPickerAdapter::SetColorData(AActor & InActor,const FAvaColorChangeData & InColorData) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833398"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Private/AvaMRQRundownPageSetting.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaMRQSequenceData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-833399"></a>

## UE::AvaMRQ::Private::FindPieInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Private/AvaMRQRundownPageSetting.cpp, строка 23 · function

```
int32 UE::AvaMRQ::Private::FindPieInstanceId(UWorld * InWorld)
```

AST · строки 23–35

```
25 Вызывает check(GEngine)
26 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
29   Если (WorldContext.WorldType == EWorldType::PIE && InWorld == WorldContext.World())
31     Возвращает WorldContext.PIEInstance
34 Возвращает INDEX_NONE
```

<a id="sym-833400"></a>

## UE::AvaMRQ::Private::RemovePiePrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Private/AvaMRQRundownPageSetting.cpp, строка 37 · function

```
FSoftObjectPath UE::AvaMRQ::Private::RemovePiePrefix(const FSoftObjectPath & InPiePath,int32 InPieInstanceId)
```

AST · строки 37–46

```
39 Объявляет — FString NewPath = InPiePath.ToString();
40 Если (FPackageName::GetLongPackageAssetName(NewPath).StartsWith(PLAYWORLD_PACKAGE_PREFIX))
42   Объявляет — FString PiePrefix = FString::Printf(TEXT("%s_%d_"), PLAYWORLD_PACKAGE_PREFIX, InPieInstanceId);
43   Записывает в NewPath значение NewPath.Replace(*PiePrefix, TEXT(""), ESearchCase::CaseSensitive)
45 Возвращает FSoftObjectPath(NewPath)
```

<a id="sym-833401"></a>

## UAvaMRQRundownPageSetting::SetupForPipelineImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Private/AvaMRQRundownPageSetting.cpp, строка 49 · function

```
void UAvaMRQRundownPageSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 49–144

```
51 Объявляет — UWorld* World = GetWorld();
52 Если (!InPipeline || !World)
54   Завершает вызов без значения
57 Объявляет — ULevelSequence* LevelSequence = InPipeline->GetTargetSequence();
58 Если (!LevelSequence)
60   Завершает вызов без значения
63 Объявляет — UAvaRundown* Rundown = RundownPage.Rundown.LoadSynchronous();
64 Если (!Rundown)
66   Вызывает UE_LOGF(LogAvaMRQSequenceData, Error , "Motion Design Rundown '%ls' was not valid and could not be loaded." , *RundownPage.Rundown.ToString())
69   Завершает вызов без значения
72 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(RundownPage.PageId);
73 Если (!Page.IsValidPage())
75   Вызывает UE_LOGF(LogAvaMRQSequenceData, Error , "Motion Design Rundown '%ls' did not have a valid page in %d." , *Rundown->GetFullName() , RundownPage.PageId)
79   Завершает вызов без значения
83 Объявляет — int32 PieInstanceId = UE::AvaMRQ::Private::FindPieInstanceId(World);
84 Если (PieInstanceId != INDEX_NONE)
86   Объявляет — FSoftObjectPath SourcePath = Page.GetAssetPath(Rundown);
87   Объявляет — FSoftObjectPath CurrentPath = UE::AvaMRQ::Private::RemovePiePrefix(World, PieInstanceId);
89   Если (CurrentPath != SourcePath)
91     Вызывает UE_LOGF(LogAvaMRQSequenceData, Error , "Asset path '%ls' in Page '%d' of Motion Design Rundown '%ls' did not match the provided PIE sanitized world path '%ls'" , *SourcePath.ToString() , Page.GetPageId() , *Rundown->GetFullName() , *CurrentPath.ToString())
97     Завершает вызов без значения
101 Объявляет — ULevel* const Level = World->PersistentLevel;
103 Объявляет — IAvaSceneInterface* Scene = UAvaSceneSubsystem::FindSceneInterface(Level);
104 Если (!Scene)
106   Вызывает UE_LOGF(LogAvaMRQSequenceData, Error , "Motion Design Scene Interface was not found in the provided World '%ls'." , *World->GetFullName())
109   Завершает вызов без значения
112 Объявляет — URemoteControlPreset* RemoteControlPreset = Scene->GetRemoteControlPreset();
113 Если (!RemoteControlPreset)
115   Вызывает UE_CLOGF(Scene->IsRemoteControlPresetExpectedToBePresent(), LogAvaMRQSequenceData, Error , "A Remote Control Preset was not found in the provided World '%ls'." , *World->GetFullName())
118   Завершает вызов без значения
121 Вызывает FAvaRemoteControlRebind::RebindUnboundEntities(RemoteControlPreset, Level)
123 Объявляет — const FAvaPlayableRemoteControlValues& RemoteControlValues = Page.GetRemoteControlValues();
128 Объявляет — TSet<FSoftObjectPath> ReferencedPaths;
130 Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(RemoteControlValues.EntityValues, ReferencedPaths)
131 Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(RemoteControlValues.ControllerValues, ReferencedPaths)
133 Перебор — for (const FSoftObjectPath& ReferencedPath : ReferencedPaths)
135   Если (!ReferencedPath.ResolveObject())
138     Вызывает ReferencedPath.TryLoad()
143 Вызывает RemoteControlValues.ApplyEntityValuesToRemoteControlPreset(RemoteControlPreset)
```

<a id="sym-833402"></a>

## UAvaMRQRundownPageSetting::UpdateTelemetry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Private/AvaMRQRundownPageSetting.cpp, строка 146 · function

```
void UAvaMRQRundownPageSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesMotionDesignRundown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в InTelemetry->bUsesMotionDesignRundown значение true
```

<a id="sym-833403"></a>

## UAvaMRQRundownPageSetting::SetupForPipelineImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Public/AvaMRQRundownPageSetting.h, строка 34 · prototype

```
void UAvaMRQRundownPageSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0834.md#sym-833401)

Комментарий исходника

```
~ Begin UMoviePipelineSetting
```

<a id="sym-833404"></a>

## UAvaMRQRundownPageSetting::IsValidOnShots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Public/AvaMRQRundownPageSetting.h, строка 35 · function

```
bool UAvaMRQRundownPageSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-833405"></a>

## UAvaMRQRundownPageSetting::IsValidOnPrimary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Public/AvaMRQRundownPageSetting.h, строка 36 · function

```
bool UAvaMRQRundownPageSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-833406"></a>

## UAvaMRQRundownPageSetting::UpdateTelemetry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/Public/AvaMRQRundownPageSetting.h, строка 37 · prototype

```
void UAvaMRQRundownPageSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833402)

<a id="sym-833407"></a>

## FAvaMRQEditorCommands::FAvaMRQEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorCommands.cpp, строка 8 · function

```
FAvaMRQEditorCommands::FAvaMRQEditorCommands()
```

AST · строки 8–14

```
9 Инициализирует — : TCommands<FAvaMRQEditorCommands>(TEXT("AvaMRQEditor") , LOCTEXT("MotionDesignMRQEditorCommands", "Motion Design MRQ Editor Commands") , NAME_None , FAvaMRQEditorStyle::Get().GetStyleSetName())
13 Пустое тело функции.
```

<a id="sym-833408"></a>

## FAvaMRQEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorCommands.cpp, строка 16 · function

```
void FAvaMRQEditorCommands::RegisterCommands()
```

Текст тела в диапазоне Ctags · строки 16–23

```
18 Строка реализации — UI_COMMAND(RenderSelectedPages
19 Строка реализации — , "Render Selected Pages"
20 Строка реализации — , "Renders all the selected pages"
21 Строка реализации — , EUserInterfaceActionType::Button
22 Строка реализации — , FInputChord())
```

<a id="sym-833409"></a>

## FAvaMRQEditorCommands::FAvaMRQEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorCommands.h, строка 10 · prototype

```
FAvaMRQEditorCommands::FAvaMRQEditorCommands()
```

[Разбор связанной реализации](symbols-0834.md#sym-833407)

<a id="sym-833410"></a>

## FAvaMRQEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorCommands.h, строка 13 · prototype

```
void FAvaMRQEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0834.md#sym-833408)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-833411"></a>

## FAvaMRQEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 13 · function

```
void FAvaMRQEditorModule::StartupModule()
```

AST · строки 13–27

```
15 Вызывает FAvaMRQEditorCommands::Register()
17 Объявляет — TSharedPtr<FExtensibilityManager> RundownToolbarExtensibility = IAvaMediaEditorModule::Get().GetRundownToolBarExtensibilityManager();
18 Если (RundownToolbarExtensibility.IsValid())
20   Записывает в RundownToolbarExtensibilityWeak значение RundownToolbarExtensibility
22   Объявляет — TArray<FAssetEditorExtender>& ExtenderDelegates = RundownToolbarExtensibility->GetExtenderDelegates();
23   Вызывает ExtenderDelegates.Add(FAssetEditorExtender::CreateStatic(&FAvaMRQEditorModule::ExtendRundownToolbar))
25   Записывает в RundownToolbarExtenderHandle значение ExtenderDelegates.Last().GetHandle()
```

<a id="sym-833412"></a>

## FAvaMRQEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 29 · function

```
void FAvaMRQEditorModule::ShutdownModule()
```

AST · строки 29–45

```
31 Вызывает FAvaMRQEditorCommands::Unregister()
33 Если (TSharedPtr<FExtensibilityManager> RundownToolbarExtensibility = RundownToolbarExtensibilityWeak.Pin())
35   Если (RundownToolbarExtenderHandle.IsValid())
37     Вызывает RundownToolbarExtensibility->GetExtenderDelegates().RemoveAll([this](const FAssetEditorExtender& InExtender) { return InExtender.GetHandle() == RundownToolbarExtenderHandle; })
41     Вызывает RundownToolbarExtenderHandle.Reset()
43   Вызывает RundownToolbarExtensibilityWeak.Reset()
```

<a id="sym-833413"></a>

## FAvaMRQEditorModule::ShutdownModule::__anondefa50fe0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 38 · function

```
FAvaMRQEditorModule::ShutdownModule::__anondefa50fe0102(const FAssetEditorExtender& InExtender)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Возвращает InExtender.GetHandle() == RundownToolbarExtenderHandle
```

<a id="sym-833414"></a>

## FAvaMRQEditorModule::ExtendRundownToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 47 · function

```
TSharedRef<FExtender> FAvaMRQEditorModule::ExtendRundownToolbar(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > InObjects)
```

AST · строки 47–94

```
49 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
51 Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
52 Если (!AssetEditorSubsystem)
54   Возвращает Extender
57 Объявляет — TSharedRef<FAvaMRQRundownContext> Context = MakeShared<FAvaMRQRundownContext>();
58 Вызывает Context->RundownEditors.Reserve(InObjects.Num())
60 Объявляет — const FName RundownEditorName = TEXT("AvaRundownEditor");
63 Перебор — for (UObject* Object : InObjects)
65   Если (UAvaRundown* Rundown = Cast<UAvaRundown>(Object))
67     Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(Rundown, /*bFocusIfOpen*/false);
68     Если (!AssetEditor || AssetEditor->GetEditorName() != RundownEditorName)
70       Переходит к следующей итерации — continue;
73     Объявляет — FAvaRundownEditor* RundownEditor = static_cast<FAvaRundownEditor*>(AssetEditor);
74     Вызывает Context->RundownEditors.Add(StaticCastWeakPtr<FAvaRundownEditor>(RundownEditor->AsWeak()))
78 Если (Context->RundownEditors.IsEmpty())
80   Возвращает Extender
83 Вызывает Extender->AddToolBarExtension("Pages" , EExtensionHook::After , CreateRundownActions(Context) , FToolBarExtensionDelegate::CreateLambda([](FToolBarBuilder& ToolbarBuilder) { const FAvaMRQEditorCommands& MRQEditorCommands = FAvaMRQEditorCommands::Get(); ToolbarBuilder.AddToolBarButton(MRQEditorCommands.RenderSelectedPages); }) )
93 Возвращает Extender
```

<a id="sym-833415"></a>

## FAvaMRQEditorModule::ExtendRundownToolbar::__anondefa50fe0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 87 · function

```
FAvaMRQEditorModule::ExtendRundownToolbar::__anondefa50fe0202(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — []
88 Объявляет — const FAvaMRQEditorCommands& MRQEditorCommands = FAvaMRQEditorCommands::Get();
89 Вызывает ToolbarBuilder.AddToolBarButton(MRQEditorCommands.RenderSelectedPages)
```

<a id="sym-833416"></a>

## FAvaMRQEditorModule::CreateRundownActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 96 · function

```
TSharedRef<FUICommandList> FAvaMRQEditorModule::CreateRundownActions(TSharedRef<FAvaMRQRundownContext> InContext)
```

AST · строки 96–118

```
98 Объявляет — const FAvaMRQEditorCommands& MRQEditorCommands = FAvaMRQEditorCommands::Get();
100 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShared<FUICommandList>();
102 Объявляет — static auto HasAnySelectedPage = [](const TWeakPtr<const FAvaRundownEditor>& InRundownEditorWeak) { TSharedPtr<const FAvaRundownEditor> RundownEditor = InRundownEditorWeak.Pin(); return RundownEditor.IsValid() && RundownEditor->GetSelectedPagesOnActiveSubListWidget().Num() > 0; };
108 Объявляет — FCanExecuteAction CanExecuteSelectedPageAction = FCanExecuteAction::CreateLambda([InContext] { return InContext->RundownEditors.ContainsByPredicate(HasAnySelectedPage); });
113 Вызывает CommandList->MapAction(MRQEditorCommands.RenderSelectedPages , FExecuteAction::CreateLambda([InContext]{ FAvaMRQEditorRundownUtils::RenderSelectedPages(InContext->RundownEditors); }) , CanExecuteSelectedPageAction)
117 Возвращает CommandList
```

<a id="sym-833417"></a>

## FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 103 · function

```
FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0302(const TWeakPtr<const FAvaRundownEditor>& InRundownEditorWeak)
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — []
104 Объявляет — TSharedPtr<const FAvaRundownEditor> RundownEditor = InRundownEditorWeak.Pin();
105 Возвращает RundownEditor.IsValid() && RundownEditor->GetSelectedPagesOnActiveSubListWidget().Num() > 0
```

<a id="sym-833418"></a>

## FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 109 · function

```
FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0402
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [InContext]
110 Возвращает InContext->RundownEditors.ContainsByPredicate(HasAnySelectedPage)
```

<a id="sym-833419"></a>

## FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.cpp, строка 114 · function

```
FAvaMRQEditorModule::CreateRundownActions::__anondefa50fe0502
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [InContext]
114 Вызывает FAvaMRQEditorRundownUtils::RenderSelectedPages(InContext->RundownEditors)
```

<a id="sym-833420"></a>

## FAvaMRQEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.h, строка 25 · prototype

```
void FAvaMRQEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0834.md#sym-833411)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-833421"></a>

## FAvaMRQEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.h, строка 26 · prototype

```
void FAvaMRQEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0834.md#sym-833412)

<a id="sym-833422"></a>

## FAvaMRQEditorModule::ExtendRundownToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.h, строка 29 · prototype

```
TSharedRef<FExtender> FAvaMRQEditorModule::ExtendRundownToolbar(const TSharedRef<FUICommandList> InCommandList,const TArray<UObject * > InObjects)
```

[Разбор связанной реализации](symbols-0834.md#sym-833414)

<a id="sym-833423"></a>

## FAvaMRQEditorModule::CreateRundownActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorModule.h, строка 31 · prototype

```
TSharedRef<FUICommandList> FAvaMRQEditorModule::CreateRundownActions(TSharedRef<FAvaMRQRundownContext> InContext)
```

[Разбор связанной реализации](symbols-0834.md#sym-833416)

<a id="sym-833424"></a>

## FAvaMRQEditorRundownUtils::RenderSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundownUtils.h, строка 12 · prototype

```
void FAvaMRQEditorRundownUtils::RenderSelectedPages(TConstArrayView<TWeakPtr<const FAvaRundownEditor>> InRundownEditors)
```

[Разбор связанной реализации](symbols-0834.md#sym-833436)

<a id="sym-833425"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaMRQEditorRundown,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-833426"></a>

## UE::AvaMRQEditor::Private::CleanupRootedWorlds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 18 · function

```
void UE::AvaMRQEditor::Private::CleanupRootedWorlds(TConstArrayView<TWeakObjectPtr<UWorld>> InRootedWorlds)
```

AST · строки 18–27

```
20 Перебор — for (const TWeakObjectPtr<UWorld>& RootedWorldWeak : InRootedWorlds)
22   Если (UWorld* const RootedWorld = RootedWorldWeak.Get())
24     Вызывает RootedWorld->RemoveFromRoot()
```

<a id="sym-833427"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::FAvaMRQScopedRender

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 31 · function

```
UE::AvaMRQEditor::Private::FAvaMRQScopedRender::FAvaMRQScopedRender()
```

AST · строки 31–40

```
33 Записывает в QueueSubsystem значение GEditor ? GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>() : nullptr
34 Вызывает ensureMsgf(QueueSubsystem, TEXT("Not able to access UMoviePipelineQueueSubsystem (returned null)"))
37 Объявляет — const UAvaMRQEditorSettings* MRQEditorSettings = GetDefault<UAvaMRQEditorSettings>();
38 Вызывает check(MRQEditorSettings)
39 Записывает в PresetConfig значение MRQEditorSettings->PresetConfig.LoadSynchronous()
```

<a id="sym-833428"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::~FAvaMRQScopedRender

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 42 · function

```
UE::AvaMRQEditor::Private::FAvaMRQScopedRender::~FAvaMRQScopedRender()
```

AST · строки 42–55

```
44 Если (JobAllocationCount > 0)
46   Объявляет — UMoviePipelineExecutorBase* Executor = QueueSubsystem->RenderQueueWithExecutor(UMoviePipelinePIEExecutor::StaticClass());
47   Если (Executor && !RootedWorlds.IsEmpty())
49     Вызывает Executor->OnExecutorFinished().AddLambda([RootedWorlds = MoveTemp(RootedWorlds)](UMoviePipelineExecutorBase*, bool) { CleanupRootedWorlds(RootedWorlds); })
```

<a id="sym-833429"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::~FAvaMRQScopedRender::__anon9066520a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 50 · function

```
UE::AvaMRQEditor::Private::FAvaMRQScopedRender::~FAvaMRQScopedRender::__anon9066520a0102(UMoviePipelineExecutorBase*, bool)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [RootedWorlds = MoveTemp(RootedWorlds)]
51 Вызывает CleanupRootedWorlds(RootedWorlds)
```

<a id="sym-833430"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::AllocateJob

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 57 · function

```
UMoviePipelineExecutorJob * UE::AvaMRQEditor::Private::FAvaMRQScopedRender::AllocateJob()
```

AST · строки 57–79

```
59 Объявляет — UMoviePipelineQueue* const Queue = QueueSubsystem->GetQueue();
60 Если (!Queue)
62   Возвращает nullptr
64 Если (JobAllocationCount == 0)
66   Вызывает Queue->DeleteAllJobs()
68 Если (UMoviePipelineExecutorJob* Job = Queue->AllocateNewJob(UMoviePipelineExecutorJob::StaticClass()))
70   Объявляет — UMoviePipelinePrimaryConfig* Config = Job->GetConfiguration();
71   Если (PresetConfig && Config)
73     Вызывает Config->CopyFrom(PresetConfig)
75   Операция — ++JobAllocationCount
76   Возвращает Job
78 Возвращает nullptr
```

<a id="sym-833431"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 81 · function

```
bool UE::AvaMRQEditor::Private::FAvaMRQScopedRender::IsValid() const
```

AST · строки 81–84

```
83 Возвращает ::IsValid(QueueSubsystem) && ::IsValid(QueueSubsystem->GetQueue())
```

<a id="sym-833432"></a>

## UE::AvaMRQEditor::Private::FAvaMRQScopedRender::EnsureRootedWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 86 · function

```
void UE::AvaMRQEditor::Private::FAvaMRQScopedRender::EnsureRootedWorld(UWorld * InWorldChecked)
```

AST · строки 86–94

```
88 Вызывает check(InWorldChecked)
89 Если (!InWorldChecked->IsRooted())
91   Вызывает InWorldChecked->AddToRoot()
92   Вызывает RootedWorlds.Add(InWorldChecked)
```

<a id="sym-833433"></a>

## UE::AvaMRQEditor::Private::RenderSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 106 · function

```
void UE::AvaMRQEditor::Private::RenderSequence(FAvaMRQScopedRender & InScopedRender,UWorld * InWorld,const UAvaRundown & InRundown,const FAvaRundownPage & InPage,UAvaSequence * InSequence)
```

AST · строки 106–143

```
108 Если (!InSequence)
110   Завершает вызов без значения
113 Объявляет — UMoviePipelineExecutorJob* Job = InScopedRender.AllocateJob();
114 Если (!Job)
116   Завершает вызов без значения
119 Объявляет — constexpr const TCHAR* Separator = TEXT("-");
121 Записывает в Job->JobName значение InRundown.GetName() + Separator + TEXT("Page_") + FString::FromInt(InPage.GetPageId()) + Separator + InSequence->GetName()
122 Записывает в Job->Map значение InWorld
123 Вызывает Job->SetSequence(InSequence)
125 Объявляет — UMoviePipelinePrimaryConfig* MRQConfig = Job->GetConfiguration();
126 Вызывает check(MRQConfig)
128 Объявляет — auto CreatePipelineSetting = [MRQConfig]<typename InSettingType>(InSettingType*& OutSettings) { OutSettings = Cast<InSettingType>(MRQConfig->FindOrAddSettingByClass(InSettingType::StaticClass())); };
133 Объявляет — UAvaMRQRundownPageSetting* RundownPageSetting;
134 Вызывает CreatePipelineSetting(RundownPageSetting)
135 Записывает в RundownPageSetting->RundownPage.Rundown значение const_cast<UAvaRundown*>(&InRundown)
136 Записывает в RundownPageSetting->RundownPage.PageId значение InPage.GetPageId()
138 Вызывает UE_LOGF(LogAvaMRQEditorRundown, Log , "New MRQ Job '%ls' created for World '%ls' and LevelSequence '%ls'" , *Job->GetFullName() , *InWorld->GetFullName() , *InSequence->GetFullName())
```

<a id="sym-833434"></a>

## UE::AvaMRQEditor::Private::RenderPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 145 · function

```
void UE::AvaMRQEditor::Private::RenderPage(FAvaMRQScopedRender & InScopedRender,const UAvaRundown & InRundown,const FAvaRundownPage & InPage)
```

AST · строки 145–186

```
147 Объявляет — FSoftObjectPath PageAssetPath = InPage.GetAssetPath(&InRundown);
148 Если (!FAvaPlaybackUtils::IsMapAsset(PageAssetPath.GetLongPackageName()))
150   Вызывает UE_LOGF(LogAvaMRQEditorRundown, Error , "Page asset path '%ls' (Page Id: '%d', Rundown '%ls) is not a map asset and will not be processed" , *PageAssetPath.ToString() , InPage.GetPageId() , *InRundown.GetName())
155   Завершает вызов без значения
158 Объявляет — UWorld* const World = Cast<UWorld>(PageAssetPath.TryLoad());
159 Если (!World)
161   Вызывает UE_LOGF(LogAvaMRQEditorRundown, Error , "World path '%ls' (Page Id: '%d', Rundown '%ls) did not load a valid world and will not be processed" , *PageAssetPath.ToString() , InPage.GetPageId() , *InRundown.GetName())
166   Завершает вызов без значения
168 Вызывает InScopedRender.EnsureRootedWorld(World)
170 Объявляет — IAvaSceneInterface* SceneInterface = UAvaSceneSubsystem::FindSceneInterface(World->PersistentLevel);
171 Если (!SceneInterface || !SceneInterface->GetSequenceProvider())
173   Вызывает UE_LOGF(LogAvaMRQEditorRundown, Error , "World '%ls' (Page Id: '%d', Rundown '%ls) did not have a valid Scene Interface to retrieve the Sequences so will not be processed" , *PageAssetPath.ToString() , InPage.GetPageId() , *InRundown.GetName())
178   Завершает вызов без значения
181 Объявляет — TConstArrayView<UAvaSequence*> Sequences = SceneInterface->GetSequenceProvider()->GetSequences();
182 Перебор — for (UAvaSequence* Sequence : Sequences)
184   Вызывает RenderSequence(InScopedRender, World, InRundown, InPage, Sequence)
```

<a id="sym-833435"></a>

## UE::AvaMRQEditor::Private::RenderPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 188 · function

```
void UE::AvaMRQEditor::Private::RenderPages(FAvaMRQScopedRender & InScopedRender,const UAvaRundown & InRundown,TConstArrayView<int32> InPageIds)
```

AST · строки 188–219

```
190 Объявляет — TSet<int32> ProcessedPages;
191 Вызывает ProcessedPages.Reserve(InPageIds.Num())
193 Перебор — for (int32 PageId : InPageIds)
195   Объявляет — bool bIsAlreadyInSet = false;
196   Вызывает ProcessedPages.Add(PageId, &bIsAlreadyInSet)
198   Если (bIsAlreadyInSet)
200     Вызывает UE_LOGF(LogAvaMRQEditorRundown, Warning , "Page Id '%d' is repeated in the page ids to export for Rundown '%ls' and will not be processed multiple times" , PageId , *InRundown.GetName())
204     Переходит к следующей итерации — continue;
207   Объявляет — const FAvaRundownPage& Page = InRundown.GetPage(PageId);
208   Если (!Page.IsValidPage())
210     Вызывает UE_LOGF(LogAvaMRQEditorRundown, Warning , "Page Id '%d' is invalid for Rundown '%ls' and will not be processed" , PageId , *InRundown.GetName())
214     Переходит к следующей итерации — continue;
217   Вызывает RenderPage(InScopedRender, InRundown, Page)
```

<a id="sym-833436"></a>

## FAvaMRQEditorRundownUtils::RenderSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorRundowntUtils.cpp, строка 222 · function

```
void FAvaMRQEditorRundownUtils::RenderSelectedPages(TConstArrayView<TWeakPtr<const FAvaRundownEditor>> InRundownEditors)
```

AST · строки 222–264

```
224 Если (InRundownEditors.IsEmpty())
226   Завершает вызов без значения
229 Объявляет — using namespace UE::AvaMRQEditor;
230 Объявляет — TSet<TWeakPtr<const FAvaRundownEditor>> ProcessedRundownEditors;
231 Вызывает ProcessedRundownEditors.Reserve(InRundownEditors.Num())
233 Объявляет — Private::FAvaMRQScopedRender ScopedRender;
234 Если (!ScopedRender.IsValid())
236   Завершает вызов без значения
239 Перебор — for (TWeakPtr<const FAvaRundownEditor> RundownEditorWeak : InRundownEditors)
241   Объявляет — TSharedPtr<const FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
242   Если (!RundownEditor || !RundownEditor->IsRundownValid())
244     Переходит к следующей итерации — continue;
247   Объявляет — UAvaRundown* Rundown = RundownEditor->GetRundown();
248   Вызывает check(Rundown)
250   Объявляет — bool bIsAlreadyInSet = false;
251   Вызывает ProcessedRundownEditors.Add(RundownEditorWeak, &bIsAlreadyInSet)
253   Если (bIsAlreadyInSet)
255     Вызывает UE_LOGF(LogAvaMRQEditorRundown, Warning , "Rundown Editor '%ls' is repeated in the editors to export and will not be processed again" , *Rundown->GetName())
258     Переходит к следующей итерации — continue;
261   Объявляет — TConstArrayView<int32> PageIds = RundownEditor->GetSelectedPagesOnActiveSubListWidget();
262   Вызывает Private::RenderPages(ScopedRender, *Rundown, PageIds)
```

<a id="sym-833437"></a>

## UAvaMRQEditorSettings::UAvaMRQEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorSettings.cpp, строка 5 · function

```
UAvaMRQEditorSettings::UAvaMRQEditorSettings()
```

AST · строки 5–9

```
7 Записывает в CategoryName значение TEXT("Motion Design")
8 Записывает в SectionName значение TEXT("Movie Render Queue")
```

<a id="sym-833438"></a>

## UAvaMRQEditorSettings::UAvaMRQEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorSettings.h, строка 17 · prototype

```
UAvaMRQEditorSettings::UAvaMRQEditorSettings()
```

[Разбор связанной реализации](symbols-0834.md#sym-833437)

<a id="sym-833439"></a>

## FAvaMRQEditorStyle::FAvaMRQEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorStyle.cpp, строка 9 · function

```
FAvaMRQEditorStyle::FAvaMRQEditorStyle()
```

AST · строки 9–20

```
10 Инициализирует — : FSlateStyleSet(TEXT("AvaMRQEditor"))
12 Объявляет — const FVector2f Icon20(20.f);
14 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
15 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
17 Вызывает Set("AvaMRQEditor.RenderSelectedPages", new IMAGE_BRUSH_SVG("Starship/MainToolbar/cinematics", Icon20))
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-833440"></a>

## FAvaMRQEditorStyle::~FAvaMRQEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorStyle.cpp, строка 22 · function

```
FAvaMRQEditorStyle::~FAvaMRQEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-833441"></a>

## FAvaMRQEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorStyle.h, строка 10 · function

```
FAvaMRQEditorStyle & FAvaMRQEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaMRQEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-833442"></a>

## FAvaMRQEditorStyle::FAvaMRQEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/Private/AvaMRQEditorStyle.h, строка 16 · prototype

```
FAvaMRQEditorStyle::FAvaMRQEditorStyle()
```

[Разбор связанной реализации](symbols-0834.md#sym-833439)

<a id="sym-833443"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 33 · function

```
uint32 GetTypeHash(const FAvaMaskMaterialInstanceKey & Value)
```

AST · строки 33–38

```
35 Возвращает HashCombineFast( GetTypeHash(Value.ParentMaterial), Value.PermutationKey)
```

<a id="sym-833444"></a>

## UAvaMaskMaterialInstanceProvider::FindOrAddMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 61 · prototype

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceProvider::FindOrAddMID(UMaterialInterface * InParentMaterial,const uint32 & InInstanceKey,const EBlendMode InBlendMode=EBlendMode::BLEND_Masked)
```

[Разбор связанной реализации](symbols-0835.md#sym-834069)

Комментарий исходника

```
Instance Key will usually be the product of the Component and Slot.
```

<a id="sym-833445"></a>

## UAvaMaskMaterialInstanceProvider::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 63 · prototype

```
void UAvaMaskMaterialInstanceProvider::SetParent(UAvaMaskMaterialInstanceProvider * InParentProvider)
```

[Разбор связанной реализации](symbols-0835.md#sym-834070)

<a id="sym-833446"></a>

## UAvaMaskMaterialInstanceProvider::SetFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 64 · prototype

```
void UAvaMaskMaterialInstanceProvider::SetFactories(const TMap<TSubclassOf<UMaterialInterface>,TObjectPtr<UAvaMaskMaterialFactoryBase>> & InFactories)
```

[Разбор связанной реализации](symbols-0835.md#sym-834071)

<a id="sym-833447"></a>

## UAvaMaskMaterialInstanceWorldSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 88 · prototype

```
void UAvaMaskMaterialInstanceWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0835.md#sym-834072)

Комментарий исходника

```
~Begin USubsystem
```

<a id="sym-833448"></a>

## UAvaMaskMaterialInstanceWorldSubsystem::GetMaterialInstanceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 91 · prototype

```
UAvaMaskMaterialInstanceProvider * UAvaMaskMaterialInstanceWorldSubsystem::GetMaterialInstanceProvider() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834073)

<a id="sym-833449"></a>

## UAvaMaskMaterialInstanceSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 110 · prototype

```
void UAvaMaskMaterialInstanceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0835.md#sym-834074)

Комментарий исходника

```
~Begin USubsystem
```

<a id="sym-833450"></a>

## UAvaMaskMaterialInstanceSubsystem::GetMaterialInstanceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 113 · prototype

```
UAvaMaskMaterialInstanceProvider * UAvaMaskMaterialInstanceSubsystem::GetMaterialInstanceProvider() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834075)

<a id="sym-833451"></a>

## UAvaMaskMaterialInstanceSubsystem::ClearCached

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 116 · prototype

```
void UAvaMaskMaterialInstanceSubsystem::ClearCached()
```

[Разбор связанной реализации](symbols-0835.md#sym-834076)

Комментарий исходника

```
Call to forcibly clear cached MID's.
```

<a id="sym-833452"></a>

## UAvaMaskMaterialInstanceSubsystem::FindMaterialFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Internal/Materials/AvaMaskMaterialInstanceSubsystem.h, строка 119 · prototype

```
void UAvaMaskMaterialInstanceSubsystem::FindMaterialFactories()
```

[Разбор связанной реализации](symbols-0835.md#sym-834077)

<a id="sym-833453"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMask,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-833454"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMask)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-833455"></a>

## UAvaMaskSettings::UAvaMaskSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSettings.cpp, строка 14 · function

```
UAvaMaskSettings::UAvaMaskSettings()
```

AST · строки 14–21

```
16 Записывает в CategoryName значение TEXT("Motion Design")
17 Записывает в SectionName значение TEXT("Mask")
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в MaterialFunction значение FSoftObjectPath(TEXT("/Script/Engine.MaterialFunction'/GeometryMask/GeometryMask/MF_ApplyMask2D_Single.MF_ApplyMask2D_Single'"))
```

<a id="sym-833456"></a>

## UAvaMaskSettings::GetMaterialFunction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSettings.cpp, строка 24 · function

```
UMaterialFunctionInterface * UAvaMaskSettings::GetMaterialFunction() const
```

AST · строки 24–33

```
26 Если (ResolvedMaterialFunction)
28   Возвращает ResolvedMaterialFunction
31 Записывает в ResolvedMaterialFunction значение MaterialFunction.LoadSynchronous()
32 Возвращает ResolvedMaterialFunction
```

<a id="sym-833457"></a>

## UAvaMaskSettings::UAvaMaskSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSettings.h, строка 24 · prototype

```
UAvaMaskSettings::UAvaMaskSettings()
```

[Разбор связанной реализации](symbols-0834.md#sym-833455)

<a id="sym-833458"></a>

## UAvaMaskSettings::GetMaterialFunction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSettings.h, строка 28 · prototype

```
UMaterialFunctionInterface * UAvaMaskSettings::GetMaterialFunction() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833456)

Комментарий исходника

```
Get the user specified or default material function.
```

<a id="sym-833459"></a>

## UAvaMaskSubsystem::StaticGetDefaultMaskMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.cpp, строка 7 · function

```
UMaterialInterface * UAvaMaskSubsystem::StaticGetDefaultMaskMaterial()
```

AST · строки 7–11

```
9 Объявляет — UAvaMaskSubsystem* Subsystem = GEngine ? GEngine->GetEngineSubsystem<UAvaMaskSubsystem>() : nullptr;
10 Возвращает Subsystem ? Subsystem->GetDefaultMaskMaterial() : nullptr
```

<a id="sym-833460"></a>

## UAvaMaskSubsystem::GetDefaultMaskMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.cpp, строка 13 · function

```
UMaterialInterface * UAvaMaskSubsystem::GetDefaultMaskMaterial() const
```

AST · строки 13–23

```
15 Если (DefaultMaskMaterial)
17   Возвращает DefaultMaskMaterial
21 Записывает в DefaultMaskMaterial значение DefaultMaskMaterialSoft.LoadSynchronous()
22 Возвращает DefaultMaskMaterial
```

<a id="sym-833461"></a>

## UAvaMaskSubsystem::SetLastSpecifiedChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.cpp, строка 26 · function

```
void UAvaMaskSubsystem::SetLastSpecifiedChannelName(const FName InName)
```

Выполняет присваивание LastSpecifiedChannelName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в LastSpecifiedChannelName значение InName
```

<a id="sym-833462"></a>

## UAvaMaskSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.cpp, строка 32 · function

```
void UAvaMaskSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 32–45

```
34 Вызывает Super::Initialize(InCollection)
36 Записывает в DefaultMaskMaterialSoft значение FSoftObjectPath(TEXT("/Avalanche/MaskResources/M_AvalancheMaskDefaultTranslucent.M_AvalancheMaskDefaultTranslucent"))
37 Вызывает DefaultMaskMaterialSoft.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateWeakLambda(this, [this](const FSoftObjectPath&, UObject* InObject) { if (UMaterialInterface* Material = Cast<UMaterialInterface>(InObject)) { DefaultMaskMaterial = Material; } }))
```

<a id="sym-833463"></a>

## UAvaMaskSubsystem::Initialize::__anonc5242e910102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.cpp, строка 39 · function

```
UAvaMaskSubsystem::Initialize::__anonc5242e910102(const FSoftObjectPath&, UObject* InObject)
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — [this]
40 Если (UMaterialInterface* Material = Cast<UMaterialInterface>(InObject))
42   Записывает в DefaultMaskMaterial значение Material
```

<a id="sym-833464"></a>

## UAvaMaskSubsystem::StaticGetDefaultMaskMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.h, строка 17 · prototype

```
UMaterialInterface * UAvaMaskSubsystem::StaticGetDefaultMaskMaterial()
```

[Разбор связанной реализации](symbols-0834.md#sym-833459)

Комментарий исходника

```
Gets the material to use for masking when there's no material set
```

<a id="sym-833465"></a>

## UAvaMaskSubsystem::GetDefaultMaskMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.h, строка 20 · prototype

```
UMaterialInterface * UAvaMaskSubsystem::GetDefaultMaskMaterial() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833460)

Комментарий исходника

```
Gets the material to use for masking when there's no material set
```

<a id="sym-833466"></a>

## UAvaMaskSubsystem::SetLastSpecifiedChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.h, строка 24 · prototype

```
void UAvaMaskSubsystem::SetLastSpecifiedChannelName(const FName InName)
```

[Разбор связанной реализации](symbols-0834.md#sym-833461)

Комментарий исходника

```
Stores the last specified (user or auto) channel name to use for subsequently added modifiers in Target mode.
```

<a id="sym-833467"></a>

## UAvaMaskSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskSubsystem.h, строка 28 · prototype

```
void UAvaMaskSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0834.md#sym-833462)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-833468"></a>

## FAvaMask2DMaterialParameters::HasSameParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskTypes.cpp, строка 12 · function

```
bool FAvaMask2DMaterialParameters::HasSameParameters(const FAvaMask2DMaterialParameters & InOther) const
```

AST · строки 12–25

```
14 Объявляет — constexpr float Tolerance = UE_SMALL_NUMBER;
16 Возвращает bInvert == InOther.bInvert && bApplyFeathering == InOther.bApplyFeathering && BlendMode == InOther.BlendMode && RenderTarget == InOther.RenderTarget && MaskIndices.Equals(InOther.MaskIndices, Tolerance) && FMath::IsNearlyEqual(BaseOpacity, InOther.BaseOpacity, Tolerance) && FMath::IsNearlyEqual(InnerFeatherRadius, InOther.InnerFeatherRadius, Tolerance) && FMath::IsNearlyEqual(OuterFeatherRadius, InOther.OuterFeatherRadius, Tolerance) && Padding.Equals(InOther.Padding, Tolerance)
```

<a id="sym-833469"></a>

## FAvaMask2DMaterialParameters::ApplyToMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskTypes.cpp, строка 27 · function

```
bool FAvaMask2DMaterialParameters::ApplyToMID(UMaterialInstanceDynamic * InMaterial) const
```

AST · строки 27–45

```
29 Если (!ensureAlways(InMaterial))
31   Возвращает false
34 Записывает в InMaterial->BlendMode значение BlendMode
35 Записывает в InMaterial->BasePropertyOverrides.bOverride_BlendMode значение true
36 Записывает в InMaterial->BasePropertyOverrides.BlendMode значение BlendMode
38 Вызывает InMaterial->SetTextureParameterValueByInfo(UE::AvaMask::Internal::MaskTexturesParameterInfo, RenderTarget)
39 Вызывает InMaterial->SetVectorParameterValueByInfo(UE::AvaMask::Internal::MaskIndicesParameterInfo, MaskIndices)
40 Вызывает InMaterial->SetScalarParameterValueByInfo(UE::AvaMask::Internal::BaseOpacityParameterInfo, FMath::Clamp(BaseOpacity, 0.0f, 1.0f))
41 Вызывает InMaterial->SetScalarParameterValueByInfo(UE::AvaMask::Internal::InvertParameterInfo, bInvert ? 1.f : 0.f)
42 Вызывает InMaterial->SetVectorParameterValueByInfo(UE::AvaMask::Internal::PaddingParameterInfo, FLinearColor(FMath::Max(0, Padding.X), FMath::Max(0, Padding.Y), 0, 0))
43 Вызывает InMaterial->SetVectorParameterValueByInfo(UE::AvaMask::Internal::FeatherParameterInfo, FLinearColor(bApplyFeathering ? 1.0f : 0.0f, FMath::Max(0, OuterFeatherRadius), FMath::Max(0, InnerFeatherRadius), FMath::Max(0, FMath::Max(OuterFeatherRadius, InnerFeatherRadius))))
44 Возвращает true
```

<a id="sym-833470"></a>

## FAvaMask2DMaterialParameters::StoreFromMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskTypes.cpp, строка 47 · function

```
bool FAvaMask2DMaterialParameters::StoreFromMaterial(const UMaterialInterface * InMaterial)
```

AST · строки 47–132

```
49 Если (!ensureAlways(InMaterial))
51   Возвращает false
54 Объявляет — constexpr float Tolerance = UE_SMALL_NUMBER;
56 Записывает в BlendMode значение InMaterial->GetBlendMode()
58 Объявляет — auto LogMissingParameter = [InMaterial](const FMaterialParameterInfo& InParameter) { UE_LOGF(LogAvaMask, Warning, "Could not find parameter '%ls' in material '%ls'", *InParameter.ToString(), *InMaterial->GetFullName());; };
65 Объявляет — UTexture* FoundTexture = nullptr;
66 Если (!InMaterial->GetTextureParameterValue(UE::AvaMask::Internal::MaskTexturesParameterInfo, FoundTexture))
68   Вызывает LogMissingParameter(UE::AvaMask::Internal::MaskTexturesParameterInfo)
69   Возвращает false
71 Записывает в RenderTarget значение Cast<UTextureRenderTarget2DArray>(FoundTexture)
76 Объявляет — FLinearColor FoundMaskIndices;
77 Если (!InMaterial->GetVectorParameterValue(UE::AvaMask::Internal::MaskIndicesParameterInfo, FoundMaskIndices))
79   Вызывает LogMissingParameter(UE::AvaMask::Internal::MaskIndicesParameterInfo)
80   Возвращает false
82 Записывает в MaskIndices значение FoundMaskIndices
87 Объявляет — float FoundValue = 0.0f;
88 Если (!InMaterial->GetScalarParameterValue(UE::AvaMask::Internal::BaseOpacityParameterInfo, FoundValue))
90   Вызывает LogMissingParameter(UE::AvaMask::Internal::BaseOpacityParameterInfo)
91   Возвращает false
93 Записывает в BaseOpacity значение FoundValue
98 Объявляет — float FoundValue = 0.0f;
99 Если (!InMaterial->GetScalarParameterValue(UE::AvaMask::Internal::InvertParameterInfo, FoundValue))
101   Вызывает LogMissingParameter(UE::AvaMask::Internal::InvertParameterInfo)
102   Возвращает false
104 Записывает в bInvert значение !FMath::IsNearlyZero(FoundValue, Tolerance)
109 Объявляет — FLinearColor FoundValue;
110 Если (!InMaterial->GetVectorParameterValue(UE::AvaMask::Internal::PaddingParameterInfo, FoundValue))
112   Вызывает LogMissingParameter(UE::AvaMask::Internal::PaddingParameterInfo)
113   Возвращает false
115 Записывает в Padding значение FVector2f(FoundValue.R, FoundValue.G)
120 Объявляет — FLinearColor FoundValue;
121 Если (!InMaterial->GetVectorParameterValue(UE::AvaMask::Internal::FeatherParameterInfo, FoundValue))
123   Вызывает LogMissingParameter(UE::AvaMask::Internal::FeatherParameterInfo)
124   Возвращает false
126 Записывает в bApplyFeathering значение !FMath::IsNearlyZero(FoundValue.R, Tolerance)
127 Записывает в OuterFeatherRadius значение FoundValue.G
128 Записывает в InnerFeatherRadius значение FoundValue.B
131 Возвращает true
```

<a id="sym-833471"></a>

## FAvaMask2DMaterialParameters::StoreFromMaterial::__anond74ddf570102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskTypes.cpp, строка 59 · function

```
FAvaMask2DMaterialParameters::StoreFromMaterial::__anond74ddf570102(const FMaterialParameterInfo& InParameter)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [InMaterial]
60 Вызывает UE_LOGF(LogAvaMask, Warning, "Could not find parameter '%ls' in material '%ls'", *InParameter.ToString(), *InMaterial->GetFullName())
60 Операция — ;
```

<a id="sym-833472"></a>

## UE::AvaMask::Internal::GetMaterialPropertyForBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 24 · function

```
UDMMaterialProperty * UE::AvaMask::Internal::GetMaterialPropertyForBlendMode(TNotNull<UMaterialInterface * > InMaterial,EBlendMode InBlendMode)
```

AST · строки 24–43

```
26 Объявляет — UDynamicMaterialInstance* const Material = Cast<UDynamicMaterialInstance>(InMaterial);
27 Если (!Material)
29   Возвращает nullptr
32 Объявляет — UDynamicMaterialModelEditorOnlyData* const EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(Material->GetMaterialModel());
33 Если (!EditorOnlyData)
35   Возвращает nullptr
38 Объявляет — const EDMMaterialPropertyType PropertyType = InBlendMode == EBlendMode::BLEND_Masked ? EDMMaterialPropertyType::OpacityMask : EDMMaterialPropertyType::Opacity;
42 Возвращает EditorOnlyData->GetMaterialProperty(PropertyType)
```

<a id="sym-833473"></a>

## UE::AvaMask::Internal::MakeComponentReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 46 · function

```
FSoftComponentReference UE::AvaMask::Internal::MakeComponentReference(const AActor * InOwner,const UActorComponent * InComponent)
```

AST · строки 46–57

```
50 Объявляет — FSoftComponentReference ComponentReference;
52 Объявляет — AActor* ComponentOwner = InComponent->GetOwner();
53 Записывает в ComponentReference.OtherActor значение ComponentOwner == InOwner ? nullptr : ComponentOwner
54 Записывает в ComponentReference.PathToComponent значение InComponent->GetPathName(ComponentOwner)
56 Возвращает ComponentReference
```

<a id="sym-833474"></a>

## UE::AvaMask::Internal::MakeMaterialInstanceKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 60 · function

```
uint32 UE::AvaMask::Internal::MakeMaterialInstanceKey(const UMaterialInterface * InMaterial,const FName InMaskChannelName,EBlendMode InBlendMode,const int32 InSeed)
```

AST · строки 60–88

```
62 Если (!ensureAlways(InMaterial))
64   Возвращает INDEX_NONE
68 Объявляет — TUtf8StringBuilder<1024> Utf8ObjectPath(InPlace, InMaterial->GetPathName());
70 Объявляет — TUtf8StringBuilder<128> Utf8MaskChannelName(InPlace, InMaskChannelName.ToString());
73 Записывает в InBlendMode значение GetTargetBlendMode(InMaterial->GetBlendMode(), InBlendMode)
75 Объявляет — const FMaterialShadingModelField ShadingModel = InMaterial->GetShadingModels();
76 Объявляет — const EMaterialShadingModel FirstShadingModel = ShadingModel.GetFirstShadingModel();
78 Объявляет — FBlake3 Builder;
79 Вызывает Builder.Update(Utf8ObjectPath.GetData(), Utf8ObjectPath.Len() * sizeof(UTF8CHAR))
80 Вызывает Builder.Update(Utf8MaskChannelName.GetData(), Utf8ObjectPath.Len() * sizeof(UTF8CHAR))
81 Вызывает Builder.Update(&InBlendMode, sizeof(EBlendMode))
82 Вызывает Builder.Update(&FirstShadingModel, sizeof(EMaterialShadingModel))
84 Объявляет — FBlake3Hash Hash = Builder.Finalize();
85 Объявляет — const uint32* HashBytes = (uint32*)Hash.GetBytes();
87 Возвращает HashCombineFast(HashBytes[0], InSeed)
```

<a id="sym-833475"></a>

## UE::AvaMask::Internal::FindOrAddComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 90 · function

```
UActorComponent * UE::AvaMask::Internal::FindOrAddComponent(const TSubclassOf<UActorComponent> & InComponentClass,AActor * InActor)
```

AST · строки 90–130

```
92 Объявляет — const UClass* ComponentClass = InComponentClass.Get();
93 Если (!InActor || !ComponentClass)
95   Возвращает nullptr
98 Объявляет — UActorComponent* Component = InActor->FindComponentByClass(InComponentClass);
101 Если (!Component && !UE::IsSavingPackage(InActor))
103   Ветка препроцессора — #if WITH_EDITOR
104     Вызывает InActor->Modify(/*bAlwaysMarkDirty*/false)
108   Записывает в Component значение NewObject<UActorComponent>(InActor , ComponentClass , MakeUniqueObjectName(InActor, ComponentClass) , RF_Transactional)
113   Записывает в Component->CreationMethod значение EComponentCreationMethod::Instance
116   Вызывает InActor->AddInstanceComponent(Component)
117   Вызывает Component->OnComponentCreated()
118   Вызывает Component->RegisterComponent()
120   Ветка препроцессора — #if WITH_EDITOR
122     Вызывает InActor->RerunConstructionScripts()
126   Вызывает USceneComponent::MarkRenderStateDirtyEvent.Broadcast(*Component)
129 Возвращает Component
```

<a id="sym-833476"></a>

## UE::AvaMask::Internal::RemoveComponentByInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 132 · function

```
void UE::AvaMask::Internal::RemoveComponentByInterface(const TSubclassOf<UInterface> & InInterfaceType,const AActor * InActor)
```

AST · строки 132–141

```
134 Вызывает check(InActor)
136 Объявляет — TArray<UActorComponent*> ComponentsWithInterface = InActor->GetComponentsByInterface(InInterfaceType);
137 Перебор — for (UActorComponent* Component : ComponentsWithInterface)
139   Вызывает Component->DestroyComponent()
```

<a id="sym-833477"></a>

## UE::AvaMask::Internal::GetGeneratedMaterialPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 143 · function

```
FString UE::AvaMask::Internal::GetGeneratedMaterialPath()
```

AST · строки 143–152

```
145 Объявляет — static FString GeneratedMaterialPath = FString::Printf( TEXT("/Game/%s/%s/"), FPackagePath::GetExternalObjectsFolderName(), TEXT("MaterialPermutations"));
151 Возвращает GeneratedMaterialPath
```

<a id="sym-833478"></a>

## UE::AvaMask::Internal::GetBlendModeString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 154 · function

```
FString UE::AvaMask::Internal::GetBlendModeString(const EBlendMode InBlendMode)
```

AST · строки 154–172

```
156 Объявляет — static TMap<EBlendMode, FString> BlendModeValueStrings = { { EBlendMode::BLEND_Opaque, TEXT("Opaque") }, { EBlendMode::BLEND_Masked, TEXT("Masked") }, { EBlendMode::BLEND_Translucent, TEXT("Translucent") }, { EBlendMode::BLEND_Additive, TEXT("Additive") }, { EBlendMode::BLEND_Modulate, TEXT("Modulate") }, { EBlendMode::BLEND_AlphaComposite, TEXT("AlphaComposite") }, { EBlendMode::BLEND_AlphaHoldout, TEXT("AlphaHoldout") } };
166 Если (FString* FoundValue = BlendModeValueStrings.Find(InBlendMode))
168   Возвращает *FoundValue
171 Возвращает TEXT("Invalid")
```

<a id="sym-833479"></a>

## UE::AvaMask::Internal::GetTargetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 174 · function

```
EBlendMode UE::AvaMask::Internal::GetTargetBlendMode(const EBlendMode InFromMaterial,const EBlendMode InRequired)
```

AST · строки 174–183

```
178 Объявляет — const int32 FromMaterial = InFromMaterial;
179 Объявляет — const int32 Required = InRequired;
180 Объявляет — int32 Max = FMath::Max(FromMaterial, Required);
181 Записывает в Max значение FMath::Min(EBlendMode::BLEND_MAX - 1, Max)
182 Возвращает static_cast<EBlendMode>(Max)
```

<a id="sym-833480"></a>

## UE::AvaMask::Internal::GetNonTransientParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 185 · function

```
UMaterialInterface * UE::AvaMask::Internal::GetNonTransientParentMaterial(const UMaterialInstance * InMaterialInstance)
```

AST · строки 185–207

```
188 Объявляет — TObjectPtr<UMaterialInterface> ParentAsset = Cast<UMaterialInstance>(InMaterialInstance)->Parent;
189 Цикл с условием — while (ParentAsset && !ParentAsset->IsAsset())
191   Если (const UMaterialInstance* ParentAsMaterialInstance = Cast<UMaterialInstance>(ParentAsset))
193     Записывает в ParentAsset значение ParentAsMaterialInstance->Parent
194     Переходит к следующей итерации — continue;
197   Выходит из ближайшего цикла или switch — break;
200 Если (!ParentAsset)
202   Вызывает UE_LOGF(LogAvaMask, Warning, "Asset based parent material could not be found for '%ls', returning nullptr.", *InMaterialInstance->GetName())
203   Возвращает nullptr
206 Возвращает ParentAsset
```

<a id="sym-833481"></a>

## UE::AvaMask::Internal::SetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 210 · function

```
void UE::AvaMask::Internal::SetOutputProcessor(TNotNull<UMaterialInterface * > InMaterial,UMaterialFunctionInterface * InOutputProcessor,EBlendMode InBlendMode)
```

AST · строки 210–223

```
212 Объявляет — UDMMaterialProperty* MaterialProperty = GetMaterialPropertyForBlendMode(InMaterial, InBlendMode);
213 Если (!MaterialProperty)
215   Завершает вызов без значения
218 Объявляет — const UMaterialFunctionInterface* CurrentOutputProcessor = MaterialProperty->GetOutputProcessor();
219 Если (CurrentOutputProcessor != InOutputProcessor)
221   Вызывает MaterialProperty->SetOutputProcessor(InOutputProcessor)
```

<a id="sym-833482"></a>

## UE::AvaMask::Internal::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.cpp, строка 225 · function

```
UMaterialFunctionInterface * UE::AvaMask::Internal::GetOutputProcessor(TNotNull<UMaterialInterface * > InMaterial,EBlendMode InBlendMode)
```

AST · строки 225–232

```
227 Если (UDMMaterialProperty* MaterialProperty = GetMaterialPropertyForBlendMode(InMaterial, InBlendMode))
229   Возвращает MaterialProperty->GetOutputProcessor()
231 Возвращает nullptr
```

<a id="sym-833483"></a>

## UE::AvaMask::Internal::MakeComponentReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 29 · prototype

```
FSoftComponentReference UE::AvaMask::Internal::MakeComponentReference(const AActor * InOwner,const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833473)

Комментарий исходника

```
Utility function, will set "OtherActor" if the components owner differs from the provided one.
```

<a id="sym-833484"></a>

## UE::AvaMask::Internal::MakeMaterialInstanceKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 32 · prototype

```
uint32 UE::AvaMask::Internal::MakeMaterialInstanceKey(const UMaterialInterface * InMaterial,const FName InMaskChannelName,EBlendMode InBlendMode,const int32 InSeed=128)
```

[Разбор связанной реализации](symbols-0834.md#sym-833474)

Комментарий исходника

```
Creates a unique (deterministic) key based on the provided parameters.
```

<a id="sym-833485"></a>

## UE::AvaMask::Internal::FindOrAddComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 34 · prototype

```
UActorComponent * UE::AvaMask::Internal::FindOrAddComponent(const TSubclassOf<UActorComponent> & InComponentClass,AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833475)

<a id="sym-833486"></a>

## UE::AvaMask::Internal::FindOrAddComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 39 · function

```
InComponentClass * UE::AvaMask::Internal::FindOrAddComponent(AActor * InActor)
```

AST · строки 39–42

```
41 Возвращает Cast<InComponentClass>(FindOrAddComponent(InComponentClass::StaticClass(), InActor))
```

<a id="sym-833487"></a>

## UE::AvaMask::Internal::RemoveComponentByInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 44 · prototype

```
void UE::AvaMask::Internal::RemoveComponentByInterface(const TSubclassOf<UInterface> & InInterfaceType,const AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833476)

<a id="sym-833488"></a>

## UE::AvaMask::Internal::GetGeneratedMaterialPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 46 · prototype

```
FString UE::AvaMask::Internal::GetGeneratedMaterialPath()
```

[Разбор связанной реализации](symbols-0834.md#sym-833477)

<a id="sym-833489"></a>

## UE::AvaMask::Internal::GetBlendModeString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 48 · prototype

```
FString UE::AvaMask::Internal::GetBlendModeString(const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833478)

<a id="sym-833490"></a>

## UE::AvaMask::Internal::GetTargetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 51 · prototype

```
EBlendMode UE::AvaMask::Internal::GetTargetBlendMode(const EBlendMode InFromMaterial,const EBlendMode InRequired)
```

[Разбор связанной реализации](symbols-0834.md#sym-833479)

Комментарий исходника

```
Returns whichever blend mode satisfies the requirement AND user specified blend mode
```

<a id="sym-833491"></a>

## UE::AvaMask::Internal::GetNonTransientParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 53 · prototype

```
UMaterialInterface * UE::AvaMask::Internal::GetNonTransientParentMaterial(const UMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0834.md#sym-833480)

<a id="sym-833492"></a>

## UE::AvaMask::Internal::SetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 57 · prototype

```
void UE::AvaMask::Internal::SetOutputProcessor(TNotNull<UMaterialInterface * > InMaterial,UMaterialFunctionInterface * InOutputProcessor,EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833481)

Комментарий исходника

```
Sets the output processor for Material Designer  materials
```

<a id="sym-833493"></a>

## UE::AvaMask::Internal::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/AvaMaskUtilities.h, строка 60 · prototype

```
UMaterialFunctionInterface * UE::AvaMask::Internal::GetOutputProcessor(TNotNull<UMaterialInterface * > InMaterial,EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833482)

Комментарий исходника

```
Gets the output process from Material Designer materials
```

<a id="sym-833494"></a>

## FAvaDesignedMaterialHandle::FAvaDesignedMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.cpp, строка 13 · function

```
FAvaDesignedMaterialHandle::FAvaDesignedMaterialHandle(const TWeakObjectPtr<UDynamicMaterialInstance> & InWeakDesignedMaterial)
```

AST · строки 13–17

```
14 Инициализирует — : FAvaMaterialInstanceHandle(InWeakDesignedMaterial) , WeakDesignedMaterial(InWeakDesignedMaterial)
16 Пустое тело функции.
```

<a id="sym-833495"></a>

## FAvaDesignedMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.cpp, строка 19 · function

```
void FAvaDesignedMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

AST · строки 19–27

```
21 Вызывает Super::CopyParametersFrom(InSourceMaterial)
23 Если (UDynamicMaterialInstance* MaterialInstance = WeakDesignedMaterial.Get())
25   Вызывает MaterialInstance->CopyInterpParameters(InSourceMaterial)
```

<a id="sym-833496"></a>

## FAvaDesignedMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.cpp, строка 29 · function

```
bool FAvaDesignedMaterialHandle::IsValid() const
```

AST · строки 29–32

```
31 Возвращает Super::IsValid() && WeakDesignedMaterial.IsValid()
```

<a id="sym-833497"></a>

## FAvaDesignedMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.cpp, строка 34 · function

```
bool FAvaDesignedMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 34–37

```
36 Возвращает !!InInstance.GetTypedObject<UDynamicMaterialInstance>()
```

<a id="sym-833498"></a>

## FAvaDesignedMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.h, строка 14 · prototype

```
FAvaDesignedMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaDesignedMaterialHandle,FAvaMaterialInstanceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833499"></a>

## FAvaDesignedMaterialHandle::FAvaDesignedMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.h, строка 16 · prototype

```
FAvaDesignedMaterialHandle::FAvaDesignedMaterialHandle(const TWeakObjectPtr<UDynamicMaterialInstance> & InWeakDesignedMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833494)

<a id="sym-833500"></a>

## FAvaDesignedMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.h, строка 19 · prototype

```
void FAvaDesignedMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833495)

Комментарий исходника

```
~Begin IAvaMaterialHandle
```

<a id="sym-833501"></a>

## FAvaDesignedMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.h, строка 23 · prototype

```
bool FAvaDesignedMaterialHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833496)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833502"></a>

## FAvaDesignedMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaDesignedMaterialHandle.h, строка 26 · prototype

```
bool FAvaDesignedMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833497)

<a id="sym-833503"></a>

## UE::Ava::Internal::GetObjectHandleSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.cpp, строка 12 · function

```
UAvaObjectHandleSubsystem * UE::Ava::Internal::GetObjectHandleSubsystem()
```

AST · строки 12–15

```
14 Возвращает GEngine->GetEngineSubsystem<UAvaObjectHandleSubsystem>()
```

<a id="sym-833504"></a>

## UE::Ava::Internal::IsDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.cpp, строка 17 · function

```
bool UE::Ava::Internal::IsDefaultMaterial(UMaterialInterface * InMaterial)
```

AST · строки 17–38

```
19 Если (!InMaterial)
21   Возвращает false
24 Если (InMaterial->GetPathName() == UAvaObjectHandleSubsystem::DefaultMaterialPath)
26   Возвращает true
29 Если (const UMaterialInterface* BaseMaterial = InMaterial->GetBaseMaterial())
31   Если (BaseMaterial->GetPathName() == UAvaObjectHandleSubsystem::DefaultMaterialPath)
33     Возвращает true
37 Возвращает false
```

<a id="sym-833505"></a>

## UE::Ava::Internal::GetObjectHandleSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 15 · prototype

```
UAvaObjectHandleSubsystem * UE::Ava::Internal::GetObjectHandleSubsystem()
```

[Разбор связанной реализации](symbols-0834.md#sym-833503)

<a id="sym-833506"></a>

## UE::Ava::Internal::IsDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 17 · prototype

```
bool UE::Ava::Internal::IsDefaultMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833504)

<a id="sym-833507"></a>

## UE::Ava::Internal::IsHandleValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 21 · function

```
bool UE::Ava::Internal::IsHandleValid(const TSharedPtr<HandleType> & InHandle)
```

AST · строки 21–24

```
23 Возвращает InHandle.IsValid() && InHandle->IsValid()
```

<a id="sym-833508"></a>

## UE::Ava::Internal::IsHandleValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 28 · function

```
bool UE::Ava::Internal::IsHandleValid(const TSharedPtr<HandleType> * InHandle)
```

AST · строки 28–31

```
30 Возвращает InHandle && IsHandleValid(*InHandle)
```

<a id="sym-833509"></a>

## UE::Ava::Internal::FindOrAddHandleByLambda

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 35 · function

```
TSharedPtr<HandleType> & UE::Ava::Internal::FindOrAddHandleByLambda(TMap<KeyType,TSharedPtr<HandleType>,AllocatorType,KeyFuncs> & Map,InitKeyType && Key,LambdaType Lambda)
```

Границы Ctags · строки 35–49

```
37 Объявляет — uint32 KeyHash = KeyFuncs::GetKeyHash(Key);
38 Если (TSharedPtr<HandleType>* Found = Map.FindByHash(KeyHash, Key))
41   Если (IsHandleValid(Found))
43     Возвращает *Found
47 Объявляет — TSharedPtr<HandleType> NewElement = Invoke(Lambda);
48 Возвращает Map.EmplaceByHash(KeyHash, Forward<InitKeyType>(Key), MoveTemp(NewElement))
```

<a id="sym-833510"></a>

## UE::Ava::Internal::FindOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 53 · function

```
FStructView UE::Ava::Internal::FindOrAddMaterialHandleData(ParentHandleDataType * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const int32 InSlotIdx)
```

AST · строки 53–73

```
58 Если (InParentHandleData && IsHandleValid(InMaterialHandle))
60   Если (FInstancedStruct* FoundData = InParentHandleData->MaterialHandleData.Find(InSlotIdx))
62     Если (FoundData->StaticStruct() == InMaterialHandle->GetDataStructType())
65       Возвращает *FoundData
69   Возвращает InParentHandleData->MaterialHandleData.Add(InSlotIdx, InMaterialHandle->MakeDataStruct())
72 Возвращает nullptr
```

<a id="sym-833511"></a>

## UE::Ava::Internal::GetComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaHandleUtilities.h, строка 77 · function

```
int32 UE::Ava::Internal::GetComponents(const AActor * InActor,TSet<ComponentType * > & OutComponents,const bool bInIncludeInstanceComponents=true)
```

AST · строки 77–96

```
79 Объявляет — TArray<ComponentType*> Components;
80 Вызывает InActor->GetComponents<ComponentType>(Components)
82 Вызывает OutComponents.Append(Components)
84 Если (bInIncludeInstanceComponents)
86   Перебор — for (UActorComponent* Component : InActor->GetInstanceComponents())
88     Если (Component && Component->IsA<ComponentType>())
90       Вызывает OutComponents.Add(Cast<ComponentType>(Component))
95 Возвращает OutComponents.Num()
```

<a id="sym-833512"></a>

## UE::AvaMask::Private::RefreshComponentMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 19 · function

```
void UE::AvaMask::Private::RefreshComponentMaterials(const AActor * InActor,const RangeType & InComponents,const RangeRefType & InComponentRefs,TMap<FSoftComponentReference,TBitArray<>> & OutOccupiedMaterialSlots,TMap<FSoftComponentReference,TArray<TWeakObjectPtr<UMaterialInterface>>> & OutMaterials,TMap<FSoftComponentReference,TArray<TSharedPtr<IAvaMaskMaterialHandle>>> & OutMaterialHandles)
```

AST · строки 19–66

```
27 Объявляет — UAvaObjectHandleSubsystem* HandleSubsystem = UE::Ava::Internal::GetObjectHandleSubsystem();
28 Если (!HandleSubsystem)
30   Завершает вызов без значения
33 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < InComponents.Num(); ++ComponentIdx)
35   Объявляет — UActorComponent* Component = InComponents[ComponentIdx];
37   Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
39     Объявляет — FSoftComponentReference ComponentReference = InComponentRefs[ComponentIdx];
40     Объявляет — TBitArray<>& OccupiedComponentMaterials = OutOccupiedMaterialSlots.Emplace(ComponentReference);
41     Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>>& ComponentMaterials = OutMaterials.Emplace(ComponentReference);
42     Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>>& ComponentMaterialHandles = OutMaterialHandles.Emplace(ComponentReference);
44     Объявляет — const int32 NumComponentMaterials = PrimitiveComponent->GetNumMaterials();
45     Вызывает OccupiedComponentMaterials.Init(false, NumComponentMaterials)
46     Вызывает ComponentMaterials.Init(nullptr, NumComponentMaterials)
47     Вызывает ComponentMaterialHandles.Init(nullptr, NumComponentMaterials)
49     Цикл — for (int32 SlotIdx = 0; SlotIdx < NumComponentMaterials; ++SlotIdx)
51       Объявляет — UMaterialInterface* Material = PrimitiveComponent->GetMaterial(SlotIdx);
52       Записывает в OccupiedComponentMaterials[SlotIdx] значение Material != nullptr
53       Если (Material == nullptr)
55         Записывает в ComponentMaterials[SlotIdx] значение Material
56         Записывает в ComponentMaterialHandles[SlotIdx] значение nullptr
58       Иначе
60         Записывает в ComponentMaterials[SlotIdx] значение Material
61         Записывает в ComponentMaterialHandles[SlotIdx] значение HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(Material, UE::AvaMask::Internal::HandleTag)
```

<a id="sym-833513"></a>

## FAvaMaskActorMaterialCollectionHandle::FAvaMaskActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 69 · function

```
FAvaMaskActorMaterialCollectionHandle::FAvaMaskActorMaterialCollectionHandle(AActor * InActor)
```

AST · строки 69–75

```
70 Инициализирует — : WeakActor(InActor)
73 Вызывает RefreshComponents()
74 Вызывает RefreshMaterials()
```

<a id="sym-833514"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 77 · function

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskActorMaterialCollectionHandle::GetMaterials()
```

AST · строки 77–103

```
79 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
80 Вызывает Materials.Reserve(WeakMaterials.Num())
82 Перебор — for (TPair<FSoftComponentReference, TArray<TWeakObjectPtr<UMaterialInterface>>>& ComponentMaterials : WeakMaterials)
84   Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterials.Value.Num(); ++SlotIdx)
86     Если (UMaterialInterface* Material = ComponentMaterials.Value[SlotIdx].Get())
88       Вызывает Materials.Emplace(Material)
90     Иначе
90       Если (!ComponentMaterials.Value[SlotIdx].IsExplicitlyNull())
93         Если (RefreshMaterials())
95           Возвращает GetMaterials()
98         Возвращает { }
102 Возвращает Materials
```

<a id="sym-833515"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 105 · function

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskActorMaterialCollectionHandle::GetMaterialHandles()
```

AST · строки 105–135

```
108 Вызывает GetMaterials()
110 Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>> MtlHandles;
111 Вызывает MtlHandles.Reserve(MaterialHandles.Num())
113 Перебор — for (TPair<FSoftComponentReference, TArray<TSharedPtr<IAvaMaskMaterialHandle>>>& ComponentMaterialHandles : MaterialHandles)
115   Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterialHandles.Value.Num(); ++SlotIdx)
117     Если (TSharedPtr<IAvaMaskMaterialHandle>& MaterialHandle = ComponentMaterialHandles.Value[SlotIdx])
119       Если (!UE::Ava::Internal::IsHandleValid(ComponentMaterialHandles.Value[SlotIdx]))
121         Если (RefreshMaterials())
123           Возвращает GetMaterialHandles()
126         Возвращает { }
129       Вызывает MtlHandles.Emplace(MaterialHandle)
134 Возвращает MtlHandles
```

<a id="sym-833516"></a>

## FAvaMaskActorMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 137 · function

```
int32 FAvaMaskActorMaterialCollectionHandle::GetNumMaterials() const
```

Возвращает результат WeakMaterials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает WeakMaterials.Num()
```

<a id="sym-833517"></a>

## FAvaMaskActorMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 142 · function

```
void FAvaMaskActorMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

AST · строки 142–163

```
147 Если (AActor* Actor = WeakActor.Get())
150   Вызывает GetMaterials()
152   Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(InComponent.GetComponent(Actor)))
154     Если (!ensure(InSlotIdx < Component->GetNumMaterials()))
156       Вызывает UE_LOGF(LogAvaMask, Error, "SlotIdx (%u) was greater than the number of materials (%u)", InSlotIdx, Component->GetNumMaterials())
157       Завершает вызов без значения
160     Вызывает Component->SetMaterial(InSlotIdx, InMaterial)
```

<a id="sym-833518"></a>

## FAvaMaskActorMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 165 · function

```
void FAvaMaskActorMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

AST с фрагментами · строки 165–211

```
169 Вызывает check(InMaterials.Num() == InSetToggle.Num())
171 Если (AActor* Actor = WeakActor.Get())
174   Вызывает GetMaterials()
176   Объявляет — bool bAnyMaterialWasSet = false;
178   Объявляет — int32 MtlIdx = 0;
179   Перебор — for (TPair<FSoftComponentReference, TArray<TWeakObjectPtr<UMaterialInterface>>>& ComponentMaterials : WeakMaterials)
181     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(ComponentMaterials.Key.GetComponent(Actor)))
183       Цикл — for (int32 SlotIdx = 0; SlotIdx < FMath::Min(Component->GetNumMaterials(), ComponentMaterials.Value.Num()); ++SlotIdx)
185         Если (!InMaterials.IsValidIndex(MtlIdx + 1))
187           Вызывает UE_LOGF(LogAvaMask, Error, "MtlIdx (%u) out of range (%u maaterials)", MtlIdx + 1, InMaterials.Num())
191         Если (!InSetToggle[SlotIdx])
193           Переходит к следующей итерации — continue;
196         Объявляет — UMaterialInterface* NewMaterial = InMaterials[++MtlIdx];
198         Записывает в ComponentMaterials.Value[SlotIdx] значение NewMaterial
199         Вызывает Component->SetMaterial(SlotIdx, NewMaterial)
200         Записывает в bAnyMaterialWasSet значение true
203       Если (bAnyMaterialWasSet)
205         Вызывает Component->MarkRenderStateDirty()
206         Записывает в bAnyMaterialWasSet значение false
```

<a id="sym-833519"></a>

## FAvaMaskActorMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 213 · function

```
void FAvaMaskActorMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 213–238

```
219 Если (GetActor())
222   Вызывает GetMaterials()
224   Перебор — for (TPair<FSoftComponentReference, TArray<TWeakObjectPtr<UMaterialInterface>>>& ComponentMaterials : WeakMaterials)
226     Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterials.Value.Num(); ++SlotIdx)
228       Если (UMaterialInterface* Material = ComponentMaterials.Value[SlotIdx].Get())
230         Если (!InFunction(ComponentMaterials.Key, SlotIdx, Material))
232           Завершает вызов без значения
```

<a id="sym-833520"></a>

## FAvaMaskActorMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 240 · function

```
void FAvaMaskActorMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 240–259

```
242 Если (GetActor())
245   Вызывает GetMaterialHandles()
247   Объявляет — TGuardValue<bool> IteratingGuard(bIsIteratingMaterials, true);
248   Перебор — for (TPair<FSoftComponentReference, TArray<TSharedPtr<IAvaMaskMaterialHandle>>>& ComponentMaterialHandles : MaterialHandles)
250     Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterialHandles.Value.Num(); ++SlotIdx)
252       Если (!InFunction(ComponentMaterialHandles.Key, SlotIdx, IsSlotOccupied(ComponentMaterialHandles.Key, SlotIdx), ComponentMaterialHandles.Value[SlotIdx]))
254         Завершает вызов без значения
```

<a id="sym-833521"></a>

## FAvaMaskActorMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 261 · function

```
void FAvaMaskActorMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 261–288

```
266 Вызывает GetMaterials()
268 Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
269 Вызывает MappedMaterials.Reserve(WeakMaterials.Num())
271 Объявляет — TBitArray<> SetFlags;
272 Вызывает SetFlags.Init(false, MappedMaterials.Num())
274 Перебор — for (TPair<FSoftComponentReference, TArray<TWeakObjectPtr<UMaterialInterface>>>& ComponentMaterials : WeakMaterials)
276   Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterials.Value.Num(); ++SlotIdx)
278     Если (UMaterialInterface* Material = ComponentMaterials.Value[SlotIdx].Get())
280       Объявляет — UMaterialInterface* MappedMaterial = InFunction(ComponentMaterials.Key, SlotIdx, Material);
281       Записывает в MappedMaterials[SlotIdx] значение MappedMaterial
282       Записывает в SetFlags[SlotIdx] значение MappedMaterial != nullptr
287 Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833522"></a>

## FAvaMaskActorMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 290 · function

```
void FAvaMaskActorMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 290–326

```
292 Если (GetActor())
295   Вызывает GetMaterialHandles()
297   Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
298   Объявляет — TBitArray<> SetFlags;
300   Объявляет — TGuardValue<bool> IteratingGuard(bIsIteratingMaterials, true);
301   Перебор — for (TPair<FSoftComponentReference, TArray<TSharedPtr<IAvaMaskMaterialHandle>>>& ComponentMaterialHandles : MaterialHandles)
303     Цикл — for (int32 SlotIdx = 0; SlotIdx < ComponentMaterialHandles.Value.Num(); ++SlotIdx)
305       Если (TSharedPtr<IAvaMaskMaterialHandle>& MaterialHandle = ComponentMaterialHandles.Value[SlotIdx])
307         Объявляет — const TSharedPtr<IAvaMaskMaterialHandle> MappedMaterialHandle = InFunction(ComponentMaterialHandles.Key, SlotIdx, IsSlotOccupied(ComponentMaterialHandles.Key, SlotIdx), MaterialHandle);
308         Объявляет — UMaterialInterface* RemappedMaterial = nullptr;
309         Если (MappedMaterialHandle.IsValid())
311           Записывает в RemappedMaterial значение MappedMaterialHandle->GetMaterial()
313         Иначе
315           Записывает в RemappedMaterial значение MaterialHandle->GetMaterial()
318         Вызывает MappedMaterials.Add(RemappedMaterial)
319         Вызывает SetFlags.Add(RemappedMaterial != nullptr)
324   Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833523"></a>

## FAvaMaskActorMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 328 · function

```
bool FAvaMaskActorMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 328–336

```
330 Если (!TAvaMaskMaterialCollectionHandle<FAvaMaskActorMaterialCollectionHandleData>::SaveOriginalState(InHandleData))
332   Возвращает false
335 Возвращает false
```

<a id="sym-833524"></a>

## FAvaMaskActorMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 338 · function

```
bool FAvaMaskActorMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

AST · строки 338–346

```
340 Если (!TAvaMaskMaterialCollectionHandle<FAvaMaskActorMaterialCollectionHandleData>::ApplyOriginalState(InHandleData))
342   Возвращает false
345 Возвращает false
```

<a id="sym-833525"></a>

## FAvaMaskActorMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 348 · function

```
bool FAvaMaskActorMaterialCollectionHandle::IsValid() const
```

Возвращает результат WeakActor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает WeakActor.IsValid()
```

<a id="sym-833526"></a>

## FAvaMaskActorMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 353 · function

```
bool FAvaMaskActorMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 353–356

```
355 Возвращает InTag == UE::AvaMask::Internal::HandleTag && InInstance.GetTypedObject<AActor>()
```

<a id="sym-833527"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 358 · function

```
FStructView FAvaMaskActorMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 358–373

```
363 Если (InParentHandleData)
365   Объявляет — const FAvaMask2DComponentMaterialPath ComponentMaterialPath{ InComponent, InSlotIdx };
366   Если (InParentHandleData->ComponentMaterialData.Contains(ComponentMaterialPath))
368     Возвращает InParentHandleData->ComponentMaterialData[ComponentMaterialPath]
372 Возвращает nullptr
```

<a id="sym-833528"></a>

## FAvaMaskActorMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 375 · function

```
FStructView FAvaMaskActorMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 375–388

```
381 Если (InParentHandleData)
383   Объявляет — const FAvaMask2DComponentMaterialPath ComponentMaterialPath{ InComponent, InSlotIdx };
384   Возвращает InParentHandleData->ComponentMaterialData.FindOrAdd(ComponentMaterialPath, InMaterialHandle->MakeDataStruct())
387 Возвращает nullptr
```

<a id="sym-833529"></a>

## FAvaMaskActorMaterialCollectionHandle::IsSlotOccupied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 390 · function

```
bool FAvaMaskActorMaterialCollectionHandle::IsSlotOccupied(const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 390–403

```
394 Если (TBitArray<>* OccupiedComponentMaterialSlots = OccupiedMaterialSlots.Find(InComponent))
396   Если (OccupiedComponentMaterialSlots->IsValidIndex(InSlotIdx))
398     Возвращает (*OccupiedComponentMaterialSlots)[InSlotIdx]
402 Возвращает false
```

<a id="sym-833530"></a>

## FAvaMaskActorMaterialCollectionHandle::OnMaterialAssignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 405 · function

```
void FAvaMaskActorMaterialCollectionHandle::OnMaterialAssignmentChanged(UPrimitiveComponent * InPrimitiveComponent,const int32 InPrevSlotNum,const int32 InNewSlotNum,const TArray<int32> & InChangedMaterialSlots)
```

AST · строки 405–443

```
407 Вызывает check(InPrimitiveComponent)
410 Если (!bIsIteratingMaterials)
412   Вызывает RefreshMaterials()
415 Если (const AActor* Actor = GetActor())
417   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(Actor, InPrimitiveComponent);
418   Объявляет — const TArray<TSharedPtr<IAvaMaskMaterialHandle>>* ComponentMaterialHandles = MaterialHandles.Find(ComponentReference);
419   Если (!ComponentMaterialHandles)
421     Вызывает UE_LOGF(LogAvaMask, Error, "MaterialHandles not found for component: %ls", *InPrimitiveComponent->GetName())
422     Завершает вызов без значения
425   Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>> ChangedHandles;
426   Вызывает ChangedHandles.Reserve(InChangedMaterialSlots.Num())
428   Цикл — for (int32 ChangedMaterialIdx = 0; ChangedMaterialIdx < InChangedMaterialSlots.Num(); ++ChangedMaterialIdx)
430     Если (!ComponentMaterialHandles->IsValidIndex(ChangedMaterialIdx))
432       Вызывает UE_LOGF(LogAvaMask, Error, "No MaterialHandle found for component: %ls at slot: %i", *InPrimitiveComponent->GetName(), ChangedMaterialIdx)
433       Вызывает ChangedHandles.Emplace(nullptr)
435     Иначе
437       Вызывает ChangedHandles.Emplace((*ComponentMaterialHandles)[ChangedMaterialIdx])
441   Вызывает OnSourceMaterialsChanged().ExecuteIfBound(InPrimitiveComponent, ChangedHandles)
```

<a id="sym-833531"></a>

## FAvaMaskActorMaterialCollectionHandle::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 445 · function

```
AActor * FAvaMaskActorMaterialCollectionHandle::GetActor() const
```

AST · строки 445–453

```
447 Если (AActor* Actor = WeakActor.Get())
449   Возвращает Actor
452 Возвращает nullptr
```

<a id="sym-833532"></a>

## FAvaMaskActorMaterialCollectionHandle::GetPrimitiveComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 455 · function

```
TConstArrayView<UPrimitiveComponent * > FAvaMaskActorMaterialCollectionHandle::GetPrimitiveComponents()
```

AST · строки 455–458

```
457 Возвращает LastResolvedComponents
```

<a id="sym-833533"></a>

## FAvaMaskActorMaterialCollectionHandle::RefreshComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 460 · function

```
void FAvaMaskActorMaterialCollectionHandle::RefreshComponents()
```

AST · строки 460–479

```
462 Вызывает WeakComponents.Reset()
463 Вызывает LastResolvedComponents.Reset()
465 Если (const AActor* Actor = GetActor())
467   Объявляет — TSet<UPrimitiveComponent*> PrimitiveComponents;
468   Объявляет — const int32 NumComponentsFound = UE::Ava::Internal::GetComponents<UPrimitiveComponent>(Actor, PrimitiveComponents, true);
470   Вызывает WeakComponents.Reserve(NumComponentsFound)
471   Вызывает LastResolvedComponents.Reserve(NumComponentsFound)
473   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
475     Вызывает WeakComponents.Emplace(UE::AvaMask::Internal::MakeComponentReference(Actor, PrimitiveComponent))
476     Вызывает LastResolvedComponents.Emplace(PrimitiveComponent)
```

<a id="sym-833534"></a>

## FAvaMaskActorMaterialCollectionHandle::RefreshMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.cpp, строка 481 · function

```
bool FAvaMaskActorMaterialCollectionHandle::RefreshMaterials()
```

AST · строки 481–545

```
483 Вызывает ensureMsgf(!bIsIteratingMaterials, TEXT("Refresh should not happen when iterating over material handles"))
485 Объявляет — const int32 ProbableNumMaterials = FMath::Max(1, GetNumMaterials());
487 Вызывает OccupiedMaterialSlots.Reset()
488 Вызывает OccupiedMaterialSlots.Reserve(ProbableNumMaterials)
490 Вызывает WeakMaterials.Reset()
491 Вызывает WeakMaterials.Reserve(ProbableNumMaterials)
493 Вызывает MaterialHandles.Reset()
494 Вызывает MaterialHandles.Reserve(ProbableNumMaterials)
496 Вызывает MaterialAssignmentObservers.Reset()
497 Вызывает MaterialAssignmentObservers.Reserve(ProbableNumMaterials)
499 Объявляет — UAvaObjectHandleSubsystem* HandleSubsystem = UE::Ava::Internal::GetObjectHandleSubsystem();
500 Если (!HandleSubsystem)
502   Вызывает UE_LOGF(LogAvaMask, Error, "ObjectHandleSubsystem was invalid")
503   Возвращает false
506 Объявляет — const TConstArrayView<UPrimitiveComponent*> PrimitiveComponents = GetPrimitiveComponents();
507 Объявляет — TArray<FSoftComponentReference>& ComponentRefs = WeakComponents;
509 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < PrimitiveComponents.Num(); ++ComponentIdx)
511   Объявляет — UPrimitiveComponent* PrimitiveComponent = PrimitiveComponents[ComponentIdx];
512   Объявляет — FSoftComponentReference ComponentReference = ComponentRefs[ComponentIdx];
514   Объявляет — TBitArray<>& OccupiedComponentMaterials = OccupiedMaterialSlots.Emplace(ComponentReference);
515   Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>>& ComponentMaterials = WeakMaterials.Emplace(ComponentReference);
516   Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>>& ComponentMaterialHandles = MaterialHandles.Emplace(ComponentReference);
518   Объявляет — const TUniquePtr<FAvaMaskMaterialAssignmentObserver>& MaterialAssignmentObserver = MaterialAssignmentObservers.Emplace(ComponentReference, MakeUnique<FAvaMaskMaterialAssignmentObserver>(PrimitiveComponent));
520   Объявляет — const int32 NumComponentMaterials = PrimitiveComponent->GetNumMaterials();
521   Вызывает OccupiedComponentMaterials.Init(false, NumComponentMaterials)
522   Вызывает ComponentMaterials.Init(nullptr, NumComponentMaterials)
523   Вызывает ComponentMaterialHandles.Init(nullptr, NumComponentMaterials)
525   Цикл — for (int32 SlotIdx = 0; SlotIdx < NumComponentMaterials; ++SlotIdx)
527     Объявляет — UMaterialInterface* Material = PrimitiveComponent->GetMaterial(SlotIdx);
528     Записывает в OccupiedComponentMaterials[SlotIdx] значение Material != nullptr
529     Если (Material == nullptr)
531       Записывает в ComponentMaterials[SlotIdx] значение Material
532       Записывает в ComponentMaterialHandles[SlotIdx] значение nullptr
534     Иначе
536       Записывает в ComponentMaterials[SlotIdx] значение Material
537       Записывает в ComponentMaterialHandles[SlotIdx] значение HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(Material, UE::AvaMask::Internal::HandleTag)
541   Вызывает MaterialAssignmentObserver->OnMaterialAssigned().AddRaw(this, &FAvaMaskActorMaterialCollectionHandle::OnMaterialAssignmentChanged)
544 Возвращает true
```

<a id="sym-833535"></a>

## FAvaMaskActorMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 39 · prototype

```
FAvaMaskActorMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskActorMaterialCollectionHandle,TAvaMaskMaterialCollectionHandle<FAvaMaskActorMaterialCollectionHandleData>)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833536"></a>

## FAvaMaskActorMaterialCollectionHandle::FAvaMaskActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 41 · prototype

```
FAvaMaskActorMaterialCollectionHandle::FAvaMaskActorMaterialCollectionHandle(AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833513)

<a id="sym-833537"></a>

## FAvaMaskActorMaterialCollectionHandle::~FAvaMaskActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 42 · prototype

```
FAvaMaskActorMaterialCollectionHandle::~FAvaMaskActorMaterialCollectionHandle()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833538"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 45 · prototype

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskActorMaterialCollectionHandle::GetMaterials()
```

[Разбор связанной реализации](symbols-0834.md#sym-833514)

Комментарий исходника

```
~Begin IAvaMaskMaterialCollectionProvider
```

<a id="sym-833539"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 46 · prototype

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskActorMaterialCollectionHandle::GetMaterialHandles()
```

[Разбор связанной реализации](symbols-0834.md#sym-833515)

<a id="sym-833540"></a>

## FAvaMaskActorMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 47 · prototype

```
int32 FAvaMaskActorMaterialCollectionHandle::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833516)

<a id="sym-833541"></a>

## FAvaMaskActorMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 49 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833517)

<a id="sym-833542"></a>

## FAvaMaskActorMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 50 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

[Разбор связанной реализации](symbols-0834.md#sym-833518)

<a id="sym-833543"></a>

## FAvaMaskActorMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 52 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833519)

<a id="sym-833544"></a>

## FAvaMaskActorMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 58 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833520)

<a id="sym-833545"></a>

## FAvaMaskActorMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 65 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833521)

<a id="sym-833546"></a>

## FAvaMaskActorMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 71 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833522)

<a id="sym-833547"></a>

## FAvaMaskActorMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 78 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833523)

<a id="sym-833548"></a>

## FAvaMaskActorMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 79 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833524)

<a id="sym-833549"></a>

## FAvaMaskActorMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 81 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833525)

<a id="sym-833550"></a>

## FAvaMaskActorMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 84 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833526)

<a id="sym-833551"></a>

## FAvaMaskActorMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 88 · prototype

```
FStructView FAvaMaskActorMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833527)

Комментарий исходника

```
~Begin TAvaMaskMaterialCollectionHandle
```

<a id="sym-833552"></a>

## FAvaMaskActorMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 93 · prototype

```
::FStructView FAvaMaskActorMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833528)

<a id="sym-833553"></a>

## FAvaMaskActorMaterialCollectionHandle::IsSlotOccupied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 100 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::IsSlotOccupied(const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833529)

<a id="sym-833554"></a>

## FAvaMaskActorMaterialCollectionHandle::OnMaterialAssignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 102 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::OnMaterialAssignmentChanged(UPrimitiveComponent * InPrimitiveComponent,const int32 InPrevSlotNum,const int32 InNewSlotNum,const TArray<int32> & InChangedMaterialSlots)
```

[Разбор связанной реализации](symbols-0834.md#sym-833530)

<a id="sym-833555"></a>

## FAvaMaskActorMaterialCollectionHandle::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 104 · prototype

```
AActor * FAvaMaskActorMaterialCollectionHandle::GetActor() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833531)

<a id="sym-833556"></a>

## FAvaMaskActorMaterialCollectionHandle::GetPrimitiveComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 105 · prototype

```
TConstArrayView<UPrimitiveComponent * > FAvaMaskActorMaterialCollectionHandle::GetPrimitiveComponents()
```

[Разбор связанной реализации](symbols-0834.md#sym-833532)

<a id="sym-833557"></a>

## FAvaMaskActorMaterialCollectionHandle::RefreshComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 107 · prototype

```
void FAvaMaskActorMaterialCollectionHandle::RefreshComponents()
```

[Разбор связанной реализации](symbols-0834.md#sym-833533)

<a id="sym-833558"></a>

## FAvaMaskActorMaterialCollectionHandle::RefreshMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskActorMaterialCollectionHandle.h, строка 110 · prototype

```
bool FAvaMaskActorMaterialCollectionHandle::RefreshMaterials()
```

[Разбор связанной реализации](symbols-0834.md#sym-833534)

Комментарий исходника

```
Return false if Actor invalid.
```

<a id="sym-833559"></a>

## UE::AvaMask::Private::RemoveUnused

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 22 · function

```
void UE::AvaMask::Private::RemoveUnused(TMap<int32,PairValueType> & InOutMap,const TSet<int32> & InUsedKeys)
```

AST · строки 22–34

```
24 Объявляет — TSet<int32> Keys;
25 Вызывает InOutMap.GetKeys(Keys)
27 Объявляет — TSet<int32> UnusedKeys = Keys;
28 Записывает в UnusedKeys значение UnusedKeys.Difference(InUsedKeys)
30 Перебор — for (const int32 UnusedKey : UnusedKeys)
32   Вызывает InOutMap.Remove(UnusedKey)
```

<a id="sym-833560"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::FAvaMaskAvaShapeMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 37 · function

```
FAvaMaskAvaShapeMaterialCollectionHandle::FAvaMaskAvaShapeMaterialCollectionHandle(AActor * InActor)
```

AST · строки 37–43

```
38 Инициализирует — : WeakActor(InActor) , WeakComponent(InActor->GetComponentByClass<UAvaShapeDynamicMeshBase>())
42 Вызывает RefreshMaterials()
```

<a id="sym-833561"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 45 · function

```
FInstancedStruct FAvaMaskAvaShapeMaterialCollectionHandle::MakeDataStruct()
```

AST · строки 45–49

```
47 Объявляет — FInstancedStruct CollectionData = FInstancedStruct::Make<FHandleData>();
48 Возвращает CollectionData
```

<a id="sym-833562"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 51 · function

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterials()
```

AST · строки 51–75

```
53 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
54 Вызывает Materials.Reserve(WeakMaterials.Num())
56 Перебор — for (TPair<int32, TWeakObjectPtr<UMaterialInterface>>& MeshMaterial : WeakMaterials)
58   Если (UMaterialInterface* Material = MeshMaterial.Value.Get())
60     Вызывает Materials.Emplace(Material)
62   Иначе
62     Если (!MeshMaterial.Value.IsExplicitlyNull())
65       Если (RefreshMaterials())
67         Возвращает GetMaterials()
70       Возвращает { }
74 Возвращает Materials
```

<a id="sym-833563"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 77 · function

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandles()
```

AST · строки 77–109

```
80 Вызывает GetMaterials()
82 Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>> MtlHandles;
83 Вызывает MtlHandles.Reserve(MaterialHandles.Num())
85 Если (MaterialHandles.Num() != WeakMaterials.Num())
87   Вызывает RefreshMaterials()
90 Перебор — for (const TPair<int32, TSharedPtr<IAvaMaskMaterialHandle>>& SlotMaterialHandle : MaterialHandles)
93   Объявляет — TSharedPtr<IAvaMaskMaterialHandle> MaterialHandle = SlotMaterialHandle.Value;
94   Если (!UE::Ava::Internal::IsHandleValid(MaterialHandle))
96     Если (RefreshMaterials())
98       Вызывает MaterialHandles.GenerateValueArray(MtlHandles)
99       Выходит из ближайшего цикла или switch — break;
102     Возвращает { }
105   Вызывает MtlHandles.Emplace(MaterialHandle)
108 Возвращает MtlHandles
```

<a id="sym-833564"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 111 · function

```
int32 FAvaMaskAvaShapeMaterialCollectionHandle::GetNumMaterials() const
```

Возвращает результат WeakMaterials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает WeakMaterials.Num()
```

<a id="sym-833565"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 116 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

AST · строки 116–145

```
121 Если (UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
124   Вызывает GetMaterials()
126   Если (!ensure(InSlotIdx < GetNumMaterials()))
128     Вызывает UE_LOGF(LogAvaMask, Error, "SlotIdx (%u) was greater than the number of materials (%u)", InSlotIdx, GetNumMaterials())
129     Завершает вызов без значения
133   Объявляет — const bool bUseSingleMaterial = ShapeComponent->GetUsePrimaryMaterialEverywhere();
134   Объявляет — const int32 MeshIndex = bUseSingleMaterial ? 0 : InSlotIdx;
136   Если (ShapeComponent->IsValidMeshIndex(MeshIndex))
139     Если (!ShapeComponent->IsMaterialType(MeshIndex, EMaterialType::Parametric))
141       Вызывает ShapeComponent->SetMaterial(bUseSingleMaterial ? INDEX_NONE : InSlotIdx, InMaterial)
```

<a id="sym-833566"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 147 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

AST · строки 147–174

```
151 Вызывает check(InMaterials.Num() == InSetToggle.Num())
153 Если (UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
156   Вызывает GetMaterials()
158   Объявляет — bool bAnyMaterialWasSet = false;
160   Цикл — for (int32 MeshIdx = 0; MeshIdx < FMath::Min(WeakMaterials.Num(), InMaterials.Num()); ++MeshIdx)
162     Если (InSetToggle[MeshIdx])
164       Записывает в bAnyMaterialWasSet значение true
165       Вызывает ShapeComponent->SetMaterial(MeshIdx, InMaterials[MeshIdx])
169   Если (bAnyMaterialWasSet)
171     Вызывает ShapeComponent->MarkRenderStateDirty()
```

<a id="sym-833567"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 176 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 176–196

```
182 Если (const UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
185   Вызывает GetMaterials()
187   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(ShapeComponent->GetOwner(), ShapeComponent);
188   Перебор — for (TPair<int32, TWeakObjectPtr<UMaterialInterface>>& Material : WeakMaterials)
190     Если (!InFunction(ComponentReference, Material.Key, Material.Value.Get()))
192       Завершает вызов без значения
```

<a id="sym-833568"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 198 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 198–217

```
200 Если (const UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
203   Вызывает GetMaterialHandles()
206   Объявляет — TMap<int32, TSharedPtr<IAvaMaskMaterialHandle>> MaterialHandlesCopy = MaterialHandles;
208   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(ShapeComponent->GetOwner(), ShapeComponent);
209   Перебор — for (TPair<int32, TSharedPtr<IAvaMaskMaterialHandle>>& MaterialHandle : MaterialHandlesCopy)
211     Если (!InFunction(ComponentReference, MaterialHandle.Key, IsSlotOccupied(MaterialHandle.Key), MaterialHandle.Value))
213       Завершает вызов без значения
```

<a id="sym-833569"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 219 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 219–248

```
225 Если (const UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
228   Вызывает GetMaterials()
230   Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
231   Вызывает MappedMaterials.Init(nullptr, static_cast<TArray<TObjectPtr<UMaterialInterface>>::SizeType>(EText3DGroupType::TypeCount))
233   Объявляет — TBitArray<> SetFlags;
234   Вызывает SetFlags.Init(false, MappedMaterials.Num())
236   Объявляет — int32 MeshIdx = 0;
238   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(ShapeComponent->GetOwner(), ShapeComponent);
239   Перебор — for (TPair<int32, TWeakObjectPtr<UMaterialInterface>>& Material : WeakMaterials)
241     Объявляет — UMaterialInterface* RemappedMaterial = InFunction(ComponentReference, Material.Key, Material.Value.Get());
242     Записывает в MappedMaterials[++MeshIdx] значение RemappedMaterial
243     Записывает в SetFlags[MeshIdx] значение RemappedMaterial != nullptr
246   Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833570"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 250 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 250–280

```
252 Если (const UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
255   Вызывает GetMaterialHandles()
257   Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
258   Объявляет — TBitArray<> SetFlags;
260   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(ShapeComponent->GetOwner(), ShapeComponent);
261   Перебор — for (TPair<int32, TSharedPtr<IAvaMaskMaterialHandle>>& MaterialHandle : MaterialHandles)
263     Объявляет — const TSharedPtr<IAvaMaskMaterialHandle> MappedMaterialHandle = InFunction(ComponentReference, MaterialHandle.Key, IsSlotOccupied(MaterialHandle.Key), MaterialHandle.Value);
264     Объявляет — UMaterialInterface* RemappedMaterial = nullptr;
265     Если (UE::Ava::Internal::IsHandleValid(MappedMaterialHandle))
267       Записывает в RemappedMaterial значение MappedMaterialHandle->GetMaterial()
269     Иначе
271       Записывает в RemappedMaterial значение MaterialHandle.Value->GetMaterial()
274     Вызывает MappedMaterials.Add(RemappedMaterial)
275     Вызывает SetFlags.Add(RemappedMaterial != nullptr)
278   Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833571"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 282 · function

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsValid() const
```

AST · строки 282–285

```
284 Возвращает WeakActor.IsValid() && WeakComponent.IsValid()
```

<a id="sym-833572"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 287 · function

```
UAvaShapeDynamicMeshBase * FAvaMaskAvaShapeMaterialCollectionHandle::GetComponent()
```

AST · строки 287–304

```
289 Если (UAvaShapeDynamicMeshBase* Component = WeakComponent.Get())
291   Возвращает Component
294 Если (const AActor* Actor = WeakActor.Get())
296   Записывает в WeakComponent значение Actor->GetComponentByClass<UAvaShapeDynamicMeshBase>()
297   Если (UAvaShapeDynamicMeshBase* Component = WeakComponent.Get())
299     Возвращает Component
303 Возвращает nullptr
```

<a id="sym-833573"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 306 · function

```
void FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged(UPrimitiveComponent * InPrimitiveComponent,const int32 InPrevSlotNum,const int32 InNewSlotNum,const TArray<int32> & InChangedMaterialSlots)
```

AST · строки 306–332

```
308 Вызывает check(InPrimitiveComponent)
310 Вызывает RefreshMaterials()
312 Если (UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
314   Объявляет — TArray<TSharedPtr<IAvaMaskMaterialHandle>> ChangedHandles;
315   Вызывает ChangedHandles.Reserve(InChangedMaterialSlots.Num())
317   Цикл — for (int32 ChangedMaterialIdx = 0; ChangedMaterialIdx < InChangedMaterialSlots.Num(); ++ChangedMaterialIdx)
319     Если (!MaterialHandles.Contains(ChangedMaterialIdx))
321       Вызывает UE_LOGF(LogAvaMask, Verbose, "No MaterialHandle found slot: %i", ChangedMaterialIdx)
322       Вызывает ChangedHandles.Emplace(nullptr)
324     Иначе
326       Вызывает ChangedHandles.Emplace(MaterialHandles[ChangedMaterialIdx])
330   Вызывает OnSourceMaterialsChanged().ExecuteIfBound(InPrimitiveComponent, ChangedHandles)
```

<a id="sym-833574"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 334 · function

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials()
```

AST · строки 334–449

```
336 Объявляет — UAvaObjectHandleSubsystem* HandleSubsystem = UE::Ava::Internal::GetObjectHandleSubsystem();
337 Если (!HandleSubsystem)
339   Вызывает UE_LOGF(LogAvaMask, Error, "ObjectHandleSubsystem was invalid")
340   Возвращает false
343 Объявляет — const int32 ProbableNumMaterials = FMath::Max(1, GetNumMaterials());
345 Объявляет — auto ResetMaterials = [this]() { OccupiedMaterialSlots.Reset(); WeakMaterials.Reset(); MaterialHandles.Reset(); };
352 Объявляет — TSet<int32> UsedMaterialSlots;
353 Вызывает UsedMaterialSlots.Reserve(ProbableNumMaterials)
355 Вызывает OccupiedMaterialSlots.SetNum(ProbableNumMaterials, false)
357 Вызывает WeakMaterials.Reserve(ProbableNumMaterials)
358 Вызывает MaterialHandles.Reserve(ProbableNumMaterials)
360 Если (UAvaShapeDynamicMeshBase* ShapeComponent = GetComponent())
362   Объявляет — auto RefreshMaterial = [this, ShapeComponent, HandleSubsystem](const int32 InMeshIdx) { // @note: material can be nullptr/none UMaterialInterface* Material = ShapeComponent->GetMaterial(InMeshIdx); if (OccupiedMaterialSlots.IsValidIndex(InMeshIdx)) { OccupiedMaterialSlots[InMeshIdx] = Material != nullptr; } else { OccupiedMaterialSlots.Add(Material != nullptr); } WeakMaterials.Emplace(InMeshIdx, Material); TSharedPtr<IAvaMaskMaterialHandle> MaterialHandle = nullptr; if (ShapeComponent->IsValidMeshIndex(InMeshIdx)) { if (ShapeComponent->IsMaterialType(InMeshIdx, EMaterialType::Parametric)) { if (ShapeComponent->GetParametricMaterialPtr(InMeshIdx)) { MaterialHandle = HandleSubsystem->MakeHandle<IAvaMaskMaterialHandle>(FAvaMaskMaterialReference(ShapeComponent, InMeshIdx), UE::AvaMask::Internal::HandleTag); MaterialHandles.Emplace(InMeshIdx, MaterialHandle); if (!ensureAlways(UE::Ava::Internal::IsHandleValid(MaterialHandle))) { return false; } OccupiedMaterialSlots[InMeshIdx] = true; } } else { MaterialHandle = MaterialHandles.Emplace(InMeshIdx, HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(Material, UE::AvaMask::Internal::HandleTag)); if (!ensureAlways(UE::Ava::Internal::IsHandleValid(MaterialHandle))) { return false; } OccupiedMaterialSlots[InMeshIdx] = true; } } if (UDynamicMeshComponent* MeshComponent = ShapeComponent->GetShapeMeshComponent()) { MaterialAssignmentObserver = MakeUnique<FAvaMaskMaterialAssignmentObserver>(MeshComponent); MaterialAssignmentObserver->OnMaterialAssigned().AddRaw(this, &FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged); } return true; };
417   Объявляет — const bool bUseSingleMaterial = ShapeComponent->GetUsePrimaryMaterialEverywhere();
418   Если (bUseSingleMaterial)
420     Вызывает UsedMaterialSlots.Emplace(0)
421     Если (!RefreshMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY))
423       Вызывает ResetMaterials()
424       Возвращает false
427   Иначе
429     Объявляет — TSet<int32> MeshIndices = ShapeComponent->GetMeshesIndexes();
430     Перебор — for (const int32 MeshIdx : MeshIndices)
432       Если (!RefreshMaterial(MeshIdx))
434         Вызывает ResetMaterials()
435         Возвращает false
439     Вызывает UsedMaterialSlots.Append(MeshIndices)
442   Вызывает UE::AvaMask::Private::RemoveUnused(WeakMaterials, UsedMaterialSlots)
443   Вызывает UE::AvaMask::Private::RemoveUnused(MaterialHandles, UsedMaterialSlots)
445   Возвращает true
448 Возвращает false
```

<a id="sym-833575"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials::__anon4d0080260102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 346 · function

```
FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials::__anon4d0080260102()
```

Лямбда AST · строки 346–350

```
345 Захват лямбды — [this]
347 Вызывает OccupiedMaterialSlots.Reset()
348 Вызывает WeakMaterials.Reset()
349 Вызывает MaterialHandles.Reset()
```

<a id="sym-833576"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials::__anon4d0080260202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 363 · function

```
FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials::__anon4d0080260202(const int32 InMeshIdx)
```

Лямбда AST · строки 363–415

```
362 Захват лямбды — [this, ShapeComponent, HandleSubsystem]
365 Объявляет — UMaterialInterface* Material = ShapeComponent->GetMaterial(InMeshIdx);
366 Если (OccupiedMaterialSlots.IsValidIndex(InMeshIdx))
368   Записывает в OccupiedMaterialSlots[InMeshIdx] значение Material != nullptr
370 Иначе
372   Вызывает OccupiedMaterialSlots.Add(Material != nullptr)
375 Вызывает WeakMaterials.Emplace(InMeshIdx, Material)
377 Объявляет — TSharedPtr<IAvaMaskMaterialHandle> MaterialHandle = nullptr;
379 Если (ShapeComponent->IsValidMeshIndex(InMeshIdx))
381   Если (ShapeComponent->IsMaterialType(InMeshIdx, EMaterialType::Parametric))
383     Если (ShapeComponent->GetParametricMaterialPtr(InMeshIdx))
385       Записывает в MaterialHandle значение HandleSubsystem->MakeHandle<IAvaMaskMaterialHandle>(FAvaMaskMaterialReference(ShapeComponent, InMeshIdx), UE::AvaMask::Internal::HandleTag)
387       Вызывает MaterialHandles.Emplace(InMeshIdx, MaterialHandle)
388       Если (!ensureAlways(UE::Ava::Internal::IsHandleValid(MaterialHandle)))
390         Возвращает false
393       Записывает в OccupiedMaterialSlots[InMeshIdx] значение true
396   Иначе
398     Записывает в MaterialHandle значение MaterialHandles.Emplace(InMeshIdx, HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(Material, UE::AvaMask::Internal::HandleTag))
399     Если (!ensureAlways(UE::Ava::Internal::IsHandleValid(MaterialHandle)))
401       Возвращает false
404     Записывает в OccupiedMaterialSlots[InMeshIdx] значение true
408 Если (UDynamicMeshComponent* MeshComponent = ShapeComponent->GetShapeMeshComponent())
410   Записывает в MaterialAssignmentObserver значение MakeUnique<FAvaMaskMaterialAssignmentObserver>(MeshComponent)
411   Вызывает MaterialAssignmentObserver->OnMaterialAssigned().AddRaw(this, &FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged)
414 Возвращает true
```

<a id="sym-833577"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 451 · function

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 451–462

```
453 Если (InTag == UE::AvaMask::Internal::HandleTag)
455   Если (const AActor* Actor = InInstance.GetTypedObject<AActor>())
457     Возвращает Actor->GetComponentByClass<UAvaShapeDynamicMeshBase>() != nullptr
461 Возвращает false
```

<a id="sym-833578"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 464 · function

```
FStructView FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 464–478

```
469 Если (InParentHandleData)
471   Если (FInstancedStruct* Value = InParentHandleData->MaterialHandleData.Find(InSlotIdx))
473     Возвращает *Value
477 Возвращает nullptr
```

<a id="sym-833579"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 480 · function

```
FStructView FAvaMaskAvaShapeMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 480–495

```
486 Если (!ensureAlways(UE::Ava::Internal::IsHandleValid(InMaterialHandle)))
488   Возвращает nullptr
491 Возвращает UE::Ava::Internal::FindOrAddMaterialHandleData<FHandleData>( InParentHandleData , InMaterialHandle , InSlotIdx)
```

<a id="sym-833580"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsSlotOccupied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.cpp, строка 497 · function

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsSlotOccupied(const int32 InIdx)
```

AST · строки 497–500

```
499 Возвращает OccupiedMaterialSlots.IsValidIndex(InIdx) ? OccupiedMaterialSlots[InIdx] : false
```

<a id="sym-833581"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 41 · prototype

```
FAvaMaskAvaShapeMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskAvaShapeMaterialCollectionHandle,TAvaMaskMaterialCollectionHandle<FAvaMaskAvaShapeMaterialCollectionHandleData>)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833582"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::FAvaMaskAvaShapeMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 43 · prototype

```
FAvaMaskAvaShapeMaterialCollectionHandle::FAvaMaskAvaShapeMaterialCollectionHandle(AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833560)

<a id="sym-833583"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::~FAvaMaskAvaShapeMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 44 · prototype

```
FAvaMaskAvaShapeMaterialCollectionHandle::~FAvaMaskAvaShapeMaterialCollectionHandle()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833584"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 47 · prototype

```
FInstancedStruct FAvaMaskAvaShapeMaterialCollectionHandle::MakeDataStruct()
```

[Разбор связанной реализации](symbols-0834.md#sym-833561)

Комментарий исходника

```
~Begin IAvaMaskMaterialCollectionProvider
```

<a id="sym-833585"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 49 · prototype

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterials()
```

[Разбор связанной реализации](symbols-0834.md#sym-833562)

<a id="sym-833586"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 50 · prototype

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandles()
```

[Разбор связанной реализации](symbols-0834.md#sym-833563)

<a id="sym-833587"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 51 · prototype

```
int32 FAvaMaskAvaShapeMaterialCollectionHandle::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833564)

<a id="sym-833588"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 53 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833565)

<a id="sym-833589"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 54 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

[Разбор связанной реализации](symbols-0834.md#sym-833566)

<a id="sym-833590"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 56 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833567)

<a id="sym-833591"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 62 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833568)

<a id="sym-833592"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 69 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833569)

<a id="sym-833593"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 75 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833570)

<a id="sym-833594"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 82 · prototype

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833571)

<a id="sym-833595"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 85 · prototype

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833577)

<a id="sym-833596"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 89 · prototype

```
FStructView FAvaMaskAvaShapeMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833578)

Комментарий исходника

```
~Begin TAvaMaskMaterialCollectionHandle
```

<a id="sym-833597"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 94 · prototype

```
::FStructView FAvaMaskAvaShapeMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833579)

<a id="sym-833598"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::IsSlotOccupied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 101 · prototype

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::IsSlotOccupied(const int32 InIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833580)

<a id="sym-833599"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 103 · prototype

```
UAvaShapeDynamicMeshBase * FAvaMaskAvaShapeMaterialCollectionHandle::GetComponent()
```

[Разбор связанной реализации](symbols-0834.md#sym-833572)

<a id="sym-833600"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 105 · prototype

```
void FAvaMaskAvaShapeMaterialCollectionHandle::OnMaterialAssignmentChanged(UPrimitiveComponent * InPrimitiveComponent,const int32 InPrevSlotNum,const int32 InNewSlotNum,const TArray<int32> & InChangedMaterialSlots)
```

[Разбор связанной реализации](symbols-0834.md#sym-833573)

<a id="sym-833601"></a>

## FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskAvaShapeMaterialCollectionHandle.h, строка 108 · prototype

```
bool FAvaMaskAvaShapeMaterialCollectionHandle::RefreshMaterials()
```

[Разбор связанной реализации](symbols-0834.md#sym-833574)

Комментарий исходника

```
Return false if Actor invalid.
```

<a id="sym-833602"></a>

## FAvaMaskDesignedMaterialHandle::FAvaMaskDesignedMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 17 · function

```
FAvaMaskDesignedMaterialHandle::FAvaMaskDesignedMaterialHandle(const TWeakObjectPtr<UDynamicMaterialInstance> & InWeakDesignedMaterial)
```

AST · строки 17–32

```
18 Инициализирует — : FAvaDesignedMaterialHandle(InWeakDesignedMaterial)
20 Ветка препроцессора — #if WITH_EDITOR
21   Если (UDynamicMaterialInstance* MaterialInstance = WeakDesignedMaterial.Get())
23     Если (UDynamicMaterialModel* Model = MaterialInstance->GetMaterialModel())
25       Если (UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(Model))
27         Записывает в OnMaterialBuiltHandle значение ModelData->GetOnMaterialBuiltDelegate().AddRaw(this, &FAvaMaskDesignedMaterialHandle::OnMaterialBuilt)
```

<a id="sym-833603"></a>

## FAvaMaskDesignedMaterialHandle::~FAvaMaskDesignedMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 34 · function

```
FAvaMaskDesignedMaterialHandle::~FAvaMaskDesignedMaterialHandle()
```

AST · строки 34–51

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Если (UDynamicMaterialInstance* MaterialInstance = WeakDesignedMaterial.Get())
39     Если (UDynamicMaterialModel* Model = MaterialInstance->GetMaterialModel())
41       Если (UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(Model))
43         Если (OnMaterialBuiltHandle.IsValid())
45           Вызывает ModelData->GetOnMaterialBuiltDelegate().Remove(OnMaterialBuiltHandle)
```

<a id="sym-833604"></a>

## FAvaMaskDesignedMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 53 · function

```
bool FAvaMaskDesignedMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

AST · строки 53–62

```
55 Если (const UMaterialInstanceDynamic* MaterialInstance = WeakMaterialInstance.Get())
57   Вызывает OutParameters.StoreFromMaterial(MaterialInstance)
58   Возвращает true
61 Возвращает false
```

<a id="sym-833605"></a>

## FAvaMaskDesignedMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 64 · function

```
bool FAvaMaskDesignedMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted,const FVector2f & InPadding,bool bInApplyFeathering,float InOuterFeathering,float InInnerFeathering)
```

AST · строки 64–87

```
73 Если (UDynamicMaterialInstance* MaterialInstance = WeakDesignedMaterial.Get())
78   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::InvertParameterInfo, bInInverted ? 1.0f : 0.0f)
79   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::BaseOpacityParameterInfo, FMath::Clamp(InBaseOpacity, 0.0f, 1.0f))
80   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::PaddingParameterInfo, FLinearColor(FMath::Max(0, InPadding.X), FMath::Max(0, InPadding.Y), 0, 0))
81   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::FeatherParameterInfo, FLinearColor(bInApplyFeathering ? 1.0f : 0.0f, FMath::Max(0, InOuterFeathering), FMath::Max(0, InInnerFeathering), FMath::Max(0, FMath::Max(InOuterFeathering, InInnerFeathering))))
83   Возвращает true
86 Возвращает false
```

<a id="sym-833606"></a>

## FAvaMaskDesignedMaterialHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 89 · function

```
const EBlendMode FAvaMaskDesignedMaterialHandle::GetBlendMode()
```

AST · строки 89–110

```
91 Если (const UMaterialInterface* MaterialInstance = GetMaterialInstance())
93   Ветка препроцессора — #if WITH_EDITOR
94     Если (const UDynamicMaterialInstance* DynamicMaterial = Cast<UDynamicMaterialInstance>(MaterialInstance))
96       Если (UDynamicMaterialModel* MaterialModel = DynamicMaterial->GetMaterialModel())
98         Если (UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
100           Возвращает ModelData->GetBlendMode()
106   Возвращает MaterialInstance->GetBlendMode()
109 Возвращает EBlendMode::BLEND_Opaque
```

<a id="sym-833607"></a>

## FAvaMaskDesignedMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 112 · function

```
void FAvaMaskDesignedMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

AST · строки 112–135

```
114 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode( GetBlendMode(), InBlendMode);
116 Ветка препроцессора — #if WITH_EDITOR
117   Если (UDynamicMaterialInstance* MaterialInstance = WeakDesignedMaterial.Get())
119     Если (UDynamicMaterialModel* MaterialModel = MaterialInstance->GetMaterialModel())
121       Если (UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
123         Вызывает ModelData->SetBlendMode(TargetBlendMode)
127   Ветка препроцессора — #else
128     Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
130       Записывает в MaterialInstance->BlendMode значение TargetBlendMode
131       Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение TargetBlendMode
```

<a id="sym-833608"></a>

## FAvaMaskDesignedMaterialHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 137 · function

```
bool FAvaMaskDesignedMaterialHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 137–159

```
140 Если (const UDynamicMaterialInstance* DesignedMaterial = WeakDesignedMaterial.Get())
142   Если (FHandleData* MaterialHandleData = InHandleData.GetPtr<FHandleData>())
144     Вызывает MaterialHandleData->OriginalMaskMaterialParameters.StoreFromMaterial(DesignedMaterial)
146     Записывает в MaterialHandleData->OriginalBlendMode значение GetBlendMode()
148     Записывает в MaterialHandleData->OriginalOutputProcessor значение GetOutputProcessor( MaterialHandleData->OriginalBlendMode == BLEND_Translucent ? BLEND_Translucent : BLEND_Masked )
154     Возвращает true
158 Возвращает false
```

<a id="sym-833609"></a>

## FAvaMaskDesignedMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 161 · function

```
bool FAvaMaskDesignedMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 161–187

```
164 Если (WeakDesignedMaterial.Get())
166   Если (const FHandleData* MaterialHandleData = InHandleData.GetPtr<const FHandleData>())
168     Вызывает SetMaskParameters(nullptr , MaterialHandleData->OriginalMaskMaterialParameters.BaseOpacity , MaterialHandleData->OriginalMaskMaterialParameters.bInvert , MaterialHandleData->OriginalMaskMaterialParameters.Padding , MaterialHandleData->OriginalMaskMaterialParameters.bApplyFeathering , MaterialHandleData->OriginalMaskMaterialParameters.OuterFeatherRadius , MaterialHandleData->OriginalMaskMaterialParameters.InnerFeatherRadius)
176     Ветка препроцессора — #if WITH_EDITOR
177       Вызывает SetOutputProcessor(GetBlendMode(), MaterialHandleData->OriginalOutputProcessor.Get())
180     Вызывает SetBlendMode(MaterialHandleData->OriginalBlendMode)
182     Возвращает true
186 Возвращает false
```

<a id="sym-833610"></a>

## FAvaMaskDesignedMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 189 · function

```
bool FAvaMaskDesignedMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 189–220

```
194 Если (WeakDesignedMaterial.Get())
196   Если (InHandleData.GetPtr<const FHandleData>())
198     Вызывает SetMaskParameters(nullptr , InModifiedParameters.MaterialParameters.BaseOpacity , InModifiedParameters.MaterialParameters.bInvert , InModifiedParameters.MaterialParameters.Padding , InModifiedParameters.MaterialParameters.bApplyFeathering , InModifiedParameters.MaterialParameters.OuterFeatherRadius , InModifiedParameters.MaterialParameters.InnerFeatherRadius)
206     Вызывает SetBlendMode(InModifiedParameters.MaterialParameters.BlendMode)
208     Ветка препроцессора — #if WITH_EDITOR
209       Объявляет — UMaterialFunctionInterface* MaterialFunctionToUse = GetMutableDefault<UAvaMaskSettings>()->GetMaterialFunction();
210       Вызывает SetOutputProcessor(InModifiedParameters.MaterialParameters.BlendMode, MaterialFunctionToUse)
213     Записывает в LastAppliedParameters значение InModifiedParameters
215     Возвращает true
219 Возвращает false
```

<a id="sym-833611"></a>

## FAvaMaskDesignedMaterialHandle::HasRequiredParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 222 · function

```
bool FAvaMaskDesignedMaterialHandle::HasRequiredParameters(TArray<FString> & OutMissingParameterNames)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–226

```
225 Возвращает true
```

<a id="sym-833612"></a>

## FAvaMaskDesignedMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 228 · function

```
bool FAvaMaskDesignedMaterialHandle::IsValid() const
```

Возвращает результат FAvaDesignedMaterialHandle::IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FAvaDesignedMaterialHandle::IsValid()
```

<a id="sym-833613"></a>

## FAvaMaskDesignedMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 233 · function

```
bool FAvaMaskDesignedMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 233–236

```
235 Возвращает InTag == UE::AvaMask::Internal::HandleTag && FAvaDesignedMaterialHandle::IsSupported(InInstance, InTag)
```

<a id="sym-833614"></a>

## FAvaMaskDesignedMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 238 · function

```
UMaterialInstanceDynamic * FAvaMaskDesignedMaterialHandle::GetMaterialInstance()
```

AST · строки 238–251

```
240 Если (UDynamicMaterialInstance* DesignedMaterial = WeakDesignedMaterial.Get())
242   Возвращает DesignedMaterial
245 Если (UMaterialInstanceDynamic* MaterialInstance = Super::GetMaterialInstance())
247   Возвращает MaterialInstance
250 Возвращает nullptr
```

<a id="sym-833615"></a>

## FAvaMaskDesignedMaterialHandle::OnMaterialBuilt

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 254 · function

```
void FAvaMaskDesignedMaterialHandle::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 254–268

```
256 Вызывает check(InMaterialModel)
259 Вызывает SetMaskParameters(nullptr , LastAppliedParameters.MaterialParameters.BaseOpacity , LastAppliedParameters.MaterialParameters.bInvert , LastAppliedParameters.MaterialParameters.Padding , LastAppliedParameters.MaterialParameters.bApplyFeathering , LastAppliedParameters.MaterialParameters.OuterFeatherRadius , LastAppliedParameters.MaterialParameters.InnerFeatherRadius)
267 Вызывает SetBlendMode(LastAppliedParameters.MaterialParameters.BlendMode)
```

<a id="sym-833616"></a>

## FAvaMaskDesignedMaterialHandle::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 270 · function

```
UMaterialFunctionInterface * FAvaMaskDesignedMaterialHandle::GetOutputProcessor(EBlendMode InBlendMode)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 270–305

```
272 Если (UDynamicMaterialInstance* DesignedMaterial = WeakDesignedMaterial.Get())
274   Если (UDynamicMaterialModel* Model = DesignedMaterial->GetMaterialModel())
276     Объявляет — auto GetOutputProcessorForPropertyType = [](UDynamicMaterialModel* InModel, EDMMaterialPropertyType InPropertyType)->UMaterialFunctionInterface* { if (const UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(InModel)) { if (const UDMMaterialProperty* MaterialProperty = ModelData->GetMaterialProperty(InPropertyType)) { return MaterialProperty->GetOutputProcessor(); } } return nullptr; };
289     Выбор ветви — switch (InBlendMode)
291       Ветка EBlendMode::BLEND_Masked
292         Возвращает GetOutputProcessorForPropertyType(Model, EDMMaterialPropertyType::OpacityMask)
294       Ветка EBlendMode::BLEND_Translucent
295         Возвращает GetOutputProcessorForPropertyType(Model, EDMMaterialPropertyType::Opacity)
297       Ветка default
298         Вызывает UE_LOGF(LogAvaMask, Error, "BlendMode not supported: %ls", *UE::AvaMask::Internal::GetBlendModeString(InBlendMode))
299         Возвращает nullptr
304 Возвращает nullptr
```

<a id="sym-833617"></a>

## FAvaMaskDesignedMaterialHandle::GetOutputProcessor::__anon8ed292f40102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 277 · function

```
UMaterialFunctionInterface * FAvaMaskDesignedMaterialHandle::GetOutputProcessor::__anon8ed292f40102(UDynamicMaterialModel* InModel, EDMMaterialPropertyType InPropertyType)
```

Лямбда AST · строки 277–287

```
276 Захват лямбды — []
278 Если (const UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(InModel))
280   Если (const UDMMaterialProperty* MaterialProperty = ModelData->GetMaterialProperty(InPropertyType))
282     Возвращает MaterialProperty->GetOutputProcessor()
286 Возвращает nullptr
```

<a id="sym-833618"></a>

## FAvaMaskDesignedMaterialHandle::SetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 307 · function

```
void FAvaMaskDesignedMaterialHandle::SetOutputProcessor(EBlendMode InBlendMode,UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 307–352

```
309 Если (UDynamicMaterialInstance* DesignedMaterial = WeakDesignedMaterial.Get())
311   Если (!::IsValid(InMaterialFunction))
313     Записывает в InMaterialFunction значение GetMutableDefault<UAvaMaskSettings>()->GetMaterialFunction()
316   Если (UDynamicMaterialModel* Model = DesignedMaterial->GetMaterialModel())
318     Объявляет — auto SetOutputProcessorForPropertyType = [InMaterialFunction](UDynamicMaterialModel* InModel, EDMMaterialPropertyType InPropertyType) { if (const UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(InModel)) { if (UDMMaterialProperty* MaterialProperty = ModelData->GetMaterialProperty(InPropertyType)) { // Check if already set const UMaterialFunctionInterface* OutputProcessorMaterialFunction = MaterialProperty->GetOutputProcessor(); if (OutputProcessorMaterialFunction && OutputProcessorMaterialFunction == InMaterialFunction) { return; } MaterialProperty->SetOutputProcessor(InMaterialFunction); } } };
336     Выбор ветви — switch (InBlendMode)
338       Ветка EBlendMode::BLEND_Masked
339         Вызывает SetOutputProcessorForPropertyType(Model, EDMMaterialPropertyType::OpacityMask)
340         Выходит из ближайшего цикла или switch — break;
342       Ветка EBlendMode::BLEND_Translucent
343         Вызывает SetOutputProcessorForPropertyType(Model, EDMMaterialPropertyType::Opacity)
344         Выходит из ближайшего цикла или switch — break;
346       Ветка default
347         Вызывает UE_LOGF(LogAvaMask, Error, "BlendMode not supported: %ls", *UE::AvaMask::Internal::GetBlendModeString(InBlendMode))
348         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-833619"></a>

## FAvaMaskDesignedMaterialHandle::SetOutputProcessor::__anon8ed292f40202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 319 · function

```
FAvaMaskDesignedMaterialHandle::SetOutputProcessor::__anon8ed292f40202(UDynamicMaterialModel* InModel, EDMMaterialPropertyType InPropertyType)
```

Лямбда AST · строки 319–334

```
318 Захват лямбды — [InMaterialFunction]
320 Если (const UDynamicMaterialModelEditorOnlyData* ModelData = UDynamicMaterialModelEditorOnlyData::Get(InModel))
322   Если (UDMMaterialProperty* MaterialProperty = ModelData->GetMaterialProperty(InPropertyType))
325     Объявляет — const UMaterialFunctionInterface* OutputProcessorMaterialFunction = MaterialProperty->GetOutputProcessor();
326     Если (OutputProcessorMaterialFunction && OutputProcessorMaterialFunction == InMaterialFunction)
328       Завершает вызов без значения
331     Вызывает MaterialProperty->SetOutputProcessor(InMaterialFunction)
```

<a id="sym-833620"></a>

## FAvaMaskDesignedMaterialHandle::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.cpp, строка 354 · function

```
UMaterialFunctionInterface * FAvaMaskDesignedMaterialHandle::GetOutputProcessor(EBlendMode InBlendMode)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 354–357

```
356 Возвращает nullptr
```

<a id="sym-833621"></a>

## FAvaMaskDesignedMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 37 · prototype

```
FAvaMaskDesignedMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskDesignedMaterialHandle,FAvaDesignedMaterialHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833622"></a>

## FAvaMaskDesignedMaterialHandle::FAvaMaskDesignedMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 39 · prototype

```
FAvaMaskDesignedMaterialHandle::FAvaMaskDesignedMaterialHandle(const TWeakObjectPtr<UDynamicMaterialInstance> & InWeakDesignedMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833602)

<a id="sym-833623"></a>

## FAvaMaskDesignedMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 43 · prototype

```
bool FAvaMaskDesignedMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0834.md#sym-833604)

Комментарий исходника

```
~Begin IAvaMaskMaterialHandle
```

<a id="sym-833624"></a>

## FAvaMaskDesignedMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 44 · prototype

```
bool FAvaMaskDesignedMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted,const FVector2f & InPadding,bool bInApplyFeathering,float InOuterFeathering,float InInnerFeathering)
```

[Разбор связанной реализации](symbols-0834.md#sym-833605)

<a id="sym-833625"></a>

## FAvaMaskDesignedMaterialHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 45 · prototype

```
const EBlendMode FAvaMaskDesignedMaterialHandle::GetBlendMode()
```

[Разбор связанной реализации](symbols-0834.md#sym-833606)

<a id="sym-833626"></a>

## FAvaMaskDesignedMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 46 · prototype

```
void FAvaMaskDesignedMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833607)

<a id="sym-833627"></a>

## FAvaMaskDesignedMaterialHandle::SetChildMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 47 · function

```
void FAvaMaskDesignedMaterialHandle::SetChildMaterial(UMaterialInstanceDynamic * InChildMaterial)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-833628"></a>

## FAvaMaskDesignedMaterialHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 48 · prototype

```
bool FAvaMaskDesignedMaterialHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833608)

<a id="sym-833629"></a>

## FAvaMaskDesignedMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 49 · prototype

```
bool FAvaMaskDesignedMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833609)

<a id="sym-833630"></a>

## FAvaMaskDesignedMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 51 · prototype

```
bool FAvaMaskDesignedMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833610)

<a id="sym-833631"></a>

## FAvaMaskDesignedMaterialHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 57 · function

```
FString FAvaMaskDesignedMaterialHandle::GetMaterialName()
```

Возвращает результат Super::GetMaterialName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Super::GetMaterialName()
```

<a id="sym-833632"></a>

## FAvaMaskDesignedMaterialHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 58 · function

```
UMaterialInterface * FAvaMaskDesignedMaterialHandle::GetMaterial()
```

Возвращает результат Super::GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Super::GetMaterial()
```

<a id="sym-833633"></a>

## FAvaMaskDesignedMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 59 · function

```
void FAvaMaskDesignedMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

Передаёт управление Super::CopyParametersFrom с аргументами InSourceMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает Super::CopyParametersFrom(InSourceMaterial)
```

<a id="sym-833634"></a>

## FAvaMaskDesignedMaterialHandle::HasRequiredParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 60 · prototype

```
bool FAvaMaskDesignedMaterialHandle::HasRequiredParameters(TArray<FString> & OutMissingParameterNames)
```

[Разбор связанной реализации](symbols-0834.md#sym-833611)

<a id="sym-833635"></a>

## FAvaMaskDesignedMaterialHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 61 · function

```
void FAvaMaskDesignedMaterialHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

Передаёт управление Super::SetParentMaterial с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает Super::SetParentMaterial(InMaterial)
```

<a id="sym-833636"></a>

## FAvaMaskDesignedMaterialHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 62 · function

```
UMaterialInterface * FAvaMaskDesignedMaterialHandle::GetParentMaterial()
```

Возвращает результат Super::GetParentMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает Super::GetParentMaterial()
```

<a id="sym-833637"></a>

## FAvaMaskDesignedMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 66 · prototype

```
bool FAvaMaskDesignedMaterialHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833612)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833638"></a>

## FAvaMaskDesignedMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 69 · prototype

```
bool FAvaMaskDesignedMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833613)

<a id="sym-833639"></a>

## FAvaMaskDesignedMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 72 · prototype

```
UMaterialInstanceDynamic * FAvaMaskDesignedMaterialHandle::GetMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833614)

<a id="sym-833640"></a>

## FAvaMaskDesignedMaterialHandle::OnMaterialBuilt

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 75 · prototype

```
void FAvaMaskDesignedMaterialHandle::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0834.md#sym-833615)

<a id="sym-833641"></a>

## FAvaMaskDesignedMaterialHandle::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 77 · prototype

```
UMaterialFunctionInterface * FAvaMaskDesignedMaterialHandle::GetOutputProcessor(EBlendMode InBlendMode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0834.md#sym-833616) · [вариант 2](symbols-0834.md#sym-833620)

<a id="sym-833642"></a>

## FAvaMaskDesignedMaterialHandle::SetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 78 · prototype

```
void FAvaMaskDesignedMaterialHandle::SetOutputProcessor(EBlendMode InBlendMode,UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833618)

<a id="sym-833643"></a>

## FAvaMaskDesignedMaterialHandle::GetOutputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskDesignedMaterialHandle.h, строка 81 · prototype

```
UMaterialFunctionInterface * FAvaMaskDesignedMaterialHandle::GetOutputProcessor(EBlendMode InBlendMode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0834.md#sym-833616) · [вариант 2](symbols-0834.md#sym-833620)

Комментарий исходника

```
Dummy, returns nullptr
```

<a id="sym-833644"></a>

## FAvaMaskMaterialAssignmentObserver::FAvaMaskMaterialAssignmentObserver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.cpp, строка 12 · function

```
FAvaMaskMaterialAssignmentObserver::FAvaMaskMaterialAssignmentObserver(UPrimitiveComponent * InComponent)
```

AST · строки 12–29

```
13 Инициализирует — : ComponentWeak(InComponent)
15 Вызывает check(InComponent)
17 Записывает в SlotCount значение InComponent->GetNumMaterials()
18 Вызывает Materials.AddDefaulted(InComponent->GetNumMaterials())
20 Цикл — for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx)
22   Записывает в Materials[MaterialIdx] значение InComponent->GetMaterial(MaterialIdx)
25 Если (!UPrimitiveComponent::MarkRenderStateDirtyEvent.IsBoundToObject(this))
27   Записывает в RenderStateDirtyHandle значение UPrimitiveComponent::MarkRenderStateDirtyEvent.AddRaw(this, &FAvaMaskMaterialAssignmentObserver::OnComponentRenderStateDirty)
```

<a id="sym-833645"></a>

## FAvaMaskMaterialAssignmentObserver::~FAvaMaskMaterialAssignmentObserver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.cpp, строка 31 · function

```
FAvaMaskMaterialAssignmentObserver::~FAvaMaskMaterialAssignmentObserver()
```

AST · строки 31–37

```
33 Если (RenderStateDirtyHandle.IsValid())
35   Вызывает UPrimitiveComponent::MarkRenderStateDirtyEvent.Remove(RenderStateDirtyHandle)
```

<a id="sym-833646"></a>

## FAvaMaskMaterialAssignmentObserver::OnMaterialAssigned

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.cpp, строка 39 · function

```
FAvaMaskMaterialAssignmentObserver::FOnMaterialAssignedDelegate & FAvaMaskMaterialAssignmentObserver::OnMaterialAssigned()
```

Границы Ctags · строки 39–42

```
41 Возвращает OnMaterialAssignedDelegate
```

<a id="sym-833647"></a>

## FAvaMaskMaterialAssignmentObserver::GetPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.cpp, строка 44 · function

```
UPrimitiveComponent * FAvaMaskMaterialAssignmentObserver::GetPrimitiveComponent() const
```

Возвращает результат ComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ComponentWeak.Get()
```

<a id="sym-833648"></a>

## FAvaMaskMaterialAssignmentObserver::OnComponentRenderStateDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.cpp, строка 49 · function

```
void FAvaMaskMaterialAssignmentObserver::OnComponentRenderStateDirty(UActorComponent & InComponent)
```

AST · строки 49–91

```
52 Если (UPrimitiveComponent* Component = ComponentWeak.Get())
54   Если (&InComponent == Component)
56     Объявляет — const int32 PreviousSlotCount = SlotCount;
57     Объявляет — const int32 NewSlotCount = Component->GetNumMaterials();
58     Записывает в SlotCount значение NewSlotCount
60     Объявляет — TArray<int32> ChangedMaterialSlots;
61     Вызывает ChangedMaterialSlots.Reserve(NewSlotCount)
63     Вызывает Materials.SetNum(NewSlotCount)
64     Цикл — for (int32 MaterialIdx = 0; MaterialIdx < Component->GetNumMaterials(); ++MaterialIdx)
66       Объявляет — UMaterialInterface* NewMaterial = Component->GetMaterial(MaterialIdx);
68       Если (NewMaterial)
70         Объявляет — const UMaterialInterface* OldMaterial = Cast<UMaterialInterface>(Materials[MaterialIdx].ResolveObjectPtr());
72         Объявляет — const bool bDifferentObject = OldMaterial != NewMaterial;
73         Объявляет — const bool bSameBaseMaterial = OldMaterial != nullptr && NewMaterial->IsA<UMaterialInstanceDynamic>() && OldMaterial->GetMaterial() == NewMaterial->GetMaterial();
76         Если (bDifferentObject && !bSameBaseMaterial)
78           Вызывает ChangedMaterialSlots.Add(MaterialIdx)
82       Записывает в Materials[MaterialIdx] значение NewMaterial
85     Если (!ChangedMaterialSlots.IsEmpty())
87       Вызывает OnMaterialAssigned().Broadcast(Component, PreviousSlotCount, NewSlotCount, ChangedMaterialSlots)
```

<a id="sym-833649"></a>

## FAvaMaskMaterialAssignmentObserver::FAvaMaskMaterialAssignmentObserver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.h, строка 20 · prototype

```
FAvaMaskMaterialAssignmentObserver::FAvaMaskMaterialAssignmentObserver(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833644)

<a id="sym-833650"></a>

## FAvaMaskMaterialAssignmentObserver::~FAvaMaskMaterialAssignmentObserver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.h, строка 21 · prototype

```
FAvaMaskMaterialAssignmentObserver::~FAvaMaskMaterialAssignmentObserver()
```

[Разбор связанной реализации](symbols-0834.md#sym-833645)

<a id="sym-833651"></a>

## FAvaMaskMaterialAssignmentObserver::OnMaterialAssigned

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.h, строка 23 · prototype

```
FOnMaterialAssignedDelegate & FAvaMaskMaterialAssignmentObserver::OnMaterialAssigned()
```

[Разбор связанной реализации](symbols-0834.md#sym-833646)

<a id="sym-833652"></a>

## FAvaMaskMaterialAssignmentObserver::GetPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.h, строка 25 · prototype

```
UPrimitiveComponent * FAvaMaskMaterialAssignmentObserver::GetPrimitiveComponent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833647)

<a id="sym-833653"></a>

## FAvaMaskMaterialAssignmentObserver::OnComponentRenderStateDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialAssignmentObserver.h, строка 28 · prototype

```
void FAvaMaskMaterialAssignmentObserver::OnComponentRenderStateDirty(UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833648)

<a id="sym-833654"></a>

## FAvaMaskMaterialInstanceHandle::FAvaMaskMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 12 · function

```
FAvaMaskMaterialInstanceHandle::FAvaMaskMaterialInstanceHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

AST · строки 12–15

```
13 Инициализирует — : FAvaMaterialInstanceHandle(InWeakParentMaterial)
14 Пустое тело функции.
```

<a id="sym-833655"></a>

## FAvaMaskMaterialInstanceHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 17 · function

```
const EBlendMode FAvaMaskMaterialInstanceHandle::GetBlendMode()
```

AST · строки 17–30

```
19 Если (const UMaterialInterface* MaterialInstance = GetMaterialInstance())
21   Возвращает MaterialInstance->GetBlendMode()
24 Если (const UMaterialInterface* Material = GetMaterial())
26   Возвращает Material->GetBlendMode()
29 Возвращает EBlendMode::BLEND_Opaque
```

<a id="sym-833656"></a>

## FAvaMaskMaterialInstanceHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 32 · function

```
void FAvaMaskMaterialInstanceHandle::SetBlendMode(const EBlendMode InBlendMode)
```

AST · строки 32–44

```
34 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(GetBlendMode(), InBlendMode);
35 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
37   Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
38   Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение TargetBlendMode
39   Записывает в MaterialInstance->BlendMode значение TargetBlendMode
40   Ветка препроцессора — #if WITH_EDITOR
41     Вызывает MaterialInstance->UpdateCachedData()
```

<a id="sym-833657"></a>

## FAvaMaskMaterialInstanceHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 46 · function

```
bool FAvaMaskMaterialInstanceHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 46–61

```
48 Если (UMaterialInterface* ParentMaterial = GetParentMaterial())
50   Если (FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
52     Записывает в HandleData->OriginalMaterial значение ParentMaterial
53     Вызывает HandleData->OriginalMaskMaterialParameters.StoreFromMaterial(ParentMaterial)
54     Записывает в HandleData->OriginalBlendMode значение GetBlendMode()
57   Возвращает true
60 Возвращает false
```

<a id="sym-833658"></a>

## FAvaMaskMaterialInstanceHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 63 · function

```
bool FAvaMaskMaterialInstanceHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 63–87

```
67 Если (const FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
69   Вызывает SetBlendMode(HandleData->OriginalBlendMode)
70   Вызывает SetMaskParameters(nullptr , HandleData->OriginalMaskMaterialParameters.BaseOpacity , HandleData->OriginalMaskMaterialParameters.bInvert)
74   Если (UMaterialInterface* OriginalMaterial = HandleData->OriginalMaterial.Get())
76     Вызывает InMaterialSetter(OriginalMaterial)
78   Иначе
78     Если (UMaterialInterface* ParentMaterial = GetParentMaterial())
80       Вызывает InMaterialSetter(ParentMaterial)
83   Возвращает true
86 Возвращает false
```

<a id="sym-833659"></a>

## FAvaMaskMaterialInstanceHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 89 · function

```
bool FAvaMaskMaterialInstanceHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 89–112

```
94 Если (InHandleData.GetPtr<FHandleData>())
96   Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InModifiedParameters.MaterialParameters.BlendMode, GetBlendMode());
97   Если (UMaterialInterface* MaterialInstance = GetOrCreateMaterialInstance(InModifiedParameters.MaterialParameters.CanvasName, TargetBlendMode))
99     Вызывает SetBlendMode(InModifiedParameters.MaterialParameters.BlendMode)
100     Вызывает SetMaskParameters(nullptr , InModifiedParameters.MaterialParameters.BaseOpacity , InModifiedParameters.MaterialParameters.bInvert )
105     Вызывает InMaterialSetter(MaterialInstance)
108   Возвращает true
111 Возвращает true
```

<a id="sym-833660"></a>

## FAvaMaskMaterialInstanceHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 114 · function

```
bool FAvaMaskMaterialInstanceHandle::IsValid() const
```

Возвращает результат FAvaMaterialInstanceHandle::IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FAvaMaterialInstanceHandle::IsValid()
```

<a id="sym-833661"></a>

## FAvaMaskMaterialInstanceHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 119 · function

```
bool FAvaMaskMaterialInstanceHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 119–122

```
121 Возвращает InTag == UE::AvaMask::Internal::HandleTag && Super::IsSupported(InInstance, InTag)
```

<a id="sym-833662"></a>

## FAvaMaskMaterialInstanceHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 124 · function

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetMaterialInstance()
```

Возвращает результат FAvaMaterialInstanceHandle::GetMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FAvaMaterialInstanceHandle::GetMaterialInstance()
```

<a id="sym-833663"></a>

## FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 129 · function

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance(const FName InMaskName,const EBlendMode InBlendMode)
```

AST · строки 129–153

```
133 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InBlendMode, GetBlendMode());
135 Если (UMaterialInstanceDynamic* MaterialInstance = WeakMaterialInstance.Get())
137   Если ((MaterialInstance == GetParentMaterial() || MaterialInstance->GetBaseMaterial() == GetParentMaterial()) && MaterialInstance->BlendMode == TargetBlendMode)
140     Возвращает MaterialInstance
144 Если (UMaterialInterface* ParentMaterial = GetParentMaterial())
146   Объявляет — const uint32 MaterialInstanceKey = UE::AvaMask::Internal::MakeMaterialInstanceKey(ParentMaterial, InMaskName, TargetBlendMode);
147   Объявляет — UMaterialInstanceDynamic* MaterialInstance = UE::AvaMask::Internal::GetMaterialInstanceSubsystem()->GetMaterialInstanceProvider()->FindOrAddMID(ParentMaterial, MaterialInstanceKey, TargetBlendMode);
148   Записывает в WeakMaterialInstance значение MaterialInstance
149   Возвращает MaterialInstance
152 Возвращает nullptr
```

<a id="sym-833664"></a>

## FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.cpp, строка 155 · function

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance()
```

Возвращает результат Super::GetOrCreateMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Super::GetOrCreateMaterialInstance()
```

<a id="sym-833665"></a>

## FAvaMaskMaterialInstanceHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 37 · prototype

```
FAvaMaskMaterialInstanceHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskMaterialInstanceHandle,FAvaMaterialInstanceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833666"></a>

## FAvaMaskMaterialInstanceHandle::FAvaMaskMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 39 · prototype

```
FAvaMaskMaterialInstanceHandle::FAvaMaskMaterialInstanceHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833654)

<a id="sym-833667"></a>

## FAvaMaskMaterialInstanceHandle::~FAvaMaskMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 40 · prototype

```
FAvaMaskMaterialInstanceHandle::~FAvaMaskMaterialInstanceHandle()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833668"></a>

## FAvaMaskMaterialInstanceHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 43 · prototype

```
const EBlendMode FAvaMaskMaterialInstanceHandle::GetBlendMode()
```

[Разбор связанной реализации](symbols-0834.md#sym-833655)

Комментарий исходника

```
~Begin IAvaMaskMaterialHandle
```

<a id="sym-833669"></a>

## FAvaMaskMaterialInstanceHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 44 · prototype

```
void FAvaMaskMaterialInstanceHandle::SetBlendMode(const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833656)

<a id="sym-833670"></a>

## FAvaMaskMaterialInstanceHandle::SetChildMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 45 · function

```
void FAvaMaskMaterialInstanceHandle::SetChildMaterial(UMaterialInstanceDynamic * InChildMaterial)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-833671"></a>

## FAvaMaskMaterialInstanceHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 46 · prototype

```
bool FAvaMaskMaterialInstanceHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833657)

<a id="sym-833672"></a>

## FAvaMaskMaterialInstanceHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 47 · prototype

```
bool FAvaMaskMaterialInstanceHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833658)

<a id="sym-833673"></a>

## FAvaMaskMaterialInstanceHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 50 · prototype

```
bool FAvaMaskMaterialInstanceHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833659)

<a id="sym-833674"></a>

## FAvaMaskMaterialInstanceHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 57 · function

```
FString FAvaMaskMaterialInstanceHandle::GetMaterialName()
```

Возвращает результат Super::GetMaterialName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Super::GetMaterialName()
```

<a id="sym-833675"></a>

## FAvaMaskMaterialInstanceHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 58 · function

```
UMaterialInterface * FAvaMaskMaterialInstanceHandle::GetMaterial()
```

Возвращает результат FAvaMaterialInstanceHandle::GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FAvaMaterialInstanceHandle::GetMaterial()
```

<a id="sym-833676"></a>

## FAvaMaskMaterialInstanceHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 59 · function

```
void FAvaMaskMaterialInstanceHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

Передаёт управление FAvaMaterialInstanceHandle::CopyParametersFrom с аргументами InSourceMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает FAvaMaterialInstanceHandle::CopyParametersFrom(InSourceMaterial)
```

<a id="sym-833677"></a>

## FAvaMaskMaterialInstanceHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 60 · function

```
void FAvaMaskMaterialInstanceHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

Передаёт управление FAvaMaterialInstanceHandle::SetParentMaterial с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает FAvaMaterialInstanceHandle::SetParentMaterial(InMaterial)
```

<a id="sym-833678"></a>

## FAvaMaskMaterialInstanceHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 61 · function

```
UMaterialInterface * FAvaMaskMaterialInstanceHandle::GetParentMaterial()
```

Возвращает результат FAvaMaterialInstanceHandle::GetParentMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FAvaMaterialInstanceHandle::GetParentMaterial()
```

<a id="sym-833679"></a>

## FAvaMaskMaterialInstanceHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 65 · prototype

```
bool FAvaMaskMaterialInstanceHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833660)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833680"></a>

## FAvaMaskMaterialInstanceHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 68 · prototype

```
bool FAvaMaskMaterialInstanceHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833661)

<a id="sym-833681"></a>

## FAvaMaskMaterialInstanceHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 71 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833662)

<a id="sym-833682"></a>

## FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 72 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance(const FName InMaskName,const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833663)

<a id="sym-833683"></a>

## FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialInstanceHandle.h, строка 73 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMaterialInstanceHandle::GetOrCreateMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833664)

<a id="sym-833684"></a>

## FAvaMaskMaterialReference::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.cpp, строка 6 · function

```
FString FAvaMaskMaterialReference::ToString() const
```

AST · строки 6–20

```
8 Объявляет — const UObject* const Object = GetObject();
9 Если (!Object)
11   Возвращает TEXT("(Invalid Reference)")
14 Если (Index == INDEX_NONE)
16   Возвращает Object->GetName()
19 Возвращает FString::Printf(TEXT("%s [%d]"), *Object->GetName(), Index)
```

<a id="sym-833685"></a>

## FAvaMaskMaterialReference::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.cpp, строка 22 · function

```
UObject * FAvaMaskMaterialReference::GetObject() const
```

Возвращает результат ObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ObjectWeak.Get()
```

<a id="sym-833686"></a>

## FAvaMaskMaterialReference::FAvaMaskMaterialReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.h, строка 10 · prototype

```
FAvaMaskMaterialReference::FAvaMaskMaterialReference()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833687"></a>

## FAvaMaskMaterialReference::FAvaMaskMaterialReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.h, строка 12 · function

```
FAvaMaskMaterialReference::FAvaMaskMaterialReference(UObject * InObject,int32 InIndex=INDEX_NONE)
```

AST · строки 12–16

```
13 Инициализирует — : ObjectWeak(InObject) , Index(InIndex)
15 Пустое тело функции.
```

<a id="sym-833688"></a>

## FAvaMaskMaterialReference::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.h, строка 18 · prototype

```
FString FAvaMaskMaterialReference::ToString() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833684)

<a id="sym-833689"></a>

## FAvaMaskMaterialReference::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.h, строка 21 · prototype

```
UObject * FAvaMaskMaterialReference::GetObject() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833685)

Комментарий исходника

```
Resolves the weak object reference
```

<a id="sym-833690"></a>

## FAvaMaskMaterialReference::GetTypedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMaterialReference.h, строка 24 · function

```
T * FAvaMaskMaterialReference::GetTypedObject() const
```

AST · строки 24–27

```
26 Возвращает Cast<T>(GetObject())
```

<a id="sym-833691"></a>

## FAvaMaskMediaPlateMaterialHandle::FAvaMaskMediaPlateMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 11 · function

```
FAvaMaskMediaPlateMaterialHandle::FAvaMaskMediaPlateMaterialHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

AST · строки 11–15

```
12 Инициализирует — : FAvaMaskMaterialInstanceHandle(InWeakParentMaterial)
13 Пустое тело функции.
```

<a id="sym-833692"></a>

## FAvaMaskMediaPlateMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 17 · function

```
void FAvaMaskMediaPlateMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

AST · строки 17–25

```
19 Если (GetParentMaterial() && GetParentMaterial() == GetMaterialInstance())
21   Завершает вызов без значения
24 Вызывает Super::SetBlendMode(InBlendMode)
```

<a id="sym-833693"></a>

## FAvaMaskMediaPlateMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 27 · function

```
bool FAvaMaskMediaPlateMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 27–50

```
30 Если (!FAvaMaterialInstanceHandle::IsSupported(InInstance, InTag))
32   Возвращает false
37 Если (const UMaterialInstance* MaterialInstance = InInstance.GetTypedObject<UMaterialInstance>())
39   Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MaterialInstance->GetOuter()))
42     Если (const AMediaPlate* MediaPlate = Cast<AMediaPlate>(StaticMeshComponent->GetOuter()))
45       Возвращает MediaPlate->StaticMeshComponent == StaticMeshComponent
49 Возвращает false
```

<a id="sym-833694"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 52 · function

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance(const FName InMaskName,const EBlendMode InBlendMode)
```

AST · строки 52–61

```
54 Если (UMaterialInstanceDynamic* MaterialInstance = GetOrCreateMaterialInstanceImpl())
56   Возвращает MaterialInstance
60 Возвращает Super::GetOrCreateMaterialInstance(InMaskName, InBlendMode)
```

<a id="sym-833695"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 63 · function

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance()
```

AST · строки 63–70

```
65 Если (UMaterialInstanceDynamic* MaterialInstance = GetOrCreateMaterialInstanceImpl())
67   Возвращает MaterialInstance
69 Возвращает Super::GetOrCreateMaterialInstance()
```

<a id="sym-833696"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstanceImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.cpp, строка 72 · function

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstanceImpl()
```

AST · строки 72–90

```
74 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
76   Возвращает MaterialInstance
79 Если (UMaterialInterface* ParentMaterial = GetParentMaterial())
82   Если (UObject* Outer = Cast<UStaticMeshComponent>(ParentMaterial->GetOuter()))
84     Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(ParentMaterial, Outer);
85     Записывает в WeakMaterialInstance значение MaterialInstance
86     Возвращает MaterialInstance
89 Возвращает nullptr
```

<a id="sym-833697"></a>

## FAvaMaskMediaPlateMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 10 · prototype

```
FAvaMaskMediaPlateMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskMediaPlateMaterialHandle,FAvaMaskMaterialInstanceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833698"></a>

## FAvaMaskMediaPlateMaterialHandle::FAvaMaskMediaPlateMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 12 · prototype

```
FAvaMaskMediaPlateMaterialHandle::FAvaMaskMediaPlateMaterialHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833691)

<a id="sym-833699"></a>

## FAvaMaskMediaPlateMaterialHandle::~FAvaMaskMediaPlateMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 13 · prototype

```
FAvaMaskMediaPlateMaterialHandle::~FAvaMaskMediaPlateMaterialHandle()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833700"></a>

## FAvaMaskMediaPlateMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 16 · prototype

```
void FAvaMaskMediaPlateMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833692)

Комментарий исходника

```
~ Begin IAvaMaskMaterialHandle
```

<a id="sym-833701"></a>

## FAvaMaskMediaPlateMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 19 · prototype

```
bool FAvaMaskMediaPlateMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833693)

<a id="sym-833702"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 23 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance(const FName InMaskName,const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833694)

Комментарий исходника

```
~ Begin FAvaMaskMaterialInstanceHandle
```

<a id="sym-833703"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 27 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833695)

Комментарий исходника

```
~ Begin FAvaMaterialInstanceHandle
```

<a id="sym-833704"></a>

## FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstanceImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskMediaPlateMaterialHandle.h, строка 30 · prototype

```
UMaterialInstanceDynamic * FAvaMaskMediaPlateMaterialHandle::GetOrCreateMaterialInstanceImpl()
```

[Разбор связанной реализации](symbols-0834.md#sym-833696)

<a id="sym-833705"></a>

## FAvaMaskParametricMaterialHandle::FAvaMaskParametricMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 11 · function

```
FAvaMaskParametricMaterialHandle::FAvaMaskParametricMaterialHandle(const FAvaMaskMaterialReference & InParametricMaterial)
```

AST · строки 11–26

```
12 Инициализирует — : FAvaParametricMaterialHandle(InParametricMaterial)
14 Если (FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
16   Если (UMaterialInstanceDynamic* MID = ParametricMtl->GetMaterial())
18     Записывает в LastShadingModel значение MID->GetShadingModels()
19     Записывает в LastBlendMode значение MID->GetBlendMode()
20     Записывает в LastMaterialInstance значение MID
23   Записывает в OnMaterialParameterChangedHandle значение FAvaShapeParametricMaterial::OnMaterialParameterChanged().AddRaw(this , &FAvaMaskParametricMaterialHandle::OnMaterialChanged)
```

<a id="sym-833706"></a>

## FAvaMaskParametricMaterialHandle::~FAvaMaskParametricMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 28 · function

```
FAvaMaskParametricMaterialHandle::~FAvaMaskParametricMaterialHandle()
```

AST · строки 28–32

```
30 Вызывает FAvaShapeParametricMaterial::OnMaterialParameterChanged().Remove(OnMaterialParameterChangedHandle)
31 Вызывает OnMaterialParameterChangedHandle.Reset()
```

<a id="sym-833707"></a>

## FAvaMaskParametricMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 34 · function

```
bool FAvaMaskParametricMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

AST · строки 34–43

```
36 Если (const UMaterialInstanceDynamic* MaterialInstance = WeakMaterialInstance.Get())
38   Вызывает OutParameters.StoreFromMaterial(MaterialInstance)
39   Возвращает true
42 Возвращает false
```

<a id="sym-833708"></a>

## FAvaMaskParametricMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 45 · function

```
bool FAvaMaskParametricMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted,const FVector2f & InPadding,bool bInApplyFeathering,float InOuterFeathering,float InInnerFeathering)
```

AST · строки 45–73

```
54 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
56   Объявляет — FLinearColor PaddingValueV = FLinearColor(FMath::Max(0, InPadding.X), FMath::Max(0, InPadding.Y), 0, 0);
57   Объявляет — FLinearColor FeatherValueV = FLinearColor(bInApplyFeathering ? 1.0f : 0.0f, FMath::Max(0, InOuterFeathering), FMath::Max(0, InInnerFeathering), FMath::Max(0, FMath::Max(InOuterFeathering, InInnerFeathering)));
59   Вызывает UE_LOGF(LogAvaMask, VeryVerbose, "SetParameters:\nFeather:%ls\n", *FeatherValueV.ToString())
64   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::InvertParameterInfo, bInInverted ? 1.0f : 0.0f)
65   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::BaseOpacityParameterInfo, FMath::Clamp(InBaseOpacity, 0.0f, 1.0f))
66   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::PaddingParameterInfo, PaddingValueV)
67   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::FeatherParameterInfo, FeatherValueV)
69   Возвращает true
72 Возвращает false
```

<a id="sym-833709"></a>

## FAvaMaskParametricMaterialHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 75 · function

```
const EBlendMode FAvaMaskParametricMaterialHandle::GetBlendMode()
```

AST · строки 75–93

```
77 Если (const FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
79   Возвращает ParametricMtl->ShouldUseTranslucentMaterial() ? EBlendMode::BLEND_Translucent : EBlendMode::BLEND_Opaque
82 Если (const UMaterialInterface* MaterialInstance = GetMaterialInstance())
84   Возвращает MaterialInstance->GetBlendMode()
87 Если (const UMaterialInterface* Material = GetMaterial())
89   Возвращает Material->GetBlendMode()
92 Возвращает EBlendMode::BLEND_Opaque
```

<a id="sym-833710"></a>

## FAvaMaskParametricMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 95 · function

```
void FAvaMaskParametricMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

AST · строки 95–110

```
97 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode( GetBlendMode(), InBlendMode);
98 Если (FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
101   Вызывает ParametricMtl->SetTranslucency(TargetBlendMode != EBlendMode::BLEND_Opaque ? EAvaShapeParametricMaterialTranslucency::Enabled : EAvaShapeParametricMaterialTranslucency::Disabled)
102   Завершает вызов без значения
105 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
107   Записывает в MaterialInstance->BlendMode значение TargetBlendMode
108   Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение TargetBlendMode
```

<a id="sym-833711"></a>

## FAvaMaskParametricMaterialHandle::SetChildMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 112 · function

```
void FAvaMaskParametricMaterialHandle::SetChildMaterial(UMaterialInstanceDynamic * InChildMaterial)
```

Выполняет присваивание ChildMaterial из InChildMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в ChildMaterial значение InChildMaterial
```

<a id="sym-833712"></a>

## FAvaMaskParametricMaterialHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 117 · function

```
bool FAvaMaskParametricMaterialHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 117–145

```
120 Если (const FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
122   Вызывает ensureAlways(IsValid())
124   Если (FHandleData* MaterialHandleData = InHandleData.GetPtr<FHandleData>())
126     Записывает в MaterialHandleData->OriginalBlendMode значение GetBlendMode()
128     Объявляет — const UMaterialInterface* Material = ParametricMtl->GetMaterial();
131     Если (!Material)
133       Записывает в Material значение ParametricMtl->GetDefaultMaterial()
136     Вызывает MaterialHandleData->OriginalMaskMaterialParameters.StoreFromMaterial(Material)
137     Записывает в MaterialHandleData->OriginalMaterialStyle значение ParametricMtl->GetStyle()
138     Записывает в MaterialHandleData->OriginalBlendMode значение GetBlendMode()
140     Возвращает true
144 Возвращает false
```

<a id="sym-833713"></a>

## FAvaMaskParametricMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 147 · function

```
bool FAvaMaskParametricMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 147–175

```
151 Если (FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
153   Если (const FHandleData* MaterialHandleData = InHandleData.GetPtr<const FHandleData>())
155     Вызывает SetBlendMode(MaterialHandleData->OriginalBlendMode)
157     Вызывает SetMaskParameters(nullptr , MaterialHandleData->OriginalMaskMaterialParameters.BaseOpacity , MaterialHandleData->OriginalMaskMaterialParameters.bInvert , MaterialHandleData->OriginalMaskMaterialParameters.Padding , MaterialHandleData->OriginalMaskMaterialParameters.bApplyFeathering , MaterialHandleData->OriginalMaskMaterialParameters.OuterFeatherRadius , MaterialHandleData->OriginalMaskMaterialParameters.InnerFeatherRadius)
165     Вызывает ParametricMtl->SetStyle(MaterialHandleData->OriginalMaterialStyle)
166     Вызывает ParametricMtl->SetTranslucency(MaterialHandleData->OriginalBlendMode == EBlendMode::BLEND_Translucent ? EAvaShapeParametricMaterialTranslucency::Enabled : EAvaShapeParametricMaterialTranslucency::Auto)
168     Вызывает InMaterialSetter(ParametricMtl->GetMaterial())
170     Возвращает true
174 Возвращает false
```

<a id="sym-833714"></a>

## FAvaMaskParametricMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 177 · function

```
bool FAvaMaskParametricMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

AST · строки 177–203

```
182 Если (FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
184   Если (InHandleData.GetPtr<const FHandleData>())
186     Вызывает SetBlendMode(InModifiedParameters.MaterialParameters.BlendMode)
188     Вызывает SetMaskParameters(nullptr , InModifiedParameters.MaterialParameters.BaseOpacity , InModifiedParameters.MaterialParameters.bInvert , InModifiedParameters.MaterialParameters.Padding , InModifiedParameters.MaterialParameters.bApplyFeathering , InModifiedParameters.MaterialParameters.OuterFeatherRadius , InModifiedParameters.MaterialParameters.InnerFeatherRadius)
196     Вызывает InMaterialSetter(ParametricMtl->GetMaterial())
198     Возвращает true
202 Возвращает false
```

<a id="sym-833715"></a>

## FAvaMaskParametricMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 205 · function

```
bool FAvaMaskParametricMaterialHandle::IsValid() const
```

Возвращает результат FAvaParametricMaterialHandle::IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FAvaParametricMaterialHandle::IsValid()
```

<a id="sym-833716"></a>

## FAvaMaskParametricMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 210 · function

```
bool FAvaMaskParametricMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 210–213

```
212 Возвращает InTag == UE::AvaMask::Internal::HandleTag && FAvaParametricMaterialHandle::IsSupported(InInstance, InTag)
```

<a id="sym-833717"></a>

## FAvaMaskParametricMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 215 · function

```
UMaterialInstanceDynamic * FAvaMaskParametricMaterialHandle::GetMaterialInstance()
```

Возвращает результат FAvaParametricMaterialHandle::GetMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает FAvaParametricMaterialHandle::GetMaterialInstance()
```

<a id="sym-833718"></a>

## FAvaMaskParametricMaterialHandle::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.cpp, строка 220 · function

```
void FAvaMaskParametricMaterialHandle::OnMaterialChanged(const FAvaShapeParametricMaterial & InMaterial)
```

AST · строки 220–250

```
222 Если ((&InMaterial) != GetParametricMaterial())
224   Завершает вызов без значения
227 Если (const FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
229   Если (UMaterialInstanceDynamic* MaterialInstance = ParametricMtl->GetMaterial())
231     Объявляет — const FMaterialShadingModelField ShadingModel = MaterialInstance->GetShadingModels();
232     Объявляет — const EBlendMode BlendMode = MaterialInstance->GetBlendMode();
234     Если (UMaterialInstance* LastMaterial = LastMaterialInstance.Get())
236       Вызывает MaterialInstance->CopyInterpParameters(LastMaterial)
239     Записывает в LastShadingModel значение ShadingModel
240     Записывает в LastBlendMode значение BlendMode
241     Записывает в LastMaterialInstance значение MaterialInstance
244   Если (UMaterialInstanceDynamic* ChildMtl = ChildMaterial.Get())
247     Вызывает ParametricMtl->SetMaterialParameterValues(ChildMtl)
```

<a id="sym-833719"></a>

## FAvaMaskParametricMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 33 · prototype

```
FAvaMaskParametricMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskParametricMaterialHandle,FAvaParametricMaterialHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833720"></a>

## FAvaMaskParametricMaterialHandle::FAvaMaskParametricMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 35 · prototype

```
FAvaMaskParametricMaterialHandle::FAvaMaskParametricMaterialHandle(const FAvaMaskMaterialReference & InParametricMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833705)

<a id="sym-833721"></a>

## FAvaMaskParametricMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 39 · prototype

```
bool FAvaMaskParametricMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0834.md#sym-833707)

Комментарий исходника

```
~Begin IAvaMaskMaterialHandle
```

<a id="sym-833722"></a>

## FAvaMaskParametricMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 40 · prototype

```
bool FAvaMaskParametricMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted,const FVector2f & InPadding,bool bInApplyFeathering,float InOuterFeathering,float InInnerFeathering)
```

[Разбор связанной реализации](symbols-0834.md#sym-833708)

<a id="sym-833723"></a>

## FAvaMaskParametricMaterialHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 41 · prototype

```
const EBlendMode FAvaMaskParametricMaterialHandle::GetBlendMode()
```

[Разбор связанной реализации](symbols-0834.md#sym-833709)

<a id="sym-833724"></a>

## FAvaMaskParametricMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 42 · prototype

```
void FAvaMaskParametricMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0834.md#sym-833710)

<a id="sym-833725"></a>

## FAvaMaskParametricMaterialHandle::SetChildMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 43 · prototype

```
void FAvaMaskParametricMaterialHandle::SetChildMaterial(UMaterialInstanceDynamic * InChildMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833711)

<a id="sym-833726"></a>

## FAvaMaskParametricMaterialHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 44 · prototype

```
bool FAvaMaskParametricMaterialHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833712)

<a id="sym-833727"></a>

## FAvaMaskParametricMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 45 · prototype

```
bool FAvaMaskParametricMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833713)

<a id="sym-833728"></a>

## FAvaMaskParametricMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 47 · prototype

```
bool FAvaMaskParametricMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833714)

<a id="sym-833729"></a>

## FAvaMaskParametricMaterialHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 53 · function

```
FString FAvaMaskParametricMaterialHandle::GetMaterialName()
```

Возвращает результат Super::GetMaterialName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Super::GetMaterialName()
```

<a id="sym-833730"></a>

## FAvaMaskParametricMaterialHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 54 · function

```
UMaterialInterface * FAvaMaskParametricMaterialHandle::GetMaterial()
```

Возвращает результат FAvaParametricMaterialHandle::GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FAvaParametricMaterialHandle::GetMaterial()
```

<a id="sym-833731"></a>

## FAvaMaskParametricMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 55 · function

```
void FAvaMaskParametricMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

Передаёт управление FAvaParametricMaterialHandle::CopyParametersFrom с аргументами InSourceMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает FAvaParametricMaterialHandle::CopyParametersFrom(InSourceMaterial)
```

<a id="sym-833732"></a>

## FAvaMaskParametricMaterialHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 56 · function

```
void FAvaMaskParametricMaterialHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

Передаёт управление FAvaParametricMaterialHandle::SetParentMaterial с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает FAvaParametricMaterialHandle::SetParentMaterial(InMaterial)
```

<a id="sym-833733"></a>

## FAvaMaskParametricMaterialHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 57 · function

```
UMaterialInterface * FAvaMaskParametricMaterialHandle::GetParentMaterial()
```

Возвращает результат FAvaParametricMaterialHandle::GetParentMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FAvaParametricMaterialHandle::GetParentMaterial()
```

<a id="sym-833734"></a>

## FAvaMaskParametricMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 61 · prototype

```
bool FAvaMaskParametricMaterialHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833715)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833735"></a>

## FAvaMaskParametricMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 64 · prototype

```
bool FAvaMaskParametricMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833716)

<a id="sym-833736"></a>

## FAvaMaskParametricMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 67 · prototype

```
UMaterialInstanceDynamic * FAvaMaskParametricMaterialHandle::GetMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833717)

<a id="sym-833737"></a>

## FAvaMaskParametricMaterialHandle::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskParametricMaterialHandle.h, строка 69 · prototype

```
void FAvaMaskParametricMaterialHandle::OnMaterialChanged(const FAvaShapeParametricMaterial & InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833718)

<a id="sym-833738"></a>

## UE::AvaMask::Private::GetTargetTranslucencyType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 21 · function

```
EText3DMaterialBlendMode UE::AvaMask::Private::GetTargetTranslucencyType(const EText3DMaterialBlendMode InFromMaterial,const EBlendMode InRequired)
```

AST · строки 21–36

```
25 Если (InRequired == EBlendMode::BLEND_Opaque)
27   Возвращает InFromMaterial
30 Если (InFromMaterial == EText3DMaterialBlendMode::Opaque)
32   Возвращает EText3DMaterialBlendMode::Translucent
35 Возвращает InFromMaterial
```

<a id="sym-833739"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::FAvaMaskText3DActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 39 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::FAvaMaskText3DActorMaterialCollectionHandle(AActor * InActor)
```

AST · строки 39–47

```
40 Инициализирует — : WeakActor(InActor) , WeakComponent(InActor->GetComponentByClass<UText3DComponent>())
43 Если (UText3DComponent* Text3DComponent = WeakComponent.Get())
45   Вызывает Text3DComponent->OnTextPostUpdate().AddRaw(this, &FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate)
```

<a id="sym-833740"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::~FAvaMaskText3DActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 49 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::~FAvaMaskText3DActorMaterialCollectionHandle()
```

AST · строки 49–55

```
51 Если (UText3DComponent* Text3DComponent = WeakComponent.Get())
53   Вызывает Text3DComponent->OnTextPostUpdate().RemoveAll(this)
```

<a id="sym-833741"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 57 · function

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials()
```

AST · строки 57–74

```
59 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
61 Если (const UText3DComponent* TextComponent = GetComponent())
63   Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
64   Вызывает Materials.Reserve(GetNumMaterials())
66   Вызывает MaterialExtension->ForEachMaterial([&Materials](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)->bool { Materials.Add(InMaterial); return true; // continue })
73 Возвращает Materials
```

<a id="sym-833742"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials::__anon6d06d5b20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 67 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials::__anon6d06d5b20102(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&Materials]
68 Вызывает Materials.Add(InMaterial)
69 Возвращает true
```

<a id="sym-833743"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 76 · function

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles()
```

AST · строки 76–112

```
78 Если (const UText3DComponent* TextComponent = GetComponent())
80   Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
82   Объявляет — const int32 MaterialCount = GetNumMaterials();
84   Если (MaterialHandles.Num() != MaterialCount || MaterialHandles.ContainsByPredicate([](const TSharedPtr<IAvaMaskMaterialHandle>& InHandle) { return !UE::Ava::Internal::IsHandleValid(InHandle); }))
90     Объявляет — UAvaObjectHandleSubsystem* HandleSubsystem = UE::Ava::Internal::GetObjectHandleSubsystem();
91     Если (!HandleSubsystem)
93       Возвращает MaterialHandles
96     Вызывает MaterialHandles.SetNum(MaterialCount)
97     Объявляет — int32 MaterialIndex = 0;
98     Вызывает MaterialExtension->ForEachMaterial([this, HandleSubsystem, &MaterialIndex](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)->bool { if (!MaterialHandles[MaterialIndex] || MaterialHandles[MaterialIndex]->GetMaterial() != InMaterial) { MaterialHandles[MaterialIndex] = HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(InMaterial, UE::AvaMask::Internal::HandleTag); } MaterialIndex++; return true; // continue })
111 Возвращает MaterialHandles
```

<a id="sym-833744"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles::__anon6d06d5b20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 86 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles::__anon6d06d5b20202(const TSharedPtr<IAvaMaskMaterialHandle>& InHandle)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает !UE::Ava::Internal::IsHandleValid(InHandle)
```

<a id="sym-833745"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles::__anon6d06d5b20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 99 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles::__anon6d06d5b20302(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 99–107

```
98 Захват лямбды — [this, HandleSubsystem, &MaterialIndex]
100 Если (!MaterialHandles[MaterialIndex] || MaterialHandles[MaterialIndex]->GetMaterial() != InMaterial)
102   Записывает в MaterialHandles[MaterialIndex] значение HandleSubsystem->MakeMaterialHandle<IAvaMaskMaterialHandle>(InMaterial, UE::AvaMask::Internal::HandleTag)
105 Операция — MaterialIndex++
106 Возвращает true
```

<a id="sym-833746"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 114 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

AST · строки 114–148

```
119 Если (UText3DComponent* TextComponent = GetComponent())
121   Объявляет — UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
123   Объявляет — int32 MaterialIndex = 0;
124   Объявляет — bool bUpdate = false;
125   Вызывает MaterialExtension->ForEachMaterial([InSlotIdx, &MaterialIndex, MaterialExtension, InMaterial, &bUpdate](const UE::Text3D::Material::FMaterialParameters& InParams, UMaterialInterface* InCurrentMaterial) { if (MaterialIndex++ == InSlotIdx) { if (InCurrentMaterial != InMaterial) { MaterialExtension->SetMaterial(InParams, InMaterial); bUpdate = true; } return false; // Stop } return true; // continue } )
142   Если (bUpdate)
144     Объявляет — constexpr bool bImmediate = true;
145     Вызывает TextComponent->RequestUpdate(EText3DRendererFlags::Material, bImmediate)
```

<a id="sym-833747"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial::__anon6d06d5b20402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 126 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial::__anon6d06d5b20402(const UE::Text3D::Material::FMaterialParameters& InParams, UMaterialInterface* InCurrentMaterial)
```

Лямбда AST · строки 126–139

```
125 Захват лямбды — [InSlotIdx, &MaterialIndex, MaterialExtension, InMaterial, &bUpdate]
127 Если (MaterialIndex++ == InSlotIdx)
129   Если (InCurrentMaterial != InMaterial)
131     Вызывает MaterialExtension->SetMaterial(InParams, InMaterial)
132     Записывает в bUpdate значение true
135   Возвращает false
138 Возвращает true
```

<a id="sym-833748"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 150 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

AST · строки 150–204

```
154 Если (UText3DComponent* TextComponent = GetComponent())
156   Объявляет — const int32 MaterialCount = GetNumMaterials();
158   Если (!ensure(InMaterials.Num() == MaterialCount))
160     Вызывает UE_LOGF(LogAvaMask, Warning, "Expected %i materials, got %u", MaterialCount, InMaterials.Num())
161     Завершает вызов без значения
164   Если (!ensure(InSetToggle.Num() == MaterialCount))
166     Вызывает UE_LOGF(LogAvaMask, Warning, "Expected %i materials, got %u", MaterialCount, InSetToggle.Num())
167     Завершает вызов без значения
170   Объявляет — UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
172   Объявляет — int32 MaterialIndex = 0;
173   Объявляет — bool bUpdate = false;
174   Вызывает MaterialExtension->ForEachMaterial([&InMaterials, &InSetToggle, &MaterialIndex, MaterialExtension, &bUpdate](const UE::Text3D::Material::FMaterialParameters& InParams, UMaterialInterface* InCurrentMaterial) { if (!InMaterials.IsValidIndex(MaterialIndex)) { UE_LOGF(LogAvaMask, Warning, "Expected index %i materials, got %u", MaterialIndex, InMaterials.Num()); return false; // stop } if (InSetToggle[MaterialIndex]) { UMaterialInterface* Material = InMaterials[MaterialIndex]; if (InCurrentMaterial != Material) { MaterialExtension->SetMaterial(InParams, Material); bUpdate = true; } } MaterialIndex++; return true; // continue } )
198   Если (bUpdate)
200     Объявляет — constexpr bool bImmediate = true;
201     Вызывает TextComponent->RequestUpdate(EText3DRendererFlags::Material, bImmediate)
```

<a id="sym-833749"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials::__anon6d06d5b20502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 175 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials::__anon6d06d5b20502(const UE::Text3D::Material::FMaterialParameters& InParams, UMaterialInterface* InCurrentMaterial)
```

Лямбда AST · строки 175–195

```
174 Захват лямбды — [&InMaterials, &InSetToggle, &MaterialIndex, MaterialExtension, &bUpdate]
176 Если (!InMaterials.IsValidIndex(MaterialIndex))
178   Вызывает UE_LOGF(LogAvaMask, Warning, "Expected index %i materials, got %u", MaterialIndex, InMaterials.Num())
179   Возвращает false
182 Если (InSetToggle[MaterialIndex])
184   Объявляет — UMaterialInterface* Material = InMaterials[MaterialIndex];
186   Если (InCurrentMaterial != Material)
188     Вызывает MaterialExtension->SetMaterial(InParams, Material)
189     Записывает в bUpdate значение true
193 Операция — MaterialIndex++
194 Возвращает true
```

<a id="sym-833750"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 206 · function

```
int32 FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials() const
```

AST · строки 206–222

```
208 Объявляет — int32 MaterialCount = 0;
209 Если (const UText3DComponent* TextComponent = GetComponent())
211   Если (const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension())
213     Вызывает MaterialExtension->ForEachMaterial([&MaterialCount](const UE::Text3D::Material::FMaterialParameters&, UMaterialInterface*) { MaterialCount++; return true; // Continue } )
221 Возвращает MaterialCount
```

<a id="sym-833751"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials::__anon6d06d5b20602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 214 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials::__anon6d06d5b20602(const UE::Text3D::Material::FMaterialParameters&, UMaterialInterface*)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — [&MaterialCount]
215 Операция — MaterialCount++
216 Возвращает true
```

<a id="sym-833752"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 224 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 224–241

```
230 Если (const UText3DComponent* TextComponent = GetComponent())
232   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(TextComponent->GetOwner(), TextComponent);
234   Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
235   Объявляет — int32 Index = 0;
236   Вызывает MaterialExtension->ForEachMaterial([&InFunction, &ComponentReference, &Index](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial) { return InFunction(ComponentReference, Index++, InMaterial); })
```

<a id="sym-833753"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial::__anon6d06d5b20702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 237 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial::__anon6d06d5b20702(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&InFunction, &ComponentReference, &Index]
238 Возвращает InFunction(ComponentReference, Index++, InMaterial)
```

<a id="sym-833754"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 243 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 243–269

```
245 Если (const UText3DComponent* TextComponent = GetComponent())
248   Вызывает GetMaterialHandles()
250   Объявляет — const int32 MaterialCount = GetNumMaterials();
252   Если (MaterialHandles.Num() != MaterialCount)
254     Завершает вызов без значения
257   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(TextComponent->GetOwner(), TextComponent);
259   Объявляет — int32 Index = 0;
260   Объявляет — const TArray<TSharedPtr<IAvaMaskMaterialHandle>> MaterialHandlesCopy(MaterialHandles);
261   Перебор — for (const TSharedPtr<IAvaMaskMaterialHandle>& MaterialHandle : MaterialHandlesCopy)
263     Если (!InFunction(ComponentReference, Index++, MaterialHandle.IsValid(), MaterialHandle))
265       Завершает вызов без значения
```

<a id="sym-833755"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 271 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

AST · строки 271–302

```
277 Если (const UText3DComponent* TextComponent = GetComponent())
279   Объявляет — const int32 MaterialCount = GetNumMaterials();
281   Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
282   Вызывает MappedMaterials.Init(nullptr, MaterialCount)
284   Объявляет — TBitArray<> SetFlags;
285   Вызывает SetFlags.Init(false, MaterialCount)
287   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(TextComponent->GetOwner(), TextComponent);
289   Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
291   Объявляет — int32 MaterialIndex = 0;
292   Вызывает MaterialExtension->ForEachMaterial([&InFunction, &ComponentReference, &MaterialIndex, &MappedMaterials, &SetFlags](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial) { MappedMaterials[MaterialIndex] = InFunction(ComponentReference, MaterialIndex, InMaterial); SetFlags[MaterialIndex] = MappedMaterials[MaterialIndex] != nullptr; MaterialIndex++; return true; // continue })
300   Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833756"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial::__anon6d06d5b20802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 293 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial::__anon6d06d5b20802(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 293–298

```
292 Захват лямбды — [&InFunction, &ComponentReference, &MaterialIndex, &MappedMaterials, &SetFlags]
294 Записывает в MappedMaterials[MaterialIndex] значение InFunction(ComponentReference, MaterialIndex, InMaterial)
295 Записывает в SetFlags[MaterialIndex] значение MappedMaterials[MaterialIndex] != nullptr
296 Операция — MaterialIndex++
297 Возвращает true
```

<a id="sym-833757"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 304 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

AST · строки 304–353

```
306 Если (const UText3DComponent* TextComponent = GetComponent())
309   Вызывает GetMaterialHandles()
311   Объявляет — const int32 MaterialCount = GetNumMaterials();
313   Объявляет — TArray<TObjectPtr<UMaterialInterface>> MappedMaterials;
314   Вызывает MappedMaterials.SetNum(MaterialCount)
316   Объявляет — TBitArray<> SetFlags;
317   Вызывает SetFlags.Init(false, MaterialCount)
319   Объявляет — const FSoftComponentReference ComponentReference = UE::AvaMask::Internal::MakeComponentReference(TextComponent->GetOwner(), TextComponent);
321   Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
323   Объявляет — int32 MaterialIndex = 0;
324   Вызывает MaterialExtension->ForEachMaterial([this, &InFunction, &ComponentReference, &MaterialIndex, &MappedMaterials, &SetFlags](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial) { if (!MaterialHandles.IsValidIndex(MaterialIndex)) { UE_LOGF(LogAvaMask, Warning, "Expected index %i materials, got %u", MaterialIndex, MaterialHandles.Num()); return false; // stop } TSharedPtr<IAvaMaskMaterialHandle>& MaterialHandle = MaterialHandles[MaterialIndex]; const TSharedPtr<IAvaMaskMaterialHandle> MappedMaterialHandle = InFunction(ComponentReference, MaterialIndex, true, MaterialHandle); UMaterialInterface* RemappedMaterial = nullptr; if (MappedMaterialHandle.IsValid()) { RemappedMaterial = MappedMaterialHandle->GetMaterial(); } else if (MaterialHandle.IsValid()) { RemappedMaterial = MaterialHandle->GetMaterial(); } MappedMaterials[MaterialIndex] = RemappedMaterial; SetFlags[MaterialIndex] = RemappedMaterial != nullptr; MaterialIndex++; return true; // continue })
351   Вызывает SetMaterials(MappedMaterials, SetFlags)
```

<a id="sym-833758"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle::__anon6d06d5b20902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 325 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle::__anon6d06d5b20902(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 325–349

```
324 Захват лямбды — [this, &InFunction, &ComponentReference, &MaterialIndex, &MappedMaterials, &SetFlags]
326 Если (!MaterialHandles.IsValidIndex(MaterialIndex))
328   Вызывает UE_LOGF(LogAvaMask, Warning, "Expected index %i materials, got %u", MaterialIndex, MaterialHandles.Num())
329   Возвращает false
332 Объявляет — TSharedPtr<IAvaMaskMaterialHandle>& MaterialHandle = MaterialHandles[MaterialIndex];
333 Объявляет — const TSharedPtr<IAvaMaskMaterialHandle> MappedMaterialHandle = InFunction(ComponentReference, MaterialIndex, true, MaterialHandle);
335 Объявляет — UMaterialInterface* RemappedMaterial = nullptr;
336 Если (MappedMaterialHandle.IsValid())
338   Записывает в RemappedMaterial значение MappedMaterialHandle->GetMaterial()
340 Иначе
340   Если (MaterialHandle.IsValid())
342     Записывает в RemappedMaterial значение MaterialHandle->GetMaterial()
345 Записывает в MappedMaterials[MaterialIndex] значение RemappedMaterial
346 Записывает в SetFlags[MaterialIndex] значение RemappedMaterial != nullptr
347 Операция — MaterialIndex++
348 Возвращает true
```

<a id="sym-833759"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 355 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::IsValid() const
```

AST · строки 355–358

```
357 Возвращает WeakActor.IsValid() && WeakComponent.IsValid()
```

<a id="sym-833760"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 360 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 360–393

```
362 Если (FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
364   Вызывает ForEachMaterialHandle([this, HandleData]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle) { if (InMaterialHandle.IsValid()) { FInstancedStruct& MaterialHandleData = HandleData->GroupMaterialData.FindOrAdd(InSlotIdx, InMaterialHandle->MakeDataStruct()); return InMaterialHandle->SaveOriginalState(MaterialHandleData); } return false; })
379   Если (const UText3DComponent* TextComponent = GetComponent())
381     Если (const UText3DDefaultMaterialExtension* MaterialExtension = TextComponent->GetCastedMaterialExtension<UText3DDefaultMaterialExtension>())
383       Записывает в HandleData->BlendMode значение MaterialExtension->GetBlendMode()
386     Возвращает true
389   Возвращает true
392 Возвращает false
```

<a id="sym-833761"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState::__anon6d06d5b20a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 369 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState::__anon6d06d5b20a02( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle)
```

Лямбда AST · строки 369–377

```
364 Захват лямбды — [this, HandleData]
370 Если (InMaterialHandle.IsValid())
372   Объявляет — FInstancedStruct& MaterialHandleData = HandleData->GroupMaterialData.FindOrAdd(InSlotIdx, InMaterialHandle->MakeDataStruct());
373   Возвращает InMaterialHandle->SaveOriginalState(MaterialHandleData)
376 Возвращает false
```

<a id="sym-833762"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 395 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

AST · строки 395–425

```
397 Если (const FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
399   Если (UText3DComponent* TextComponent = GetComponent())
402     Если (UText3DDefaultMaterialExtension* MaterialExtension = TextComponent->GetCastedMaterialExtension<UText3DDefaultMaterialExtension>())
404       Если (HandleData->BlendMode != MaterialExtension->GetBlendMode())
406         Вызывает MaterialExtension->SetBlendMode(HandleData->BlendMode)
409         Объявляет — constexpr bool bImmediateUpdate = true;
410         Вызывает TextComponent->RequestUpdate(EText3DRendererFlags::Material, bImmediateUpdate)
413         Вызывает MaterialHandles.Reset()
417     Если (Super::ApplyOriginalState(InHandleData))
419       Возвращает true
424 Возвращает false
```

<a id="sym-833763"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 427 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData)
```

AST · строки 427–461

```
430 Если (InHandleData.GetPtr<FHandleData>())
432   Если (UText3DComponent* TextComponent = GetComponent())
434     Если (UText3DDefaultMaterialExtension* MaterialExtension = TextComponent->GetCastedMaterialExtension<UText3DDefaultMaterialExtension>())
436       Объявляет — const EText3DMaterialBlendMode TargetTranslucencyStyle = UE::AvaMask::Private::GetTargetTranslucencyType(MaterialExtension->GetBlendMode(), InModifiedParameters.MaterialParameters.BlendMode);
438       Если (MaterialExtension->GetBlendMode() != TargetTranslucencyStyle)
440         Вызывает MaterialExtension->SetBlendMode(TargetTranslucencyStyle)
443         Объявляет — constexpr bool bImmediateUpdate = true;
444         Вызывает TextComponent->RequestUpdate(EText3DRendererFlags::Material, bImmediateUpdate)
447         Вызывает MaterialHandles.Reset()
452   Если (!Super::ApplyModifiedState(InModifiedParameters, InHandleData))
454     Возвращает false
457   Возвращает true
460 Возвращает false
```

<a id="sym-833764"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 463 · function

```
bool FAvaMaskText3DActorMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 463–474

```
465 Если (InTag == UE::AvaMask::Internal::HandleTag)
467   Если (const AActor* Actor = InInstance.GetTypedObject<AActor>())
469     Возвращает Actor->GetComponentByClass<UText3DComponent>() != nullptr
473 Возвращает false
```

<a id="sym-833765"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 476 · function

```
FStructView FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 476–490

```
481 Если (InParentHandleData)
483   Если (FInstancedStruct* Value = InParentHandleData->GroupMaterialData.Find(InSlotIdx))
485     Возвращает *Value
489 Возвращает nullptr
```

<a id="sym-833766"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 492 · function

```
FStructView FAvaMaskText3DActorMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

AST · строки 492–504

```
498 Если (InParentHandleData)
500   Возвращает InParentHandleData->GroupMaterialData.FindOrAdd(InSlotIdx, InMaterialHandle->MakeDataStruct())
503 Возвращает nullptr
```

<a id="sym-833767"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 506 · function

```
UText3DComponent * FAvaMaskText3DActorMaterialCollectionHandle::GetComponent() const
```

AST · строки 506–522

```
508 Если (UText3DComponent* Component = WeakComponent.Get())
510   Возвращает Component
513 Если (const AActor* Actor = WeakActor.Get())
515   Объявляет — UText3DComponent* Component = Actor->GetComponentByClass<UText3DComponent>();
516   Объявляет — FAvaMaskText3DActorMaterialCollectionHandle* MutableThis = const_cast<FAvaMaskText3DActorMaterialCollectionHandle*>(this);
517   Записывает в MutableThis->WeakComponent значение Component
518   Возвращает Component
521 Возвращает nullptr
```

<a id="sym-833768"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 524 · function

```
void FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate(UText3DComponent * InComponent,EText3DRendererFlags InFlags)
```

AST · строки 524–576

```
526 Если (EnumHasAnyFlags(InFlags, EText3DRendererFlags::Material))
528   Объявляет — auto HasInvalidHandles = [this]() { return MaterialHandles.ContainsByPredicate([](const TSharedPtr<IAvaMaskMaterialHandle>& InHandle) { return !UE::Ava::Internal::IsHandleValid(InHandle); }); };
536   Объявляет — UText3DMaterialExtensionBase* MaterialExtension = InComponent->GetMaterialExtension();
537   Объявляет — auto CheckMaterialsMatch = [this, MaterialExtension]() { if (MaterialHandles.Num() != GetNumMaterials()) { return false; } int32 MaterialIndex = 0; bool bMatch = true; MaterialExtension->ForEachMaterial([this, &bMatch, &MaterialIndex](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial) { UMaterialInterface* Material = MaterialHandles[MaterialIndex]->GetMaterial(); if (Material != InMaterial) { bMatch = false; } MaterialIndex++; return bMatch; }); return bMatch; };
561   Объявляет — const bool bHasInvalidHandles = HasInvalidHandles();
562   Объявляет — const bool bAllMaterialsMatch = !bHasInvalidHandles && CheckMaterialsMatch();
564   Если (!bAllMaterialsMatch)
567     Вызывает MaterialHandles.Empty()
568     Вызывает GetMaterialHandles()
570     Если (!HasInvalidHandles())
572       Вызывает OnSourceMaterialsChanged().ExecuteIfBound(InComponent, MaterialHandles)
```

<a id="sym-833769"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 529 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20b02()
```

Лямбда AST · строки 529–534

```
528 Захват лямбды — [this]
530 Возвращает MaterialHandles.ContainsByPredicate([](const TSharedPtr<IAvaMaskMaterialHandle>& InHandle) { return !UE::Ava::Internal::IsHandleValid(InHandle); })
```

<a id="sym-833770"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20b02::__anon6d06d5b20c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 531 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20b02::__anon6d06d5b20c02(const TSharedPtr<IAvaMaskMaterialHandle>& InHandle)
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — []
532 Возвращает !UE::Ava::Internal::IsHandleValid(InHandle)
```

<a id="sym-833771"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 538 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20d02()
```

Лямбда AST · строки 538–559

```
537 Захват лямбды — [this, MaterialExtension]
539 Если (MaterialHandles.Num() != GetNumMaterials())
541   Возвращает false
544 Объявляет — int32 MaterialIndex = 0;
545 Объявляет — bool bMatch = true;
546 Вызывает MaterialExtension->ForEachMaterial([this, &bMatch, &MaterialIndex](const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial) { UMaterialInterface* Material = MaterialHandles[MaterialIndex]->GetMaterial(); if (Material != InMaterial) { bMatch = false; } MaterialIndex++; return bMatch; })
558 Возвращает bMatch
```

<a id="sym-833772"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20d02::__anon6d06d5b20e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.cpp, строка 547 · function

```
FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate::__anon6d06d5b20d02::__anon6d06d5b20e02(const UE::Text3D::Material::FMaterialParameters& InParameters, UMaterialInterface* InMaterial)
```

Лямбда AST · строки 547–556

```
546 Захват лямбды — [this, &bMatch, &MaterialIndex]
548 Объявляет — UMaterialInterface* Material = MaterialHandles[MaterialIndex]->GetMaterial();
549 Если (Material != InMaterial)
551   Записывает в bMatch значение false
554 Операция — MaterialIndex++
555 Возвращает bMatch
```

<a id="sym-833773"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 43 · prototype

```
FAvaMaskText3DActorMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaskText3DActorMaterialCollectionHandle,TAvaMaskMaterialCollectionHandle<FAvaMaskText3DActorMaterialCollectionHandleData>)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833774"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::FAvaMaskText3DActorMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 45 · prototype

```
FAvaMaskText3DActorMaterialCollectionHandle::FAvaMaskText3DActorMaterialCollectionHandle(AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833739)

<a id="sym-833775"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 49 · prototype

```
TArray<TObjectPtr<UMaterialInterface>> FAvaMaskText3DActorMaterialCollectionHandle::GetMaterials()
```

[Разбор связанной реализации](symbols-0834.md#sym-833741)

Комментарий исходника

```
~Begin IAvaMaskMaterialCollectionProvider
```

<a id="sym-833776"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 51 · prototype

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandles()
```

[Разбор связанной реализации](symbols-0834.md#sym-833743)

<a id="sym-833777"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 53 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833746)

<a id="sym-833778"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 54 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

[Разбор связанной реализации](symbols-0834.md#sym-833748)

<a id="sym-833779"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 56 · prototype

```
int32 FAvaMaskText3DActorMaterialCollectionHandle::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833750)

<a id="sym-833780"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 58 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833752)

<a id="sym-833781"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 64 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833754)

<a id="sym-833782"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 71 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833755)

<a id="sym-833783"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 77 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0834.md#sym-833757)

<a id="sym-833784"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 84 · prototype

```
bool FAvaMaskText3DActorMaterialCollectionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833759)

<a id="sym-833785"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 85 · prototype

```
bool FAvaMaskText3DActorMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833760)

<a id="sym-833786"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 86 · prototype

```
bool FAvaMaskText3DActorMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833762)

<a id="sym-833787"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 87 · prototype

```
bool FAvaMaskText3DActorMaterialCollectionHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833763)

<a id="sym-833788"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 90 · prototype

```
bool FAvaMaskText3DActorMaterialCollectionHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833764)

<a id="sym-833789"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 94 · prototype

```
FStructView FAvaMaskText3DActorMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833765)

Комментарий исходника

```
~Begin TAvaMaskMaterialCollectionHandle
```

<a id="sym-833790"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 99 · prototype

```
::FStructView FAvaMaskText3DActorMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833766)

<a id="sym-833791"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 106 · prototype

```
UText3DComponent * FAvaMaskText3DActorMaterialCollectionHandle::GetComponent() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833767)

<a id="sym-833792"></a>

## FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaskText3DActorMaterialCollectionHandle.h, строка 108 · prototype

```
void FAvaMaskText3DActorMaterialCollectionHandle::OnTextPostUpdate(UText3DComponent * InComponent,EText3DRendererFlags InFlags)
```

[Разбор связанной реализации](symbols-0834.md#sym-833768)

<a id="sym-833793"></a>

## FAvaMaterialInstanceHandle::FAvaMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 12 · function

```
FAvaMaterialInstanceHandle::FAvaMaterialInstanceHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

AST · строки 12–24

```
15 Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(InWeakParentMaterial.Get()))
17   Записывает в WeakMaterialInstance значение MID
18   Записывает в WeakParentMaterial значение MID->GetBaseMaterial()
20 Иначе
22   Записывает в WeakParentMaterial значение InWeakParentMaterial
```

<a id="sym-833794"></a>

## FAvaMaterialInstanceHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 26 · function

```
FString FAvaMaterialInstanceHandle::GetMaterialName()
```

AST · строки 26–34

```
28 Если (const UMaterialInterface* MaterialInstance = GetMaterial())
30   Возвращает MaterialInstance->GetName()
33 Возвращает { }
```

<a id="sym-833795"></a>

## FAvaMaterialInstanceHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 36 · function

```
UMaterialInterface * FAvaMaterialInstanceHandle::GetMaterial()
```

AST · строки 36–44

```
38 Если (UMaterialInterface* MaterialInstance = GetMaterialInstance())
40   Возвращает MaterialInstance
43 Возвращает WeakParentMaterial.Get()
```

<a id="sym-833796"></a>

## FAvaMaterialInstanceHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 46 · function

```
UMaterialInterface * FAvaMaterialInstanceHandle::GetParentMaterial()
```

AST · строки 46–59

```
48 Если (UMaterialInterface* ParentMaterial = WeakParentMaterial.Get())
50   Возвращает ParentMaterial
53 Если (UMaterialInstanceDynamic* MID = WeakMaterialInstance.Get())
55   Возвращает MID->GetBaseMaterial()
58 Возвращает nullptr
```

<a id="sym-833797"></a>

## FAvaMaterialInstanceHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 61 · function

```
void FAvaMaterialInstanceHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

AST · строки 61–67

```
63 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
65   Вызывает MaterialInstance->CopyInterpParameters(InSourceMaterial)
```

<a id="sym-833798"></a>

## FAvaMaterialInstanceHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 69 · function

```
void FAvaMaterialInstanceHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

AST · строки 69–87

```
71 Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(InMaterial))
73   Записывает в WeakParentMaterial значение MID->GetBaseMaterial()
75 Иначе
77   Записывает в WeakParentMaterial значение InMaterial
80 Если (UMaterialInstanceDynamic* MID = WeakMaterialInstance.Get())
82   Если (MID->GetBaseMaterial() != WeakParentMaterial.Get())
84     Вызывает WeakMaterialInstance.Reset()
```

<a id="sym-833799"></a>

## FAvaMaterialInstanceHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 89 · function

```
bool FAvaMaterialInstanceHandle::IsValid() const
```

AST · строки 89–93

```
92 Возвращает WeakParentMaterial.IsValid() || WeakMaterialInstance.IsValid()
```

<a id="sym-833800"></a>

## FAvaMaterialInstanceHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 95 · function

```
bool FAvaMaterialInstanceHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 95–98

```
97 Возвращает !!InInstance.GetTypedObject<UMaterialInterface>()
```

<a id="sym-833801"></a>

## FAvaMaterialInstanceHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 100 · function

```
UMaterialInstanceDynamic * FAvaMaterialInstanceHandle::GetMaterialInstance()
```

AST · строки 100–108

```
102 Если (UMaterialInstanceDynamic* MaterialInstance = WeakMaterialInstance.Get())
104   Возвращает MaterialInstance
107 Возвращает nullptr
```

<a id="sym-833802"></a>

## FAvaMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.cpp, строка 110 · function

```
UMaterialInstanceDynamic * FAvaMaterialInstanceHandle::GetOrCreateMaterialInstance()
```

AST · строки 110–126

```
112 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
114   Возвращает MaterialInstance
117 Если (UMaterialInterface* ParentMaterial = GetParentMaterial())
119   Объявляет — UObject* Outer = GetTransientPackage();
120   Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(ParentMaterial, Outer);
121   Записывает в WeakMaterialInstance значение MaterialInstance
122   Возвращает MaterialInstance
125 Возвращает nullptr
```

<a id="sym-833803"></a>

## FAvaMaterialInstanceHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 21 · prototype

```
FAvaMaterialInstanceHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaMaterialInstanceHandle,IAvaMaterialHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833804"></a>

## FAvaMaterialInstanceHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 23 · prototype

```
bool FAvaMaterialInstanceHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833800)

<a id="sym-833805"></a>

## FAvaMaterialInstanceHandle::FAvaMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 25 · prototype

```
FAvaMaterialInstanceHandle::FAvaMaterialInstanceHandle(const TWeakObjectPtr<UMaterialInterface> & InWeakParentMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833793)

<a id="sym-833806"></a>

## FAvaMaterialInstanceHandle::~FAvaMaterialInstanceHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 26 · prototype

```
FAvaMaterialInstanceHandle::~FAvaMaterialInstanceHandle()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833807"></a>

## FAvaMaterialInstanceHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 29 · prototype

```
FString FAvaMaterialInstanceHandle::GetMaterialName()
```

[Разбор связанной реализации](symbols-0834.md#sym-833794)

Комментарий исходника

```
~Begin IAvaMaterialHandle
```

<a id="sym-833808"></a>

## FAvaMaterialInstanceHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 30 · prototype

```
UMaterialInterface * FAvaMaterialInstanceHandle::GetMaterial()
```

[Разбор связанной реализации](symbols-0834.md#sym-833795)

<a id="sym-833809"></a>

## FAvaMaterialInstanceHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 31 · prototype

```
UMaterialInterface * FAvaMaterialInstanceHandle::GetParentMaterial()
```

[Разбор связанной реализации](symbols-0834.md#sym-833796)

<a id="sym-833810"></a>

## FAvaMaterialInstanceHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 32 · prototype

```
void FAvaMaterialInstanceHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833797)

<a id="sym-833811"></a>

## FAvaMaterialInstanceHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 33 · prototype

```
void FAvaMaterialInstanceHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833798)

<a id="sym-833812"></a>

## FAvaMaterialInstanceHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 37 · prototype

```
bool FAvaMaterialInstanceHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833799)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833813"></a>

## FAvaMaterialInstanceHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 41 · prototype

```
UMaterialInstanceDynamic * FAvaMaterialInstanceHandle::GetMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833801)

<a id="sym-833814"></a>

## FAvaMaterialInstanceHandle::GetOrCreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaMaterialInstanceHandle.h, строка 42 · prototype

```
UMaterialInstanceDynamic * FAvaMaterialInstanceHandle::GetOrCreateMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833802)

<a id="sym-833815"></a>

## UAvaObjectHandleSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 24 · function

```
void UAvaObjectHandleSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 24–30

```
26 Вызывает Super::Initialize(Collection)
28 Записывает в DefaultMaterial значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(DefaultMaterialPath))
29 Вызывает FindObjectHandleFactories()
```

<a id="sym-833816"></a>

## UAvaObjectHandleSubsystem::MakeHandleDirect

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 32 · function

```
TSharedPtr<IAvaObjectHandle> UAvaObjectHandleSubsystem::MakeHandleDirect(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST с фрагментами · строки 32–56

```
34 Перебор — for (const TPair<FIsSupportedFunction, FMakeHandleFunction>& SupportedFactoryPair : ObjectHandleFactories)
36   Если (SupportedFactoryPair.Key(InInstance, InTag))
38     Объявляет — TSharedPtr<IAvaObjectHandle> Handle = SupportedFactoryPair.Value(InInstance);
39     Если (!UE::Ava::Internal::IsHandleValid(Handle))
41       Если (InTag.IsNone())
43         Вызывает UE_LOGF(LogAvaMask, Warning, "Object Handle for '%ls' was created but invalid.", *InInstance.ToString())
45       Иначе
47         Вызывает UE_LOGF(LogAvaMask, Warning, "Object Handle for '%ls' (with tag '%ls') was created but invalid.", *InInstance.ToString(), *InTag.ToString())
50     Возвращает Handle
54 Вызывает UE_LOGF(LogAvaMask, Verbose, "No ObjectHandle found for '%ls'", *InInstance.ToString())
55 Возвращает nullptr
```

<a id="sym-833817"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 59 · function

```
void UAvaObjectHandleSubsystem::FindObjectHandleFactories()
```

AST · строки 59–115

```
63 Вызывает ObjectHandleFactories.Add({ FAvaMaskAvaShapeMaterialCollectionHandle::IsSupported , [](const FAvaMaskMaterialReference& InObject) -> TSharedPtr<IAvaMaskMaterialCollectionHandle> { return MakeShared<FAvaMaskAvaShapeMaterialCollectionHandle>(InObject.GetTypedObject<AActor>()); }})
70 Вызывает ObjectHandleFactories.Add({ FAvaMaskText3DActorMaterialCollectionHandle::IsSupported , [](const FAvaMaskMaterialReference& InObject) -> TSharedPtr<IAvaMaskMaterialCollectionHandle> { return MakeShared<FAvaMaskText3DActorMaterialCollectionHandle>(InObject.GetTypedObject<AActor>()); }})
77 Вызывает ObjectHandleFactories.Add({ FAvaMaskActorMaterialCollectionHandle::IsSupported , [](const FAvaMaskMaterialReference& InObject) -> TSharedPtr<IAvaMaskMaterialCollectionHandle> { return MakeShared<FAvaMaskActorMaterialCollectionHandle>(InObject.GetTypedObject<AActor>()); }})
87 Вызывает ObjectHandleFactories.Add({ FAvaMaskDesignedMaterialHandle::IsSupported , [](const FAvaMaskMaterialReference& InMaterial) -> TSharedPtr<IAvaMaskMaterialHandle> { return MakeShared<FAvaMaskDesignedMaterialHandle>(InMaterial.GetTypedObject<UDynamicMaterialInstance>()); }})
94 Вызывает ObjectHandleFactories.Add({ FAvaMaskParametricMaterialHandle::IsSupported , [](const FAvaMaskMaterialReference& InMaterial) -> TSharedPtr<IAvaMaskMaterialHandle> { return MakeShared<FAvaMaskParametricMaterialHandle>(InMaterial); }})
101 Вызывает ObjectHandleFactories.Add({ FAvaMaskMediaPlateMaterialHandle::IsSupported , [](const FAvaMaskMaterialReference& InMaterial) -> TSharedPtr<IAvaMaskMaterialHandle> { return MakeShared<FAvaMaskMediaPlateMaterialHandle>(InMaterial.GetTypedObject<UMaterialInterface>()); }})
108 Вызывает ObjectHandleFactories.Add({ FAvaMaskMaterialInstanceHandle::IsSupported , [](const FAvaMaskMaterialReference& InMaterial) -> TSharedPtr<IAvaMaskMaterialHandle> { return MakeShared<FAvaMaskMaterialInstanceHandle>(InMaterial.GetTypedObject<UMaterialInterface>()); }})
```

<a id="sym-833818"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 66 · function

```
TSharedPtr<IAvaMaskMaterialCollectionHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0102(const FAvaMaskMaterialReference& InObject)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает MakeShared<FAvaMaskAvaShapeMaterialCollectionHandle>(InObject.GetTypedObject<AActor>())
```

<a id="sym-833819"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 73 · function

```
TSharedPtr<IAvaMaskMaterialCollectionHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0202(const FAvaMaskMaterialReference& InObject)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает MakeShared<FAvaMaskText3DActorMaterialCollectionHandle>(InObject.GetTypedObject<AActor>())
```

<a id="sym-833820"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 80 · function

```
TSharedPtr<IAvaMaskMaterialCollectionHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0302(const FAvaMaskMaterialReference& InObject)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает MakeShared<FAvaMaskActorMaterialCollectionHandle>(InObject.GetTypedObject<AActor>())
```

<a id="sym-833821"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 90 · function

```
TSharedPtr<IAvaMaskMaterialHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0402(const FAvaMaskMaterialReference& InMaterial)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает MakeShared<FAvaMaskDesignedMaterialHandle>(InMaterial.GetTypedObject<UDynamicMaterialInstance>())
```

<a id="sym-833822"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 97 · function

```
TSharedPtr<IAvaMaskMaterialHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0502(const FAvaMaskMaterialReference& InMaterial)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — []
98 Возвращает MakeShared<FAvaMaskParametricMaterialHandle>(InMaterial)
```

<a id="sym-833823"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 104 · function

```
TSharedPtr<IAvaMaskMaterialHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0602(const FAvaMaskMaterialReference& InMaterial)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — []
105 Возвращает MakeShared<FAvaMaskMediaPlateMaterialHandle>(InMaterial.GetTypedObject<UMaterialInterface>())
```

<a id="sym-833824"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.cpp, строка 111 · function

```
TSharedPtr<IAvaMaskMaterialHandle> UAvaObjectHandleSubsystem::FindObjectHandleFactories::__anona80ece5c0702(const FAvaMaskMaterialReference& InMaterial)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает MakeShared<FAvaMaskMaterialInstanceHandle>(InMaterial.GetTypedObject<UMaterialInterface>())
```

<a id="sym-833825"></a>

## UAvaObjectHandleSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 27 · prototype

```
void UAvaObjectHandleSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0834.md#sym-833815)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-833826"></a>

## UAvaObjectHandleSubsystem::MakeHandleDirect

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 30 · prototype

```
TSharedPtr<IAvaObjectHandle> UAvaObjectHandleSubsystem::MakeHandleDirect(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833816)

<a id="sym-833827"></a>

## UAvaObjectHandleSubsystem::MakeCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 37 · function

```
TSharedPtr<HandleType> UAvaObjectHandleSubsystem::MakeCollectionHandle(UObject * InOwner,FName InTag=NAME_None)
```

AST · строки 37–40

```
39 Возвращает MakeHandle<HandleType>(InOwner, InTag)
```

<a id="sym-833828"></a>

## UAvaObjectHandleSubsystem::MakeMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 47 · function

```
TSharedPtr<HandleType> UAvaObjectHandleSubsystem::MakeMaterialHandle(UMaterialInterface * InInstance,FName InTag=NAME_None)
```

AST · строки 47–55

```
49 Если (!InInstance)
51   Записывает в InInstance значение DefaultMaterial.LoadSynchronous()
54 Возвращает MakeHandle<HandleType>(InInstance, InTag)
```

<a id="sym-833829"></a>

## UAvaObjectHandleSubsystem::MakeHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 60 · function

```
TSharedPtr<HandleType> UAvaObjectHandleSubsystem::MakeHandle(ObjectType * InInstance,FName InTag=NAME_None)
```

AST · строки 60–69

```
62 Если (!InInstance)
64   Вызывает UE_LOGF(LogAvaMask, Warning, "Invalid or null instance object provided to MakeHandle")
65   Возвращает nullptr
68 Возвращает StaticCastSharedPtr<HandleType>(MakeHandleDirect(FAvaMaskMaterialReference(InInstance), InTag))
```

<a id="sym-833830"></a>

## UAvaObjectHandleSubsystem::MakeHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 72 · function

```
TSharedPtr<HandleType> UAvaObjectHandleSubsystem::MakeHandle(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

AST · строки 72–75

```
74 Возвращает StaticCastSharedPtr<HandleType>(MakeHandleDirect(InInstance, InTag))
```

<a id="sym-833831"></a>

## UAvaObjectHandleSubsystem::FindObjectHandleFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaObjectHandleSubsystem.h, строка 78 · prototype

```
void UAvaObjectHandleSubsystem::FindObjectHandleFactories()
```

[Разбор связанной реализации](symbols-0834.md#sym-833817)

<a id="sym-833832"></a>

## UE::AvaMask::Private::GetParametricMaterialData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 9 · function

```
FAvaShapeParametricMaterial * UE::AvaMask::Private::GetParametricMaterialData(const FAvaMaskMaterialReference & InParametricMaterial)
```

AST · строки 9–16

```
11 Если (UAvaShapeDynamicMeshBase* ShapeComponent = InParametricMaterial.GetTypedObject<UAvaShapeDynamicMeshBase>())
13   Возвращает ShapeComponent->GetParametricMaterialPtr(InParametricMaterial.Index)
15 Возвращает nullptr
```

<a id="sym-833833"></a>

## UE::AvaMask::Private::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 18 · function

```
UMaterialInterface * UE::AvaMask::Private::GetParametricMaterial(const FAvaMaskMaterialReference & InParametricMaterial)
```

AST · строки 18–25

```
20 Если (const FAvaShapeParametricMaterial* ParametricMaterial = GetParametricMaterialData(InParametricMaterial))
22   Возвращает ParametricMaterial->GetMaterial()
24 Возвращает nullptr
```

<a id="sym-833834"></a>

## FAvaParametricMaterialHandle::FAvaParametricMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 28 · function

```
FAvaParametricMaterialHandle::FAvaParametricMaterialHandle(const FAvaMaskMaterialReference & InMaterialReference)
```

AST · строки 28–32

```
29 Инициализирует — : FAvaMaterialInstanceHandle(UE::AvaMask::Private::GetParametricMaterial(InMaterialReference)) , MaterialReference(InMaterialReference)
31 Пустое тело функции.
```

<a id="sym-833835"></a>

## FAvaParametricMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 34 · function

```
void FAvaParametricMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

AST · строки 34–42

```
36 Вызывает Super::CopyParametersFrom(InSourceMaterial)
38 Если (FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
40   Вызывает ParametricMtl->CopyFromMaterialParameters(InSourceMaterial)
```

<a id="sym-833836"></a>

## FAvaParametricMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 44 · function

```
bool FAvaParametricMaterialHandle::IsValid() const
```

AST · строки 44–47

```
46 Возвращает !!UE::AvaMask::Private::GetParametricMaterialData(MaterialReference)
```

<a id="sym-833837"></a>

## FAvaParametricMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 49 · function

```
bool FAvaParametricMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag)
```

AST · строки 49–52

```
51 Возвращает !!UE::AvaMask::Private::GetParametricMaterialData(InInstance)
```

<a id="sym-833838"></a>

## FAvaParametricMaterialHandle::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 54 · function

```
FAvaShapeParametricMaterial * FAvaParametricMaterialHandle::GetParametricMaterial()
```

Возвращает результат UE::AvaMask::Private::GetParametricMaterialData с аргументами MaterialReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает UE::AvaMask::Private::GetParametricMaterialData(MaterialReference)
```

<a id="sym-833839"></a>

## FAvaParametricMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.cpp, строка 59 · function

```
UMaterialInstanceDynamic * FAvaParametricMaterialHandle::GetMaterialInstance()
```

AST · строки 59–66

```
61 Если (const FAvaShapeParametricMaterial* ParametricMtl = GetParametricMaterial())
63   Возвращает ParametricMtl->GetMaterial()
65 Возвращает FAvaMaterialInstanceHandle::GetMaterialInstance()
```

<a id="sym-833840"></a>

## FAvaParametricMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 16 · prototype

```
FAvaParametricMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(FAvaParametricMaterialHandle,FAvaMaterialInstanceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833841"></a>

## FAvaParametricMaterialHandle::FAvaParametricMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 18 · prototype

```
FAvaParametricMaterialHandle::FAvaParametricMaterialHandle(const FAvaMaskMaterialReference & InParametricMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833834)

<a id="sym-833842"></a>

## FAvaParametricMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 21 · prototype

```
void FAvaParametricMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833835)

Комментарий исходника

```
~Begin IAvaMaterialHandle
```

<a id="sym-833843"></a>

## FAvaParametricMaterialHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 25 · prototype

```
bool FAvaParametricMaterialHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833836)

Комментарий исходника

```
~Begin IAvaObjectHandle
```

<a id="sym-833844"></a>

## FAvaParametricMaterialHandle::IsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 28 · prototype

```
bool FAvaParametricMaterialHandle::IsSupported(const FAvaMaskMaterialReference & InInstance,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0834.md#sym-833837)

<a id="sym-833845"></a>

## FAvaParametricMaterialHandle::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 31 · prototype

```
FAvaShapeParametricMaterial * FAvaParametricMaterialHandle::GetParametricMaterial()
```

[Разбор связанной реализации](symbols-0834.md#sym-833838)

<a id="sym-833846"></a>

## FAvaParametricMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/AvaParametricMaterialHandle.h, строка 32 · prototype

```
UMaterialInstanceDynamic * FAvaParametricMaterialHandle::GetMaterialInstance()
```

[Разбор связанной реализации](symbols-0834.md#sym-833839)

<a id="sym-833847"></a>

## IAvaMaskMaterialCollectionHandle::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 27 · prototype

```
IAvaMaskMaterialCollectionHandle::UE_AVA_INHERITS(IAvaMaskMaterialCollectionHandle,IAvaObjectHandle)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-833848"></a>

## IAvaMaskMaterialCollectionHandle::~IAvaMaskMaterialCollectionHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 33 · prototype

```
IAvaMaskMaterialCollectionHandle::~IAvaMaskMaterialCollectionHandle()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833849"></a>

## IAvaMaskMaterialCollectionHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 35 · prototype

```
FInstancedStruct IAvaMaskMaterialCollectionHandle::MakeDataStruct()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833850"></a>

## IAvaMaskMaterialCollectionHandle::GetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 37 · prototype

```
TArray<TObjectPtr<UMaterialInterface>> IAvaMaskMaterialCollectionHandle::GetMaterials()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833851"></a>

## IAvaMaskMaterialCollectionHandle::GetMaterialHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 38 · prototype

```
TArray<TSharedPtr<IAvaMaskMaterialHandle>> IAvaMaskMaterialCollectionHandle::GetMaterialHandles()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833852"></a>

## IAvaMaskMaterialCollectionHandle::GetNumMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 39 · prototype

```
int32 IAvaMaskMaterialCollectionHandle::GetNumMaterials() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833853"></a>

## IAvaMaskMaterialCollectionHandle::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 41 · prototype

```
void IAvaMaskMaterialCollectionHandle::SetMaterial(const FSoftComponentReference & InComponent,const int32 InSlotIdx,UMaterialInterface * InMaterial)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833854"></a>

## IAvaMaskMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 42 · prototype

```
void IAvaMaskMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833855"></a>

## IAvaMaskMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 43 · prototype

```
void IAvaMaskMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833856"></a>

## IAvaMaskMaterialCollectionHandle::ForEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 45 · prototype

```
void IAvaMaskMaterialCollectionHandle::ForEachMaterial(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833857"></a>

## IAvaMaskMaterialCollectionHandle::ForEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 51 · prototype

```
void IAvaMaskMaterialCollectionHandle::ForEachMaterialHandle(TFunctionRef<bool (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833858"></a>

## IAvaMaskMaterialCollectionHandle::MapEachMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 58 · prototype

```
void IAvaMaskMaterialCollectionHandle::MapEachMaterial(TFunctionRef<UMaterialInterface * (const FSoftComponentReference & InComponent,const int32 InIdx,UMaterialInterface * InMaterial)> InFunction)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833859"></a>

## IAvaMaskMaterialCollectionHandle::MapEachMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 64 · prototype

```
void IAvaMaskMaterialCollectionHandle::MapEachMaterialHandle(TFunctionRef<TSharedPtr<IAvaMaskMaterialHandle> (const FSoftComponentReference & InComponent,const int32 InIdx,const bool bInIsSlotOccupied,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle)> InFunction)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833860"></a>

## IAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 72 · prototype

```
bool IAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial(const UMaterialInterface * InMaterial,FSoftComponentReference & OutComponent,int32 & OutSlotIdx)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833861"></a>

## IAvaMaskMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 77 · prototype

```
bool IAvaMaskMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833862"></a>

## IAvaMaskMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 78 · prototype

```
bool IAvaMaskMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833863"></a>

## IAvaMaskMaterialCollectionHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 79 · prototype

```
bool IAvaMaskMaterialCollectionHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833864"></a>

## IAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 84 · prototype

```
FOnSourceMaterialPreAssignment & IAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833865"></a>

## IAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 86 · prototype

```
FOnSourceMaterialsChanged & IAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833866"></a>

## IAvaMaskMaterialCollectionHandle::ValidateMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 88 · prototype

```
bool IAvaMaskMaterialCollectionHandle::ValidateMaterials(FText & OutFailReason)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833867"></a>

## TAvaMaskMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 98 · prototype

```
TAvaMaskMaterialCollectionHandle::UE_AVA_INHERITS_WITH_SUPER(TAvaMaskMaterialCollectionHandle,IAvaMaskMaterialCollectionHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833868"></a>

## TAvaMaskMaterialCollectionHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 103 · prototype

```
FInstancedStruct TAvaMaskMaterialCollectionHandle::MakeDataStruct()
```

[Разбор связанной реализации](symbols-0834.md#sym-833880)

<a id="sym-833869"></a>

## TAvaMaskMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 105 · prototype

```
void TAvaMaskMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials)
```

[Разбор связанной реализации](symbols-0834.md#sym-833881)

<a id="sym-833870"></a>

## TAvaMaskMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 106 · prototype

```
void TAvaMaskMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const TBitArray<> & InSetToggle)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833871"></a>

## TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 109 · prototype

```
bool TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial(const UMaterialInterface * InMaterial,FSoftComponentReference & OutComponent,int32 & OutSlotIdx)
```

[Разбор связанной реализации](symbols-0834.md#sym-833882)

Комментарий исходника

```
Return if found.
```

<a id="sym-833872"></a>

## TAvaMaskMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 114 · prototype

```
bool TAvaMaskMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833884)

<a id="sym-833873"></a>

## TAvaMaskMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 115 · prototype

```
bool TAvaMaskMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833886)

<a id="sym-833874"></a>

## TAvaMaskMaterialCollectionHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 116 · prototype

```
bool TAvaMaskMaterialCollectionHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833889)

<a id="sym-833875"></a>

## TAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 121 · prototype

```
IAvaMaskMaterialCollectionHandle::FOnSourceMaterialPreAssignment & TAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment()
```

[Разбор связанной реализации](symbols-0834.md#sym-833892)

Комментарий исходника

```
Provides the opportunity to modify or replace a material on assignment.
```

<a id="sym-833876"></a>

## TAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 123 · prototype

```
FOnSourceMaterialsChanged & TAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833893)

<a id="sym-833877"></a>

## TAvaMaskMaterialCollectionHandle::ValidateMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 125 · prototype

```
bool TAvaMaskMaterialCollectionHandle::ValidateMaterials(FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0834.md#sym-833894)

<a id="sym-833878"></a>

## TAvaMaskMaterialCollectionHandle::GetMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 128 · prototype

```
FStructView TAvaMaskMaterialCollectionHandle::GetMaterialHandleData(FHandleData * InParentHandleData,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833879"></a>

## TAvaMaskMaterialCollectionHandle::GetOrAddMaterialHandleData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 133 · prototype

```
FStructView TAvaMaskMaterialCollectionHandle::GetOrAddMaterialHandleData(FHandleData * InParentHandleData,const TSharedPtr<IAvaMaskMaterialHandle> & InMaterialHandle,const FSoftComponentReference & InComponent,const int32 InSlotIdx)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833880"></a>

## TAvaMaskMaterialCollectionHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 146 · function

```
FInstancedStruct TAvaMaskMaterialCollectionHandle::MakeDataStruct()
```

AST · строки 146–150

```
148 Объявляет — FInstancedStruct Data = FInstancedStruct::Make<FHandleData>();
149 Возвращает Data
```

<a id="sym-833881"></a>

## TAvaMaskMaterialCollectionHandle::SetMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 153 · function

```
void TAvaMaskMaterialCollectionHandle::SetMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials)
```

AST · строки 153–158

```
156 Объявляет — const TBitArray<> SetToggles(true, InMaterials.Num());
157 Вызывает SetMaterials(InMaterials, SetToggles)
```

<a id="sym-833882"></a>

## TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 161 · function

```
bool TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial(const UMaterialInterface * InMaterial,FSoftComponentReference & OutComponent,int32 & OutSlotIdx)
```

AST · строки 161–186

```
166 Если (!InMaterial)
168   Возвращает false
171 Вызывает ForEachMaterial([this, InMaterial, &OutComponent, &OutSlotIdx]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const UMaterialInterface* InMtl) { if (InMaterial == InMtl) { OutComponent = InComponent; OutSlotIdx = InSlotIdx; return false; } return true; })
185 Возвращает false
```

<a id="sym-833883"></a>

## TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial::__anon1ed8f34b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 175 · function

```
TAvaMaskMaterialCollectionHandle::GetComponentAndSlotForMaterial::__anon1ed8f34b0102( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const UMaterialInterface* InMtl)
```

Лямбда AST · строки 175–183

```
171 Захват лямбды — [this, InMaterial, &OutComponent, &OutSlotIdx]
176 Если (InMaterial == InMtl)
178   Записывает в OutComponent значение InComponent
179   Записывает в OutSlotIdx значение InSlotIdx
180   Возвращает false
182 Возвращает true
```

<a id="sym-833884"></a>

## TAvaMaskMaterialCollectionHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 189 · function

```
bool TAvaMaskMaterialCollectionHandle::SaveOriginalState(const FStructView & InHandleData)
```

AST · строки 189–217

```
191 Если (FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
193   Вызывает ForEachMaterialHandle([this, HandleData]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle) { if (!bInIsSlotOccupied) { return true; } if (const FStructView MaterialHandleDataView = GetOrAddMaterialHandleData(HandleData, InMaterialHandle, InComponent, InSlotIdx); MaterialHandleDataView.IsValid()) { return InMaterialHandle->SaveOriginalState(MaterialHandleDataView); } return false; })
213   Возвращает true
216 Возвращает false
```

<a id="sym-833885"></a>

## TAvaMaskMaterialCollectionHandle::SaveOriginalState::__anon1ed8f34b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 198 · function

```
TAvaMaskMaterialCollectionHandle::SaveOriginalState::__anon1ed8f34b0202( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle)
```

Лямбда AST · строки 198–211

```
193 Захват лямбды — [this, HandleData]
199 Если (!bInIsSlotOccupied)
201   Возвращает true
204 Если (const FStructView MaterialHandleDataView = GetOrAddMaterialHandleData(HandleData, InMaterialHandle, InComponent, InSlotIdx); MaterialHandleDataView.IsValid())
207   Возвращает InMaterialHandle->SaveOriginalState(MaterialHandleDataView)
210 Возвращает false
```

<a id="sym-833886"></a>

## TAvaMaskMaterialCollectionHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 220 · function

```
bool TAvaMaskMaterialCollectionHandle::ApplyOriginalState(const FStructView & InHandleData)
```

AST · строки 220–262

```
222 Если (FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
224   Вызывает ForEachMaterialHandle([this, HandleData]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle) { if (!bInIsSlotOccupied) { return true; } const FStructView MaterialHandleDataView = GetMaterialHandleData(HandleData, InComponent, InSlotIdx); if (MaterialHandleDataView.IsValid()) { return InMaterialHandle->ApplyOriginalState( MaterialHandleDataView , [InComponent, InSlotIdx, this](UMaterialInterface* InMaterial) { // If default mask material is used, restore back to "none" since this material is used for empty slots if (UE::Ava::Internal::IsDefaultMaterial(InMaterial)) { InMaterial = nullptr; } SetMaterial(InComponent, InSlotIdx, InMaterial); }); } UE_LOGF(LogAvaMask, Verbose, "MaterialData not found for slot %u", InSlotIdx); return false; })
258   Возвращает true
261 Возвращает false
```

<a id="sym-833887"></a>

## TAvaMaskMaterialCollectionHandle::ApplyOriginalState::__anon1ed8f34b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 229 · function

```
TAvaMaskMaterialCollectionHandle::ApplyOriginalState::__anon1ed8f34b0302( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle)
```

Лямбда AST · строки 229–256

```
224 Захват лямбды — [this, HandleData]
230 Если (!bInIsSlotOccupied)
232   Возвращает true
235 Объявляет — const FStructView MaterialHandleDataView = GetMaterialHandleData(HandleData, InComponent, InSlotIdx);
237 Если (MaterialHandleDataView.IsValid())
239   Возвращает InMaterialHandle->ApplyOriginalState( MaterialHandleDataView , [InComponent, InSlotIdx, this](UMaterialInterface* InMaterial) { // If default mask material is used, restore back to "none" since this material is used for empty slots if (UE::Ava::Internal::IsDefaultMaterial(InMaterial)) { InMaterial = nullptr; } SetMaterial(InComponent, InSlotIdx, InMaterial); })
253 Вызывает UE_LOGF(LogAvaMask, Verbose, "MaterialData not found for slot %u", InSlotIdx)
255 Возвращает false
```

<a id="sym-833888"></a>

## TAvaMaskMaterialCollectionHandle::ApplyOriginalState::__anon1ed8f34b0302::__anon1ed8f34b0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 242 · function

```
TAvaMaskMaterialCollectionHandle::ApplyOriginalState::__anon1ed8f34b0302::__anon1ed8f34b0402(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 242–250

```
241 Захват лямбды — [InComponent, InSlotIdx, this]
244 Если (UE::Ava::Internal::IsDefaultMaterial(InMaterial))
246   Записывает в InMaterial значение nullptr
249 Вызывает SetMaterial(InComponent, InSlotIdx, InMaterial)
```

<a id="sym-833889"></a>

## TAvaMaskMaterialCollectionHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 265 · function

```
bool TAvaMaskMaterialCollectionHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData)
```

AST · строки 265–306

```
269 Если (FHandleData* HandleData = InHandleData.GetPtr<FHandleData>())
271   Записывает в LastAppliedParameters значение InModifiedParameters
273   Вызывает ForEachMaterialHandle([this, InModifiedParameters, HandleData]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle) { if (!bInIsSlotOccupied) { return true; } const FStructView MaterialHandleDataView = GetMaterialHandleData(HandleData, InComponent, InSlotIdx); if (MaterialHandleDataView.IsValid()) { return InMaterialHandle->ApplyModifiedState( InModifiedParameters , MaterialHandleDataView , [InComponent, InSlotIdx, this](UMaterialInterface* InMaterial) { SetMaterial(InComponent, InSlotIdx, InMaterial); }); } UE_LOGF(LogAvaMask, Verbose, "MaterialData not found for slot %u", InSlotIdx); return false; })
302   Возвращает true
305 Возвращает false
```

<a id="sym-833890"></a>

## TAvaMaskMaterialCollectionHandle::ApplyModifiedState::__anon1ed8f34b0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 278 · function

```
TAvaMaskMaterialCollectionHandle::ApplyModifiedState::__anon1ed8f34b0502( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle)
```

Лямбда AST · строки 278–300

```
273 Захват лямбды — [this, InModifiedParameters, HandleData]
279 Если (!bInIsSlotOccupied)
281   Возвращает true
284 Объявляет — const FStructView MaterialHandleDataView = GetMaterialHandleData(HandleData, InComponent, InSlotIdx);
286 Если (MaterialHandleDataView.IsValid())
288   Возвращает InMaterialHandle->ApplyModifiedState( InModifiedParameters , MaterialHandleDataView , [InComponent, InSlotIdx, this](UMaterialInterface* InMaterial) { SetMaterial(InComponent, InSlotIdx, InMaterial); })
297 Вызывает UE_LOGF(LogAvaMask, Verbose, "MaterialData not found for slot %u", InSlotIdx)
299 Возвращает false
```

<a id="sym-833891"></a>

## TAvaMaskMaterialCollectionHandle::ApplyModifiedState::__anon1ed8f34b0502::__anon1ed8f34b0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 292 · function

```
TAvaMaskMaterialCollectionHandle::ApplyModifiedState::__anon1ed8f34b0502::__anon1ed8f34b0602(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [InComponent, InSlotIdx, this]
293 Вызывает SetMaterial(InComponent, InSlotIdx, InMaterial)
```

<a id="sym-833892"></a>

## TAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 309 · function

```
IAvaMaskMaterialCollectionHandle::FOnSourceMaterialPreAssignment & TAvaMaskMaterialCollectionHandle::OnSourceMaterialPreAssignment()
```

Границы Ctags · строки 309–312

```
311 Возвращает OnSourceMaterialPreAssignmentDelegate
```

<a id="sym-833893"></a>

## TAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 315 · function

```
IAvaMaskMaterialCollectionHandle::FOnSourceMaterialsChanged & TAvaMaskMaterialCollectionHandle::OnSourceMaterialsChanged()
```

Границы Ctags · строки 315–318

```
317 Возвращает OnSourceMaterialsChangedDelegate
```

<a id="sym-833894"></a>

## TAvaMaskMaterialCollectionHandle::ValidateMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 321 · function

```
bool TAvaMaskMaterialCollectionHandle::ValidateMaterials(FText & OutFailReason)
```

AST · строки 321–364

```
323 Объявляет — bool bAllMaterialsValid = true;
325 Объявляет — TMap<FString, TArray<FString>> FailedMaterialNames;
326 Вызывает FailedMaterialNames.Reserve(GetNumMaterials())
328 Вызывает ForEachMaterialHandle([this, &bAllMaterialsValid, &FailedMaterialNames]( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle) { if (!bInIsSlotOccupied) { return true; } TArray<FString> MissingParameterNames; if (!InMaterialHandle->HasRequiredParameters(MissingParameterNames)) { FailedMaterialNames.Emplace(InMaterialHandle->GetMaterialName(), MoveTemp(MissingParameterNames)); bAllMaterialsValid = false; return false; } return true; })
350 Если (!bAllMaterialsValid)
352   Объявляет — FString FailedMaterialNameStr;
353   Перебор — for (const TPair<FString, TArray<FString>>& FailedMaterial : FailedMaterialNames)
355     Обновляет FailedMaterialNameStr операцией += с FailedMaterial.Key
356     Обновляет FailedMaterialNameStr операцией += с TEXT("\n\t")
357     Обновляет FailedMaterialNameStr операцией += с FString::Join(FailedMaterial.Value, TEXT("\n\t"))
360   Записывает в OutFailReason значение FText::Format(NSLOCTEXT("AvaMaskMaterialCollectionHandle", "MaterialsInvalid", "The listed materials are missing the required parameters. Ensure they have the appropriate MaterialFunction.\n{0}"), FText::FromString(FailedMaterialNameStr))
363 Возвращает bAllMaterialsValid
```

<a id="sym-833895"></a>

## TAvaMaskMaterialCollectionHandle::ValidateMaterials::__anon1ed8f34b0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialCollectionHandle.h, строка 333 · function

```
TAvaMaskMaterialCollectionHandle::ValidateMaterials::__anon1ed8f34b0702( const FSoftComponentReference& InComponent , const int32 InSlotIdx , const bool bInIsSlotOccupied , const TSharedPtr<IAvaMaskMaterialHandle>& InMaterialHandle)
```

Лямбда AST · строки 333–348

```
328 Захват лямбды — [this, &bAllMaterialsValid, &FailedMaterialNames]
334 Если (!bInIsSlotOccupied)
336   Возвращает true
339 Объявляет — TArray<FString> MissingParameterNames;
340 Если (!InMaterialHandle->HasRequiredParameters(MissingParameterNames))
342   Вызывает FailedMaterialNames.Emplace(InMaterialHandle->GetMaterialName(), MoveTemp(MissingParameterNames))
343   Записывает в bAllMaterialsValid значение false
344   Возвращает false
347 Возвращает true
```

<a id="sym-833896"></a>

## UE::AvaMask::Internal::GetMaterialInstanceSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.cpp, строка 8 · function

```
UAvaMaskMaterialInstanceSubsystem * UE::AvaMask::Internal::GetMaterialInstanceSubsystem()
```

Границы Ctags · строки 8–11

```
10 Возвращает GEngine->GetEngineSubsystem<UAvaMaskMaterialInstanceSubsystem>()
```

<a id="sym-833897"></a>

## IAvaMaskMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.cpp, строка 13 · function

```
bool IAvaMaskMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–18

```
17 Возвращает false
```

<a id="sym-833898"></a>

## IAvaMaskMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.cpp, строка 20 · function

```
bool IAvaMaskMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–24

```
23 Возвращает false
```

<a id="sym-833899"></a>

## UE::AvaMask::Internal::GetMaterialInstanceSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 20 · prototype

```
UAvaMaskMaterialInstanceSubsystem * UE::AvaMask::Internal::GetMaterialInstanceSubsystem()
```

[Разбор связанной реализации](symbols-0834.md#sym-833896)

<a id="sym-833900"></a>

## IAvaMaskMaterialHandle::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 28 · prototype

```
IAvaMaskMaterialHandle::UE_AVA_INHERITS(IAvaMaskMaterialHandle,IAvaMaterialHandle)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-833901"></a>

## IAvaMaskMaterialHandle::~IAvaMaskMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 30 · prototype

```
IAvaMaskMaterialHandle::~IAvaMaskMaterialHandle()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833902"></a>

## IAvaMaskMaterialHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 32 · prototype

```
FInstancedStruct IAvaMaskMaterialHandle::MakeDataStruct()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833903"></a>

## IAvaMaskMaterialHandle::GetDataStructType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 33 · prototype

```
const UScriptStruct * IAvaMaskMaterialHandle::GetDataStructType()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833904"></a>

## IAvaMaskMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 35 · prototype

```
bool IAvaMaskMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833905"></a>

## IAvaMaskMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 36 · prototype

```
bool IAvaMaskMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted=false,const FVector2f & InPadding=FVector2f::Zero (),bool bInApplyFeathering=false,float InOuterFeathering=0.0f,float InInnerFeathering=0.0f)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833906"></a>

## IAvaMaskMaterialHandle::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 38 · prototype

```
const EBlendMode IAvaMaskMaterialHandle::GetBlendMode()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833907"></a>

## IAvaMaskMaterialHandle::SetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 39 · prototype

```
void IAvaMaskMaterialHandle::SetBlendMode(const EBlendMode InBlendMode)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833908"></a>

## IAvaMaskMaterialHandle::SetChildMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 42 · prototype

```
void IAvaMaskMaterialHandle::SetChildMaterial(UMaterialInstanceDynamic * InChildMaterial)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833909"></a>

## IAvaMaskMaterialHandle::SaveOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 44 · prototype

```
bool IAvaMaskMaterialHandle::SaveOriginalState(const FStructView & InHandleData)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833910"></a>

## IAvaMaskMaterialHandle::ApplyOriginalState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 46 · prototype

```
bool IAvaMaskMaterialHandle::ApplyOriginalState(const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833898)

<a id="sym-833911"></a>

## IAvaMaskMaterialHandle::ApplyModifiedState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 50 · prototype

```
bool IAvaMaskMaterialHandle::ApplyModifiedState(const FAvaMask2DSubjectParameters & InModifiedParameters,const FStructView & InHandleData,TUniqueFunction<void (UMaterialInterface *)> && InMaterialSetter)
```

[Разбор связанной реализации](symbols-0834.md#sym-833897)

<a id="sym-833912"></a>

## IAvaMaskMaterialHandle::HasRequiredParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 55 · prototype

```
bool IAvaMaskMaterialHandle::HasRequiredParameters(TArray<FString> & OutMissingParameterNames)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833913"></a>

## TAvaMaskMaterialHandle::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 65 · prototype

```
TAvaMaskMaterialHandle::UE_AVA_INHERITS_WITH_SUPER(TAvaMaskMaterialHandle,IAvaMaskMaterialHandle)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-833914"></a>

## TAvaMaskMaterialHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 70 · prototype

```
FInstancedStruct TAvaMaskMaterialHandle::MakeDataStruct()
```

[Разбор связанной реализации](symbols-0834.md#sym-833920)

<a id="sym-833915"></a>

## TAvaMaskMaterialHandle::GetDataStructType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 71 · prototype

```
const UScriptStruct * TAvaMaskMaterialHandle::GetDataStructType()
```

[Разбор связанной реализации](symbols-0834.md#sym-833921)

<a id="sym-833916"></a>

## TAvaMaskMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 73 · prototype

```
bool TAvaMaskMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0834.md#sym-833922)

<a id="sym-833917"></a>

## TAvaMaskMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 74 · prototype

```
bool TAvaMaskMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted=false,const FVector2f & InPadding=FVector2f::Zero (),bool bInApplyFeathering=false,float InOuterFeathering=0.0f,float InInnerFeathering=0.0f)
```

[Разбор связанной реализации](symbols-0834.md#sym-833923)

<a id="sym-833918"></a>

## TAvaMaskMaterialHandle::HasRequiredParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 76 · prototype

```
bool TAvaMaskMaterialHandle::HasRequiredParameters(TArray<FString> & OutMissingParameterNames)
```

[Разбор связанной реализации](symbols-0834.md#sym-833924)

<a id="sym-833919"></a>

## TAvaMaskMaterialHandle::GetMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 79 · prototype

```
UMaterialInstanceDynamic * TAvaMaskMaterialHandle::GetMaterialInstance()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833920"></a>

## TAvaMaskMaterialHandle::MakeDataStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 83 · function

```
FInstancedStruct TAvaMaskMaterialHandle::MakeDataStruct()
```

AST · строки 83–87

```
85 Объявляет — FInstancedStruct MaterialData = FInstancedStruct::Make<FHandleData>();
86 Возвращает MaterialData
```

<a id="sym-833921"></a>

## TAvaMaskMaterialHandle::GetDataStructType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 90 · function

```
const UScriptStruct * TAvaMaskMaterialHandle::GetDataStructType()
```

Возвращает результат FHandleData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FHandleData::StaticStruct()
```

<a id="sym-833922"></a>

## TAvaMaskMaterialHandle::GetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 96 · function

```
bool TAvaMaskMaterialHandle::GetMaskParameters(FAvaMask2DMaterialParameters & OutParameters)
```

AST · строки 96–105

```
98 Если (const UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
100   Вызывает OutParameters.StoreFromMaterial(MaterialInstance)
101   Возвращает true
104 Возвращает false
```

<a id="sym-833923"></a>

## TAvaMaskMaterialHandle::SetMaskParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 108 · function

```
bool TAvaMaskMaterialHandle::SetMaskParameters(UTexture * InTexture,float InBaseOpacity,bool bInInverted,const FVector2f & InPadding,bool bInApplyFeathering,float InOuterFeathering,float InInnerFeathering)
```

AST · строки 108–132

```
116 Если (UMaterialInstanceDynamic* MaterialInstance = GetMaterialInstance())
118   Вызывает UE_LOGF(LogAvaMask, Verbose, "SetParameters: Material:%ls", *MaterialInstance->GetName())
123   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::InvertParameterInfo, bInInverted ? 1.0f : 0.0f)
124   Вызывает MaterialInstance->SetScalarParameterValueByInfo(UE::AvaMask::Internal::BaseOpacityParameterInfo, FMath::Clamp(InBaseOpacity, 0.0f, 1.0f))
125   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::PaddingParameterInfo, FLinearColor(FMath::Max(0, InPadding.X), FMath::Max(0, InPadding.Y), 0, 0))
126   Вызывает MaterialInstance->SetVectorParameterValueByInfo(UE::AvaMask::Internal::FeatherParameterInfo, FLinearColor(bInApplyFeathering ? 1.0f : 0.0f, FMath::Max(0, InOuterFeathering), FMath::Max(0, InInnerFeathering), FMath::Max(0, FMath::Max(InOuterFeathering, InInnerFeathering))))
128   Возвращает true
131 Возвращает false
```

<a id="sym-833924"></a>

## TAvaMaskMaterialHandle::HasRequiredParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaskMaterialHandle.h, строка 135 · function

```
bool TAvaMaskMaterialHandle::HasRequiredParameters(TArray<FString> & OutMissingParameterNames)
```

AST · строки 135–151

```
137 Если (const UMaterialInterface* Material = GetMaterial())
139   Возвращает UE::Ava::MaterialHasParameters( *Material , { { UE::AvaMask::Internal::BaseOpacityParameterInfo.Name, EMaterialParameterType::Scalar }, { UE::AvaMask::Internal::InvertParameterInfo.Name, EMaterialParameterType::Scalar } } , OutMissingParameterNames)
148 Вызывает UE_LOGF(LogAvaMask, Warning, "HasRequiredParameters: Material was invalid.")
150 Возвращает false
```

<a id="sym-833925"></a>

## IAvaMaterialHandle::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 15 · prototype

```
IAvaMaterialHandle::UE_AVA_INHERITS(IAvaMaterialHandle,IAvaObjectHandle)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-833926"></a>

## IAvaMaterialHandle::~IAvaMaterialHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 17 · prototype

```
IAvaMaterialHandle::~IAvaMaterialHandle()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833927"></a>

## IAvaMaterialHandle::GetMaterialName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 19 · prototype

```
FString IAvaMaterialHandle::GetMaterialName()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833928"></a>

## IAvaMaterialHandle::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 20 · prototype

```
UMaterialInterface * IAvaMaterialHandle::GetMaterial()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833929"></a>

## IAvaMaterialHandle::GetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 21 · prototype

```
UMaterialInterface * IAvaMaterialHandle::GetParentMaterial()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833930"></a>

## IAvaMaterialHandle::SetParentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 22 · prototype

```
void IAvaMaterialHandle::SetParentMaterial(UMaterialInterface * InMaterial)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833931"></a>

## IAvaMaterialHandle::CopyParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaMaterialHandle.h, строка 24 · prototype

```
void IAvaMaterialHandle::CopyParametersFrom(UMaterialInstance * InSourceMaterial)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833932"></a>

## IAvaObjectHandle::~IAvaObjectHandle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaObjectHandle.h, строка 24 · prototype

```
IAvaObjectHandle::~IAvaObjectHandle()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-833933"></a>

## IAvaObjectHandle::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Handling/IAvaObjectHandle.h, строка 26 · prototype

```
bool IAvaObjectHandle::IsValid() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-833934"></a>

## UAvaMask2DBaseModifier::SetUseParentChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 62 · function

```
void UAvaMask2DBaseModifier::SetUseParentChannel(const bool bInUseParentChannel)
```

AST · строки 62–69

```
64 Если (bUseParentChannel != bInUseParentChannel)
66   Записывает в bUseParentChannel значение bInUseParentChannel
67   Вызывает OnUseParentChannelChanged()
```

<a id="sym-833935"></a>

## UAvaMask2DBaseModifier::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 71 · function

```
const FName UAvaMask2DBaseModifier::GetChannel() const
```

Выбирает возвращаемое выражение по условию bUseParentChannel. При истинном условии вычисляется ParentChannel, при ложном — Channel.

AST · строки 71–74

```
73 Возвращает bUseParentChannel ? ParentChannel : Channel
```

<a id="sym-833936"></a>

## UAvaMask2DBaseModifier::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 76 · function

```
void UAvaMask2DBaseModifier::SetChannel(FName InChannel)
```

AST · строки 76–94

```
78 Если (bUseParentChannel)
80   Если (ParentChannel != InChannel)
82     Записывает в ParentChannel значение InChannel
83     Вызывает OnChannelChanged()
86 Иначе
88   Если (Channel != InChannel)
90     Записывает в Channel значение InChannel
91     Вызывает OnChannelChanged()
```

<a id="sym-833937"></a>

## UAvaMask2DBaseModifier::SetIsInverted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 96 · function

```
void UAvaMask2DBaseModifier::SetIsInverted(const bool bInInvert)
```

AST · строки 96–103

```
98 Если (bInverted != bInInvert)
100   Записывает в bInverted значение bInInvert
101   Вызывает OnInvertedChanged()
```

<a id="sym-833938"></a>

## UAvaMask2DBaseModifier::UseBlur

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 105 · function

```
void UAvaMask2DBaseModifier::UseBlur(bool bInUseBlur)
```

AST · строки 105–112

```
107 Если (bUseBlur != bInUseBlur)
109   Записывает в bUseBlur значение bInUseBlur
110   Вызывает OnBlurChanged()
```

<a id="sym-833939"></a>

## UAvaMask2DBaseModifier::SetBlurStrength

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 114 · function

```
void UAvaMask2DBaseModifier::SetBlurStrength(float InBlurStrength)
```

AST · строки 114–122

```
116 Записывает в InBlurStrength значение FMath::Max(0.0f, InBlurStrength)
117 Если (!FMath::IsNearlyEqual(BlurStrength, InBlurStrength))
119   Записывает в BlurStrength значение InBlurStrength
120   Вызывает OnBlurChanged()
```

<a id="sym-833940"></a>

## UAvaMask2DBaseModifier::UseFeathering

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 124 · function

```
void UAvaMask2DBaseModifier::UseFeathering(bool bInUseFeathering)
```

AST · строки 124–131

```
126 Если (bUseFeathering != bInUseFeathering)
128   Записывает в bUseFeathering значение bInUseFeathering
129   Вызывает OnFeatherChanged()
```

<a id="sym-833941"></a>

## UAvaMask2DBaseModifier::SetOuterFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 133 · function

```
void UAvaMask2DBaseModifier::SetOuterFeatherRadius(int32 InFeatherRadius)
```

AST · строки 133–141

```
135 Записывает в InFeatherRadius значение FMath::Max(0, InFeatherRadius)
136 Если (OuterFeatherRadius != InFeatherRadius)
138   Записывает в OuterFeatherRadius значение InFeatherRadius
139   Вызывает OnFeatherChanged()
```

<a id="sym-833942"></a>

## UAvaMask2DBaseModifier::SetInnerFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 143 · function

```
void UAvaMask2DBaseModifier::SetInnerFeatherRadius(int32 InFeatherRadius)
```

AST · строки 143–151

```
145 Записывает в InFeatherRadius значение FMath::Max(0, InFeatherRadius)
146 Если (InnerFeatherRadius != InFeatherRadius)
148   Записывает в InnerFeatherRadius значение InFeatherRadius
149   Вызывает OnFeatherChanged()
```

<a id="sym-833943"></a>

## UAvaMask2DBaseModifier::OnBlurChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 153 · function

```
void UAvaMask2DBaseModifier::OnBlurChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает MarkModifierDirty()
```

<a id="sym-833944"></a>

## UAvaMask2DBaseModifier::OnFeatherChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 158 · function

```
void UAvaMask2DBaseModifier::OnFeatherChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает MarkModifierDirty()
```

<a id="sym-833945"></a>

## UAvaMask2DBaseModifier::OnCanvasChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 163 · function

```
void UAvaMask2DBaseModifier::OnCanvasChanged()
```

AST · строки 163–169

```
165 Вызывает CanvasParamsToLocal()
167 Вызывает OnBlurChanged()
168 Вызывает OnFeatherChanged()
```

<a id="sym-833946"></a>

## UAvaMask2DBaseModifier::UpdateCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 171 · function

```
void UAvaMask2DBaseModifier::UpdateCanvas()
```

AST · строки 171–188

```
174 Записывает в LastResolvedCanvasName значение NAME_None
175 Вызывает ResetCanvas()
177 Ветка препроцессора — #if WITH_EDITOR
178   Если (!Channel.IsNone())
180     Если (UAvaMaskSubsystem* Subsystem = GEngine->GetEngineSubsystem<UAvaMaskSubsystem>())
182       Вызывает Subsystem->SetLastSpecifiedChannelName(Channel)
187 Вызывает TryResolveCanvas()
```

<a id="sym-833947"></a>

## UAvaMask2DBaseModifier::CanvasParamsToLocal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 190 · function

```
void UAvaMask2DBaseModifier::CanvasParamsToLocal(bool bInResolveCanvas)
```

AST · строки 190–201

```
192 Если (UGeometryMaskCanvas* Canvas = GetCurrentCanvas(bInResolveCanvas))
194   Записывает в bUseBlur значение Canvas->IsBlurApplied()
195   Записывает в BlurStrength значение Canvas->GetBlurStrength()
197   Записывает в bUseFeathering значение Canvas->IsFeatherApplied()
198   Записывает в OuterFeatherRadius значение Canvas->GetOuterFeatherRadius()
199   Записывает в InnerFeatherRadius значение Canvas->GetInnerFeatherRadius()
```

<a id="sym-833948"></a>

## UAvaMask2DBaseModifier::LocalParamsToCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 203 · function

```
void UAvaMask2DBaseModifier::LocalParamsToCanvas()
```

AST · строки 203–242

```
205 Если (UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
209   Объявляет — const bool bModifierUseBlur = bUseBlur;
210   Если (bModifierUseBlur != UE::AvaMask::Private::CanvasPropertyDefaults::bApplyBlur)
212     Вызывает Canvas->SetApplyBlur(bModifierUseBlur)
215   Объявляет — const double ModifierBlurStrength = BlurStrength;
216   Если (!FMath::IsNearlyEqual(ModifierBlurStrength, UE::AvaMask::Private::CanvasPropertyDefaults::BlurStrength))
218     Объявляет — const double CanvasBlurStrength = Canvas->GetBlurStrength();
219     Вызывает Canvas->SetBlurStrength(FMath::Max(ModifierBlurStrength, CanvasBlurStrength))
222   Объявляет — const bool bModifierUseFeathering = bUseFeathering;
223   Если (bModifierUseFeathering != UE::AvaMask::Private::CanvasPropertyDefaults::bApplyFeather)
225     Вызывает Canvas->SetApplyFeather(bModifierUseFeathering)
228   Объявляет — const int32 ModifierOuterFeatherRadius = OuterFeatherRadius;
229   Если (ModifierOuterFeatherRadius != UE::AvaMask::Private::CanvasPropertyDefaults::OuterFeatherRadius)
231     Объявляет — const int32 CanvasOuterFeatherRadius = Canvas->GetOuterFeatherRadius();
232     Вызывает Canvas->SetOuterFeatherRadius(FMath::Max(ModifierOuterFeatherRadius, CanvasOuterFeatherRadius))
235   Объявляет — const int32 ModifierInnerFeatherRadius = InnerFeatherRadius;
236   Если (ModifierInnerFeatherRadius != UE::AvaMask::Private::CanvasPropertyDefaults::InnerFeatherRadius)
238     Объявляет — const int32 CanvasInnerFeatherRadius = Canvas->GetInnerFeatherRadius();
239     Вызывает Canvas->SetInnerFeatherRadius(FMath::Max(ModifierInnerFeatherRadius, CanvasInnerFeatherRadius))
```

<a id="sym-833949"></a>

## UAvaMask2DBaseModifier::VisualizeMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 245 · function

```
void UAvaMask2DBaseModifier::VisualizeMask()
```

AST · строки 245–251

```
247 Если (GEngine)
249   Вызывает GEngine->Exec(nullptr, TEXT("GeometryMask.Visualize"))
```

<a id="sym-833950"></a>

## UAvaMask2DBaseModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 253 · function

```
void UAvaMask2DBaseModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 253–258

```
255 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
257 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-833951"></a>

## UAvaMask2DBaseModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 261 · function

```
void UAvaMask2DBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST с фрагментами · строки 261–284

```
263 Вызывает Super::OnModifierAdded(InReason)
265 Вызывает UpdateCanvas()
267 Если (InReason == EActorModifierCoreEnableReason::User || InReason == EActorModifierCoreEnableReason::Duplicate)
270   Вызывает SetupChannelName()
273 Если (InReason == EActorModifierCoreEnableReason::Load)
275   Вызывает LocalParamsToCanvas()
276   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RestoreActors();
278   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
280 Иначе
282   Вызывает CanvasParamsToLocal()
```

<a id="sym-833952"></a>

## UAvaMask2DBaseModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 286 · function

```
void UAvaMask2DBaseModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST с фрагментами · строки 286–314

```
288 Вызывает Super::OnModifierRemoved(InReason)
290 Если (InReason == EActorModifierCoreDisableReason::Destroyed)
292   Объявляет — constexpr bool bResolveCanvas = false;
293   Вызывает CanvasParamsToLocal(bResolveCanvas)
296 Объявляет — TArray<AActor*> ActorDataActors;
297 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActorDataActors.Reserve(ActorData_DEPRECATED.Num());
299 Вызывает Algo::Transform(ActorData_DEPRECATED, ActorDataActors, [](const TPair<TWeakObjectPtr<AActor>, FAvaMask2DActorData>& InActorDataPair) { return InActorDataPair.Key.Get(); })
303 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (AActor* Actor : ActorDataActors)
307 Если (!Actor)
309   Переходит к следующей итерации — continue;
312 Вызывает RemoveFromActor(Actor)
```

<a id="sym-833953"></a>

## UAvaMask2DBaseModifier::OnModifierRemoved::__anon8bb357130102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 300 · function

```
UAvaMask2DBaseModifier::OnModifierRemoved::__anon8bb357130102(const TPair<TWeakObjectPtr<AActor>, FAvaMask2DActorData>& InActorDataPair)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Возвращает InActorDataPair.Key.Get()
```

<a id="sym-833954"></a>

## UAvaMask2DBaseModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 316 · function

```
void UAvaMask2DBaseModifier::OnModifiedActorTransformed()
```

AST · строки 316–319

```
317 Пустое тело функции.
```

<a id="sym-833955"></a>

## UAvaMask2DBaseModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 321 · function

```
void UAvaMask2DBaseModifier::RestorePreState()
```

AST с фрагментами · строки 321–328

```
323 Вызывает Super::RestorePreState()
325 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RestoreActors();
327 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833956"></a>

## UAvaMask2DBaseModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 330 · function

```
void UAvaMask2DBaseModifier::Apply()
```

Передаёт управление LocalParamsToCanvas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает LocalParamsToCanvas()
```

<a id="sym-833957"></a>

## UAvaMask2DBaseModifier::SaveActorPreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 335 · function

```
void UAvaMask2DBaseModifier::SaveActorPreState(AActor * InActor,FAvaMask2DActorData & InActorData)
```

AST · строки 335–337

```
336 Пустое тело функции.
```

<a id="sym-833958"></a>

## UAvaMask2DBaseModifier::RestoreActorPreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 339 · function

```
void UAvaMask2DBaseModifier::RestoreActorPreState(AActor * InActor,FAvaMask2DActorData & InActorData)
```

AST с фрагментами · строки 339–364

```
341 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Get MaterialCollectionHandle const TSharedPtr<IAvaMaskMaterialCollectionHandle> MaterialCollectionHandle = UE::Ava::Internal::FindOrAddHandleByLambda( MaterialCollectionHandles , InActor , [this, InActor]() { TSharedPtr<IAvaMaskMaterialCollectionHandle> Handle = GetObjectHandleSubsystem()->MakeCollectionHandle<IAvaMaskMaterialCollectionHandle>(InActor, UE::AvaMask::Internal::HandleTag); Handle->OnSourceMaterialsChanged().Unbind(); return Handle; } );
357 Объявляет — FInstancedStruct* MaterialCollectionData = MaterialCollectionHandleData_DEPRECATED.Find(InActor);
358 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833959"></a>

## UAvaMask2DBaseModifier::RestoreActorPreState::__anon8bb357130202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 348 · function

```
UAvaMask2DBaseModifier::RestoreActorPreState::__anon8bb357130202()
```

Лямбда AST · строки 348–354

```
347 Захват лямбды — [this, InActor]
349 Объявляет — TSharedPtr<IAvaMaskMaterialCollectionHandle> Handle = GetObjectHandleSubsystem()->MakeCollectionHandle<IAvaMaskMaterialCollectionHandle>(InActor, UE::AvaMask::Internal::HandleTag);
351 Вызывает Handle->OnSourceMaterialsChanged().Unbind()
353 Возвращает Handle
```

<a id="sym-833960"></a>

## UAvaMask2DBaseModifier::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 366 · function

```
void UAvaMask2DBaseModifier::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

AST · строки 366–378

```
368 Вызывает Super::OnSceneTreeTrackedActorParentChanged(InIdx, InPreviousParentActor, InNewParentActor)
371 Если (bUseParentChannel)
373   Если (TryResolveParentChannel())
375     Вызывает OnChannelChanged()
```

<a id="sym-833961"></a>

## UAvaMask2DBaseModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 380 · function

```
void UAvaMask2DBaseModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 380–392

```
382 Вызывает Super::OnSceneTreeTrackedActorChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
384 Объявляет — TSet<TWeakObjectPtr<AActor>> UnparentedActors = InPreviousChildrenActors.Difference(InNewChildrenActors);
385 Перебор — for (TWeakObjectPtr<AActor>& ActorWeak : UnparentedActors)
387   Если (AActor* Actor = ActorWeak.Get())
389     Вызывает RemoveFromActor(Actor)
```

<a id="sym-833962"></a>

## UAvaMask2DBaseModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 394 · function

```
void UAvaMask2DBaseModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

Передаёт управление Super::OnRenderStateUpdated с аргументами InActor, InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает Super::OnRenderStateUpdated(InActor, InComponent)
```

<a id="sym-833963"></a>

## UAvaMask2DBaseModifier::GenerateUniqueMaskName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 399 · function

```
FName UAvaMask2DBaseModifier::GenerateUniqueMaskName() const
```

AST · строки 399–408

```
401 Объявляет — const AActor* ModifierActor = GetModifiedActor();
402 Если (!ModifierActor)
404   Возвращает NAME_None
407 Возвращает FName(ModifierActor->GetActorNameOrLabel() + TEXT("_Mask"))
```

<a id="sym-833964"></a>

## UAvaMask2DBaseModifier::FindMaskModifierOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 410 · function

```
UAvaMask2DBaseModifier * UAvaMask2DBaseModifier::FindMaskModifierOnActor(const AActor * InActor)
```

AST · строки 410–434

```
413 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
415   Объявляет — const UActorModifierCoreStack* ModifierStack = ModifierSubsystem->GetActorModifierStack(InActor);
416   Если (!ModifierStack)
418     Возвращает nullptr
421   Объявляет — UAvaMask2DBaseModifier* FoundMaskModifier = nullptr;
423   Объявляет — TArray<UAvaMask2DBaseModifier*> FoundModifiers;
424   Вызывает ModifierStack->GetClassModifiers<UAvaMask2DBaseModifier>(FoundModifiers)
425   Если (!FoundModifiers.IsEmpty())
427     Записывает в FoundMaskModifier значение FoundModifiers.Last()
430   Возвращает FoundMaskModifier
433 Возвращает nullptr
```

<a id="sym-833965"></a>

## UAvaMask2DBaseModifier::ForEachUsedCanvasName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 436 · function

```
bool UAvaMask2DBaseModifier::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

AST · строки 436–439

```
438 Возвращает InFunc(GetChannel())
```

<a id="sym-833966"></a>

## UAvaMask2DBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 441 · function

```
void UAvaMask2DBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 441–450

```
443 Вызывает Super::OnModifierCDOSetup(InMetadata)
445 Вызывает InMetadata.SetName(TEXT("Mask"))
446 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
447 Ветка препроцессора — #if WITH_EDITOR
448   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Allows to use a custom mask texture on attached actors materials"))
```

<a id="sym-833967"></a>

## UAvaMask2DBaseModifier::FindOrAddMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 452 · function

```
UActorComponent * UAvaMask2DBaseModifier::FindOrAddMaskComponent(TSubclassOf<UActorComponent> InComponentClass,AActor * InActor)
```

AST · строки 452–473

```
454 Если (!InActor || !InComponentClass)
456   Возвращает nullptr
460 Если (InComponentClass->ImplementsInterface(UGeometryMaskReadInterface::StaticClass()))
462   Если (InActor->FindComponentByInterface(UGeometryMaskWriteInterface::StaticClass()))
464     Вызывает UE_LOGF(LogAvaMask, Verbose, "Attempting to add a Mask Read component to an Actor that has a Mask Write component: '%ls'", *InActor->GetName())
465     Возвращает nullptr
469 Объявляет — UActorComponent* MaskComponent = UE::AvaMask::Internal::FindOrAddComponent(InComponentClass, InActor);
470 Вызывает SetupMaskComponent(MaskComponent)
472 Возвращает MaskComponent
```

<a id="sym-833968"></a>

## UAvaMask2DBaseModifier::ActorSupportsMaskReadWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 475 · function

```
bool UAvaMask2DBaseModifier::ActorSupportsMaskReadWrite(const AActor * InActor)
```

AST · строки 475–500

```
479 Если (InActor->FindComponentByClass<UText3DComponent>())
481   Возвращает true
484 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
485 Вызывает InActor->GetComponents(PrimitiveComponents)
488 Перебор — for (const UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
490   Если (PrimitiveComponent && !PrimitiveComponent->IsEditorOnly() && !PrimitiveComponent->IsA<UFXSystemComponent>() && !PrimitiveComponent->IsA<UBillboardComponent>())
495     Возвращает true
499 Возвращает false
```

<a id="sym-833969"></a>

## UAvaMask2DBaseModifier::TryResolveParentChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 502 · function

```
bool UAvaMask2DBaseModifier::TryResolveParentChannel()
```

AST · строки 502–529

```
504 Объявляет — bool bParentChannelWasFound = false;
505 Если (const AActor* ActorModified = GetModifiedActor())
507   Объявляет — const AActor* Parent = ActorModified->GetAttachParentActor();
509   Объявляет — const IGeometryMaskReadInterface* ReadComponent = nullptr;
510   Цикл с условием — while (ReadComponent == nullptr && Parent)
512     Записывает в ReadComponent значение Parent->FindComponentByInterface<IGeometryMaskReadInterface>()
513     Записывает в Parent значение Parent->GetAttachParentActor()
516   Если (ReadComponent)
518     Записывает в ParentChannel значение ReadComponent->GetParameters().CanvasName
519     Записывает в bParentChannelWasFound значение true
521   Иначе
524     Записывает в ParentChannel значение Channel
528 Возвращает bParentChannelWasFound
```

<a id="sym-833970"></a>

## UAvaMask2DBaseModifier::GetGeometryMaskWorldSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 531 · function

```
UGeometryMaskWorldSubsystem * UAvaMask2DBaseModifier::GetGeometryMaskWorldSubsystem(const ULevel ** OutLevel) const
```

AST · строки 531–550

```
533 Объявляет — const AActor* Actor = GetModifiedActor();
534 Если (!Actor)
536   Возвращает nullptr
539 Объявляет — const ULevel* Level = Actor->GetLevel();
540 Если (!Level || !Level->OwningWorld)
542   Возвращает nullptr
545 Если (OutLevel)
547   Записывает в *OutLevel значение Level
549 Возвращает Level->OwningWorld->GetSubsystem<UGeometryMaskWorldSubsystem>()
```

<a id="sym-833971"></a>

## UAvaMask2DBaseModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 552 · function

```
void UAvaMask2DBaseModifier::SetupMaskComponent(UActorComponent * InComponent)
```

AST · строки 552–554

```
553 Пустое тело функции.
```

<a id="sym-833972"></a>

## UAvaMask2DBaseModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 556 · function

```
void UAvaMask2DBaseModifier::RemoveFromActor(AActor * InActor)
```

AST с фрагментами · строки 556–563

```
558 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActorData_DEPRECATED.Remove(InActor);
560 Вызывает MaterialCollectionHandleData_DEPRECATED.Remove(InActor)
561 Вызывает MaterialCollectionHandles.Remove(InActor)
562 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833973"></a>

## UAvaMask2DBaseModifier::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 565 · function

```
void UAvaMask2DBaseModifier::OnChannelChanged()
```

AST · строки 565–569

```
567 Вызывает UpdateCanvas()
568 Вызывает MarkModifierDirty()
```

<a id="sym-833974"></a>

## UAvaMask2DBaseModifier::OnInvertedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 571 · function

```
void UAvaMask2DBaseModifier::OnInvertedChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает MarkModifierDirty()
```

<a id="sym-833975"></a>

## UAvaMask2DBaseModifier::SetupChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 576 · function

```
void UAvaMask2DBaseModifier::SetupChannelName()
```

AST · строки 576–599

```
579 Если (!Channel.IsNone())
581   Завершает вызов без значения
584 Записывает в AutoChannelName значение GenerateUniqueMaskName()
586 Ветка препроцессора — #if WITH_EDITOR
587   Если (const UAvaMaskSubsystem* Subsystem = GEngine->GetEngineSubsystem<UAvaMaskSubsystem>())
589     Записывает в Channel значение Subsystem->GetLastSpecifiedChannelName()
592   Если (Channel.IsNone())
594     Записывает в Channel значение TEXT("0")
596   Ветка препроцессора — #else
597     Записывает в Channel значение TEXT("0")
```

<a id="sym-833976"></a>

## UAvaMask2DBaseModifier::OnUseParentChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 601 · function

```
void UAvaMask2DBaseModifier::OnUseParentChannelChanged()
```

AST · строки 601–612

```
603 Если (bUseParentChannel)
605   Если (TryResolveParentChannel())
607     Вызывает OnChannelChanged()
611 Вызывает MarkModifierDirty()
```

<a id="sym-833977"></a>

## UAvaMask2DBaseModifier::OnMaskSetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 614 · function

```
void UAvaMask2DBaseModifier::OnMaskSetCanvas(const UGeometryMaskCanvas * InCanvas,AActor * InActor)
```

AST · строки 614–616

```
615 Пустое тело функции.
```

<a id="sym-833978"></a>

## UAvaMask2DBaseModifier::TryResolveCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 618 · function

```
void UAvaMask2DBaseModifier::TryResolveCanvas()
```

AST · строки 618–630

```
620 Объявляет — const ULevel* Level = nullptr;
621 Если (UGeometryMaskWorldSubsystem* MaskSubsystem = GetGeometryMaskWorldSubsystem(&Level))
623   Если (UGeometryMaskCanvas* Canvas = MaskSubsystem->GetNamedCanvas(Level, GetChannel(), this))
625     Записывает в LastResolvedCanvasName значение Canvas->GetCanvasName()
626     Записывает в CanvasWeak значение Canvas
627     Вызывает OnCanvasSet(Canvas)
```

<a id="sym-833979"></a>

## UAvaMask2DBaseModifier::TryResolveCanvasTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 632 · function

```
UTexture * UAvaMask2DBaseModifier::TryResolveCanvasTexture(AActor * InActor,FAvaMask2DActorData & InActorData)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 632–635

```
634 Возвращает nullptr
```

<a id="sym-833980"></a>

## UAvaMask2DBaseModifier::GetObjectHandleSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 637 · function

```
UAvaObjectHandleSubsystem * UAvaMask2DBaseModifier::GetObjectHandleSubsystem()
```

AST с фрагментами · строки 637–648

```
639 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
645 Записывает в ObjectHandleSubsystem значение GEngine->GetEngineSubsystem<UAvaObjectHandleSubsystem>()
646 Возвращает ObjectHandleSubsystem.Get()
647 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833981"></a>

## UAvaMask2DBaseModifier::GetMaterialInstanceSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 650 · function

```
UAvaMaskMaterialInstanceSubsystem * UAvaMask2DBaseModifier::GetMaterialInstanceSubsystem()
```

AST · строки 650–659

```
652 Если (UAvaMaskMaterialInstanceSubsystem* Subsystem = MaterialInstanceSubsystem.Get())
654   Возвращает Subsystem
657 Записывает в MaterialInstanceSubsystem значение GEngine->GetEngineSubsystem<UAvaMaskMaterialInstanceSubsystem>()
658 Возвращает MaterialInstanceSubsystem.Get()
```

<a id="sym-833982"></a>

## UAvaMask2DBaseModifier::GetCurrentCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 661 · function

```
UGeometryMaskCanvas * UAvaMask2DBaseModifier::GetCurrentCanvas(bool bInResolveCanvas)
```

AST · строки 661–680

```
663 Если (LastResolvedCanvasName.IsNone() || LastResolvedCanvasName != GetChannel())
665   Записывает в LastResolvedCanvasName значение NAME_None
666   Вызывает ResetCanvas()
669 Если (!CanvasWeak.IsValid() && bInResolveCanvas)
671   Вызывает TryResolveCanvas()
674 Если (UGeometryMaskCanvas* Canvas = CanvasWeak.Get())
676   Возвращает Canvas
679 Возвращает nullptr
```

<a id="sym-833983"></a>

## UAvaMask2DBaseModifier::OnMaterialsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 682 · function

```
void UAvaMask2DBaseModifier::OnMaterialsChanged(UObject * InMaterialOwner,const TArray<TSharedPtr<IAvaMaskMaterialHandle>> & InMaterialHandles)
```

AST с фрагментами · строки 682–707

```
684 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!InMaterialHandles.IsEmpty() && !ActorData_DEPRECATED.IsEmpty())
687 Если (AActor* OwningActor = InMaterialOwner->GetTypedOuter<AActor>())
689   Объявляет — const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(OwningActor, UAvaMask2DBaseModifier::StaticClass());
692   Если (MaskModifier == this && ActorData_DEPRECATED.Contains(OwningActor))
694     Объявляет — FInstancedStruct* HandleData = MaterialCollectionHandleData_DEPRECATED.Find(OwningActor);
695     Объявляет — const TSharedPtr<IAvaMaskMaterialCollectionHandle>* CollectionHandle = MaterialCollectionHandles.Find(OwningActor);
697     Если (HandleData && CollectionHandle && CollectionHandle->IsValid())
699       Вызывает (*CollectionHandle)->SaveOriginalState(*HandleData)
702     Вызывает MarkModifierDirty()
706 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833984"></a>

## UAvaMask2DBaseModifier::RestoreActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 709 · function

```
void UAvaMask2DBaseModifier::RestoreActors()
```

AST с фрагментами · строки 709–721

```
711 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TMap<TWeakObjectPtr<AActor>, FAvaMask2DActorData> ActorDataCopy = ActorData_DEPRECATED;
713 Перебор — for (TPair<TWeakObjectPtr<AActor>, FAvaMask2DActorData>& ActorDataPair : ActorDataCopy)
715   Если (AActor* Actor = ActorDataPair.Key.Get())
717     Вызывает RestoreActorPreState(Actor, ActorDataPair.Value)
720 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-833985"></a>

## UAvaMask2DBaseModifier::ResetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DBaseModifier.cpp, строка 723 · function

```
void UAvaMask2DBaseModifier::ResetCanvas()
```

AST · строки 723–727

```
725 Вызывает OnCanvasReset()
726 Вызывает CanvasWeak.Reset()
```

<a id="sym-833986"></a>

## FAvaMask2DMaskState::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 16 · function

```
void FAvaMask2DMaskState::Apply(UMaterialInstanceDynamic * InMaterial) const
```

AST · строки 16–39

```
18 Если (!InMaterial)
20   Завершает вызов без значения
23 Записывает в InMaterial->BlendMode значение UE::AvaMask::Internal::GetTargetBlendMode(MaterialParameters.BlendMode, InMaterial->BlendMode)
25 Ветка препроцессора — #if WITH_EDITOR
26   Объявляет — UMaterialFunctionInterface* OutputProcessorFunction = OutputProcessor;
27   Если (!OutputProcessorFunction)
29     Записывает в OutputProcessorFunction значение GetMutableDefault<UAvaMaskSettings>()->GetMaterialFunction()
32   Если (UDynamicMaterialInstance* MaterialDesigner = Cast<UDynamicMaterialInstance>(InMaterial))
34     Вызывает UE::AvaMask::Internal::SetOutputProcessor(MaterialDesigner, OutputProcessorFunction, InMaterial->BlendMode)
38 Вызывает MaterialParameters.ApplyToMID(InMaterial)
```

<a id="sym-833987"></a>

## FAvaMask2DMaskState::Store

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 41 · function

```
void FAvaMask2DMaskState::Store(UMaterialInstanceDynamic * InMaterial)
```

AST · строки 41–56

```
43 Если (!InMaterial)
45   Завершает вызов без значения
48 Вызывает MaterialParameters.StoreFromMaterial(InMaterial)
50 Ветка препроцессора — #if WITH_EDITOR
51   Если (UDynamicMaterialInstance* MaterialDesigner = Cast<UDynamicMaterialInstance>(InMaterial))
53     Записывает в OutputProcessor значение UE::AvaMask::Internal::GetOutputProcessor(MaterialDesigner, InMaterial->BlendMode)
```

<a id="sym-833988"></a>

## FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 58 · function

```
FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId(FString && InMaterialContainerPath,const FAvaMaterialBridgeSlotId & InSlotId,const UMaterialInterface * InMaterial)
```

AST · строки 58–63

```
59 Инициализирует — : MaterialContainerPath(MoveTemp(InMaterialContainerPath)) , SlotId(InSlotId) , BaseMaterial(InMaterial ? InMaterial->GetMaterial() : nullptr)
62 Пустое тело функции.
```

<a id="sym-833989"></a>

## FAvaMask2DMaterialSlotId::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 65 · function

```
bool FAvaMask2DMaterialSlotId::operator ==(const FAvaMask2DMaterialSlotId & InOther) const
```

AST · строки 65–70

```
67 Возвращает SlotId == InOther.SlotId && BaseMaterial == InOther.BaseMaterial && MaterialContainerPath == InOther.MaterialContainerPath
```

<a id="sym-833990"></a>

## FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 72 · function

```
FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState(const FAvaMask2DMaterialSlotId & InSlotId)
```

AST · строки 72–75

```
73 Инициализирует — : SlotMaterialId(InSlotId)
74 Пустое тело функции.
```

<a id="sym-833991"></a>

## FAvaMask2DMaterialMaskState::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 77 · function

```
bool FAvaMask2DMaterialMaskState::operator ==(const FAvaMask2DMaterialSlotId & InSlotId) const
```

Результат определяет оператор == для левого операнда SlotMaterialId и правого операнда InSlotId.

AST · строки 77–80

```
79 Возвращает SlotMaterialId == InSlotId
```

<a id="sym-833992"></a>

## FAvaMask2DMaterialMaskState::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 82 · function

```
void FAvaMask2DMaterialMaskState::Apply() const
```

AST · строки 82–88

```
84 Если (UMaterialInstanceDynamic* Material = MaterialWeak.Get())
86   Вызывает MaskState.Apply(Material)
```

<a id="sym-833993"></a>

## FAvaMask2DMaterialMaskState::Store

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 90 · function

```
void FAvaMask2DMaterialMaskState::Store()
```

AST · строки 90–96

```
92 Если (UMaterialInstanceDynamic* Material = MaterialWeak.Get())
94   Вызывает MaskState.Store(Material)
```

<a id="sym-833994"></a>

## FAvaMask2DMaterialMaskState::IsDependentOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DMaskState.cpp, строка 98 · function

```
bool FAvaMask2DMaterialMaskState::IsDependentOf(UMaterialInterface * InMaterial) const
```

AST · строки 98–102

```
100 Объявляет — UMaterialInstanceDynamic* const Material = MaterialWeak.Get();
101 Возвращает Material && Material->IsDependent(InMaterial)
```

<a id="sym-833995"></a>

## UAvaMask2DReadModifier::SetBaseOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 46 · function

```
void UAvaMask2DReadModifier::SetBaseOpacity(float InBaseOpacity)
```

AST · строки 46–54

```
48 Записывает в InBaseOpacity значение FMath::Clamp(InBaseOpacity, 0.0f, 1.0f)
49 Если (!FMath::IsNearlyEqual(BaseOpacity, InBaseOpacity))
51   Записывает в BaseOpacity значение InBaseOpacity
52   Вызывает OnBaseOpacityChanged()
```

<a id="sym-833996"></a>

## UAvaMask2DReadModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 57 · function

```
void UAvaMask2DReadModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 57–62

```
59 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
61 Вызывает UAvaMask2DReadModifier::PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-833997"></a>

## UAvaMask2DReadModifier::OnMaterialCompiled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 64 · function

```
void UAvaMask2DReadModifier::OnMaterialCompiled(UMaterialInterface * InMaterial)
```

AST · строки 64–81

```
66 Если (!InMaterial)
68   Завершает вызов без значения
71 Объявляет — const bool bHasMaterialDependency = MaterialStates.ContainsByPredicate( [InMaterial](const FAvaMask2DMaterialMaskState& InMaterialState) { return InMaterialState.IsDependentOf(InMaterial); });
77 Если (bHasMaterialDependency)
79   Вызывает MarkModifierDirty()
```

<a id="sym-833998"></a>

## UAvaMask2DReadModifier::OnMaterialCompiled::__anon624055540102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 73 · function

```
UAvaMask2DReadModifier::OnMaterialCompiled::__anon624055540102(const FAvaMask2DMaterialMaskState& InMaterialState)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [InMaterial]
74 Возвращает InMaterialState.IsDependentOf(InMaterial)
```

<a id="sym-833999"></a>

## UAvaMask2DReadModifier::OnPIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 83 · function

```
void UAvaMask2DReadModifier::OnPIEEnded(bool bInIsSimulating)
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–87

```
86 Вызывает MarkModifierDirty()
```

<a id="sym-834000"></a>

## UAvaMask2DReadModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 90 · function

```
void UAvaMask2DReadModifier::Apply()
```

AST · строки 90–133

```
92 Вызывает Super::Apply()
94 Объявляет — TArray<TNotNull<const UGeometryMaskCanvas*>, TInlineAllocator<1>> Canvases;
95 Если (const UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
97   Вызывает Canvases.Add(Canvas)
99   Объявляет — const ULevel* Level = nullptr;
100   Если (UGeometryMaskWorldSubsystem* MaskSubsystem = GetGeometryMaskWorldSubsystem(&Level))
102     Перебор — for (FName AdditionalChannel : AdditionalChannels)
104       Если (UGeometryMaskCanvas* AdditionalCanvas = MaskSubsystem->GetNamedCanvas(Level, AdditionalChannel, this))
106         Вызывает Canvases.Add(AdditionalCanvas)
112 Если (!Canvases.IsEmpty())
114   Если (Canvases.Num() > MaxCanvasCount && UE_LOG_ACTIVE(LogAvaMask, Warning))
116     Объявляет — const AActor* Actor = GetModifiedActor();
117     Вызывает UE_LOGF(LogAvaMask, Warning, "%d canvases were found in Masked Layer (Output) for Actor '%ls'. Only the first %d (limit) will be considered." , Canvases.Num() , Actor ? *Actor->GetActorNameOrLabel() : TEXT("(None)") , MaxCanvasCount)
123   Перебор — for (TPair<TObjectPtr<UObject>, TInstancedStruct<FAvaMaterialContainerState>>& Pair : MaterialContainerStates)
125     Если (Pair.Key)
127       Вызывает ApplyRead(Pair.Key, Canvases)
132 Вызывает Next()
```

