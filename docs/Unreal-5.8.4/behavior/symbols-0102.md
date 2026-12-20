# Записи 101001–102000

[По модулям](README.md) · [Предыдущий том](symbols-0101.md) · [Следующий том](symbols-0103.md)

<a id="sym-101001"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotSelection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 179 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotSelection(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries)
```

AST · строки 179–205

```
181 Объявляет — using namespace FSoundPlotsWidgetViewPrivate;
183 Если (!PlotWidgetMetadataPerCurve.IsValid())
185   Завершает вызов без значения
188 Перебор — for (auto& [SourceID, Metadata] : *PlotWidgetMetadataPerCurve)
190   Записывает в Metadata.PlotThickness значение DefaultPlotThickness
193 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : SelectedEntries)
195   Если (!Entry.IsValid())
197     Переходит к следующей итерации — continue;
200   Если (SAudioCurveView::FCurveMetadata* Metadata = PlotWidgetMetadataPerCurve->Find(Entry->GetEntryID()))
202     Записывает в Metadata->PlotThickness значение SelectedPlotThickness
```

<a id="sym-101002"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 207 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnAnalysisStarting(const double Timestamp)
```

AST · строки 207–218

```
209 Вызывает ResetPlots()
211 Ветка препроцессора — #if WITH_EDITOR
212   Записывает в BeginTimestamp значение Timestamp - GStartTime
213   Записывает в GameState значение EGameState::Running
214   Записывает в bIsTraceActive значение true
215   Ветка препроцессора — #else
216     Записывает в BeginTimestamp значение 0.0
```

<a id="sym-101003"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStarted

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 221 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStarted(bool bSimulating)
```

AST · строки 221–225

```
223 Записывает в GameState значение EGameState::Running
224 Записывает в bIsPIEPaused значение false
```

<a id="sym-101004"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStopped

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 227 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStopped(bool bSimulating)
```

AST · строки 227–231

```
229 Записывает в GameState значение EGameState::Stopped
230 Записывает в bIsPIEPaused значение false
```

<a id="sym-101005"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEPaused

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 233 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEPaused(bool bSimulating)
```

AST · строки 233–237

```
235 Записывает в GameState значение EGameState::Paused
236 Записывает в bIsPIEPaused значение true
```

<a id="sym-101006"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEResumed

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 239 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEResumed(bool bSimulating)
```

AST · строки 239–243

```
241 Записывает в GameState значение EGameState::Running
242 Записывает в bIsPIEPaused значение false
```

<a id="sym-101007"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTraceStopped

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 245 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 245–249

```
247 Записывает в GameState значение EGameState::Paused
248 Записывает в bIsTraceActive значение false
```

<a id="sym-101008"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnAudioInsightsComponentTabSpawn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 251 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnAudioInsightsComponentTabSpawn()
```

AST · строки 251–257

```
253 Если (IAudioInsightsModule::IsLiveSession())
255   Записывает в GameState значение EGameState::Running
```

<a id="sym-101009"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnSessionAnalysisCompleted

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 259 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnSessionAnalysisCompleted()
```

AST · строки 259–280

```
261 Если (GameState == EGameState::LoadingTraceFile)
263   Если (PlotWidgetMetadataPerCurve.IsValid())
265     Перебор — for (auto& [SourceID, MetaData] : *PlotWidgetMetadataPerCurve)
267       Записывает в MetaData.CurveColor.A значение 0.0f
270     Если (PlotWidget.IsValid())
272       Вызывает PlotWidget->SetCurvesMetadata(PlotWidgetMetadataPerCurve)
276 Иначе
278   Записывает в GameState значение EGameState::Stopped
```

<a id="sym-101010"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 283 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

AST · строки 283–288

```
285 Записывает в CurrentTimestamp значение InTimeMarker
286 Записывает в GameState значение EGameState::ControlledByTimemarker
287 Записывает в bTimeMarkerMoved значение true
```

<a id="sym-101011"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 290 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTimeControlMethodReset()
```

AST · строки 290–302

```
292 Записывает в bTimeMarkerMoved значение false
294 Ветка препроцессора — #if WITH_EDITOR
295   Записывает в GameState значение bIsTraceActive && !bIsPIEPaused ? EGameState::Running : EGameState::Paused
296   Ветка препроцессора — #else
297     Если (IAudioInsightsModule::IsLiveSession())
299       Записывает в GameState значение EGameState::Running
```

<a id="sym-101012"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnHandleKeyDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 304 · function

```
FReply UE::Audio::Insights::FSoundPlotsWidgetView::OnHandleKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

AST · строки 304–307

```
306 Возвращает (CommandList && CommandList->ProcessCommandBindings(KeyEvent)) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-101013"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 309 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget()
```

AST · строки 309–427

```
311 Если (!PlotWidget.IsValid() || !ComboBox.IsValid())
313   Вызывает ConstructPlotsWidgetContents()
316 Объявляет — static FSpinBoxStyle TransparentFillSpinBoxStyle = FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("NumericEntrySpinBox");
317 Записывает в TransparentFillSpinBoxStyle.ActiveFillBrush значение FSlateColorBrush(FLinearColor::Transparent)
318 Записывает в TransparentFillSpinBoxStyle.HoveredFillBrush значение FSlateColorBrush(FLinearColor::Transparent)
319 Записывает в TransparentFillSpinBoxStyle.InactiveFillBrush значение FSlateColorBrush(FLinearColor::Transparent)
321 Возвращает SNew(SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SSimpleTimeSlider) .ViewRange_Lambda([this]() { return GetViewRange(); }) .ClampRangeHighlightSize(0.0f) // Hide clamp range .ScrubPosition_Lambda([]() { return TNumericLimits<double>::Lowest(); }) // Hide scrub .PixelSnappingMethod(EWidgetPixelSnapping::Disabled) .OnFormatTickLabel_Lambda([](double InSeconds) { return FSlateStyle::Get().FormatTimestamp(InSeconds).ToString(); }) .MinPixelsPerDisplayTick(10) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(105.0f) [ ComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Margin(FMargin(10.0, 4.0, 5.0, 0.0)) .Text(LOCTEXT("SoundPlotsWidgetView_YAxisRange", "Y Axis Range:")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SSegmentedControl<bool>) .OnValueChanged_Lambda([this](bool bInValue) { SetPlotColumnUseCustomYRange(SelectedPlotColumnName, bInValue); }) .Value_Lambda([this] { return GetPlotColumnUseCustomYRange(SelectedPlotColumnName); }) + SSegmentedControl<bool>::Slot(false) .Text(LOCTEXT("SoundPlotsWidgetView_YAxisRange_Auto_Text", "Auto")) .ToolTip(LOCTEXT("SoundPlotsWidgetView_YAxisRange_Auto_ToolTipText", "Auto range Y axis.")) + SSegmentedControl<bool>::Slot(true) .Text(LOCTEXT("SoundPlotsWidgetView_YAxisRange_Custom_Text", "Custom")) .ToolTip(LOCTEXT("SoundPlotsWidgetView_YAxisRange_Custom_ToolTipText", "Custom range Y axis.")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(50.0f) .MinSliderValue_Lambda([this]() { return GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMin")); }) .MaxSliderValue_Lambda([this]() { return GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMax")); }) .MaxFractionalDigits(2) .AllowSpin(true) .SpinBoxStyle(&TransparentFillSpinBoxStyle) .IsEnabled_Lambda([this]() { return GetPlotColumnUseCustomYRange(SelectedPlotColumnName); }) .Value_Lambda([this]() { const FFloatInterval DefaultRange = PlotWidget->GetYAxisRange(); return GetPlotColumnCustomizedYRange(SelectedPlotColumnName).Get(DefaultRange).Min; }) .OnValueChanged_Lambda([this](float Value) { SetPlotColumnCustomYRangeMin(SelectedPlotColumnName, Value); }) .OnValueCommitted_Lambda([this](float Value, ETextCommit::Type CommitType) { SetPlotColumnCustomYRangeMin(SelectedPlotColumnName, Value, CommitType); }) .Label() [ SNumericEntryBox<float>::BuildLabel(LOCTEXT("SoundPlotsWidgetView_YAxisRangeMinLabel", "Min"), FLinearColor::White, FLinearColor::Transparent) ] ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(50.0f) .MinSliderValue_Lambda([this]() { return GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMin")); }) .MaxSliderValue_Lambda([this]() { return GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMax")); }) .MaxFractionalDigits(2) .AllowSpin(true) .SpinBoxStyle(&TransparentFillSpinBoxStyle) .IsEnabled_Lambda([this]() { return GetPlotColumnUseCustomYRange(SelectedPlotColumnName); }) .Value_Lambda([this]() { const FFloatInterval DefaultRange = PlotWidget->GetYAxisRange(); return GetPlotColumnCustomizedYRange(SelectedPlotColumnName).Get(DefaultRange).Max; }) .OnValueChanged_Lambda([this](float Value) { SetPlotColumnCustomYRangeMax(SelectedPlotColumnName, Value); }) .OnValueCommitted_Lambda([this](float Value, ETextCommit::Type CommitType) { SetPlotColumnCustomYRangeMax(SelectedPlotColumnName, Value, CommitType); }) .Label() [ SNumericEntryBox<float>::BuildLabel(LOCTEXT("SoundPlotsWidgetView_YAxisRangeMaxLabel", "Max"), FLinearColor::White, FLinearColor::Transparent) ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ PlotWidget.ToSharedRef() ]
```

<a id="sym-101014"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 328 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0202()
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [this]
328 Возвращает GetViewRange()
```

<a id="sym-101015"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 330 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0302()
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — []
330 Возвращает TNumericLimits<double>::Lowest()
```

<a id="sym-101016"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 332 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0402(double InSeconds)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — []
332 Возвращает FSlateStyle::Get().FormatTimestamp(InSeconds).ToString()
```

<a id="sym-101017"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 360 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0502(bool bInValue)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this]
360 Вызывает SetPlotColumnUseCustomYRange(SelectedPlotColumnName, bInValue)
```

<a id="sym-101018"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 361 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0602
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Возвращает GetPlotColumnUseCustomYRange(SelectedPlotColumnName)
```

<a id="sym-101019"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 377 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0702()
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — [this]
377 Возвращает GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMin"))
```

<a id="sym-101020"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 378 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0802()
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — [this]
378 Возвращает GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMax"))
```

<a id="sym-101021"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 382 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0902()
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — [this]
382 Возвращает GetPlotColumnUseCustomYRange(SelectedPlotColumnName)
```

<a id="sym-101022"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 384 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0a02()
```

Лямбда AST · строки 384–387

```
383 Захват лямбды — [this]
385 Объявляет — const FFloatInterval DefaultRange = PlotWidget->GetYAxisRange();
386 Возвращает GetPlotColumnCustomizedYRange(SelectedPlotColumnName).Get(DefaultRange).Min
```

<a id="sym-101023"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 388 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0b02(float Value)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this]
388 Вызывает SetPlotColumnCustomYRangeMin(SelectedPlotColumnName, Value)
```

<a id="sym-101024"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 389 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0c02(float Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [this]
389 Вызывает SetPlotColumnCustomYRangeMin(SelectedPlotColumnName, Value, CommitType)
```

<a id="sym-101025"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 403 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0d02()
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [this]
403 Возвращает GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMin"))
```

<a id="sym-101026"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 404 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0e02()
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — [this]
404 Возвращает GetPlotColumnYRangeFloatMetaData(SelectedPlotColumnName, TEXT("UIMax"))
```

<a id="sym-101027"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 408 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc0f02()
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — [this]
408 Возвращает GetPlotColumnUseCustomYRange(SelectedPlotColumnName)
```

<a id="sym-101028"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 410 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1002()
```

Лямбда AST · строки 410–413

```
409 Захват лямбды — [this]
411 Объявляет — const FFloatInterval DefaultRange = PlotWidget->GetYAxisRange();
412 Возвращает GetPlotColumnCustomizedYRange(SelectedPlotColumnName).Get(DefaultRange).Max
```

<a id="sym-101029"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 414 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1102(float Value)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [this]
414 Вызывает SetPlotColumnCustomYRangeMax(SelectedPlotColumnName, Value)
```

<a id="sym-101030"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 415 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget::__anon34f66dfc1202(float Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [this]
415 Вызывает SetPlotColumnCustomYRangeMax(SelectedPlotColumnName, Value, CommitType)
```

<a id="sym-101031"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 429 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents()
```

AST · строки 429–490

```
432 Вызывает ColumnInfo.GenerateKeyArray(ColumnNames)
434 Если (ColumnNames.IsEmpty())
436   Завершает вызов без значения
439 Записывает в SelectedPlotColumnName значение ColumnNames[0]
441 Вызывает SAssignNew(PlotWidget, SAudioCurveView) .AutoRangeYAxis_Lambda([this]() { return !GetPlotColumnUseCustomYRange(SelectedPlotColumnName); }) .ViewRange_Lambda([this]() { return GetViewRange(); }) .PixelSnappingMethod(EWidgetPixelSnapping::Disabled) .AdditionalToolTipText_Lambda([this]() { return GetAdditionalTooltipText(); }) .OnScrubPositionChanged_Lambda([this](const double TimestampPosition, const float YValue) { SetTimestampFromCurveView(TimestampPosition); }) .OnKeyDown_Lambda([this](const FGeometry& Geometry, const FKeyEvent& KeyEvent) { return OnHandleKeyDown(Geometry, KeyEvent); })
450 Если (!PlotWidgetMetadataPerCurve.IsValid())
452   Записывает в PlotWidgetMetadataPerCurve значение MakeShared<TMap<uint64, SAudioCurveView::FCurveMetadata>>()
453   Перебор — for (const FName& ColumnName : ColumnNames)
455     Объявляет — TSharedPtr<FPointDataPerCurveMap> PointDataPerCurveMap = MakeShared<FPointDataPerCurveMap>();
456     Вызывает PlotWidgetCurveIdToPointDataMapPerColumn.Emplace(ColumnName, MoveTemp(PointDataPerCurveMap))
457     Вызывает ColumnNameToLatestTimestamp.Emplace(ColumnName, MakeShared<FLatestTimestampPerCurveMap>())
460   Вызывает PlotWidget->SetCurvesMetadata(PlotWidgetMetadataPerCurve)
463 Вызывает UpdatePlot()
465 Операция — SAssignNew(ComboBox, SComboBox<FName>) .ToolTipText(LOCTEXT("SoundPlotsWidgetView_SelectPlotColumnDescription", "Select a column from the table to plot.")) .OptionsSource(&ColumnNames) .OnGenerateWidget_Lambda([this](const FName& ColumnName) { return SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(GetPlotColumnDisplayName(ColumnName)); }) .OnSelectionChanged_Lambda([this](FName NewColumnName, ESelectInfo::Type) { SelectedPlotColumnName = NewColumnName; UpdatePlot(); #if !WITH_EDITOR bTimeMarkerMoved = true; #endif }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return GetPlotColumnDisplayName(SelectedPlotColumnName); }) ]
```

<a id="sym-101032"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 442 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1302()
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this]
442 Возвращает !GetPlotColumnUseCustomYRange(SelectedPlotColumnName)
```

<a id="sym-101033"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 443 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1402()
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this]
443 Возвращает GetViewRange()
```

<a id="sym-101034"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 445 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1502()
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [this]
445 Возвращает GetAdditionalTooltipText()
```

<a id="sym-101035"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 446 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1602(const double TimestampPosition, const float YValue)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Вызывает SetTimestampFromCurveView(TimestampPosition)
```

<a id="sym-101036"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 447 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1702(const FGeometry& Geometry, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 447–447

```
447 Захват лямбды — [this]
447 Возвращает OnHandleKeyDown(Geometry, KeyEvent)
```

<a id="sym-101037"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 469 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1802(const FName& ColumnName)
```

Лямбда AST · строки 469–473

```
468 Захват лямбды — [this]
470 Возвращает SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(GetPlotColumnDisplayName(ColumnName))
```

<a id="sym-101038"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 475 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1902(FName NewColumnName, ESelectInfo::Type)
```

Лямбда AST · строки 475–481

```
474 Захват лямбды — [this]
476 Записывает в SelectedPlotColumnName значение NewColumnName
477 Вызывает UpdatePlot()
478 Ветка препроцессора — #if !WITH_EDITOR
479   Записывает в bTimeMarkerMoved значение true
```

<a id="sym-101039"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 486 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents::__anon34f66dfc1a02()
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [this]
487 Возвращает GetPlotColumnDisplayName(SelectedPlotColumnName)
```

<a id="sym-101040"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 492 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands()
```

AST · строки 492–498

```
494 Записывает в CommandList значение MakeShared<FUICommandList>()
496 Объявляет — const FSoundPlotsWidgetCommands& Commands = FSoundPlotsWidgetCommands::Get();
497 Вызывает CommandList->MapAction(Commands.GetResetInspectTimestampCommand(), FExecuteAction::CreateLambda([this]() { ResetInspectTimestamp(); }))
```

<a id="sym-101041"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands::__anon34f66dfc1b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 497 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands::__anon34f66dfc1b02()
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — [this]
497 Вызывает ResetInspectTimestamp()
```

<a id="sym-101042"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ResetInspectTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 500 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ResetInspectTimestamp()
```

AST · строки 500–504

```
502 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
503 Вызывает AudioInsightsModule.GetTimingViewExtender().ResumeTimeMarker()
```

<a id="sym-101043"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::CollectDataRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 506 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::CollectDataRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,bool & bOutHasNewMetadata)
```

AST · строки 506–631

```
508 Объявляет — using namespace FSoundPlotsWidgetViewPrivate;
510 Если (!Entry.IsValid())
512   Завершает вызов без значения
515 Объявляет — const uint64 SourceId = Entry->GetEntryID();
516 Объявляет — const bool bPlotIsEnabled = GetIsPlotEnabledForEntry(*Entry);
518 Если (SourceId == INDEX_NONE || !bPlotIsEnabled)
520   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
522     Вызывает CollectDataRecursive(ChildEntry, SelectedEntries, bOutHasNewMetadata)
525   Завершает вызов без значения
529 Перебор — for (const auto& [ColumnName, DataMap] : PlotWidgetCurveIdToPointDataMapPerColumn)
532   Объявляет — TArray<FPlotCurvePoint>* DataPoints = DataMap->Find(SourceId);
534   Если (DataPoints == nullptr)
536     Записывает в DataPoints значение &DataMap->Add(SourceId)
538     Объявляет — TSharedPtr<FLatestTimestampPerCurveMap>* LatestTimestamp = ColumnNameToLatestTimestamp.Find(ColumnName);
539     Если (LatestTimestamp && LatestTimestamp->IsValid() && !(*LatestTimestamp)->Contains(SourceId))
541       Вызывает (*LatestTimestamp)->Add(SourceId)
544   Иначе
544     Если (GameState == EGameState::ControlledByTimemarker)
546       Вызывает DataPoints->Empty(DataPoints->Num())
549   Объявляет — auto DataFunc = GetPlotColumnDataFunc(ColumnName);
550   Если (!DataFunc.IsSet())
552     Переходит к следующей итерации — continue;
555   Объявляет — const ::Audio::TCircularAudioBuffer<FDataPoint>& TimeStampedValues = (DataFunc)(*Entry);
557   Объявляет — const ::Audio::DisjointedArrayView<const FDataPoint> TimeStampedValuesDisjointedArrayView = TimeStampedValues.PeekInPlace(TimeStampedValues.Num());
559   Объявляет — const TFunction<float(const float)> UnitConversionFunc = GetPlotColumnUnitConversionFunc(ColumnName);
561   Перебор — for (const auto& [Timestamp, Value] : TimeStampedValuesDisjointedArrayView.FirstBuffer)
563     Объявляет — TSharedPtr<FLatestTimestampPerCurveMap>* LatestTimestampMap = ColumnNameToLatestTimestamp.Find(ColumnName);
564     Если (LatestTimestampMap && LatestTimestampMap->IsValid())
566       Объявляет — double* LatestColumnTimestep = (*LatestTimestampMap)->Find(SourceId);
567       Если (LatestColumnTimestep)
569         Если (DataPoints->IsEmpty())
571           Записывает в *LatestColumnTimestep значение Timestamp
573         Иначе
573           Если (Timestamp <= *LatestColumnTimestep)
575             Переходит к следующей итерации — continue;
577           Иначе
579             Записывает в *LatestColumnTimestep значение Timestamp
584     Если (GameState != EGameState::ControlledByTimemarker && GameState != EGameState::Paused)
586       Записывает в CurrentTimestamp значение FMath::Max(CurrentTimestamp, Timestamp)
589     Ветка препроцессора — #if WITH_EDITOR
590       Объявляет — const double DataPointTime = Timestamp - BeginTimestamp;
591       Ветка препроцессора — #else
592         Объявляет — const double DataPointTime = Timestamp;
595     Если (DataPointTime >= 0.0)
597       Вызывает DataPoints->Emplace(DataPointTime, UnitConversionFunc.IsSet() ? UnitConversionFunc(Value) : Value)
603 Если (SAudioCurveView::FCurveMetadata* MetaData = PlotWidgetMetadataPerCurve->Find(SourceId))
605   Объявляет — const FLinearColor EntryColor = Entry->GetEntryColor();
606   Если (MetaData->CurveColor.A > 0.0f && MetaData->CurveColor != EntryColor)
608     Вызывает Entry->SetEntryColor(MetaData->CurveColor)
611   Объявляет — const bool bPlotWasSelected = MetaData->PlotThickness != DefaultPlotThickness;
612   Если (bPlotWasSelected != SelectedEntries.Contains(Entry))
614     Записывает в MetaData->PlotThickness значение !bPlotWasSelected ? SelectedPlotThickness : DefaultPlotThickness
615     Записывает в bOutHasNewMetadata значение true
618 Иначе
620   Объявляет — FPlotCurveMetadata& NewMetadata = PlotWidgetMetadataPerCurve->Add(SourceId);
621   Записывает в NewMetadata.CurveColor значение Entry->GetEntryColor()
622   Записывает в NewMetadata.DisplayName значение Entry->GetDisplayName()
623   Записывает в NewMetadata.PlotThickness значение SelectedEntries.Contains(Entry) ? SelectedPlotThickness : DefaultPlotThickness
624   Записывает в bOutHasNewMetadata значение true
627 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
629   Вызывает CollectDataRecursive(ChildEntry, SelectedEntries, bOutHasNewMetadata)
```

<a id="sym-101044"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlot

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 633 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlot()
```

AST · строки 633–658

```
635 Объявляет — const TSharedPtr<FPointDataPerCurveMap>* const DataMap = PlotWidgetCurveIdToPointDataMapPerColumn.Find(SelectedPlotColumnName);
636 Если (!DataMap || !DataMap->IsValid())
638   Вызывает ensureMsgf(false, TEXT("Invalid FPointDataPerCurveMap in FSoundPlotsWidgetView::UpdatePlot"))
639   Завершает вызов без значения
642 Объявляет — const FNumberFormattingOptions* const PlotColumnNumberFormat = GetPlotColumnNumberFormat(SelectedPlotColumnName);
643 Если (!PlotColumnNumberFormat)
645   Вызывает ensureMsgf(false, TEXT("Invalid FNumberFormattingOptions in FSoundPlotsWidgetView::UpdatePlot"))
646   Завершает вызов без значения
649 Если (!PlotWidget.IsValid())
651   Вызывает ensureMsgf(false, TEXT("Invalid SAudioCurveView in FSoundPlotsWidgetView::UpdatePlot"))
652   Завершает вызов без значения
655 Вызывает PlotWidget->SetCurvesPointData(*DataMap)
656 Вызывает PlotWidget->SetYValueFormattingOptions(*PlotColumnNumberFormat)
657 Вызывает PlotWidget->SetYAxisRange(GetPlotColumnCustomizedOrDefaultYRange(SelectedPlotColumnName))
```

<a id="sym-101045"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ResetPlots

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 660 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ResetPlots()
```

AST · строки 660–679

```
662 Перебор — for (const auto& [ColumnName, PointDataPerCurveMap] : PlotWidgetCurveIdToPointDataMapPerColumn)
664   Вызывает PointDataPerCurveMap->Empty()
667 Перебор — for (auto& [ColumnName, LatestTimestampsPerPlot] : ColumnNameToLatestTimestamp)
669   Вызывает LatestTimestampsPerPlot->Empty()
672 Если (PlotWidgetMetadataPerCurve.IsValid())
674   Вызывает PlotWidgetMetadataPerCurve->Empty()
677 Записывает в BeginTimestamp значение TNumericLimits<double>::Max()
678 Записывает в CurrentTimestamp значение TNumericLimits<double>::Lowest()
```

<a id="sym-101046"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibilityRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 681 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibilityRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 681–697

```
683 Если (!Entry.IsValid())
685   Завершает вызов без значения
688 Если (FPlotCurveMetadata* PlotMetaData = PlotWidgetMetadataPerCurve->Find(Entry->GetEntryID()))
690   Записывает в PlotMetaData->CurveColor.A значение GetIsPlotEnabledForEntry(*Entry) ? 1.0f : 0.0f
693 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : Entry->Children)
695   Вызывает UpdatePlotVisibilityRecursive(Child)
```

<a id="sym-101047"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDataFunc

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 699 · function

```
const TFunction<const::Audio::TCircularAudioBuffer<FDataPoint> & (const IDashboardDataTreeViewEntry & InData)> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDataFunc(const FName & ColumnName)
```

AST · строки 699–702

```
701 Возвращает ColumnInfo.Find(ColumnName)->DataFunc
```

<a id="sym-101048"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUnitConversionFunc

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 704 · function

```
const TFunction<float (const float)> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUnitConversionFunc(const FName & ColumnName)
```

AST · строки 704–707

```
706 Возвращает ColumnInfo.Find(ColumnName)->UnitConversionFunc
```

<a id="sym-101049"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnNumberFormat

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 709 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnNumberFormat(const FName & ColumnName)
```

AST · строки 709–719

```
711 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
713   Если (PlotColumnInfo->GetFormatOptionsFunc.IsSet())
715     Возвращает PlotColumnInfo->GetFormatOptionsFunc()
718 Возвращает nullptr
```

<a id="sym-101050"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedOrDefaultYRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 721 · function

```
FFloatInterval UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedOrDefaultYRange(const FName & ColumnName)
```

AST · строки 721–729

```
724 Объявляет — const float DefaultMin = GetPlotColumnYRangeFloatMetaData(ColumnName, TEXT("UIMin")).Get(0.0f);
725 Объявляет — const float DefaultMax = GetPlotColumnYRangeFloatMetaData(ColumnName, TEXT("UIMax")).Get(1.0f);
728 Возвращает GetPlotColumnCustomizedYRange(ColumnName).Get({ DefaultMin, DefaultMax })
```

<a id="sym-101051"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 731 · function

```
const FText UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDisplayName(const FName & ColumnName)
```

AST · строки 731–738

```
733 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
735   Возвращает PlotColumnInfo->ColumnDisplayName
737 Возвращает FText::GetEmpty()
```

<a id="sym-101052"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetAdditionalTooltipText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 740 · function

```
FText UE::Audio::Insights::FSoundPlotsWidgetView::GetAdditionalTooltipText() const
```

AST · строки 740–749

```
742 Объявляет — FAudioInsightsModule& AudioInsightsModule = UE::Audio::Insights::FAudioInsightsModule::GetChecked();
743 Если (AudioInsightsModule.GetTimingViewExtender().GetMessageCacheAndProcessingStatus() != ECacheAndProcess::Latest)
745   Возвращает LOCTEXT("SoundPlotsWidgetView_ResetTimeControlMethod", "Audio Insights has been paused. Press Esc to resume.")
748 Возвращает LOCTEXT("SoundPlotsWidgetView_InspectTimestampHint", "Left Click to inspect timestamp.")
```

<a id="sym-101053"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnYRangeFloatMetaData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 751 · function

```
TOptional<float> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnYRangeFloatMetaData(const FName & ColumnName,const FName & MetaDataKey)
```

AST · строки 751–767

```
753 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
755   Если (PlotColumnInfo->GetYRangePropertyFunc.IsSet())
757     Если (const FProperty* YRangeProperty = PlotColumnInfo->GetYRangePropertyFunc())
759       Если (YRangeProperty->HasMetaData(MetaDataKey))
761         Возвращает YRangeProperty->GetFloatMetaData(MetaDataKey)
766 Возвращает NullOpt
```

<a id="sym-101054"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedYRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 769 · function

```
TOptional<FFloatInterval> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedYRange(const FName & ColumnName)
```

AST · строки 769–779

```
771 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
773   Если (PlotColumnInfo->GetCustomYRangeFunc.IsSet() && GetPlotColumnUseCustomYRange(ColumnName))
775     Возвращает PlotColumnInfo->GetCustomYRangeFunc()
778 Возвращает NullOpt
```

<a id="sym-101055"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUseCustomYRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 781 · function

```
bool UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUseCustomYRange(const FName & ColumnName)
```

AST · строки 781–788

```
783 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
785   Возвращает (PlotColumnInfo->GetUseCustomYRangeFunc.IsSet() && PlotColumnInfo->GetUseCustomYRangeFunc())
787 Возвращает true
```

<a id="sym-101056"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnUseCustomYRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 790 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnUseCustomYRange(const FName & ColumnName,bool bUseCustomYRange)
```

AST · строки 790–799

```
792 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
794   Если (PlotColumnInfo->SetUseCustomYRangeFunc.IsSet())
796     Вызывает PlotColumnInfo->SetUseCustomYRangeFunc(bUseCustomYRange)
```

<a id="sym-101057"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMin

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 801 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMin(const FName & ColumnName,float Value,TOptional<ETextCommit::Type> CommitType)
```

AST · строки 801–812

```
803 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
805   Если (PlotColumnInfo->SetCustomYRangeFunc.IsSet() && PlotColumnInfo->GetCustomYRangeFunc.IsSet())
807     Объявляет — FFloatInterval Range = PlotColumnInfo->GetCustomYRangeFunc();
808     Записывает в Range.Min значение Value
809     Вызывает PlotColumnInfo->SetCustomYRangeFunc(Range, CommitType)
```

<a id="sym-101058"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMax

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 814 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMax(const FName & ColumnName,float Value,TOptional<ETextCommit::Type> CommitType)
```

AST · строки 814–825

```
816 Если (const FSoundPlotsWidgetView::FPlotColumnInfo* PlotColumnInfo = ColumnInfo.Find(ColumnName))
818   Если (PlotColumnInfo->SetCustomYRangeFunc.IsSet() && PlotColumnInfo->GetCustomYRangeFunc.IsSet())
820     Объявляет — FFloatInterval Range = PlotColumnInfo->GetCustomYRangeFunc();
821     Записывает в Range.Max значение Value
822     Вызывает PlotColumnInfo->SetCustomYRangeFunc(Range, CommitType)
```

<a id="sym-101059"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetTimestampFromCurveView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 827 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetTimestampFromCurveView(const double Timestamp)
```

AST · строки 827–840

```
830 Ветка препроцессора — #if WITH_EDITOR
831   Объявляет — const double AbsoluteTimestamp = Timestamp + BeginTimestamp;
832   Объявляет — const TRange<double> AbsolutePlottingRange = TRange<double>(CurrentRange.GetLowerBoundValue() + BeginTimestamp, CurrentRange.GetUpperBoundValue() + BeginTimestamp);
833   Ветка препроцессора — #else
834     Объявляет — const double AbsoluteTimestamp = Timestamp;
835     Объявляет — const TRange<double> AbsolutePlottingRange = CurrentRange;
838 Объявляет — FAudioInsightsModule& AudioInsightsModule = UE::Audio::Insights::FAudioInsightsModule::GetChecked();
839 Вызывает AudioInsightsModule.GetTimingViewExtender().PauseTimeMarker(AbsoluteTimestamp, ESystemControllingTimeMarker::PlotsWidget, AbsolutePlottingRange)
```

<a id="sym-101060"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetViewRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 842 · function

```
TRange<double> UE::Audio::Insights::FSoundPlotsWidgetView::GetViewRange()
```

AST · строки 842–903

```
844 Объявляет — const FAudioInsightsModule& AudioInsightsModule = UE::Audio::Insights::FAudioInsightsModule::GetChecked();
845 Объявляет — TOptional<ESystemControllingTimeMarker> ControllingSystem = AudioInsightsModule.GetTimingViewExtender().TryGetSystemControllingTimeMarker();
846 Если (ControllingSystem.IsSet() && ControllingSystem.GetValue() == ESystemControllingTimeMarker::PlotsWidget)
848   Возвращает CurrentRange
851 Если (BeginTimestamp == TNumericLimits<double>::Max())
853   Возвращает TRange<double>(0, FAudioInsightsTimingViewExtender::MaxPlottingHistorySeconds)
856 Объявляет — double RangeUpperBound = 0.0;
858 Ветка препроцессора — #if WITH_EDITOR
859   Объявляет — const bool bAnyMessageReceived = CurrentTimestamp != TNumericLimits<double>::Lowest();
860   Если (!bAnyMessageReceived && !bIsTraceActive)
862     Возвращает CurrentRange
865   Объявляет — const double CurrentTime = FPlatformTime::Seconds() - GStartTime;
867   Объявляет — double TimestampsDiff = 0.0;
869   Если (GameState != EGameState::Paused && GameState != EGameState::ControlledByTimemarker && bAnyMessageReceived)
871     Объявляет — const double RelativeCurrentTime = CurrentTime - BeginTimestamp;
872     Записывает в TimestampsDiff значение RelativeCurrentTime - (CurrentTimestamp - BeginTimestamp)
875   Объявляет — const double FinalCurrentTime = bAnyMessageReceived ? CurrentTimestamp : CurrentTime;
877   Объявляет — constexpr double RangeAlignmentOffset = 0.2;
878   Записывает в RangeUpperBound значение FinalCurrentTime - BeginTimestamp + TimestampsDiff - RangeAlignmentOffset
879   Ветка препроцессора — #else
880     Если (GameState == EGameState::ControlledByTimemarker || !IAudioInsightsModule::IsLiveSession())
882       Записывает в CurrentRange значение TRange<double>(CurrentTimestamp - FAudioInsightsTimingViewExtender::MaxPlottingHistorySeconds, CurrentTimestamp)
883       Возвращает CurrentRange
885     Иначе
887       Объявляет — const double CurrentTime = FPlatformTime::Seconds();
888       Объявляет — const double DeltaTime = CurrentTime - PreviousTime;
890       Записывает в PreviousTime значение CurrentTime
892       Объявляет — const double TraceCurrentDurationSeconds = FAudioInsightsModule::GetChecked().GetTimingViewExtender().GetCurrentTraceDurationSeconds();
894       Записывает в CurrentRangeUpperBound значение FMath::FInterpTo(CurrentRangeUpperBound, TraceCurrentDurationSeconds, DeltaTime, 1.0)
896       Объявляет — constexpr double RangeAlignmentOffset = 0.9;
897       Записывает в RangeUpperBound значение CurrentRangeUpperBound + RangeAlignmentOffset
901 Записывает в CurrentRange значение TRange<double>(RangeUpperBound - FAudioInsightsTimingViewExtender::MaxPlottingHistorySeconds, RangeUpperBound)
902 Возвращает CurrentRange
```

<a id="sym-101061"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetIsPlotEnabledForEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 905 · function

```
bool UE::Audio::Insights::FSoundPlotsWidgetView::GetIsPlotEnabledForEntry(const IDashboardDataTreeViewEntry & InEntry) const
```

AST · строки 905–908

```
907 Возвращает IsPlotEnabledForEntryFunc.IsSet() && IsPlotEnabledForEntryFunc(InEntry)
```

<a id="sym-101062"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 26 · function

```
const FSubmixDashboardEntry & UE::Audio::Insights::FSubmixDashboardViewFactoryPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 26–29

```
28 Возвращает static_cast<const FSubmixDashboardEntry&>(InData)
```

<a id="sym-101063"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::FSubmixDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 34 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::FSubmixDashboardViewFactory()
```

AST · строки 34–55

```
36 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
38 Записывает в SubmixProvider значение MakeShared<FSubmixTraceProvider>()
40 Вызывает AudioInsightsTraceModule.AddTraceProvider(SubmixProvider)
42 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { SubmixProvider }
47 Записывает в SortByColumn значение "Name"
48 Записывает в SortMode значение EColumnSortMode::Ascending
50 Вызывает SubmixProvider->OnSubmixAdded.BindRaw(this, &FSubmixDashboardViewFactory::HandleOnSubmixAdded)
51 Вызывает SubmixProvider->OnSubmixRemoved.BindRaw(this, &FSubmixDashboardViewFactory::HandleOnSubmixRemoved)
52 Вызывает SubmixProvider->OnSubmixLoaded.BindRaw(this, &FSubmixDashboardViewFactory::HandleOnSubmixLoaded)
53 Вызывает SubmixProvider->OnSubmixListUpdated.BindRaw(this, &FSubmixDashboardViewFactory::RequestListRefresh)
54 Вызывает SubmixProvider->OnTimeMarkerUpdated.BindRaw(this, &FSubmixDashboardViewFactory::HandleOnTimeMarkerUpdated)
```

<a id="sym-101064"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::~FSubmixDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 57 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::~FSubmixDashboardViewFactory()
```

AST · строки 57–64

```
59 Вызывает SubmixProvider->OnSubmixAdded.Unbind()
60 Вызывает SubmixProvider->OnSubmixRemoved.Unbind()
61 Вызывает SubmixProvider->OnSubmixLoaded.Unbind()
62 Вызывает SubmixProvider->OnSubmixListUpdated.Unbind()
63 Вызывает SubmixProvider->OnTimeMarkerUpdated.Unbind()
```

<a id="sym-101065"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 66 · function

```
FName UE::Audio::Insights::FSubmixDashboardViewFactory::GetName() const
```

AST · строки 66–69

```
68 Возвращает "Submix"
```

<a id="sym-101066"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 71 · function

```
FText UE::Audio::Insights::FSubmixDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_Submix_DisplayName", "Submixes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("AudioDashboard_Submix_DisplayName", "Submixes")
```

<a id="sym-101067"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 76 · function

```
FSlateIcon UE::Audio::Insights::FSubmixDashboardViewFactory::GetIcon() const
```

AST · строки 76–79

```
78 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Submix")
```

<a id="sym-101068"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 81 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FSubmixDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 81–84

```
83 Возвращает EDefaultDashboardTabStack::Analysis
```

<a id="sym-101069"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 86 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & InColumnName)
```

AST · строки 86–229

```
88 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
90 Если (InColumnName == "Active")
92   Объявляет — static const FLinearColor DarkGreen(0.027f, 0.541f, 0.22f);
93   Объявляет — static const float Radius = 4.0f;
94   Объявляет — static const FVector2f Size(7.0f, 7.0f);
95   Объявляет — static const FSlateRoundedBoxBrush GreenRoundedBrush(DarkGreen, Radius, Size);
97   Возвращает SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) .Padding(6.0f) .Visibility_Lambda([InRowData]() { const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(InRowData.Get()); return SubmixDashboardEntry.bHasActivity ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SImage) .Image(&GreenRoundedBrush) ]
110 Иначе
110   Если (InColumnName == "Name")
112     Объявляет — const FColumnData& ColumnData = GetColumns()[InColumnName];
113     Объявляет — const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get());
115     Если (ValueText.IsEmpty())
117       Возвращает SNullWidget::NullWidget
120     Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*InRowData);
122     Если (ShouldUpdateAudioMeter(SubmixDashboardEntry) && !SubmixDashboardEntry.AudioMeterInfo->EnvelopeValues.IsEmpty())
124       Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName())
127     Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsEnabled_Lambda([this, InRowData]() { #if WITH_EDITOR return SubmixProvider && SubmixProvider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest; #else return IAudioInsightsModule::IsLiveSession(); #endif // WITH_EDITOR }) .IsChecked_Lambda([this, InRowData]() { const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*InRowData); if (CheckedSubmixes.Contains(SubmixDashboardEntry.SubmixId)) { return ECheckBoxState::Checked; } #if !WITH_EDITOR if (!IAudioInsightsModule::IsLiveSession()) { return SubmixDashboardEntry.bEnvelopeFollowerEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } #endif // !WITH_EDITOR return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InRowData](ECheckBoxState NewState) { const bool bIsChecked = NewState == ECheckBoxState::Checked; // When the clicked row is part of the current multi-selection, the new state propagates to // every selected row (bulk-enable after Shift+Click). Otherwise it only affects the clicked row. TArray<TSharedPtr<IDashboardDataViewEntry>> EntriesToToggle; if (FilteredEntriesListView.IsValid()) { const TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems(); if (SelectedItems.Contains(InRowData.ToSharedPtr())) { EntriesToToggle = SelectedItems; } } // Clicked row is not part of the current selection: toggle only that one row. if (EntriesToToggle.IsEmpty()) { EntriesToToggle.Emplace(InRowData.ToSharedPtr()); } for (const TSharedPtr<IDashboardDataViewEntry>& Entry : EntriesToToggle) { if (Entry.IsValid()) { const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry); SetSubmixEnvelopeFollowerEnabled(SubmixDashboardEntry, bIsChecked); } } }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(5.0f) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(ValueText) .ToolTipText(ValueText) .OnDoubleClicked_Lambda([this, InRowData](const FGeometry& MyGeometry, const FPointerEvent& PointerEvent) { #if WITH_EDITOR if (GEditor) { const TSharedPtr<IObjectDashboardEntry> ObjectData = StaticCastSharedPtr<IObjectDashboardEntry>(InRowData.ToSharedPtr()); if (ObjectData.IsValid()) { const TObjectPtr<UObject> Object = ObjectData->GetObject(); if (Object && Object->IsAsset()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object); return FReply::Handled(); } } } #endif // WITH_EDITOR return FReply::Unhandled(); }) ]
228 Возвращает SNullWidget::NullWidget
```

<a id="sym-101070"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 101 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150102()
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [InRowData]
102 Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(InRowData.Get());
103 Возвращает SubmixDashboardEntry.bHasActivity ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-101071"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 134 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150202()
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [this, InRowData]
135 Ветка препроцессора — #if WITH_EDITOR
136   Возвращает SubmixProvider && SubmixProvider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest
137   Ветка препроцессора — #else
138     Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-101072"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 142 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150302()
```

Лямбда AST · строки 142–158

```
141 Захват лямбды — [this, InRowData]
143 Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*InRowData);
145 Если (CheckedSubmixes.Contains(SubmixDashboardEntry.SubmixId))
147   Возвращает ECheckBoxState::Checked
150 Ветка препроцессора — #if !WITH_EDITOR
151   Если (!IAudioInsightsModule::IsLiveSession())
153     Возвращает SubmixDashboardEntry.bEnvelopeFollowerEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
157 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-101073"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 160 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150402(ECheckBoxState NewState)
```

Лямбда AST · строки 160–191

```
159 Захват лямбды — [this, InRowData]
161 Объявляет — const bool bIsChecked = NewState == ECheckBoxState::Checked;
165 Объявляет — TArray<TSharedPtr<IDashboardDataViewEntry>> EntriesToToggle;
167 Если (FilteredEntriesListView.IsValid())
169   Объявляет — const TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
171   Если (SelectedItems.Contains(InRowData.ToSharedPtr()))
173     Записывает в EntriesToToggle значение SelectedItems
178 Если (EntriesToToggle.IsEmpty())
180   Вызывает EntriesToToggle.Emplace(InRowData.ToSharedPtr())
183 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : EntriesToToggle)
185   Если (Entry.IsValid())
187     Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
188     Вызывает SetSubmixEnvelopeFollowerEnabled(SubmixDashboardEntry, bIsChecked)
```

<a id="sym-101074"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 206 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn::__anon59cee8150502(const FGeometry& MyGeometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 206–224

```
205 Захват лямбды — [this, InRowData]
207 Ветка препроцессора — #if WITH_EDITOR
208   Если (GEditor)
210     Объявляет — const TSharedPtr<IObjectDashboardEntry> ObjectData = StaticCastSharedPtr<IObjectDashboardEntry>(InRowData.ToSharedPtr());
211     Если (ObjectData.IsValid())
213       Объявляет — const TObjectPtr<UObject> Object = ObjectData->GetObject();
214       Если (Object && Object->IsAsset())
216         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
217         Возвращает FReply::Handled()
223 Возвращает FReply::Unhandled()
```

<a id="sym-101075"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 231 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

AST · строки 231–257

```
233 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
235 Вызывает FTraceTableDashboardViewFactory::FilterEntries<FSubmixTraceProvider>([&FilterString](const IDashboardDataViewEntry& Entry) { const FSubmixDashboardEntry& SubmixEntry = static_cast<const FSubmixDashboardEntry&>(Entry); return SubmixEntry.GetDisplayName().ToString().Contains(FilterString); })
242 Если (bShouldRebuildAudioMeters)
244   Вызывает RebuildAudioMeters()
245   Записывает в bShouldRebuildAudioMeters значение false
247 Иначе
247   Если (bListRefreshed)
249     Вызывает UpdateAudioMeters()
250     Записывает в bListRefreshed значение false
252   Иначе
252     Если (bShouldReactivateAudioMeters)
254       Вызывает ReactivateAudioMeters()
255       Записывает в bShouldReactivateAudioMeters значение false
```

<a id="sym-101076"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries::__anon59cee8150602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 236 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries::__anon59cee8150602(const IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 236–240

```
235 Захват лямбды — [&FilterString]
237 Объявляет — const FSubmixDashboardEntry& SubmixEntry = static_cast<const FSubmixDashboardEntry&>(Entry);
239 Возвращает SubmixEntry.GetDisplayName().ToString().Contains(FilterString)
```

<a id="sym-101077"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 259 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSubmixDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST с фрагментами · строки 259–282

```
261 Если (!DashboardWidget.IsValid())
263   Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
264   Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimeControlMethodReset.AddSP(this, &FSubmixDashboardViewFactory::HandleOnTimeControlMethodReset)
266   Записывает в DashboardWidget значение FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs)
268 Ветка препроцессора — #if WITH_EDITOR
269   Операция — else { if (SubmixProvider.IsValid()) { SubmixProvider->RequestEntriesUpdate(); } }
279 Вызывает UpdateAudioMeters()
281 Возвращает DashboardWidget->AsShared()
```

<a id="sym-101078"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SendSubmixEnvelopeFollowerCVar

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 284 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::SendSubmixEnvelopeFollowerCVar(const bool bEnableEnvelopeFollower,const FSubmixDashboardEntry & SubmixDashboardEntry)
```

AST · строки 284–307

```
286 Ветка препроцессора — #if !WITH_EDITOR
287   Если (SubmixDashboardEntry.IsMainSubmix() && !bEnableEnvelopeFollower)
290     Завершает вызов без значения
294 Объявляет — const FString InSubmixName = SubmixDashboardEntry.GetDisplayName().ToString();
295 Ветка препроцессора — #if WITH_EDITOR
296   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
297   Ветка препроцессора — #else
298     Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
301 Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
303 Объявляет — const FString SubmixCommandStr = FString::Printf(TEXT("au.%sSubmixEnvelopeFollower_AD%d %s"), bEnableEnvelopeFollower ? TEXT("Start") : TEXT("Stop"), AudioDeviceId, *InSubmixName);
305 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
306 Вызывает AudioInsightsTraceModule.ExecuteConsoleCommand(SubmixCommandStr)
```

<a id="sym-101079"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SetSubmixEnvelopeFollowerEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 309 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::SetSubmixEnvelopeFollowerEnabled(const FSubmixDashboardEntry & InSubmixDashboardEntry,const bool bInEnabled)
```

AST · строки 309–325

```
311 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
313 Вызывает SendSubmixEnvelopeFollowerCVar(bInEnabled, InSubmixDashboardEntry)
315 Если (bInEnabled)
317   Вызывает CheckedSubmixes.Emplace(InSubmixDashboardEntry.SubmixId)
318   Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(InSubmixDashboardEntry.SubmixId, InSubmixDashboardEntry.AudioMeterInfo, InSubmixDashboardEntry.GetDisplayName(), SubmixMeterTextColor)
320 Иначе
322   Вызывает CheckedSubmixes.Remove(InSubmixDashboardEntry.SubmixId)
323   Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(InSubmixDashboardEntry.SubmixId)
```

<a id="sym-101080"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 327 · function

```
const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 327–363

```
329 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
331 Объявляет — auto CreateColumnData = []() { return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "Active", { LOCTEXT("SubmixDashboard_ActiveDisplayName", "Active"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, nullptr /* GetIconName */, false, /* bDefaultHidden */ 0.08f, /* FillWidth */ EHorizontalAlignment::HAlign_Center } }, { "Name", { LOCTEXT("SubmixDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr /* GetIconName */, false, /* bDefaultHidden */ 0.92f, /* FillWidth */ EHorizontalAlignment::HAlign_Left } } }; };
360 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
362 Возвращает ColumnData
```

<a id="sym-101081"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 332 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702()
```

Лямбда AST · строки 332–358

```
331 Захват лямбды — []
333 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "Active", { LOCTEXT("SubmixDashboard_ActiveDisplayName", "Active"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, nullptr /* GetIconName */, false, /* bDefaultHidden */ 0.08f, /* FillWidth */ EHorizontalAlignment::HAlign_Center } }, { "Name", { LOCTEXT("SubmixDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr /* GetIconName */, false, /* bDefaultHidden */ 0.92f, /* FillWidth */ EHorizontalAlignment::HAlign_Left } } }
```

<a id="sym-101082"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702::__anon59cee8150802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 339 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702::__anon59cee8150802(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — []
339 Возвращает FText::GetEmpty()
```

<a id="sym-101083"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702::__anon59cee8150902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 350 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns::__anon59cee8150702::__anon59cee8150902(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — []
350 Возвращает CastEntry(InData).GetDisplayName()
```

<a id="sym-101084"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 365 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable()
```

AST · строки 365–415

```
367 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
369 Если (SortByColumn == "Active")
371   Если (SortMode == EColumnSortMode::Ascending)
373     Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FSubmixDashboardEntry& AData = CastEntry(*A.Get()); const FSubmixDashboardEntry& BData = CastEntry(*B.Get()); return !AData.bHasActivity && BData.bHasActivity; })
381   Иначе
381     Если (SortMode == EColumnSortMode::Descending)
383       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FSubmixDashboardEntry& AData = CastEntry(*A.Get()); const FSubmixDashboardEntry& BData = CastEntry(*B.Get()); return !BData.bHasActivity && AData.bHasActivity; })
392 Иначе
392   Если (SortByColumn == "Name")
394     Если (SortMode == EColumnSortMode::Ascending)
396       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FSubmixDashboardEntry& AData = CastEntry(*A.Get()); const FSubmixDashboardEntry& BData = CastEntry(*B.Get()); return AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0; })
404     Иначе
404       Если (SortMode == EColumnSortMode::Descending)
406         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FSubmixDashboardEntry& AData = CastEntry(*A.Get()); const FSubmixDashboardEntry& BData = CastEntry(*B.Get()); return BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0; })
```

<a id="sym-101085"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 374 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150a02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 374–379

```
373 Захват лямбды — []
375 Объявляет — const FSubmixDashboardEntry& AData = CastEntry(*A.Get());
376 Объявляет — const FSubmixDashboardEntry& BData = CastEntry(*B.Get());
378 Возвращает !AData.bHasActivity && BData.bHasActivity
```

<a id="sym-101086"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 384 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150b02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 384–389

```
383 Захват лямбды — []
385 Объявляет — const FSubmixDashboardEntry& AData = CastEntry(*A.Get());
386 Объявляет — const FSubmixDashboardEntry& BData = CastEntry(*B.Get());
388 Возвращает !BData.bHasActivity && AData.bHasActivity
```

<a id="sym-101087"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 397 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150c02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 397–402

```
396 Захват лямбды — []
398 Объявляет — const FSubmixDashboardEntry& AData = CastEntry(*A.Get());
399 Объявляет — const FSubmixDashboardEntry& BData = CastEntry(*B.Get());
401 Возвращает AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0
```

<a id="sym-101088"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 407 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable::__anon59cee8150d02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 407–412

```
406 Захват лямбды — []
408 Объявляет — const FSubmixDashboardEntry& AData = CastEntry(*A.Get());
409 Объявляет — const FSubmixDashboardEntry& BData = CastEntry(*B.Get());
411 Возвращает BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0
```

<a id="sym-101089"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::RebuildAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 417 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::RebuildAudioMeters() const
```

AST · строки 417–439

```
419 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
421 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
423   Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
425   Если (ShouldUpdateAudioMeter(SubmixDashboardEntry))
427     Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName(), SubmixMeterTextColor)
429     Если (!SubmixDashboardEntry.AudioMeterInfo->EnvelopeValues.IsEmpty())
431       Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName())
434   Иначе
436     Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(SubmixDashboardEntry.SubmixId)
```

<a id="sym-101090"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ShouldUpdateAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 441 · function

```
bool UE::Audio::Insights::FSubmixDashboardViewFactory::ShouldUpdateAudioMeter(const FSubmixDashboardEntry & InSubmixDashboardEntry) const
```

AST · строки 441–463

```
443 Ветка препроцессора — #if WITH_EDITOR
444   Если (!SubmixProvider.IsValid())
446     Возвращает false
450 Если (CheckedSubmixes.Contains(InSubmixDashboardEntry.SubmixId))
452   Возвращает true
455 Ветка препроцессора — #if !WITH_EDITOR
456   Если (!IAudioInsightsModule::IsLiveSession())
458     Возвращает InSubmixDashboardEntry.bEnvelopeFollowerEnabled
462 Возвращает false
```

<a id="sym-101091"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::UpdateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 465 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::UpdateAudioMeters() const
```

AST · строки 465–479

```
467 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
469 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
471   Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
473   Если (CheckedSubmixes.Find(SubmixDashboardEntry.SubmixId) != nullptr)
475     Вызывает SendSubmixEnvelopeFollowerCVar(true, SubmixDashboardEntry)
476     Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName())
```

<a id="sym-101092"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 481 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixAdded(const uint32 InSubmixId)
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает RequestListRefresh()
```

<a id="sym-101093"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 486 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved(const uint32 InSubmixId)
```

AST · строки 486–507

```
488 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
490 Объявляет — const TSharedPtr<IDashboardDataViewEntry>* FoundEntry = DataViewEntries.FindByPredicate([&InSubmixId](const TSharedPtr<IDashboardDataViewEntry>& Entry) { const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry); return SubmixDashboardEntry.SubmixId == InSubmixId; });
497 Если (FoundEntry)
499   Объявляет — const TSharedPtr<IDashboardDataViewEntry> Entry = *FoundEntry;
500   Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
502   Вызывает SendSubmixEnvelopeFollowerCVar(false, SubmixDashboardEntry)
505 Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(InSubmixId)
506 Вызывает RequestListRefresh()
```

<a id="sym-101094"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved::__anon59cee8150e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 491 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved::__anon59cee8150e02(const TSharedPtr<IDashboardDataViewEntry>& Entry)
```

Лямбда AST · строки 491–495

```
490 Захват лямбды — [&InSubmixId]
492 Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
494 Возвращает SubmixDashboardEntry.SubmixId == InSubmixId
```

<a id="sym-101095"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 509 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters()
```

AST · строки 509–534

```
511 Объявляет — using namespace FSubmixDashboardViewFactoryPrivate;
513 Цикл — for (auto It = PendingToReactivateSubmixIds.CreateIterator(); It; ++It)
515   Объявляет — const TSharedPtr<IDashboardDataViewEntry>* FoundEntry = DataViewEntries.FindByPredicate([&InSubmixId = *It](const TSharedPtr<IDashboardDataViewEntry>& Entry) { const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry); return SubmixDashboardEntry.SubmixId == InSubmixId; });
522   Если (FoundEntry)
524     Объявляет — const TSharedPtr<IDashboardDataViewEntry> Entry = *FoundEntry;
525     Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
527     Вызывает SendSubmixEnvelopeFollowerCVar(true, SubmixDashboardEntry)
528     Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName(), SubmixMeterTextColor)
529     Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(SubmixDashboardEntry.SubmixId, SubmixDashboardEntry.AudioMeterInfo, SubmixDashboardEntry.GetDisplayName())
531     Вызывает It.RemoveCurrent()
```

<a id="sym-101096"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters::__anon59cee8150f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 516 · function

```
UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters::__anon59cee8150f02(const TSharedPtr<IDashboardDataViewEntry>& Entry)
```

Лямбда AST · строки 516–520

```
515 Захват лямбды — [&InSubmixId = *It]
517 Объявляет — const FSubmixDashboardEntry& SubmixDashboardEntry = CastEntry(*Entry);
519 Возвращает SubmixDashboardEntry.SubmixId == InSubmixId
```

<a id="sym-101097"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixLoaded

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 536 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixLoaded(const uint32 InSubmixId)
```

AST · строки 536–543

```
538 Если (CheckedSubmixes.Contains(InSubmixId))
540   Вызывает PendingToReactivateSubmixIds.Emplace(InSubmixId)
541   Записывает в bShouldReactivateAudioMeters значение true
```

<a id="sym-101098"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeMarkerUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 545 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeMarkerUpdated()
```

Выполняет присваивание bShouldRebuildAudioMeters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 545–548

```
547 Записывает в bShouldRebuildAudioMeters значение true
```

<a id="sym-101099"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 550 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeControlMethodReset()
```

Выполняет присваивание bShouldRebuildAudioMeters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–553

```
552 Записывает в bShouldRebuildAudioMeters значение true
```

<a id="sym-101100"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::RequestListRefresh

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SubmixDashboardViewFactory.cpp, строка 555 · function

```
void UE::Audio::Insights::FSubmixDashboardViewFactory::RequestListRefresh()
```

AST · строки 555–563

```
557 Если (FilteredEntriesListView.IsValid())
559   Вызывает FilteredEntriesListView->RequestListRefresh()
562 Записывает в bListRefreshed значение true
```

<a id="sym-101101"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 28 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<IDashboardDataViewEntry> InData,TSharedRef<FTraceTableDashboardViewFactory> InFactory)
```

Границы Ctags · строки 28–36

```
30 Записывает в Data значение InData
31 Записывает в Factory значение InFactory
33 Объявляет — FSuperRowType::FArguments Args = InArgs._Style != nullptr ? FSuperRowType::FArguments().Style(InArgs._Style) : FSuperRowType::FArguments();
35 Вызывает SMultiColumnTableRow<TSharedPtr<IDashboardDataViewEntry>>::Construct(Args, InOwnerTable)
```

<a id="sym-101102"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::GenerateWidgetForColumn(const FName & Column)
```

Границы Ctags · строки 38–41

```
40 Возвращает Factory->GenerateWidgetForColumn(Data->AsShared(), Column)
```

<a id="sym-101103"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::FTraceTableDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 43 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::FTraceTableDashboardViewFactory()
```

AST · строки 43–46

```
44 Инициализирует — : FTraceDashboardViewFactoryBase()
45 Пустое тело функции.
```

<a id="sym-101104"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 48 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

AST · строки 48–116

```
50 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
51 Объявляет — const FText ValueText = ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty();
52 Объявляет — const FName IconName = ColumnData.GetIconName.IsSet() ? ColumnData.GetIconName(InRowData.Get()) : NAME_None;
54 Если (ValueText.IsEmpty() && IconName == NAME_None)
56   Возвращает SNullWidget::NullWidget
59 Возвращает SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .Padding(0.0f, 2.0f) .HAlign(ColumnData.Alignment) .AutoWidth() [ ColumnData.GetIconName.IsSet() ? SNew(SImage) .Image_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return FSlateStyle::Get().GetBrush(ColumnData.GetIconName(InRowData.Get())); }) .ColorAndOpacity_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconColor.IsSet() ? ColumnData.GetIconColor(InRowData.Get()) : FLinearColor::White; }) .ToolTipText_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconTooltip.IsSet() ? ColumnData.GetIconTooltip(InRowData.Get()) : FText::GetEmpty(); }) .Visibility_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconName(InRowData.Get()) == NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Padding(IconName != NAME_None ? 10.0f : 0.0f, 2.0f) .FillWidth(0.9f) [ ValueText.IsEmpty() ? SNew(STextBlock) .Text_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get()); return ValueText; }) .ToolTipText_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty(); }) : SNullWidget::NullWidget ]
```

<a id="sym-101105"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 71 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450102()
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this, InRowData, Column]
72 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
73 Возвращает FSlateStyle::Get().GetBrush(ColumnData.GetIconName(InRowData.Get()))
```

<a id="sym-101106"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 76 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450202()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this, InRowData, Column]
77 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
78 Возвращает ColumnData.GetIconColor.IsSet() ? ColumnData.GetIconColor(InRowData.Get()) : FLinearColor::White
```

<a id="sym-101107"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 81 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450302()
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [this, InRowData, Column]
82 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
83 Возвращает ColumnData.GetIconTooltip.IsSet() ? ColumnData.GetIconTooltip(InRowData.Get()) : FText::GetEmpty()
```

<a id="sym-101108"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 86 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450402()
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [this, InRowData, Column]
87 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
88 Возвращает ColumnData.GetIconName(InRowData.Get()) == NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-101109"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 102 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450502()
```

Лямбда AST · строки 102–107

```
101 Захват лямбды — [this, InRowData, Column]
103 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
104 Объявляет — const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get());
106 Возвращает ValueText
```

<a id="sym-101110"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 109 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450602()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [this, InRowData, Column]
110 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
111 Возвращает ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty()
```

<a id="sym-101111"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 118 · function

```
FReply UE::Audio::Insights::FTraceTableDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FReply::Unhandled()
```

<a id="sym-101112"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumnSortMode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 123 · function

```
EColumnSortMode::Type UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 123–126

```
125 Возвращает (SortByColumn == InColumnId) ? SortMode : EColumnSortMode::None
```

<a id="sym-101113"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::RequestSort

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 128 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::RequestSort()
```

AST · строки 128–136

```
130 Вызывает SortTable()
132 Если (FilteredEntriesListView.IsValid())
134   Вызывает FilteredEntriesListView->RequestListRefresh()
```

<a id="sym-101114"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnColumnSortModeChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 138 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 138–149

```
141 Если (!IsColumnSortable(InColumnId))
143   Завершает вызов без значения
146 Записывает в SortByColumn значение InColumnId
147 Записывает в SortMode значение InSortMode
148 Вызывает RequestSort()
```

<a id="sym-101115"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateHorizontalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 151 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateHorizontalScrollBox()
```

AST · строки 151–168

```
153 Если (!FilteredEntriesListView.IsValid())
155   Возвращает SNullWidget::NullWidget
158 Возвращает SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) + SScrollBox::Slot() .Padding(0) .FillSize(1.0f) .HAlign(HAlign_Fill) [ FilteredEntriesListView->AsShared() ]
```

<a id="sym-101116"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 170 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateSettingsButtonWidget()
```

AST · строки 170–198

```
173 Если (OnGetSettingsMenuContent() == SNullWidget::NullWidget)
175   Возвращает SNullWidget::NullWidget
178 Возвращает SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FTraceTableDashboardViewFactory::OnGetSettingsMenuContent) .MenuPlacement(EMenuPlacement::MenuPlacement_ComboBoxRight) .HasDownArrow(false) .ToolTipText(OnGetSettingsMenuToolTip()) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Settings")) ] ]
```

<a id="sym-101117"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 200 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 200–203

```
202 Возвращает SNullWidget::NullWidget
```

<a id="sym-101118"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 205 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-101119"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 210 · function

```
FSlateColor UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowColor(const TSharedPtr<IDashboardDataViewEntry> & InRowDataPtr)
```

AST · строки 210–213

```
212 Возвращает FSlateColor(FColor(255, 255, 255))
```

<a id="sym-101120"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 215 · function

```
TSharedRef<SHeaderRow> UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget()
```

AST · строки 215–272

```
217 Объявляет — TArray<FName> DefaultHiddenColumns;
218 Вызывает Algo::TransformIf(GetColumns(), DefaultHiddenColumns, [](const TPair<FName, FColumnData>& ColumnInfo) { return ColumnInfo.Value.bDefaultHidden; }, [](const TPair<FName, FColumnData>& ColumnInfo) { return ColumnInfo.Key; })
222 Вызывает SAssignNew(HeaderRowWidget, SHeaderRow) .CanSelectGeneratedColumn(true) // Allows for showing/hiding columns .OnHiddenColumnsListChanged(this, &FTraceTableDashboardViewFactory::OnHiddenColumnsListChanged)
231 Перебор — for (const auto& [ColumnName, ColumnData] : GetColumns())
233   Объявляет — const SHeaderRow::FColumn::FArguments ColumnArgs = SHeaderRow::Column(ColumnName) .DefaultLabel(ColumnData.DisplayName) .HAlignCell(ColumnData.Alignment) .FillWidth(ColumnData.FillWidth) .SortMode(this, &FTraceTableDashboardViewFactory::GetColumnSortMode, ColumnName) .OnSort(this, &FTraceTableDashboardViewFactory::OnColumnSortModeChanged) .HeaderContent() [ SNew(SHorizontalBox) // Icon (optional) + SHorizontalBox::Slot() .AutoWidth() .Padding(ColumnData.HeaderRowIconName != NAME_None ? 4.0f : 0.0f, 3.0f) [ ColumnData.HeaderRowIconName != NAME_None ? SNew(SImage).Image(FSlateStyle::Get().GetBrush(ColumnData.HeaderRowIconName)).ToolTipText(ColumnData.HeaderRowTooltip) : SNullWidget::NullWidget ] // Text (optional) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 3.0f) [ ColumnData.bShowDisplayName && !ColumnData.DisplayName.IsEmpty() ? SNew(STextBlock).Text(ColumnData.DisplayName).ToolTipText(ColumnData.HeaderRowTooltip) : SNullWidget::NullWidget ] ];
266   Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(ColumnArgs);
267   Записывает в NewColumn->bIsVisible значение !DefaultHiddenColumns.Contains(ColumnName)
268   Вызывает HeaderRowWidget->AddColumn(*NewColumn)
271 Возвращает HeaderRowWidget.ToSharedRef()
```

<a id="sym-101121"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget::__anon49d78a450702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 219 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget::__anon49d78a450702(const TPair<FName, FColumnData>& ColumnInfo)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — []
219 Возвращает ColumnInfo.Value.bDefaultHidden
```

<a id="sym-101122"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget::__anon49d78a450802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 220 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget::__anon49d78a450802(const TPair<FName, FColumnData>& ColumnInfo)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — []
220 Возвращает ColumnInfo.Key
```

<a id="sym-101123"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 274 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 274–370

```
276 Если (!DashboardWidget.IsValid())
278   Записывает в FilterBarButton значение CreateFilterBarButtonWidget()
280   Записывает в FilteredEntriesListView значение SNew(SScrollableListView<TSharedPtr<IDashboardDataViewEntry>>) .ListItemsSource(&DataViewEntries) .OnContextMenuOpening(this, &FTraceTableDashboardViewFactory::OnConstructContextMenu) .OnSelectionChanged(this, &FTraceTableDashboardViewFactory::OnSelectionChanged) .OnListViewScrolled(this, &FTraceTableDashboardViewFactory::OnListViewScrolled) .OnFinishedScrolling(this, &FTraceTableDashboardViewFactory::OnFinishedScrolling) .ClearSelectionOnClick(ClearSelectionOnClick()) .OnGenerateRow_Lambda([this](TSharedPtr<IDashboardDataViewEntry> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SRowWidget, OwnerTable, Item, AsShared()) .Style(GetRowStyle()); }) .HeaderRow ( MakeHeaderRowWidget() ) .SelectionMode(ESelectionMode::Multi) .OnKeyDownHandler_Lambda([this](const FGeometry& Geometry, const FKeyEvent& KeyEvent) { return OnDataRowKeyInput(Geometry, KeyEvent); })
302   Записывает в DashboardWidget значение SNew(SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) // Optional : Filters menu + SHorizontalBox::Slot() .AutoWidth() .Padding(FilterBarButton.IsValid() ? 3.0f : 0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(30.0f) [ FilterBarButton.IsValid() ? FilterBarButton.ToSharedRef() : SNullWidget::NullWidget ] ] // Search box + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(FSlateStyle::Get().GetSearchBoxMaxHeight()) .Padding(0.0f, 4.0f, 0.0f, 4.0f) [ SAssignNew(SearchBoxWidget, SSearchBox) .SelectAllTextWhenFocused(true) .HintText(LOCTEXT("TableDashboardView_SearchBoxHintText", "Filter")) .MinDesiredWidth(100) .OnTextChanged(this, &FTraceTableDashboardViewFactory::SetSearchBoxFilterText) ] ] // Optional : Active filters area + SHorizontalBox::Slot() .AutoWidth() [ CreateFilterBarWidget() ] // Empty Spacing + SHorizontalBox::Slot() .FillWidth(1.0f) // Optional : Settings button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ CreateSettingsButtonWidget() ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0, 2) [ EnableHorizontalScrollBox() ? CreateHorizontalScrollBox() : FilteredEntriesListView->AsShared() ]
369 Возвращает DashboardWidget->AsShared()
```

<a id="sym-101124"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget::__anon49d78a450902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 288 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget::__anon49d78a450902(TSharedPtr<IDashboardDataViewEntry> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 288–291

```
287 Захват лямбды — [this]
289 Возвращает SNew(SRowWidget, OwnerTable, Item, AsShared()) .Style(GetRowStyle())
```

<a id="sym-101125"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget::__anon49d78a450a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 298 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget::__anon49d78a450a02(const FGeometry& Geometry, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Возвращает OnDataRowKeyInput(Geometry, KeyEvent)
```

<a id="sym-101126"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 372 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

AST · строки 372–376

```
374 Записывает в SearchBoxFilterText значение NewText
375 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-101127"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 379 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::RefreshFilteredEntriesListView()
```

AST · строки 379–385

```
381 Если (FilteredEntriesListView.IsValid())
383   Вызывает FilteredEntriesListView->RequestListRefresh()
```

<a id="sym-101128"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 388 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw(const float DeltaTime)
```

AST · строки 388–405

```
390 Если (IsDebugDrawEnabled())
392   Если (FilteredEntriesListView.IsValid())
394     Объявляет — TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
396     Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
398       Вызывает AudioDeviceManager->IterateOverAllDevices([this, &SelectedItems, DeltaTime](::Audio::FDeviceId DeviceId, FAudioDevice* Device) { DebugDraw(DeltaTime, SelectedItems, DeviceId); })
```

<a id="sym-101129"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw::__anon49d78a450b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 399 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw::__anon49d78a450b02(::Audio::FDeviceId DeviceId, FAudioDevice* Device)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [this, &SelectedItems, DeltaTime]
400 Вызывает DebugDraw(DeltaTime, SelectedItems, DeviceId)
```

<a id="sym-101130"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetSearchFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 408 · function

```
const FText & UE::Audio::Insights::FTraceTableDashboardViewFactory::GetSearchFilterText() const
```

Границы Ctags · строки 408–411

```
410 Возвращает SearchBoxFilterText
```

<a id="sym-101131"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 413 · function

```
FText UE::Audio::Insights::FSoundAssetDashboardEntry::GetDisplayName() const
```

AST · строки 413–416

```
415 Возвращает FText::FromString(FSoftObjectPath(Name).GetAssetName())
```

<a id="sym-101132"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 418 · function

```
const UObject * UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject() const
```

AST · строки 418–421

```
420 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101133"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 423 · function

```
UObject * UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject()
```

AST · строки 423–426

```
425 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101134"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 428 · function

```
bool UE::Audio::Insights::FSoundAssetDashboardEntry::IsValid() const
```

Результат определяет оператор != для левого операнда PlayOrder и правого операнда INDEX_NONE.

AST · строки 428–431

```
430 Возвращает PlayOrder != INDEX_NONE
```

<a id="sym-101135"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 433 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

AST · строки 433–518

```
435 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
436 Объявляет — const FText ValueText = ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty();
437 Объявляет — const FName IconName = ColumnData.GetIconName.IsSet() ? ColumnData.GetIconName(InRowData.Get()) : NAME_None;
439 Если (ValueText.IsEmpty() && IconName == NAME_None)
441   Возвращает SNullWidget::NullWidget
444 Возвращает SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .Padding(0.0f, 2.0f) .HAlign(ColumnData.Alignment) .AutoWidth() [ ColumnData.GetIconName.IsSet() ? SNew(SImage) .Image_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return FSlateStyle::Get().GetBrush(ColumnData.GetIconName(InRowData.Get())); }) .ColorAndOpacity_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconColor.IsSet() ? ColumnData.GetIconColor(InRowData.Get()) : FLinearColor::White; }) .ToolTipText_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconTooltip.IsSet() ? ColumnData.GetIconTooltip(InRowData.Get()) : FText::GetEmpty(); }) .Visibility_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetIconName(InRowData.Get()) == NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Padding(IconName != NAME_None ? 10.0f : 0.0f, 2.0f) .FillWidth(0.9f) [ SNew(STextBlock) .Text_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get()); return ValueText; }) .ToolTipText_Lambda([this, InRowData, Column]() { const FColumnData& ColumnData = GetColumns()[Column]; return ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty(); }) .ColorAndOpacity_Lambda([this, InRowData]() { return GetRowColor(InRowData.ToSharedPtr()); }) .OnDoubleClicked_Lambda([this, InRowData](const FGeometry& MyGeometry, const FPointerEvent& PointerEvent) { #if WITH_EDITOR if (GEditor) { const TSharedRef<IObjectDashboardEntry> ObjectData = StaticCastSharedRef<IObjectDashboardEntry>(InRowData); const TObjectPtr<UObject> Object = ObjectData->GetObject(); if (Object && Object->IsAsset()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object); return FReply::Handled(); } } #endif // WITH_EDITOR return FReply::Unhandled(); }) ]
```

<a id="sym-101136"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 456 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450c02()
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [this, InRowData, Column]
457 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
458 Возвращает FSlateStyle::Get().GetBrush(ColumnData.GetIconName(InRowData.Get()))
```

<a id="sym-101137"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 461 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450d02()
```

Лямбда AST · строки 461–464

```
460 Захват лямбды — [this, InRowData, Column]
462 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
463 Возвращает ColumnData.GetIconColor.IsSet() ? ColumnData.GetIconColor(InRowData.Get()) : FLinearColor::White
```

<a id="sym-101138"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 466 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450e02()
```

Лямбда AST · строки 466–469

```
465 Захват лямбды — [this, InRowData, Column]
467 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
468 Возвращает ColumnData.GetIconTooltip.IsSet() ? ColumnData.GetIconTooltip(InRowData.Get()) : FText::GetEmpty()
```

<a id="sym-101139"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 471 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a450f02()
```

Лямбда AST · строки 471–474

```
470 Захват лямбды — [this, InRowData, Column]
472 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
473 Возвращает ColumnData.GetIconName(InRowData.Get()) == NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-101140"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 485 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451002()
```

Лямбда AST · строки 485–490

```
484 Захват лямбды — [this, InRowData, Column]
486 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
487 Объявляет — const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get());
489 Возвращает ValueText
```

<a id="sym-101141"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 492 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451102()
```

Лямбда AST · строки 492–495

```
491 Захват лямбды — [this, InRowData, Column]
493 Объявляет — const FColumnData& ColumnData = GetColumns()[Column];
494 Возвращает ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty()
```

<a id="sym-101142"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 497 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451202()
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [this, InRowData]
498 Возвращает GetRowColor(InRowData.ToSharedPtr())
```

<a id="sym-101143"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 501 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn::__anon49d78a451302(const FGeometry& MyGeometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 501–516

```
500 Захват лямбды — [this, InRowData]
502 Ветка препроцессора — #if WITH_EDITOR
503   Если (GEditor)
505     Объявляет — const TSharedRef<IObjectDashboardEntry> ObjectData = StaticCastSharedRef<IObjectDashboardEntry>(InRowData);
506     Объявляет — const TObjectPtr<UObject> Object = ObjectData->GetObject();
508     Если (Object && Object->IsAsset())
510       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
511       Возвращает FReply::Handled()
515 Возвращает FReply::Unhandled()
```

<a id="sym-101144"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 520 · function

```
FReply UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

AST · строки 520–549

```
522 Ветка препроцессора — #if WITH_EDITOR
523   Если (GEditor && FilteredEntriesListView.IsValid())
525     Если (KeyEvent.GetKey() == EKeys::Enter)
527       Объявляет — TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
529       Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& SelectedItem : SelectedItems)
531         Если (SelectedItem.IsValid())
533           Объявляет — IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(SelectedItem).Get();
534           Если (UObject* Object = RowData.GetObject())
536             Если (Object && Object->IsAsset())
538               Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
544       Возвращает FReply::Handled()
548 Возвращает FReply::Unhandled()
```

<a id="sym-101145"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 551 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST с фрагментами · строки 551–583

```
553 Если (!DashboardWidget.IsValid())
555   Записывает в DashboardWidget значение SNew(SVerticalBox)
556   Ветка препроцессора — #if WITH_EDITOR
557     Операция — + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ MakeAssetMenuBar() ] ]
569   Операция — + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs) ]
576   Если (FilteredEntriesListView.IsValid())
578     Вызывает FilteredEntriesListView->SetSelectionMode(ESelectionMode::Multi)
582 Возвращает DashboardWidget->AsShared()
```

<a id="sym-101146"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 586 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar() const
```

AST · строки 586–597

```
588 Объявляет — const FDashboardAssetCommands& Commands = FDashboardAssetCommands::Get();
589 Объявляет — TSharedPtr<FUICommandList> ToolkitCommands = MakeShared<FUICommandList>();
590 Вызывает ToolkitCommands->MapAction(Commands.GetOpenCommand(), FExecuteAction::CreateLambda([this]() { OpenAsset(); }))
591 Вызывает ToolkitCommands->MapAction(Commands.GetBrowserSyncCommand(), FExecuteAction::CreateLambda([this]() { BrowseToAsset(); }))
593 Объявляет — FToolBarBuilder ToolbarBuilder(ToolkitCommands, FMultiBoxCustomization::None);
594 Вызывает Commands.AddAssetCommands(ToolbarBuilder)
596 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-101147"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar::__anon49d78a451402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 590 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar::__anon49d78a451402()
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [this]
590 Вызывает OpenAsset()
```

<a id="sym-101148"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar::__anon49d78a451502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 591 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar::__anon49d78a451502()
```

Лямбда AST · строки 591–591

```
591 Захват лямбды — [this]
591 Вызывает BrowseToAsset()
```

<a id="sym-101149"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 599 · function

```
TArray<UObject * > UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets() const
```

AST · строки 599–631

```
601 Объявляет — TArray<UObject*> Objects;
603 Если (!FilteredEntriesListView.IsValid())
605   Возвращает Objects
608 Объявляет — const TArray<TSharedPtr<IDashboardDataViewEntry>> Items = FilteredEntriesListView->GetSelectedItems();
609 Вызывает Algo::TransformIf(Items, Objects, [](const TSharedPtr<IDashboardDataViewEntry>& Item) { if (Item.IsValid()) { IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(Item).Get(); if (UObject* Object = RowData.GetObject()) { return Object && Object->IsAsset(); } } return false; }, [](const TSharedPtr<IDashboardDataViewEntry>& Item) { IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(Item).Get(); return RowData.GetObject(); } )
630 Возвращает Objects
```

<a id="sym-101150"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets::__anon49d78a451602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 611 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets::__anon49d78a451602(const TSharedPtr<IDashboardDataViewEntry>& Item)
```

Лямбда AST · строки 611–622

```
610 Захват лямбды — []
612 Если (Item.IsValid())
614   Объявляет — IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(Item).Get();
615   Если (UObject* Object = RowData.GetObject())
617     Возвращает Object && Object->IsAsset()
621 Возвращает false
```

<a id="sym-101151"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets::__anon49d78a451702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 624 · function

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets::__anon49d78a451702(const TSharedPtr<IDashboardDataViewEntry>& Item)
```

Лямбда AST · строки 624–627

```
623 Захват лямбды — []
625 Объявляет — IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(Item).Get();
626 Возвращает RowData.GetObject()
```

<a id="sym-101152"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OpenAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 633 · function

```
bool UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OpenAsset() const
```

AST · строки 633–645

```
635 Если (GEditor && FilteredEntriesListView.IsValid())
637   Объявляет — TArray<UObject*> Objects = GetSelectedEditableAssets();
638   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
640     Возвращает AssetSubsystem->OpenEditorForAssets(Objects)
644 Возвращает false
```

<a id="sym-101153"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 647 · function

```
bool UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::BrowseToAsset() const
```

AST · строки 647–657

```
649 Если (GEditor)
651   Объявляет — TArray<UObject*> EditableAssets = GetSelectedEditableAssets();
652   Вызывает GEditor->SyncBrowserToObjects(EditableAssets)
653   Возвращает true
656 Возвращает false
```

<a id="sym-101154"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TableDashboardViewFactory.cpp, строка 660 · function

```
void UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 660–696

```
662 Ветка препроцессора — #if WITH_EDITOR
664   Объявляет — FAudioInsightsDetailsSelectionManager& SelectionManager = IAudioInsightsModule::GetChecked().GetDetailsSelectionManager();
665   Объявляет — TObjectPtr<UObject> SelectedAssetPtr = nullptr;
667   Объявляет — const TArray<UObject*> Assets = GetSelectedEditableAssets();
668   Если (Assets.Num() > 0)
670     Записывает в SelectedAssetPtr значение Assets[0]
672   Иначе
672     Если (SelectedItem.IsValid())
675       Объявляет — IObjectDashboardEntry& RowData = *StaticCastSharedPtr<IObjectDashboardEntry>(SelectedItem).Get();
676       Объявляет — const FString ObjectPath = RowData.GetObjectPath();
677       Если (!ObjectPath.IsEmpty())
679         Объявляет — const TObjectPtr<UObject> LoadedObject = FSoftObjectPath(ObjectPath).TryLoad();
680         Если (LoadedObject && LoadedObject->IsAsset())
682           Записывает в SelectedAssetPtr значение LoadedObject
687   Если (SelectedAssetPtr)
689     Вызывает SelectionManager.SetSelectedAsset(SelectedAssetPtr)
691   Иначе
691     Если (SelectInfo != ESelectInfo::Type::Direct)
693       Вызывает SelectionManager.ClearSelection()
```

<a id="sym-101155"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 21 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<IDashboardDataTreeViewEntry> InData,TSharedRef<FTraceTreeDashboardViewFactory> InFactory)
```

Границы Ctags · строки 21–31

```
23 Записывает в Data значение InData
24 Записывает в Factory значение InFactory
26 Записывает в RenderOpacity значение InArgs._RenderOpacity
28 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments().Style(&FSlateStyle::Get().GetWidgetStyle<FTableRowStyle>("TreeDashboard.TableViewRow"));
30 Вызывает SMultiColumnTableRow<TSharedPtr<IDashboardDataTreeViewEntry>>::Construct(Args, InOwnerTable)
```

<a id="sym-101156"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 33 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::GenerateWidgetForColumn(const FName & Column)
```

Границы Ctags · строки 33–36

```
35 Возвращает Factory->GenerateWidgetForColumn(StaticCastSharedRef<SRowWidget>(AsShared()), Data->AsShared(), Column)
```

<a id="sym-101157"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 38 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Границы Ctags с фрагментами · строки 38–45

```
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSoundDashboardViewFactory::TickRow)
42 Вызывает SetRenderOpacity(RenderOpacity.Get())
44 Вызывает SMultiColumnTableRow<TSharedPtr<IDashboardDataTreeViewEntry>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-101158"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 48 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarButtonWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–51

```
50 Возвращает nullptr
```

<a id="sym-101159"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::FTraceTreeDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 53 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::FTraceTreeDashboardViewFactory()
```

AST · строки 53–56

```
54 Инициализирует — : FTraceDashboardViewFactoryBase()
55 Пустое тело функции.
```

<a id="sym-101160"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 58 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–61

```
60 Возвращает nullptr
```

<a id="sym-101161"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 63–154

```
65 Если (!DashboardWidget.IsValid())
67   Объявляет — const TSharedPtr<SWidget> FilterBar = GetFilterBarWidget();
68   Объявляет — const TSharedPtr<SWidget> FilterBarButton = GetFilterBarButtonWidget();
70   Операция — SAssignNew(DashboardWidget, SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) // Filter / Search area + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 3.0f) [ SNew(SHorizontalBox) // Filter selector + SHorizontalBox::Slot() .AutoWidth() .Padding(FilterBarButton ? 3.0f : 0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(30.0f) [ FilterBarButton ? FilterBarButton.ToSharedRef() : SNullWidget::NullWidget ] ] // Search box + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(FSlateStyle::Get().GetSearchBoxMaxHeight()) .Padding(0.0f, 4.0f, 0.0f, 6.0f) [ SAssignNew(SearchBoxWidget, SSearchBox) .SelectAllTextWhenFocused(true) .HintText(LOCTEXT("TreeDashboardView_SearchBoxHintText", "Search")) .MinDesiredWidth(100) .OnTextChanged(this, &FTraceTreeDashboardViewFactory::SetSearchBoxFilterText) ] ] // Active filters area + SHorizontalBox::Slot() [ FilterBar ? FilterBar.ToSharedRef() : SNullWidget::NullWidget ] ] // TreeView + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(FilteredEntriesListView, STreeView<TSharedPtr<IDashboardDataTreeViewEntry>>) .HeaderRow(MakeHeaderRowWidget()) .TreeItemsSource(&GetTreeItemsSource()) .OnGenerateRow(this, &FTraceTreeDashboardViewFactory::OnGenerateRow) .OnContextMenuOpening(this, &FTraceTreeDashboardViewFactory::OnConstructContextMenu) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &FTraceTreeDashboardViewFactory::OnSelectionChanged) .OnKeyDownHandler(this, &FTraceTreeDashboardViewFactory::OnDataRowKeyInput) .OnGetChildren_Lambda([this](TSharedPtr<IDashboardDataTreeViewEntry> InParent, TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& OutChildren) { if (InParent.IsValid() && !InParent->Children.IsEmpty()) { OutChildren = InParent->Children; if (FilteredEntriesListView.IsValid() && !InParent->HasSetInitExpansion()) { FilteredEntriesListView->SetItemExpansion(InParent, ShouldAutoExpand(InParent)); InParent->ResetHasSetInitExpansion(); } } }) .OnSetExpansionRecursive(this, &FTraceTreeDashboardViewFactory::HandleRecursiveExpansion) .OnExpansionChanged_Lambda([](TSharedPtr<IDashboardDataTreeViewEntry> Item, bool bIsExpanded) { Item->bIsExpanded = bIsExpanded; }) ] ]
153 Возвращает DashboardWidget->AsShared()
```

<a id="sym-101162"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget::__anon89f0e00d0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 132 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget::__anon89f0e00d0102(TSharedPtr<IDashboardDataTreeViewEntry> InParent, TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& OutChildren)
```

Лямбда AST · строки 132–143

```
131 Захват лямбды — [this]
133 Если (InParent.IsValid() && !InParent->Children.IsEmpty())
135   Записывает в OutChildren значение InParent->Children
137   Если (FilteredEntriesListView.IsValid() && !InParent->HasSetInitExpansion())
139     Вызывает FilteredEntriesListView->SetItemExpansion(InParent, ShouldAutoExpand(InParent))
140     Вызывает InParent->ResetHasSetInitExpansion()
```

<a id="sym-101163"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget::__anon89f0e00d0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 146 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget::__anon89f0e00d0202(TSharedPtr<IDashboardDataTreeViewEntry> Item, bool bIsExpanded)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Записывает в Item->bIsExpanded значение bIsExpanded
```

<a id="sym-101164"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 156 · function

```
TSharedRef<SHeaderRow> UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget()
```

AST · строки 156–221

```
158 Объявляет — TArray<FName> DefaultHiddenColumns;
160 Вызывает Algo::TransformIf(GetHeaderRowColumns(), DefaultHiddenColumns, [](const TPair<FName, FHeaderRowColumnData>& ColumnInfo) { return ColumnInfo.Value.bDefaultHidden; }, [](const TPair<FName, FHeaderRowColumnData>& ColumnInfo) { return ColumnInfo.Key; })
164 Вызывает SAssignNew(HeaderRowWidget, SHeaderRow) .CanSelectGeneratedColumn(true) // Allows for showing/hiding columns .OnHiddenColumnsListChanged(this, &FTraceTreeDashboardViewFactory::OnHiddenColumnsListChanged)
173 Перебор — for (const auto& [ColumnName, ColumnData] : GetHeaderRowColumns())
175   Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs = SHeaderRow::Column(ColumnName) .DefaultLabel(ColumnData.DisplayName) .HAlignCell(ColumnData.Alignment) .SortMode(this, &FTraceTreeDashboardViewFactory::GetColumnSortMode, ColumnName) .OnSort(this, &FTraceTreeDashboardViewFactory::OnColumnSortModeChanged) .HeaderContent() [ SNew(SHorizontalBox) // Icon (optional) + SHorizontalBox::Slot() .AutoWidth() .Padding(ColumnData.IconName != NAME_None ? 4.0f : 0.0f, 3.0f) [ ColumnData.IconName != NAME_None ? SNew(SImage).Image(FSlateStyle::Get().GetBrush(ColumnData.IconName)).ToolTipText(ColumnData.TooltipText) : SNullWidget::NullWidget ] // Text (optional) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 3.0f) [ ColumnData.bShowDisplayName ? SNew(STextBlock).Text(ColumnData.DisplayName).ToolTipText(ColumnData.TooltipText) : SNullWidget::NullWidget ] ];
203   Если (ColumnData.FixedWidth.IsSet())
205     Вызывает ColumnArgs.FixedWidth(ColumnData.FixedWidth.GetValue())
207   Иначе
209     Вызывает ColumnArgs.FillWidth(ColumnData.FillWidth)
215   Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(ColumnArgs);
216   Записывает в NewColumn->bIsVisible значение !DefaultHiddenColumns.Contains(ColumnName)
217   Вызывает HeaderRowWidget->AddColumn(*NewColumn)
220 Возвращает HeaderRowWidget.ToSharedRef()
```

<a id="sym-101165"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget::__anon89f0e00d0302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 161 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget::__anon89f0e00d0302(const TPair<FName, FHeaderRowColumnData>& ColumnInfo)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает ColumnInfo.Value.bDefaultHidden
```

<a id="sym-101166"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget::__anon89f0e00d0402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 162 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget::__anon89f0e00d0402(const TPair<FName, FHeaderRowColumnData>& ColumnInfo)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Возвращает ColumnInfo.Key
```

<a id="sym-101167"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnGenerateRow

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 223 · function

```
TSharedRef<ITableRow> UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnGenerateRow(TSharedPtr<IDashboardDataTreeViewEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 223–226

```
225 Возвращает SNew(SRowWidget, OwnerTable, Item, AsShared())
```

<a id="sym-101168"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 228 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 228–232

```
231 Возвращает SNullWidget::NullWidget
```

<a id="sym-101169"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 234 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataTreeViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 234–237

```
235 Пустое тело функции.
```

<a id="sym-101170"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 239 · function

```
FReply UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–243

```
242 Возвращает FReply::Unhandled()
```

<a id="sym-101171"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetSearchFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 245 · function

```
const FText & UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetSearchFilterText() const
```

Границы Ctags · строки 245–248

```
247 Возвращает SearchBoxFilterText
```

<a id="sym-101172"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 250 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

AST · строки 250–254

```
252 Записывает в SearchBoxFilterText значение NewText
253 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-101173"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 256 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::RefreshFilteredEntriesListView()
```

AST · строки 256–262

```
258 Если (FilteredEntriesListView.IsValid())
260   Вызывает FilteredEntriesListView->RequestTreeRefresh()
```

<a id="sym-101174"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumnSortMode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 264 · function

```
EColumnSortMode::Type UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 264–267

```
266 Возвращает SortByColumn == InColumnId ? SortMode : EColumnSortMode::None
```

<a id="sym-101175"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::RequestSort

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 269 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::RequestSort()
```

AST · строки 269–273

```
271 Вызывает SortTable()
272 Вызывает RefreshFilteredEntriesListView()
```

<a id="sym-101176"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnColumnSortModeChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 275 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 275–287

```
278 Если (!IsColumnSortable(InColumnId))
280   Завершает вызов без значения
283 Записывает в SortByColumn значение InColumnId
284 Записывает в SortMode значение InSortMode
286 Вызывает RequestSort()
```

<a id="sym-101177"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::HandleRecursiveExpansion

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 289 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::HandleRecursiveExpansion(TSharedPtr<IDashboardDataTreeViewEntry> Item,bool bIsItemExpanded)
```

AST · строки 289–297

```
291 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry> ChildItem : Item->Children)
293   Вызывает HandleRecursiveExpansion(ChildItem, bIsItemExpanded)
296 Вызывает FilteredEntriesListView->SetItemExpansion(Item, bIsItemExpanded)
```

<a id="sym-101178"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::TransformDataRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 299 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::TransformDataRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & OriginalEntry,TFunctionRef<bool (IDashboardDataTreeViewEntry &)> FilterPredicate,const int32 DepthToDisplayFrom,const bool bParentPassedFilter)
```

AST · строки 299–320

```
301 Если (!OriginalEntry.IsValid())
303   Завершает вызов без значения
306 Объявляет — const bool bPassesFilter = DepthToDisplayFrom >= 0 ? FilterPredicate(*OriginalEntry) : bParentPassedFilter;
307 Объявляет — const bool bIsAtValidTreeDepth = DepthToDisplayFrom == 0 || OriginalEntry->Children.IsEmpty();
309 Если (bIsAtValidTreeDepth && bPassesFilter)
311   Вызывает DataViewEntries.Add(OriginalEntry)
313 Иначе
315   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : OriginalEntry->Children)
317     Вызывает TransformDataRecursive(Child, FilterPredicate, DepthToDisplayFrom - 1, bPassesFilter)
```

<a id="sym-101179"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 323 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw(const float DeltaTime)
```

AST · строки 323–340

```
325 Если (IsDebugDrawEnabled())
327   Если (FilteredEntriesListView.IsValid())
329     Объявляет — TArray<TSharedPtr<IDashboardDataTreeViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
331     Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
333       Вызывает AudioDeviceManager->IterateOverAllDevices([this, &SelectedItems, DeltaTime](::Audio::FDeviceId DeviceId, FAudioDevice* Device) { DebugDraw(DeltaTime, SelectedItems, DeviceId); })
```

<a id="sym-101180"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw::__anon89f0e00d0502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/TreeDashboardViewFactory.cpp, строка 334 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw::__anon89f0e00d0502(::Audio::FDeviceId DeviceId, FAudioDevice* Device)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this, &SelectedItems, DeltaTime]
335 Вызывает DebugDraw(DeltaTime, SelectedItems, DeviceId)
```

<a id="sym-101181"></a>

## UE::Audio::Insights::VirtualLoopPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 24 · function

```
const FVirtualLoopDashboardEntry & UE::Audio::Insights::VirtualLoopPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 24–27

```
26 Возвращает static_cast<const FVirtualLoopDashboardEntry&>(InData)
```

<a id="sym-101182"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::FVirtualLoopDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 30 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::FVirtualLoopDashboardViewFactory()
```

AST · строки 30–42

```
32 Объявляет — FTraceModule& AudioInsightsTraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
34 Объявляет — const TSharedPtr<FVirtualLoopTraceProvider> VirtualLoopTraceProvider = MakeShared<FVirtualLoopTraceProvider>();
36 Вызывает AudioInsightsTraceModule.AddTraceProvider(VirtualLoopTraceProvider)
38 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { VirtualLoopTraceProvider }
```

<a id="sym-101183"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 44 · function

```
FName UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetName() const
```

AST · строки 44–47

```
46 Возвращает "VirtualLoops"
```

<a id="sym-101184"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 49 · function

```
FText UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_VirtualLoops_DisplayName", "Virtual Loops". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("AudioDashboard_VirtualLoops_DisplayName", "Virtual Loops")
```

<a id="sym-101185"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 54 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FVirtualLoopDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> InOwnerTab,const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 54–68

```
56 Если (!DashboardWidget.IsValid())
58   Записывает в DashboardWidget значение FTraceTableDashboardViewFactory::MakeWidget(InOwnerTab, InSpawnTabArgs)
60   Если (FilteredEntriesListView.IsValid())
62     Вызывает FilteredEntriesListView->SetSelectionMode(ESelectionMode::Multi)
67 Возвращает DashboardWidget->AsShared()
```

<a id="sym-101186"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 70 · function

```
void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

AST · строки 70–79

```
72 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
73 Вызывает FTraceTableDashboardViewFactory::FilterEntries<FVirtualLoopTraceProvider>([&FilterString](const IDashboardDataViewEntry& Entry) { const FVirtualLoopDashboardEntry& VirtualLoopEntry = static_cast<const FVirtualLoopDashboardEntry&>(Entry); return VirtualLoopEntry.GetDisplayName().ToString().Contains(FilterString); })
```

<a id="sym-101187"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries::__anonef8331de0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 74 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries::__anonef8331de0102(const IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — [&FilterString]
75 Объявляет — const FVirtualLoopDashboardEntry& VirtualLoopEntry = static_cast<const FVirtualLoopDashboardEntry&>(Entry);
77 Возвращает VirtualLoopEntry.GetDisplayName().ToString().Contains(FilterString)
```

<a id="sym-101188"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 81 · function

```
FSlateIcon UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetIcon() const
```

AST · строки 81–84

```
83 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.VirtualLoop")
```

<a id="sym-101189"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 86 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 86–89

```
88 Возвращает EDefaultDashboardTabStack::Analysis
```

<a id="sym-101190"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 91 · function

```
const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 91–151

```
93 Объявляет — auto CreateColumnData = []() { return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "PlayOrder", { LOCTEXT("VirtualLoop_PlayOrderColumnDisplayName", "Play Order"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(static_cast<const FVirtualLoopDashboardEntry&>(InData).PlayOrder); }, nullptr /*GetIconName*/, true /* bDefaultHidden */, 0.1f /* FillWidth */ } }, { "Name", { LOCTEXT("VirtualLoop_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return VirtualLoopPrivate::CastEntry(InData).GetDisplayName(); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.6f /* FillWidth */ } }, { "TimeVirtualized", { LOCTEXT("VirtualLoop_VirtualizedTimeColumnDisplayName", "Time (Virtualized)"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).TimeVirtualized); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { "PlaybackTime", { LOCTEXT("VirtualLoop_TotalTimeColumnDisplayName", "Time (Total)"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).PlaybackTime); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.12f /* FillWidth */ } }, { "UpdateInterval", { LOCTEXT("VirtualLoop_UpdateIntervalColumnDisplayName", "Update Interval"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).UpdateInterval); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.13f /* FillWidth */ } } }; };
149 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
150 Возвращает ColumnData
```

<a id="sym-101191"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 94 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202()
```

Лямбда AST · строки 94–148

```
93 Захват лямбды — []
95 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "PlayOrder", { LOCTEXT("VirtualLoop_PlayOrderColumnDisplayName", "Play Order"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(static_cast<const FVirtualLoopDashboardEntry&>(InData).PlayOrder); }, nullptr /*GetIconName*/, true /* bDefaultHidden */, 0.1f /* FillWidth */ } }, { "Name", { LOCTEXT("VirtualLoop_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return VirtualLoopPrivate::CastEntry(InData).GetDisplayName(); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.6f /* FillWidth */ } }, { "TimeVirtualized", { LOCTEXT("VirtualLoop_VirtualizedTimeColumnDisplayName", "Time (Virtualized)"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).TimeVirtualized); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { "PlaybackTime", { LOCTEXT("VirtualLoop_TotalTimeColumnDisplayName", "Time (Total)"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).PlaybackTime); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.12f /* FillWidth */ } }, { "UpdateInterval", { LOCTEXT("VirtualLoop_UpdateIntervalColumnDisplayName", "Update Interval"), [](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).UpdateInterval); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.13f /* FillWidth */ } } }
```

<a id="sym-101192"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 101 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0302(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает FText::AsNumber(static_cast<const FVirtualLoopDashboardEntry&>(InData).PlayOrder)
```

<a id="sym-101193"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 111 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0402(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает VirtualLoopPrivate::CastEntry(InData).GetDisplayName()
```

<a id="sym-101194"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 121 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0502(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).TimeVirtualized)
```

<a id="sym-101195"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 131 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0602(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Возвращает FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).PlaybackTime)
```

<a id="sym-101196"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 141 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns::__anonef8331de0202::__anonef8331de0702(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Возвращает FSlateStyle::Get().FormatSecondsAsTime(VirtualLoopPrivate::CastEntry(InData).UpdateInterval)
```

<a id="sym-101197"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 153 · function

```
void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable()
```

AST · строки 153–270

```
155 Если (SortByColumn == "PlayOrder")
157   Если (SortMode == EColumnSortMode::Ascending)
159     Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return AData.PlayOrder < BData.PlayOrder; })
167   Иначе
167     Если (SortMode == EColumnSortMode::Descending)
169       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return BData.PlayOrder < AData.PlayOrder; })
178 Иначе
178   Если (SortByColumn == "Name")
180     Если (SortMode == EColumnSortMode::Ascending)
182       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0; })
190     Иначе
190       Если (SortMode == EColumnSortMode::Descending)
192         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0; })
201   Иначе
201     Если (SortByColumn == "TimeVirtualized")
203       Если (SortMode == EColumnSortMode::Ascending)
205         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return AData.TimeVirtualized < BData.TimeVirtualized; })
213       Иначе
213         Если (SortMode == EColumnSortMode::Descending)
215           Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return BData.TimeVirtualized < AData.TimeVirtualized; })
224     Иначе
224       Если (SortByColumn == "PlaybackTime")
226         Если (SortMode == EColumnSortMode::Ascending)
228           Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return AData.PlaybackTime < BData.PlaybackTime; })
236         Иначе
236           Если (SortMode == EColumnSortMode::Descending)
238             Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return BData.PlaybackTime < AData.PlaybackTime; })
247       Иначе
247         Если (SortByColumn == "UpdateInterval")
249           Если (SortMode == EColumnSortMode::Ascending)
251             Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return AData.UpdateInterval < BData.UpdateInterval; })
259           Иначе
259             Если (SortMode == EColumnSortMode::Descending)
261               Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get()); const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get()); return BData.UpdateInterval < AData.UpdateInterval; })
```

<a id="sym-101198"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 160 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0802(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — []
161 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
162 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
164 Возвращает AData.PlayOrder < BData.PlayOrder
```

<a id="sym-101199"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 170 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0902(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 170–175

```
169 Захват лямбды — []
171 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
172 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
174 Возвращает BData.PlayOrder < AData.PlayOrder
```

<a id="sym-101200"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 183 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0a02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 183–188

```
182 Захват лямбды — []
184 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
185 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
187 Возвращает AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0
```

<a id="sym-101201"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 193 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0b02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 193–198

```
192 Захват лямбды — []
194 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
195 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
197 Возвращает BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0
```

<a id="sym-101202"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 206 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0c02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 206–211

```
205 Захват лямбды — []
207 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
208 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
210 Возвращает AData.TimeVirtualized < BData.TimeVirtualized
```

<a id="sym-101203"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 216 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0d02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 216–221

```
215 Захват лямбды — []
217 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
218 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
220 Возвращает BData.TimeVirtualized < AData.TimeVirtualized
```

<a id="sym-101204"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 229 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0e02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 229–234

```
228 Захват лямбды — []
230 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
231 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
233 Возвращает AData.PlaybackTime < BData.PlaybackTime
```

<a id="sym-101205"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 239 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de0f02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — []
240 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
241 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
243 Возвращает BData.PlaybackTime < AData.PlaybackTime
```

<a id="sym-101206"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de1002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 252 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de1002(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 252–257

```
251 Захват лямбды — []
253 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
254 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
256 Возвращает AData.UpdateInterval < BData.UpdateInterval
```

<a id="sym-101207"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de1102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 262 · function

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable::__anonef8331de1102(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 262–267

```
261 Захват лямбды — []
263 Объявляет — const FVirtualLoopDashboardEntry& AData = VirtualLoopPrivate::CastEntry(*A.Get());
264 Объявляет — const FVirtualLoopDashboardEntry& BData = VirtualLoopPrivate::CastEntry(*B.Get());
266 Возвращает BData.UpdateInterval < AData.UpdateInterval
```

<a id="sym-101208"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 273 · function

```
FReply UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

AST · строки 273–281

```
275 Если (AssetContextMenuHelper.ProcessCommandBindings(KeyEvent))
277   Возвращает FReply::Handled()
280 Возвращает FTraceObjectTableDashboardViewFactory::OnDataRowKeyInput(Geometry, KeyEvent)
```

<a id="sym-101209"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 283 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnConstructContextMenu()
```

Возвращает результат AssetContextMenuHelper.ContructContextMenuOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает AssetContextMenuHelper.ContructContextMenuOptions()
```

<a id="sym-101210"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 288 · function

```
void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 288–301

```
290 Вызывает FTraceObjectTableDashboardViewFactory::OnSelectionChanged(SelectedItem, SelectInfo)
292 Если (SelectedItem.IsValid())
294   Объявляет — TSharedPtr<IObjectDashboardEntry> ObjectEntry = StaticCastSharedPtr<IObjectDashboardEntry>(SelectedItem);
295   Вызывает AssetContextMenuHelper.SetAssetEntry(ObjectEntry)
297 Иначе
299   Вызывает AssetContextMenuHelper.ResetAssetEntry()
```

<a id="sym-101211"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::IsDebugDrawEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 303 · function

```
bool UE::Audio::Insights::FVirtualLoopDashboardViewFactory::IsDebugDrawEnabled() const
```

AST · строки 303–313

```
305 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
306   Если (FAudioDeviceManager* Manager = FAudioDeviceManager::Get())
308     Возвращает !(Manager->IsVisualizeDebug3dEnabled() && !::Audio::FAudioDebugger::IsVirtualLoopVisualizeEnabled())
312 Возвращает false
```

<a id="sym-101212"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DebugDraw

Plugins/AudioInsights/Source/AudioInsights/Private/Views/VirtualLoopDashboardViewFactory.cpp, строка 315 · function

```
void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

Передаёт управление OnDebugDrawEntries.Broadcast с аргументами InElapsed, InSelectedItems, InAudioDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает OnDebugDrawEntries.Broadcast(InElapsed, InSelectedItems, InAudioDeviceId)
```

<a id="sym-101213"></a>

## UE::Audio::Insights::FDashboardAssetCommands::FDashboardAssetCommands

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 21 · prototype

```
UE_API UE::Audio::Insights::FDashboardAssetCommands::FDashboardAssetCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99255)

<a id="sym-101214"></a>

## UE::Audio::Insights::FDashboardAssetCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 23 · prototype

```
UE_API void UE::Audio::Insights::FDashboardAssetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99256)

<a id="sym-101215"></a>

## UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 25 · prototype

```
UE_API void UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands(FToolBarBuilder & OutToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99257)

<a id="sym-101216"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetBrowserSyncCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 27 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetBrowserSyncCommand() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99260)

<a id="sym-101217"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetOpenCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 28 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetOpenCommand() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99261)

<a id="sym-101218"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetSaveCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 29 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetSaveCommand() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99262)

<a id="sym-101219"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetSaveAllCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 30 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetSaveAllCommand() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99263)

<a id="sym-101220"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetTraceBookmarkCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardAssetCommands.h, строка 31 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetTraceBookmarkCommand() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99264)

<a id="sym-101221"></a>

## UE::Audio::Insights::FDashboardFactory::FDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 18 · prototype

```
UE::Audio::Insights::FDashboardFactory::FDashboardFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101222"></a>

## UE::Audio::Insights::FDashboardFactory::~FDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 19 · prototype

```
UE::Audio::Insights::FDashboardFactory::~FDashboardFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101223"></a>

## UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 21 · prototype

```
TSharedRef<SDockTab> UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0100.md#sym-99266)

<a id="sym-101224"></a>

## UE::Audio::Insights::FDashboardFactory::CreateDocumentationButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::CreateDocumentationButtonWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-101225"></a>

## UE::Audio::Insights::FDashboardFactory::RegisterViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 25 · prototype

```
void UE::Audio::Insights::FDashboardFactory::RegisterViewFactory(TSharedRef<IDashboardViewFactory> InFactory)
```

Реализация для этой записи пока не установлена.

<a id="sym-101226"></a>

## UE::Audio::Insights::FDashboardFactory::UnregisterViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 26 · prototype

```
void UE::Audio::Insights::FDashboardFactory::UnregisterViewFactory(FName InDashboardName)
```

Реализация для этой записи пока не установлена.

<a id="sym-101227"></a>

## UE::Audio::Insights::FDashboardFactory::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 27 · prototype

```
::Audio::FDeviceId UE::Audio::Insights::FDashboardFactory::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99265)

<a id="sym-101228"></a>

## UE::Audio::Insights::FDashboardFactory::MakeMenuBarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeMenuBarWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-101229"></a>

## UE::Audio::Insights::FDashboardFactory::MakeMainToolbarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeMainToolbarWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-101230"></a>

## UE::Audio::Insights::FDashboardFactory::MakeCacheSnapshotButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeCacheSnapshotButtonWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-101231"></a>

## UE::Audio::Insights::FDashboardFactory::MakeBookmarkButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeBookmarkButtonWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-101232"></a>

## UE::Audio::Insights::FDashboardFactory::GetDefaultTabLayout

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 35 · prototype

```
TSharedPtr<FTabManager::FLayout> UE::Audio::Insights::FDashboardFactory::GetDefaultTabLayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-101233"></a>

## UE::Audio::Insights::FDashboardFactory::RegisterTabSpawners

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 37 · prototype

```
void UE::Audio::Insights::FDashboardFactory::RegisterTabSpawners()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-0100.md#sym-99266)

<a id="sym-101234"></a>

## UE::Audio::Insights::FDashboardFactory::UnregisterTabSpawners

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 38 · prototype

```
void UE::Audio::Insights::FDashboardFactory::UnregisterTabSpawners()
```

Реализация для этой записи пока не установлена.

<a id="sym-101235"></a>

## UE::Audio::Insights::FDashboardFactory::MakeEnableTracesOverlay

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeEnableTracesOverlay()
```

Реализация для этой записи пока не установлена.

<a id="sym-101236"></a>

## UE::Audio::Insights::FDashboardFactory::MakeEnableTracesButton

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDashboardFactory::MakeEnableTracesButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-101237"></a>

## UE::Audio::Insights::FDashboardFactory::ToggleAutoEnableAudioTraces

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 43 · prototype

```
FReply UE::Audio::Insights::FDashboardFactory::ToggleAutoEnableAudioTraces()
```

Реализация для этой записи пока не установлена.

<a id="sym-101238"></a>

## UE::Audio::Insights::FDashboardFactory::CreateTraceBookmark

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDashboardFactory.h, строка 45 · prototype

```
void UE::Audio::Insights::FDashboardFactory::CreateTraceBookmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-101239"></a>

## UE::Audio::Insights::IDashboardDataViewEntry::~IDashboardDataViewEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 14 · prototype

```
UE::Audio::Insights::IDashboardDataViewEntry::~IDashboardDataViewEntry()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101240"></a>

## UE::Audio::Insights::IDashboardDataViewEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 16 · prototype

```
bool UE::Audio::Insights::IDashboardDataViewEntry::IsValid() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101241"></a>

## UE::Audio::Insights::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 20 · function

```
const T & UE::Audio::Insights::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 20–23

```
22 Возвращает static_cast<const T&>(InData)
```

<a id="sym-101242"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::~IDashboardDataTreeViewEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 28 · prototype

```
UE::Audio::Insights::IDashboardDataTreeViewEntry::~IDashboardDataTreeViewEntry()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101243"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 30 · prototype

```
bool UE::Audio::Insights::IDashboardDataTreeViewEntry::IsValid() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101244"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::GetEntryID

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 31 · prototype

```
uint64 UE::Audio::Insights::IDashboardDataTreeViewEntry::GetEntryID() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101245"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 32 · prototype

```
const FText & UE::Audio::Insights::IDashboardDataTreeViewEntry::GetDisplayName() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101246"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::GetEntryColor

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 33 · prototype

```
const FLinearColor & UE::Audio::Insights::IDashboardDataTreeViewEntry::GetEntryColor() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101247"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::SetEntryColor

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 34 · prototype

```
void UE::Audio::Insights::IDashboardDataTreeViewEntry::SetEntryColor(const FLinearColor & Color)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101248"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::HasSetInitExpansion

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 35 · prototype

```
bool UE::Audio::Insights::IDashboardDataTreeViewEntry::HasSetInitExpansion() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101249"></a>

## UE::Audio::Insights::IDashboardDataTreeViewEntry::ResetHasSetInitExpansion

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDataSource.h, строка 36 · prototype

```
void UE::Audio::Insights::IDashboardDataTreeViewEntry::ResetHasSetInitExpansion()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101250"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::SetSelectedAsset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDetailsSelectionManager.h, строка 17 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::SetSelectedAsset(TObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0100.md#sym-99268)

<a id="sym-101251"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::ClearSelection

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDetailsSelectionManager.h, строка 18 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::ClearSelection()
```

[Разбор связанной реализации](symbols-0100.md#sym-99269)

<a id="sym-101252"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::GetSelectedAsset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDetailsSelectionManager.h, строка 20 · prototype

```
UE_API TWeakObjectPtr<UObject> UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::GetSelectedAsset() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99270)

<a id="sym-101253"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsDetailsSelectionManager.h, строка 22 · prototype

```
UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetSelectionChanged,TObjectPtr<UObject>)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetSelectionChanged,TObjectPtr<UObject>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101254"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioInsights,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-101255"></a>

## UAudioInsightsSettings::GetAudioInsightsConfigFilename

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 31 · prototype

```
FString UAudioInsightsSettings::GetAudioInsightsConfigFilename()
```

[Разбор связанной реализации](symbols-0100.md#sym-99313)

<a id="sym-101256"></a>

## UAudioInsightsSettings::PostEditChangeChainProperty

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 34 · prototype

```
void UAudioInsightsSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0100.md#sym-99315)

<a id="sym-101257"></a>

## UAudioInsightsSettings::PostEditChangeProperty

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 35 · prototype

```
void UAudioInsightsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0100.md#sym-99316)

<a id="sym-101258"></a>

## UAudioInsightsSettings::SaveCacheSettings

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 38 · prototype

```
void UAudioInsightsSettings::SaveCacheSettings()
```

[Разбор связанной реализации](symbols-0100.md#sym-99317)

<a id="sym-101259"></a>

## UAudioInsightsSettings::GetContainerName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 41 · function

```
FName UAudioInsightsSettings::GetContainerName() const
```

Возвращает результат TEXT с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Editor")
```

<a id="sym-101260"></a>

## UAudioInsightsSettings::GetCategoryName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 42 · function

```
FName UAudioInsightsSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("Plugins")
```

<a id="sym-101261"></a>

## UAudioInsightsSettings::GetSectionName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 43 · function

```
FName UAudioInsightsSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Audio Insights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TEXT("Audio Insights")
```

<a id="sym-101262"></a>

## UAudioInsightsSettings::GetSectionText

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 46 · prototype

```
FText UAudioInsightsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99314)

<a id="sym-101263"></a>

## UAudioInsightsSettings::SavePropertyToConfigFile

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsSettings.h, строка 49 · prototype

```
void UAudioInsightsSettings::SavePropertyToConfigFile(const FProperty * const PropertyToSave)
```

[Разбор связанной реализации](symbols-0100.md#sym-99318)

<a id="sym-101264"></a>

## UE::Audio::Insights::FSlateStyle::Get

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 21 · prototype

```
FSlateStyle & UE::Audio::Insights::FSlateStyle::Get()
```

[Разбор связанной реализации](symbols-0100.md#sym-99319)

<a id="sym-101265"></a>

## UE::Audio::Insights::FSlateStyle::GetStyleName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 23 · function

```
FName UE::Audio::Insights::FSlateStyle::GetStyleName()
```

AST · строки 23–27

```
25 Объявляет — const FLazyName StyleName = "AudioInsights";
26 Возвращает StyleName.Resolve()
```

<a id="sym-101266"></a>

## UE::Audio::Insights::FSlateStyle::GetAmpFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 29 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetAmpFloatFormat() const
```

AST · строки 29–37

```
31 Объявляет — static FNumberFormattingOptions FloatFormat;
32 Записывает в FloatFormat.MinimumIntegralDigits значение 1
33 Записывает в FloatFormat.MaximumIntegralDigits значение 3
34 Записывает в FloatFormat.MinimumFractionalDigits значение 1
35 Записывает в FloatFormat.MaximumFractionalDigits значение 1
36 Возвращает &FloatFormat
```

<a id="sym-101267"></a>

## UE::Audio::Insights::FSlateStyle::GetLinearAmplitudeFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 39 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetLinearAmplitudeFloatFormat() const
```

AST · строки 39–47

```
41 Объявляет — static FNumberFormattingOptions FloatFormat;
42 Записывает в FloatFormat.MinimumIntegralDigits значение 1
43 Записывает в FloatFormat.MaximumIntegralDigits значение 3
44 Записывает в FloatFormat.MinimumFractionalDigits значение 5
45 Записывает в FloatFormat.MaximumFractionalDigits значение 5
46 Возвращает &FloatFormat
```

<a id="sym-101268"></a>

## UE::Audio::Insights::FSlateStyle::GetLinearVolumeFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 49 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetLinearVolumeFloatFormat() const
```

AST · строки 49–57

```
51 Объявляет — static FNumberFormattingOptions FloatFormat;
52 Записывает в FloatFormat.MinimumIntegralDigits значение 1
53 Записывает в FloatFormat.MaximumIntegralDigits значение 3
54 Записывает в FloatFormat.MinimumFractionalDigits значение 3
55 Записывает в FloatFormat.MaximumFractionalDigits значение 3
56 Возвращает &FloatFormat
```

<a id="sym-101269"></a>

## UE::Audio::Insights::FSlateStyle::GetDefaultFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 59 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetDefaultFloatFormat() const
```

AST · строки 59–66

```
61 Объявляет — static FNumberFormattingOptions FloatFormat;
62 Записывает в FloatFormat.MinimumIntegralDigits значение 1
63 Записывает в FloatFormat.MinimumFractionalDigits значение 4
64 Записывает в FloatFormat.MaximumFractionalDigits значение 4
65 Возвращает &FloatFormat
```

<a id="sym-101270"></a>

## UE::Audio::Insights::FSlateStyle::GetDistanceFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 68 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetDistanceFloatFormat() const
```

AST · строки 68–75

```
70 Объявляет — static FNumberFormattingOptions FloatFormat;
71 Записывает в FloatFormat.MinimumIntegralDigits значение 1
72 Записывает в FloatFormat.MinimumFractionalDigits значение 0
73 Записывает в FloatFormat.MaximumFractionalDigits значение 0
74 Возвращает &FloatFormat
```

<a id="sym-101271"></a>

## UE::Audio::Insights::FSlateStyle::GetFreqFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 77 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetFreqFloatFormat() const
```

AST · строки 77–85

```
79 Объявляет — static FNumberFormattingOptions FloatFormat;
80 Записывает в FloatFormat.MinimumIntegralDigits значение 1
81 Записывает в FloatFormat.MaximumIntegralDigits значение 5
82 Записывает в FloatFormat.MinimumFractionalDigits значение 0
83 Записывает в FloatFormat.MaximumFractionalDigits значение 2
84 Возвращает &FloatFormat
```

<a id="sym-101272"></a>

## UE::Audio::Insights::FSlateStyle::GetPitchFloatFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 87 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetPitchFloatFormat() const
```

AST · строки 87–95

```
89 Объявляет — static FNumberFormattingOptions FloatFormat;
90 Записывает в FloatFormat.MinimumIntegralDigits значение 1
91 Записывает в FloatFormat.MaximumIntegralDigits значение 3
92 Записывает в FloatFormat.MinimumFractionalDigits значение 3
93 Записывает в FloatFormat.MaximumFractionalDigits значение 3
94 Возвращает &FloatFormat
```

<a id="sym-101273"></a>

## UE::Audio::Insights::FSlateStyle::GetTimeFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 97 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetTimeFormat() const
```

AST · строки 97–104

```
99 Объявляет — static FNumberFormattingOptions FloatFormat;
100 Записывает в FloatFormat.MinimumIntegralDigits значение 1
101 Записывает в FloatFormat.MinimumFractionalDigits значение 3
102 Записывает в FloatFormat.MaximumFractionalDigits значение 3
103 Возвращает &FloatFormat
```

<a id="sym-101274"></a>

## UE::Audio::Insights::FSlateStyle::GetShortTimeFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 106 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetShortTimeFormat() const
```

AST · строки 106–113

```
108 Объявляет — static FNumberFormattingOptions FloatFormat;
109 Записывает в FloatFormat.MinimumIntegralDigits значение 1
110 Записывает в FloatFormat.MinimumFractionalDigits значение 1
111 Записывает в FloatFormat.MaximumFractionalDigits значение 1
112 Возвращает &FloatFormat
```

<a id="sym-101275"></a>

## UE::Audio::Insights::FSlateStyle::GetRelativeRenderCostFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 115 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetRelativeRenderCostFormat() const
```

AST · строки 115–123

```
117 Объявляет — static FNumberFormattingOptions FloatFormat;
118 Записывает в FloatFormat.MinimumIntegralDigits значение 1
119 Записывает в FloatFormat.MaximumIntegralDigits значение 3
120 Записывает в FloatFormat.MinimumFractionalDigits значение 2
121 Записывает в FloatFormat.MaximumFractionalDigits значение 2
122 Возвращает &FloatFormat
```

<a id="sym-101276"></a>

## UE::Audio::Insights::FSlateStyle::GetMemoryFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 125 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetMemoryFormat() const
```

AST · строки 125–132

```
127 Объявляет — static FNumberFormattingOptions FloatFormat;
128 Записывает в FloatFormat.MinimumIntegralDigits значение 1
129 Записывает в FloatFormat.MinimumFractionalDigits значение 1
130 Записывает в FloatFormat.MaximumFractionalDigits значение 1
131 Возвращает &FloatFormat
```

<a id="sym-101277"></a>

## UE::Audio::Insights::FSlateStyle::GetSendLevelFormat

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 134 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::FSlateStyle::GetSendLevelFormat() const
```

AST · строки 134–141

```
136 Объявляет — static FNumberFormattingOptions FloatFormat;
137 Записывает в FloatFormat.MinimumIntegralDigits значение 1
138 Записывает в FloatFormat.MinimumFractionalDigits значение 1
139 Записывает в FloatFormat.MaximumFractionalDigits значение 2
140 Возвращает &FloatFormat
```

<a id="sym-101278"></a>

## UE::Audio::Insights::FSlateStyle::FormatSecondsAsTime

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 143 · function

```
FText UE::Audio::Insights::FSlateStyle::FormatSecondsAsTime(float InTimeSec) const
```

AST · строки 143–146

```
145 Возвращает FText::Format(LOCTEXT("TimeInSecondsFormat", "{0}s"), FText::AsNumber(InTimeSec, GetTimeFormat()))
```

<a id="sym-101279"></a>

## UE::Audio::Insights::FSlateStyle::FormatTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 148 · prototype

```
FText UE::Audio::Insights::FSlateStyle::FormatTimestamp(const double InSeconds) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99320)

<a id="sym-101280"></a>

## UE::Audio::Insights::FSlateStyle::FormatMillisecondsAsTime

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 150 · function

```
FText UE::Audio::Insights::FSlateStyle::FormatMillisecondsAsTime(float InTimeMS) const
```

AST · строки 150–153

```
152 Возвращает FText::Format(LOCTEXT("TimeInMillisecondsFormat", "{0}ms"), FText::AsNumber(InTimeMS, GetTimeFormat()))
```

<a id="sym-101281"></a>

## UE::Audio::Insights::FSlateStyle::FormatMemoryAsMegabytes

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 155 · function

```
FText UE::Audio::Insights::FSlateStyle::FormatMemoryAsMegabytes(const float InMemoryMB) const
```

AST · строки 155–158

```
157 Возвращает FText::Format(LOCTEXT("MemoryInMegabytesFormat", "{0}mb"), FText::AsNumber(InMemoryMB, GetMemoryFormat()))
```

<a id="sym-101282"></a>

## UE::Audio::Insights::FSlateStyle::GetSearchBoxMaxHeight

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 160 · function

```
float UE::Audio::Insights::FSlateStyle::GetSearchBoxMaxHeight() const
```

AST · строки 160–163

```
162 Возвращает 22.0f
```

<a id="sym-101283"></a>

## UE::Audio::Insights::FSlateStyle::CreateIcon

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 165 · function

```
FSlateIcon UE::Audio::Insights::FSlateStyle::CreateIcon(FName InName) const
```

AST · строки 165–168

```
167 Возвращает { GetStyleName(), InName }
```

<a id="sym-101284"></a>

## UE::Audio::Insights::FSlateStyle::GetBrushEnsured

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 170 · function

```
const FSlateBrush & UE::Audio::Insights::FSlateStyle::GetBrushEnsured(FName InName) const
```

Границы Ctags · строки 170–188

```
172 Объявляет — const ISlateStyle* AudioInsightsStyle = FSlateStyleRegistry::FindSlateStyle(GetStyleName());
173 Если (ensureMsgf(AudioInsightsStyle, TEXT("Missing slate style '%s'"), *GetStyleName().ToString()))
175   Объявляет — const FSlateBrush* Brush = AudioInsightsStyle->GetBrush(InName);
176   Если (ensureMsgf(Brush, TEXT("Missing brush '%s'"), *InName.ToString()))
178     Возвращает *Brush
182 Если (const FSlateBrush* NoBrush = FAppStyle::GetBrush("NoBrush"))
184   Возвращает *NoBrush
187 Возвращает *DefaultBrush
```

<a id="sym-101285"></a>

## UE::Audio::Insights::FSlateStyle::CreateButtonContentWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 190 · prototype

```
TSharedRef<SBox> UE::Audio::Insights::FSlateStyle::CreateButtonContentWidget(const FName & IconName=FName (),const FText & Label=FText::GetEmpty (),const FName & TextStyle=TEXT ("ButtonText"),const float HeightOverride=16.0f) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99321)

<a id="sym-101286"></a>

## UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 191 · prototype

```
TSharedRef<SBox> UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent(const FName & IconName,const FName & TextStyle,TFunction<FSlateColor ()> ColorFunction,TFunction<FText ()> TextFunction,const float HeightOverride=16.0f) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99322)

<a id="sym-101287"></a>

## UE::Audio::Insights::FSlateStyle::FSlateStyle

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 193 · function

```
UE::Audio::Insights::FSlateStyle::FSlateStyle()
```

AST · строки 193–353

```
194 Инициализирует — : FSlateStyleSet(GetStyleName())
196 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
198 Объявляет — const FString PluginsDir = FPaths::EnginePluginsDir();
200 Вызывает SetContentRoot(PluginsDir / TEXT("AudioInsights/Content"))
201 Вызывает SetCoreContentRoot(PluginsDir / TEXT("Slate"))
205 Вызывает Set("AudioInsights.Analyzers.BackgroundColor", FLinearColor(0.0075f, 0.0075f, 0.0075f, 1.0f))
208 Объявляет — const FVector2D Icon12(12.0f, 12.0f);
209 Объявляет — const FVector2D Icon16(16.0f, 16.0f);
210 Объявляет — const FVector2D Icon20(20.0f, 20.0f);
211 Объявляет — const FVector2D Icon24(24.0f, 24.0f);
212 Объявляет — const FVector2D Icon64(64.0f, 64.0f);
214 Вызывает Set("AudioInsights.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_insights_icon"), Icon16))
215 Вызывает Set("AudioInsights.Icon.ClearLog", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_clear_log"), Icon20))
216 Вызывает Set("AudioInsights.Icon.ContentBrowser", new IMAGE_BRUSH_SVG(TEXT("Icons/content_browser"), Icon20))
217 Вызывает Set("AudioInsights.Icon.CheckBoxCheck", new IMAGE_BRUSH_SVG(TEXT("Icons/checkboxcheck"), Icon16))
218 Вызывает Set("AudioInsights.Icon.CheckBoxIndeterminate", new IMAGE_BRUSH_SVG(TEXT("Icons/checkboxindeterminate"), Icon16))
219 Вызывает Set("AudioInsights.Icon.Dashboard", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_dashboard"), Icon16))
220 Вызывает Set("AudioInsights.Icon.Details", new IMAGE_BRUSH_SVG(TEXT("Icons/details"), Icon16))
221 Вызывает Set("AudioInsights.Icon.Documentation", new IMAGE_BRUSH_SVG(TEXT("Icons/documentation"), Icon16))
222 Вызывает Set("AudioInsights.Icon.Event", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_event"), Icon16))
223 Вызывает Set("AudioInsights.Icon.ExpandArrowDown", new IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12))
224 Вызывает Set("AudioInsights.Icon.ExpandArrowUp", new IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_up"), Icon12))
225 Вызывает Set("AudioInsights.Icon.Log", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_log"), Icon16))
226 Вызывает Set("AudioInsights.Icon.OnlyTraceAudioChannels", new IMAGE_BRUSH_SVG(TEXT("Icons/only_trace_audio_channels"), Icon16))
227 Вызывает Set("AudioInsights.Icon.Open", new IMAGE_BRUSH_SVG(TEXT("Icons/open"), Icon20))
228 Вызывает Set("AudioInsights.Icon.Pause", new IMAGE_BRUSH_SVG(TEXT("Icons/pause"), Icon20))
229 Вызывает Set("AudioInsights.Icon.Record.Active", new IMAGE_BRUSH_SVG(TEXT("Icons/record_active"), Icon20))
230 Вызывает Set("AudioInsights.Icon.Record.Inactive", new IMAGE_BRUSH_SVG(TEXT("Icons/record_inactive"), Icon20))
231 Вызывает Set("AudioInsights.Icon.Settings", new IMAGE_BRUSH_SVG(TEXT("Icons/settings"), Icon20))
232 Вызывает Set("AudioInsights.Icon.Sources", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_sources"), Icon16))
233 Вызывает Set("AudioInsights.Icon.Sources.Plots", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_sources_plots"), Icon20))
234 Вызывает Set("AudioInsights.Icon.Start.Active", new IMAGE_BRUSH_SVG(TEXT("Icons/start_active"), Icon20))
235 Вызывает Set("AudioInsights.Icon.Start.Inactive", new IMAGE_BRUSH_SVG(TEXT("Icons/start_inactive"), Icon20))
236 Вызывает Set("AudioInsights.Icon.Stop.Active", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_active"), Icon20))
237 Вызывает Set("AudioInsights.Icon.Stop.Inactive", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_inactive"), Icon20))
238 Вызывает Set("AudioInsights.Icon.Submix", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_submix"), Icon16))
239 Вызывает Set("AudioInsights.Icon.Trace", new IMAGE_BRUSH_SVG(TEXT("Icons/trace"), Icon16))
240 Вызывает Set("AudioInsights.Icon.Trace.CacheSnapshot", new IMAGE_BRUSH_SVG(TEXT("Icons/cache_snapshot"), Icon16))
241 Вызывает Set("AudioInsights.Icon.Trace.Bookmark", new IMAGE_BRUSH_SVG(TEXT("Icons/bookmark"), Icon16))
242 Вызывает Set("AudioInsights.Icon.VirtualLoop", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_virtualloop"), Icon16))
243 Вызывает Set("AudioInsights.Icon.Viewport", new IMAGE_BRUSH_SVG(TEXT("Icons/viewport"), Icon16))
244 Вызывает Set("AudioInsights.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/audio_insights"), Icon16))
249 Вызывает Set("TreeDashboard.TableViewRow", FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)) )
258 Вызывает Set("AudioInsights.Icon.CacheControls.CachePause", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CachePause"), Icon20))
259 Вызывает Set("AudioInsights.Icon.CacheControls.CacheResume", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CacheResume"), Icon20))
260 Вызывает Set("AudioInsights.Icon.CacheControls.CacheStop", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CacheStop"), Icon20))
261 Вызывает Set("AudioInsights.Icon.CacheControls.CacheNudgeBackward", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CacheNudgeBackward"), Icon20))
262 Вызывает Set("AudioInsights.Icon.CacheControls.CacheNudgeForward", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CacheNudgeForward"), Icon20))
263 Вызывает Set("AudioInsights.Icon.CacheControls.CacheFollowPlayhead", new IMAGE_BRUSH_SVG(TEXT("Icons/CacheControls/CacheFollowPlayhead"), Icon20))
267 Вызывает Set("AudioInsights.Icon.SoundDashboard.Browse", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/browse"), Icon16))
268 Вызывает Set("AudioInsights.Icon.SoundDashboard.Edit", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/edit"), Icon16))
269 Вызывает Set("AudioInsights.Icon.SoundDashboard.Filter", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/filter"), Icon16))
270 Вызывает Set("AudioInsights.Icon.SoundDashboard.Info", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/info"), Icon16))
271 Вызывает Set("AudioInsights.Icon.SoundDashboard.MetaSound", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/metasound"), Icon16))
272 Вызывает Set("AudioInsights.Icon.SoundDashboard.Mute", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/mute"), Icon16))
273 Вызывает Set("AudioInsights.Icon.SoundDashboard.Pin", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/pin"), Icon16))
274 Вызывает Set("AudioInsights.Icon.SoundDashboard.Plots", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/plots"), Icon16))
275 Вызывает Set("AudioInsights.Icon.SoundDashboard.ProceduralSource", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/proceduralsource"), Icon16))
276 Вызывает Set("AudioInsights.Icon.SoundDashboard.Reset", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/reset"), Icon16))
277 Вызывает Set("AudioInsights.Icon.SoundDashboard.Solo", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/solo"), Icon16))
278 Вызывает Set("AudioInsights.Icon.SoundDashboard.SoundCue", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/soundcue"), Icon16))
279 Вызывает Set("AudioInsights.Icon.SoundDashboard.SoundWave", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/soundwave"), Icon16))
280 Вызывает Set("AudioInsights.Icon.SoundDashboard.Tab", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/tab"), Icon16))
281 Вызывает Set("AudioInsights.Icon.SoundDashboard.Transparent", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/transparent"), Icon16))
282 Вызывает Set("AudioInsights.Icon.SoundDashboard.Visible", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/visible"), Icon16))
283 Вызывает Set("AudioInsights.Icon.SoundDashboard.Invisible", new IMAGE_BRUSH_SVG(TEXT("Icons/SoundDashboard/invisible"), Icon16))
286 Вызывает Set("AudioInsights.Icon.EventLog.MarkedForDelete", new IMAGE_BRUSH_SVG(TEXT("Icons/EventLog/cache_marked_for_delete"), Icon16))
289 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignHorizontalBottom", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_horizontal_bottom"), Icon16))
290 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignHorizontalCenter", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_horizontal_center"), Icon16))
291 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignHorizontalTop", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_horizontal_top"), Icon16))
292 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignVerticalCenter", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_vertical_center"), Icon16))
293 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignVerticalLeft", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_vertical_left"), Icon16))
294 Вызывает Set("AudioInsights.Icon.SignalFlow.AlignVerticalRight", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/align_vertical_right"), Icon16))
296 Вызывает Set("AudioInsights.Icon.SignalFlow.CenterView", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/center_view"), Icon16))
297 Вызывает Set("AudioInsights.Icon.SignalFlow.HighlightPath", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/highlight_path"), Icon16))
298 Вызывает Set("AudioInsights.Icon.SignalFlow.HorizontalFlow", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/horizontal_flow"), Icon16))
299 Вызывает Set("AudioInsights.Icon.SignalFlow.NodeDetails", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/node_details"), Icon16))
300 Вызывает Set("AudioInsights.Icon.SignalFlow.Settings", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/settings"), Icon16))
302 Вызывает Set("AudioInsights.Icon.SignalFlow.Pill", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/pill"), Icon16))
303 Вызывает Set("AudioInsights.Icon.SignalFlow.Connected", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/pin_trigger_connected"), Icon16))
304 Вызывает Set("AudioInsights.Icon.SignalFlow.Disconnected", new IMAGE_BRUSH_SVG(TEXT("Icons/SignalFlow/pin_trigger_disconnected"), Icon16))
308 Вызывает Set("AudioInsights.Icon.Modulation.ControlBus", new IMAGE_BRUSH(TEXT("Icons/Modulation/SoundControlBus"), Icon16))
309 Вызывает Set("AudioInsights.Icon.Modulation.ControlBusMix", new IMAGE_BRUSH(TEXT("Icons/Modulation/SoundControlBusMix"), Icon16))
310 Вызывает Set("AudioInsights.Icon.Modulation.Generator", new IMAGE_BRUSH(TEXT("Icons/Modulation/SoundModulationGenerator"), Icon16))
311 Вызывает Set("AudioInsights.Icon.Modulation.Parameter", new IMAGE_BRUSH(TEXT("Icons/Modulation/SoundModulationParameter"), Icon16))
312 Вызывает Set("AudioInsights.Icon.Modulation.ParameterPatch", new IMAGE_BRUSH(TEXT("Icons/Modulation/SoundModulationPatch"), Icon16))
315 Вызывает Set("SoundDashboard.MetaSoundColor", FLinearColor(0.008f, 0.76f, 0.078f))
316 Вызывает Set("SoundDashboard.SoundCueColor", FLinearColor(0.022f, 0.49f, 0.98f))
317 Вызывает Set("SoundDashboard.ProceduralSourceColor", FLinearColor(0.98f, 0.32f, 0.006f))
318 Вызывает Set("SoundDashboard.SoundWaveColor", FLinearColor(0.12f, 0.093f, 0.64f))
319 Вызывает Set("SoundDashboard.SoundCueTemplateColor", FLinearColor(0.98f, 0.01f, 0.01f))
320 Вызывает Set("SoundDashboard.PinnedColor", FLinearColor(0.9f, 0.9f, 0.9f))
321 Вызывает Set("SoundDashboard.HiddenColor", FLinearColor(0.4f, 0.4f, 0.4f))
324 Объявляет — const FSlateRoundedBoxBrush RoundedWhiteAlphaBrush(FLinearColor(1.0f, 1.0f, 1.0f, 0.1f), 5.0f);
326 Вызывает Set("SoundDashboard.MuteSoloButton", FCheckBoxStyle(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("TransparentCheckBox")) .SetPadding(FMargin(5.0f, 2.0f, 5.0f, 2.0f)) .SetCheckedHoveredImage(RoundedWhiteAlphaBrush) .SetUncheckedHoveredImage(RoundedWhiteAlphaBrush) )
332 Вызывает Set("AudioInsights.LeftExpandArrowToggle", FCheckBoxStyle(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("TransparentCheckBox")) .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetCheckedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::Foreground)) .SetCheckedHoveredImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::ForegroundHover)) .SetCheckedPressedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::ForegroundHover)) .SetUncheckedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_left"), Icon12, FStyleColors::Foreground)) .SetUncheckedHoveredImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_left"), Icon12, FStyleColors::ForegroundHover)) .SetUncheckedPressedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_left"), Icon12, FStyleColors::ForegroundHover)) )
342 Вызывает Set("AudioInsights.RightExpandArrowToggle", FCheckBoxStyle(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("TransparentCheckBox")) .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetCheckedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::Foreground)) .SetCheckedHoveredImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::ForegroundHover)) .SetCheckedPressedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_down"), Icon12, FStyleColors::ForegroundHover)) .SetUncheckedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_right"), Icon12, FStyleColors::Foreground)) .SetUncheckedHoveredImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_right"), Icon12, FStyleColors::ForegroundHover)) .SetUncheckedPressedImage(IMAGE_BRUSH_SVG(TEXT("Icons/expand_arrow_right"), Icon12, FStyleColors::ForegroundHover)) )
352 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-101288"></a>

## UE::Audio::Insights::FSlateStyle::~FSlateStyle

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsStyle.h, строка 355 · function

```
UE::Audio::Insights::FSlateStyle::~FSlateStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-101289"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetMessageCacheAndProcessingStatus

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 47 · function

```
ECacheAndProcess UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetMessageCacheAndProcessingStatus() const
```

AST · строки 47–47

```
47 Возвращает CacheAndProcessMessageStatus
```

<a id="sym-101290"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::TryGetSystemControllingTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 48 · function

```
TOptional<ESystemControllingTimeMarker> UE::Audio::Insights::FAudioInsightsTimingViewExtender::TryGetSystemControllingTimeMarker() const
```

AST · строки 48–48

```
48 Возвращает SystemControllingTime
```

<a id="sym-101291"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetCurrentTraceDurationSeconds

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 50 · prototype

```
UE_API double UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetCurrentTraceDurationSeconds() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99332)

<a id="sym-101292"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::PauseTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 52 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsTimingViewExtender::PauseTimeMarker(const double InTimestamp,const ESystemControllingTimeMarker InControllingSystem,TOptional<TRange<double>> InPlottingRange=TOptional<TRange<double>> ())
```

[Разбор связанной реализации](symbols-0100.md#sym-99334)

<a id="sym-101293"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::ResumeTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 53 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsTimingViewExtender::ResumeTimeMarker()
```

[Разбор связанной реализации](symbols-0100.md#sym-99328)

<a id="sym-101294"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 55 · prototype

```
UE::Audio::Insights::FAudioInsightsTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTimingViewTimeMarkerChanged,double)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimingViewTimeMarkerChanged,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101295"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 58 · prototype

```
UE::Audio::Insights::FAudioInsightsTimingViewExtender::DECLARE_MULTICAST_DELEGATE(FOnTimeControlMethodReset)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimeControlMethodReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101296"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopProcessingNewMessages

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 66 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopProcessingNewMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99329)

Комментарий исходника

```
AudioInsights Internal:
```

<a id="sym-101297"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopCachingAndProcessingNewMessages

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 67 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopCachingAndProcessingNewMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99330)

<a id="sym-101298"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetPlottingRange

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 68 · prototype

```
TRange<double> UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetPlottingRange() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99331)

<a id="sym-101299"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 70 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToTraceModule(FTraceModule & InTraceModule)
```

[Разбор связанной реализации](symbols-0100.md#sym-99335)

<a id="sym-101300"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 71 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromTraceModule(FTraceModule & InTraceModule)
```

[Разбор связанной реализации](symbols-0100.md#sym-99336)

<a id="sym-101301"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 73 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToCacheManager(FAudioInsightsCacheManager & InCacheManager)
```

[Разбор связанной реализации](symbols-0100.md#sym-99337)

<a id="sym-101302"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 74 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromCacheManager(FAudioInsightsCacheManager & InCacheManager)
```

[Разбор связанной реализации](symbols-0100.md#sym-99338)

<a id="sym-101303"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnBeginSession

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 78 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99325)

Комментарий исходника

```
Insights::ITimingViewExtender interface
```

<a id="sym-101304"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnEndSession

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 79 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99326)

<a id="sym-101305"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::Tick

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 80 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99327)

<a id="sym-101306"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 82 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99340)

<a id="sym-101307"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 83 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnAnalysisStarting(const double Timestamp)
```

[Разбор связанной реализации](symbols-0100.md#sym-99339)

<a id="sym-101308"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::SetPausedTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 88 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::SetPausedTimeMarker(const double InTimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99333)

<a id="sym-101309"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::ApplyStopCacheWhenPausedBehaviour

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 89 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::ApplyStopCacheWhenPausedBehaviour()
```

[Разбор связанной реализации](symbols-0100.md#sym-99341)

<a id="sym-101310"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTimingViewExtender.h, строка 90 · prototype

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten(const double NewCacheStartTimestamp)
```

[Разбор связанной реализации](symbols-0100.md#sym-99342)

<a id="sym-101311"></a>

## UE::Audio::Insights::FToolbarWidgets::FToolbarWidgets

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 17 · prototype

```
UE::Audio::Insights::FToolbarWidgets::FToolbarWidgets()
```

[Разбор связанной реализации](symbols-0100.md#sym-99346)

<a id="sym-101312"></a>

## UE::Audio::Insights::FToolbarWidgets::~FToolbarWidgets

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 18 · prototype

```
UE::Audio::Insights::FToolbarWidgets::~FToolbarWidgets()
```

[Разбор связанной реализации](symbols-0100.md#sym-99347)

<a id="sym-101313"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheLabelWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99354)

<a id="sym-101314"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99355)

<a id="sym-101315"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99360)

<a id="sym-101316"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99365)

<a id="sym-101317"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99370)

<a id="sym-101318"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99375)

<a id="sym-101319"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99377)

<a id="sym-101320"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99379)

<a id="sym-101321"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99381)

<a id="sym-101322"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99385)

<a id="sym-101323"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99389)

<a id="sym-101324"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99387)

<a id="sym-101325"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget()
```

[Разбор связанной реализации](symbols-0100.md#sym-99408)

<a id="sym-101326"></a>

## UE::Audio::Insights::FToolbarWidgets::InitializeDelegates

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 35 · prototype

```
void UE::Audio::Insights::FToolbarWidgets::InitializeDelegates()
```

[Разбор связанной реализации](symbols-0100.md#sym-99348)

<a id="sym-101327"></a>

## UE::Audio::Insights::FToolbarWidgets::DeinitializeDelegates

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 36 · prototype

```
void UE::Audio::Insights::FToolbarWidgets::DeinitializeDelegates()
```

[Разбор связанной реализации](symbols-0100.md#sym-99349)

<a id="sym-101328"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0100.md#sym-99396)

<a id="sym-101329"></a>

## UE::Audio::Insights::FToolbarWidgets::GetCurrentRelativeTime

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 40 · prototype

```
double UE::Audio::Insights::FToolbarWidgets::GetCurrentRelativeTime() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99350)

<a id="sym-101330"></a>

## UE::Audio::Insights::FToolbarWidgets::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 41 · prototype

```
void UE::Audio::Insights::FToolbarWidgets::OnAnalysisStarting(const double Timestamp)
```

[Разбор связанной реализации](symbols-0100.md#sym-99351)

<a id="sym-101331"></a>

## UE::Audio::Insights::FToolbarWidgets::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 42 · prototype

```
void UE::Audio::Insights::FToolbarWidgets::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99352)

<a id="sym-101332"></a>

## UE::Audio::Insights::FToolbarWidgets::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsToolbarWidgets.h, строка 43 · prototype

```
void UE::Audio::Insights::FToolbarWidgets::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0100.md#sym-99353)

<a id="sym-101333"></a>

## UE::Audio::Insights::FRewindDebuggerAudioInsightsRuntime::RecordingStarted

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 29 · prototype

```
void UE::Audio::Insights::FRewindDebuggerAudioInsightsRuntime::RecordingStarted()
```

[Разбор связанной реализации](symbols-0100.md#sym-99413)

<a id="sym-101334"></a>

## UE::Audio::Insights::FTraceModule::FTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 35 · prototype

```
UE_API UE::Audio::Insights::FTraceModule::FTraceModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99414)

<a id="sym-101335"></a>

## UE::Audio::Insights::FTraceModule::~FTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 36 · prototype

```
UE::Audio::Insights::FTraceModule::~FTraceModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99415)

<a id="sym-101336"></a>

## UE::Audio::Insights::FTraceModule::GetModuleInfo

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 39 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0100.md#sym-99416)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-101337"></a>

## UE::Audio::Insights::FTraceModule::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 40 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0100.md#sym-99432)

<a id="sym-101338"></a>

## UE::Audio::Insights::FTraceModule::GetLoggers

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 41 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0100.md#sym-99447)

<a id="sym-101339"></a>

## UE::Audio::Insights::FTraceModule::GenerateReports

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 42 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0100.md#sym-99448)

<a id="sym-101340"></a>

## UE::Audio::Insights::FTraceModule::GetCommandLineArgument

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 43 · function

```
const TCHAR * UE::Audio::Insights::FTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "audiotrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TEXT("audiotrace")
```

<a id="sym-101341"></a>

## UE::Audio::Insights::FTraceModule::FindAudioTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 47 · function

```
TSharedPtr<TraceProviderType> UE::Audio::Insights::FTraceModule::FindAudioTraceProvider() const
```

AST · строки 47–50

```
49 Возвращает StaticCastSharedPtr<TraceProviderType>(TraceProviders.FindRef(TraceProviderType::GetName_Static()))
```

<a id="sym-101342"></a>

## UE::Audio::Insights::FTraceModule::AddTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 52 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::AddTraceProvider(TSharedPtr<FTraceProviderBase> TraceProvider)
```

[Разбор связанной реализации](symbols-0100.md#sym-99417)

<a id="sym-101343"></a>

## UE::Audio::Insights::FTraceModule::StartTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 54 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::StartTraceAnalysis(const bool bInOnlyTraceAudioChannels,const ETraceMode InTraceMode)
```

[Разбор связанной реализации](symbols-0100.md#sym-99433)

<a id="sym-101344"></a>

## UE::Audio::Insights::FTraceModule::IsTraceAnalysisActive

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 55 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::IsTraceAnalysisActive() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99437)

<a id="sym-101345"></a>

## UE::Audio::Insights::FTraceModule::StopTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 56 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::StopTraceAnalysis()
```

[Разбор связанной реализации](symbols-0100.md#sym-99434)

<a id="sym-101346"></a>

## UE::Audio::Insights::FTraceModule::OnOnlyTraceAudioChannelsStateChanged

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 57 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::OnOnlyTraceAudioChannelsStateChanged(const bool bOnlyTraceAudioChannels)
```

[Разбор связанной реализации](symbols-0100.md#sym-99436)

<a id="sym-101347"></a>

## UE::Audio::Insights::FTraceModule::AudioChannelsCanBeManuallyEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 59 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::AudioChannelsCanBeManuallyEnabled() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99438)

<a id="sym-101348"></a>

## UE::Audio::Insights::FTraceModule::ExecuteConsoleCommand

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 61 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::ExecuteConsoleCommand(const FString & InCommandStr) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99444)

<a id="sym-101349"></a>

## UE::Audio::Insights::FTraceModule::SaveCacheSnapshot

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 63 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::SaveCacheSnapshot()
```

[Разбор связанной реализации](symbols-0100.md#sym-99445)

<a id="sym-101350"></a>

## UE::Audio::Insights::FTraceModule::GetTraceMode

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 65 · prototype

```
UE_API ETraceMode UE::Audio::Insights::FTraceModule::GetTraceMode() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99446)

<a id="sym-101351"></a>

## UE::Audio::Insights::FTraceModule::InitializeSessionInfo

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 68 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::InitializeSessionInfo(const TraceServices::FSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0100.md#sym-99439)

<a id="sym-101352"></a>

## UE::Audio::Insights::FTraceModule::RequestChannelUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 69 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::RequestChannelUpdate()
```

[Разбор связанной реализации](symbols-0100.md#sym-99440)

<a id="sym-101353"></a>

## UE::Audio::Insights::FTraceModule::ResetTicker

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 70 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::ResetTicker()
```

[Разбор связанной реализации](symbols-0100.md#sym-99441)

<a id="sym-101354"></a>

## UE::Audio::Insights::FTraceModule::TraceControllerIsAvailable

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 71 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::TraceControllerIsAvailable() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99442)

<a id="sym-101355"></a>

## UE::Audio::Insights::FTraceModule::IsAudioInsightsTrace

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 73 · function

```
bool UE::Audio::Insights::FTraceModule::IsAudioInsightsTrace() const
```

AST · строки 73–73

```
73 Возвращает bIsAudioInsightsTrace
```

<a id="sym-101356"></a>

## UE::Audio::Insights::FTraceModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 76 · prototype

```
UE::Audio::Insights::FTraceModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAnalysisStarting,const double)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnalysisStarting,const double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101357"></a>

## UE::Audio::Insights::FTraceModule::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 80 · prototype

```
UE_API const FName UE::Audio::Insights::FTraceModule::GetName()
```

[Разбор связанной реализации](symbols-0100.md#sym-99418)

<a id="sym-101358"></a>

## UE::Audio::Insights::FTraceModule::DisableAllTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 82 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::DisableAllTraceChannels()
```

[Разбор связанной реализации](symbols-0100.md#sym-99419)

<a id="sym-101359"></a>

## UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 83 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels()
```

[Разбор связанной реализации](symbols-0100.md#sym-99421)

<a id="sym-101360"></a>

## UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 85 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99423)

<a id="sym-101361"></a>

## UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 87 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels()
```

[Разбор связанной реализации](symbols-0100.md#sym-99425)

<a id="sym-101362"></a>

## UE::Audio::Insights::FTraceModule::RestoreCachedChannels

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 88 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::RestoreCachedChannels() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99427)

<a id="sym-101363"></a>

## UE::Audio::Insights::FTraceModule::IsSessionInfoAvailable

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 91 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::IsSessionInfoAvailable() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99428)

<a id="sym-101364"></a>

## UE::Audio::Insights::FTraceModule::GetAudioTracesAreEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 92 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::GetAudioTracesAreEnabled() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99429)

<a id="sym-101365"></a>

## UE::Audio::Insights::FTraceModule::SendDiscoveryRequestToTraceController

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 93 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::SendDiscoveryRequestToTraceController() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99430)

<a id="sym-101366"></a>

## UE::Audio::Insights::FTraceModule::OnSessionsUpdated

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 94 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::OnSessionsUpdated()
```

[Разбор связанной реализации](symbols-0100.md#sym-99443)

<a id="sym-101367"></a>

## UE::Audio::Insights::FTraceModule::Tick

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 96 · prototype

```
UE_API bool UE::Audio::Insights::FTraceModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0100.md#sym-99431)

<a id="sym-101368"></a>

## UE::Audio::Insights::FTraceModule::OnTraceStopped

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceModule.h, строка 98 · prototype

```
UE_API void UE::Audio::Insights::FTraceModule::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

[Разбор связанной реализации](symbols-0100.md#sym-99435)

<a id="sym-101369"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 30 · prototype

```
UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase()
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-101370"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 31 · prototype

```
UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase(FName InName)
```

[Разбор связанной реализации](symbols-0100.md#sym-99449)

<a id="sym-101371"></a>

## UE::Audio::Insights::FTraceProviderBase::~FTraceProviderBase

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 33 · prototype

```
UE::Audio::Insights::FTraceProviderBase::~FTraceProviderBase()
```

[Разбор связанной реализации](symbols-0100.md#sym-99450)

<a id="sym-101372"></a>

## UE::Audio::Insights::FTraceProviderBase::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 35 · prototype

```
Trace::IAnalyzer * UE::Audio::Insights::FTraceProviderBase::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101373"></a>

## UE::Audio::Insights::FTraceProviderBase::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 36 · prototype

```
FName UE::Audio::Insights::FTraceProviderBase::GetName() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99451)

<a id="sym-101374"></a>

## UE::Audio::Insights::FTraceProviderBase::Reset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 38 · function

```
void UE::Audio::Insights::FTraceProviderBase::Reset()
```

AST · строки 38–42

```
40 Записывает в LastUpdateId значение 0
41 Записывает в LastMessageId значение 0
```

<a id="sym-101375"></a>

## UE::Audio::Insights::FTraceProviderBase::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 44 · function

```
void UE::Audio::Insights::FTraceProviderBase::OnTraceChannelsEnabled()
```

AST · строки 44–48

```
46 Записывает в LastUpdateId значение 0
47 Записывает в LastMessageId значение 0
```

<a id="sym-101376"></a>

## UE::Audio::Insights::FTraceProviderBase::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 50 · function

```
bool UE::Audio::Insights::FTraceProviderBase::ProcessMessages()
```

AST · строки 50–54

```
52 Записывает в LastUpdateId значение LastMessageId
53 Возвращает true
```

<a id="sym-101377"></a>

## UE::Audio::Insights::FTraceProviderBase::ProcessManuallyUpdatedEntries

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 56 · function

```
bool UE::Audio::Insights::FTraceProviderBase::ProcessManuallyUpdatedEntries()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-101378"></a>

## UE::Audio::Insights::FTraceProviderBase::GetLastUpdateId

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 61 · function

```
uint64 UE::Audio::Insights::FTraceProviderBase::GetLastUpdateId() const
```

AST · строки 61–64

```
63 Возвращает LastUpdateId
```

<a id="sym-101379"></a>

## UE::Audio::Insights::FTraceProviderBase::IsUpdated

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 66 · function

```
bool UE::Audio::Insights::FTraceProviderBase::IsUpdated() const
```

AST · строки 66–69

```
68 Возвращает GetLastMessageId() == LastUpdateId
```

<a id="sym-101380"></a>

## UE::Audio::Insights::FTraceProviderBase::ShouldForceUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 71 · function

```
bool UE::Audio::Insights::FTraceProviderBase::ShouldForceUpdate() const
```

AST · строки 71–74

```
73 Возвращает bForceUpdate
```

<a id="sym-101381"></a>

## UE::Audio::Insights::FTraceProviderBase::ResetShouldForceUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 76 · function

```
void UE::Audio::Insights::FTraceProviderBase::ResetShouldForceUpdate()
```

Выполняет присваивание bForceUpdate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в bForceUpdate значение false
```

<a id="sym-101382"></a>

## UE::Audio::Insights::FTraceProviderBase::InitSessionCachedMessages

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 82 · function

```
void UE::Audio::Insights::FTraceProviderBase::InitSessionCachedMessages(TraceServices::IAnalysisSession & InSession)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-101383"></a>

## UE::Audio::Insights::FTraceProviderBase::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 85 · function

```
void UE::Audio::Insights::FTraceProviderBase::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 85–85

```
85 Операция — ++LastMessageId
```

<a id="sym-101384"></a>

## UE::Audio::Insights::FTraceProviderBase::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 86 · function

```
void UE::Audio::Insights::FTraceProviderBase::OnTimeControlMethodReset()
```

Границы Ctags · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-101385"></a>

## UE::Audio::Insights::FTraceProviderBase::GetMessageCacheAndProcessingStatus

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 88 · prototype

```
ECacheAndProcess UE::Audio::Insights::FTraceProviderBase::GetMessageCacheAndProcessingStatus() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99463)

<a id="sym-101386"></a>

## UE::Audio::Insights::FTraceProviderBase::ResetMessageProcessType

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 89 · prototype

```
void UE::Audio::Insights::FTraceProviderBase::ResetMessageProcessType()
```

[Разбор связанной реализации](symbols-0100.md#sym-99464)

<a id="sym-101387"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::FTraceAnalyzerBase

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 95 · prototype

```
UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::FTraceAnalyzerBase(TSharedRef<FTraceProviderBase> InProvider)
```

[Разбор связанной реализации](symbols-0100.md#sym-99452)

<a id="sym-101388"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::~FTraceAnalyzerBase

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 96 · prototype

```
UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::~FTraceAnalyzerBase()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101389"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 98 · prototype

```
void UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99453)

<a id="sym-101390"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventSuccess

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 101 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventSuccess(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99458)

<a id="sym-101391"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventFailure

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 102 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventFailure(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99459)

<a id="sym-101392"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 105 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101393"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldIgnoreNewEvents

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 107 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldIgnoreNewEvents() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99460)

<a id="sym-101394"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldProcessNewEvents

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 108 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldProcessNewEvents() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99461)

<a id="sym-101395"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::GetProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 111 · function

```
TProviderType & UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::GetProvider()
```

Границы Ctags · строки 111–114

```
113 Возвращает *StaticCastSharedRef<TProviderType>(Provider)
```

<a id="sym-101396"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::GetProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 117 · function

```
const TProviderType & UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::GetProvider() const
```

Границы Ctags · строки 117–120

```
119 Возвращает *StaticCastSharedRef<TProviderType>(Provider)
```

<a id="sym-101397"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::CacheMessage

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 124 · function

```
void UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::CacheMessage(const FOnEventContext & Context,TAnalyzerMessageQueue<T> & OutMessageQueue)
```

AST · строки 124–128

```
126 Объявляет — TSharedPtr<T> Message = MakeShared<T>(Context);
127 Вызывает AddMessageToCache(MoveTemp(Message), OutMessageQueue)
```

<a id="sym-101398"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::AddMessageToQueue

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 133 · function

```
void UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::AddMessageToQueue(const FOnEventContext & Context,TAnalyzerMessageQueue<T> & OutMessageQueue)
```

AST · строки 133–139

```
135 Если (ShouldProcessNewEvents())
137   Вызывает OutMessageQueue.Enqueue(T(Context))
```

<a id="sym-101399"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEvent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 142 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99454)

<a id="sym-101400"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelAnnounceEvent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 144 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelAnnounceEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99455)

<a id="sym-101401"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 145 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0100.md#sym-99456)

<a id="sym-101402"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::AddMessageToCache

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 148 · function

```
void UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::AddMessageToCache(TSharedPtr<T> && Message,TAnalyzerMessageQueue<T> & OutMessageQueue)
```

AST · строки 148–157

```
150 Вызывает CacheManager.AddMessageToCache(Message)
152 Если (ShouldProcessNewEvents())
154   Объявляет — T MessageCopy = *Message;
155   Вызывает OutMessageQueue.Enqueue(MoveTemp(MessageCopy))
```

<a id="sym-101403"></a>

## UE::Audio::Insights::FTraceProviderBase::GetLastMessageId

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 176 · function

```
uint64 UE::Audio::Insights::FTraceProviderBase::GetLastMessageId() const
```

AST · строки 176–179

```
178 Возвращает LastMessageId
```

<a id="sym-101404"></a>

## UE::Audio::Insights::FTraceProviderBase::IsMessageProcessingPaused

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 181 · prototype

```
bool UE::Audio::Insights::FTraceProviderBase::IsMessageProcessingPaused() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99462)

<a id="sym-101405"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::TDeviceDataMapTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 203 · function

```
UE::Audio::Insights::TDeviceDataMapTraceProvider::TDeviceDataMapTraceProvider(FName InName)
```

AST · строки 203–229

```
204 Инициализирует — : FTraceProviderBase(InName) #if WITH_EDITOR , bIsTraceActive(FTraceAuxiliary::IsConnected())
209 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(*InName.ToString(), 0.0f, [this](float DeltaTime) { if (LastUpdateId != GetLastMessageId() && !IsMessageProcessingPaused()) { ProcessMessages(); } LastUpdateId = GetLastMessageId(); const bool bShouldForceUpdate = ProcessManuallyUpdatedEntries(); if (bShouldForceUpdate) { bForceUpdate = true; } return true; })
226 Ветка препроцессора — #if WITH_EDITOR
227   Вызывает RegisterDelegates()
```

<a id="sym-101406"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::TDeviceDataMapTraceProvider::__anon3f1077de0202

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 210 · function

```
UE::Audio::Insights::TDeviceDataMapTraceProvider::TDeviceDataMapTraceProvider::__anon3f1077de0202(float DeltaTime)
```

Лямбда AST · строки 210–224

```
209 Захват лямбды — [this]
211 Если (LastUpdateId != GetLastMessageId() && !IsMessageProcessingPaused())
213   Вызывает ProcessMessages()
215 Записывает в LastUpdateId значение GetLastMessageId()
217 Объявляет — const bool bShouldForceUpdate = ProcessManuallyUpdatedEntries();
218 Если (bShouldForceUpdate)
220   Записывает в bForceUpdate значение true
223 Возвращает true
```

<a id="sym-101407"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::~TDeviceDataMapTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 231 · function

```
UE::Audio::Insights::TDeviceDataMapTraceProvider::~TDeviceDataMapTraceProvider()
```

AST · строки 231–238

```
233 Ветка препроцессора — #if WITH_EDITOR
234   Вызывает UnregisterDelegates()
237 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-101408"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::GetDeviceDataMap

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 240 · function

```
const TMap<::Audio::FDeviceId,FDeviceData> & UE::Audio::Insights::TDeviceDataMapTraceProvider::GetDeviceDataMap() const
```

Границы Ctags · строки 240–243

```
242 Возвращает DeviceDataMap
```

<a id="sym-101409"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::GetFilteredAudioDeviceID

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 245 · function

```
::Audio::FDeviceId UE::Audio::Insights::TDeviceDataMapTraceProvider::GetFilteredAudioDeviceID() const
```

AST · строки 245–253

```
247 Ветка препроцессора — #if WITH_EDITOR
248   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
249   Возвращает AudioInsightsModule.GetDeviceId()
250   Ветка препроцессора — #else
251     Возвращает GetAudioDeviceIdFromDeviceDataMap()
```

<a id="sym-101410"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::FindFilteredDeviceData

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 255 · function

```
const FDeviceData * UE::Audio::Insights::TDeviceDataMapTraceProvider::FindFilteredDeviceData() const
```

AST · строки 255–259

```
257 Объявляет — const ::Audio::FDeviceId AudioDeviceId = GetFilteredAudioDeviceID();
258 Возвращает DeviceDataMap.Find(AudioDeviceId)
```

<a id="sym-101411"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::ClearActiveAudioDeviceEntries

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 261 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::ClearActiveAudioDeviceEntries()
```

AST · строки 261–271

```
263 Ветка препроцессора — #if WITH_EDITOR
264   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
265   Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
266   Ветка препроцессора — #else
267     Объявляет — const ::Audio::FDeviceId AudioDeviceId = GetAudioDeviceIdFromDeviceDataMap();
270 Вызывает DeviceDataMap.Remove(AudioDeviceId)
```

<a id="sym-101412"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::Reset

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 278 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::Reset()
```

AST · строки 278–282

```
280 Вызывает DeviceDataMap.Empty()
281 Вызывает FTraceProviderBase::Reset()
```

<a id="sym-101413"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 284 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceChannelsEnabled()
```

AST · строки 284–288

```
286 Вызывает DeviceDataMap.Empty()
287 Вызывает FTraceProviderBase::OnTraceChannelsEnabled()
```

<a id="sym-101414"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::ProcessMessageQueue

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 291 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::ProcessMessageQueue(TAnalyzerMessageQueue<TMsgType> & InQueue,TFunctionRef<EntryType * (const TMsgType &)> GetEntry,TFunctionRef<void (const TMsgType &,EntryType *)> ProcessEntry)
```

AST с фрагментами · строки 291–307

```
296 Ветка препроцессора — #if WITH_EDITOR
297   Если (bIsTraceActive)
297     Операция — 
300 Объявляет — TArray<TMsgType> Messages = InQueue.DequeueAll();
301 Перебор — for (const TMsgType& Msg : Messages)
303   Объявляет — EntryType* Entry = GetEntry(Msg);
304   Вызывает ProcessEntry(Msg, Entry)
305 Операция — ;
```

<a id="sym-101415"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::FindDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 309 · function

```
EntryType * UE::Audio::Insights::TDeviceDataMapTraceProvider::FindDeviceEntry(::Audio::FDeviceId InDeviceId,const EntryKey & InKey)
```

AST · строки 309–317

```
311 Если (FDeviceData* Entry = DeviceDataMap.Find(InDeviceId))
313   Возвращает Entry->Find(InKey)
316 Возвращает nullptr
```

<a id="sym-101416"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::FindDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 319 · function

```
const EntryType * UE::Audio::Insights::TDeviceDataMapTraceProvider::FindDeviceEntry(::Audio::FDeviceId InDeviceId,const EntryKey & InKey) const
```

AST · строки 319–327

```
321 Если (const FDeviceData* Entry = DeviceDataMap.Find(InDeviceId))
323   Возвращает Entry->Find(InKey)
326 Возвращает nullptr
```

<a id="sym-101417"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::FindFilteredDeviceData

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 329 · function

```
FDeviceData * UE::Audio::Insights::TDeviceDataMapTraceProvider::FindFilteredDeviceData()
```

AST · строки 329–339

```
331 Ветка препроцессора — #if WITH_EDITOR
332   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
333   Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
334   Ветка препроцессора — #else
335     Объявляет — const ::Audio::FDeviceId AudioDeviceId = GetAudioDeviceIdFromDeviceDataMap();
338 Возвращает DeviceDataMap.Find(AudioDeviceId)
```

<a id="sym-101418"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::FindOrAddDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 341 · function

```
EntryType & UE::Audio::Insights::TDeviceDataMapTraceProvider::FindOrAddDeviceEntry(::Audio::FDeviceId InDeviceId,const EntryKey & InKey)
```

Границы Ctags · строки 341–346

```
343 Вызывает ensure(InDeviceId != INDEX_NONE)
344 Объявляет — FDeviceData& DeviceData = DeviceDataMap.FindOrAdd(InDeviceId);
345 Возвращает DeviceData.FindOrAdd(InKey)
```

<a id="sym-101419"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::RemoveDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 348 · function

```
bool UE::Audio::Insights::TDeviceDataMapTraceProvider::RemoveDeviceEntry(::Audio::FDeviceId InDeviceId,const EntryKey & InKey)
```

AST · строки 348–364

```
350 Если (FDeviceData* DeviceData = DeviceDataMap.Find(InDeviceId))
352   Если (DeviceData->Remove(InKey) > 0)
354     Если (DeviceData->IsEmpty())
356       Вызывает DeviceDataMap.Remove(InDeviceId)
359     Возвращает true
363 Возвращает false
```

<a id="sym-101420"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::UpdateDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 366 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::UpdateDeviceEntry(::Audio::FDeviceId InDeviceId,const EntryKey & InKey,TFunctionRef<void (EntryType &)> InEntryMutator)
```

AST · строки 366–370

```
368 Объявляет — EntryType& Entry = FindOrAddDeviceEntry(InDeviceId, InKey);
369 Вызывает InEntryMutator(Entry)
```

<a id="sym-101421"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::GetAudioDeviceIdFromDeviceDataMap

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 373 · function

```
const uint32 UE::Audio::Insights::TDeviceDataMapTraceProvider::GetAudioDeviceIdFromDeviceDataMap() const
```

AST · строки 373–388

```
377 Объявляет — uint32 AudioDeviceId = 1;
379 Перебор — for (const auto& [DeviceId, DeviceData] : DeviceDataMap)
381   Если (DeviceId > AudioDeviceId)
383     Записывает в AudioDeviceId значение DeviceId
387 Возвращает AudioDeviceId
```

<a id="sym-101422"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::RegisterDelegates

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 393 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::RegisterDelegates()
```

AST · строки 393–398

```
395 Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &TDeviceDataMapTraceProvider::OnTraceStarted)
396 Вызывает FTraceAuxiliary::OnTraceStopped.AddRaw(this, &TDeviceDataMapTraceProvider::OnTraceStopped)
397 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddRaw(this, &TDeviceDataMapTraceProvider::OnAudioDeviceCreated)
```

<a id="sym-101423"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::UnregisterDelegates

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 400 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::UnregisterDelegates()
```

AST · строки 400–405

```
402 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.RemoveAll(this)
403 Вызывает FTraceAuxiliary::OnTraceStopped.RemoveAll(this)
404 Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
```

<a id="sym-101424"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceStarted

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 407 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceStarted(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

Выполняет присваивание bIsTraceActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–410

```
409 Записывает в bIsTraceActive значение true
```

<a id="sym-101425"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceStopped

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 412 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

Выполняет присваивание bIsTraceActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–415

```
414 Записывает в bIsTraceActive значение false
```

<a id="sym-101426"></a>

## UE::Audio::Insights::TDeviceDataMapTraceProvider::OnAudioDeviceCreated

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsTraceProviderBase.h, строка 417 · function

```
void UE::Audio::Insights::TDeviceDataMapTraceProvider::OnAudioDeviceCreated(::Audio::FDeviceId InDeviceId)
```

AST · строки 417–430

```
420 Если (const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
422   Цикл — for (auto It = DeviceDataMap.CreateIterator(); It; ++It)
424     Если (!DeviceManager->IsValidAudioDevice(It.Key()))
426       Вызывает It.RemoveCurrent()
```

<a id="sym-101427"></a>

## UE::Audio::Insights::AudioInsightsUtils::ConvertToDecibelsText

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsUtils.h, строка 14 · function

```
FText UE::Audio::Insights::AudioInsightsUtils::ConvertToDecibelsText(const float InAmplitude)
```

AST · строки 14–27

```
16 Если (FMath::IsNearlyEqual(InAmplitude, 1.0f))
18   Возвращает FText::AsNumber(0.0f, FSlateStyle::Get().GetAmpFloatFormat())
20 Иначе
20   Если (FMath::IsNearlyZero(InAmplitude))
22     Объявляет — static const FText MinusInifinityDbText = INVTEXT("-∞");
23     Возвращает MinusInifinityDbText
26 Возвращает FText::AsNumber(::Audio::ConvertToDecibels(InAmplitude), FSlateStyle::Get().GetAmpFloatFormat())
```

<a id="sym-101428"></a>

## UE::Audio::Insights::AudioInsightsUtils::ResolveObjectDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/AudioInsightsUtils.h, строка 29 · function

```
FString UE::Audio::Insights::AudioInsightsUtils::ResolveObjectDisplayName(const FString & InObjectPath)
```

AST · строки 29–48

```
31 Объявляет — const FSoftObjectPath SoftObjectPath = FSoftObjectPath(InObjectPath);
33 Если (SoftObjectPath.IsAsset())
35   Возвращает SoftObjectPath.GetAssetName()
37 Иначе
37   Если (SoftObjectPath.IsSubobject())
39     Объявляет — FString Left;
40     Объявляет — FString Right;
41     Если (SoftObjectPath.GetSubPathString().Split(".", &Left, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
43       Возвращает Right
47 Возвращает InObjectPath
```

<a id="sym-101429"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::FAudioCachedMessageChunk

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 18 · function

```
UE::Audio::Insights::FAudioCachedMessageChunk::FAudioCachedMessageChunk(TraceServices::FSlabAllocator & InAllocator,const uint32 InChunkSize)
```

AST · строки 18–21

```
19 Инициализирует — : Allocator(InAllocator) , MaxChunkSize(InChunkSize)
21 Пустое тело функции.
```

<a id="sym-101430"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::~FAudioCachedMessageChunk

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 23 · prototype

```
UE::Audio::Insights::FAudioCachedMessageChunk::~FAudioCachedMessageChunk()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101431"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::AddMessageToChunk

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 25 · prototype

```
UE_API void UE::Audio::Insights::FAudioCachedMessageChunk::AddMessageToChunk(const TSharedPtr<class IAudioCachedMessage> Message)
```

[Разбор связанной реализации](symbols-0100.md#sym-99465)

<a id="sym-101432"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::ClearChunk

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 26 · prototype

```
UE_API void UE::Audio::Insights::FAudioCachedMessageChunk::ClearChunk()
```

[Разбор связанной реализации](symbols-0100.md#sym-99466)

<a id="sym-101433"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetCurrentChunkSize

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 28 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioCachedMessageChunk::GetCurrentChunkSize() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99467)

<a id="sym-101434"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::IsChunkFull

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 29 · prototype

```
UE_API bool UE::Audio::Insights::FAudioCachedMessageChunk::IsChunkFull() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99468)

<a id="sym-101435"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::HasAnyData

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 30 · prototype

```
UE_API bool UE::Audio::Insights::FAudioCachedMessageChunk::HasAnyData() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99469)

<a id="sym-101436"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetAllChunkMessages

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 32 · prototype

```
UE_API const TMap<FName,TSharedPtr<TCachePagedArray>> & UE::Audio::Insights::FAudioCachedMessageChunk::GetAllChunkMessages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-101437"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::TimestampIsInChunkRange

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 34 · prototype

```
UE_API bool UE::Audio::Insights::FAudioCachedMessageChunk::TimestampIsInChunkRange(const double Timestamp) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99471)

<a id="sym-101438"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeStart

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 35 · prototype

```
UE_API double UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeStart() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99472)

<a id="sym-101439"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeEnd

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 36 · prototype

```
UE_API double UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeEnd() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99473)

<a id="sym-101440"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessageByPredicate

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 43 · function

```
const T * UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessageByPredicate(const FName & MessageID,const double Timestamp,Predicate Pred) const
```

AST · строки 43–70

```
45 Объявляет — const TSharedPtr<TCachePagedArray>* MessageCache = Messages.Find(MessageID);
46 Если (MessageCache == nullptr || !MessageCache->IsValid() || (*MessageCache)->Num() == 0u)
48   Возвращает nullptr
51 Объявляет — const TCachePagedArray& MessagesArray = *(MessageCache->Get());
52 Объявляет — const int32 ClosestMessageToTimeStampIndex = TraceServices::PagedArrayAlgo::BinarySearchClosestBy(MessagesArray, Timestamp, [](const TSharedPtr<class IAudioCachedMessage>& Msg) { return Msg.IsValid() ? Msg->Timestamp : INVALID_TIMESTAMP; });
59 Цикл — for (auto MessageItr = MessagesArray.GetIteratorFromItem(ClosestMessageToTimeStampIndex); MessageItr; --MessageItr)
61   Объявляет — const T* Message = static_cast<const T*>((*MessageItr).Get());
63   Если (Message && Pred(*Message))
65     Возвращает Message
69 Возвращает nullptr
```

<a id="sym-101441"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessageByPredicate::__anond9016e590102

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 54 · function

```
UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessageByPredicate::__anond9016e590102(const TSharedPtr<class IAudioCachedMessage>& Msg)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает Msg.IsValid() ? Msg->Timestamp : INVALID_TIMESTAMP
```

<a id="sym-101442"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 76 · function

```
T * UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessage(const FName & MessageID,const double Timestamp,const uint64 ID=INDEX_NONE) const
```

AST · строки 76–84

```
78 Возвращает FindClosestMessageByPredicate<T>(MessageID, Timestamp, [ID](const T& InMessage) { return (ID == INDEX_NONE) || (InMessage.GetID() == ID); })
```

<a id="sym-101443"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessage::__anond9016e590202

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioCachedMessageChunk.h, строка 81 · function

```
UE::Audio::Insights::FAudioCachedMessageChunk::FindClosestMessage::__anond9016e590202(const T& InMessage)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [ID]
82 Возвращает (ID == INDEX_NONE) || (InMessage.GetID() == ID)
```

<a id="sym-101444"></a>

## UE::Audio::Insights::FAudioInsightsCache::FAudioInsightsCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 23 · prototype

```
UE::Audio::Insights::FAudioInsightsCache::FAudioInsightsCache()
```

[Разбор связанной реализации](symbols-0100.md#sym-99492)

<a id="sym-101445"></a>

## UE::Audio::Insights::FAudioInsightsCache::~FAudioInsightsCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 24 · prototype

```
UE::Audio::Insights::FAudioInsightsCache::~FAudioInsightsCache()
```

[Разбор связанной реализации](symbols-0100.md#sym-99493)

<a id="sym-101446"></a>

## UE::Audio::Insights::FAudioInsightsCache::operator []

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 26 · function

```
FAudioCachedMessageChunk & UE::Audio::Insights::FAudioInsightsCache::operator [](uint32 Index)
```

Границы Ctags · строки 26–29

```
28 Возвращает *Cache[Index].Get()
```

<a id="sym-101447"></a>

## UE::Audio::Insights::FAudioInsightsCache::operator []

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 31 · function

```
const FAudioCachedMessageChunk & UE::Audio::Insights::FAudioInsightsCache::operator [](uint32 Index) const
```

Границы Ctags · строки 31–34

```
33 Возвращает *Cache[Index].Get()
```

<a id="sym-101448"></a>

## UE::Audio::Insights::FAudioInsightsCache::ResetCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 36 · prototype

```
void UE::Audio::Insights::FAudioInsightsCache::ResetCache(TraceServices::FSlabAllocator & Allocator,const uint32 InNumChunks)
```

[Разбор связанной реализации](symbols-0100.md#sym-99494)

<a id="sym-101449"></a>

## UE::Audio::Insights::FAudioInsightsCache::ReserveNewChunks

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 37 · prototype

```
void UE::Audio::Insights::FAudioInsightsCache::ReserveNewChunks(TraceServices::FSlabAllocator & Allocator,const uint32 NumToReserve)
```

[Разбор связанной реализации](symbols-0100.md#sym-99495)

<a id="sym-101450"></a>

## UE::Audio::Insights::FAudioInsightsCache::Capacity

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 39 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCache::Capacity() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99496)

<a id="sym-101451"></a>

## UE::Audio::Insights::FAudioInsightsCache::GetNextIndex

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 40 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCache::GetNextIndex(uint32 ReadIndex) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99497)

<a id="sym-101452"></a>

## UE::Audio::Insights::FAudioInsightsCache::GetPreviousIndex

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 41 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCache::GetPreviousIndex(uint32 ReadIndex) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99498)

<a id="sym-101453"></a>

## UE::Audio::Insights::FAudioInsightsCache::InitCacheIsLimited

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 45 · prototype

```
void UE::Audio::Insights::FAudioInsightsCache::InitCacheIsLimited()
```

[Разбор связанной реализации](symbols-0100.md#sym-99499)

<a id="sym-101454"></a>

## UE::Audio::Insights::FAudioInsightsCache::OnSessionChangedEvent

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 46 · prototype

```
void UE::Audio::Insights::FAudioInsightsCache::OnSessionChangedEvent()
```

[Разбор связанной реализации](symbols-0100.md#sym-99500)

<a id="sym-101455"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 56 · prototype

```
UE_API UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager()
```

[Разбор связанной реализации](symbols-0100.md#sym-99474)

<a id="sym-101456"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::~FAudioInsightsCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 57 · prototype

```
UE_API UE::Audio::Insights::FAudioInsightsCacheManager::~FAudioInsightsCacheManager()
```

[Разбор связанной реализации](symbols-0100.md#sym-99476)

<a id="sym-101457"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::AddMessageToCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 59 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsCacheManager::AddMessageToCache(TSharedPtr<IAudioCachedMessage> Message)
```

[Разбор связанной реализации](symbols-0100.md#sym-99477)

<a id="sym-101458"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::ClearCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 60 · prototype

```
UE_API void UE::Audio::Insights::FAudioInsightsCacheManager::ClearCache()
```

[Разбор связанной реализации](symbols-0100.md#sym-99478)

<a id="sym-101459"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheDuration

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 62 · prototype

```
UE_API float UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheDuration() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99480)

<a id="sym-101460"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheStartTimeStamp

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 63 · prototype

```
UE_API double UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheStartTimeStamp() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99481)

<a id="sym-101461"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheEndTimeStamp

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 64 · prototype

```
UE_API double UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheEndTimeStamp() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99482)

<a id="sym-101462"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetUsedCacheSize

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 67 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetUsedCacheSize() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99483)

Комментарий исходника

```
Returns the total used memory size of the cache in bytes
```

<a id="sym-101463"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetMaxCacheSize

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 70 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetMaxCacheSize() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99484)

Комментарий исходника

```
Returns the maximum memory size of the cache in bytes
```

<a id="sym-101464"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetNumChunks

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 73 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetNumChunks() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99485)

Комментарий исходника

```
Returns the maximum number of chunks inside the cache
```

<a id="sym-101465"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetNumUsedChunks

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 76 · prototype

```
UE_API uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetNumUsedChunks() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99486)

Комментарий исходника

```
Returns the number of chunks with data present inside the cache
```

<a id="sym-101466"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::TryGetNumChunksFromStartForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 80 · prototype

```
UE_API TOptional<uint32> UE::Audio::Insights::FAudioInsightsCacheManager::TryGetNumChunksFromStartForTimestamp(const double Timestamp) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99487)

Комментарий исходника

```
Tries to find the number of chunks from the start of the cache for a specific timestamp, where lower indexed chunks contain older messages
If the timestamp does not exist within the current cache, the returned result will be unset
```

<a id="sym-101467"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetChunk

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 84 · prototype

```
UE_API const FAudioCachedMessageChunk * const UE::Audio::Insights::FAudioInsightsCacheManager::GetChunk(const uint32 NumChunksFromStart) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99488)

Комментарий исходника

```
Returns a chunk by index relative to the start of the cache
e.g. NumChunksFromStart = 0u will return the chunk with the earliest messages in the cache
```

<a id="sym-101468"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IsTimestampMarkedForDeletion

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 87 · prototype

```
UE_API bool UE::Audio::Insights::FAudioInsightsCacheManager::IsTimestampMarkedForDeletion(const double Timestamp) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99489)

Комментарий исходника

```
Returns true if the cache is full and the timestamp falls within the oldest chunk (next to be overwritten)
```

<a id="sym-101469"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetMessageTypeRegistry

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 91 · function

```
const TMap<FName,TSharedPtr<const IAudioCachedMessage>> & UE::Audio::Insights::FAudioInsightsCacheManager::GetMessageTypeRegistry() const
```

Границы Ctags · строки 91–91

```
91 Возвращает MessageTypeRegistry
```

<a id="sym-101470"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessageByPredicate

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 100 · function

```
const T * UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessageByPredicate(const FName & MessageID,const double Timestamp,Predicate Pred,const double BackOutTimestamp=-1.0) const
```

AST · строки 100–148

```
102 Объявляет — uint32 ReadIndex = INDEX_NONE;
103 Цикл — for (uint32 Index = 0u; Index < Cache.Capacity(); ++Index)
105   Объявляет — const FAudioCachedMessageChunk& Chunk = Cache[Index];
107   Если (Chunk.TimestampIsInChunkRange(Timestamp))
109     Записывает в ReadIndex значение Index
110     Выходит из ближайшего цикла или switch — break;
114 Если (ReadIndex == INDEX_NONE)
117   Возвращает nullptr
121 Цикл — for (uint32 Index = ReadIndex; ; )
123   Объявляет — const FAudioCachedMessageChunk& Chunk = Cache[Index];
124   Если (Chunk.GetChunkTimeRangeEnd() <= BackOutTimestamp)
126     Выходит из ближайшего цикла или switch — break;
129   Если (const T* FoundMessage = Chunk.FindClosestMessageByPredicate<T>(MessageID, Timestamp, Pred))
131     Возвращает FoundMessage
133   Иначе
133     Если (Index == StartIndex)
135       Выходит из ближайшего цикла или switch — break;
137     Иначе
139       Записывает в Index значение Cache.GetPreviousIndex(Index)
140       Если (Index == INDEX_NONE)
142         Выходит из ближайшего цикла или switch — break;
147 Возвращает nullptr
```

<a id="sym-101471"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 157 · function

```
const T * UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessage(const FName & MessageID,const double Timestamp,const uint64 ID=INDEX_NONE,const double BackOutTimestamp=-1.0) const
```

AST · строки 157–166

```
159 Возвращает FindClosestMessageByPredicate<T>(MessageID, Timestamp, [ID](const T& InMessage) { return (ID == INDEX_NONE) || (InMessage.GetID() == ID); }, BackOutTimestamp)
```

<a id="sym-101472"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessage::__anon65ef8c3b0102

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 162 · function

```
UE::Audio::Insights::FAudioInsightsCacheManager::FindClosestMessage::__anon65ef8c3b0102(const T& InMessage)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [ID]
163 Возвращает (ID == INDEX_NONE) || (InMessage.GetID() == ID)
```

<a id="sym-101473"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IterateOverRange

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 173 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::IterateOverRange(const FName & MessageID,const double Start,const double End,TFunctionRef<void (const T & Message)> OnMessageFunc,const uint64 ID=INDEX_NONE) const
```

AST · строки 173–238

```
175 Объявляет — uint32 ReadIndex = StartIndex;
176 Объявляет — double LatestChunkStartTimestamp = -1.0;
177 Цикл — for (uint32 Index = 0u; Index < Cache.Capacity(); ++Index)
179   Объявляет — const FAudioCachedMessageChunk& Chunk = Cache[ReadIndex];
181   Объявляет — const double ChunkStartTime = Chunk.GetChunkTimeRangeStart();
182   Если (ChunkStartTime > End)
184     Выходит из ближайшего цикла или switch — break;
187   Если (Chunk.GetChunkTimeRangeEnd() < Start)
189     Если (ChunkStartTime < LatestChunkStartTimestamp)
191       Выходит из ближайшего цикла или switch — break;
193     Иначе
195       Записывает в ReadIndex значение Cache.GetNextIndex(ReadIndex)
196       Переходит к следующей итерации — continue;
200   Записывает в LatestChunkStartTimestamp значение ChunkStartTime
202   Объявляет — const TSharedPtr<TraceServices::TPagedArray<TSharedPtr<IAudioCachedMessage>>>* FoundMessages = Chunk.GetAllChunkMessages().Find(MessageID);
203   Если (FoundMessages == nullptr || !FoundMessages->IsValid())
205     Записывает в ReadIndex значение Cache.GetNextIndex(ReadIndex)
206     Переходит к следующей итерации — continue;
209   Объявляет — bool bReachedEndOfRange = false;
210   Перебор — for (const TSharedPtr<IAudioCachedMessage>& Message : **FoundMessages)
212     Если (!Message.IsValid() || Message->Timestamp < Start)
214       Переходит к следующей итерации — continue;
217     Если (Message->Timestamp > End)
219       Записывает в bReachedEndOfRange значение true
220       Выходит из ближайшего цикла или switch — break;
223     Если (ID == INDEX_NONE || Message->GetID() == ID)
225       Вызывает OnMessageFunc(static_cast<const T&>(*Message))
229   Если (bReachedEndOfRange)
231     Выходит из ближайшего цикла или switch — break;
233   Иначе
235     Записывает в ReadIndex значение Cache.GetNextIndex(ReadIndex)
```

<a id="sym-101474"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IterateTo

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 243 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::IterateTo(const FName & MessageID,const double End,TFunctionRef<void (const T & Message)> OnMessageFunc,const uint64 ID=INDEX_NONE) const
```

AST · строки 243–247

```
245 Объявляет — constexpr double Start = 0.0;
246 Вызывает IterateOverRange<T>(MessageID, Start, End, OnMessageFunc, ID)
```

<a id="sym-101475"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IterateFrom

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 251 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::IterateFrom(const FName & MessageID,const double Start,TFunctionRef<void (const T & Message)> OnMessageFunc,const uint64 ID=INDEX_NONE) const
```

AST · строки 251–254

```
253 Вызывает IterateOverRange<T>(MessageID, Start, GetCacheEndTimeStamp(), OnMessageFunc, ID)
```

<a id="sym-101476"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IterateOverAll

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 258 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::IterateOverAll(const FName & MessageID,TFunctionRef<void (const T & Message)> OnMessageFunc,const uint64 ID=INDEX_NONE) const
```

AST · строки 258–262

```
260 Объявляет — constexpr double Start = 0.0;
261 Вызывает IterateOverRange<T>(MessageID, Start, GetCacheEndTimeStamp(), OnMessageFunc, ID)
```

<a id="sym-101477"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 264 · prototype

```
UE::Audio::Insights::FAudioInsightsCacheManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnChunkOverwritten,double)
```

Явное объявление · строки 264–264

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChunkOverwritten,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101478"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::CreateCache

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 268 · prototype

```
void UE::Audio::Insights::FAudioInsightsCacheManager::CreateCache()
```

[Разбор связанной реализации](symbols-0100.md#sym-99490)

<a id="sym-101479"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::OnCacheSizeSettingsChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 269 · prototype

```
void UE::Audio::Insights::FAudioInsightsCacheManager::OnCacheSizeSettingsChanged()
```

[Разбор связанной реализации](symbols-0100.md#sym-99479)

<a id="sym-101480"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::ProcessPendingMessages

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/AudioInsightsCacheManager.h, строка 271 · prototype

```
void UE::Audio::Insights::FAudioInsightsCacheManager::ProcessPendingMessages(float DeltaTime)
```

[Разбор связанной реализации](symbols-0100.md#sym-99491)

<a id="sym-101481"></a>

## UE::Audio::Insights::IAudioCachedMessage::~IAudioCachedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 13 · prototype

```
UE::Audio::Insights::IAudioCachedMessage::~IAudioCachedMessage()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101482"></a>

## UE::Audio::Insights::IAudioCachedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 15 · prototype

```
uint32 UE::Audio::Insights::IAudioCachedMessage::GetSizeOf() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101483"></a>

## UE::Audio::Insights::IAudioCachedMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 16 · prototype

```
uint64 UE::Audio::Insights::IAudioCachedMessage::GetID() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101484"></a>

## UE::Audio::Insights::IAudioCachedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 17 · prototype

```
const FName UE::Audio::Insights::IAudioCachedMessage::GetMessageName() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101485"></a>

## UE::Audio::Insights::IAudioCachedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 22 · function

```
FCacheWriteHandler UE::Audio::Insights::IAudioCachedMessage::GetCacheWriteHandler() const
```

AST · строки 22–22

```
22 Возвращает {}
```

<a id="sym-101486"></a>

## T

Plugins/AudioInsights/Source/AudioInsights/Public/Cache/IAudioCachedMessage.h, строка 31 · prototype

```
T(Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-101487"></a>

## UE::Audio::Insights::IDashboardFactory::~IDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsDashboardFactory.h, строка 14 · prototype

```
UE::Audio::Insights::IDashboardFactory::~IDashboardFactory()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101488"></a>

## UE::Audio::Insights::IDashboardFactory::RegisterViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsDashboardFactory.h, строка 16 · prototype

```
void UE::Audio::Insights::IDashboardFactory::RegisterViewFactory(TSharedRef<IDashboardViewFactory> InFactory)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101489"></a>

## UE::Audio::Insights::IDashboardFactory::UnregisterViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsDashboardFactory.h, строка 17 · prototype

```
void UE::Audio::Insights::IDashboardFactory::UnregisterViewFactory(FName InDashboardName)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101490"></a>

## UE::Audio::Insights::IDashboardFactory::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsDashboardFactory.h, строка 18 · prototype

```
::Audio::FDeviceId UE::Audio::Insights::IDashboardFactory::GetDeviceId() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101491"></a>

## IAudioInsightsModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 28 · prototype

```
void IAudioInsightsModule::RegisterDashboardViewFactory(TSharedRef<UE::Audio::Insights::IDashboardViewFactory> InDashboardFactory)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101492"></a>

## IAudioInsightsModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 29 · prototype

```
void IAudioInsightsModule::UnregisterDashboardViewFactory(FName InName)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101493"></a>

## IAudioInsightsModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 31 · prototype

```
::Audio::FDeviceId IAudioInsightsModule::GetDeviceId() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101494"></a>

## IAudioInsightsModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 33 · prototype

```
UE_API IAudioInsightsTraceModule & IAudioInsightsModule::GetTraceModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99501)

<a id="sym-101495"></a>

## IAudioInsightsModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 35 · prototype

```
UE_API UE::Audio::Insights::FAudioInsightsCacheManager & IAudioInsightsModule::GetCacheManager()
```

[Разбор связанной реализации](symbols-0100.md#sym-99502)

<a id="sym-101496"></a>

## IAudioInsightsModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 37 · prototype

```
UE_API UE::Audio::Insights::FAudioInsightsTimingViewExtender & IAudioInsightsModule::GetTimingViewExtender()
```

[Разбор связанной реализации](symbols-0100.md#sym-99503)

<a id="sym-101497"></a>

## IAudioInsightsModule::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 40 · prototype

```
UE_API UE::Audio::Insights::FAudioInsightsDetailsSelectionManager & IAudioInsightsModule::GetDetailsSelectionManager()
```

[Разбор связанной реализации](symbols-0100.md#sym-99504)

<a id="sym-101498"></a>

## IAudioInsightsModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 43 · prototype

```
TSharedRef<SDockTab> IAudioInsightsModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101499"></a>

## IAudioInsightsModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 45 · prototype

```
UE_API bool IAudioInsightsModule::IsModuleLoaded()
```

[Разбор связанной реализации](symbols-0100.md#sym-99505)

<a id="sym-101500"></a>

## IAudioInsightsModule::IsLiveSession

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 47 · prototype

```
UE_API bool IAudioInsightsModule::IsLiveSession()
```

[Разбор связанной реализации](symbols-0100.md#sym-99506)

<a id="sym-101501"></a>

## IAudioInsightsModule::GetChecked

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 49 · prototype

```
UE_API IAudioInsightsModule & IAudioInsightsModule::GetChecked()
```

[Разбор связанной реализации](symbols-0100.md#sym-99507)

<a id="sym-101502"></a>

## IAudioInsightsModule::GetEditorChecked

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModule.h, строка 52 · prototype

```
UE_API IAudioInsightsModule & IAudioInsightsModule::GetEditorChecked()
```

[Разбор связанной реализации](symbols-0100.md#sym-99508)

<a id="sym-101503"></a>

## IAudioInsightsModuleInterface::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 26 · prototype

```
void IAudioInsightsModuleInterface::RegisterDashboardViewFactory(TSharedRef<UE::Audio::Insights::IDashboardViewFactory> InDashboardFactory)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101504"></a>

## IAudioInsightsModuleInterface::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 27 · prototype

```
void IAudioInsightsModuleInterface::UnregisterDashboardViewFactory(FName InName)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101505"></a>

## IAudioInsightsModuleInterface::RegisterEventLogCategories

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 32 · prototype

```
void IAudioInsightsModuleInterface::RegisterEventLogCategories(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101506"></a>

## IAudioInsightsModuleInterface::RegisterEventLogDisplayNames

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 36 · prototype

```
void IAudioInsightsModuleInterface::RegisterEventLogDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101507"></a>

## IAudioInsightsModuleInterface::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 38 · prototype

```
::Audio::FDeviceId IAudioInsightsModuleInterface::GetDeviceId() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101508"></a>

## IAudioInsightsModuleInterface::GetTraceModule

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 40 · prototype

```
IAudioInsightsTraceModule & IAudioInsightsModuleInterface::GetTraceModule()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101509"></a>

## IAudioInsightsModuleInterface::GetCacheManager

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 41 · prototype

```
UE::Audio::Insights::FAudioInsightsCacheManager & IAudioInsightsModuleInterface::GetCacheManager()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101510"></a>

## IAudioInsightsModuleInterface::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 42 · prototype

```
UE::Audio::Insights::FAudioInsightsTimingViewExtender & IAudioInsightsModuleInterface::GetTimingViewExtender()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101511"></a>

## IAudioInsightsModuleInterface::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsModuleInterface.h, строка 45 · prototype

```
UE::Audio::Insights::FAudioInsightsDetailsSelectionManager & IAudioInsightsModuleInterface::GetDetailsSelectionManager()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101512"></a>

## IAudioInsightsTraceModule::AddTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 21 · prototype

```
void IAudioInsightsTraceModule::AddTraceProvider(TSharedPtr<UE::Audio::Insights::FTraceProviderBase> TraceProvider)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101513"></a>

## IAudioInsightsTraceModule::StartTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 23 · prototype

```
void IAudioInsightsTraceModule::StartTraceAnalysis(const bool bInOnlyTraceAudioChannels,const UE::Audio::Insights::ETraceMode InTraceMode)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101514"></a>

## IAudioInsightsTraceModule::IsTraceAnalysisActive

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 24 · prototype

```
bool IAudioInsightsTraceModule::IsTraceAnalysisActive() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101515"></a>

## IAudioInsightsTraceModule::StopTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 25 · prototype

```
void IAudioInsightsTraceModule::StopTraceAnalysis()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101516"></a>

## IAudioInsightsTraceModule::OnOnlyTraceAudioChannelsStateChanged

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 27 · prototype

```
void IAudioInsightsTraceModule::OnOnlyTraceAudioChannelsStateChanged(const bool bOnlyTraceAudioChannels)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101517"></a>

## IAudioInsightsTraceModule::AudioChannelsCanBeManuallyEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 29 · prototype

```
bool IAudioInsightsTraceModule::AudioChannelsCanBeManuallyEnabled() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101518"></a>

## IAudioInsightsTraceModule::ExecuteConsoleCommand

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 31 · prototype

```
void IAudioInsightsTraceModule::ExecuteConsoleCommand(const FString & InCommandStr) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101519"></a>

## IAudioInsightsTraceModule::SaveCacheSnapshot

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 33 · prototype

```
void IAudioInsightsTraceModule::SaveCacheSnapshot()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101520"></a>

## IAudioInsightsTraceModule::GetTraceMode

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 35 · prototype

```
UE::Audio::Insights::ETraceMode IAudioInsightsTraceModule::GetTraceMode() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101521"></a>

## IAudioInsightsTraceModule::InitializeSessionInfo

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 38 · prototype

```
void IAudioInsightsTraceModule::InitializeSessionInfo(const TraceServices::FSessionInfo & SessionInfo)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101522"></a>

## IAudioInsightsTraceModule::RequestChannelUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 39 · prototype

```
void IAudioInsightsTraceModule::RequestChannelUpdate()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101523"></a>

## IAudioInsightsTraceModule::ResetTicker

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 40 · prototype

```
void IAudioInsightsTraceModule::ResetTicker()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101524"></a>

## IAudioInsightsTraceModule::TraceControllerIsAvailable

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 41 · prototype

```
bool IAudioInsightsTraceModule::TraceControllerIsAvailable() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101525"></a>

## IAudioInsightsTraceModule::IsAudioInsightsTrace

Plugins/AudioInsights/Source/AudioInsights/Public/IAudioInsightsTraceModule.h, строка 43 · prototype

```
bool IAudioInsightsTraceModule::IsAudioInsightsTrace() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101526"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::TAnalyzerMessageQueue

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 16 · function

```
UE::Audio::Insights::TAnalyzerMessageQueue::TAnalyzerMessageQueue(const double InHistoryLimitSec=5.0)
```

AST · строки 16–19

```
17 Инициализирует — : HistoryLimitSec(FMath::Clamp(InHistoryLimitSec, UE_DOUBLE_KINDA_SMALL_NUMBER, MaxHistoryLimitSec))
18 Пустое тело функции.
```

<a id="sym-101527"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::~TAnalyzerMessageQueue

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 21 · prototype

```
UE::Audio::Insights::TAnalyzerMessageQueue::~TAnalyzerMessageQueue()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101528"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::IsEmpty

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 23 · function

```
bool UE::Audio::Insights::TAnalyzerMessageQueue::IsEmpty() const
```

Возвращает результат Data.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Data.IsEmpty()
```

<a id="sym-101529"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::DequeueAll

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 28 · function

```
TArray<T> UE::Audio::Insights::TAnalyzerMessageQueue::DequeueAll()
```

AST · строки 28–46

```
30 Объявляет — TArray<T> Output;
33 Объявляет — FScopeLock Lock(&AccessCritSec);
35 Если (!Data.IsEmpty())
37   Объявляет — TimestampedMessage TimestampedMessage;
38   Цикл с условием — while (Data.Dequeue(TimestampedMessage))
40     Вызывает Output.Add(MoveTemp(TimestampedMessage.Message))
45 Возвращает Output
```

<a id="sym-101530"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::Enqueue

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 48 · function

```
void UE::Audio::Insights::TAnalyzerMessageQueue::Enqueue(T && InMessage)
```

AST · строки 48–75

```
50 Объявляет — TimestampedMessage NewMessage(MoveTemp(InMessage));
58 Объявляет — FScopeLock Lock(&AccessCritSec);
60 Если (!Data.IsEmpty())
62   Объявляет — double FirstTimeStamp = Data.Peek()->TimestampWhenCreated;
63   Цикл с условием — while ((NewMessage.TimestampWhenCreated - FirstTimeStamp) > HistoryLimitSec)
65     Если (!Data.Dequeue().IsSet() || Data.IsEmpty())
67       Выходит из ближайшего цикла или switch — break;
69     Записывает в FirstTimeStamp значение Data.Peek()->TimestampWhenCreated
74 Вызывает Data.Enqueue(MoveTemp(NewMessage))
```

<a id="sym-101531"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::TimestampedMessage::TimestampedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 80 · prototype

```
UE::Audio::Insights::TAnalyzerMessageQueue::TimestampedMessage::TimestampedMessage()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101532"></a>

## UE::Audio::Insights::TAnalyzerMessageQueue::TimestampedMessage::TimestampedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AnalyzerMessageQueue.h, строка 82 · function

```
UE::Audio::Insights::TAnalyzerMessageQueue::TimestampedMessage::TimestampedMessage(T && InMessage)
```

AST · строки 82–86

```
83 Инициализирует — : Message(MoveTemp(InMessage)) , TimestampWhenCreated(FPlatformTime::Seconds())
85 Пустое тело функции.
```

<a id="sym-101533"></a>

## UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 35 · prototype

```
UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101534"></a>

## UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 36 · prototype

```
UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101535"></a>

## UE::Audio::Insights::FAudioBusMessageBase::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 38 · function

```
uint64 UE::Audio::Insights::FAudioBusMessageBase::GetID() const
```

AST · строки 38–38

```
38 Возвращает AudioBusId
```

<a id="sym-101536"></a>

## UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 46 · prototype

```
UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101537"></a>

## UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 47 · prototype

```
UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101538"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 49 · prototype

```
uint32 UE::Audio::Insights::FAudioBusStartMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99511)

<a id="sym-101539"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 50 · function

```
const FName UE::Audio::Insights::FAudioBusStartMessage::GetMessageName() const
```

AST · строки 50–50

```
50 Возвращает AudioBusMessageNames::Start
```

<a id="sym-101540"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 51 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99512)

<a id="sym-101541"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 60 · prototype

```
UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101542"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 61 · prototype

```
UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101543"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 63 · function

```
uint32 UE::Audio::Insights::FAudioBusHasActivityMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FAudioBusHasActivityMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает sizeof(FAudioBusHasActivityMessage)
```

<a id="sym-101544"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 64 · function

```
const FName UE::Audio::Insights::FAudioBusHasActivityMessage::GetMessageName() const
```

AST · строки 64–64

```
64 Возвращает AudioBusMessageNames::HasActivity
```

<a id="sym-101545"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 65 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99516)

<a id="sym-101546"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 72 · prototype

```
UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101547"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 73 · prototype

```
UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101548"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 75 · function

```
uint32 UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FAudioBusEnvelopeFollowerEnabledMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает sizeof(FAudioBusEnvelopeFollowerEnabledMessage)
```

<a id="sym-101549"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 76 · function

```
const FName UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetMessageName() const
```

AST · строки 76–76

```
76 Возвращает AudioBusMessageNames::EnvelopeFollowerEnabled
```

<a id="sym-101550"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 77 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99520)

<a id="sym-101551"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 84 · prototype

```
UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101552"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 85 · prototype

```
UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101553"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 87 · prototype

```
uint32 UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99524)

<a id="sym-101554"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 88 · function

```
const FName UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetMessageName() const
```

AST · строки 88–88

```
88 Возвращает AudioBusMessageNames::EnvelopeValues
```

<a id="sym-101555"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 89 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99525)

<a id="sym-101556"></a>

## UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 96 · prototype

```
UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101557"></a>

## UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 97 · prototype

```
UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-101558"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 99 · function

```
uint32 UE::Audio::Insights::FAudioBusStopMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FAudioBusStopMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает sizeof(FAudioBusStopMessage)
```

<a id="sym-101559"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 100 · function

```
const FName UE::Audio::Insights::FAudioBusStopMessage::GetMessageName() const
```

AST · строки 100–100

```
100 Возвращает AudioBusMessageNames::Stop
```

<a id="sym-101560"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 101 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99529)

<a id="sym-101561"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 117 · prototype

```
UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry()
```

[Разбор связанной реализации](symbols-0100.md#sym-99532)

<a id="sym-101562"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 118 · prototype

```
UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry(FAudioBusDashboardEntry & Other)
```

[Разбор связанной реализации](symbols-0100.md#sym-99533)

<a id="sym-101563"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::~FAudioBusDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 120 · prototype

```
UE::Audio::Insights::FAudioBusDashboardEntry::~FAudioBusDashboardEntry()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101564"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::operator =

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 122 · prototype

```
FAudioBusDashboardEntry & UE::Audio::Insights::FAudioBusDashboardEntry::operator =(const FAudioBusDashboardEntry & Other)
```

[Разбор связанной реализации](symbols-0100.md#sym-99534)

<a id="sym-101565"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 124 · function

```
FText UE::Audio::Insights::FAudioBusDashboardEntry::GetDisplayName() const
```

AST · строки 124–124

```
124 Возвращает FText::FromString(AudioBusType == EAudioBusType::AssetBased ? FSoftObjectPath(Name).GetAssetName() : Name)
```

<a id="sym-101566"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::GetObjectPath

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 125 · function

```
FString UE::Audio::Insights::FAudioBusDashboardEntry::GetObjectPath() const
```

AST · строки 125–125

```
125 Возвращает Name
```

<a id="sym-101567"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 126 · function

```
const UObject * UE::Audio::Insights::FAudioBusDashboardEntry::GetObject() const
```

AST · строки 126–126

```
126 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101568"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 127 · function

```
UObject * UE::Audio::Insights::FAudioBusDashboardEntry::GetObject()
```

AST · строки 127–127

```
127 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101569"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioBusTraceMessages.h, строка 128 · function

```
bool UE::Audio::Insights::FAudioBusDashboardEntry::IsValid() const
```

AST · строки 128–128

```
128 Возвращает AudioBusId != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101570"></a>

## UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 31 · prototype

```
UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101571"></a>

## UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 32 · prototype

```
UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99535)

<a id="sym-101572"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 34 · prototype

```
uint32 UE::Audio::Insights::FAudioEventLogMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99536)

<a id="sym-101573"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 35 · function

```
uint64 UE::Audio::Insights::FAudioEventLogMessage::GetID() const
```

AST · строки 35–35

```
35 Возвращает PlayOrder
```

<a id="sym-101574"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 36 · prototype

```
const FName UE::Audio::Insights::FAudioEventLogMessage::GetMessageName() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99537)

<a id="sym-101575"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 37 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99538)

<a id="sym-101576"></a>

## UE::Audio::Insights::FAudioEventLogDashboardEntry::FAudioEventLogDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 56 · prototype

```
UE::Audio::Insights::FAudioEventLogDashboardEntry::FAudioEventLogDashboardEntry()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101577"></a>

## UE::Audio::Insights::FAudioEventLogDashboardEntry::~FAudioEventLogDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 57 · prototype

```
UE::Audio::Insights::FAudioEventLogDashboardEntry::~FAudioEventLogDashboardEntry()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101578"></a>

## UE::Audio::Insights::FAudioEventLogDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/AudioEventLogTraceMessages.h, строка 59 · function

```
bool UE::Audio::Insights::FAudioEventLogDashboardEntry::IsValid() const
```

AST · строки 59–62

```
61 Возвращает MessageID != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101579"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::FBookmarkTraceMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/BookmarkTraceMessages.h, строка 17 · prototype

```
UE_API UE::Audio::Insights::FBookmarkTraceMessage::FBookmarkTraceMessage(double InTimestamp,const FString & InLabel)
```

[Разбор связанной реализации](symbols-0100.md#sym-99541)

<a id="sym-101580"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/BookmarkTraceMessages.h, строка 19 · function

```
uint64 UE::Audio::Insights::FBookmarkTraceMessage::GetID() const
```

AST · строки 19–19

```
19 Возвращает 0
```

<a id="sym-101581"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/BookmarkTraceMessages.h, строка 20 · function

```
const FName UE::Audio::Insights::FBookmarkTraceMessage::GetMessageName() const
```

AST · строки 20–20

```
20 Возвращает BookmarkMessageNames::Bookmark
```

<a id="sym-101582"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/BookmarkTraceMessages.h, строка 21 · prototype

```
UE_API uint32 UE::Audio::Insights::FBookmarkTraceMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99542)

<a id="sym-101583"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/BookmarkTraceMessages.h, строка 22 · prototype

```
UE_API FCacheWriteHandler UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99543)

<a id="sym-101584"></a>

## UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 21 · prototype

```
UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101585"></a>

## UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 22 · prototype

```
UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99546)

<a id="sym-101586"></a>

## UE::Audio::Insights::FOutputMeterMessageBase::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 24 · function

```
uint64 UE::Audio::Insights::FOutputMeterMessageBase::GetID() const
```

AST · строки 24–24

```
24 Возвращает SubmixId
```

<a id="sym-101587"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 32 · prototype

```
UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101588"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 33 · prototype

```
UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99547)

<a id="sym-101589"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 35 · function

```
const FName UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetMessageName() const
```

AST · строки 35–35

```
35 Возвращает OutputMeterMessageNames::MainSubmixLoaded
```

<a id="sym-101590"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 36 · prototype

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99548)

<a id="sym-101591"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 37 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99549)

<a id="sym-101592"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 42 · prototype

```
UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101593"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 43 · prototype

```
UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99552)

<a id="sym-101594"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 45 · function

```
const FName UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetMessageName() const
```

AST · строки 45–45

```
45 Возвращает OutputMeterMessageNames::MainSubmixAlivePing
```

<a id="sym-101595"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 46 · prototype

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99553)

<a id="sym-101596"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 47 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99554)

<a id="sym-101597"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 52 · prototype

```
UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101598"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 53 · prototype

```
UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99557)

<a id="sym-101599"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 55 · function

```
const FName UE::Audio::Insights::FOutputMeterTruePeakMessage::GetMessageName() const
```

AST · строки 55–55

```
55 Возвращает OutputMeterMessageNames::TruePeak
```

<a id="sym-101600"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 56 · prototype

```
uint32 UE::Audio::Insights::FOutputMeterTruePeakMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99558)

<a id="sym-101601"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 57 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99559)

<a id="sym-101602"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 64 · prototype

```
UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101603"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 65 · prototype

```
UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99562)

<a id="sym-101604"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 67 · function

```
const FName UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetMessageName() const
```

AST · строки 67–67

```
67 Возвращает OutputMeterMessageNames::LKFSValues
```

<a id="sym-101605"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 68 · prototype

```
uint32 UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99563)

<a id="sym-101606"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 69 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99564)

<a id="sym-101607"></a>

## UE::Audio::Insights::FOutputMeterDashboardEntry::FOutputMeterDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 81 · prototype

```
UE::Audio::Insights::FOutputMeterDashboardEntry::FOutputMeterDashboardEntry()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101608"></a>

## UE::Audio::Insights::FOutputMeterDashboardEntry::~FOutputMeterDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 82 · prototype

```
UE::Audio::Insights::FOutputMeterDashboardEntry::~FOutputMeterDashboardEntry()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101609"></a>

## UE::Audio::Insights::FOutputMeterDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/OutputMeterTraceMessages.h, строка 84 · function

```
bool UE::Audio::Insights::FOutputMeterDashboardEntry::IsValid() const
```

AST · строки 84–87

```
86 Возвращает SubmixId != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101610"></a>

## UE::Audio::Insights::FSignalFlowEntryKey::FSignalFlowEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowEntryKey.h, строка 46 · prototype

```
UE::Audio::Insights::FSignalFlowEntryKey::FSignalFlowEntryKey()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101611"></a>

## UE::Audio::Insights::FSignalFlowEntryKey::FSignalFlowEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowEntryKey.h, строка 47 · function

```
UE::Audio::Insights::FSignalFlowEntryKey::FSignalFlowEntryKey(const::Audio::FDeviceId InDeviceID,const ESignalFlowEntryType InEntryType,const uint32 InEntryID)
```

AST · строки 47–52

```
48 Инициализирует — : DeviceID(InDeviceID) , EntryType(InEntryType) , EntryID(InEntryID)
51 Пустое тело функции.
```

<a id="sym-101612"></a>

## UE::Audio::Insights::GetTypeHash

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowEntryKey.h, строка 54 · function

```
uint32 UE::Audio::Insights::GetTypeHash(const FSignalFlowEntryKey & Key)
```

AST · строки 54–57

```
56 Возвращает HashCombine(GetTypeHash(Key.DeviceID), GetTypeHash(static_cast<int32>(Key.EntryType)), GetTypeHash(Key.EntryID))
```

<a id="sym-101613"></a>

## UE::Audio::Insights::FSignalFlowEntryKey::operator ==

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowEntryKey.h, строка 59 · function

```
bool UE::Audio::Insights::FSignalFlowEntryKey::operator ==(const FSignalFlowEntryKey & InOther) const
```

AST · строки 59–62

```
61 Возвращает DeviceID == InOther.DeviceID && EntryType == InOther.EntryType && EntryID == InOther.EntryID
```

<a id="sym-101614"></a>

## UE::Audio::Insights::FSignalFlowEntryKey::operator <

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowEntryKey.h, строка 64 · function

```
bool UE::Audio::Insights::FSignalFlowEntryKey::operator <(const FSignalFlowEntryKey & InOther) const
```

AST · строки 64–77

```
66 Если (DeviceID != InOther.DeviceID)
68   Возвращает DeviceID < InOther.DeviceID
71 Если (EntryType != InOther.EntryType)
73   Возвращает static_cast<int32>(EntryType) < static_cast<int32>(InOther.EntryType)
76 Возвращает EntryID < InOther.EntryID
```

<a id="sym-101615"></a>

## UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 27 · prototype

```
UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101616"></a>

## UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 28 · prototype

```
UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99570)

<a id="sym-101617"></a>

## UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 35 · prototype

```
UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101618"></a>

## UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 36 · prototype

```
UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99571)

<a id="sym-101619"></a>

## UE::Audio::Insights::FSignalFlowSendMessageBase::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 38 · prototype

```
uint32 UE::Audio::Insights::FSignalFlowSendMessageBase::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99572)

<a id="sym-101620"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::FSoundToBusSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 52 · prototype

```
UE::Audio::Insights::FSoundToBusSendMessage::FSoundToBusSendMessage()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101621"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::FSoundToBusSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 53 · function

```
UE::Audio::Insights::FSoundToBusSendMessage::FSoundToBusSendMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 53–56

```
54 Инициализирует — : FSignalFlowSendMessageBase(InContext)
55 Пустое тело функции.
```

<a id="sym-101622"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 58 · function

```
uint64 UE::Audio::Insights::FSoundToBusSendMessage::GetID() const
```

Возвращает результат GetTypeHash с аргументами FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GetTypeHash(FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID })
```

<a id="sym-101623"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 59 · function

```
const FName UE::Audio::Insights::FSoundToBusSendMessage::GetMessageName() const
```

AST · строки 59–59

```
59 Возвращает SignalFlowMessageNames::SoundWaveToBusSend
```

<a id="sym-101624"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 60 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundToBusSendMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99575)

<a id="sym-101625"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::FBusPatchWriterConnectedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 65 · prototype

```
UE::Audio::Insights::FBusPatchWriterConnectedMessage::FBusPatchWriterConnectedMessage()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101626"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::FBusPatchWriterConnectedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 66 · function

```
UE::Audio::Insights::FBusPatchWriterConnectedMessage::FBusPatchWriterConnectedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 66–69

```
67 Инициализирует — : FSignalFlowSendMessageBase(InContext)
68 Пустое тело функции.
```

<a id="sym-101627"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 71 · function

```
uint64 UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetID() const
```

Возвращает результат GetTypeHash с аргументами FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает GetTypeHash(FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID })
```

<a id="sym-101628"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 72 · function

```
const FName UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetMessageName() const
```

AST · строки 72–72

```
72 Возвращает SignalFlowMessageNames::BusPatchWriterConnected
```

<a id="sym-101629"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 73 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99576)

<a id="sym-101630"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::FBusPatchReaderConnectedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 78 · prototype

```
UE::Audio::Insights::FBusPatchReaderConnectedMessage::FBusPatchReaderConnectedMessage()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101631"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::FBusPatchReaderConnectedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 79 · function

```
UE::Audio::Insights::FBusPatchReaderConnectedMessage::FBusPatchReaderConnectedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 79–82

```
80 Инициализирует — : FSignalFlowSendMessageBase(InContext)
81 Пустое тело функции.
```

<a id="sym-101632"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 84 · function

```
uint64 UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetID() const
```

Возвращает результат GetTypeHash с аргументами FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::AudioBus, SenderID }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает GetTypeHash(FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::AudioBus, SenderID })
```

<a id="sym-101633"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 85 · function

```
const FName UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetMessageName() const
```

AST · строки 85–85

```
85 Возвращает SignalFlowMessageNames::BusPatchReaderConnected
```

<a id="sym-101634"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 86 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99577)

<a id="sym-101635"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::FSoundToSubmixSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 91 · prototype

```
UE::Audio::Insights::FSoundToSubmixSendMessage::FSoundToSubmixSendMessage()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101636"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::FSoundToSubmixSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 92 · function

```
UE::Audio::Insights::FSoundToSubmixSendMessage::FSoundToSubmixSendMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 92–95

```
93 Инициализирует — : FSignalFlowSendMessageBase(InContext)
94 Пустое тело функции.
```

<a id="sym-101637"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 97 · function

```
uint64 UE::Audio::Insights::FSoundToSubmixSendMessage::GetID() const
```

Возвращает результат GetTypeHash с аргументами FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает GetTypeHash(FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::SoundSource, SenderID })
```

<a id="sym-101638"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 98 · function

```
const FName UE::Audio::Insights::FSoundToSubmixSendMessage::GetMessageName() const
```

AST · строки 98–98

```
98 Возвращает SignalFlowMessageNames::SoundWaveToSubmixSend
```

<a id="sym-101639"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 99 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundToSubmixSendMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99578)

<a id="sym-101640"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 104 · prototype

```
UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101641"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 105 · prototype

```
UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99573)

<a id="sym-101642"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 107 · function

```
uint64 UE::Audio::Insights::FSubmixToSubmixSendMessage::GetID() const
```

Возвращает результат GetTypeHash с аргументами FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::Submix, SenderID }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает GetTypeHash(FSignalFlowEntryKey{ DeviceId, ESignalFlowEntryType::Submix, SenderID })
```

<a id="sym-101643"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 108 · function

```
const FName UE::Audio::Insights::FSubmixToSubmixSendMessage::GetMessageName() const
```

AST · строки 108–108

```
108 Возвращает SignalFlowMessageNames::SubmixToSubmixSend
```

<a id="sym-101644"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 109 · prototype

```
uint32 UE::Audio::Insights::FSubmixToSubmixSendMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99574)

<a id="sym-101645"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 110 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99579)

<a id="sym-101646"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::FSignalFlowDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 160 · prototype

```
UE::Audio::Insights::FSignalFlowDashboardEntry::FSignalFlowDashboardEntry()
```

[Разбор связанной реализации](symbols-0100.md#sym-99582)

<a id="sym-101647"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::~FSignalFlowDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 161 · prototype

```
UE::Audio::Insights::FSignalFlowDashboardEntry::~FSignalFlowDashboardEntry()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101648"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 163 · function

```
FText UE::Audio::Insights::FSignalFlowDashboardEntry::GetDisplayName() const
```

AST · строки 163–167

```
165 Объявляет — const FString DisplayName = FSoftObjectPath(Name).GetAssetName();
166 Возвращает DisplayName.IsEmpty() ? FText::FromString(Name) : FText::FromString(DisplayName)
```

<a id="sym-101649"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::GetObjectPath

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 169 · function

```
FString UE::Audio::Insights::FSignalFlowDashboardEntry::GetObjectPath() const
```

AST · строки 169–169

```
169 Возвращает Name
```

<a id="sym-101650"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 170 · function

```
const UObject * UE::Audio::Insights::FSignalFlowDashboardEntry::GetObject() const
```

AST · строки 170–170

```
170 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101651"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 171 · function

```
UObject * UE::Audio::Insights::FSignalFlowDashboardEntry::GetObject()
```

AST · строки 171–171

```
171 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101652"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 172 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardEntry::IsValid() const
```

AST · строки 172–172

```
172 Возвращает SignalFlowNodeID != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101653"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::GetSignalFlowEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 174 · function

```
FSignalFlowEntryKey UE::Audio::Insights::FSignalFlowDashboardEntry::GetSignalFlowEntryKey() const
```

AST · строки 174–174

```
174 Возвращает { DeviceId, EntryType, SignalFlowNodeID }
```

<a id="sym-101654"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::WriteNewAmplitudeValue

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 176 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardEntry::WriteNewAmplitudeValue(const float Value)
```

[Разбор связанной реализации](symbols-0100.md#sym-99583)

<a id="sym-101655"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::ResetDataBuffers

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 177 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardEntry::ResetDataBuffers()
```

[Разбор связанной реализации](symbols-0100.md#sym-99584)

<a id="sym-101656"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::IsEntryAmplitudeWindowSilent

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SignalFlowTraceMessages.h, строка 178 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardEntry::IsEntryAmplitudeWindowSilent() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99585)

<a id="sym-101657"></a>

## UE::Audio::Insights::SoundMessageUtils::GeneratePlayOrderUniqueID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 63 · prototype

```
uint64 UE::Audio::Insights::SoundMessageUtils::GeneratePlayOrderUniqueID(const uint32 ActiveSoundPlayOrder,const uint32 WaveInstancePlayOrder)
```

[Разбор связанной реализации](symbols-0100.md#sym-99586)

<a id="sym-101658"></a>

## UE::Audio::Insights::SoundMessageUtils::IsPriorityValueSetToMax

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 64 · prototype

```
bool UE::Audio::Insights::SoundMessageUtils::IsPriorityValueSetToMax(const float PriorityValue)
```

[Разбор связанной реализации](symbols-0100.md#sym-99587)

<a id="sym-101659"></a>

## UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 70 · prototype

```
UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101660"></a>

## UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 71 · prototype

```
UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99591)

<a id="sym-101661"></a>

## UE::Audio::Insights::FSoundParameterMessage::FSoundParameterMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 78 · prototype

```
UE::Audio::Insights::FSoundParameterMessage::FSoundParameterMessage()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101662"></a>

## UE::Audio::Insights::FSoundParameterMessage::FSoundParameterMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 80 · function

```
UE::Audio::Insights::FSoundParameterMessage::FSoundParameterMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 80–85

```
81 Инициализирует — : FSoundMessageBase(InContext)
83 Записывает в WaveInstancePlayOrder значение InContext.EventData.GetValue<uint32>("PlayOrder")
84 Записывает в ActiveSoundPlayOrder значение InContext.EventData.GetValue<uint32>("ActiveSoundPlayOrder")
```

<a id="sym-101663"></a>

## UE::Audio::Insights::FSoundParameterMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 87 · function

```
uint64 UE::Audio::Insights::FSoundParameterMessage::GetID() const
```

Возвращает результат SoundMessageUtils::GeneratePlayOrderUniqueID с аргументами ActiveSoundPlayOrder, WaveInstancePlayOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает SoundMessageUtils::GeneratePlayOrderUniqueID(ActiveSoundPlayOrder, WaveInstancePlayOrder)
```

<a id="sym-101664"></a>

## UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 95 · prototype

```
UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101665"></a>

## UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 96 · prototype

```
UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99592)

<a id="sym-101666"></a>

## UE::Audio::Insights::FSoundStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 98 · prototype

```
uint32 UE::Audio::Insights::FSoundStartMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99593)

<a id="sym-101667"></a>

## UE::Audio::Insights::FSoundStartMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 99 · function

```
const FName UE::Audio::Insights::FSoundStartMessage::GetMessageName() const
```

AST · строки 99–99

```
99 Возвращает SoundMessageNames::SoundStart
```

<a id="sym-101668"></a>

## UE::Audio::Insights::FSoundStartMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 100 · function

```
uint64 UE::Audio::Insights::FSoundStartMessage::GetID() const
```

AST · строки 100–100

```
100 Возвращает ActiveSoundPlayOrder
```

<a id="sym-101669"></a>

## UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 101 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99597)

<a id="sym-101670"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::FSoundIsAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 112 · prototype

```
UE::Audio::Insights::FSoundIsAlivePingMessage::FSoundIsAlivePingMessage()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101671"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::FSoundIsAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 113 · function

```
UE::Audio::Insights::FSoundIsAlivePingMessage::FSoundIsAlivePingMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 113–116

```
114 Инициализирует — : FSoundStartMessage(InContext)
115 Пустое тело функции.
```

<a id="sym-101672"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 118 · function

```
const FName UE::Audio::Insights::FSoundIsAlivePingMessage::GetMessageName() const
```

AST · строки 118–118

```
118 Возвращает SoundMessageNames::SoundIsAlivePing
```

<a id="sym-101673"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 119 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99600)

<a id="sym-101674"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::FSoundWaveStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 124 · prototype

```
UE::Audio::Insights::FSoundWaveStartMessage::FSoundWaveStartMessage()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101675"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::FSoundWaveStartMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 126 · function

```
UE::Audio::Insights::FSoundWaveStartMessage::FSoundWaveStartMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 126–134

```
127 Инициализирует — : FSoundStartMessage(InContext)
129 Записывает в WaveInstancePlayOrder значение InContext.EventData.GetValue<uint32>("PlayOrder")
130 Записывает в ActiveSoundPlayOrder значение InContext.EventData.GetValue<uint32>("ActiveSoundPlayOrder")
131 Записывает в SourceBusID значение InContext.EventData.GetValue<int32>("SourceBusID", INDEX_NONE)
133 Вызывает InContext.EventData.GetString("ActorIconName", ActorIconName)
```

<a id="sym-101676"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 136 · prototype

```
uint32 UE::Audio::Insights::FSoundWaveStartMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99594)

<a id="sym-101677"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 137 · function

```
const FName UE::Audio::Insights::FSoundWaveStartMessage::GetMessageName() const
```

AST · строки 137–137

```
137 Возвращает SoundMessageNames::SoundWaveStart
```

<a id="sym-101678"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 138 · function

```
uint64 UE::Audio::Insights::FSoundWaveStartMessage::GetID() const
```

Возвращает результат SoundMessageUtils::GeneratePlayOrderUniqueID с аргументами ActiveSoundPlayOrder, WaveInstancePlayOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает SoundMessageUtils::GeneratePlayOrderUniqueID(ActiveSoundPlayOrder, WaveInstancePlayOrder)
```

<a id="sym-101679"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 139 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99603)

<a id="sym-101680"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::FSoundWaveIsAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 148 · prototype

```
UE::Audio::Insights::FSoundWaveIsAlivePingMessage::FSoundWaveIsAlivePingMessage()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101681"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::FSoundWaveIsAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 149 · function

```
UE::Audio::Insights::FSoundWaveIsAlivePingMessage::FSoundWaveIsAlivePingMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 149–152

```
150 Инициализирует — : FSoundWaveStartMessage(InContext)
151 Пустое тело функции.
```

<a id="sym-101682"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 154 · function

```
const FName UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetMessageName() const
```

AST · строки 154–154

```
154 Возвращает SoundMessageNames::SoundWaveIsAlivePing
```

<a id="sym-101683"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 155 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99606)

<a id="sym-101684"></a>

## UE::Audio::Insights::FSoundStopMessage::FSoundStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 160 · prototype

```
UE::Audio::Insights::FSoundStopMessage::FSoundStopMessage()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101685"></a>

## UE::Audio::Insights::FSoundStopMessage::FSoundStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 161 · function

```
UE::Audio::Insights::FSoundStopMessage::FSoundStopMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 161–165

```
162 Инициализирует — : FSoundMessageBase(InContext)
164 Записывает в ActiveSoundPlayOrder значение InContext.EventData.GetValue<uint32>("PlayOrder")
```

<a id="sym-101686"></a>

## UE::Audio::Insights::FSoundStopMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 167 · prototype

```
uint32 UE::Audio::Insights::FSoundStopMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99595)

<a id="sym-101687"></a>

## UE::Audio::Insights::FSoundStopMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 168 · function

```
const FName UE::Audio::Insights::FSoundStopMessage::GetMessageName() const
```

AST · строки 168–168

```
168 Возвращает SoundMessageNames::SoundStop
```

<a id="sym-101688"></a>

## UE::Audio::Insights::FSoundStopMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 169 · function

```
uint64 UE::Audio::Insights::FSoundStopMessage::GetID() const
```

AST · строки 169–169

```
169 Возвращает ActiveSoundPlayOrder
```

<a id="sym-101689"></a>

## UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 170 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99609)

<a id="sym-101690"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::FSoundWaveStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 177 · prototype

```
UE::Audio::Insights::FSoundWaveStopMessage::FSoundWaveStopMessage()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101691"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::FSoundWaveStopMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 179 · function

```
UE::Audio::Insights::FSoundWaveStopMessage::FSoundWaveStopMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 179–184

```
180 Инициализирует — : FSoundMessageBase(InContext)
182 Записывает в WaveInstancePlayOrder значение InContext.EventData.GetValue<uint32>("PlayOrder")
183 Записывает в ActiveSoundPlayOrder значение InContext.EventData.GetValue<uint32>("ActiveSoundPlayOrder")
```

<a id="sym-101692"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 186 · prototype

```
uint32 UE::Audio::Insights::FSoundWaveStopMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99596)

<a id="sym-101693"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 187 · function

```
const FName UE::Audio::Insights::FSoundWaveStopMessage::GetMessageName() const
```

AST · строки 187–187

```
187 Возвращает SoundMessageNames::SoundWaveStop
```

<a id="sym-101694"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 188 · function

```
uint64 UE::Audio::Insights::FSoundWaveStopMessage::GetID() const
```

Возвращает результат SoundMessageUtils::GeneratePlayOrderUniqueID с аргументами ActiveSoundPlayOrder, WaveInstancePlayOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает SoundMessageUtils::GeneratePlayOrderUniqueID(ActiveSoundPlayOrder, WaveInstancePlayOrder)
```

<a id="sym-101695"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 189 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99612)

<a id="sym-101696"></a>

## UE::Audio::Insights::FSoundDashboardEntry::FSoundDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 250 · prototype

```
UE::Audio::Insights::FSoundDashboardEntry::FSoundDashboardEntry()
```

[Разбор связанной реализации](symbols-0100.md#sym-99621)

<a id="sym-101697"></a>

## UE::Audio::Insights::FSoundDashboardEntry::~FSoundDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 251 · prototype

```
UE::Audio::Insights::FSoundDashboardEntry::~FSoundDashboardEntry()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101698"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 253 · function

```
TObjectPtr<UObject> UE::Audio::Insights::FSoundDashboardEntry::GetObject()
```

AST · строки 253–253

```
253 Возвращает FSoftObjectPath(FullName).ResolveObject()
```

<a id="sym-101699"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 254 · function

```
const TObjectPtr<UObject> UE::Audio::Insights::FSoundDashboardEntry::GetObject() const
```

AST · строки 254–254

```
254 Возвращает FSoftObjectPath(FullName).ResolveObject()
```

<a id="sym-101700"></a>

## UE::Audio::Insights::FSoundDashboardEntry::SetName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 256 · function

```
void UE::Audio::Insights::FSoundDashboardEntry::SetName(const FString & InName)
```

AST · строки 256–265

```
258 Записывает в FullName значение InName
260 Объявляет — const FSoftObjectPath AssetPath(InName);
262 Записывает в DisplayNameStr значение AssetPath.IsValid() ? AssetPath.GetAssetName() : InName
263 Записывает в DisplayName значение AssetPath.IsValid() ? AssetPath.GetAssetFName() : FName(InName)
264 Записывает в DisplayNameText значение FText::FromString(AssetPath.IsValid() ? DisplayNameStr : InName)
```

<a id="sym-101701"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 267 · function

```
const FText & UE::Audio::Insights::FSoundDashboardEntry::GetDisplayName() const
```

Границы Ctags · строки 267–270

```
269 Возвращает DisplayNameText
```

<a id="sym-101702"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetDisplayFName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 272 · function

```
const FName & UE::Audio::Insights::FSoundDashboardEntry::GetDisplayFName() const
```

Границы Ctags · строки 272–275

```
274 Возвращает DisplayName
```

<a id="sym-101703"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetDisplayNameStr

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 277 · function

```
const FString & UE::Audio::Insights::FSoundDashboardEntry::GetDisplayNameStr() const
```

Границы Ctags · строки 277–280

```
279 Возвращает DisplayNameStr
```

<a id="sym-101704"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetEntryColor

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 282 · function

```
const FLinearColor & UE::Audio::Insights::FSoundDashboardEntry::GetEntryColor() const
```

Выбирает возвращаемое выражение по условию bIsCategory. При истинном условии вычисляется FLinearColor::White, при ложном — EntryColor.

Границы Ctags · строки 282–285

```
284 Возвращает bIsCategory ? FLinearColor::White : EntryColor
```

<a id="sym-101705"></a>

## UE::Audio::Insights::FSoundDashboardEntry::SetEntryColor

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 287 · function

```
void UE::Audio::Insights::FSoundDashboardEntry::SetEntryColor(const FLinearColor & Color)
```

Выполняет присваивание EntryColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в EntryColor значение Color
```

<a id="sym-101706"></a>

## UE::Audio::Insights::FSoundDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 292 · function

```
bool UE::Audio::Insights::FSoundDashboardEntry::IsValid() const
```

Результат определяет оператор != для левого операнда ActiveSoundPlayOrder и правого операнда INDEX_NONE.

AST · строки 292–292

```
292 Возвращает ActiveSoundPlayOrder != INDEX_NONE
```

<a id="sym-101707"></a>

## UE::Audio::Insights::FSoundDashboardEntry::GetEntryID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 293 · function

```
uint64 UE::Audio::Insights::FSoundDashboardEntry::GetEntryID() const
```

Возвращает результат SoundMessageUtils::GeneratePlayOrderUniqueID с аргументами ActiveSoundPlayOrder, WaveInstancePlayOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает SoundMessageUtils::GeneratePlayOrderUniqueID(ActiveSoundPlayOrder, WaveInstancePlayOrder)
```

<a id="sym-101708"></a>

## UE::Audio::Insights::FSoundDashboardEntry::HasSetInitExpansion

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 295 · function

```
bool UE::Audio::Insights::FSoundDashboardEntry::HasSetInitExpansion() const
```

AST · строки 295–295

```
295 Возвращает bHasSetInitExpansion
```

<a id="sym-101709"></a>

## UE::Audio::Insights::FSoundDashboardEntry::ResetHasSetInitExpansion

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 296 · function

```
void UE::Audio::Insights::FSoundDashboardEntry::ResetHasSetInitExpansion()
```

Выполняет присваивание bHasSetInitExpansion из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–296

```
296 Записывает в bHasSetInitExpansion значение true
```

<a id="sym-101710"></a>

## UE::Audio::Insights::FSoundDashboardEntry::ResetDataBuffers

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SoundTraceMessages.h, строка 298 · prototype

```
void UE::Audio::Insights::FSoundDashboardEntry::ResetDataBuffers(const uint32 DataPointsCapacity)
```

[Разбор связанной реализации](symbols-0100.md#sym-99622)

<a id="sym-101711"></a>

## UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 29 · prototype

```
UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101712"></a>

## UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 30 · prototype

```
UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99623)

<a id="sym-101713"></a>

## UE::Audio::Insights::FSubmixMessageBase::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 32 · function

```
uint64 UE::Audio::Insights::FSubmixMessageBase::GetID() const
```

AST · строки 32–32

```
32 Возвращает SubmixId
```

<a id="sym-101714"></a>

## UE::Audio::Insights::FSubmixMessageBase::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 33 · function

```
uint32 UE::Audio::Insights::FSubmixMessageBase::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSubmixMessageBase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает sizeof(FSubmixMessageBase)
```

<a id="sym-101715"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 41 · prototype

```
UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101716"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 42 · prototype

```
UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99624)

<a id="sym-101717"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 44 · prototype

```
uint32 UE::Audio::Insights::FSubmixLoadedMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99625)

<a id="sym-101718"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 45 · function

```
const FName UE::Audio::Insights::FSubmixLoadedMessage::GetMessageName() const
```

AST · строки 45–45

```
45 Возвращает SubmixMessageNames::Loaded
```

<a id="sym-101719"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 46 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99626)

<a id="sym-101720"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::FSubmixAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 55 · prototype

```
UE::Audio::Insights::FSubmixAlivePingMessage::FSubmixAlivePingMessage()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101721"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::FSubmixAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 56 · function

```
UE::Audio::Insights::FSubmixAlivePingMessage::FSubmixAlivePingMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 56–59

```
57 Инициализирует — : FSubmixLoadedMessage(InContext)
58 Пустое тело функции.
```

<a id="sym-101722"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 61 · function

```
const FName UE::Audio::Insights::FSubmixAlivePingMessage::GetMessageName() const
```

AST · строки 61–61

```
61 Возвращает SubmixMessageNames::IsAlivePing
```

<a id="sym-101723"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 62 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99629)

<a id="sym-101724"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 67 · prototype

```
UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101725"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 68 · prototype

```
UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99632)

<a id="sym-101726"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 70 · function

```
uint32 UE::Audio::Insights::FSubmixHasActivityMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSubmixHasActivityMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает sizeof(FSubmixHasActivityMessage)
```

<a id="sym-101727"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 71 · function

```
const FName UE::Audio::Insights::FSubmixHasActivityMessage::GetMessageName() const
```

AST · строки 71–71

```
71 Возвращает SubmixMessageNames::HasActivity
```

<a id="sym-101728"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 72 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99633)

<a id="sym-101729"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 79 · prototype

```
UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101730"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 80 · prototype

```
UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99636)

<a id="sym-101731"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 82 · function

```
uint32 UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSubmixEnvelopeFollowerEnabledMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает sizeof(FSubmixEnvelopeFollowerEnabledMessage)
```

<a id="sym-101732"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 83 · function

```
const FName UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetMessageName() const
```

AST · строки 83–83

```
83 Возвращает SubmixMessageNames::EnvelopeFollowerEnabled
```

<a id="sym-101733"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 84 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99637)

<a id="sym-101734"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 91 · prototype

```
UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101735"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 92 · prototype

```
UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99640)

<a id="sym-101736"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 94 · prototype

```
uint32 UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99641)

<a id="sym-101737"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 95 · function

```
const FName UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetMessageName() const
```

AST · строки 95–95

```
95 Возвращает SubmixMessageNames::EnvelopeValues
```

<a id="sym-101738"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 96 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99642)

<a id="sym-101739"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 103 · prototype

```
UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101740"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 104 · prototype

```
UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99645)

<a id="sym-101741"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 106 · function

```
uint32 UE::Audio::Insights::FSubmixUnloadedMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSubmixUnloadedMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает sizeof(FSubmixUnloadedMessage)
```

<a id="sym-101742"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 107 · function

```
const FName UE::Audio::Insights::FSubmixUnloadedMessage::GetMessageName() const
```

AST · строки 107–107

```
107 Возвращает SubmixMessageNames::Unloaded
```

<a id="sym-101743"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 108 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99646)

<a id="sym-101744"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 125 · prototype

```
UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry()
```

[Разбор связанной реализации](symbols-0100.md#sym-99649)

<a id="sym-101745"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 126 · prototype

```
UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry(FSubmixDashboardEntry & Other)
```

[Разбор связанной реализации](symbols-0100.md#sym-99650)

<a id="sym-101746"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::~FSubmixDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 128 · prototype

```
UE::Audio::Insights::FSubmixDashboardEntry::~FSubmixDashboardEntry()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101747"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::operator =

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 130 · prototype

```
FSubmixDashboardEntry & UE::Audio::Insights::FSubmixDashboardEntry::operator =(const FSubmixDashboardEntry & Other)
```

[Разбор связанной реализации](symbols-0100.md#sym-99651)

<a id="sym-101748"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 132 · function

```
FText UE::Audio::Insights::FSubmixDashboardEntry::GetDisplayName() const
```

AST · строки 132–132

```
132 Возвращает FText::FromString(FSoftObjectPath(Name).GetAssetName())
```

<a id="sym-101749"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::GetObjectPath

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 133 · function

```
FString UE::Audio::Insights::FSubmixDashboardEntry::GetObjectPath() const
```

AST · строки 133–133

```
133 Возвращает Name
```

<a id="sym-101750"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 134 · function

```
const UObject * UE::Audio::Insights::FSubmixDashboardEntry::GetObject() const
```

AST · строки 134–134

```
134 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101751"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 135 · function

```
UObject * UE::Audio::Insights::FSubmixDashboardEntry::GetObject()
```

AST · строки 135–135

```
135 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-101752"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 136 · function

```
bool UE::Audio::Insights::FSubmixDashboardEntry::IsValid() const
```

AST · строки 136–136

```
136 Возвращает SubmixId != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101753"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::IsMainSubmix

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/SubmixTraceMessages.h, строка 138 · function

```
bool UE::Audio::Insights::FSubmixDashboardEntry::IsMainSubmix() const
```

AST · строки 138–138

```
138 Возвращает bIsMainSubmix
```

<a id="sym-101754"></a>

## UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 27 · prototype

```
UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101755"></a>

## UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 28 · prototype

```
UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99652)

<a id="sym-101756"></a>

## UE::Audio::Insights::FVirtualLoopMessageBase::GetID

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 30 · function

```
uint64 UE::Audio::Insights::FVirtualLoopMessageBase::GetID() const
```

AST · строки 30–30

```
30 Возвращает PlayOrder
```

<a id="sym-101757"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 38 · prototype

```
UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101758"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 39 · prototype

```
UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99653)

<a id="sym-101759"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 41 · function

```
const FName UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetMessageName() const
```

AST · строки 41–41

```
41 Возвращает VirtualLoopMessageNames::Virtualize
```

<a id="sym-101760"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 42 · prototype

```
uint32 UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99654)

<a id="sym-101761"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 43 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99655)

<a id="sym-101762"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 51 · prototype

```
UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101763"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 52 · prototype

```
UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99658)

<a id="sym-101764"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 54 · function

```
const FName UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetMessageName() const
```

AST · строки 54–54

```
54 Возвращает VirtualLoopMessageNames::StopOrRealize
```

<a id="sym-101765"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 55 · prototype

```
uint32 UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99659)

<a id="sym-101766"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 56 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99660)

<a id="sym-101767"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 61 · prototype

```
UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101768"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 62 · prototype

```
UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

[Разбор связанной реализации](symbols-0100.md#sym-99663)

<a id="sym-101769"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 64 · function

```
const FName UE::Audio::Insights::FVirtualLoopUpdateMessage::GetMessageName() const
```

AST · строки 64–64

```
64 Возвращает VirtualLoopMessageNames::Update
```

<a id="sym-101770"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 65 · prototype

```
uint32 UE::Audio::Insights::FVirtualLoopUpdateMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99664)

<a id="sym-101771"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 66 · prototype

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99665)

<a id="sym-101772"></a>

## UE::Audio::Insights::FVirtualLoopDashboardEntry::FVirtualLoopDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 84 · prototype

```
UE::Audio::Insights::FVirtualLoopDashboardEntry::FVirtualLoopDashboardEntry()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101773"></a>

## UE::Audio::Insights::FVirtualLoopDashboardEntry::~FVirtualLoopDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 85 · prototype

```
UE::Audio::Insights::FVirtualLoopDashboardEntry::~FVirtualLoopDashboardEntry()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101774"></a>

## UE::Audio::Insights::FVirtualLoopDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Messages/VirtualLoopTraceMessages.h, строка 87 · function

```
bool UE::Audio::Insights::FVirtualLoopDashboardEntry::IsValid() const
```

AST · строки 87–90

```
89 Возвращает PlayOrder != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-101775"></a>

## UE::Audio::Insights::TAssetProvider::TAssetProvider

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 21 · function

```
UE::Audio::Insights::TAssetProvider::TAssetProvider()
```

AST · строки 21–33

```
23 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
25 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddRaw(this, &TAssetProvider::HandleOnAssetAdded)
26 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &TAssetProvider::HandleOnAssetRemoved)
27 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &TAssetProvider::HandleOnFilesLoaded)
29 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddRaw(this, &TAssetProvider::HandleOnActiveAudioDeviceCreated)
30 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &TAssetProvider::HandleOnActiveAudioDeviceDestroyed)
32 Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &TAssetProvider::HandleOnTraceStarted)
```

<a id="sym-101776"></a>

## UE::Audio::Insights::TAssetProvider::~TAssetProvider

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 35 · function

```
UE::Audio::Insights::TAssetProvider::~TAssetProvider()
```

AST · строки 35–48

```
37 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
39   Вызывает AssetRegistryModule->Get().OnAssetAdded().RemoveAll(this)
40   Вызывает AssetRegistryModule->Get().OnAssetRemoved().RemoveAll(this)
41   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(this)
44 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.RemoveAll(this)
45 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.RemoveAll(this)
47 Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
```

<a id="sym-101777"></a>

## UE::Audio::Insights::TAssetProvider::RequestEntriesUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 50 · function

```
void UE::Audio::Insights::TAssetProvider::RequestEntriesUpdate()
```

Передаёт управление UpdateAssetNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает UpdateAssetNames()
```

<a id="sym-101778"></a>

## UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 55 · prototype

```
UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam(FOnAssetAdded,const FString &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetAdded,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101779"></a>

## UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 58 · prototype

```
UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam(FOnAssetRemoved,const FString &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetRemoved,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101780"></a>

## UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 61 · prototype

```
UE::Audio::Insights::TAssetProvider::DECLARE_DELEGATE_OneParam(FOnAssetListUpdated,const TArray<FString> &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetListUpdated,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101781"></a>

## UE::Audio::Insights::TAssetProvider::UpdateAssetNames

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 65 · function

```
void UE::Audio::Insights::TAssetProvider::UpdateAssetNames()
```

AST · строки 65–88

```
68 Объявляет — TArray<FAssetData> AssetDataArray;
70 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
71 Вызывает AssetRegistryModule.Get().GetAssetsByClass(FTopLevelAssetPath(TAsset::StaticClass()), AssetDataArray)
74 Вызывает AssetPaths.Reset()
76 Объявляет — constexpr bool bShouldNotify = false;
77 Перебор — for (const FAssetData& AssetData : AssetDataArray)
79   Вызывает AddAssetPath(AssetData.GetObjectPathString(), bShouldNotify)
82 Вызывает AssetPaths.Sort([](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::IgnoreCase) < 0; })
87 Вызывает OnAssetListUpdated.ExecuteIfBound(AssetPaths)
```

<a id="sym-101782"></a>

## UE::Audio::Insights::TAssetProvider::UpdateAssetNames::__anond1aa71c60102

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 83 · function

```
UE::Audio::Insights::TAssetProvider::UpdateAssetNames::__anond1aa71c60102(const FString& A, const FString& B)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает A.Compare(B, ESearchCase::IgnoreCase) < 0
```

<a id="sym-101783"></a>

## UE::Audio::Insights::TAssetProvider::AddAssetPath

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 90 · function

```
void UE::Audio::Insights::TAssetProvider::AddAssetPath(const FString & InAssetPath,const bool bInShouldNotify)
```

AST · строки 90–107

```
92 Объявляет — const bool bIsAssetPathAlreadAdded = AssetPaths.ContainsByPredicate( [&InAssetPath](const FString& AssetPath) { return AssetPath == InAssetPath; });
98 Если (!bIsAssetPathAlreadAdded)
100   Вызывает AssetPaths.Emplace(InAssetPath)
102   Если (bInShouldNotify)
104     Вызывает OnAssetAdded.ExecuteIfBound(InAssetPath)
```

<a id="sym-101784"></a>

## UE::Audio::Insights::TAssetProvider::AddAssetPath::__anond1aa71c60202

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 94 · function

```
UE::Audio::Insights::TAssetProvider::AddAssetPath::__anond1aa71c60202(const FString& AssetPath)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&InAssetPath]
95 Возвращает AssetPath == InAssetPath
```

<a id="sym-101785"></a>

## UE::Audio::Insights::TAssetProvider::RemoveAssetPath

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 109 · function

```
void UE::Audio::Insights::TAssetProvider::RemoveAssetPath(const FString & InAssetPath)
```

AST · строки 109–116

```
111 Объявляет — const int32 NumRemovedItems = AssetPaths.Remove(InAssetPath);
112 Если (NumRemovedItems > 0)
114   Вызывает OnAssetRemoved.ExecuteIfBound(InAssetPath)
```

<a id="sym-101786"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnAssetAdded

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 118 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 118–125

```
120 Если (bAreFilesLoaded && InAssetData.AssetClassPath == FTopLevelAssetPath(TAsset::StaticClass()))
122   Объявляет — constexpr bool bShouldNotify = true;
123   Вызывает AddAssetPath(InAssetData.GetObjectPathString(), bShouldNotify)
```

<a id="sym-101787"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnAssetRemoved

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 127 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 127–133

```
129 Если (InAssetData.AssetClassPath == FTopLevelAssetPath(TAsset::StaticClass()))
131   Вызывает RemoveAssetPath(InAssetData.GetObjectPathString())
```

<a id="sym-101788"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnFilesLoaded

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 135 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnFilesLoaded()
```

AST · строки 135–139

```
137 Записывает в bAreFilesLoaded значение true
138 Вызывает UpdateAssetNames()
```

<a id="sym-101789"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnActiveAudioDeviceCreated

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 141 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnActiveAudioDeviceCreated(::Audio::FDeviceId InDeviceId)
```

Передаёт управление UpdateAssetNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает UpdateAssetNames()
```

<a id="sym-101790"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnActiveAudioDeviceDestroyed

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 146 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnActiveAudioDeviceDestroyed(::Audio::FDeviceId InDeviceId)
```

AST · строки 146–152

```
148 Если (GIsRunning)
150   Вызывает UpdateAssetNames()
```

<a id="sym-101791"></a>

## UE::Audio::Insights::TAssetProvider::HandleOnTraceStarted

Plugins/AudioInsights/Source/AudioInsights/Public/Providers/AssetProvider.h, строка 154 · function

```
void UE::Audio::Insights::TAssetProvider::HandleOnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

Передаёт управление UpdateAssetNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает UpdateAssetNames()
```

<a id="sym-101792"></a>

## FAudioEventLogVisibleColumns::FindProperty

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/AudioEventLogSettings.h, строка 66 · function

```
const FProperty * FAudioEventLogVisibleColumns::FindProperty(const FName & PropertyName) const
```

AST · строки 66–69

```
68 Возвращает StaticStruct()->FindPropertyByName(PropertyName)
```

<a id="sym-101793"></a>

## FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/AudioEventLogSettings.h, строка 93 · prototype

```
FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReadEventLogSettings,const FAudioEventLogSettings &)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadEventLogSettings,const FAudioEventLogSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101794"></a>

## FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/AudioEventLogSettings.h, строка 96 · prototype

```
FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWriteEventLogSettings,FAudioEventLogSettings &)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteEventLogSettings,FAudioEventLogSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101795"></a>

## FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/AudioEventLogSettings.h, строка 99 · prototype

```
FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestReadEventLogSettings)
```

Явное объявление · строки 99–99

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestReadEventLogSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101796"></a>

## FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/AudioEventLogSettings.h, строка 102 · prototype

```
FAudioEventLogSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestWriteEventLogSettings)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestWriteEventLogSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101797"></a>

## FCacheSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/CacheSettings.h, строка 70 · prototype

```
FCacheSettings::DECLARE_MULTICAST_DELEGATE(FOnCacheSizeSettingsChanged)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCacheSizeSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101798"></a>

## FSignalFlowNodeDetailFilterSettings::GetParameterIsVisible

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 34 · prototype

```
bool FSignalFlowNodeDetailFilterSettings::GetParameterIsVisible(const UE::Audio::Insights::ESignalFlowNodeDetailParam Param) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100092)

<a id="sym-101799"></a>

## FSignalFlowNodeDetailFilterSettings::GetNumVisibleParams

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 35 · prototype

```
int32 FSignalFlowNodeDetailFilterSettings::GetNumVisibleParams(const TSet<UE::Audio::Insights::ESignalFlowNodeDetailParam> & IgnoredParams=TSet<UE::Audio::Insights::ESignalFlowNodeDetailParam> ()) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100093)

<a id="sym-101800"></a>

## FSignalFlowNodeDetailFilterSettings::GetShowAllNodeDetailFiltersCheckboxState

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 36 · prototype

```
ECheckBoxState FSignalFlowNodeDetailFilterSettings::GetShowAllNodeDetailFiltersCheckboxState() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100094)

<a id="sym-101801"></a>

## FSignalFlowNodeDetailFilterSettings::ToggleEnableAllNodeDetailFilters

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 38 · prototype

```
void FSignalFlowNodeDetailFilterSettings::ToggleEnableAllNodeDetailFilters()
```

[Разбор связанной реализации](symbols-0101.md#sym-100095)

<a id="sym-101802"></a>

## FSignalFlowNodeDetailFilterSettings::SetParameterVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 39 · prototype

```
void FSignalFlowNodeDetailFilterSettings::SetParameterVisibility(const UE::Audio::Insights::ESignalFlowNodeDetailParam Param,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0101.md#sym-100096)

<a id="sym-101803"></a>

## FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 179 · prototype

```
FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReadSignalFlowSettings,const FSignalFlowSettings &)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadSignalFlowSettings,const FSignalFlowSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101804"></a>

## FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 182 · prototype

```
FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWriteSignalFlowSettings,FSignalFlowSettings &)
```

Явное объявление · строки 182–182

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteSignalFlowSettings,FSignalFlowSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101805"></a>

## FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 185 · prototype

```
FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestReadSignalFlowSettings)
```

Явное объявление · строки 185–185

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestReadSignalFlowSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101806"></a>

## FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SignalFlowSettings.h, строка 188 · prototype

```
FSignalFlowSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestWriteSignalFlowSettings)
```

Явное объявление · строки 188–188

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestWriteSignalFlowSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101807"></a>

## FSoundDashboardVisibleColumns::FindProperty

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SoundDashboardSettings.h, строка 118 · function

```
const FProperty * FSoundDashboardVisibleColumns::FindProperty(const FName & PropertyName) const
```

AST · строки 118–121

```
120 Возвращает StaticStruct()->FindPropertyByName(PropertyName)
```

<a id="sym-101808"></a>

## FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SoundDashboardSettings.h, строка 220 · prototype

```
FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReadSoundDashboardSettings,const FSoundDashboardSettings &)
```

Явное объявление · строки 220–220

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadSoundDashboardSettings,const FSoundDashboardSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101809"></a>

## FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SoundDashboardSettings.h, строка 223 · prototype

```
FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWriteSoundDashboardSettings,FSoundDashboardSettings &)
```

Явное объявление · строки 223–223

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteSoundDashboardSettings,FSoundDashboardSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-101810"></a>

## FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SoundDashboardSettings.h, строка 226 · prototype

```
FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestReadSoundDashboardSettings)
```

Явное объявление · строки 226–226

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestReadSoundDashboardSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101811"></a>

## FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/SoundDashboardSettings.h, строка 229 · prototype

```
FSoundDashboardSettings::DECLARE_MULTICAST_DELEGATE(FOnRequestWriteSoundDashboardSettings)
```

Явное объявление · строки 229–229

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestWriteSoundDashboardSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101812"></a>

## FVisibleColumnsSettings::~FVisibleColumnsSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettings.h, строка 24 · prototype

```
FVisibleColumnsSettings::~FVisibleColumnsSettings()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101813"></a>

## FVisibleColumnsSettings::GetIsVisible

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettings.h, строка 26 · prototype

```
UE_API bool FVisibleColumnsSettings::GetIsVisible(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100097)

<a id="sym-101814"></a>

## FVisibleColumnsSettings::SetIsVisible

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettings.h, строка 27 · prototype

```
UE_API void FVisibleColumnsSettings::SetIsVisible(const FName & ColumnId,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0101.md#sym-100098)

<a id="sym-101815"></a>

## FVisibleColumnsSettings::FindProperty

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettings.h, строка 31 · function

```
const FProperty * FVisibleColumnsSettings::FindProperty(const FName & PropertyName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-101816"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::FVisibleColumnsSettingsMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 31 · function

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::FVisibleColumnsSettingsMenu(TSharedRef<SHeaderRow> InHeaderRowWidget,const T & InVisibleColumnSettings)
```

AST · строки 31–35

```
32 Инициализирует — : HeaderRowWidget(InHeaderRowWidget) , VisibleColumnSettings(InVisibleColumnSettings)
34 Пустое тело функции.
```

<a id="sym-101817"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::~FVisibleColumnsSettingsMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 37 · prototype

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::~FVisibleColumnsSettingsMenu()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101818"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 40 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0102.md#sym-101829)

Комментарий исходника

```
Pass in a FMenuBuilder object to populate a sub-menu with visible columns settings
```

<a id="sym-101819"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 43 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0102.md#sym-101832)

Комментарий исходника

```
Call from SHeaderRow::OnHiddenColumnsListChanged callback to update the settings when the column visibility is changed from the header row
```

<a id="sym-101820"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ReadFromSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 46 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ReadFromSettings(const T & InVisibleColumnSettings)
```

[Разбор связанной реализации](symbols-0102.md#sym-101833)

Комментарий исходника

```
Call to cache/write the current column visibility settings from/to editor preferences
```

<a id="sym-101821"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::WriteToSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 47 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::WriteToSettings(T & OutVisibleColumnSettings)
```

[Разбор связанной реализации](symbols-0102.md#sym-101834)

<a id="sym-101822"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 50 · prototype

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::DECLARE_MULTICAST_DELEGATE(FOnVisibleColumnsSettingsUpdated)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibleColumnsSettingsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-101823"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleColumnVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 54 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleColumnVisibility(FName ColumnId)
```

[Разбор связанной реализации](symbols-0102.md#sym-101835)

<a id="sym-101824"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleAllColumnsVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 55 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleAllColumnsVisibility()
```

[Разбор связанной реализации](symbols-0102.md#sym-101836)

<a id="sym-101825"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::UpdateColumnVisabilityFromSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 57 · prototype

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::UpdateColumnVisabilityFromSettings(const FVisibleColumnsSettings & InVisibleColumnSettings)
```

[Разбор связанной реализации](symbols-0102.md#sym-101837)

<a id="sym-101826"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetIsColumnVisibleCheckedState

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 59 · prototype

```
ECheckBoxState UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetIsColumnVisibleCheckedState(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101838)

<a id="sym-101827"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 60 · prototype

```
ECheckBoxState UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101839)

<a id="sym-101828"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityText

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.h, строка 61 · prototype

```
FText UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityText() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101842)

<a id="sym-101829"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 12 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent(FMenuBuilder & OutMenuBuilder)
```

AST · строки 12–52

```
14 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
15 Если (!HeaderRowWidgetShared.IsValid())
17   Завершает вызов без значения
20 Вызывает OutMenuBuilder.AddMenuEntry ( TAttribute<FText>::CreateSP(this, &FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityText), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FVisibleColumnsSettingsMenu::ToggleAllColumnsVisibility), FCanExecuteAction::CreateLambda([]() { return true; }), FGetActionCheckState::CreateSP(this, &FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
35 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidgetShared->GetColumns())
37   Вызывает OutMenuBuilder.AddMenuEntry ( Column.DefaultText, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FVisibleColumnsSettingsMenu::ToggleColumnVisibility, Column.ColumnId), FCanExecuteAction::CreateLambda([]() { return true; }), FGetActionCheckState::CreateSP(this, &FVisibleColumnsSettingsMenu::GetIsColumnVisibleCheckedState, Column.ColumnId) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-101830"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent::__anon7df07e7e0102

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 28 · function

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent::__anon7df07e7e0102()
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Возвращает true
```

<a id="sym-101831"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent::__anon7df07e7e0202

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 45 · function

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::BuildVisibleColumnsMenuContent::__anon7df07e7e0202()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает true
```

<a id="sym-101832"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 55 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::OnHiddenColumnsListChanged()
```

AST · строки 55–70

```
57 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
58 Если (!HeaderRowWidgetShared.IsValid() || !VisibleColumnSettings)
60   Завершает вызов без значения
64 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidgetShared->GetColumns())
66   Вызывает VisibleColumnSettings->SetIsVisible(Column.ColumnId, Column.bIsVisible)
69 Вызывает OnVisibleColumnsSettingsUpdated.Broadcast()
```

<a id="sym-101833"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ReadFromSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 73 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ReadFromSettings(const T & InVisibleColumnSettings)
```

AST · строки 73–90

```
75 Объявляет — const UScriptStruct* VisibleColumnSettingsStruct = FVisibleColumnsSettings::StaticStruct();
76 Объявляет — const UScriptStruct* SettingsStruct = T::StaticStruct();
78 Если (SettingsStruct->IsChildOf(VisibleColumnSettingsStruct))
81   Вызывает VisibleColumnSettings.Reset()
83   Вызывает UpdateColumnVisabilityFromSettings(InVisibleColumnSettings)
85   Вызывает VisibleColumnSettings.Emplace()
87   Объявляет — T& CastStruct = static_cast<T&>(VisibleColumnSettings.GetValue());
88   Записывает в CastStruct значение InVisibleColumnSettings
```

<a id="sym-101834"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::WriteToSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 93 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::WriteToSettings(T & OutVisibleColumnSettings)
```

AST · строки 93–106

```
95 Если (VisibleColumnSettings)
97   Объявляет — const UScriptStruct* VisibleColumnSettingsStruct = FVisibleColumnsSettings::StaticStruct();
98   Объявляет — const UScriptStruct* SettingsStruct = T::StaticStruct();
100   Если (SettingsStruct->IsChildOf(VisibleColumnSettingsStruct))
102     Объявляет — T& CastStruct = static_cast<T&>(VisibleColumnSettings.GetValue());
103     Записывает в OutVisibleColumnSettings значение CastStruct
```

<a id="sym-101835"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleColumnVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 109 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleColumnVisibility(FName ColumnId)
```

AST · строки 109–119

```
111 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
112 Если (!HeaderRowWidgetShared.IsValid())
114   Завершает вызов без значения
117 Объявляет — const bool bIsColumnVisible = HeaderRowWidgetShared->IsColumnVisible(ColumnId);
118 Вызывает HeaderRowWidgetShared->SetShowGeneratedColumn(ColumnId, !bIsColumnVisible)
```

<a id="sym-101836"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleAllColumnsVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 122 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::ToggleAllColumnsVisibility()
```

AST · строки 122–147

```
124 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
125 Если (!HeaderRowWidgetShared.IsValid())
127   Завершает вызов без значения
130 Объявляет — const ECheckBoxState CurrentState = GetToggleAllColumnsVisibilityCheckState();
131 Объявляет — const bool bVisibleIsDesired = CurrentState == ECheckBoxState::Unchecked || CurrentState == ECheckBoxState::Undetermined;
134 Вызывает VisibleColumnSettings.Reset()
136 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidgetShared->GetColumns())
138   Если (Column.bIsVisible != bVisibleIsDesired)
140     Вызывает HeaderRowWidgetShared->SetShowGeneratedColumn(Column.ColumnId, bVisibleIsDesired)
145 Вызывает VisibleColumnSettings.Emplace()
146 Вызывает OnHiddenColumnsListChanged()
```

<a id="sym-101837"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::UpdateColumnVisabilityFromSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 150 · function

```
void UE::Audio::Insights::FVisibleColumnsSettingsMenu::UpdateColumnVisabilityFromSettings(const FVisibleColumnsSettings & InVisibleColumnSettings)
```

AST · строки 150–166

```
152 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
153 Если (!HeaderRowWidgetShared.IsValid())
155   Завершает вызов без значения
158 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidgetShared->GetColumns())
160   Объявляет — const bool bShowColumn = InVisibleColumnSettings.GetIsVisible(Column.ColumnId);
161   Если (Column.bIsVisible != bShowColumn)
163     Вызывает HeaderRowWidgetShared->SetShowGeneratedColumn(Column.ColumnId, bShowColumn)
```

<a id="sym-101838"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetIsColumnVisibleCheckedState

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 169 · function

```
ECheckBoxState UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetIsColumnVisibleCheckedState(FName ColumnId) const
```

AST · строки 169–173

```
171 Возвращает HeaderRowWidget.Pin().IsValid() ? HeaderRowWidget.Pin()->IsColumnVisible(ColumnId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked : ECheckBoxState::Undetermined
```

<a id="sym-101839"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 176 · function

```
ECheckBoxState UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState() const
```

AST · строки 176–200

```
178 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowWidgetShared = HeaderRowWidget.Pin();
179 Если (!HeaderRowWidgetShared.IsValid())
181   Возвращает ECheckBoxState::Undetermined
184 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRowWidgetShared->GetColumns();
185 Объявляет — const bool bAnyColumnsVisible = Algo::AnyOf(Columns, [](const SHeaderRow::FColumn& Column) { return Column.bIsVisible; });
186 Объявляет — const bool bAnyColumnsInvisible = Algo::AnyOf(Columns, [](const SHeaderRow::FColumn& Column) { return !Column.bIsVisible; });
188 Если (bAnyColumnsVisible && bAnyColumnsInvisible)
190   Возвращает ECheckBoxState::Undetermined
192 Иначе
192   Если (bAnyColumnsVisible)
194     Возвращает ECheckBoxState::Checked
196   Иначе
198     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-101840"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState::__anon7df07e7e0302

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 185 · function

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState::__anon7df07e7e0302(const SHeaderRow::FColumn& Column)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает Column.bIsVisible
```

<a id="sym-101841"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState::__anon7df07e7e0402

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 186 · function

```
UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityCheckState::__anon7df07e7e0402(const SHeaderRow::FColumn& Column)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает !Column.bIsVisible
```

<a id="sym-101842"></a>

## UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityText

Plugins/AudioInsights/Source/AudioInsights/Public/Settings/VisibleColumnsSettingsMenu.inl, строка 203 · function

```
FText UE::Audio::Insights::FVisibleColumnsSettingsMenu::GetToggleAllColumnsVisibilityText() const
```

AST · строки 203–215

```
205 Выбор ветви — switch (GetToggleAllColumnsVisibilityCheckState())
207   Ветка ECheckBoxState::Unchecked
208   Ветка ECheckBoxState::Undetermined
209     Возвращает NSLOCTEXT("AudioInsights", "VisibleColumnsSettings_SelectAll", "Select: All")
210   Ветка ECheckBoxState::Checked
211     Возвращает NSLOCTEXT("AudioInsights", "VisibleColumnsSettings_SelectNone", "Select: None")
212   Ветка default
213     Возвращает FText::GetEmpty()
```

<a id="sym-101843"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriter::WriteCacheToFile

Plugins/AudioInsights/Source/AudioInsights/Public/TraceWriter/AudioInsightsCacheTraceWriter.h, строка 21 · prototype

```
UE_API bool UE::Audio::Insights::FAudioInsightsCacheTraceWriter::WriteCacheToFile(const FAudioInsightsCacheManager & InCacheManager,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0101.md#sym-100136)

<a id="sym-101844"></a>

## UE::Audio::Insights::FCacheWriteHandler::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/TraceWriter/CacheWriteHandler.h, строка 23 · function

```
bool UE::Audio::Insights::FCacheWriteHandler::IsValid() const
```

AST · строки 23–23

```
23 Возвращает DeclareEvent && WriteEvent
```

<a id="sym-101845"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::FAssetEditorContextMenuHelper

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 23 · prototype

```
UE_API UE::Audio::Insights::FAssetEditorContextMenuHelper::FAssetEditorContextMenuHelper()
```

[Разбор связанной реализации](symbols-0101.md#sym-100137)

<a id="sym-101846"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ContructContextMenuOptions

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 25 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FAssetEditorContextMenuHelper::ContructContextMenuOptions()
```

[Разбор связанной реализации](symbols-0101.md#sym-100138)

<a id="sym-101847"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ProcessCommandBindings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 26 · prototype

```
UE_API bool UE::Audio::Insights::FAssetEditorContextMenuHelper::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100139)

<a id="sym-101848"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::SetAssetEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 28 · prototype

```
UE_API void UE::Audio::Insights::FAssetEditorContextMenuHelper::SetAssetEntry(const TSharedPtr<IObjectDashboardEntry> & InEntry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100140)

<a id="sym-101849"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ResetAssetEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 29 · prototype

```
UE_API void UE::Audio::Insights::FAssetEditorContextMenuHelper::ResetAssetEntry()
```

[Разбор связанной реализации](symbols-0101.md#sym-100141)

<a id="sym-101850"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 32 · prototype

```
void UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100142)

<a id="sym-101851"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 34 · prototype

```
bool UE::Audio::Insights::FAssetEditorContextMenuHelper::BrowseToAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100147)

<a id="sym-101852"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::OpenAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 35 · prototype

```
bool UE::Audio::Insights::FAssetEditorContextMenuHelper::OpenAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100148)

<a id="sym-101853"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::GetEditableAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AssetEditorContextMenuHelper.h, строка 37 · prototype

```
TObjectPtr<UObject> UE::Audio::Insights::FAssetEditorContextMenuHelper::GetEditableAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100149)

<a id="sym-101854"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FAudioBusDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 17 · prototype

```
UE_API UE::Audio::Insights::FAudioBusDashboardViewFactory::FAudioBusDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100152)

<a id="sym-101855"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::~FAudioBusDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 18 · prototype

```
UE_API UE::Audio::Insights::FAudioBusDashboardViewFactory::~FAudioBusDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100153)

<a id="sym-101856"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 20 · prototype

```
UE_API FName UE::Audio::Insights::FAudioBusDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100154)

<a id="sym-101857"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 21 · prototype

```
UE_API FText UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100155)

<a id="sym-101858"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 22 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FAudioBusDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100156)

<a id="sym-101859"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 23 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100157)

<a id="sym-101860"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100169)

<a id="sym-101861"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100165)

<a id="sym-101862"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 36 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0101.md#sym-100158)

<a id="sym-101863"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 37 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100164)

<a id="sym-101864"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 38 · prototype

```
UE_API const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100171)

<a id="sym-101865"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::RebuildAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 40 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::RebuildAudioMeters() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100183)

<a id="sym-101866"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ShouldUpdateAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 41 · prototype

```
UE_API bool UE::Audio::Insights::FAudioBusDashboardViewFactory::ShouldUpdateAudioMeter(const FAudioBusDashboardEntry & InAudioBusDashboardEntry) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100184)

<a id="sym-101867"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::UpdateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 42 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::UpdateAudioMeters() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100185)

<a id="sym-101868"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 43 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters()
```

[Разбор связанной реализации](symbols-0101.md#sym-100186)

<a id="sym-101869"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SetAudioBusEnvelopeFollowerEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 45 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::SetAudioBusEnvelopeFollowerEnabled(const FAudioBusDashboardEntry & InAudioBusDashboardEntry,const bool bInEnabled)
```

[Разбор связанной реализации](symbols-0101.md#sym-100170)

<a id="sym-101870"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 47 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0101.md#sym-100175)

<a id="sym-101871"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 49 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName()
```

[Разбор связанной реализации](symbols-0101.md#sym-100180)

<a id="sym-101872"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusType

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 50 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusType()
```

[Разбор связанной реализации](symbols-0101.md#sym-100182)

<a id="sym-101873"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusAdded

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 52 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusAdded(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-0101.md#sym-100188)

<a id="sym-101874"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusRemoved

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 53 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusRemoved(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-0101.md#sym-100189)

<a id="sym-101875"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusStarted

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 54 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusStarted(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-0101.md#sym-100190)

<a id="sym-101876"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeMarkerUpdated

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 56 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeMarkerUpdated()
```

[Разбор связанной реализации](symbols-0101.md#sym-100191)

<a id="sym-101877"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 57 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0101.md#sym-100192)

<a id="sym-101878"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::RequestListRefresh

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioBusDashboardViewFactory.h, строка 59 · prototype

```
UE_API void UE::Audio::Insights::FAudioBusDashboardViewFactory::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0101.md#sym-100193)

<a id="sym-101879"></a>

## UE::Audio::Insights::FAudioEventLogFilter::FAudioEventLogFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 22 · function

```
UE::Audio::Insights::FAudioEventLogFilter::FAudioEventLogFilter(const FEventLogFilterID InFilterID,const FString & InName,const FText & InDisplayName,const FName & InIconName,const FText & InToolTipText,FLinearColor InColor,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 22–38

```
32 Инициализирует — : FGenericFilter<FEventLogFilterID>(InCategory, InName, InDisplayName, FGenericFilter<FEventLogFilterID>::FOnItemFiltered()) , FilterID(InFilterID)
35 Записывает в ToolTip значение InToolTipText
36 Записывает в Color значение InColor
37 Записывает в IconName значение InIconName
```

<a id="sym-101880"></a>

## UE::Audio::Insights::FAudioEventLogFilter::IsActive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 40 · function

```
bool UE::Audio::Insights::FAudioEventLogFilter::IsActive() const
```

AST · строки 40–40

```
40 Возвращает bIsActive
```

<a id="sym-101881"></a>

## UE::Audio::Insights::FAudioEventLogFilter::GetFilterID

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 41 · function

```
FEventLogFilterID UE::Audio::Insights::FAudioEventLogFilter::GetFilterID() const
```

AST · строки 41–41

```
41 Возвращает FilterID
```

<a id="sym-101882"></a>

## UE::Audio::Insights::FAudioEventLogFilter::ActiveStateChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 44 · function

```
void UE::Audio::Insights::FAudioEventLogFilter::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bIsActive значение bActive
```

<a id="sym-101883"></a>

## UE::Audio::Insights::FAudioEventLogFilter::PassesFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 45 · function

```
bool UE::Audio::Insights::FAudioEventLogFilter::PassesFilter(FEventLogFilterID InItem) const
```

Результат определяет оператор == для левого операнда FilterID и правого операнда InItem.

AST · строки 45–45

```
45 Возвращает FilterID == InItem
```

<a id="sym-101884"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FAudioEventLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 54 · prototype

```
UE_API UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FAudioEventLogDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100201)

<a id="sym-101885"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::~FAudioEventLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 55 · prototype

```
UE_API UE::Audio::Insights::FAudioEventLogDashboardViewFactory::~FAudioEventLogDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100202)

<a id="sym-101886"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetInitEventTypeFilters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 57 · prototype

```
UE_API const TMap<FString,TSet<FString>> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetInitEventTypeFilters()
```

[Разбор связанной реализации](symbols-0101.md#sym-100200)

<a id="sym-101887"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalEventTypes

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 59 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalEventTypes(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

[Разбор связанной реализации](symbols-0101.md#sym-100264)

<a id="sym-101888"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalDisplayNames

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 60 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

[Разбор связанной реализации](symbols-0101.md#sym-100265)

<a id="sym-101889"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 62 · prototype

```
UE_API FName UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100209)

<a id="sym-101890"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 63 · prototype

```
UE_API FText UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100210)

<a id="sym-101891"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 64 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100211)

<a id="sym-101892"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 65 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100212)

<a id="sym-101893"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 67 · prototype

```
UE_API FReply UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100213)

<a id="sym-101894"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 68 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100214)

<a id="sym-101895"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 69 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

[Разбор связанной реализации](symbols-0101.md#sym-100235)

<a id="sym-101896"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 70 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilteredEntriesListView()
```

[Разбор связанной реализации](symbols-0101.md#sym-100216)

<a id="sym-101897"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 73 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100217)

<a id="sym-101898"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 74 · prototype

```
UE_API const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100219)

<a id="sym-101899"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 76 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0101.md#sym-100236)

<a id="sym-101900"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 77 · prototype

```
UE_API bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100239)

<a id="sym-101901"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 78 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0101.md#sym-100240)

<a id="sym-101902"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 80 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarButtonWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100241)

<a id="sym-101903"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 81 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100242)

<a id="sym-101904"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 83 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100244)

<a id="sym-101905"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 84 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0101.md#sym-100247)

<a id="sym-101906"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuToolTip

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 85 · prototype

```
UE_API FText UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuToolTip()
```

[Разбор связанной реализации](symbols-0101.md#sym-100248)

<a id="sym-101907"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 87 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0101.md#sym-100249)

<a id="sym-101908"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 89 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0101.md#sym-100254)

<a id="sym-101909"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearSelectionOnClick

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 90 · function

```
bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearSelectionOnClick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-101910"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::EnableHorizontalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 91 · function

```
bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::EnableHorizontalScrollBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-101911"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnListViewScrolled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 92 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnListViewScrolled(double InScrollOffset)
```

[Разбор связанной реализации](symbols-0101.md#sym-100255)

<a id="sym-101912"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnFinishedScrolling

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 93 · prototype

```
UE_API void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnFinishedScrolling()
```

[Разбор связанной реализации](symbols-0101.md#sym-100256)

<a id="sym-101913"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetRowStyle

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 94 · prototype

```
UE_API const FTableRowStyle * UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetRowStyle() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100257)

<a id="sym-101914"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeAssetMenuBar

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 97 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeAssetMenuBar() const
```

AST · строки 97–97

```
97 Возвращает SNullWidget::NullWidget
```

<a id="sym-101915"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 101 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnAnalysisStarting(const double Timestamp)
```

[Разбор связанной реализации](symbols-0101.md#sym-100258)

<a id="sym-101916"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::UpdateCustomEventLogFilters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 103 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::UpdateCustomEventLogFilters(const IDashboardDataViewEntry & Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100259)

<a id="sym-101917"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateNewEventFilterType

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 104 · prototype

```
TSharedRef<FAudioEventLogFilter> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateNewEventFilterType(const TSharedPtr<FFilterCategory> & FilterCategory,const FString & EventType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100260)

<a id="sym-101918"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FindOrAddFilterCategory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 105 · prototype

```
const TSharedPtr<FFilterCategory> & UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FindOrAddFilterCategory(const FString & CategoryName)
```

[Разбор связанной реализации](symbols-0101.md#sym-100261)

<a id="sym-101919"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::PassesEventTypeFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 106 · prototype

```
bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::PassesEventTypeFilter(const FEventLogFilterID EventLogID) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100262)

<a id="sym-101920"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 108 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BuildVisibleColumnsMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100263)

<a id="sym-101921"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 110 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate(TFunctionRef<bool (const class FAudioEventLogDashboardEntry &,const class FAudioEventLogDashboardEntry &)> Predicate)
```

[Разбор связанной реализации](symbols-0101.md#sym-100266)

<a id="sym-101922"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 113 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnReadEditorSettings(const FAudioEventLogSettings & InSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100270)

<a id="sym-101923"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 114 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnWriteEditorSettings(FAudioEventLogSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100271)

<a id="sym-101924"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RemoveDeletedCustomEvents

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 116 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RemoveDeletedCustomEvents(const TMap<FString,FAudioEventLogCustomEvents> & CustomEventsFromSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100272)

<a id="sym-101925"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::AddNewCustomEvents

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 117 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::AddNewCustomEvents(const TMap<FString,FAudioEventLogCustomEvents> & CustomEventsFromSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100273)

<a id="sym-101926"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilterBarFromSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 119 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilterBarFromSettings(const TSet<FString> & EventFilters)
```

[Разбор связанной реализации](symbols-0101.md#sym-100274)

<a id="sym-101927"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 122 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0101.md#sym-100275)

<a id="sym-101928"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 123 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0101.md#sym-100276)

<a id="sym-101929"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 125 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100203)

<a id="sym-101930"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearInspectState

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 126 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearInspectState()
```

[Разбор связанной реализации](symbols-0101.md#sym-100207)

<a id="sym-101931"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ResetInspectTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 127 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ResetInspectTimestamp()
```

[Разбор связанной реализации](symbols-0101.md#sym-100208)

<a id="sym-101932"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearActiveAudioDeviceEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 129 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearActiveAudioDeviceEntries()
```

[Разбор связанной реализации](symbols-0101.md#sym-100251)

<a id="sym-101933"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnUpdateAutoScroll

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 131 · prototype

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnUpdateAutoScroll()
```

[Разбор связанной реализации](symbols-0101.md#sym-100252)

<a id="sym-101934"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetTimestampRelativeToAnalysisStart

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioEventLogDashboardViewFactory.h, строка 133 · prototype

```
double UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetTimestampRelativeToAnalysisStart(const double Timestamp) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100253)

<a id="sym-101935"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::FAudioMetersPanelDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 20 · prototype

```
UE_API UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::FAudioMetersPanelDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100277)

<a id="sym-101936"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::~FAudioMetersPanelDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 21 · prototype

```
UE_API UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::~FAudioMetersPanelDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100278)

<a id="sym-101937"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 23 · prototype

```
UE_API FName UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100279)

<a id="sym-101938"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 24 · prototype

```
UE_API FText UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100280)

<a id="sym-101939"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 25 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100281)

<a id="sym-101940"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 26 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100282)

<a id="sym-101941"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 27 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100284)

<a id="sym-101942"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnAddAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 30 · prototype

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnAddAudioMeter(const uint32 InEntryId,const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo,const FText & InName,const FSlateColor & InNameColor)
```

[Разбор связанной реализации](symbols-0101.md#sym-100285)

<a id="sym-101943"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnRemoveAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 31 · prototype

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnRemoveAudioMeter(const uint32 InEntryId)
```

[Разбор связанной реализации](symbols-0101.md#sym-100286)

<a id="sym-101944"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnUpdateAudioMeterInfo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 32 · prototype

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnUpdateAudioMeterInfo(const uint32 InEntryId,const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo,const FText & InName)
```

[Разбор связанной реализации](symbols-0101.md#sym-100287)

<a id="sym-101945"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::AddAudioMeterView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/AudioMetersPanelDashboardViewFactory.h, строка 34 · prototype

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::AddAudioMeterView(const TSharedRef<SAudioMeterView> & InAudioMeterView)
```

[Разбор связанной реализации](symbols-0101.md#sym-100283)

<a id="sym-101946"></a>

## UE::Audio::Insights::IDashboardViewFactory::~IDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 33 · prototype

```
UE::Audio::Insights::IDashboardViewFactory::~IDashboardViewFactory()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-101947"></a>

## UE::Audio::Insights::IDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 35 · prototype

```
EDefaultDashboardTabStack UE::Audio::Insights::IDashboardViewFactory::GetDefaultTabStack() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101948"></a>

## UE::Audio::Insights::IDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 36 · prototype

```
FText UE::Audio::Insights::IDashboardViewFactory::GetDisplayName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101949"></a>

## UE::Audio::Insights::IDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 37 · prototype

```
FName UE::Audio::Insights::IDashboardViewFactory::GetName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101950"></a>

## UE::Audio::Insights::IDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 38 · prototype

```
FSlateIcon UE::Audio::Insights::IDashboardViewFactory::GetIcon() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101951"></a>

## UE::Audio::Insights::IDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::IDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-101952"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 45 · prototype

```
UE_API UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase()
```

[Разбор связанной реализации](symbols-0101.md#sym-100288)

<a id="sym-101953"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::~FTraceDashboardViewFactoryBase

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 46 · prototype

```
UE_API UE::Audio::Insights::FTraceDashboardViewFactoryBase::~FTraceDashboardViewFactoryBase()
```

[Разбор связанной реализации](symbols-0101.md#sym-100290)

<a id="sym-101954"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::GetProviders

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 48 · function

```
const TArray<TSharedPtr<FTraceProviderBase>> & UE::Audio::Insights::FTraceDashboardViewFactoryBase::GetProviders() const
```

Границы Ctags · строки 48–51

```
50 Возвращает Providers
```

<a id="sym-101955"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::FindProvider

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 54 · function

```
TSharedPtr<ProviderType> UE::Audio::Insights::FTraceDashboardViewFactoryBase::FindProvider(bool bEnsureIfMissing=true) const
```

AST · строки 54–70

```
56 Перебор — for (const TSharedPtr<FTraceProviderBase>& Provider : Providers)
58   Если (Provider->GetName() == ProviderType::GetName_Static())
60     Возвращает StaticCastSharedPtr<ProviderType>(Provider)
64 Если (bEnsureIfMissing)
66   Вызывает ensureMsgf(false, TEXT("Failed to find associated provider '%s'"), *ProviderType::GetName_Static().ToString())
69 Возвращает TSharedPtr<ProviderType>()
```

<a id="sym-101956"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::Tick

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 80 · prototype

```
UE_API void UE::Audio::Insights::FTraceDashboardViewFactoryBase::Tick(float InElapsed)
```

[Разбор связанной реализации](symbols-0101.md#sym-100291)

<a id="sym-101957"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 82 · function

```
void UE::Audio::Insights::FTraceDashboardViewFactoryBase::ProcessEntries(EProcessReason Reason)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-101958"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 83 · function

```
void UE::Audio::Insights::FTraceDashboardViewFactoryBase::RefreshFilteredEntriesListView()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-101959"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::UpdateDebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/DashboardViewFactory.h, строка 86 · function

```
void UE::Audio::Insights::FTraceDashboardViewFactoryBase::UpdateDebugDraw(const float DeltaTime)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-101960"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 23 · prototype

```
UE_API UE::Audio::Insights::FLogDashboardViewFactory::FLogDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100293)

<a id="sym-101961"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::~FLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 24 · prototype

```
UE_API UE::Audio::Insights::FLogDashboardViewFactory::~FLogDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100294)

<a id="sym-101962"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 26 · prototype

```
UE_API FName UE::Audio::Insights::FLogDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100295)

<a id="sym-101963"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 27 · prototype

```
UE_API FText UE::Audio::Insights::FLogDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100296)

<a id="sym-101964"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 28 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FLogDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100297)

<a id="sym-101965"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 29 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FLogDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100298)

<a id="sym-101966"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 30 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FLogDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100299)

<a id="sym-101967"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::FLogCategoryCollector

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 35 · prototype

```
UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::FLogCategoryCollector()
```

[Разбор связанной реализации](symbols-0101.md#sym-100300)

<a id="sym-101968"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::~FLogCategoryCollector

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 36 · prototype

```
UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::~FLogCategoryCollector()
```

[Разбор связанной реализации](symbols-0101.md#sym-100301)

<a id="sym-101969"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::GetCollectedCategories

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 38 · prototype

```
FDefaultCategorySelectionMap UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::GetCollectedCategories() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100302)

<a id="sym-101970"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::IsMemoryOnly

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 40 · prototype

```
bool UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::IsMemoryOnly() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100304)

<a id="sym-101971"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::Serialize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/LogDashboardViewFactory.h, строка 41 · prototype

```
void UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::Serialize(const TCHAR * InMsg,ELogVerbosity::Type Verbosity,const FName & InCategory)
```

[Разбор связанной реализации](symbols-0101.md#sym-100303)

<a id="sym-101972"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::FOutputMeterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 26 · prototype

```
UE_API UE::Audio::Insights::FOutputMeterDashboardViewFactory::FOutputMeterDashboardViewFactory(TSharedRef<FSubmixDashboardViewFactory> SubmixDashboard)
```

[Разбор связанной реализации](symbols-0101.md#sym-100306)

<a id="sym-101973"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::~FOutputMeterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 27 · prototype

```
UE_API UE::Audio::Insights::FOutputMeterDashboardViewFactory::~FOutputMeterDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100307)

<a id="sym-101974"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 29 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100308)

<a id="sym-101975"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 30 · prototype

```
UE_API FText UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100309)

<a id="sym-101976"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 31 · prototype

```
UE_API FName UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100310)

<a id="sym-101977"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 32 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100311)

<a id="sym-101978"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FOutputMeterDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100367)

<a id="sym-101979"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetLoudnessMeterSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 55 · prototype

```
FLoudnessMeterSettings & UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetLoudnessMeterSettings() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100312)

<a id="sym-101980"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetOutputMeterDashboardSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 57 · prototype

```
FOutputMeterDashboardSettings & UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetOutputMeterDashboardSettings()
```

[Разбор связанной реализации](symbols-0101.md#sym-100313)

<a id="sym-101981"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::SaveOutputMeterDashboardSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 58 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::SaveOutputMeterDashboardSettings()
```

[Разбор связанной реализации](symbols-0101.md#sym-100314)

<a id="sym-101982"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 60 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView()
```

[Разбор связанной реализации](symbols-0101.md#sym-100315)

<a id="sym-101983"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 62 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries()
```

[Разбор связанной реализации](symbols-0101.md#sym-100368)

<a id="sym-101984"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 63 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo()
```

[Разбор связанной реализации](symbols-0101.md#sym-100370)

<a id="sym-101985"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateLoudnessValues

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 64 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateLoudnessValues()
```

[Разбор связанной реализации](symbols-0101.md#sym-100372)

<a id="sym-101986"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 66 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::ProcessEntries(FTraceDashboardViewFactoryBase::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100373)

<a id="sym-101987"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAudioMeterChannelInfo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 68 · prototype

```
TArray<FAudioMeterChannelInfo> UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAudioMeterChannelInfo() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100374)

<a id="sym-101988"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAnalysisTime

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 70 · prototype

```
FTimespan UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAnalysisTime() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100375)

<a id="sym-101989"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::HandleResetButtonClicked

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 71 · prototype

```
FReply UE::Audio::Insights::FOutputMeterDashboardViewFactory::HandleResetButtonClicked()
```

[Разбор связанной реализации](symbols-0101.md#sym-100376)

<a id="sym-101990"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnLoudnessMeterExpansionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 73 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnLoudnessMeterExpansionChanged(const bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0101.md#sym-100377)

<a id="sym-101991"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnChannelMeterExpansionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 74 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnChannelMeterExpansionChanged(const bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0101.md#sym-100378)

<a id="sym-101992"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnSplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Public/Views/OutputMeterDashboardViewFactory.h, строка 75 · prototype

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnSplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-0101.md#sym-100379)

<a id="sym-101993"></a>

## SAudioCurveView::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 31 · function

```
SAudioCurveView::SLATE_BEGIN_ARGS(SAudioCurveView)
```

AST · строки 31–40

```
32 Инициализирует — : _ViewRange(TRange<double>(0,5)) , _AutoRangeYAxis(false) , _YMargin(0.05f) , _HorizontalAxisIncrement(0.5) , _GridLineColor(FLinearColor(0.5f, 0.5f, 0.5f, 0.25f)) , _AxesLabelColor(FLinearColor::White) , _DesiredSize(FVector2D(100.f,100.f)) , _AdditionalToolTipText(FText::GetEmpty())
40 Пустое тело функции.
```

<a id="sym-101994"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 42 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View X axis range (in value space)
```

<a id="sym-101995"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 44 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(bool,AutoRangeYAxis)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-101996"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 47 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(float,YMargin)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Margin for Y axis, as a 0 - 0.5f proportion, for the space each of above and below the data range. (ex. 0.05 means a 5% margin on the top and bottom, with 90% of the widget's vertical size corresponding to the data range).
```

<a id="sym-101997"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 50 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(double,HorizontalAxisIncrement)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
X axis increment for grid lines.
```

<a id="sym-101998"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 52 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(FLinearColor,GridLineColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-101999"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 54 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(FLinearColor,AxesLabelColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-102000"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 57 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

