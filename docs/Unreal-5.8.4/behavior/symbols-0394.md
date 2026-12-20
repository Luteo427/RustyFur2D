# Записи 393001–394000

[По модулям](README.md) · [Предыдущий том](symbols-0393.md) · [Следующий том](symbols-0395.md)

<a id="sym-393001"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 242 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0902(int InNewValue)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [&]
242 Записывает в PerfTestNumFrames значение InNewValue
```

<a id="sym-393002"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 251 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0a02()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [&]
251 Вызывает ExecConsoleCommand.ExecuteIfBound(TEXT("stat NiagaraBaselines"), true)
251 Возвращает FReply::Handled()
```

<a id="sym-393003"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 262 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0b02()
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — [&]
263 Вызывает ExecConsoleCommand.ExecuteIfBound(TEXT("fx.Niagara.SystemSimulation.AllowASync 1"), true)
264 Возвращает FReply::Handled()
```

<a id="sym-393004"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 277 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0c02()
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [&]
278 Вызывает ExecConsoleCommand.ExecuteIfBound(TEXT("fx.Niagara.SystemSimulation.AllowASync 0"), true)
279 Возвращает FReply::Handled()
```

<a id="sym-393005"></a>

## NiagaraPerformanceTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 294 · function

```
void NiagaraPerformanceTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager,NiagaraDebuggerLocal::FOnExecConsoleCommand ExecConsoleCommand)
```

AST · строки 294–313

```
296 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("PerformanceTitle", "Performance")) [ SNew(SPerformanceWidget) .ExecConsoleCommand(ExecConsoleCommand) ]; } ) ) .SetDisplayName(LOCTEXT("PerformanceTabTitle", "Performance")) .SetTooltipText(LOCTEXT("PerformanceTooltipText", "Open the Performance tab."))
```

<a id="sym-393006"></a>

## NiagaraPerformanceTab::RegisterTabSpawner::__anon8b6f083a0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 300 · function

```
NiagaraPerformanceTab::RegisterTabSpawner::__anon8b6f083a0d02(const FSpawnTabArgs&)
```

Лямбда AST · строки 300–308

```
299 Захват лямбды — [=]
301 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("PerformanceTitle", "Performance")) [ SNew(SPerformanceWidget) .ExecConsoleCommand(ExecConsoleCommand) ]
```

<a id="sym-393007"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 320 · function

```
TSharedRef<SWidget> NiagaraOutlinerTab::MakeOutlinerToolbar(TSharedPtr<FNiagaraDebugger> & Debugger)
```

AST · строки 320–710

```
322 Если (!Debugger.IsValid())
324   Возвращает SNullWidget::NullWidget
326 Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
327 Если (!ensure(Outliner))
329   Возвращает SNullWidget::NullWidget
332 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
333 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
335 Вызывает ToolbarBuilder.BeginStyleOverride("CalloutToolbar")
336 Вызывает ToolbarBuilder.BeginSection("Capture Settings")
342 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([Debugger]() { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { Outliner->CaptureSettings.bTriggerCapture = true; Outliner->OnChanged(); } })), NAME_None, LOCTEXT("Capture", "Capture"), LOCTEXT("CaptureTooltip", "Triggers a capture of outliner info from the connected session."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.Outliner.Capture"), EUserInterfaceActionType::Button )
361 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([Debugger]() { Debugger->ToggleOutlinerCaptureOnKeyPress(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Debugger]() { return Debugger->IsCapturingOutlinerOnKeyPress(); })), NAME_None, LOCTEXT("CaptureOnKeyPress", "Capture (Press 'C')"), LOCTEXT("CaptureOnKeyPressTooltip", "Triggers a capture of outliner info from the connected session on a key press."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.Outliner.Capture"), EUserInterfaceActionType::ToggleButton )
378 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([Debugger]() { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { Outliner->CaptureSettings.bGatherPerfData ^= 1; Outliner->OnChanged(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Debugger]() { return Debugger->GetOutliner()->CaptureSettings.bGatherPerfData; }) ), NAME_None, LOCTEXT("GatherOutlinerPerfData", "Perf"), LOCTEXT("GatherOutlinerPerfDataTooltip", "Gather Performance data during outliner capture."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleStats"), EUserInterfaceActionType::ToggleButton )
401 Объявляет — TSharedRef<SWidget> DelayWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(6.0, 0.0f, 6.0f, 0.0f)) .ToolTipText(LOCTEXT("OutlinerDelayTooltip", "Number of frames to delay between a capture being triggered and it being taken.\nThis provides time to affect the scene and also defines the length of time performance data is gathered.")) [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateLambda([Debugger](const FText& InText, ETextCommit::Type CommitInfo) { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { LexFromString(Outliner->CaptureSettings.CaptureDelayFrames, *InText.ToString()); Outliner->OnChanged(); } })) .Text(MakeAttributeLambda([Debugger]() { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { return FText::AsNumber(Outliner->CaptureSettings.CaptureDelayFrames); } return FText::GetEmpty(); })) ];
424 Вызывает ToolbarBuilder.AddToolBarWidget(DelayWidget, LOCTEXT("OutlinerDelay", "Delay"))
429 Объявляет — TSharedRef<SWidget> FramesWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(6.0, 0.0f, 6.0f, 0.0f)) .ToolTipText(LOCTEXT("OutlinerSimCacheCaptureFramesTooltip", "Number of frames to capture when capturing Sim Cache Data.")) [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateLambda([Debugger](const FText& InText, ETextCommit::Type CommitInfo) { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { LexFromString(Outliner->CaptureSettings.SimCacheCaptureFrames, *InText.ToString()); Outliner->OnChanged(); } })) .Text(MakeAttributeLambda([Debugger]() { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { return FText::AsNumber(Outliner->CaptureSettings.SimCacheCaptureFrames); } return FText::GetEmpty(); })) ];
452 Вызывает ToolbarBuilder.AddToolBarWidget(FramesWidget, LOCTEXT("OutlinerSimCacheFrames", "Sim Cache Frames"))
456 Вызывает ToolbarBuilder.AddSeparator()
462 Объявляет — auto GetViewModeText = [Debugger]() { UEnum* Enum = StaticEnum<ENiagaraOutlinerViewModes>(); check(Enum); if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { ENiagaraOutlinerViewModes ViewMode = Outliner->ViewSettings.ViewMode; return Enum->GetDisplayNameTextByValue((int32)ViewMode); } return FText::GetEmpty(); };
473 Объявляет — auto GetViewModeMenu = [Debugger]() { FMenuBuilder MenuBuilder(true, NULL); UEnum* Enum = StaticEnum<ENiagaraOutlinerViewModes>(); check(Enum); if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { for (int32 i = 0; i < Enum->NumEnums() - 1; ++i) { FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode=(ENiagaraOutlinerViewModes)Enum->GetValueByIndex(i)] { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { Outliner->ViewSettings.ViewMode = NewMode; Outliner->OnChanged(); } })); MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction); } } return MenuBuilder.MakeWidget(); };
497 Объявляет — TSharedRef<SWidget> ViewModeWidget = SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda(GetViewModeMenu)) .ButtonStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Debugger.Outliner.Toolbar") .ButtonContent() [ SNew(STextBlock) .ToolTipText(LOCTEXT("ViewMode", "View Mode")) .Text(MakeAttributeLambda(GetViewModeText)) ];
507 Вызывает ToolbarBuilder.AddToolBarWidget(ViewModeWidget, LOCTEXT("OutlinerViewMode", "View Mode"))
510 Вызывает ToolbarBuilder.AddSeparator()
514 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
516 Объявляет — TSharedPtr<FStructOnScope> FiltersData = MakeShared<FStructOnScope>(FNiagaraOutlinerFilterSettings::StaticStruct(), (uint8*)&Outliner->ViewSettings.FilterSettings);
518 Объявляет — FDetailsViewArgs DetailsViewArgs;
519 Записывает в DetailsViewArgs.bAllowSearch значение false
520 Записывает в DetailsViewArgs.bShowScrollBar значение false
521 Записывает в DetailsViewArgs.bHideSelectionTip значение true
522 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
523 Записывает в DetailsViewArgs.NotifyHook значение Outliner
524 Записывает в DetailsViewArgs.ColumnWidth значение 0.4f
525 Объявляет — TSharedRef<IStructureDetailsView> FilterDetails = PropertyEditorModule.CreateStructureDetailView( DetailsViewArgs, FStructureDetailsViewArgs(), nullptr);
530 Вызывает FilterDetails->SetStructureData(FiltersData)
532 Объявляет — auto OnFiltersChanged = [Debugger, FiltersData](const FPropertyChangedEvent& PropertyChangedEvent) { if (Debugger.IsValid() && FiltersData.IsValid()) { Debugger->GetOutliner()->OnChanged(); } };
539 Вызывает FilterDetails->GetOnFinishedChangingPropertiesDelegate().AddLambda(OnFiltersChanged)
541 Объявляет — TSharedRef<SMenuAnchor> FiltersMenu = SNew(SMenuAnchor) .Method(EPopupMethod::UseCurrentWindow) .Placement(MenuPlacement_ComboBox) .OnGetMenuContent(FOnGetContent::CreateLambda([Debugger, FiltersData, FilterDetails]() { return SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(2)) [ FilterDetails->GetWidget().ToSharedRef() ]; }));
554 Вызывает FiltersMenu->SetContent( SNew(SButton) .ButtonStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Debugger.Outliner.Toolbar") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked_Lambda([FiltersMenu]() -> FReply { FiltersMenu->SetIsOpen(true); return FReply::Handled(); }) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Debugger.Outliner.Filter")) ] )
569 Вызывает ToolbarBuilder.AddToolBarWidget(FiltersMenu, LOCTEXT("OutlinerFiltersLabel", "Filters"))
572 Вызывает ToolbarBuilder.AddSeparator()
578 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([Debugger]() { if (Debugger.IsValid()) { Debugger->GetOutliner()->ViewSettings.bSortDescending ^= 1; Debugger->GetOutliner()->OnChanged(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Debugger]() { if(Debugger.IsValid()) { return Debugger->GetOutliner()->ViewSettings.bSortDescending; } return false; }) ), NAME_None, LOCTEXT("SortDecsending", "Descending"), LOCTEXT("SortDecsendingTooltip", "Sort Descending or Ascending"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Profiler.Misc.SortDescending"), EUserInterfaceActionType::ToggleButton )
608 Объявляет — auto GetSortModeText = [Debugger]() { UEnum* Enum = StaticEnum<ENiagaraOutlinerSortMode>(); if (Debugger.IsValid() && Enum) { ENiagaraOutlinerSortMode SortMode = Debugger->GetOutliner()->ViewSettings.SortMode; return Enum->GetDisplayNameTextByValue((int32)SortMode); } return FText::GetEmpty(); };
618 Объявляет — auto GetSortModeMenu = [Debugger]() { FMenuBuilder MenuBuilder(true, NULL); UEnum* Enum = StaticEnum<ENiagaraOutlinerSortMode>(); if (Debugger.IsValid() && Enum) { for (int32 i = 0; i < Enum->NumEnums() - 1; ++i) { FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode = (ENiagaraOutlinerSortMode)Enum->GetValueByIndex(i)] { if (Debugger.IsValid()) { Debugger->GetOutliner()->ViewSettings.SortMode = NewMode; Debugger->GetOutliner()->OnChanged(); } })); MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction); } } return MenuBuilder.MakeWidget(); };
641 Объявляет — TSharedRef<SWidget> SortModeWidget = SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda(GetSortModeMenu)) .ButtonStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Debugger.Outliner.Toolbar") .ButtonContent() [ SNew(STextBlock) .ToolTipText(LOCTEXT("SortMode", "Sort Mode")) .Text(MakeAttributeLambda(GetSortModeText)) ];
651 Вызывает ToolbarBuilder.AddToolBarWidget(SortModeWidget, LOCTEXT("OutlinerSortMode", "Sort Mode"))
655 Вызывает ToolbarBuilder.AddSeparator()
659 Объявляет — auto GetUnitsText = [Debugger]() { UEnum* Enum = StaticEnum<ENiagaraOutlinerTimeUnits>(); if (Debugger.IsValid() && Enum) { ENiagaraOutlinerTimeUnits TimeUnits = Debugger->GetOutliner()->ViewSettings.TimeUnits; return Enum->GetDisplayNameTextByValue((int32)TimeUnits); } return FText::GetEmpty(); };
669 Объявляет — auto GetUnitsMenu = [Debugger]() { FMenuBuilder MenuBuilder(true, NULL); UEnum* Enum = StaticEnum<ENiagaraOutlinerTimeUnits>(); if (Debugger.IsValid() && Enum) { for (int32 i = 0; i < Enum->NumEnums() - 1; ++i) { FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode=(ENiagaraOutlinerTimeUnits)Enum->GetValueByIndex(i)] { if (Debugger.IsValid()) { Debugger->GetOutliner()->ViewSettings.TimeUnits = NewMode; Debugger->GetOutliner()->OnChanged(); } })); MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction); } } return MenuBuilder.MakeWidget(); };
692 Объявляет — TSharedRef<SWidget> UnitsWidget = SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda(GetUnitsMenu)) .ButtonStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Debugger.Outliner.Toolbar") .ButtonContent() [ SNew(STextBlock) .ToolTipText(LOCTEXT("TimeUnits", "Units")) .Text(MakeAttributeLambda(GetUnitsText)) ];
702 Вызывает ToolbarBuilder.AddToolBarWidget(UnitsWidget, LOCTEXT("OutlinerTimeUnits", "Units"))
706 Вызывает ToolbarBuilder.EndSection()
707 Вызывает ToolbarBuilder.EndStyleOverride()
709 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-393008"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a0e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 344 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a0e02()
```

Лямбда AST · строки 344–350

```
343 Захват лямбды — [Debugger]
345 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
347   Записывает в Outliner->CaptureSettings.bTriggerCapture значение true
348   Вызывает Outliner->OnChanged()
```

<a id="sym-393009"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a0f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 363 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a0f02()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [Debugger]
364 Вызывает Debugger->ToggleOutlinerCaptureOnKeyPress()
```

<a id="sym-393010"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 367 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1002()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [Debugger]
367 Возвращает Debugger->IsCapturingOutlinerOnKeyPress()
```

<a id="sym-393011"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 381 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1102()
```

Лямбда AST · строки 381–387

```
380 Захват лямбды — [Debugger]
382 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
384   Обновляет Outliner->CaptureSettings.bGatherPerfData операцией ^= с 1
385   Вызывает Outliner->OnChanged()
```

<a id="sym-393012"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 389 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1202()
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [Debugger]
389 Возвращает Debugger->GetOutliner()->CaptureSettings.bGatherPerfData
```

<a id="sym-393013"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 408 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1302(const FText& InText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 408–414

```
407 Захват лямбды — [Debugger]
409 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
411   Вызывает LexFromString(Outliner->CaptureSettings.CaptureDelayFrames, *InText.ToString())
412   Вызывает Outliner->OnChanged()
```

<a id="sym-393014"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 416 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1402()
```

Лямбда AST · строки 416–422

```
415 Захват лямбды — [Debugger]
417 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
419   Возвращает FText::AsNumber(Outliner->CaptureSettings.CaptureDelayFrames)
421 Возвращает FText::GetEmpty()
```

<a id="sym-393015"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 436 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1502(const FText& InText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 436–442

```
435 Захват лямбды — [Debugger]
437 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
439   Вызывает LexFromString(Outliner->CaptureSettings.SimCacheCaptureFrames, *InText.ToString())
440   Вызывает Outliner->OnChanged()
```

<a id="sym-393016"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 444 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1602()
```

Лямбда AST · строки 444–450

```
443 Захват лямбды — [Debugger]
445 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
447   Возвращает FText::AsNumber(Outliner->CaptureSettings.SimCacheCaptureFrames)
449 Возвращает FText::GetEmpty()
```

<a id="sym-393017"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 463 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1702()
```

Лямбда AST · строки 463–472

```
462 Захват лямбды — [Debugger]
464 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerViewModes>();
465 Вызывает check(Enum)
466 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
468   Объявляет — ENiagaraOutlinerViewModes ViewMode = Outliner->ViewSettings.ViewMode;
469   Возвращает Enum->GetDisplayNameTextByValue((int32)ViewMode)
471 Возвращает FText::GetEmpty()
```

<a id="sym-393018"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 474 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1802()
```

Лямбда AST · строки 474–495

```
473 Захват лямбды — [Debugger]
475 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
476 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerViewModes>();
477 Вызывает check(Enum)
478 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
480   Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; ++i)
482     Объявляет — FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode=(ENiagaraOutlinerViewModes)Enum->GetValueByIndex(i)] { if (UNiagaraOutliner* Outliner = Debugger->GetOutliner()) { Outliner->ViewSettings.ViewMode = NewMode; Outliner->OnChanged(); } }));
490     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction)
494 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393019"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1802::__anon8b6f083a1902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 483 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1802::__anon8b6f083a1902
```

Лямбда AST · строки 483–489

```
482 Захват лямбды — [Debugger, NewMode=(ENiagaraOutlinerViewModes)Enum->GetValueByIndex(i)]
484 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
486   Записывает в Outliner->ViewSettings.ViewMode значение NewMode
487   Вызывает Outliner->OnChanged()
```

<a id="sym-393020"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 533 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1a02(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 533–538

```
532 Захват лямбды — [Debugger, FiltersData]
534 Если (Debugger.IsValid() && FiltersData.IsValid())
536   Вызывает Debugger->GetOutliner()->OnChanged()
```

<a id="sym-393021"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 545 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1b02()
```

Лямбда AST · строки 545–552

```
544 Захват лямбды — [Debugger, FiltersData, FilterDetails]
546 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(2)) [ FilterDetails->GetWidget().ToSharedRef() ]
```

<a id="sym-393022"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 559 · function

```
FReply NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1c02()
```

Лямбда AST · строки 559–562

```
558 Захват лямбды — [FiltersMenu]
560 Вызывает FiltersMenu->SetIsOpen(true)
561 Возвращает FReply::Handled()
```

<a id="sym-393023"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 581 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1d02()
```

Лямбда AST · строки 581–587

```
580 Захват лямбды — [Debugger]
582 Если (Debugger.IsValid())
584   Обновляет Debugger->GetOutliner()->ViewSettings.bSortDescending операцией ^= с 1
585   Вызывает Debugger->GetOutliner()->OnChanged()
```

<a id="sym-393024"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 590 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1e02()
```

Лямбда AST · строки 590–596

```
589 Захват лямбды — [Debugger]
591 Если (Debugger.IsValid())
593   Возвращает Debugger->GetOutliner()->ViewSettings.bSortDescending
595 Возвращает false
```

<a id="sym-393025"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 609 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a1f02()
```

Лямбда AST · строки 609–617

```
608 Захват лямбды — [Debugger]
610 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerSortMode>();
611 Если (Debugger.IsValid() && Enum)
613   Объявляет — ENiagaraOutlinerSortMode SortMode = Debugger->GetOutliner()->ViewSettings.SortMode;
614   Возвращает Enum->GetDisplayNameTextByValue((int32)SortMode)
616 Возвращает FText::GetEmpty()
```

<a id="sym-393026"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 619 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2002()
```

Лямбда AST · строки 619–639

```
618 Захват лямбды — [Debugger]
620 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
621 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerSortMode>();
622 Если (Debugger.IsValid() && Enum)
624   Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; ++i)
626     Объявляет — FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode = (ENiagaraOutlinerSortMode)Enum->GetValueByIndex(i)] { if (Debugger.IsValid()) { Debugger->GetOutliner()->ViewSettings.SortMode = NewMode; Debugger->GetOutliner()->OnChanged(); } }));
634     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction)
638 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393027"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2002::__anon8b6f083a2102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 627 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2002::__anon8b6f083a2102
```

Лямбда AST · строки 627–633

```
626 Захват лямбды — [Debugger, NewMode = (ENiagaraOutlinerSortMode)Enum->GetValueByIndex(i)]
628 Если (Debugger.IsValid())
630   Записывает в Debugger->GetOutliner()->ViewSettings.SortMode значение NewMode
631   Вызывает Debugger->GetOutliner()->OnChanged()
```

<a id="sym-393028"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 660 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2202()
```

Лямбда AST · строки 660–668

```
659 Захват лямбды — [Debugger]
661 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerTimeUnits>();
662 Если (Debugger.IsValid() && Enum)
664   Объявляет — ENiagaraOutlinerTimeUnits TimeUnits = Debugger->GetOutliner()->ViewSettings.TimeUnits;
665   Возвращает Enum->GetDisplayNameTextByValue((int32)TimeUnits)
667 Возвращает FText::GetEmpty()
```

<a id="sym-393029"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 670 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2302()
```

Лямбда AST · строки 670–690

```
669 Захват лямбды — [Debugger]
671 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
672 Объявляет — UEnum* Enum = StaticEnum<ENiagaraOutlinerTimeUnits>();
673 Если (Debugger.IsValid() && Enum)
675   Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; ++i)
677     Объявляет — FUIAction ItemAction(FExecuteAction::CreateLambda([Debugger, NewMode=(ENiagaraOutlinerTimeUnits)Enum->GetValueByIndex(i)] { if (Debugger.IsValid()) { Debugger->GetOutliner()->ViewSettings.TimeUnits = NewMode; Debugger->GetOutliner()->OnChanged(); } }));
685     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(i), Enum->GetToolTipTextByIndex(i), FSlateIcon(), ItemAction)
689 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393030"></a>

## NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2302::__anon8b6f083a2402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 678 · function

```
NiagaraOutlinerTab::MakeOutlinerToolbar::__anon8b6f083a2302::__anon8b6f083a2402
```

Лямбда AST · строки 678–684

```
677 Захват лямбды — [Debugger, NewMode=(ENiagaraOutlinerTimeUnits)Enum->GetValueByIndex(i)]
679 Если (Debugger.IsValid())
681   Записывает в Debugger->GetOutliner()->ViewSettings.TimeUnits значение NewMode
682   Вызывает Debugger->GetOutliner()->OnChanged()
```

<a id="sym-393031"></a>

## NiagaraOutlinerTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 712 · function

```
void NiagaraOutlinerTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager,TSharedPtr<FNiagaraDebugger> & Debugger)
```

AST · строки 712–742

```
714 Объявляет — TSharedRef<SWidget> OutlinerToolbar = MakeOutlinerToolbar(Debugger);
716 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("OutlinerTitle", "FX Outliner")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ OutlinerToolbar ] + SVerticalBox::Slot() .Padding(2.0) [ SNew(SNiagaraOutlinerTree, Debugger) ] ]; } ) ) .SetDisplayName(LOCTEXT("OutlinerTabTitle", "FX Outliner")) .SetTooltipText(LOCTEXT("OutlinerTooltipText", "Open the FX Outliner tab."))
```

<a id="sym-393032"></a>

## NiagaraOutlinerTab::RegisterTabSpawner::__anon8b6f083a2502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 720 · function

```
NiagaraOutlinerTab::RegisterTabSpawner::__anon8b6f083a2502(const FSpawnTabArgs&)
```

Лямбда AST · строки 720–737

```
719 Захват лямбды — [=]
721 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("OutlinerTitle", "FX Outliner")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ OutlinerToolbar ] + SVerticalBox::Slot() .Padding(2.0) [ SNew(SNiagaraOutlinerTree, Debugger) ] ]
```

<a id="sym-393033"></a>

## NiagaraSessionBrowserTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 749 · function

```
void NiagaraSessionBrowserTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager,TSharedPtr<ISessionManager> & SessionManager)
```

AST · строки 749–767

```
751 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("SessionBrowser", "Session Browser")) [ SNew(SSessionBrowser, SessionManager.ToSharedRef()) ]; } ) ) .SetDisplayName(LOCTEXT("SessionBrowserTabTitle", "Session Browser")) .SetTooltipText(LOCTEXT("SessionBrowserTooltipText", "Open the Session Browser tab."))
```

<a id="sym-393034"></a>

## NiagaraSessionBrowserTab::RegisterTabSpawner::__anon8b6f083a2602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 755 · function

```
NiagaraSessionBrowserTab::RegisterTabSpawner::__anon8b6f083a2602(const FSpawnTabArgs&)
```

Лямбда AST · строки 755–762

```
754 Захват лямбды — [=]
756 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("SessionBrowser", "Session Browser")) [ SNew(SSessionBrowser, SessionManager.ToSharedRef()) ]
```

<a id="sym-393035"></a>

## SNiagaraDebugger::SNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 772 · function

```
SNiagaraDebugger::SNiagaraDebugger()
```

AST · строки 772–774

```
773 Пустое тело функции.
```

<a id="sym-393036"></a>

## SNiagaraDebugger::~SNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 776 · function

```
SNiagaraDebugger::~SNiagaraDebugger()
```

AST · строки 776–778

```
777 Пустое тело функции.
```

<a id="sym-393037"></a>

## SNiagaraDebugger::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 780 · function

```
void SNiagaraDebugger::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 780–871

```
782 Объявляет — using namespace NiagaraDebuggerLocal;
784 Записывает в TabManager значение InArgs._TabManager
785 Записывает в Debugger значение InArgs._Debugger
787 Вызывает NiagaraDebugHudTab::RegisterTabSpawner(TabManager)
788 Вызывает NiagaraOutlinerTab::RegisterTabSpawner(TabManager, Debugger)
790 Ветка препроцессора — #if WITH_UNREAL_TARGET_DEVELOPER_TOOLS
791   Вызывает NiagaraDebugSpawnTab::RegisterTabSpawner(TabManager, Debugger)
792   Вызывает NiagaraPerformanceTab::RegisterTabSpawner(TabManager, FOnExecConsoleCommand::CreateSP(Debugger.ToSharedRef(), &FNiagaraDebugger::ExecConsoleCommand))
793   Вызывает NiagaraDebuggerMeshCaptureSpawnTab::RegisterTabSpawner(TabManager)
796 Ветка препроцессора — #if WITH_SESSION_FRONTEND
797   Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
798   Объявляет — TSharedPtr<ISessionManager> SessionManager = SessionServicesModule.GetSessionManager();
799   Вызывает NiagaraSessionBrowserTab::RegisterTabSpawner(TabManager, SessionManager)
802 Объявляет — TSharedPtr<FTabManager::FLayout> DebuggerLayout = FTabManager::NewLayout("NiagaraDebugger_Layout_v1.11") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.8f) ->SetHideTabWell(true) ->AddTab(NiagaraDebugHudTab::TabName, ETabState::OpenedTab) ->AddTab(NiagaraOutlinerTab::TabName, ETabState::OpenedTab) #if WITH_SESSION_FRONTEND ->AddTab(NiagaraSessionBrowserTab::TabName, ETabState::OpenedTab) #endif #if WITH_UNREAL_TARGET_DEVELOPER_TOOLS ->AddTab(NiagaraPerformanceTab::TabName, ETabState::OpenedTab) ->AddTab(NiagaraDebugSpawnTab::TabName, ETabState::OpenedTab) ->AddTab(NiagaraDebuggerMeshCaptureSpawnTab::TabName, ETabState::OpenedTab) #endif ->SetForegroundTab(NiagaraDebugHudTab::TabName) ) ) );
832 Записывает в DebuggerLayout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, DebuggerLayout.ToSharedRef())
834 Объявляет — TSharedRef<SWidget> TabContents = TabManager->RestoreFrom(DebuggerLayout.ToSharedRef(), TSharedPtr<SWindow>()).ToSharedRef();
837 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
839 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SNiagaraDebugger::FillWindowMenu), "Window" )
846 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
849 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
852 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuWidget ] + SVerticalBox::Slot() .AutoHeight() [ MakeToolbar() ] + SVerticalBox::Slot() .Padding(2.0) [ TabContents ] ]
```

<a id="sym-393038"></a>

## SNiagaraDebugger::FillWindowMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 873 · function

```
void SNiagaraDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 873–885

```
875 Если (!TabManager.IsValid())
877   Завершает вызов без значения
880 Ветка препроцессора — #if !WITH_EDITOR
881   Вызывает FGlobalTabmanager::Get()->PopulateTabSpawnerMenu(MenuBuilder, WorkspaceMenu::GetMenuStructure().GetStructureRoot())
884 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-393039"></a>

## SNiagaraDebugger::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 887 · function

```
void SNiagaraDebugger::RegisterTabSpawner()
```

AST · строки 887–899

```
889 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( SNiagaraDebugger::DebugWindowName, FOnSpawnTab::CreateStatic(&SNiagaraDebugger::SpawnNiagaraDebugger) ) .SetDisplayName(NSLOCTEXT("UnrealEditor", "NiagaraDebuggerTab", "Niagara Debugger")) .SetTooltipText(NSLOCTEXT("UnrealEditor", "NiagaraDebuggerTooltipText", "Open the Niagara Debugger Tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Debugger")) // FORT-497240 - Issue is that having a Tab with nested tabs will auto close when in the sidebar if any area of the nested tabs are clicked .SetCanSidebarTab(false)
```

<a id="sym-393040"></a>

## SNiagaraDebugger::UnregisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 901 · function

```
void SNiagaraDebugger::UnregisterTabSpawner()
```

AST · строки 901–907

```
903 Если (FSlateApplication::IsInitialized())
905   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SNiagaraDebugger::DebugWindowName)
```

<a id="sym-393041"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 909 · function

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraComponent * InComponent)
```

AST · строки 909–946

```
911 Объявляет — TSharedPtr<SDockTab> DebugTab = FGlobalTabmanager::Get()->TryInvokeTab(SNiagaraDebugger::DebugWindowName);
913 Если (DebugTab.IsValid())
915   Объявляет — TSharedRef<SNiagaraDebugger> Content = StaticCastSharedRef<SNiagaraDebugger>(DebugTab->GetContent());
916   Вызывает Content->FocusDebugTab()
918   Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
919   Если (HudSettings && InComponent)
921     Записывает в HudSettings->Data.bComponentFilterEnabled значение true
922     Записывает в HudSettings->Data.ComponentFilter значение InComponent->GetName()
924     Объявляет — UNiagaraSystem* System = InComponent->GetAsset();
925     Если (System)
927       Записывает в HudSettings->Data.SystemFilter значение System->GetName()
928       Записывает в HudSettings->Data.bSystemFilterEnabled значение true
931     Объявляет — AActor* Actor = InComponent->GetOwner();
932     Если (IsValid(Actor))
934       Записывает в HudSettings->Data.ActorFilter значение Actor->GetActorNameOrLabel()
935       Записывает в HudSettings->Data.bActorFilterEnabled значение true
938     Записывает в HudSettings->Data.bEmitterFilterEnabled значение false
940     Если (HudSettings->Data.SystemDebugVerbosity == ENiagaraDebugHudVerbosity::None)
941       Записывает в HudSettings->Data.SystemDebugVerbosity значение ENiagaraDebugHudVerbosity::Basic
943     Вызывает HudSettings->NotifyPropertyChanged()
```

<a id="sym-393042"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 948 · function

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraSystem * InSystem)
```

AST · строки 948–978

```
950 Объявляет — TSharedPtr<SDockTab> DebugTab = FGlobalTabmanager::Get()->TryInvokeTab(SNiagaraDebugger::DebugWindowName);
952 Если (DebugTab.IsValid())
954   Объявляет — TSharedRef<SNiagaraDebugger> Content = StaticCastSharedRef<SNiagaraDebugger>(DebugTab->GetContent());
955   Вызывает Content->FocusDebugTab()
957   Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
958   Если (HudSettings && InSystem)
960     Записывает в HudSettings->Data.bComponentFilterEnabled значение false
961     Записывает в HudSettings->Data.ComponentFilter значение TEXT("")
963     Записывает в HudSettings->Data.ActorFilter значение TEXT("")
964     Записывает в HudSettings->Data.bActorFilterEnabled значение false
966     Если (InSystem)
968       Записывает в HudSettings->Data.SystemFilter значение InSystem->GetName()
969       Записывает в HudSettings->Data.bSystemFilterEnabled значение true
972     Если (HudSettings->Data.SystemDebugVerbosity == ENiagaraDebugHudVerbosity::None)
973       Записывает в HudSettings->Data.SystemDebugVerbosity значение ENiagaraDebugHudVerbosity::Basic
975     Вызывает HudSettings->NotifyPropertyChanged()
```

<a id="sym-393043"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 981 · function

```
void SNiagaraDebugger::InvokeDebugger(FNiagaraEmitterHandle & InEmitterHandle)
```

AST · строки 981–1018

```
983 Объявляет — TSharedPtr<SDockTab> DebugTab = FGlobalTabmanager::Get()->TryInvokeTab(SNiagaraDebugger::DebugWindowName);
985 Если (DebugTab.IsValid())
987   Объявляет — TSharedRef<SNiagaraDebugger> Content = StaticCastSharedRef<SNiagaraDebugger>(DebugTab->GetContent());
988   Вызывает Content->FocusDebugTab()
990   Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
991   Если (HudSettings && InEmitterHandle.IsValid() && InEmitterHandle.GetInstance().Emitter)
993     Записывает в HudSettings->Data.bComponentFilterEnabled значение false
994     Записывает в HudSettings->Data.ComponentFilter значение TEXT("")
996     Записывает в HudSettings->Data.ActorFilter значение TEXT("")
997     Записывает в HudSettings->Data.bActorFilterEnabled значение false
999     Объявляет — UNiagaraSystem* System = Cast<UNiagaraSystem>(InEmitterHandle.GetInstance().Emitter->GetOuter());
1000     Если (System)
1002       Записывает в HudSettings->Data.SystemFilter значение System->GetName()
1003       Записывает в HudSettings->Data.bSystemFilterEnabled значение true
1006     Записывает в HudSettings->Data.EmitterFilter значение InEmitterHandle.GetUniqueInstanceName()
1007     Записывает в HudSettings->Data.bEmitterFilterEnabled значение true
1009     Если (HudSettings->Data.SystemDebugVerbosity == ENiagaraDebugHudVerbosity::None)
1010       Записывает в HudSettings->Data.SystemDebugVerbosity значение ENiagaraDebugHudVerbosity::Basic
1012     Если (HudSettings->Data.SystemEmitterVerbosity == ENiagaraDebugHudVerbosity::None)
1013       Записывает в HudSettings->Data.SystemEmitterVerbosity значение ENiagaraDebugHudVerbosity::Verbose
1015     Вызывает HudSettings->NotifyPropertyChanged()
```

<a id="sym-393044"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1020 · function

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraSystem * InSystem,TArray<FNiagaraEmitterHandle> & InSelectedHandles,TArray<FNiagaraVariableBase> & InAttributes)
```

AST · строки 1020–1141

```
1022 Объявляет — TSharedPtr<SDockTab> DebugTab = FGlobalTabmanager::Get()->TryInvokeTab(SNiagaraDebugger::DebugWindowName);
1024 Если (DebugTab.IsValid())
1026   Объявляет — TSharedRef<SNiagaraDebugger> Content = StaticCastSharedRef<SNiagaraDebugger>(DebugTab->GetContent());
1027   Вызывает Content->FocusDebugTab()
1029   Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1030   Если (HudSettings && InSystem)
1032     Записывает в HudSettings->Data.bComponentFilterEnabled значение false
1033     Записывает в HudSettings->Data.ComponentFilter значение TEXT("")
1035     Записывает в HudSettings->Data.ActorFilter значение TEXT("")
1036     Записывает в HudSettings->Data.bActorFilterEnabled значение false
1038     Если (InSystem)
1040       Записывает в HudSettings->Data.SystemFilter значение InSystem->GetName()
1041       Записывает в HudSettings->Data.bSystemFilterEnabled значение true
1044     Если (InSelectedHandles.Num() > 0)
1046       Записывает в HudSettings->Data.EmitterFilter значение InSelectedHandles[0].GetUniqueInstanceName()
1047       Записывает в HudSettings->Data.bEmitterFilterEnabled значение true
1050     Если (HudSettings->Data.SystemDebugVerbosity == ENiagaraDebugHudVerbosity::None)
1051       Записывает в HudSettings->Data.SystemDebugVerbosity значение ENiagaraDebugHudVerbosity::Basic
1053     Если (HudSettings->Data.SystemEmitterVerbosity == ENiagaraDebugHudVerbosity::None)
1054       Записывает в HudSettings->Data.SystemEmitterVerbosity значение ENiagaraDebugHudVerbosity::Verbose
1056     Объявляет — TArray<FString> ParticleAttribNames;
1057     Объявляет — TArray<FString> SystemAttribNames;
1058     Перебор — for (const FNiagaraVariableBase& Var : InAttributes)
1060       Если (Var.IsInNameSpace(FNiagaraConstants::UserNamespaceString) || Var.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
1064         Вызывает SystemAttribNames.AddUnique(Var.GetName().ToString())
1066       Иначе
1066         Если (Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
1069           Если (InSelectedHandles.Num() > 0)
1071             Объявляет — FString StrippedEmitterName = Var.GetName().ToString();
1072             Если (StrippedEmitterName.RemoveFromStart(FNiagaraConstants::EmitterNamespaceString + TEXT(".")))
1073               Вызывает SystemAttribNames.AddUnique(InSelectedHandles[0].GetUniqueInstanceName() + TEXT(".") + StrippedEmitterName)
1076         Иначе
1076           Если (Var.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
1079             Объявляет — FString StrippedParticleName = Var.GetName().ToString();
1080             Если (StrippedParticleName.RemoveFromStart(FNiagaraConstants::ParticleAttributeNamespaceString + TEXT(".")))
1081               Вызывает ParticleAttribNames.AddUnique(StrippedParticleName)
1085     Объявляет — bool bHasSystemAttributes = SystemAttribNames.Num() > 0;
1086     Объявляет — bool bHasParticleAttributes = ParticleAttribNames.Num() > 0;
1089     Если (bHasParticleAttributes)
1091       Записывает в HudSettings->Data.bShowParticleVariables значение true
1092       Перебор — for (const FString& Var : ParticleAttribNames)
1094         Объявляет — FNiagaraDebugHUDVariable NewVar;
1095         Записывает в NewVar.bEnabled значение true
1096         Записывает в NewVar.Name значение Var
1098         Объявляет — bool bAdd = true;
1099         Перебор — for (const FNiagaraDebugHUDVariable& OldVar : HudSettings->Data.ParticlesVariables)
1101           Если (OldVar.Name == NewVar.Name)
1103             Записывает в bAdd значение false
1104             Выходит из ближайшего цикла или switch — break;
1108         Если (bAdd)
1109           Вызывает HudSettings->Data.ParticlesVariables.Add(NewVar)
1112       Если (InSelectedHandles.Num() > 0 && InSelectedHandles[0].GetEmitterData() && InSelectedHandles[0].GetEmitterData()->SimTarget == ENiagaraSimTarget::GPUComputeSim)
1113         Записывает в HudSettings->Data.bEnableGpuParticleReadback значение true
1116     Если (bHasSystemAttributes)
1118       Перебор — for (const FString& Var : SystemAttribNames)
1120         Объявляет — FNiagaraDebugHUDVariable NewVar;
1121         Записывает в NewVar.bEnabled значение true
1122         Записывает в NewVar.Name значение Var
1123         Объявляет — bool bAdd = true;
1124         Перебор — for (const FNiagaraDebugHUDVariable& OldVar : HudSettings->Data.SystemVariables)
1126           Если (OldVar.Name == NewVar.Name)
1128             Записывает в bAdd значение false
1129             Выходит из ближайшего цикла или switch — break;
1133         Если (bAdd)
1134           Вызывает HudSettings->Data.SystemVariables.Add(NewVar)
1138     Вызывает HudSettings->NotifyPropertyChanged()
```

<a id="sym-393045"></a>

## SNiagaraDebugger::SpawnNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1143 · function

```
TSharedRef<SDockTab> SNiagaraDebugger::SpawnNiagaraDebugger(const FSpawnTabArgs & Args)
```

AST · строки 1143–1193

```
1145 Объявляет — auto NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("NiagaraDebugger", "NiagaraDebuggerTabTitle", "Niagara Debugger"));
1149 Объявляет — auto TabManager = FGlobalTabmanager::Get()->NewTabManager(NomadTab);
1150 Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
1162 Вызывает NomadTab->SetOnTabClosed( SDockTab::FOnTabClosedCallback::CreateStatic( [](TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager) { UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>(); HudSettings->Data.bWidgetEnabled = false; HudSettings->NotifyPropertyChanged(); TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin(); if (OwningTabManager.IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout()); OwningTabManager->CloseAllAreas(); } } , TWeakPtr<FTabManager>(TabManager) ) )
1181 Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1182 Записывает в HudSettings->Data.bWidgetEnabled значение true
1183 Вызывает HudSettings->NotifyPropertyChanged()
1185 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1187 Объявляет — auto MainWidget = SNew(SNiagaraDebugger) .TabManager(TabManager) .Debugger(NiagaraEditorModule.GetDebugger());
1191 Вызывает NomadTab->SetContent(MainWidget)
1192 Возвращает NomadTab
```

<a id="sym-393046"></a>

## SNiagaraDebugger::SpawnNiagaraDebugger::__anon8b6f083a2702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1153 · function

```
SNiagaraDebugger::SpawnNiagaraDebugger::__anon8b6f083a2702(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 1153–1158

```
1152 Захват лямбды — []
1154 Если (InLayout->GetPrimaryArea().Pin().IsValid())
1156   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-393047"></a>

## SNiagaraDebugger::SpawnNiagaraDebugger::__anon8b6f083a2802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1165 · function

```
SNiagaraDebugger::SpawnNiagaraDebugger::__anon8b6f083a2802(TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager)
```

Лямбда AST · строки 1165–1176

```
1164 Захват лямбды — []
1166 Объявляет — UNiagaraDebugHUDSettings* HudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1167 Записывает в HudSettings->Data.bWidgetEnabled значение false
1168 Вызывает HudSettings->NotifyPropertyChanged()
1170 Объявляет — TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin();
1171 Если (OwningTabManager.IsValid())
1173   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout())
1174   Вызывает OwningTabManager->CloseAllAreas()
```

<a id="sym-393048"></a>

## SNiagaraDebugger::FocusDebugTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1195 · function

```
void SNiagaraDebugger::FocusDebugTab()
```

Передаёт управление TabManager->TryInvokeTab с аргументами NiagaraDebugHudTab::TabName. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1198

```
1197 Вызывает TabManager->TryInvokeTab(NiagaraDebugHudTab::TabName)
```

<a id="sym-393049"></a>

## SNiagaraDebugger::FocusOutlineTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1200 · function

```
void SNiagaraDebugger::FocusOutlineTab()
```

Передаёт управление TabManager->TryInvokeTab с аргументами NiagaraOutlinerTab::TabName. Сам вызов записан как отдельная инструкция.

AST · строки 1200–1203

```
1202 Вызывает TabManager->TryInvokeTab(NiagaraOutlinerTab::TabName)
```

<a id="sym-393050"></a>

## SNiagaraDebugger::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1205 · function

```
TSharedRef<SWidget> SNiagaraDebugger::MakeToolbar()
```

AST · строки 1205–1383

```
1207 Объявляет — using namespace NiagaraDebuggerLocal;
1209 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
1210 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1211 Объявляет — FCanExecuteAction HudEnabledAction = FCanExecuteAction::CreateLambda([=]() { return Settings->Data.bHudEnabled; });
1213 Вызывает ToolbarBuilder.BeginStyleOverride("CalloutToolbar")
1214 Вызывает ToolbarBuilder.BeginSection("Main")
1218 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bHudEnabled = !Settings->Data.bHudEnabled; Settings->NotifyPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bHudEnabled; }) ), NAME_None, LOCTEXT("HudEnableLabel", "HUD"), LOCTEXT("HudEnableTooltip", "Enables or disables the debug hud completely."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Debug"), EUserInterfaceActionType::ToggleButton )
1232 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraDebugger::MakeModeOptionsMenu), FText(), LOCTEXT("ModeOptionsTooltip", "Additional options to show or hide debug features."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.ToggleMaterialStats"), true )
1244 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bDrawBoundsEnabled = !Settings->Data.bDrawBoundsEnabled; Settings->NotifyPropertyChanged(); }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.bDrawBoundsEnabled; }) ), NAME_None, LOCTEXT("BoundsLabel", "Bounds"), LOCTEXT("BoundsTooltip", "Show system bounding boxes"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleShowBounds"), EUserInterfaceActionType::ToggleButton )
1257 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraDebugger::MakeBoundsOptionsMenu), FText(), LOCTEXT("BoundsModeOptionsTooltip", "Additional options for how we display bounds."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.ToggleMaterialStats"), true )
1267 Вызывает ToolbarBuilder.AddSeparator()
1273 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.PlaybackMode = ENiagaraDebugPlaybackMode::Play; Settings->NotifyPropertyChanged(); }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Play; }) ), NAME_None, LOCTEXT("Play", "Play"), LOCTEXT("PlayTooltip", "Simulations will play as normal"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.PlayIcon"), EUserInterfaceActionType::ToggleButton )
1288 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.PlaybackMode = ENiagaraDebugPlaybackMode::Paused; Settings->NotifyPropertyChanged(); }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Paused; }) ), NAME_None, LOCTEXT("Pause", "Pause"), LOCTEXT("PauseTooltip", "Pause all simulations"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.PauseIcon"), EUserInterfaceActionType::ToggleButton )
1303 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() { Settings->Data.PlaybackMode = ENiagaraDebugPlaybackMode::Loop; Settings->NotifyPropertyChanged(); //Reset all systems so that currently inactive systems will begin to loop. FNiagaraSystemUpdateContext UpdateContext; UpdateContext.AddAll(false); }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Loop; }) ), NAME_None, CreateTAttribute<FText>([=]() { return Settings->Data.bLoopTimeEnabled ? FText::Format(LOCTEXT("PlaybackLoopFormat", "Loop Every\n{0} Seconds"), FText::AsNumber(Settings->Data.LoopTime)) : LOCTEXT("Loop", "Loop"); }), LOCTEXT("LoopTooltip", "Loop all simulations, i.e. one shot effects will loop"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.LoopIcon"), EUserInterfaceActionType::ToggleButton )
1326 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.PlaybackMode = ENiagaraDebugPlaybackMode::Step; Settings->NotifyPropertyChanged(); Settings->Data.PlaybackMode = ENiagaraDebugPlaybackMode::Paused; }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Step; }) ), NAME_None, LOCTEXT("Step", "Step"), LOCTEXT("StepTooltip", "Step all simulations a single frame then pause them"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.StepIcon"), EUserInterfaceActionType::ToggleButton )
1341 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bPlaybackRateEnabled = !Settings->Data.bPlaybackRateEnabled; Settings->NotifyPropertyChanged(); }), HudEnabledAction, FIsActionChecked::CreateLambda([=]() { return Settings->Data.bPlaybackRateEnabled; }) ), NAME_None, CreateTAttribute<FText>([=]() { return FText::Format(LOCTEXT("PlaybackSpeedFormat", "Speed\n{0} x"), FText::AsNumber(Settings->Data.PlaybackRate)); }), LOCTEXT("SlowTooltip", "When enabled adjusts the playback speed for simulations."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Debugger.SpeedIcon"), EUserInterfaceActionType::ToggleButton )
1355 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraDebugger::MakePlaybackOptionsMenu), FText(), LOCTEXT("PlaybackOptionsTooltip", "Additional options to control playback."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.ToggleMaterialStats"), true )
1365 Вызывает ToolbarBuilder.AddSeparator()
1369 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([Owner=Debugger]() { Owner->UpdateDebugHUDSettings(); })), NAME_None, LOCTEXT("Refresh", "Refresh"), LOCTEXT("RefreshTooltip", "Refesh the settings on the target device.  Used if we get out of sync."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh") )
1379 Вызывает ToolbarBuilder.EndSection()
1380 Вызывает ToolbarBuilder.EndStyleOverride()
1382 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-393051"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1211 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2902()
```

Лямбда AST · строки 1211–1211

```
1211 Захват лямбды — [=]
1211 Возвращает Settings->Data.bHudEnabled
```

<a id="sym-393052"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1220 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2a02()
```

Лямбда AST · строки 1220–1220

```
1220 Захват лямбды — [=]
1220 Записывает в Settings->Data.bHudEnabled значение !Settings->Data.bHudEnabled
1220 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393053"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1222 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2b02()
```

Лямбда AST · строки 1222–1222

```
1222 Захват лямбды — [=]
1222 Возвращает Settings->Data.bHudEnabled
```

<a id="sym-393054"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1246 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2c02()
```

Лямбда AST · строки 1246–1246

```
1246 Захват лямбды — [=]
1246 Записывает в Settings->Data.bDrawBoundsEnabled значение !Settings->Data.bDrawBoundsEnabled
1246 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393055"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1248 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2d02()
```

Лямбда AST · строки 1248–1248

```
1248 Захват лямбды — [=]
1248 Возвращает Settings->Data.bDrawBoundsEnabled
```

<a id="sym-393056"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1275 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2e02()
```

Лямбда AST · строки 1275–1275

```
1275 Захват лямбды — [=]
1275 Записывает в Settings->Data.PlaybackMode значение ENiagaraDebugPlaybackMode::Play
1275 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393057"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a2f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1277 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a2f02()
```

Лямбда AST · строки 1277–1277

```
1277 Захват лямбды — [=]
1277 Возвращает Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Play
```

<a id="sym-393058"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1290 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3002()
```

Лямбда AST · строки 1290–1290

```
1290 Захват лямбды — [=]
1290 Записывает в Settings->Data.PlaybackMode значение ENiagaraDebugPlaybackMode::Paused
1290 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393059"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1292 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3102()
```

Лямбда AST · строки 1292–1292

```
1292 Захват лямбды — [=]
1292 Возвращает Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Paused
```

<a id="sym-393060"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1306 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3202()
```

Лямбда AST · строки 1306–1313

```
1305 Захват лямбды — [=]
1307 Записывает в Settings->Data.PlaybackMode значение ENiagaraDebugPlaybackMode::Loop
1308 Вызывает Settings->NotifyPropertyChanged()
1311 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
1312 Вызывает UpdateContext.AddAll(false)
```

<a id="sym-393061"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1315 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3302()
```

Лямбда AST · строки 1315–1315

```
1315 Захват лямбды — [=]
1315 Возвращает Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Loop
```

<a id="sym-393062"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1318 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3402()
```

Лямбда AST · строки 1318–1318

```
1318 Захват лямбды — [=]
1318 Возвращает Settings->Data.bLoopTimeEnabled ? FText::Format(LOCTEXT("PlaybackLoopFormat", "Loop Every\n{0} Seconds"), FText::AsNumber(Settings->Data.LoopTime)) : LOCTEXT("Loop", "Loop")
```

<a id="sym-393063"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1328 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3502()
```

Лямбда AST · строки 1328–1328

```
1328 Захват лямбды — [=]
1328 Записывает в Settings->Data.PlaybackMode значение ENiagaraDebugPlaybackMode::Step
1328 Вызывает Settings->NotifyPropertyChanged()
1328 Записывает в Settings->Data.PlaybackMode значение ENiagaraDebugPlaybackMode::Paused
```

<a id="sym-393064"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1330 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3602()
```

Лямбда AST · строки 1330–1330

```
1330 Захват лямбды — [=]
1330 Возвращает Settings->Data.PlaybackMode == ENiagaraDebugPlaybackMode::Step
```

<a id="sym-393065"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1343 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3702()
```

Лямбда AST · строки 1343–1343

```
1343 Захват лямбды — [=]
1343 Записывает в Settings->Data.bPlaybackRateEnabled значение !Settings->Data.bPlaybackRateEnabled
1343 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393066"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1345 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3802()
```

Лямбда AST · строки 1345–1345

```
1345 Захват лямбды — [=]
1345 Возвращает Settings->Data.bPlaybackRateEnabled
```

<a id="sym-393067"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1348 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3902()
```

Лямбда AST · строки 1348–1348

```
1348 Захват лямбды — [=]
1348 Возвращает FText::Format(LOCTEXT("PlaybackSpeedFormat", "Speed\n{0} x"), FText::AsNumber(Settings->Data.PlaybackRate))
```

<a id="sym-393068"></a>

## SNiagaraDebugger::MakeToolbar::__anon8b6f083a3a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1370 · function

```
SNiagaraDebugger::MakeToolbar::__anon8b6f083a3a02()
```

Лямбда AST · строки 1370–1370

```
1370 Захват лямбды — [Owner=Debugger]
1370 Вызывает Owner->UpdateDebugHUDSettings()
```

<a id="sym-393069"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1385 · function

```
TSharedRef<SWidget> SNiagaraDebugger::MakePlaybackOptionsMenu()
```

AST · строки 1385–1486

```
1387 Объявляет — using namespace NiagaraDebuggerLocal;
1389 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1390 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PlaybackSpeed", "Playback Speed"))
1392 Объявляет — static const TTuple<float, FText, FText> PlaybackSpeeds[] = { MakeTuple(1.0000f, LOCTEXT("PlaybackSpeed_Normal", "Normal Speed"), LOCTEXT("NormalSpeedTooltip_1", "Set playback speed to normal")), MakeTuple(0.5000f, LOCTEXT("PlaybackSpeed_Half", "Half Speed"), LOCTEXT("NormalSpeedTooltip_0.5", "Set playback speed to half the normal speed")), MakeTuple(0.2500f, LOCTEXT("PlaybackSpeed_Quarter", "Quarter Speed "), LOCTEXT("NormalSpeedTooltip_0.25", "Set playback speed to quarter the normal speed")), MakeTuple(0.1250f, LOCTEXT("PlaybackSpeed_Eighth", "Eighth Speed "), LOCTEXT("NormalSpeedTooltip_0.125", "Set playback speed to eighth the normal speed")), MakeTuple(0.0625f, LOCTEXT("PlaybackSpeed_Sixteenth", "Sixteenth Speed "), LOCTEXT("NormalSpeedTooltip_0.0625", "Set playback speed to sixteenth the normal speed")), };
1400 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1402 Перебор — for ( const auto& Speed : PlaybackSpeeds )
1404   Вызывает MenuBuilder.AddMenuEntry( Speed.Get<1>(), Speed.Get<2>(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings, Rate=Speed.Get<0>()]() { Settings->Data.PlaybackRate = Rate; Settings->NotifyPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings, Rate=Speed.Get<0>()]() { return FMath::IsNearlyEqual(Settings->Data.PlaybackRate, Rate); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1418 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("CustomSpeed", "Custom Speed")) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<float>) .Value(CreateTAttribute<TOptional<float>>([=]() { return TOptional<float>(Settings->Data.PlaybackRate); })) .AllowSpin(true) .MinValue(0.0f) .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([=](float InNewValue) { Settings->Data.PlaybackRate = InNewValue; Settings->NotifyPropertyChanged(); })) ], FText() )
1441 Вызывает MenuBuilder.EndSection()
1443 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LoopTime", "Loop Time"))
1445 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1447 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoopTimeEnabled", "Enabled"), LOCTEXT("LoopTimeEnabledTooltip", "When enabled and in loop mode systems will loop on this time rather than when they finish"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings]() { Settings->Data.bLoopTimeEnabled = !Settings->Data.bLoopTimeEnabled; Settings->NotifyPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings]() { return Settings->Data.bLoopTimeEnabled; }) ), NAME_None, EUserInterfaceActionType::Check )
1460 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("LoopTime", "Loop Time")) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<float>) .Value(CreateTAttribute<TOptional<float>>([=]() { return TOptional<float>(Settings->Data.LoopTime); })) .AllowSpin(true) .MinValue(0.0f) .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(5.0f) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([=](float InNewValue) { Settings->Data.LoopTime = InNewValue; Settings->NotifyPropertyChanged(); })) ], FText() )
1483 Вызывает MenuBuilder.EndSection()
1485 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393070"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1409 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3b02()
```

Лямбда AST · строки 1409–1409

```
1409 Захват лямбды — [Settings, Rate=Speed.Get<0>()]
1409 Записывает в Settings->Data.PlaybackRate значение Rate
1409 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393071"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1411 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3c02()
```

Лямбда AST · строки 1411–1411

```
1411 Захват лямбды — [Settings, Rate=Speed.Get<0>()]
1411 Возвращает FMath::IsNearlyEqual(Settings->Data.PlaybackRate, Rate)
```

<a id="sym-393072"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1430 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3d02()
```

Лямбда AST · строки 1430–1430

```
1430 Захват лямбды — [=]
1430 Возвращает TOptional<float>(Settings->Data.PlaybackRate)
```

<a id="sym-393073"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1436 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3e02(float InNewValue)
```

Лямбда AST · строки 1436–1436

```
1436 Захват лямбды — [=]
1436 Записывает в Settings->Data.PlaybackRate значение InNewValue
1436 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393074"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1452 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a3f02()
```

Лямбда AST · строки 1452–1452

```
1452 Захват лямбды — [Settings]
1452 Записывает в Settings->Data.bLoopTimeEnabled значение !Settings->Data.bLoopTimeEnabled
1452 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393075"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1454 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4002()
```

Лямбда AST · строки 1454–1454

```
1454 Захват лямбды — [Settings]
1454 Возвращает Settings->Data.bLoopTimeEnabled
```

<a id="sym-393076"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1472 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4102()
```

Лямбда AST · строки 1472–1472

```
1472 Захват лямбды — [=]
1472 Возвращает TOptional<float>(Settings->Data.LoopTime)
```

<a id="sym-393077"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1478 · function

```
SNiagaraDebugger::MakePlaybackOptionsMenu::__anon8b6f083a4202(float InNewValue)
```

Лямбда AST · строки 1478–1478

```
1478 Захват лямбды — [=]
1478 Записывает в Settings->Data.LoopTime значение InNewValue
1478 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393078"></a>

## SNiagaraDebugger::MakeModeOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1488 · function

```
TSharedRef<SWidget> SNiagaraDebugger::MakeModeOptionsMenu()
```

AST · строки 1488–1559

```
1490 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1491 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1494 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableUIRendering", "Viewport UI"), LOCTEXT("EnableUIRenderingTooltip", "When disabled, nothing will be drawn in the viewport. This is useful when you only want to use things like single frame stepping or data validation."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bHudRenderingEnabled = !Settings->Data.bHudRenderingEnabled; Settings->NotifyPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bHudRenderingEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1505 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableOverviewUI", "Show Overview"), LOCTEXT("EnableOverviewUITooltip", "When enabled, the debug overview of all active and filtered systems is drawn to the viewport."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bOverviewEnabled = !Settings->Data.bOverviewEnabled; Settings->NotifyPropertyChanged(); }), FCanExecuteAction::CreateLambda([=]() { return Settings->Data.bHudRenderingEnabled; }), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bOverviewEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1516 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OnlyShowFilteredSystems", "Show Filtered Systems Only in Overview"), LOCTEXT("OnlyShowFilteredSystemsTooltip", "When enabled only the filtered systems will be shown in the overview."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bOverviewShowFilteredSystemOnly = !Settings->Data.bOverviewShowFilteredSystemOnly; Settings->NotifyPropertyChanged(); }), FCanExecuteAction::CreateLambda([=]() { return Settings->Data.bHudRenderingEnabled && Settings->Data.bOverviewEnabled; }), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bOverviewShowFilteredSystemOnly; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1527 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableValidation", "Data Validation"), LOCTEXT("EnableValidationTooltip", "Will allow you to validate system and particle data buffers when enabled."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bValidationEnabled = !Settings->Data.bValidationEnabled; Settings->NotifyPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bValidationEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1539 Вызывает MenuBuilder.AddMenuSeparator()
1541 Вызывает NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(MenuBuilder, LOCTEXT("NiagaraComponentsEnabled", "Niagara Components Enabled"), TEXT("fx.NiagaraComponentsEnabled"))
1543 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RendererEnabled", "Renderer Enabled"), FText(), FNewMenuDelegate::CreateLambda( [](FMenuBuilder& SubMenuBuilder) { NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("LightRenderingEnabled", "Light Renderer Enabled"), TEXT("fx.EnableNiagaraLightRendering")); NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("MeshRenderingEnabled", "Mesh Renderer Enabled"), TEXT("fx.EnableNiagaraMeshRendering")); NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("RibbonRenderingEnabled", "Ribbon Renderer Enabled"), TEXT("fx.EnableNiagaraRibbonRendering")); NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("SpriteRendererEnabled", "Sprite Renderer Enabled"), TEXT("fx.EnableNiagaraSpriteRendering")); } ) )
1558 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393079"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1499 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4302()
```

Лямбда AST · строки 1499–1499

```
1499 Захват лямбды — [=]
1499 Записывает в Settings->Data.bHudRenderingEnabled значение !Settings->Data.bHudRenderingEnabled
1499 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393080"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1501 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4402()
```

Лямбда AST · строки 1501–1501

```
1501 Захват лямбды — [=]
1501 Возвращает Settings->Data.bHudRenderingEnabled
```

<a id="sym-393081"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1510 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4502()
```

Лямбда AST · строки 1510–1510

```
1510 Захват лямбды — [=]
1510 Записывает в Settings->Data.bOverviewEnabled значение !Settings->Data.bOverviewEnabled
1510 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393082"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1511 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4602()
```

Лямбда AST · строки 1511–1511

```
1511 Захват лямбды — [=]
1511 Возвращает Settings->Data.bHudRenderingEnabled
```

<a id="sym-393083"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1512 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4702()
```

Лямбда AST · строки 1512–1512

```
1512 Захват лямбды — [=]
1512 Возвращает Settings->Data.bOverviewEnabled
```

<a id="sym-393084"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1521 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4802()
```

Лямбда AST · строки 1521–1521

```
1521 Захват лямбды — [=]
1521 Записывает в Settings->Data.bOverviewShowFilteredSystemOnly значение !Settings->Data.bOverviewShowFilteredSystemOnly
1521 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393085"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1522 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4902()
```

Лямбда AST · строки 1522–1522

```
1522 Захват лямбды — [=]
1522 Возвращает Settings->Data.bHudRenderingEnabled && Settings->Data.bOverviewEnabled
```

<a id="sym-393086"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1523 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4a02()
```

Лямбда AST · строки 1523–1523

```
1523 Захват лямбды — [=]
1523 Возвращает Settings->Data.bOverviewShowFilteredSystemOnly
```

<a id="sym-393087"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1532 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4b02()
```

Лямбда AST · строки 1532–1532

```
1532 Захват лямбды — [=]
1532 Записывает в Settings->Data.bValidationEnabled значение !Settings->Data.bValidationEnabled
1532 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393088"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1534 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4c02()
```

Лямбда AST · строки 1534–1534

```
1534 Захват лямбды — [=]
1534 Возвращает Settings->Data.bValidationEnabled
```

<a id="sym-393089"></a>

## SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1548 · function

```
SNiagaraDebugger::MakeModeOptionsMenu::__anon8b6f083a4d02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1548–1553

```
1547 Захват лямбды — []
1549 Вызывает NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("LightRenderingEnabled", "Light Renderer Enabled"), TEXT("fx.EnableNiagaraLightRendering"))
1550 Вызывает NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("MeshRenderingEnabled", "Mesh Renderer Enabled"), TEXT("fx.EnableNiagaraMeshRendering"))
1551 Вызывает NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("RibbonRenderingEnabled", "Ribbon Renderer Enabled"), TEXT("fx.EnableNiagaraRibbonRendering"))
1552 Вызывает NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(SubMenuBuilder, LOCTEXT("SpriteRendererEnabled", "Sprite Renderer Enabled"), TEXT("fx.EnableNiagaraSpriteRendering"))
```

<a id="sym-393090"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1561 · function

```
TSharedRef<SWidget> SNiagaraDebugger::MakeBoundsOptionsMenu()
```

AST · строки 1561–1602

```
1563 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1564 Объявляет — UNiagaraDebugHUDSettings* Settings = GetMutableDefault<UNiagaraDebugHUDSettings>();
1566 Вызывает MenuBuilder.BeginSection(NAME_None)
1568 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DrawBoundsWireframe", "Wireframe"), LOCTEXT("DrawBoundsWireframeTooltip", "When enabled the bounds are draw as a wireframe box, when disabled they are a solid box."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() {Settings->Data.bDrawBoundsWireframe = !Settings->Data.bDrawBoundsWireframe; Settings->NotifyPropertyChanged(); }), FCanExecuteAction::CreateLambda([=]() { return Settings->Data.bDrawBoundsEnabled; }), FIsActionChecked::CreateLambda([=]() { return Settings->Data.bDrawBoundsWireframe; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1580 Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Value(TAttribute<float>::CreateLambda([=]() { return Settings->Data.DrawBoundsAlpha; })) .OnValueChanged(SSpinBox<float>::FOnValueChanged::CreateLambda([=](float NewValue) {Settings->Data.DrawBoundsAlpha = NewValue; Settings->NotifyPropertyChanged(); })) ], LOCTEXT("DrawBoundsAlpha", "Alpha"), false, true, LOCTEXT("DrawBoundsAlphaTooltip", "Controls the alpha channel for the bounds rendering.") )
1599 Вызывает MenuBuilder.EndSection()
1601 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393091"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a4e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1573 · function

```
SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a4e02()
```

Лямбда AST · строки 1573–1573

```
1573 Захват лямбды — [=]
1573 Записывает в Settings->Data.bDrawBoundsWireframe значение !Settings->Data.bDrawBoundsWireframe
1573 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393092"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a4f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1574 · function

```
SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a4f02()
```

Лямбда AST · строки 1574–1574

```
1574 Захват лямбды — [=]
1574 Возвращает Settings->Data.bDrawBoundsEnabled
```

<a id="sym-393093"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1575 · function

```
SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5002()
```

Лямбда AST · строки 1575–1575

```
1575 Захват лямбды — [=]
1575 Возвращает Settings->Data.bDrawBoundsWireframe
```

<a id="sym-393094"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1590 · function

```
SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5102()
```

Лямбда AST · строки 1590–1590

```
1590 Захват лямбды — [=]
1590 Возвращает Settings->Data.DrawBoundsAlpha
```

<a id="sym-393095"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 1591 · function

```
SNiagaraDebugger::MakeBoundsOptionsMenu::__anon8b6f083a5202(float NewValue)
```

Лямбда AST · строки 1591–1591

```
1591 Захват лямбды — [=]
1591 Записывает в Settings->Data.DrawBoundsAlpha значение NewValue
1591 Вызывает Settings->NotifyPropertyChanged()
```

<a id="sym-393096"></a>

## SNiagaraDebugger::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 20 · function

```
SNiagaraDebugger::SLATE_BEGIN_ARGS(SNiagaraDebugger)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-393097"></a>

## SNiagaraDebugger::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 21 · prototype

```
SNiagaraDebugger::SLATE_ARGUMENT(TSharedPtr<class FTabManager>,TabManager)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393098"></a>

## SNiagaraDebugger::SNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 25 · prototype

```
SNiagaraDebugger::SNiagaraDebugger()
```

[Разбор связанной реализации](symbols-0394.md#sym-393035)

<a id="sym-393099"></a>

## SNiagaraDebugger::~SNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 26 · prototype

```
SNiagaraDebugger::~SNiagaraDebugger()
```

[Разбор связанной реализации](symbols-0394.md#sym-393036)

<a id="sym-393100"></a>

## SNiagaraDebugger::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 28 · prototype

```
void SNiagaraDebugger::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0394.md#sym-393037)

<a id="sym-393101"></a>

## SNiagaraDebugger::FillWindowMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 29 · prototype

```
void SNiagaraDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0394.md#sym-393038)

<a id="sym-393102"></a>

## SNiagaraDebugger::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 31 · prototype

```
void SNiagaraDebugger::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0394.md#sym-393039)

<a id="sym-393103"></a>

## SNiagaraDebugger::UnregisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 32 · prototype

```
void SNiagaraDebugger::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0394.md#sym-393040)

<a id="sym-393104"></a>

## SNiagaraDebugger::SpawnNiagaraDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 33 · prototype

```
TSharedRef<class SDockTab> SNiagaraDebugger::SpawnNiagaraDebugger(const class FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0394.md#sym-393045)

<a id="sym-393105"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 35 · prototype

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraComponent * InComponent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393041)

<a id="sym-393106"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 36 · prototype

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0394.md#sym-393042)

<a id="sym-393107"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 37 · prototype

```
void SNiagaraDebugger::InvokeDebugger(FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0394.md#sym-393043)

<a id="sym-393108"></a>

## SNiagaraDebugger::InvokeDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 39 · prototype

```
void SNiagaraDebugger::InvokeDebugger(UNiagaraSystem * InSystem,TArray<FNiagaraEmitterHandle> & InSelectedHandles,TArray<FNiagaraVariableBase> & InAttributes)
```

[Разбор связанной реализации](symbols-0394.md#sym-393044)

<a id="sym-393109"></a>

## SNiagaraDebugger::FocusDebugTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 41 · prototype

```
void SNiagaraDebugger::FocusDebugTab()
```

[Разбор связанной реализации](symbols-0394.md#sym-393048)

<a id="sym-393110"></a>

## SNiagaraDebugger::FocusOutlineTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 42 · prototype

```
void SNiagaraDebugger::FocusOutlineTab()
```

[Разбор связанной реализации](symbols-0394.md#sym-393049)

<a id="sym-393111"></a>

## SNiagaraDebugger::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 45 · prototype

```
TSharedRef<SWidget> SNiagaraDebugger::MakeToolbar()
```

[Разбор связанной реализации](symbols-0394.md#sym-393050)

<a id="sym-393112"></a>

## SNiagaraDebugger::MakePlaybackOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 46 · prototype

```
TSharedRef<SWidget> SNiagaraDebugger::MakePlaybackOptionsMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393069)

<a id="sym-393113"></a>

## SNiagaraDebugger::MakeModeOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 47 · prototype

```
TSharedRef<SWidget> SNiagaraDebugger::MakeModeOptionsMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393078)

<a id="sym-393114"></a>

## SNiagaraDebugger::MakeBoundsOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.h, строка 48 · prototype

```
TSharedRef<SWidget> SNiagaraDebugger::MakeBoundsOptionsMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393090)

<a id="sym-393115"></a>

## NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 23 · function

```
void NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture(const FNiagaraRendererReadbackResult & ReadbackResult,TWeakObjectPtr<UStaticMesh> WeakMeshOutput)
```

AST · строки 23–49

```
26 Объявляет — UStaticMesh* MeshOutput = WeakMeshOutput.Get();
27 Если (MeshOutput == nullptr)
29   Объявляет — UNiagaraBakerStaticMeshFactoryNew* Factory = NewObject<UNiagaraBakerStaticMeshFactoryNew>();
30   Записывает в MeshOutput значение Cast<UStaticMesh>(IAssetTools::Get().CreateAssetWithDialog(UStaticMesh::StaticClass(), Factory))
31   Если (MeshOutput == nullptr)
33     Завершает вызов без значения
38 Если (!ReadbackResult.NumVertices)
40   Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("CaptureFailedMessage", "Capture process failed, this could be due to nothing being renderered or an internal error."), LOCTEXT("CaptureFailedTitle", "Failed to capture any data!") )
45   Завершает вызов без значения
48 Вызывает FNiagaraBakerRendererOutputStaticMesh::ConvertReadbackResultsToStaticMesh(ReadbackResult, MeshOutput)
```

<a id="sym-393116"></a>

## SNiagaraDebuggerMeshCapture::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 52 · function

```
void SNiagaraDebuggerMeshCapture::Construct(const FArguments & InArgs)
```

AST · строки 52–88

```
55 Записывает в CaptureSettings.ExportParameters.CoordinateSpace значение ENiagaraRendererReadbackCoordinateSpace::Local
58 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Объявляет — FDetailsViewArgs DetailsViewArgs;
61 Записывает в DetailsViewArgs.bHideSelectionTip значение true
63 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
64 Записывает в StructureViewArgs.bShowObjects значение true
65 Записывает в StructureViewArgs.bShowAssets значение true
66 Записывает в StructureViewArgs.bShowClasses значение true
67 Записывает в StructureViewArgs.bShowInterfaces значение true
69 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr);
71 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FNiagaraDebuggerMeshCaptureSettings::StaticStruct(), reinterpret_cast<uint8*>(&CaptureSettings));
72 Вызывает StructureDetailsView->SetStructureData(StructOnScope)
74 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeToolbar() ] + SVerticalBox::Slot() .Padding(2.0) [ StructureDetailsView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-393117"></a>

## SNiagaraDebuggerMeshCapture::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 90 · function

```
TSharedRef<SWidget> SNiagaraDebuggerMeshCapture::MakeToolbar()
```

AST · строки 90–118

```
92 Объявляет — FToolBarBuilder ToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
93 Вызывает ToolbarBuilder.BeginSection("DebuggerSpawn")
95 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDebuggerMeshCapture::OnCaptureSelected), FCanExecuteAction::CreateSP(this, &SNiagaraDebuggerMeshCapture::CanCaptureSelected) ), NAME_None, LOCTEXT("CaptureSelected", "Capture Selected"), LOCTEXT("CaptureSelectedTooltip", "Captures the visible Niagara components that are children of the outliner selection.") )
105 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDebuggerMeshCapture::OnCaptureAll), FCanExecuteAction::CreateSP(this, &SNiagaraDebuggerMeshCapture::CanCaptureAll) ), NAME_None, LOCTEXT("CaptureAll", "Capture All"), LOCTEXT("CaptureAllTooltip", "Captures all the visible Niagara components that are next rendered to the scene.") )
115 Вызывает ToolbarBuilder.EndSection()
117 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-393118"></a>

## SNiagaraDebuggerMeshCapture::GetSelectComponents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 120 · function

```
TArray<UNiagaraComponent * > SNiagaraDebuggerMeshCapture::GetSelectComponents(bool bFindFirstOnly) const
```

AST · строки 120–157

```
122 Объявляет — TArray<UNiagaraComponent*> SelectedComponents;
123 Если (GEditor)
125   Если (USelection* ActorSelection = GEditor->GetSelectedActors())
127     Цикл — for (FSelectionIterator It(*ActorSelection); It; ++It)
129       Если (AActor* Actor = Cast<AActor>(*It))
131         Объявляет — TArray<UNiagaraComponent*> FoundComponents;
132         Вызывает Actor->GetComponents(FoundComponents)
133         Вызывает SelectedComponents.Append(FoundComponents)
134         Если (SelectedComponents.Num() > 0 && bFindFirstOnly)
136           Возвращает SelectedComponents
141   Если (USelection* ComponentSelection = GEditor->GetSelectedComponents())
143     Цикл — for (FSelectionIterator It(*ComponentSelection); It; ++It)
145       Если (UNiagaraComponent* Component = Cast<UNiagaraComponent>(*It))
147         Вызывает SelectedComponents.Add(Component)
148         Если (bFindFirstOnly)
150           Возвращает SelectedComponents
156 Возвращает SelectedComponents
```

<a id="sym-393119"></a>

## SNiagaraDebuggerMeshCapture::IsOutputLocationValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 159 · function

```
bool SNiagaraDebuggerMeshCapture::IsOutputLocationValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–163

```
162 Возвращает true
```

<a id="sym-393120"></a>

## SNiagaraDebuggerMeshCapture::CanCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 165 · function

```
bool SNiagaraDebuggerMeshCapture::CanCaptureSelected() const
```

AST · строки 165–168

```
167 Возвращает IsOutputLocationValid() && GetSelectComponents(true).Num() > 0
```

<a id="sym-393121"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 170 · function

```
void SNiagaraDebuggerMeshCapture::OnCaptureSelected()
```

AST · строки 170–188

```
172 Объявляет — TArray<UNiagaraComponent*> SelectedComponents = GetSelectComponents();
173 Если (SelectedComponents.Num() == 0)
175   Завершает вызов без значения
178 Ветка препроцессора — #if WITH_NIAGARA_RENDERER_READBACK
179   Вызывает NiagaraRendererReadback::EnqueueReadback( SelectedComponents, [WeakMeshOutput=MakeWeakObjectPtr(CaptureSettings.MeshOutput)](const FNiagaraRendererReadbackResult& ReadbackResult) { NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture(ReadbackResult, WeakMeshOutput); }, CaptureSettings.ExportParameters )
```

<a id="sym-393122"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureSelected::__anon2fd8e73b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 182 · function

```
SNiagaraDebuggerMeshCapture::OnCaptureSelected::__anon2fd8e73b0102(const FNiagaraRendererReadbackResult& ReadbackResult)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [WeakMeshOutput=MakeWeakObjectPtr(CaptureSettings.MeshOutput)]
183 Вызывает NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture(ReadbackResult, WeakMeshOutput)
```

<a id="sym-393123"></a>

## SNiagaraDebuggerMeshCapture::CanCaptureAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 190 · function

```
bool SNiagaraDebuggerMeshCapture::CanCaptureAll() const
```

AST · строки 190–198

```
192 Ветка препроцессора — #if WITH_NIAGARA_RENDERER_READBACK
193   Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
194   Возвращает World != nullptr
195   Ветка препроцессора — #else
196     Возвращает false
```

<a id="sym-393124"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 200 · function

```
void SNiagaraDebuggerMeshCapture::OnCaptureAll()
```

AST · строки 200–214

```
202 Ветка препроцессора — #if WITH_NIAGARA_RENDERER_READBACK
203   Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
205   Вызывает NiagaraRendererReadback::EnqueueReadback( World, [WeakMeshOutput=MakeWeakObjectPtr(CaptureSettings.MeshOutput)](const FNiagaraRendererReadbackResult& ReadbackResult) { NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture(ReadbackResult, WeakMeshOutput); }, CaptureSettings.ExportParameters )
```

<a id="sym-393125"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureAll::__anon2fd8e73b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.cpp, строка 208 · function

```
SNiagaraDebuggerMeshCapture::OnCaptureAll::__anon2fd8e73b0202(const FNiagaraRendererReadbackResult& ReadbackResult)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [WeakMeshOutput=MakeWeakObjectPtr(CaptureSettings.MeshOutput)]
209 Вызывает NiagaraDebuggerMeshCapturePrivate::ProcessMeshCapture(ReadbackResult, WeakMeshOutput)
```

<a id="sym-393126"></a>

## SNiagaraDebuggerMeshCapture::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 32 · function

```
SNiagaraDebuggerMeshCapture::SLATE_BEGIN_ARGS(SNiagaraDebuggerMeshCapture)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-393127"></a>

## SNiagaraDebuggerMeshCapture::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 33 · prototype

```
SNiagaraDebuggerMeshCapture::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393128"></a>

## SNiagaraDebuggerMeshCapture::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 35 · prototype

```
void SNiagaraDebuggerMeshCapture::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0394.md#sym-393116)

<a id="sym-393129"></a>

## SNiagaraDebuggerMeshCapture::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 38 · prototype

```
TSharedRef<SWidget> SNiagaraDebuggerMeshCapture::MakeToolbar()
```

[Разбор связанной реализации](symbols-0394.md#sym-393117)

<a id="sym-393130"></a>

## SNiagaraDebuggerMeshCapture::GetSelectComponents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 40 · prototype

```
TArray<UNiagaraComponent * > SNiagaraDebuggerMeshCapture::GetSelectComponents(bool bFindFirstOnly=false) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393118)

<a id="sym-393131"></a>

## SNiagaraDebuggerMeshCapture::IsOutputLocationValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 42 · prototype

```
bool SNiagaraDebuggerMeshCapture::IsOutputLocationValid() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393119)

<a id="sym-393132"></a>

## SNiagaraDebuggerMeshCapture::CanCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 44 · prototype

```
bool SNiagaraDebuggerMeshCapture::CanCaptureSelected() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393120)

<a id="sym-393133"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 45 · prototype

```
void SNiagaraDebuggerMeshCapture::OnCaptureSelected()
```

[Разбор связанной реализации](symbols-0394.md#sym-393121)

<a id="sym-393134"></a>

## SNiagaraDebuggerMeshCapture::CanCaptureAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 47 · prototype

```
bool SNiagaraDebuggerMeshCapture::CanCaptureAll() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393123)

<a id="sym-393135"></a>

## SNiagaraDebuggerMeshCapture::OnCaptureAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerMeshCapture.h, строка 48 · prototype

```
void SNiagaraDebuggerMeshCapture::OnCaptureAll()
```

[Разбор связанной реализации](symbols-0394.md#sym-393124)

<a id="sym-393136"></a>

## SNiagaraDebuggerSpawn::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 21 · function

```
void SNiagaraDebuggerSpawn::Construct(const FArguments & InArgs)
```

AST · строки 21–57

```
23 Записывает в Debugger значение InArgs._Debugger
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.bHideSelectionTip значение true
31 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
32 Записывает в StructureViewArgs.bShowObjects значение true
33 Записывает в StructureViewArgs.bShowAssets значение true
34 Записывает в StructureViewArgs.bShowClasses значение true
35 Записывает в StructureViewArgs.bShowInterfaces значение true
37 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr);
40 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FNiagaraDebuggerSpawnData::StaticStruct(), reinterpret_cast<uint8*>(&SpawnData));
41 Вызывает StructureDetailsView->SetStructureData(StructOnScope)
43 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeToolbar() ] + SVerticalBox::Slot() .Padding(2.0) [ StructureDetailsView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-393137"></a>

## SNiagaraDebuggerSpawn::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 59 · function

```
TSharedRef<SWidget> SNiagaraDebuggerSpawn::MakeToolbar()
```

AST · строки 59–88

```
61 Объявляет — FToolBarBuilder ToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
62 Вызывает ToolbarBuilder.BeginSection("DebuggerSpawn")
64 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDebuggerSpawn::ExecuteSpawn), FCanExecuteAction::CreateSP(this, &SNiagaraDebuggerSpawn::CanExecuteSpawn)), NAME_None, LOCTEXT("SpawnSystems", "Spawn Systems"), LOCTEXT("SpawnSystemsTooltip", "Spawn the current systems.") )
71 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDebuggerSpawn::SpawnFromTextFile), FCanExecuteAction::CreateSP(this, &SNiagaraDebuggerSpawn::CanSpawnFromTextFile)), NAME_None, LOCTEXT("SpawnFromTextFile", "Spawn From Text File"), LOCTEXT("SpawnFromTextFileTooltip", "Select file should contain a list of systems that you wish to spawn.") )
78 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDebuggerSpawn::KillExisting)), NAME_None, LOCTEXT("KillExisting", "Kill Existing"), LOCTEXT("KillExistingTooltip", "Kill all existing systems we have debug spawned.") )
85 Вызывает ToolbarBuilder.EndSection()
87 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-393138"></a>

## SNiagaraDebuggerSpawn::CanExecuteSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 90 · function

```
bool SNiagaraDebuggerSpawn::CanExecuteSpawn() const
```

AST · строки 90–93

```
92 Возвращает Debugger.IsValid() && SpawnData.SystemsToSpawn.Num() && SystemsToSpwan.Num() == 0
```

<a id="sym-393139"></a>

## SNiagaraDebuggerSpawn::ExecuteSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 95 · function

```
void SNiagaraDebuggerSpawn::ExecuteSpawn()
```

AST · строки 95–110

```
97 Если (!CanExecuteSpawn())
99   Завершает вызов без значения
102 Объявляет — TArray<FString> SystemNames;
103 Вызывает SystemNames.Reserve(SpawnData.SystemsToSpawn.Num())
104 Перебор — for ( const TSoftObjectPtr<UNiagaraSystem>& SoftObject : SpawnData.SystemsToSpawn )
106   Вызывает SystemNames.Emplace(SoftObject.ToString())
109 Вызывает SpawnSystems(SystemNames)
```

<a id="sym-393140"></a>

## SNiagaraDebuggerSpawn::KillExisting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 112 · function

```
void SNiagaraDebuggerSpawn::KillExisting()
```

AST · строки 112–120

```
114 Если ( !Debugger.IsValid() )
116   Завершает вызов без значения
118 Вызывает Debugger->ExecConsoleCommand(TEXT("fx.Niagara.Debug.KillSpawned"), true)
119 Вызывает SystemsToSpwan.Empty()
```

<a id="sym-393141"></a>

## SNiagaraDebuggerSpawn::CanSpawnFromTextFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 122 · function

```
bool SNiagaraDebuggerSpawn::CanSpawnFromTextFile() const
```

AST · строки 122–125

```
124 Возвращает Debugger.IsValid() && SystemsToSpwan.Num() == 0
```

<a id="sym-393142"></a>

## SNiagaraDebuggerSpawn::SpawnFromTextFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 127 · function

```
void SNiagaraDebuggerSpawn::SpawnFromTextFile()
```

AST · строки 127–169

```
129 Если ( !CanSpawnFromTextFile() )
131   Завершает вызов без значения
134 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
135 Если (DesktopPlatform == nullptr)
137   Завершает вызов без значения
140 Объявляет — void* ParentWindowWindowHandle = nullptr;
142 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
143 Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
145   Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
149 Объявляет — FString DefaultFolder = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::PROJECT);
150 Объявляет — FString DefaultFilename;
151 Объявляет — FString FileTypes = TEXT("All Files (*.*)|*.*");
152 Объявляет — TArray<FString> OpenFilenames;
154 Если (!DesktopPlatform->OpenFileDialog(ParentWindowWindowHandle, TEXT("System List"), DefaultFolder, DefaultFilename, FileTypes, EFileDialogFlags::None, OpenFilenames))
156   Завершает вызов без значения
159 Если ( !OpenFilenames.Num() )
161   Завершает вызов без значения
164 Объявляет — TArray<FString> SystemNames;
165 Если ( FFileHelper::LoadFileToStringArray(SystemNames, *OpenFilenames[0]) )
167   Вызывает SpawnSystems(SystemNames)
```

<a id="sym-393143"></a>

## SNiagaraDebuggerSpawn::SpawnSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 171 · function

```
void SNiagaraDebuggerSpawn::SpawnSystems(TConstArrayView<FString> SystemNames)
```

AST · строки 171–193

```
173 Объявляет — TStringBuilder<512> ArgsBuilder;
174 Вызывает ArgsBuilder.Appendf(TEXT("AttachToPlayer=%d "), SpawnData.bAttachToPlayer)
175 Вызывает ArgsBuilder.Appendf(TEXT("AutoDestroy=%d "), SpawnData.bAutoDestroy)
176 Вызывает ArgsBuilder.Appendf(TEXT("AutoActivate=%d "), SpawnData.bAutoActivate)
177 Вызывает ArgsBuilder.Appendf(TEXT("PreCullCheck=%d "), SpawnData.bDoPreCullCheck)
178 Если (SpawnData.bWorldLocation)
180   Вызывает ArgsBuilder.Appendf(TEXT("Location=%f,%f,%f "), SpawnData.Location.X, SpawnData.Location.Y, SpawnData.Location.Z)
182 Иначе
184   Вызывает ArgsBuilder.Appendf(TEXT("LocationFromPlayer=%f,%f,%f "), SpawnData.Location.X, SpawnData.Location.Y, SpawnData.Location.Z)
187 Записывает в bSpawnAllAtOnce значение SpawnData.bSpawnAllAtOnce
188 Записывает в bKillBeforeSpawn значение SpawnData.bKillBeforeSpawn
189 Записывает в DelayBetweenSpawn значение SpawnData.TimeBetweenSpawns
190 Записывает в CurrentTimeBetweenSpawn значение DelayBetweenSpawn
191 Записывает в SpawnCommandArgs значение ArgsBuilder.ToString()
192 Записывает в SystemsToSpwan значение SystemNames
```

<a id="sym-393144"></a>

## SNiagaraDebuggerSpawn::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 195 · function

```
void SNiagaraDebuggerSpawn::Tick(float DeltaTime)
```

AST · строки 195–233

```
197 Если (SystemsToSpwan.Num() == 0 || !Debugger.IsValid())
199   Завершает вызов без значения
202 Если ( bSpawnAllAtOnce )
204   Если (bKillBeforeSpawn)
206     Вызывает Debugger->ExecConsoleCommand(TEXT("fx.Niagara.Debug.KillSpawned"), true)
208   Перебор — for ( const FString& SystemName : SystemsToSpwan )
210     Объявляет — FString Cmd = FString::Printf(TEXT("fx.Niagara.Debug.SpawnComponent %s %s"), *SystemsToSpwan[0], *SpawnCommandArgs);
211     Вызывает Debugger->ExecConsoleCommand(*Cmd, true)
213   Вызывает SystemsToSpwan.Empty()
215 Иначе
217   Обновляет CurrentTimeBetweenSpawn операцией += с DeltaTime
218   Цикл с условием — while ((CurrentTimeBetweenSpawn >= DelayBetweenSpawn) && SystemsToSpwan.Num())
220     Обновляет CurrentTimeBetweenSpawn операцией -= с DelayBetweenSpawn
222     Если (bKillBeforeSpawn)
224       Вызывает Debugger->ExecConsoleCommand(TEXT("fx.Niagara.Debug.KillSpawned"), true)
227     Объявляет — FString Cmd = FString::Printf(TEXT("fx.Niagara.Debug.SpawnComponent %s %s"), *SystemsToSpwan[0], *SpawnCommandArgs);
228     Вызывает Debugger->ExecConsoleCommand(*Cmd, true)
230     Вызывает SystemsToSpwan.RemoveAt(0)
```

<a id="sym-393145"></a>

## SNiagaraDebuggerSpawn::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 235 · function

```
bool SNiagaraDebuggerSpawn::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–238

```
237 Возвращает true
```

<a id="sym-393146"></a>

## SNiagaraDebuggerSpawn::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.cpp, строка 240 · function

```
TStatId SNiagaraDebuggerSpawn::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами SNiagaraDebuggerSpawn, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(SNiagaraDebuggerSpawn, STATGROUP_Tickables)
```

<a id="sym-393147"></a>

## SNiagaraDebuggerSpawn::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 63 · function

```
SNiagaraDebuggerSpawn::SLATE_BEGIN_ARGS(SNiagaraDebuggerSpawn)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-393148"></a>

## SNiagaraDebuggerSpawn::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 64 · prototype

```
SNiagaraDebuggerSpawn::SLATE_ARGUMENT(TSharedPtr<class FNiagaraDebugger>,Debugger)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393149"></a>

## SNiagaraDebuggerSpawn::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 67 · prototype

```
void SNiagaraDebuggerSpawn::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0394.md#sym-393136)

<a id="sym-393150"></a>

## SNiagaraDebuggerSpawn::MakeToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 69 · prototype

```
TSharedRef<SWidget> SNiagaraDebuggerSpawn::MakeToolbar()
```

[Разбор связанной реализации](symbols-0394.md#sym-393137)

<a id="sym-393151"></a>

## SNiagaraDebuggerSpawn::CanExecuteSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 71 · prototype

```
bool SNiagaraDebuggerSpawn::CanExecuteSpawn() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393138)

<a id="sym-393152"></a>

## SNiagaraDebuggerSpawn::ExecuteSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 72 · prototype

```
void SNiagaraDebuggerSpawn::ExecuteSpawn()
```

[Разбор связанной реализации](symbols-0394.md#sym-393139)

<a id="sym-393153"></a>

## SNiagaraDebuggerSpawn::KillExisting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 74 · prototype

```
void SNiagaraDebuggerSpawn::KillExisting()
```

[Разбор связанной реализации](symbols-0394.md#sym-393140)

<a id="sym-393154"></a>

## SNiagaraDebuggerSpawn::CanSpawnFromTextFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 76 · prototype

```
bool SNiagaraDebuggerSpawn::CanSpawnFromTextFile() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393141)

<a id="sym-393155"></a>

## SNiagaraDebuggerSpawn::SpawnFromTextFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 77 · prototype

```
void SNiagaraDebuggerSpawn::SpawnFromTextFile()
```

[Разбор связанной реализации](symbols-0394.md#sym-393142)

<a id="sym-393156"></a>

## SNiagaraDebuggerSpawn::SpawnSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 79 · prototype

```
void SNiagaraDebuggerSpawn::SpawnSystems(TConstArrayView<FString> SystemNames)
```

[Разбор связанной реализации](symbols-0394.md#sym-393143)

<a id="sym-393157"></a>

## SNiagaraDebuggerSpawn::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 81 · function

```
void SNiagaraDebuggerSpawn::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-393158"></a>

## SNiagaraDebuggerSpawn::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 84 · prototype

```
void SNiagaraDebuggerSpawn::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0394.md#sym-393144)

Комментарий исходника

```
FTickableEditorObject Impl
```

<a id="sym-393159"></a>

## SNiagaraDebuggerSpawn::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 85 · prototype

```
bool SNiagaraDebuggerSpawn::IsTickable() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393145)

<a id="sym-393160"></a>

## SNiagaraDebuggerSpawn::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebuggerSpawn.h, строка 86 · prototype

```
TStatId SNiagaraDebuggerSpawn::GetStatId() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393146)

<a id="sym-393161"></a>

## SNiagaraDistributionArrayEditorPrivate::GetEnumToolTipTextByValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 34 · function

```
FText SNiagaraDistributionArrayEditorPrivate::GetEnumToolTipTextByValue(TEnumType EnumValue)
```

AST · строки 34–39

```
36 Объявляет — const UEnum* Enum = StaticEnum<TEnumType>();
37 Объявляет — const int64 EnumIndex = Enum->GetIndexByValue(int64(EnumValue));
38 Возвращает Enum->GetToolTipTextByIndex(EnumIndex)
```

<a id="sym-393162"></a>

## SNiagaraDistributionArrayEditorPrivate::GetEnumMenuOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 41 · function

```
TSharedRef<SWidget> SNiagaraDistributionArrayEditorPrivate::GetEnumMenuOptions(const UEnum * Enum,TFunction<FExecuteAction (int64)> CreateAction)
```

AST · строки 41–64

```
43 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
44 Вызывает MenuBuilder.BeginSection("Actions")
46 Цикл — for (int64 iValue=0; iValue < Enum->GetMaxEnumValue(); ++iValue)
48   Если (Enum->IsValidEnumValue(iValue) == false)
50     Переходит к следующей итерации — continue;
53   Объявляет — const int64 iIndex = Enum->GetIndexByValue(iValue);
55   Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByIndex(iIndex), Enum->GetToolTipTextByIndex(iIndex), FSlateIcon(), FUIAction(CreateAction(iValue)) )
62 Вызывает MenuBuilder.EndSection()
63 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393163"></a>

## SNiagaraDistributionArrayEditorPrivate::GetArrayNum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 66 · function

```
int32 SNiagaraDistributionArrayEditorPrivate::GetArrayNum(const TSharedPtr<INiagaraDistributionAdapter> & Distribution)
```

AST · строки 66–69

```
68 Возвращает Distribution ? Distribution->GetArrayValues().Num() / Distribution->GetNumChannels() : 0
```

<a id="sym-393164"></a>

## SNiagaraDistributionArrayEditorPrivate::GetArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 71 · function

```
TArray<float> SNiagaraDistributionArrayEditorPrivate::GetArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 Index)
```

AST · строки 71–87

```
73 Объявляет — TArray<float> Value;
74 Если (Distribution && Index >= 0 && Index < GetArrayNum(Distribution))
76   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
77   Вызывает Value.AddDefaulted(NumChannels)
79   Объявляет — const int32 ArrayOffset = NumChannels * Index;
80   Объявляет — TConstArrayView<float> ArrayData = Distribution->GetArrayValues();
81   Цикл — for (int32 i = 0; i < NumChannels; ++i)
83     Записывает в Value[i] значение ArrayData[ArrayOffset + i]
86 Возвращает Value
```

<a id="sym-393165"></a>

## SNiagaraDistributionArrayEditorPrivate::SetArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 89 · function

```
void SNiagaraDistributionArrayEditorPrivate::SetArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 Index,TConstArrayView<float> Value)
```

AST · строки 89–104

```
91 Если (Distribution && Index >= 0 && Index < GetArrayNum(Distribution))
93   Объявляет — TArray<float> ArrayData(Distribution->GetArrayValues());
95   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
96   Объявляет — const int32 ArrayOffset = NumChannels * Index;
97   Цикл — for (int32 i = 0; i < NumChannels; ++i)
99     Записывает в ArrayData[ArrayOffset + i] значение Value[i]
102   Вызывает Distribution->SetArrayValues(ArrayData)
```

<a id="sym-393166"></a>

## SNiagaraDistributionArrayEditorPrivate::SwapArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 106 · function

```
void SNiagaraDistributionArrayEditorPrivate::SwapArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 IndexA,int32 IndexB)
```

AST · строки 106–122

```
108 Если (Distribution && IndexA >= 0 && IndexA < GetArrayNum(Distribution) && IndexB >= 0 && IndexB < GetArrayNum(Distribution))
110   Объявляет — TArray<float> ArrayData(Distribution->GetArrayValues());
112   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
113   Объявляет — const int32 ArrayOffsetA = NumChannels * IndexA;
114   Объявляет — const int32 ArrayOffsetB = NumChannels * IndexB;
115   Цикл — for (int32 i = 0; i < NumChannels; ++i)
117     Вызывает Swap(ArrayData[ArrayOffsetA + i], ArrayData[ArrayOffsetB + i])
120   Вызывает Distribution->SetArrayValues(ArrayData)
```

<a id="sym-393167"></a>

## SNiagaraDistributionArrayEditorPrivate::InsertArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 124 · function

```
void SNiagaraDistributionArrayEditorPrivate::InsertArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 Index)
```

AST · строки 124–149

```
126 Если (Distribution && Index >= 0 && Index <= GetArrayNum(Distribution))
128   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
129   Объявляет — const int32 ArrayOffset = NumChannels * Index;
131   Объявляет — TArray<float> ArrayData(Distribution->GetArrayValues());
132   Если (ArrayOffset == ArrayData.Num())
134     Цикл — for (int32 i = 0; i < NumChannels; ++i)
136       Вызывает ArrayData.Emplace(1.0f)
139   Иначе
141     Цикл — for (int32 i = 0; i < NumChannels; ++i)
143       Вызывает ArrayData.Insert(1.0f, ArrayOffset)
147   Вызывает Distribution->SetArrayValues(ArrayData)
```

<a id="sym-393168"></a>

## SNiagaraDistributionArrayEditorPrivate::DuplicateArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 151 · function

```
void SNiagaraDistributionArrayEditorPrivate::DuplicateArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 Index)
```

AST · строки 151–169

```
153 Если (Distribution && Index >= 0 && Index < GetArrayNum(Distribution))
155   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
156   Объявляет — const int32 ArrayOffset = NumChannels * Index;
158   Объявляет — TArray<float> ElementToDuplicate = GetArrayElement(Distribution, Index);
160   Объявляет — TArray<float> ArrayData(Distribution->GetArrayValues());
161   Вызывает ArrayData.InsertZeroed(ArrayOffset, NumChannels)
162   Цикл — for (int32 i = 0; i < NumChannels; ++i)
164     Записывает в ArrayData[ArrayOffset + i] значение ElementToDuplicate[i]
167   Вызывает Distribution->SetArrayValues(ArrayData)
```

<a id="sym-393169"></a>

## SNiagaraDistributionArrayEditorPrivate::RemoveArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 171 · function

```
void SNiagaraDistributionArrayEditorPrivate::RemoveArrayElement(const TSharedPtr<INiagaraDistributionAdapter> & Distribution,int32 Index)
```

AST · строки 171–183

```
173 Если (Distribution && Index >= 0 && Index < GetArrayNum(Distribution))
175   Объявляет — const int32 NumChannels = Distribution->GetNumChannels();
176   Объявляет — const int32 ArrayOffset = NumChannels * Index;
178   Объявляет — TArray<float> ArrayData(Distribution->GetArrayValues());
179   Вызывает ArrayData.RemoveAt(ArrayOffset, NumChannels)
181   Вызывает Distribution->SetArrayValues(ArrayData)
```

<a id="sym-393170"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 188 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_BEGIN_ARGS(SArrayButton)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-393171"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 189 · prototype

```
SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ARGUMENT(FText,ToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393172"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ARGUMENT_DEFAULT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 191 · prototype

```
SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ARGUMENT_DEFAULT(bool,IsFocusable)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-393173"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 192 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayButton::SLATE_ATTRIBUTE(bool,IsEnabled)
```

Границы Ctags · строки 192–221

```
198 Записывает в OnClickedDelegate значение InArgs._OnClicked
199 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(InArgs._ToolTip) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SArrayButton::OnClicked) .ContentPadding(0.0f) .IsFocusable(InArgs._IsFocusable) .IsEnabled(InArgs._IsEnabled) [ SNew( SImage ) .Image( InArgs._Image ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-393174"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayButton::OnClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 223 · function

```
FReply SNiagaraDistributionArrayEditorPrivate::SArrayButton::OnClicked() const
```

AST · строки 223–227

```
225 Вызывает OnClickedDelegate.ExecuteIfBound()
226 Возвращает FReply::Handled()
```

<a id="sym-393175"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 235 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_BEGIN_ARGS(SArrayToggleButton)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-393176"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 236 · prototype

```
SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ARGUMENT(FText,ToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393177"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ARGUMENT_DEFAULT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 238 · prototype

```
SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ARGUMENT_DEFAULT(bool,IsFocusable)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-393178"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 239 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::SLATE_ATTRIBUTE(bool,IsEnabled)
```

Границы Ctags · строки 239–268

```
245 Записывает в OnClickedDelegate значение InArgs._OnClicked
246 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(InArgs._ToolTip) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) .OnClicked(this, &SArrayToggleButton::OnClicked) .ContentPadding(0.0f) .IsFocusable(InArgs._IsFocusable) .IsEnabled(InArgs._IsEnabled) [ SNew( SImage ) .Image( InArgs._Image ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-393179"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::OnClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 270 · function

```
FReply SNiagaraDistributionArrayEditorPrivate::SArrayToggleButton::OnClicked() const
```

AST · строки 270–274

```
272 Вызывает OnClickedDelegate.ExecuteIfBound()
273 Возвращает FReply::Handled()
```

<a id="sym-393180"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 282 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::SLATE_BEGIN_ARGS(SArrayEntryWidget)
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-393181"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 283 · function

```
SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::SLATE_ARGUMENT(TSharedPtr<INiagaraDistributionAdapter>,DistributionAdapter)
```

Границы Ctags · строки 283–393

```
290 Записывает в DistributionAdapter значение InArgs._DistributionAdapter
291 Записывает в RowIndexPtr значение InArgs._RowIndexPtr
292 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
294 Вызывает STableRow::Construct( STableRow<TSharedPtr<int32>>::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow") , InOwnerTableView )
300 Если (DistributionAdapter.IsValid() && RowIndexPtr.IsValid())
302   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
303   Объявляет — const FNiagaraTypeDefinition TypeDef = DistributionAdapter->GetExpressionTypeDef();
304   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(TypeDef);
305   Если (TypeEditorUtilities.IsValid())
307     Вызывает DistributionAdapter->OnDistributionValueChanged().AddSP(this, &SArrayEntryWidget::OnExternalChange)
309     Записывает в ElementData значение GetArrayElement(DistributionAdapter, *RowIndexPtr)
311     Записывает в ValueStructOnScope значение MakeShared<FStructOnScope>(TypeDef.GetStruct(), reinterpret_cast<uint8*>(ElementData.GetData()))
313     Объявляет — FNiagaraInputParameterCustomization CustomizationOptions;
314     Записывает в CustomizationOptions.bBroadcastValueChangesOnCommitOnly значение true
315     Записывает в ValueParameterEditor значение TypeEditorUtilities->CreateParameterEditor(TypeDef, EUnit::Unspecified, CustomizationOptions)
316     Вызывает ValueParameterEditor->UpdateInternalValueFromStruct(ValueStructOnScope.ToSharedRef())
317     Вызывает ValueParameterEditor->SetOnValueChanged( SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &SArrayEntryWidget::OnValueChanged) )
321     Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() . AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() . AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 5, 0)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("ArrayEntryFormat", "[{0}]"), FText::AsNumber(*RowIndexPtr))) ] ] + SHorizontalBox::Slot() . FillWidth(1.0f) [ ValueParameterEditor.ToSharedRef() ] + SHorizontalBox::Slot() . AutoWidth() [ SNew(SNiagaraDistributionArrayEditorPrivate::SArrayButton) .Image(FAppStyle::GetBrush(TEXT("Icons.ArrowUp"))) .ToolTip(LOCTEXT("MoveElementUp", "Move this element up one")) .IsEnabled(this, &SArrayEntryWidget::CanMoveElementUp) .OnClicked(this, &SArrayEntryWidget::MoveElementUp) ] + SHorizontalBox::Slot() . AutoWidth() [ SNew(SNiagaraDistributionArrayEditorPrivate::SArrayButton) .Image(FAppStyle::GetBrush(TEXT("Icons.ArrowDown"))) .ToolTip(LOCTEXT("MoveElementDown", "Move this element down one")) .IsEnabled(this, &SArrayEntryWidget::CanMoveElementDown) .OnClicked(this, &SArrayEntryWidget::MoveElementDown) ] //+ SHorizontalBox::Slot() //. AutoWidth() //[ //SNew(SNiagaraDistributionArrayEditorPrivate::SArrayButton) //.Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) //.ToolTip(LOCTEXT("InsertElement", "Inset a new element above this one")) //.OnClicked(this, &SArrayEntryWidget::InsertElementAbove) //] //+ SHorizontalBox::Slot() //.AutoWidth() //[ // SNew(SNiagaraDistributionArrayEditorPrivate::SArrayButton) // .Image(FAppStyle::GetBrush(TEXT("Icons.Minus"))) // .ToolTip(LOCTEXT("RemoveElement", "Remove this element")) // .OnClicked(this, &SArrayEntryWidget::RemoveElement) //] + SHorizontalBox::Slot() . AutoWidth() [ PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton( FExecuteAction::CreateSP(this, &SArrayEntryWidget::InsertElementAbove), FExecuteAction::CreateSP(this, &SArrayEntryWidget::RemoveElement), FExecuteAction::CreateSP(this, &SArrayEntryWidget::DuplicateElementAbove) ) ] ] ]
```

<a id="sym-393182"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::CanMoveElementUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 395 · function

```
bool SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::CanMoveElementUp() const
```

AST · строки 395–398

```
397 Возвращает RowIndexPtr && *RowIndexPtr > 0
```

<a id="sym-393183"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::CanMoveElementDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 400 · function

```
bool SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::CanMoveElementDown() const
```

AST · строки 400–403

```
402 Возвращает RowIndexPtr && *RowIndexPtr < GetArrayNum(DistributionAdapter) - 1
```

<a id="sym-393184"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::MoveElementUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 405 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::MoveElementUp()
```

AST · строки 405–410

```
407 Объявляет — const int32 Index = *RowIndexPtr;
408 Вызывает SwapArrayElement(DistributionAdapter, Index, Index - 1)
409 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-393185"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::MoveElementDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 412 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::MoveElementDown()
```

AST · строки 412–417

```
414 Объявляет — const int32 Index = *RowIndexPtr;
415 Вызывает SwapArrayElement(DistributionAdapter, Index, Index + 1)
416 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-393186"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::InsertElementAbove

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 419 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::InsertElementAbove()
```

AST · строки 419–424

```
421 Объявляет — const int32 Index = *RowIndexPtr;
422 Вызывает InsertArrayElement(DistributionAdapter, Index)
423 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-393187"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::DuplicateElementAbove

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 426 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::DuplicateElementAbove()
```

AST · строки 426–431

```
428 Объявляет — const int32 Index = *RowIndexPtr;
429 Вызывает DuplicateArrayElement(DistributionAdapter, Index)
430 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-393188"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::RemoveElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 433 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::RemoveElement()
```

AST · строки 433–438

```
435 Объявляет — const int32 Index = *RowIndexPtr;
436 Вызывает RemoveArrayElement(DistributionAdapter, Index)
437 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-393189"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 440 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::OnValueChanged() const
```

AST · строки 440–444

```
442 Вызывает ValueParameterEditor->UpdateStructFromInternalValue(ValueStructOnScope.ToSharedRef())
443 Вызывает SetArrayElement(DistributionAdapter, *RowIndexPtr, ElementData)
```

<a id="sym-393190"></a>

## SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::OnExternalChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 446 · function

```
void SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget::OnExternalChange()
```

AST · строки 446–460

```
448 Если (*RowIndexPtr >= GetArrayNum(DistributionAdapter))
451   Завершает вызов без значения
454 Объявляет — TArray<float> NewElementData = GetArrayElement(DistributionAdapter, *RowIndexPtr);
455 Цикл — for (int32 i = 0; i < ElementData.Num(); ++i)
457   Записывает в ElementData[i] значение NewElementData[i]
459 Вызывает ValueParameterEditor->UpdateInternalValueFromStruct(ValueStructOnScope.ToSharedRef())
```

<a id="sym-393191"></a>

## SNiagaraDistributionArrayEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 472 · function

```
void SNiagaraDistributionArrayEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 472–632

```
474 Записывает в DistributionAdapter значение InDistributionAdapter
476 Вызывает RefreshRows()
478 Вызывает SAssignNew(ArrayListViewWidget, SListView<TSharedPtr<int32>>) .ListItemsSource(&ArrayEntryItems) .OnGenerateRow(this, &SNiagaraDistributionArrayEditor::MakeArrayEntryWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .ScrollbarVisibility(EVisibility::Collapsed)
487 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
489 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
490 Вызывает ToolBarBuilder.SetIsFocusable(false)
491 Вызывает ToolBarBuilder.BeginSection("Array")
493 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::AddArrayElement)), NAME_None, FText(), LOCTEXT("AddElementToEnd", "Add a new element to the end of the array"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.PlusCircle"), EUserInterfaceActionType::Button )
502 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::RemoveAllArrayElements)), NAME_None, FText(), LOCTEXT("DeleteAllElements", "Delete all elements in the array"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), EUserInterfaceActionType::Button )
511 Вызывает ToolBarBuilder.EndSection()
514 Объявляет — TSharedRef<SGridPanel> GridPanel = SNew(SGridPanel);
515 Объявляет — int32 GridPanelY = 0;
517 Если (DistributionAdapter->AllowLookupValueMode())
519   Операция — GridPanel->AddSlot(0, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LookupValueMode", "Lookup Value: ")) ]
528   Операция — GridPanel->AddSlot(1, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SNiagaraDistributionLookupValueWidget, DistributionAdapter) .ShowValueOnly(true) ]
535   Операция — ++GridPanelY
538 Если (DistributionAdapter->AllowInterpolationMode())
540   Операция — GridPanel->AddSlot(0, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("InterpolationMode", "Interpolation: ")) ]
549   Операция — GridPanel->AddSlot(1, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions) .ContentPadding(1) //-TODO:.ToolTip(this, &SNiagaraDistributionArrayEditor::GetInterpolationModeToolTip) .ButtonContent() [ SNew(STextBlock) .Text(this, &SNiagaraDistributionArrayEditor::GetInterpolationModeText) ] ]
563   Операция — ++GridPanelY
566 Если (DistributionAdapter->AllowAddressMode())
568   Операция — GridPanel->AddSlot(0, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddessMode", "Address Mode: ")) ]
577   Операция — GridPanel->AddSlot(1, GridPanelY) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &SNiagaraDistributionArrayEditor::OnGetAddressModeOptions) .ContentPadding(1) //-TODO:.ToolTip(this, &SNiagaraDistributionArrayEditor::GetAddressModeToolTip) .ButtonContent() [ SNew(STextBlock) .Text(this, &SNiagaraDistributionArrayEditor::GetAddressModeText) ] ]
591   Операция — ++GridPanelY
594 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() . AutoHeight() [ GridPanel ] ////////////////////////////////////////////////////// + SVerticalBox::Slot() . AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() . AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0,0,5,0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SNiagaraDistributionArrayEditor::GetArrayHeaderText) ] ] + SHorizontalBox::Slot() .AutoWidth() [ ToolBarBuilder.MakeWidget() ] ] + SVerticalBox::Slot() . AutoHeight() [ ArrayListViewWidget.ToSharedRef() ] ]
```

<a id="sym-393192"></a>

## SNiagaraDistributionArrayEditor::GetArrayNum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 634 · function

```
int32 SNiagaraDistributionArrayEditor::GetArrayNum() const
```

Возвращает результат SNiagaraDistributionArrayEditorPrivate::GetArrayNum с аргументами DistributionAdapter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает SNiagaraDistributionArrayEditorPrivate::GetArrayNum(DistributionAdapter)
```

<a id="sym-393193"></a>

## SNiagaraDistributionArrayEditor::GetArrayHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 639 · function

```
FText SNiagaraDistributionArrayEditor::GetArrayHeaderText() const
```

AST · строки 639–643

```
641 Объявляет — const int32 NumElements = GetArrayNum();
642 Возвращает FText::Format(NumElements > 1 ? LOCTEXT("NumArrayElements", "{0} array elements") : LOCTEXT("NumArrayElement", "{0} array element"), FText::AsNumber(NumElements))
```

<a id="sym-393194"></a>

## SNiagaraDistributionArrayEditor::AddArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 645 · function

```
void SNiagaraDistributionArrayEditor::AddArrayElement()
```

AST · строки 645–657

```
647 Объявляет — const int32 NumEntries = SNiagaraDistributionArrayEditorPrivate::GetArrayNum(DistributionAdapter);
648 Если (NumEntries == 0)
650   Вызывает SNiagaraDistributionArrayEditorPrivate::InsertArrayElement(DistributionAdapter, 0)
652 Иначе
654   Вызывает SNiagaraDistributionArrayEditorPrivate::DuplicateArrayElement(DistributionAdapter, NumEntries - 1)
656 Вызывает RefreshRows()
```

<a id="sym-393195"></a>

## SNiagaraDistributionArrayEditor::RemoveAllArrayElements

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 659 · function

```
void SNiagaraDistributionArrayEditor::RemoveAllArrayElements()
```

AST · строки 659–664

```
661 Вызывает DistributionAdapter->SetArrayValues({})
663 Вызывает RefreshRows()
```

<a id="sym-393196"></a>

## SNiagaraDistributionArrayEditor::SetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 666 · function

```
void SNiagaraDistributionArrayEditor::SetInterpolationMode(ENiagaraDistributionInterpolationMode Mode)
```

Передаёт управление DistributionAdapter->SetInterpolationMode с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает DistributionAdapter->SetInterpolationMode(Mode)
```

<a id="sym-393197"></a>

## SNiagaraDistributionArrayEditor::GetInterpolationModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 671 · function

```
FText SNiagaraDistributionArrayEditor::GetInterpolationModeText() const
```

AST · строки 671–674

```
673 Возвращает UEnum::GetDisplayValueAsText(DistributionAdapter->GetInterpolationMode())
```

<a id="sym-393198"></a>

## SNiagaraDistributionArrayEditor::GetInterpolationModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 676 · function

```
FText SNiagaraDistributionArrayEditor::GetInterpolationModeToolTip() const
```

AST · строки 676–679

```
678 Возвращает SNiagaraDistributionArrayEditorPrivate::GetEnumToolTipTextByValue(DistributionAdapter->GetInterpolationMode())
```

<a id="sym-393199"></a>

## SNiagaraDistributionArrayEditor::SetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 681 · function

```
void SNiagaraDistributionArrayEditor::SetAddressMode(ENiagaraDistributionAddressMode Mode)
```

Передаёт управление DistributionAdapter->SetAddressMode с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает DistributionAdapter->SetAddressMode(Mode)
```

<a id="sym-393200"></a>

## SNiagaraDistributionArrayEditor::GetAddressModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 686 · function

```
FText SNiagaraDistributionArrayEditor::GetAddressModeText() const
```

AST · строки 686–689

```
688 Возвращает UEnum::GetDisplayValueAsText(DistributionAdapter->GetAddressMode())
```

<a id="sym-393201"></a>

## SNiagaraDistributionArrayEditor::GetAddressModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 691 · function

```
FText SNiagaraDistributionArrayEditor::GetAddressModeToolTip() const
```

AST · строки 691–694

```
693 Возвращает SNiagaraDistributionArrayEditorPrivate::GetEnumToolTipTextByValue(DistributionAdapter->GetAddressMode())
```

<a id="sym-393202"></a>

## SNiagaraDistributionArrayEditor::RefreshRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 696 · function

```
void SNiagaraDistributionArrayEditor::RefreshRows()
```

AST · строки 696–714

```
698 Объявляет — const int32 NumElements = GetArrayNum();
699 Если (ArrayEntryItems.Num() > NumElements)
701   Вызывает ArrayEntryItems.SetNum(NumElements)
703 Иначе
705   Цикл с условием — while (ArrayEntryItems.Num() < NumElements)
707     Вызывает ArrayEntryItems.Emplace(MakeShared<int32>(ArrayEntryItems.Num()))
710 Если (ArrayListViewWidget.IsValid())
712   Вызывает ArrayListViewWidget->RequestListRefresh()
```

<a id="sym-393203"></a>

## SNiagaraDistributionArrayEditor::MakeArrayEntryWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 716 · function

```
TSharedRef<ITableRow> SNiagaraDistributionArrayEditor::MakeArrayEntryWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 716–724

```
718 Возвращает SNew(SNiagaraDistributionArrayEditorPrivate::SArrayEntryWidget, OwnerTable) .DistributionAdapter(DistributionAdapter) .RowIndexPtr(RowIndexPtr) .OnValueChanged(this, &SNiagaraDistributionArrayEditor::RefreshRows)
```

<a id="sym-393204"></a>

## SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 726 · function

```
TSharedRef<SWidget> SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions()
```

AST · строки 726–735

```
728 Возвращает SNiagaraDistributionArrayEditorPrivate::GetEnumMenuOptions( StaticEnum<ENiagaraDistributionInterpolationMode>(), [&](int64 iValue) { return FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::SetInterpolationMode, ENiagaraDistributionInterpolationMode(iValue)); } )
```

<a id="sym-393205"></a>

## SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions::__anonc5fb6cfb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 731 · function

```
SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions::__anonc5fb6cfb0102(int64 iValue)
```

Лямбда AST · строки 731–733

```
730 Захват лямбды — [&]
732 Возвращает FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::SetInterpolationMode, ENiagaraDistributionInterpolationMode(iValue))
```

<a id="sym-393206"></a>

## SNiagaraDistributionArrayEditor::OnGetAddressModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 737 · function

```
TSharedRef<SWidget> SNiagaraDistributionArrayEditor::OnGetAddressModeOptions()
```

AST · строки 737–746

```
739 Возвращает SNiagaraDistributionArrayEditorPrivate::GetEnumMenuOptions( StaticEnum<ENiagaraDistributionAddressMode>(), [&](int64 iValue) { return FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::SetAddressMode, ENiagaraDistributionAddressMode(iValue)); } )
```

<a id="sym-393207"></a>

## SNiagaraDistributionArrayEditor::OnGetAddressModeOptions::__anonc5fb6cfb0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.cpp, строка 742 · function

```
SNiagaraDistributionArrayEditor::OnGetAddressModeOptions::__anonc5fb6cfb0202(int64 iValue)
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — [&]
743 Возвращает FExecuteAction::CreateSP(this, &SNiagaraDistributionArrayEditor::SetAddressMode, ENiagaraDistributionAddressMode(iValue))
```

<a id="sym-393208"></a>

## SNiagaraDistributionArrayEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 37 · function

```
SNiagaraDistributionArrayEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionArrayEditor)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-393209"></a>

## SNiagaraDistributionArrayEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 38 · prototype

```
SNiagaraDistributionArrayEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393210"></a>

## SNiagaraDistributionArrayEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 40 · prototype

```
void SNiagaraDistributionArrayEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393191)

<a id="sym-393211"></a>

## SNiagaraDistributionArrayEditor::GetArrayNum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 43 · prototype

```
int32 SNiagaraDistributionArrayEditor::GetArrayNum() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393192)

<a id="sym-393212"></a>

## SNiagaraDistributionArrayEditor::GetArrayHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 44 · prototype

```
FText SNiagaraDistributionArrayEditor::GetArrayHeaderText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393193)

<a id="sym-393213"></a>

## SNiagaraDistributionArrayEditor::AddArrayElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 46 · prototype

```
void SNiagaraDistributionArrayEditor::AddArrayElement()
```

[Разбор связанной реализации](symbols-0394.md#sym-393194)

<a id="sym-393214"></a>

## SNiagaraDistributionArrayEditor::RemoveAllArrayElements

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 47 · prototype

```
void SNiagaraDistributionArrayEditor::RemoveAllArrayElements()
```

[Разбор связанной реализации](symbols-0394.md#sym-393195)

<a id="sym-393215"></a>

## SNiagaraDistributionArrayEditor::RefreshRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 49 · prototype

```
void SNiagaraDistributionArrayEditor::RefreshRows()
```

[Разбор связанной реализации](symbols-0394.md#sym-393202)

<a id="sym-393216"></a>

## SNiagaraDistributionArrayEditor::MakeArrayEntryWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 51 · prototype

```
TSharedRef<ITableRow> SNiagaraDistributionArrayEditor::MakeArrayEntryWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0394.md#sym-393203)

<a id="sym-393217"></a>

## SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 53 · prototype

```
TSharedRef<SWidget> SNiagaraDistributionArrayEditor::OnGetInterpolationModeOptions()
```

[Разбор связанной реализации](symbols-0394.md#sym-393204)

<a id="sym-393218"></a>

## SNiagaraDistributionArrayEditor::OnGetAddressModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 54 · prototype

```
TSharedRef<SWidget> SNiagaraDistributionArrayEditor::OnGetAddressModeOptions()
```

[Разбор связанной реализации](symbols-0394.md#sym-393206)

<a id="sym-393219"></a>

## SNiagaraDistributionArrayEditor::SetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 56 · prototype

```
void SNiagaraDistributionArrayEditor::SetInterpolationMode(ENiagaraDistributionInterpolationMode Mode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393196)

<a id="sym-393220"></a>

## SNiagaraDistributionArrayEditor::GetInterpolationModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 57 · prototype

```
FText SNiagaraDistributionArrayEditor::GetInterpolationModeText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393197)

<a id="sym-393221"></a>

## SNiagaraDistributionArrayEditor::GetInterpolationModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 58 · prototype

```
FText SNiagaraDistributionArrayEditor::GetInterpolationModeToolTip() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393198)

<a id="sym-393222"></a>

## SNiagaraDistributionArrayEditor::SetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 60 · prototype

```
void SNiagaraDistributionArrayEditor::SetAddressMode(ENiagaraDistributionAddressMode Mode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393199)

<a id="sym-393223"></a>

## SNiagaraDistributionArrayEditor::GetAddressModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 61 · prototype

```
FText SNiagaraDistributionArrayEditor::GetAddressModeText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393200)

<a id="sym-393224"></a>

## SNiagaraDistributionArrayEditor::GetAddressModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionArrayEditor.h, строка 62 · prototype

```
FText SNiagaraDistributionArrayEditor::GetAddressModeToolTip() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393201)

<a id="sym-393225"></a>

## SNiagaraCompactCurveView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 19 · function

```
SNiagaraCompactCurveView::SLATE_BEGIN_ARGS(SNiagaraCompactCurveView)
```

AST · строки 19–24

```
20 Инициализирует — : _Width(20) , _Height(20) , _CurveColor(FSlateColor(EStyleColor::White)) , _CurveStateSerialNumber(0)
24 Пустое тело функции.
```

<a id="sym-393226"></a>

## SNiagaraCompactCurveView::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 25 · function

```
SNiagaraCompactCurveView::SLATE_ARGUMENT(float,Width)
```

Границы Ctags · строки 25–43

```
34 Записывает в Width значение InArgs._Width
35 Записывает в Height значение InArgs._Height
36 Записывает в CurveColor значение InArgs._CurveColor
37 Записывает в SelectedKeyHandle значение InArgs._SelectedKeyHandle
38 Записывает в CurveStateSerialNumber значение InArgs._CurveStateSerialNumber
39 Записывает в CurveToDisplay значение InCurveToDisplay
41 Записывает в KeyColor значение FSlateColor(EStyleColor::AccentGray)
42 Записывает в SelectedKeyColor значение FSlateColor(EStyleColor::Select)
```

<a id="sym-393227"></a>

## SNiagaraCompactCurveView::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 45 · function

```
int32 SNiagaraCompactCurveView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 45–70

```
47 Объявляет — FKeyHandle NewSelectedKeyHandle = SelectedKeyHandle.Get();
48 Объявляет — int32 NewCurveStateSerialNumber = CurveStateSerialNumber.Get(0);
50 Если (CurveStateSerialNumberCache != NewCurveStateSerialNumber || AllottedGeometryCache != AllottedGeometry)
52   Записывает в SelectedKeyHandleCache значение NewSelectedKeyHandle
53   Записывает в CurveStateSerialNumberCache значение NewCurveStateSerialNumber
54   Записывает в AllottedGeometryCache значение AllottedGeometry
55   Вызывает CacheLines(AllottedGeometry.Size.X, AllottedGeometry.Size.Y, true, true, true)
57 Иначе
57   Если (SelectedKeyHandleCache != NewSelectedKeyHandle)
59     Записывает в SelectedKeyHandleCache значение NewSelectedKeyHandle
60     Вызывает CacheLines(AllottedGeometry.Size.X, AllottedGeometry.Size.Y, false, false, true)
63 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), CurvePointsCache, ESlateDrawEffect::None, CurveColor.GetColor(InWidgetStyle), true, 2.0f)
64 Перебор — for (const TArray<FVector2D>& KeyLinePoints : KeyLinesCache)
66   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), KeyLinePoints, ESlateDrawEffect::None, KeyColor.GetColor(InWidgetStyle), true, 2.0f)
68 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), SelectedKeyLineCache, ESlateDrawEffect::None, SelectedKeyColor.GetColor(InWidgetStyle), true, 3.0f)
69 Возвращает LayerId
```

<a id="sym-393228"></a>

## SNiagaraCompactCurveView::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 72 · function

```
FVector2D SNiagaraCompactCurveView::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами Width, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FVector2D(Width, Height)
```

<a id="sym-393229"></a>

## SNiagaraCompactCurveView::CacheLines

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 78 · function

```
void SNiagaraCompactCurveView::CacheLines(float InWidth,float InHeight,bool bCacheCurve,bool bCacheKeys,bool bCacheSelectedKey) const
```

AST · строки 78–140

```
80 Если (CurveToDisplay == nullptr)
82   Завершает вызов без значения
85 Объявляет — float TimeMin;
86 Объявляет — float TimeMax;
87 Объявляет — float ValueMin;
88 Объявляет — float ValueMax;
89 Вызывает CurveToDisplay->GetTimeRange(TimeMin, TimeMax)
90 Вызывает CurveToDisplay->GetValueRange(ValueMin, ValueMax)
92 Объявляет — float TimeRange = TimeMax != TimeMin ? TimeMax - TimeMin : 1;
93 Объявляет — float ValueRange = ValueMax != ValueMin ? ValueMax - ValueMin : 1;
95 Если (bCacheCurve)
97   Вызывает CurvePointsCache.Empty()
98   Объявляет — int32 Points = CurveToDisplay->GetNumKeys() * 20;
99   Объявляет — float TimeIncrement = TimeRange / (Points - 1);
100   Цикл — for (int32 i = 0; i < Points; i++)
102     Объявляет — float Time = TimeMin + i * TimeIncrement;
103     Объявляет — float Value = CurveToDisplay->Eval(Time);
105     Объявляет — float NormalizedX = (Time - TimeMin) / TimeRange;
106     Объявляет — float NormalizedY = (Value - ValueMin) / ValueRange;
107     Вызывает CurvePointsCache.Add(FVector2D(NormalizedX * InWidth, (1 - NormalizedY) * InHeight))
111 Если (bCacheKeys)
113   Вызывает KeyLinesCache.Empty()
114   Цикл — for (auto KeyIterator(CurveToDisplay->GetKeyIterator()); KeyIterator; ++KeyIterator)
116     Объявляет — const FRichCurveKey& Key = *KeyIterator;
117     Объявляет — TArray<FVector2D>& KeyLinePoints = KeyLinesCache.AddDefaulted_GetRef();
119     Объявляет — float NormalizedX = (Key.Time - TimeMin) / TimeRange;
120     Вызывает KeyLinePoints.Add(FVector2D(NormalizedX * InWidth, 0))
121     Вызывает KeyLinePoints.Add(FVector2D(NormalizedX * InWidth, InHeight))
125 Если (bCacheSelectedKey)
127   Вызывает SelectedKeyLineCache.Empty()
128   Цикл — for (auto KeyHandleIterator(CurveToDisplay->GetKeyHandleIterator()); KeyHandleIterator; ++KeyHandleIterator)
130     Если (*KeyHandleIterator == SelectedKeyHandleCache)
132       Объявляет — const FRichCurveKey& SelectedKey = CurveToDisplay->GetKey(SelectedKeyHandleCache);
133       Объявляет — float NormalizedX = (SelectedKey.Time - TimeMin) / TimeRange;
134       Вызывает SelectedKeyLineCache.Add(FVector2D(NormalizedX * InWidth, 0))
135       Вызывает SelectedKeyLineCache.Add(FVector2D(NormalizedX * InWidth, InHeight))
136       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-393230"></a>

## SNiagaraCompactCurveKeyHandle::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 160 · prototype

```
SNiagaraCompactCurveKeyHandle::DECLARE_DELEGATE_OneParam(FOnMoved,float)
```

Явное объявление · строки 160–160

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMoved,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-393231"></a>

## SNiagaraCompactCurveKeyHandle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 162 · function

```
SNiagaraCompactCurveKeyHandle::SLATE_BEGIN_ARGS(SNiagaraCompactCurveKeyHandle)
```

AST · строки 162–164

```
163 Инициализирует — : _Size(10, 10)
164 Пустое тело функции.
```

<a id="sym-393232"></a>

## SNiagaraCompactCurveKeyHandle::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 165 · function

```
SNiagaraCompactCurveKeyHandle::SLATE_ARGUMENT(FVector2f,Size)
```

Границы Ctags · строки 165–186

```
173 Записывает в Size значение InArgs._Size
174 Записывает в IsSelected значение InArgs._IsSelected
175 Записывает в OnSelectedDelegate значение InArgs._OnSelected
176 Записывает в OnMovedDelegate значение InArgs._OnMoved
177 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.DistributionEditor.CurveKeyHandle")) .BorderBackgroundColor(this, &SNiagaraCompactCurveKeyHandle::GetHandleColor) .Padding(0) [ SNew(SBox) .WidthOverride(Size.X) .HeightOverride(Size.Y) ])
```

<a id="sym-393233"></a>

## SNiagaraCompactCurveKeyHandle::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 188 · function

```
FReply SNiagaraCompactCurveKeyHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 188–197

```
190 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
192   Объявляет — FVector2D MouseLocation = MouseEvent.GetScreenSpacePosition();
193   Записывает в LastMouseLocation значение MouseLocation.X
194   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
196 Возвращает FReply::Unhandled()
```

<a id="sym-393234"></a>

## SNiagaraCompactCurveKeyHandle::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 199 · function

```
FReply SNiagaraCompactCurveKeyHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 199–210

```
201 Если (this->HasMouseCapture())
203   Если (IsSelected.Get() == false)
205     Вызывает OnSelectedDelegate.ExecuteIfBound()
207   Возвращает FReply::Handled().ReleaseMouseCapture()
209 Возвращает FReply::Unhandled()
```

<a id="sym-393235"></a>

## SNiagaraCompactCurveKeyHandle::OnMouseMove

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 212 · function

```
FReply SNiagaraCompactCurveKeyHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 212–222

```
214 Если (this->HasMouseCapture())
216   Объявляет — FVector2D MouseLocation = MouseEvent.GetScreenSpacePosition();
217   Вызывает OnMovedDelegate.ExecuteIfBound((MouseLocation.X - LastMouseLocation) / MyGeometry.Scale)
218   Записывает в LastMouseLocation значение MouseLocation.X
219   Возвращает FReply::Handled()
221 Возвращает FReply::Unhandled()
```

<a id="sym-393236"></a>

## SNiagaraCompactCurveKeyHandle::GetHandleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 225 · function

```
FSlateColor SNiagaraCompactCurveKeyHandle::GetHandleColor() const
```

AST · строки 225–230

```
227 Возвращает IsSelected.Get() ? FSlateColor(EStyleColor::Select) : FSlateColor(EStyleColor::White)
```

<a id="sym-393237"></a>

## SNiagaraCompactCurveKeySelector::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 242 · prototype

```
SNiagaraCompactCurveKeySelector::DECLARE_DELEGATE_OneParam(FOnKeySelected,FKeyHandle)
```

Явное объявление · строки 242–242

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnKeySelected,FKeyHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-393238"></a>

## SNiagaraCompactCurveKeySelector::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 243 · function

```
SNiagaraCompactCurveKeySelector::DECLARE_DELEGATE_TwoParams(FOnKeyMoved,FKeyHandle,float)
```

Границы Ctags · строки 243–248

```
248 Пустое тело функции.
```

<a id="sym-393239"></a>

## SNiagaraCompactCurveKeySelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 265 · function

```
void SNiagaraCompactCurveKeySelector::Construct(const FArguments & InArgs,FRichCurve * InEditCurve)
```

AST · строки 265–281

```
267 Записывает в EditCurve значение InEditCurve
268 Записывает в HandleSize значение InArgs._HandleSize
269 Записывает в SelectedKeyHandle значение InArgs._SelectedKeyHandle
270 Записывает в CurveStateSerialNumber значение InArgs._CurveStateSerialNumber
271 Записывает в OnKeySelectedDelegate значение InArgs._OnKeySelected
272 Записывает в OnKeyMovedDelegate значение InArgs._OnKeyMoved
273 Записывает в LocalWidthCache значение 100
275 Операция — ChildSlot [ SAssignNew(BorderOverlay, SOverlay) ]
280 Вызывает UpdateKeyWidgets()
```

<a id="sym-393240"></a>

## SNiagaraCompactCurveKeySelector::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 283 · function

```
void SNiagaraCompactCurveKeySelector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 283–294

```
285 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
286 Объявляет — int32 CurrentCurveStateSerialNumber = CurveStateSerialNumber.Get();
287 Записывает в LocalWidthCache значение AllottedGeometry.GetLocalSize().X - HandleSize.X
288 Если (CachedCurveStateSerialNumber != CurrentCurveStateSerialNumber || AllottedGeometry != AllottedGeometryCache)
290   Записывает в CachedCurveStateSerialNumber значение CurrentCurveStateSerialNumber
291   Вызывает UpdateKeyWidgets()
293 Записывает в AllottedGeometryCache значение AllottedGeometry
```

<a id="sym-393241"></a>

## SNiagaraCompactCurveKeySelector::RequestWidgetUpdate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 296 · function

```
void SNiagaraCompactCurveKeySelector::RequestWidgetUpdate()
```

Выполняет присваивание bNeedsWidgetUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–296

```
296 Записывает в bNeedsWidgetUpdate значение true
```

<a id="sym-393242"></a>

## SNiagaraCompactCurveKeySelector::UpdateKeyWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 299 · function

```
void SNiagaraCompactCurveKeySelector::UpdateKeyWidgets()
```

AST · строки 299–339

```
301 Если (KeyWidgetData.Num() != EditCurve->GetNumKeys() || bNeedsWidgetUpdate)
303   Вызывает BorderOverlay->ClearChildren()
304   Вызывает KeyWidgetData.Empty()
305   Цикл — for (auto KeyHandleIterator = EditCurve->GetKeyHandleIterator(); KeyHandleIterator; KeyHandleIterator++)
307     Объявляет — int32 DataIndex = KeyWidgetData.Num();
308     Объявляет — FKeyWidgetData& KeyWidgetDataItem = KeyWidgetData.AddDefaulted_GetRef();
309     Записывает в KeyWidgetDataItem.Handle значение *KeyHandleIterator
310     Объявляет — TAttribute<FMargin> BorderPadding = TAttribute<FMargin>::CreateSP(this, &SNiagaraCompactCurveKeySelector::GetKeyBorderPadding, DataIndex);
311     Операция — BorderOverlay->AddSlot() .Padding(BorderPadding) .HAlign(HAlign_Left) [ SAssignNew(KeyWidgetDataItem.HandleWidget, SNiagaraCompactCurveKeyHandle) .Size(HandleSize) .IsSelected(this, &SNiagaraCompactCurveKeySelector::GetKeyIsSelected, KeyWidgetDataItem.Handle) .OnSelected(this, &SNiagaraCompactCurveKeySelector::KeyHandleSelected, KeyWidgetDataItem.Handle) .OnMoved(this, &SNiagaraCompactCurveKeySelector::KeyHandleMoved, KeyWidgetDataItem.Handle) ]
322   Записывает в bNeedsWidgetUpdate значение false
325 Объявляет — float TimeMin;
326 Объявляет — float TimeMax;
327 Объявляет — float ValueMin;
328 Объявляет — float ValueMax;
329 Вызывает EditCurve->GetTimeRange(TimeMin, TimeMax)
330 Вызывает EditCurve->GetValueRange(ValueMin, ValueMax)
331 Объявляет — float TimeRange = TimeMax != TimeMin ? TimeMax - TimeMin : 1;
332 Объявляет — float ValueRange = ValueMax != ValueMin ? ValueMax - ValueMin : 1;
333 Перебор — for (FKeyWidgetData& KeyWidgetDataItem : KeyWidgetData)
335   Объявляет — const FRichCurveKey& Key = EditCurve->GetKey(KeyWidgetDataItem.Handle);
336   Объявляет — float NormalizedX = (Key.Time - TimeMin) / TimeRange;
337   Записывает в KeyWidgetDataItem.BorderPadding значение FMargin(LocalWidthCache * NormalizedX, 0, 0, 0)
```

<a id="sym-393243"></a>

## SNiagaraCompactCurveKeySelector::GetKeyBorderPadding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 341 · function

```
FMargin SNiagaraCompactCurveKeySelector::GetKeyBorderPadding(int32 KeyWidgetDataIndex) const
```

AST · строки 341–344

```
343 Возвращает KeyWidgetDataIndex < KeyWidgetData.Num() ? KeyWidgetData[KeyWidgetDataIndex].BorderPadding : FMargin(0)
```

<a id="sym-393244"></a>

## SNiagaraCompactCurveKeySelector::GetKeyIsSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 346 · function

```
bool SNiagaraCompactCurveKeySelector::GetKeyIsSelected(FKeyHandle KeyHandle) const
```

AST · строки 346–349

```
348 Возвращает KeyHandle == SelectedKeyHandle.Get()
```

<a id="sym-393245"></a>

## SNiagaraCompactCurveKeySelector::KeyHandleSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 351 · function

```
void SNiagaraCompactCurveKeySelector::KeyHandleSelected(FKeyHandle KeyHandle)
```

Передаёт управление OnKeySelectedDelegate.ExecuteIfBound с аргументами KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает OnKeySelectedDelegate.ExecuteIfBound(KeyHandle)
```

<a id="sym-393246"></a>

## SNiagaraCompactCurveKeySelector::KeyHandleMoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 356 · function

```
void SNiagaraCompactCurveKeySelector::KeyHandleMoved(float LocalDelta,FKeyHandle KeyHandle)
```

AST · строки 356–368

```
358 Объявляет — float TimeMin;
359 Объявляет — float TimeMax;
360 Вызывает EditCurve->GetTimeRange(TimeMin, TimeMax)
361 Объявляет — float TimeRange = TimeMax - TimeMin;
362 Объявляет — float NormalizedDelta = FMath::IsNearlyZero(LocalWidthCache) ? 0.0f : LocalDelta / LocalWidthCache;
363 Если (SelectedKeyHandle.Get() != KeyHandle)
365   Вызывает OnKeySelectedDelegate.ExecuteIfBound(KeyHandle)
367 Вызывает OnKeyMovedDelegate.ExecuteIfBound(KeyHandle, NormalizedDelta * TimeRange)
```

<a id="sym-393247"></a>

## SNiagaraDistributionCompactCurveEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 388 · function

```
void SNiagaraDistributionCompactCurveEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter,int32 InChannelIndex)
```

AST · строки 388–657

```
390 Записывает в DistributionAdapter значение InDistributionAdapter
391 Записывает в ChannelIndex значение InChannelIndex
392 Объявляет — const FRichCurve* EditCurvePtr = DistributionAdapter->GetCurveValue(ChannelIndex);
393 Если (EditCurvePtr != nullptr)
395   Записывает в EditCurve значение *EditCurvePtr
398 Если (EditCurve.GetNumKeys() == 0)
400   Вызывает EditCurve.AddKey(0, 0)
403 Вызывает UpdateSelectedKeyIndex(0)
405 Объявляет — float KeyHandleWidth = 16;
406 Объявляет — float KeyHandleHeight = 16;
407 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 2) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyIndex) .OnValueChanged(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexChanged) .OnValueCommitted(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexComitted) .AllowSpin(true) .MinValue(0) .MaxValue(this, &SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex) .MinSliderValue(0) .MaxSliderValue(this, &SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex) .Delta(1) .MinDesiredValueWidth(8) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("KeyLabel", "Key")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SNiagaraDistributionCompactCurveEditor::AddKeyButtonClicked) .ToolTipText(LOCTEXT("AddKeyToolTip", "Add a key")) .ContentPadding(0.0f) [ SNew( SImage ) .Image( FAppStyle::GetBrush("Icons.PlusCircle") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCompactCurveEditor::DeleteKeyButtonClicked) .ToolTipText(LOCTEXT("DeleteKeyToolTip", "Delete this key")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCompactCurveEditor::FlipCurve, ECurveFlipDirection::Horizontal) .ToolTipText(LOCTEXT("FlipHorizontalToolTip", "Flip curve horizontally")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FlipHorizontal")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCompactCurveEditor::FlipCurve, ECurveFlipDirection::Vertical) .ToolTipText(LOCTEXT("FlipVerticalToolTip", "Flip curve vertically")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FlipVertical")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] // Curve view and key selector. + SHorizontalBox::Slot() .Padding(2) [ SNew(SGridPanel) .FillRow(0, 1) .FillColumn(0, 1) // Value Labels + SGridPanel::Slot(1, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(this, &SNiagaraDistributionCompactCurveEditor::GetCurveValueMaxText) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(this, &SNiagaraDistributionCompactCurveEditor::GetCurveValueMinText) ] ] // Curve view + SGridPanel::Slot(0, 0) .Padding(FMargin(KeyHandleWidth / 2, 3, KeyHandleWidth / 2, 3)) [ SNew(SNiagaraCompactCurveView, &EditCurve) .Width(1000) .Height(50) .CurveColor(InArgs._CurveColor) .SelectedKeyHandle(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyHandle) .CurveStateSerialNumber(this, &SNiagaraDistributionCompactCurveEditor::GetCurveStateSerialNumber) ] // Time Labels + SGridPanel::Slot(0, 2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(this, &SNiagaraDistributionCompactCurveEditor::GetCurveTimeMinText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(this, &SNiagaraDistributionCompactCurveEditor::GetCurveTimeMaxText) ] ] // key selector + SGridPanel::Slot(0, 1) .Padding(0, 0, 0, 3) [ SAssignNew(KeySelectorWidget, SNiagaraCompactCurveKeySelector, &EditCurve) .HandleSize(FVector2f(KeyHandleWidth, KeyHandleHeight)) .SelectedKeyHandle(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyHandle) .CurveStateSerialNumber(this, &SNiagaraDistributionCompactCurveEditor::GetCurveStateSerialNumber) .OnKeySelected(this, &SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeySelected) .OnKeyMoved(this, &SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeyMoved) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 5, 0) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyTime) .OnValueChanged(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeChanged) .OnValueCommitted(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeComitted) .OnBeginSliderMovement(this, &SNiagaraDistributionCompactCurveEditor::BeginSliderMovement) .OnEndSliderMovement(this, &SNiagaraDistributionCompactCurveEditor::EndSliderMovement) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("TimeLabel", "Time")) ] ] + SHorizontalBox::Slot() .Padding(0, 0, 5, 0) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyValue) .OnValueChanged(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyValueChanged) .OnValueCommitted(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyValueComitted) .OnBeginSliderMovement(this, &SNiagaraDistributionCompactCurveEditor::BeginSliderMovement) .OnEndSliderMovement(this, &SNiagaraDistributionCompactCurveEditor::EndSliderMovement) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("ValueLabel", "Value")) ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("InterpLabel", "Interp")) ] + SHorizontalBox::Slot() [ SNew(SEnumComboBox, StaticEnum<ERichCurveInterpMode>()) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ContentPadding(FMargin(2, 0)) .CurrentValue(this, &SNiagaraDistributionCompactCurveEditor::GetSelectedKeyInterpMode) .OnEnumSelectionChanged(this, &SNiagaraDistributionCompactCurveEditor::SelectedKeyInterpModeChanged) ] ] ] ]
```

<a id="sym-393248"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 659 · function

```
TOptional<int32> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyIndex() const
```

AST · строки 659–662

```
661 Возвращает SelectedKeyIndex
```

<a id="sym-393249"></a>

## SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 664 · function

```
TOptional<int32> SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex() const
```

AST · строки 664–667

```
666 Возвращает EditCurve.GetNumKeys() - 1
```

<a id="sym-393250"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 669 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexChanged(int32 InValue)
```

Передаёт управление UpdateSelectedKeyIndex с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает UpdateSelectedKeyIndex(InValue)
```

<a id="sym-393251"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 674 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexComitted(int32 InValue,ETextCommit::Type CommitInfo)
```

AST · строки 674–680

```
676 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
678   Вызывает UpdateSelectedKeyIndex(InValue)
```

<a id="sym-393252"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 682 · function

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyIndex(int32 NewKeyIndex)
```

AST · строки 682–696

```
684 Записывает в SelectedKeyIndex значение NewKeyIndex
685 Объявляет — int32 KeyIndex = 0;
686 Цикл — for (auto KeyHandleIterator = EditCurve.GetKeyHandleIterator(); KeyHandleIterator; KeyHandleIterator++)
688   Если (KeyIndex == NewKeyIndex)
690     Записывает в SelectedKeyHandle значение *KeyHandleIterator
691     Выходит из ближайшего цикла или switch — break;
693   Операция — KeyIndex++
695 Операция — CurveStateSerialNumber++
```

<a id="sym-393253"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 698 · function

```
TOptional<float> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyTime() const
```

AST · строки 698–702

```
700 Вызывает UpdateCachedValues()
701 Возвращает KeyTimeCache
```

<a id="sym-393254"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 704 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeChanged(float InValue)
```

Передаёт управление UpdateSelectedKeyTime с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает UpdateSelectedKeyTime(InValue)
```

<a id="sym-393255"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 709 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeComitted(float InValue,ETextCommit::Type CommitInfo)
```

AST · строки 709–715

```
711 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
713   Вызывает UpdateSelectedKeyTime(InValue)
```

<a id="sym-393256"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 717 · function

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyTime(float NewKeyTime)
```

AST · строки 717–740

```
719 Если (GetSelectedKeyTime() != NewKeyTime)
721   Вызывает EditCurve.SetKeyTime(SelectedKeyHandle, NewKeyTime)
722   Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
724   Объявляет — int32 NewKeyIndex = INDEX_NONE;
725   Объявляет — int32 KeyIndex = 0;
726   Цикл — for (auto KeyHandleIterator = EditCurve.GetKeyHandleIterator(); KeyHandleIterator; KeyHandleIterator++)
728     Если (SelectedKeyHandle == *KeyHandleIterator)
730       Записывает в NewKeyIndex значение KeyIndex
731       Выходит из ближайшего цикла или switch — break;
733     Операция — KeyIndex++
736   Записывает в SelectedKeyIndex значение NewKeyIndex
737   Записывает в KeyTimeCache значение NewKeyTime
738   Операция — CurveStateSerialNumber++
```

<a id="sym-393257"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 742 · function

```
TOptional<float> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyValue() const
```

AST · строки 742–746

```
744 Вызывает UpdateCachedValues()
745 Возвращает KeyValueCache
```

<a id="sym-393258"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 748 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyValueChanged(float InValue)
```

Передаёт управление UpdateSelectedKeyValue с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает UpdateSelectedKeyValue(InValue)
```

<a id="sym-393259"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyValueComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 753 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyValueComitted(float InValue,ETextCommit::Type CommitInfo)
```

AST · строки 753–759

```
755 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
757   Вызывает UpdateSelectedKeyValue(InValue)
```

<a id="sym-393260"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 761 · function

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyValue(float NewKeyValue)
```

AST · строки 761–770

```
763 Если (GetSelectedKeyValue() != NewKeyValue)
765   Вызывает EditCurve.SetKeyValue(SelectedKeyHandle, NewKeyValue)
766   Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
767   Записывает в KeyValueCache значение NewKeyValue
768   Операция — CurveStateSerialNumber++
```

<a id="sym-393261"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyInterpMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 772 · function

```
int32 SNiagaraDistributionCompactCurveEditor::GetSelectedKeyInterpMode() const
```

AST · строки 772–776

```
774 Вызывает UpdateCachedValues()
775 Возвращает KeyInterpModeCache
```

<a id="sym-393262"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyInterpModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 778 · function

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyInterpModeChanged(int32 InNewValue,ESelectInfo::Type InInfo)
```

AST · строки 778–787

```
780 Если (GetSelectedKeyInterpMode() != InNewValue)
782   Вызывает EditCurve.SetKeyInterpMode(SelectedKeyHandle, (ERichCurveInterpMode)InNewValue)
783   Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
784   Записывает в KeyInterpModeCache значение InNewValue
785   Операция — CurveStateSerialNumber++
```

<a id="sym-393263"></a>

## SNiagaraDistributionCompactCurveEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 789 · function

```
void SNiagaraDistributionCompactCurveEditor::BeginSliderMovement()
```

Передаёт управление DistributionAdapter->BeginContinuousChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает DistributionAdapter->BeginContinuousChange()
```

<a id="sym-393264"></a>

## SNiagaraDistributionCompactCurveEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 794 · function

```
void SNiagaraDistributionCompactCurveEditor::EndSliderMovement(float Value)
```

Передаёт управление DistributionAdapter->EndContinuousChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает DistributionAdapter->EndContinuousChange()
```

<a id="sym-393265"></a>

## SNiagaraDistributionCompactCurveEditor::AddKeyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 799 · function

```
FReply SNiagaraDistributionCompactCurveEditor::AddKeyButtonClicked()
```

AST · строки 799–838

```
801 Объявляет — int32 NumKeys = EditCurve.GetNumKeys();
802 Объявляет — int32 NewSelectedKeyIndex;
803 Если (NumKeys == 0)
805   Вызывает EditCurve.AddKey(0, 0)
806   Записывает в NewSelectedKeyIndex значение 0
808 Иначе
808   Если (NumKeys == 1)
810     Объявляет — FRichCurveKey FirstKey = EditCurve.GetFirstKey();
811     Вызывает EditCurve.AddKey(FirstKey.Time + 1, FirstKey.Value)
812     Записывает в NewSelectedKeyIndex значение 1
814   Иначе
816     Если (SelectedKeyIndex < NumKeys - 1)
818       Объявляет — FKeyHandle NextKeyHandle = EditCurve.GetNextKey(SelectedKeyHandle);
819       Объявляет — FRichCurveKey SelectedKey = EditCurve.GetKey(SelectedKeyHandle);
820       Объявляет — FRichCurveKey NextKey = EditCurve.GetKey(NextKeyHandle);
821       Вызывает EditCurve.AddKey((SelectedKey.Time + NextKey.Time) / 2, (SelectedKey.Value + NextKey.Value) / 2)
822       Записывает в NewSelectedKeyIndex значение SelectedKeyIndex + 1
824     Иначе
826       Объявляет — FKeyHandle PreviousKeyHandle = EditCurve.GetPreviousKey(SelectedKeyHandle);
827       Объявляет — FRichCurveKey SelectedKey = EditCurve.GetKey(SelectedKeyHandle);
828       Объявляет — FRichCurveKey PreviousKey = EditCurve.GetKey(PreviousKeyHandle);
829       Вызывает EditCurve.AddKey(SelectedKey.Time + (SelectedKey.Time - PreviousKey.Time), SelectedKey.Value + (SelectedKey.Value - PreviousKey.Value))
830       Записывает в NewSelectedKeyIndex значение SelectedKeyIndex
834 Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
835 Вызывает UpdateSelectedKeyIndex(NewSelectedKeyIndex)
836 Операция — CurveStateSerialNumber++
837 Возвращает FReply::Handled()
```

<a id="sym-393266"></a>

## SNiagaraDistributionCompactCurveEditor::DeleteKeyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 840 · function

```
FReply SNiagaraDistributionCompactCurveEditor::DeleteKeyButtonClicked()
```

AST · строки 840–852

```
842 Если (EditCurve.GetNumKeys() > 1)
844   Вызывает EditCurve.DeleteKey(GetSelectedKeyHandle())
845   Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
846   Объявляет — int32 NewKeyIndex = FMath::Clamp(SelectedKeyIndex - 1, 0, EditCurve.GetNumKeys() - 1);
847   Вызывает UpdateSelectedKeyIndex(NewKeyIndex)
848   Операция — CurveStateSerialNumber++
849   Возвращает FReply::Handled()
851 Возвращает FReply::Unhandled()
```

<a id="sym-393267"></a>

## SNiagaraDistributionCompactCurveEditor::FlipCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 854 · function

```
FReply SNiagaraDistributionCompactCurveEditor::FlipCurve(ECurveFlipDirection Direction)
```

AST · строки 854–934

```
856 Если (EditCurve.GetNumKeys() <= 0)
858   Возвращает FReply::Unhandled()
861 Объявляет — int32 NumKeys = EditCurve.GetNumKeys();
862 Объявляет — int32 NewSelectedKeyIndex = SelectedKeyIndex;
865 Объявляет — float RangeMin = FLT_MAX;
866 Объявляет — float RangeMax = -FLT_MAX;
869 Если (Direction == ECurveFlipDirection::Horizontal)
872   Объявляет — float MinTime, MaxTime;
873   Вызывает EditCurve.GetTimeRange(MinTime, MaxTime)
874   Записывает в RangeMin значение FMath::Min(MinTime, RangeMin)
875   Записывает в RangeMax значение FMath::Max(MaxTime, RangeMax)
877   Объявляет — TArray<TPair<float, float>> TimeValuePairs;
878   Объявляет — TArray<ERichCurveInterpMode> InterpModes;
879   Вызывает TimeValuePairs.SetNum(NumKeys)
880   Вызывает InterpModes.SetNum(NumKeys)
883   Объявляет — FKeyHandle KeyHandle = EditCurve.GetFirstKeyHandle();
884   Цикл — for (int32 Index = 0; Index <= NumKeys - 1; ++Index)
886     Объявляет — FRichCurveKey Key = EditCurve.GetKey(KeyHandle);
887     Записывает в TimeValuePairs[Index].Key значение RangeMax - Key.Time + RangeMin
888     Записывает в TimeValuePairs[Index].Value значение Key.Value
889     Записывает в InterpModes[Index] значение EditCurve.GetKeyInterpMode(KeyHandle)
890     Записывает в KeyHandle значение EditCurve.GetNextKey(KeyHandle)
894   Вызывает EditCurve.Reset()
897   Объявляет — FKeyHandle NewKeyHandle;
898   Цикл — for (int32 Index = 0; Index <= NumKeys - 1; ++Index)
900     Записывает в NewKeyHandle значение EditCurve.AddKey(TimeValuePairs[Index].Key, TimeValuePairs[Index].Value)
901     Вызывает EditCurve.SetKeyInterpMode(NewKeyHandle, InterpModes[Index])
905   Записывает в NewSelectedKeyIndex значение NumKeys - 1 - SelectedKeyIndex
906   Если (KeySelectorWidget)
908     Вызывает KeySelectorWidget->RequestWidgetUpdate()
913 Если (Direction == ECurveFlipDirection::Vertical)
916   Объявляет — float MinVal, MaxVal;
917   Вызывает EditCurve.GetValueRange(MinVal, MaxVal)
918   Записывает в RangeMin значение FMath::Min(MinVal, RangeMin)
919   Записывает в RangeMax значение FMath::Max(MaxVal, RangeMax)
922   Объявляет — FKeyHandle KeyHandle = EditCurve.GetFirstKeyHandle();
923   Цикл — for (int32 Index = 0; Index <= NumKeys - 1; ++Index)
925     Вызывает EditCurve.SetKeyValue(KeyHandle, RangeMax - EditCurve.GetKey(KeyHandle).Value + RangeMin)
926     Записывает в KeyHandle значение EditCurve.GetNextKey(KeyHandle)
930 Вызывает DistributionAdapter->SetCurveValue(ChannelIndex, EditCurve)
931 Вызывает UpdateSelectedKeyIndex(NewSelectedKeyIndex)
932 Операция — CurveStateSerialNumber++
933 Возвращает FReply::Handled()
```

<a id="sym-393268"></a>

## SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeySelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 936 · function

```
void SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeySelected(FKeyHandle InSelectedKeyHandle)
```

AST · строки 936–950

```
938 Объявляет — int32 KeyIndex = 0;
939 Цикл — for (auto KeyHandleIterator = EditCurve.GetKeyHandleIterator(); KeyHandleIterator; KeyHandleIterator++)
941   Если (*KeyHandleIterator == InSelectedKeyHandle)
943     Записывает в SelectedKeyHandle значение *KeyHandleIterator
944     Записывает в SelectedKeyIndex значение KeyIndex
945     Операция — CurveStateSerialNumber++
946     Выходит из ближайшего цикла или switch — break;
948   Операция — KeyIndex++
```

<a id="sym-393269"></a>

## SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeyMoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 952 · function

```
void SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeyMoved(FKeyHandle InSelectedKeyHandle,float TimeDelta)
```

AST · строки 952–958

```
954 Если (SelectedKeyHandle == InSelectedKeyHandle)
956   Вызывает UpdateSelectedKeyTime(GetSelectedKeyTime().GetValue() + TimeDelta)
```

<a id="sym-393270"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveTimeMinText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 960 · function

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveTimeMinText() const
```

AST · строки 960–964

```
962 Вызывает UpdateCachedValues()
963 Возвращает CurveTimeMinTextCache
```

<a id="sym-393271"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveTimeMaxText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 966 · function

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveTimeMaxText() const
```

AST · строки 966–970

```
968 Вызывает UpdateCachedValues()
969 Возвращает CurveTimeMaxTextCache
```

<a id="sym-393272"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveValueMinText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 972 · function

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveValueMinText() const
```

AST · строки 972–976

```
974 Вызывает UpdateCachedValues()
975 Возвращает CurveValueMinTextCache
```

<a id="sym-393273"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveValueMaxText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 978 · function

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveValueMaxText() const
```

AST · строки 978–982

```
980 Вызывает UpdateCachedValues()
981 Возвращает CurveValueMaxTextCache
```

<a id="sym-393274"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateCachedValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.cpp, строка 984 · function

```
void SNiagaraDistributionCompactCurveEditor::UpdateCachedValues() const
```

AST · строки 984–1004

```
986 Если (CacheCurveStateSerialNumber != CurveStateSerialNumber)
988   Записывает в CacheCurveStateSerialNumber значение CurveStateSerialNumber
989   Записывает в KeyTimeCache значение EditCurve.GetKeyTime(SelectedKeyHandle)
990   Записывает в KeyValueCache значение EditCurve.GetKeyValue(SelectedKeyHandle)
991   Записывает в KeyInterpModeCache значение (int32)EditCurve.GetKeyInterpMode(SelectedKeyHandle)
993   Объявляет — float MinTime;
994   Объявляет — float MaxTime;
995   Объявляет — float MinValue;
996   Объявляет — float MaxValue;
997   Вызывает EditCurve.GetTimeRange(MinTime, MaxTime)
998   Вызывает EditCurve.GetValueRange(MinValue, MaxValue)
999   Записывает в CurveTimeMinTextCache значение FText::AsNumber(MinTime)
1000   Записывает в CurveTimeMaxTextCache значение FText::AsNumber(MaxTime)
1001   Записывает в CurveValueMinTextCache значение FText::AsNumber(MinValue)
1002   Записывает в CurveValueMaxTextCache значение FText::AsNumber(MaxValue)
```

<a id="sym-393275"></a>

## SNiagaraDistributionCompactCurveEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 15 · function

```
SNiagaraDistributionCompactCurveEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionCompactCurveEditor)
```

AST · строки 15–17

```
16 Инициализирует — : _CurveColor(FSlateColor(EStyleColor::White))
17 Пустое тело функции.
```

<a id="sym-393276"></a>

## SNiagaraDistributionCompactCurveEditor::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 18 · prototype

```
SNiagaraDistributionCompactCurveEditor::SLATE_ARGUMENT(FSlateColor,CurveColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393277"></a>

## SNiagaraDistributionCompactCurveEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 21 · prototype

```
void SNiagaraDistributionCompactCurveEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter,int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0394.md#sym-393247)

<a id="sym-393278"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 32 · prototype

```
TOptional<int32> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyIndex() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393248)

<a id="sym-393279"></a>

## SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 33 · prototype

```
TOptional<int32> SNiagaraDistributionCompactCurveEditor::GetMaxKeyIndex() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393249)

<a id="sym-393280"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 34 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexChanged(int32 InValue)
```

[Разбор связанной реализации](symbols-0394.md#sym-393250)

<a id="sym-393281"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 35 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyIndexComitted(int32 InValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0394.md#sym-393251)

<a id="sym-393282"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 36 · prototype

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyIndex(int32 NewKeyIndex)
```

[Разбор связанной реализации](symbols-0394.md#sym-393252)

<a id="sym-393283"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 38 · prototype

```
TOptional<float> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyTime() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393253)

<a id="sym-393284"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 39 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeChanged(float InValue)
```

[Разбор связанной реализации](symbols-0394.md#sym-393254)

<a id="sym-393285"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 40 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyTimeComitted(float InValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0394.md#sym-393255)

<a id="sym-393286"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 41 · prototype

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyTime(float NewKeyTime)
```

[Разбор связанной реализации](symbols-0394.md#sym-393256)

<a id="sym-393287"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 43 · prototype

```
TOptional<float> SNiagaraDistributionCompactCurveEditor::GetSelectedKeyValue() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393257)

<a id="sym-393288"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 44 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0394.md#sym-393258)

<a id="sym-393289"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyValueComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 45 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyValueComitted(float InValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0394.md#sym-393259)

<a id="sym-393290"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 46 · prototype

```
void SNiagaraDistributionCompactCurveEditor::UpdateSelectedKeyValue(float NewKeyValue)
```

[Разбор связанной реализации](symbols-0394.md#sym-393260)

<a id="sym-393291"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyInterpMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 48 · prototype

```
int32 SNiagaraDistributionCompactCurveEditor::GetSelectedKeyInterpMode() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393261)

<a id="sym-393292"></a>

## SNiagaraDistributionCompactCurveEditor::SelectedKeyInterpModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 49 · prototype

```
void SNiagaraDistributionCompactCurveEditor::SelectedKeyInterpModeChanged(int32 InNewValue,ESelectInfo::Type InInfo)
```

[Разбор связанной реализации](symbols-0394.md#sym-393262)

<a id="sym-393293"></a>

## SNiagaraDistributionCompactCurveEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 51 · prototype

```
void SNiagaraDistributionCompactCurveEditor::BeginSliderMovement()
```

[Разбор связанной реализации](symbols-0394.md#sym-393263)

<a id="sym-393294"></a>

## SNiagaraDistributionCompactCurveEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 52 · prototype

```
void SNiagaraDistributionCompactCurveEditor::EndSliderMovement(float Value)
```

[Разбор связанной реализации](symbols-0394.md#sym-393264)

<a id="sym-393295"></a>

## SNiagaraDistributionCompactCurveEditor::AddKeyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 54 · prototype

```
FReply SNiagaraDistributionCompactCurveEditor::AddKeyButtonClicked()
```

[Разбор связанной реализации](symbols-0394.md#sym-393265)

<a id="sym-393296"></a>

## SNiagaraDistributionCompactCurveEditor::DeleteKeyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 55 · prototype

```
FReply SNiagaraDistributionCompactCurveEditor::DeleteKeyButtonClicked()
```

[Разбор связанной реализации](symbols-0394.md#sym-393266)

<a id="sym-393297"></a>

## SNiagaraDistributionCompactCurveEditor::FlipCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 56 · prototype

```
FReply SNiagaraDistributionCompactCurveEditor::FlipCurve(ECurveFlipDirection Direction)
```

[Разбор связанной реализации](symbols-0394.md#sym-393267)

<a id="sym-393298"></a>

## SNiagaraDistributionCompactCurveEditor::GetSelectedKeyHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 58 · function

```
FKeyHandle SNiagaraDistributionCompactCurveEditor::GetSelectedKeyHandle() const
```

AST · строки 58–58

```
58 Возвращает SelectedKeyHandle
```

<a id="sym-393299"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveStateSerialNumber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 59 · function

```
int32 SNiagaraDistributionCompactCurveEditor::GetCurveStateSerialNumber() const
```

AST · строки 59–59

```
59 Возвращает CurveStateSerialNumber
```

<a id="sym-393300"></a>

## SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeySelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 61 · prototype

```
void SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeySelected(FKeyHandle InSelectedKeyHandle)
```

[Разбор связанной реализации](symbols-0394.md#sym-393268)

<a id="sym-393301"></a>

## SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeyMoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 62 · prototype

```
void SNiagaraDistributionCompactCurveEditor::OnKeySelectorKeyMoved(FKeyHandle InSelectedKeyHandle,float TimeDelta)
```

[Разбор связанной реализации](symbols-0394.md#sym-393269)

<a id="sym-393302"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveTimeMinText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 64 · prototype

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveTimeMinText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393270)

<a id="sym-393303"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveTimeMaxText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 65 · prototype

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveTimeMaxText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393271)

<a id="sym-393304"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveValueMinText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 66 · prototype

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveValueMinText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393272)

<a id="sym-393305"></a>

## SNiagaraDistributionCompactCurveEditor::GetCurveValueMaxText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 67 · prototype

```
FText SNiagaraDistributionCompactCurveEditor::GetCurveValueMaxText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393273)

<a id="sym-393306"></a>

## SNiagaraDistributionCompactCurveEditor::UpdateCachedValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCompactCurveEditor.h, строка 69 · prototype

```
void SNiagaraDistributionCompactCurveEditor::UpdateCachedValues() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393274)

<a id="sym-393307"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorModel::FNiagaraDistributionCurveEditorModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 41 · function

```
__anon570375410111::FNiagaraDistributionCurveEditorModel::FNiagaraDistributionCurveEditorModel(TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter,int32 InChannelIndex)
```

AST · строки 41–46

```
42 Инициализирует — : FRichCurveEditorModel(GetOwnerFromDistribution(InDistributionAdapter.Get())) , DistributionAdapter(InDistributionAdapter) , ChannelIndex(InChannelIndex)
45 Пустое тело функции.
```

<a id="sym-393308"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 48 · function

```
bool __anon570375410111::FNiagaraDistributionCurveEditorModel::IsValid() const
```

AST · строки 48–48

```
48 Возвращает DistributionAdapter.IsValid() && DistributionAdapter->GetCurveValue(ChannelIndex) != nullptr
```

<a id="sym-393309"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorModel::GetRichCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 49 · function

```
FRichCurve & __anon570375410111::FNiagaraDistributionCurveEditorModel::GetRichCurve()
```

Границы Ctags · строки 49–49

```
49 Возвращает *DistributionAdapter->GetCurveValue(ChannelIndex)
```

<a id="sym-393310"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorModel::GetReadOnlyRichCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 50 · function

```
const FRichCurve & __anon570375410111::FNiagaraDistributionCurveEditorModel::GetReadOnlyRichCurve() const
```

Границы Ctags · строки 50–50

```
50 Возвращает *DistributionAdapter->GetCurveValue(ChannelIndex)
```

<a id="sym-393311"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorModel::GetOwnerFromDistribution

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 53 · function

```
UObject * __anon570375410111::FNiagaraDistributionCurveEditorModel::GetOwnerFromDistribution(INiagaraDistributionAdapter & InDistribution)
```

AST · строки 53–58

```
55 Объявляет — TArray<UObject*> Owners;
56 Вызывает InDistribution.GetOwners(Owners)
57 Возвращает Owners.Num() == 1 ? Owners[0] : nullptr
```

<a id="sym-393312"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorBounds::FNiagaraDistributionCurveEditorBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 67 · function

```
__anon570375410111::FNiagaraDistributionCurveEditorBounds::FNiagaraDistributionCurveEditorBounds(TSharedRef<FNiagaraDistributionCurveEditorOptions> InCurveEditorOptions)
```

AST · строки 67–70

```
68 Инициализирует — : CurveEditorOptions(InCurveEditorOptions)
69 Пустое тело функции.
```

<a id="sym-393313"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorBounds::GetInputBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 72 · function

```
void __anon570375410111::FNiagaraDistributionCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 72–76

```
74 Записывает в OutMin значение CurveEditorOptions->GetViewMinInput()
75 Записывает в OutMax значение CurveEditorOptions->GetViewMaxInput()
```

<a id="sym-393314"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorBounds::SetInputBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 78 · function

```
void __anon570375410111::FNiagaraDistributionCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 78–81

```
80 Вызывает CurveEditorOptions->SetInputViewRange((float)InMin, (float)InMax)
```

<a id="sym-393315"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 89 · function

```
void __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::Initialize(TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter,int InChannelIndex)
```

AST · строки 89–97

```
91 Записывает в DistributionAdapter значение InDistributionAdapter
92 Записывает в ChannelIndex значение InChannelIndex
94 Записывает в CurveName значение DistributionAdapter->GetChannelDisplayName(ChannelIndex)
95 Записывает в CurveToolTip значение DistributionAdapter->GetChannelToolTip(ChannelIndex)
96 Записывает в CurveColor значение DistributionAdapter->GetChannelColor(ChannelIndex).GetSpecifiedColor()
```

<a id="sym-393316"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::GenerateCurveEditorTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 99 · function

```
TSharedPtr<SWidget> __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 99–141

```
101 Если (InColumnName == ColumnNames.PinHeader)
103   Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
106 Если (InColumnName == ColumnNames.Label)
108   Объявляет — TSharedRef<SHorizontalBox> LabelBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity(FSlateColor(CurveColor)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(22) [ SNew(STextBlock) .Text(CurveName) ] ];
132   Если (!CurveToolTip.IsEmpty())
134     Вызывает LabelBox->SetToolTipText(CurveToolTip)
137   Возвращает LabelBox
140 Возвращает nullptr
```

<a id="sym-393317"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::CreateCurveModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 143 · function

```
void __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 143–157

```
145 Объявляет — TArray<UObject*> OwnerObjects;
146 Вызывает DistributionAdapter->GetOwners(OwnerObjects)
147 Если (OwnerObjects.Num() != 1)
149   Завершает вызов без значения
152 Объявляет — TUniquePtr<FNiagaraDistributionCurveEditorModel> NewCurve = MakeUnique<FNiagaraDistributionCurveEditorModel>(DistributionAdapter.ToSharedRef(), ChannelIndex);
153 Вызывает NewCurve->SetShortDisplayName(CurveName)
154 Вызывает NewCurve->SetColor(CurveColor)
155 Вызывает NewCurve->OnCurveModified().AddSP(this, &FNiagaraDistributionCurveEditorDetailsTreeItem::OnCurveChanged)
156 Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-393318"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 159 · function

```
bool __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-393319"></a>

## __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::OnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 162 · function

```
void __anon570375410111::FNiagaraDistributionCurveEditorDetailsTreeItem::OnCurveChanged()
```

Передаёт управление DistributionAdapter->NotifyCurveValueChangedExternally с аргументами ChannelIndex. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает DistributionAdapter->NotifyCurveValueChangedExternally(ChannelIndex)
```

<a id="sym-393320"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 178 · function

```
__anon570375410111::SNiagaraDistributionCurveKeySelector::SLATE_BEGIN_ARGS(SNiagaraDistributionCurveKeySelector)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-393321"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 179 · function

```
__anon570375410111::SNiagaraDistributionCurveKeySelector::SLATE_END_ARGS()
```

Границы Ctags · строки 179–311

```
183 Записывает в CurveEditor значение InCurveEditor
184 Записывает в OrderedCurveTreeItemIds значение InCurveTreeItemIds
185 Записывает в CurveEditorTree значение InCurveEditorTree
186 Операция — ChildSlot [ SNew(SHorizontalBox) // Zoom to fit button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::ZoomToFitClicked) .ToolTipText(LOCTEXT("ZoomToFitToolTip", "Zoom to fit all keys")) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FEditorFontGlyphs::Expand) ] ] // Previous curve button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::PreviousCurveClicked) .ToolTipText(LOCTEXT("PreviousCurveToolTip", "Select the previous curve")) .Visibility(this, &SNiagaraDistributionCurveKeySelector::GetNextPreviousCurveButtonVisibility) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.ArrowUp")) ] ] // Next curve button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::NextCurveClicked) .ToolTipText(LOCTEXT("NextCurveToolTip", "Select the next curve")) .Visibility(this, &SNiagaraDistributionCurveKeySelector::GetNextPreviousCurveButtonVisibility) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Previous key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::PreviousKeyClicked) .ToolTipText(LOCTEXT("PreviousKeyToolTip", "Select the previous key for the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Next key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::NextKeyClicked) .ToolTipText(LOCTEXT("NextKeyToolTip", "Select the next key for the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Add key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::AddKeyClicked) .ToolTipText(LOCTEXT("AddKeyToolTip", "Add a key to the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Delete key button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveKeySelector::DeleteKeyClicked) .ToolTipText(LOCTEXT("DeleteKeyToolTip", "Delete the currently selected keys.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-393322"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::GetActiveCurveModelAndSelectedKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 314 · function

```
void __anon570375410111::SNiagaraDistributionCurveKeySelector::GetActiveCurveModelAndSelectedKeys(TOptional<FCurveModelID> & OutActiveCurveModelId,TArray<FKeyHandle> & OutSelectedKeyHandles)
```

AST · строки 314–383

```
316 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurveTreeSelection = CurveEditor->GetTree()->GetSelection();
317 Если (CurveTreeSelection.Num() != 0)
320   Объявляет — FCurveEditorTreeItemID FirstSelectedCurveTreeItemId;
321   Цикл — for (int32 i = OrderedCurveTreeItemIds.Num() - 1; i >= 0; i--)
323     Объявляет — const FCurveEditorTreeItemID& CurveTreeItemId = OrderedCurveTreeItemIds[i];
324     Если (CurveTreeSelection.Contains(CurveTreeItemId))
326       Записывает в FirstSelectedCurveTreeItemId значение CurveTreeItemId
327       Выходит из ближайшего цикла или switch — break;
331   Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(FirstSelectedCurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
332   Если (CurveModelIds.Num() == 1)
334     Записывает в OutActiveCurveModelId значение CurveModelIds[0]
336     Объявляет — const FKeyHandleSet* SelectedKeyHandleSet = CurveEditor->GetSelection().GetAll().Find(OutActiveCurveModelId.GetValue());
337     Если (SelectedKeyHandleSet != nullptr)
339       Записывает в OutSelectedKeyHandles значение SelectedKeyHandleSet->AsArray()
343 Иначе
346   Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
347   Если (CurveEditorSelection.IsEmpty() == false)
349     Цикл — for (int32 i = OrderedCurveTreeItemIds.Num() - 1; i >= 0; i--)
351       Объявляет — const FCurveEditorTreeItemID& CurveTreeItemId = OrderedCurveTreeItemIds[i];
352       Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(CurveTreeItemId).GetCurves();
353       Если (CurveModelIds.Num() == 1)
355         Объявляет — const FKeyHandleSet* SelectedKeyHandleSet = CurveEditorSelection.GetAll().Find(CurveModelIds[0]);
356         Если (SelectedKeyHandleSet != nullptr)
358           Записывает в OutActiveCurveModelId значение CurveModelIds[0]
359           Записывает в OutSelectedKeyHandles значение SelectedKeyHandleSet->AsArray()
360           Выходит из ближайшего цикла или switch — break;
365   Иначе
368     Объявляет — const TSet<FCurveModelID>& PinnedCurveIds = CurveEditor->GetPinnedCurves();
369     Если (PinnedCurveIds.Num() > 0)
371       Перебор — for (FCurveEditorTreeItemID& CurveTreeItemId : OrderedCurveTreeItemIds)
373         Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(CurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
374         Если (CurveModelIds.Num() == 1 && PinnedCurveIds.Contains(CurveModelIds[0]))
376           Записывает в OutActiveCurveModelId значение CurveModelIds[0]
377           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-393323"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 391 · function

```
void __anon570375410111::SNiagaraDistributionCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel(FCurveModel & InCurveModel,TArray<FKeyHandlePositionPair> & OutSortedKeyHandlesAndPositions)
```

AST · строки 391–407

```
393 Объявляет — const TArray<FKeyHandle> KeyHandles = InCurveModel.GetAllKeys();
395 Объявляет — TArray<FKeyPosition> KeyPositions;
396 Вызывает KeyPositions.AddDefaulted(KeyHandles.Num())
397 Вызывает InCurveModel.GetKeyPositions(KeyHandles, KeyPositions)
399 Цикл — for (int32 i = 0; i < KeyHandles.Num(); i++)
401   Объявляет — FKeyHandlePositionPair& KeyHandlePositionPair = OutSortedKeyHandlesAndPositions.AddDefaulted_GetRef();
402   Записывает в KeyHandlePositionPair.Handle значение KeyHandles[i]
403   Записывает в KeyHandlePositionPair.Position значение KeyPositions[i]
406 Вызывает OutSortedKeyHandlesAndPositions.Sort([](const FKeyHandlePositionPair& A, const FKeyHandlePositionPair& B) { return A.Position.InputValue < B.Position.InputValue; })
```

<a id="sym-393324"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel::__anon570375410202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 406 · function

```
__anon570375410111::SNiagaraDistributionCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel::__anon570375410202(const FKeyHandlePositionPair& A, const FKeyHandlePositionPair& B)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — []
406 Возвращает A.Position.InputValue < B.Position.InputValue
```

<a id="sym-393325"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::GetOrderedActiveCurveModelIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 409 · function

```
void __anon570375410111::SNiagaraDistributionCurveKeySelector::GetOrderedActiveCurveModelIds(TArray<FCurveModelID> & OutOrderedActiveCurveModelIds)
```

AST · строки 409–438

```
411 Если (CurveEditor->GetTreeSelection().Num() > 0)
414   Перебор — for (const FCurveEditorTreeItemID& OrderedCurveTreeItemId : OrderedCurveTreeItemIds)
416     Если (CurveEditor->GetTreeSelectionState(OrderedCurveTreeItemId) != ECurveEditorTreeSelectionState::None)
418       Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(OrderedCurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
419       Если (CurveModelIds.Num() == 1)
421         Вызывает OutOrderedActiveCurveModelIds.Add(CurveModelIds[0])
426 Иначе
429   Перебор — for (const FCurveEditorTreeItemID& OrderedCurveTreeItemId : OrderedCurveTreeItemIds)
431     Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(OrderedCurveTreeItemId).GetCurves();
432     Если (CurveModelIds.Num() == 1 && CurveEditor->IsCurvePinned(CurveModelIds[0]))
434       Вызывает OutOrderedActiveCurveModelIds.Add(CurveModelIds[0])
```

<a id="sym-393326"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::NavigateToAdjacentCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 446 · function

```
void __anon570375410111::SNiagaraDistributionCurveKeySelector::NavigateToAdjacentCurve(ENavigateDirection Direction)
```

AST · строки 446–489

```
448 Если (CurveEditorTree.IsValid())
450   Если (CurveEditor->GetTreeSelection().Num() == 0)
452     Вызывает CurveEditorTree->SetItemSelection(OrderedCurveTreeItemIds[0], true)
454   Иначе
456     Объявляет — int32 TargetSelectedTreeItemIndex = INDEX_NONE;
457     Объявляет — int32 StartIndex = Direction == ENavigateDirection::Previous ? 0 : OrderedCurveTreeItemIds.Num() - 1;
458     Объявляет — int32 EndIndex = Direction == ENavigateDirection::Previous ? OrderedCurveTreeItemIds.Num() : -1;
459     Объявляет — int32 IndexOffset = Direction == ENavigateDirection::Previous ? 1 : -1;
460     Цикл — for (int32 i = StartIndex; i != EndIndex; i += IndexOffset)
462       Если (CurveEditor->GetTreeSelectionState(OrderedCurveTreeItemIds[i]) != ECurveEditorTreeSelectionState::None)
464         Записывает в TargetSelectedTreeItemIndex значение i
465         Выходит из ближайшего цикла или switch — break;
469     Если (TargetSelectedTreeItemIndex != INDEX_NONE)
471       Объявляет — int32 IndexToSelect = Direction == ENavigateDirection::Previous ? TargetSelectedTreeItemIndex - 1 : TargetSelectedTreeItemIndex + 1;
475       Если (IndexToSelect > OrderedCurveTreeItemIds.Num() - 1)
477         Записывает в IndexToSelect значение 0
479       Иначе
479         Если (IndexToSelect < 0)
481           Записывает в IndexToSelect значение OrderedCurveTreeItemIds.Num() - 1
484       Вызывает CurveEditorTree->ClearSelection()
485       Вызывает CurveEditorTree->SetItemSelection(OrderedCurveTreeItemIds[IndexToSelect], true)
```

<a id="sym-393327"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::NavigateToAdjacentKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 491 · function

```
void __anon570375410111::SNiagaraDistributionCurveKeySelector::NavigateToAdjacentKey(ENavigateDirection Direction)
```

AST · строки 491–613

```
493 Объявляет — TOptional<FCurveModelID> ActiveCurveModelId;
494 Объявляет — TArray<FKeyHandle> SelectedKeyHandles;
495 Вызывает GetActiveCurveModelAndSelectedKeys(ActiveCurveModelId, SelectedKeyHandles)
497 Объявляет — TOptional<FCurveModelID> CurveModelIdToSelect;
498 Объявляет — TOptional<FKeyHandle> KeyHandleToSelect;
499 Если (ActiveCurveModelId.IsSet())
501   Объявляет — FCurveModel* ActiveCurveModel = CurveEditor->GetCurves()[ActiveCurveModelId.GetValue()].Get();
502   Объявляет — TArray<FKeyHandlePositionPair> ActiveSortedKeyHandlePositionPairs;
503   Вызывает GetSortedKeyHandlessAndPositionsForModel(*ActiveCurveModel, ActiveSortedKeyHandlePositionPairs)
505   Если (SelectedKeyHandles.Num() != 0)
508     Объявляет — int32 TargetSelectedKeyIndex = INDEX_NONE;
509     Объявляет — int32 StartIndex = Direction == ENavigateDirection::Previous ? 0 : ActiveSortedKeyHandlePositionPairs.Num() - 1;
510     Объявляет — int32 EndIndex = Direction == ENavigateDirection::Previous ? ActiveSortedKeyHandlePositionPairs.Num() : -1;
511     Объявляет — int32 IndexOffset = Direction == ENavigateDirection::Previous ? 1 : -1;
512     Цикл — for (int32 i = StartIndex; i != EndIndex; i += IndexOffset)
514       Если (SelectedKeyHandles.Contains(ActiveSortedKeyHandlePositionPairs[i].Handle))
516         Записывает в TargetSelectedKeyIndex значение i
517         Выходит из ближайшего цикла или switch — break;
521     Если (TargetSelectedKeyIndex != INDEX_NONE)
523       Если (Direction == ENavigateDirection::Previous && TargetSelectedKeyIndex > 0)
526         Записывает в CurveModelIdToSelect значение ActiveCurveModelId
527         Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[TargetSelectedKeyIndex - 1].Handle
529       Иначе
529         Если (Direction == ENavigateDirection::Next && TargetSelectedKeyIndex < ActiveSortedKeyHandlePositionPairs.Num() - 1)
532           Записывает в CurveModelIdToSelect значение ActiveCurveModelId
533           Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[TargetSelectedKeyIndex + 1].Handle
535         Иначе
538           Объявляет — TArray<FCurveModelID> OrderedActiveCurveModelIds;
539           Вызывает GetOrderedActiveCurveModelIds(OrderedActiveCurveModelIds)
542           Объявляет — FCurveModel* CurveModelToSelect = nullptr;
543           Объявляет — int32 CurrentIndex = OrderedActiveCurveModelIds.IndexOfByKey(ActiveCurveModelId);
544           Объявляет — int32 CurrentIndexOffset = Direction == ENavigateDirection::Previous ? -1 : 1;
545           Цикл с условием — while (CurveModelIdToSelect.IsSet() == false)
547             Обновляет CurrentIndex операцией += с CurrentIndexOffset
548             Если (CurrentIndex < 0)
550               Записывает в CurrentIndex значение OrderedActiveCurveModelIds.Num() - 1
552             Иначе
552               Если (CurrentIndex > OrderedActiveCurveModelIds.Num() - 1)
554                 Записывает в CurrentIndex значение 0
557             Объявляет — FCurveModel* CurrentCurveModel = CurveEditor->GetCurves()[OrderedActiveCurveModelIds[CurrentIndex]].Get();
558             Если (CurrentCurveModel->GetNumKeys() > 0)
560               Записывает в CurveModelIdToSelect значение OrderedActiveCurveModelIds[CurrentIndex]
561               Записывает в CurveModelToSelect значение CurrentCurveModel
565           Если (CurveModelIdToSelect == ActiveCurveModelId)
568             Если (Direction == ENavigateDirection::Previous)
570               Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs.Last().Handle
572             Иначе
574               Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[0].Handle
577           Иначе
577             Если (CurveModelToSelect != nullptr)
581               Объявляет — TArray<FKeyHandlePositionPair> SortedKeyHandlePositionPairs;
582               Вызывает GetSortedKeyHandlessAndPositionsForModel(*CurveModelToSelect, SortedKeyHandlePositionPairs)
583               Если (Direction == ENavigateDirection::Previous)
585                 Записывает в KeyHandleToSelect значение SortedKeyHandlePositionPairs.Last().Handle
587               Иначе
589                 Записывает в KeyHandleToSelect значение SortedKeyHandlePositionPairs[0].Handle
595   Иначе
595     Если (ActiveSortedKeyHandlePositionPairs.Num() > 0)
598       Записывает в CurveModelIdToSelect значение ActiveCurveModelId
599       Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[0].Handle
603 Если (CurveModelIdToSelect.IsSet() && KeyHandleToSelect.IsSet())
605   Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
606   Вызывает CurveEditorSelection.Clear()
607   Вызывает CurveEditorSelection.Add(CurveModelIdToSelect.GetValue(), ECurvePointType::Key, KeyHandleToSelect.GetValue())
609   Объявляет — TArray<FCurveModelID> CurvesToFit;
610   Вызывает CurvesToFit.Add(CurveModelIdToSelect.GetValue())
611   Вызывает CurveEditor->ZoomToFitCurves(CurvesToFit)
```

<a id="sym-393328"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::ZoomToFitClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 615 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::ZoomToFitClicked()
```

AST · строки 615–621

```
617 Объявляет — TArray<FCurveModelID> ActiveCurveModelIds;
618 Вызывает GetOrderedActiveCurveModelIds(ActiveCurveModelIds)
619 Вызывает CurveEditor->ZoomToFitCurves(ActiveCurveModelIds)
620 Возвращает FReply::Handled()
```

<a id="sym-393329"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::PreviousCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 623 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::PreviousCurveClicked()
```

AST · строки 623–627

```
625 Вызывает NavigateToAdjacentCurve(ENavigateDirection::Previous)
626 Возвращает FReply::Handled()
```

<a id="sym-393330"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::NextCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 629 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::NextCurveClicked()
```

AST · строки 629–633

```
631 Вызывает NavigateToAdjacentCurve(ENavigateDirection::Next)
632 Возвращает FReply::Handled()
```

<a id="sym-393331"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::PreviousKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 635 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::PreviousKeyClicked()
```

AST · строки 635–639

```
637 Вызывает NavigateToAdjacentKey(ENavigateDirection::Previous)
638 Возвращает FReply::Handled()
```

<a id="sym-393332"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::NextKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 641 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::NextKeyClicked()
```

AST · строки 641–645

```
643 Вызывает NavigateToAdjacentKey(ENavigateDirection::Next)
644 Возвращает FReply::Handled()
```

<a id="sym-393333"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::GetNextPreviousCurveButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 647 · function

```
EVisibility __anon570375410111::SNiagaraDistributionCurveKeySelector::GetNextPreviousCurveButtonVisibility() const
```

AST · строки 647–650

```
649 Возвращает OrderedCurveTreeItemIds.Num() == 1 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-393334"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::AddKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 652 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::AddKeyClicked()
```

AST · строки 652–737

```
654 Объявляет — TOptional<FCurveModelID> CurveModelIdForAdd;
655 Объявляет — TArray<FKeyHandle> SelectedKeyHandles;
656 Вызывает GetActiveCurveModelAndSelectedKeys(CurveModelIdForAdd, SelectedKeyHandles)
658 Если (CurveModelIdForAdd.IsSet())
660   Объявляет — FCurveModel* CurveModelForAdd = CurveEditor->GetCurves()[CurveModelIdForAdd.GetValue()].Get();
662   Объявляет — FKeyPosition NewKeyPosition;
663   Объявляет — FKeyAttributes NewKeyAttributes = CurveEditor->GetDefaultKeyAttributes().Get();
664   Вызывает NewKeyAttributes.SetInterpMode(RCIM_Cubic)
665   Вызывает NewKeyAttributes.SetTangentMode(RCTM_Auto)
666   Если (CurveModelForAdd->GetNumKeys() == 0)
669     Записывает в NewKeyPosition.InputValue значение 0.0f
670     Записывает в NewKeyPosition.OutputValue значение 0.0f
672   Иначе
672     Если (CurveModelForAdd->GetNumKeys() == 1)
675       Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModelForAdd->GetAllKeys();
677       Объявляет — TArray<FKeyPosition> KeyPositions;
678       Вызывает KeyPositions.AddDefaulted()
679       Вызывает CurveModelForAdd->GetKeyPositions(KeyHandles, KeyPositions)
681       Записывает в NewKeyPosition.InputValue значение KeyPositions[0].InputValue + 1
682       Записывает в NewKeyPosition.OutputValue значение KeyPositions[0].OutputValue
684     Иначе
686       Объявляет — TArray<FKeyHandlePositionPair> SortedKeyHandlePositionPairs;
687       Вызывает GetSortedKeyHandlessAndPositionsForModel(*CurveModelForAdd, SortedKeyHandlePositionPairs)
689       Объявляет — int32 IndexToAddAfter = INDEX_NONE;
690       Если (SelectedKeyHandles.Num() > 0)
692         Цикл — for (int32 i = SortedKeyHandlePositionPairs.Num() - 1; i >= 0; i--)
694           Если (SelectedKeyHandles.Contains(SortedKeyHandlePositionPairs[i].Handle))
696             Записывает в IndexToAddAfter значение i
697             Выходит из ближайшего цикла или switch — break;
702       Если (IndexToAddAfter == INDEX_NONE)
704         Записывает в IndexToAddAfter значение SortedKeyHandlePositionPairs.Num() - 1
707       Если (IndexToAddAfter == SortedKeyHandlePositionPairs.Num() - 1)
709         Объявляет — const FKeyPosition& TargetKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter].Position;
710         Объявляет — const FKeyPosition& PreviousKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter - 1].Position;
711         Записывает в NewKeyPosition.InputValue значение TargetKeyPosition.InputValue + (TargetKeyPosition.InputValue - PreviousKeyPosition.InputValue)
712         Записывает в NewKeyPosition.OutputValue значение TargetKeyPosition.OutputValue + (TargetKeyPosition.OutputValue - PreviousKeyPosition.OutputValue)
714       Иначе
716         Объявляет — const FKeyPosition& TargetKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter].Position;
717         Объявляет — const FKeyPosition& NextKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter + 1].Position;
718         Записывает в NewKeyPosition.InputValue значение TargetKeyPosition.InputValue + ((NextKeyPosition.InputValue - TargetKeyPosition.InputValue) / 2)
719         Записывает в NewKeyPosition.OutputValue значение TargetKeyPosition.OutputValue + ((NextKeyPosition.OutputValue - TargetKeyPosition.OutputValue) / 2)
723   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddKey", "Add Key"));
724   Объявляет — TOptional<FKeyHandle> NewKeyHandle = CurveModelForAdd->AddKey(NewKeyPosition, NewKeyAttributes);
725   Если (NewKeyHandle.IsSet())
727     Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
728     Вызывает CurveEditorSelection.Clear()
729     Вызывает CurveEditorSelection.Add(CurveModelIdForAdd.GetValue(), ECurvePointType::Key, NewKeyHandle.GetValue())
731     Объявляет — TArray<FCurveModelID> CurvesToFit;
732     Вызывает CurvesToFit.Add(CurveModelIdForAdd.GetValue())
733     Вызывает CurveEditor->ZoomToFitCurves(CurvesToFit)
736 Возвращает FReply::Handled()
```

<a id="sym-393335"></a>

## __anon570375410111::SNiagaraDistributionCurveKeySelector::DeleteKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 739 · function

```
FReply __anon570375410111::SNiagaraDistributionCurveKeySelector::DeleteKeyClicked()
```

AST · строки 739–743

```
741 Вызывает CurveEditor->DeleteSelection()
742 Возвращает FReply::Handled()
```

<a id="sym-393336"></a>

## SNiagaraDistributionCurveEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 752 · function

```
void SNiagaraDistributionCurveEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 752–865

```
754 Записывает в DistributionAdapter значение InDistributionAdapter
755 Записывает в CurveEditorOptions значение InArgs._CurveEditorOptions
757 Если (CurveEditorOptions == nullptr)
759   Записывает в CurveEditorOptions значение MakeShared<FNiagaraDistributionCurveEditorOptions>()
762 Если (CurveEditorOptions->GetNeedsInitializeView())
764   Вызывает InitializeView()
767 Объявляет — UNiagaraEditorSettings* EditorSettings = GetMutableDefault<UNiagaraEditorSettings>();
769 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
771 Объявляет — FCurveEditorInitParams InitParams;
772 Вызывает CurveEditor->InitCurveEditor(InitParams)
773 Записывает в CurveEditor->InputSnapEnabledAttribute значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(EditorSettings, &UNiagaraEditorSettings::IsCurveInputSnapEnabled))
774 Записывает в CurveEditor->OutputSnapEnabledAttribute значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(EditorSettings, &UNiagaraEditorSettings::IsCurveOutputSnapEnabled))
775 Вызывает CurveEditor->OnInputSnapEnabledChanged.BindUObject(EditorSettings, &UNiagaraEditorSettings::SetCurveInputSnapEnabled)
776 Вызывает CurveEditor->OnOutputSnapEnabledChanged.BindUObject(EditorSettings, &UNiagaraEditorSettings::SetCurveOutputSnapEnabled)
777 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
780 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds = MakeUnique<FNiagaraDistributionCurveEditorBounds>(CurveEditorOptions.ToSharedRef());
781 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
783 Объявляет — const int NumChannels = DistributionAdapter->GetNumChannels();
784 Объявляет — const bool bIsSingleCurve = NumChannels == 1;
786 Записывает в CurveEditorPanel значение SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .MinimumViewPanelHeight(50.0f) .TreeContent() [ bIsSingleCurve ? SNullWidget::NullWidget : SAssignNew(CurveEditorTree, SCurveEditorTree, CurveEditor).SelectColumnWidth(0) ]
794 Объявляет — TArray<FCurveEditorTreeItemID> TreeItemIds;
795 Цикл — for (int iChannel=0; iChannel < NumChannels; ++iChannel)
797   Объявляет — TSharedRef<FNiagaraDistributionCurveEditorDetailsTreeItem> TreeItem = MakeShared<FNiagaraDistributionCurveEditorDetailsTreeItem>();
798   Вызывает TreeItem->Initialize(DistributionAdapter.ToSharedRef(), iChannel)
799   Объявляет — FCurveEditorTreeItem* NewItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID::Invalid());
800   Вызывает NewItem->SetStrongItem(TreeItem)
801   Вызывает TreeItemIds.Add(NewItem->GetID())
802   Перебор — for (const FCurveModelID& CurveModel : NewItem->GetOrCreateCurves(CurveEditor.Get()))
804     Вызывает CurveEditor->PinCurve(CurveModel)
808 Объявляет — const float KeySelectorLeftPadding = bIsSingleCurve ? 0 : 7;
810 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
811 Объявляет — TSharedRef<INiagaraEditorWidgetProvider> WidgetProvider = NiagaraEditorModule.GetWidgetProvider();
813 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 3) [ CreateToolbarWidget() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalResizeBox) .ContentHeight(CurveEditorOptions.ToSharedRef(), &FNiagaraDistributionCurveEditorOptions::GetHeight) .ContentHeightChanged(CurveEditorOptions.ToSharedRef(), &FNiagaraDistributionCurveEditorOptions::SetHeight) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 0, 0, 5) [ CurveEditorPanel.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(KeySelectorLeftPadding, 0, 8, 0) [ WidgetProvider->CreateCurveKeySelector(CurveEditor, TreeItemIds, CurveEditorTree) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(STextBlock) .Text(LOCTEXT("KeyLabel", "Key Data")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ CurveEditorPanel->GetKeyDetailsView().ToSharedRef() ] ] ] ] ]
```

<a id="sym-393337"></a>

## SNiagaraDistributionCurveEditor::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 867 · function

```
void SNiagaraDistributionCurveEditor::InitializeView()
```

AST · строки 867–936

```
869 Объявляет — bool bHasKeys = false;
870 Объявляет — float ViewMinInput = TNumericLimits<float>::Max();
871 Объявляет — float ViewMaxInput = TNumericLimits<float>::Lowest();
872 Объявляет — float ViewMinOutput = TNumericLimits<float>::Max();
873 Объявляет — float ViewMaxOutput = TNumericLimits<float>::Lowest();
875 Цикл — for (int i=0; i < DistributionAdapter->GetNumChannels(); ++i)
877   Объявляет — const FRealCurve* Curve = DistributionAdapter->GetCurveValue(i);
878   Цикл — for (auto KeyIterator = Curve->GetKeyHandleIterator(); KeyIterator; ++KeyIterator)
880     Объявляет — float KeyTime = Curve->GetKeyTime(*KeyIterator);
881     Объявляет — float KeyValue = Curve->GetKeyValue(*KeyIterator);
882     Записывает в ViewMinInput значение FMath::Min(ViewMinInput, KeyTime)
883     Записывает в ViewMaxInput значение FMath::Max(ViewMaxInput, KeyTime)
884     Записывает в ViewMinOutput значение FMath::Min(ViewMinOutput, KeyValue)
885     Записывает в ViewMaxOutput значение FMath::Max(ViewMaxOutput, KeyValue)
886     Записывает в bHasKeys значение true
890 Если (bHasKeys == false)
892   Записывает в ViewMinInput значение 0
893   Записывает в ViewMaxInput значение 1
894   Записывает в ViewMinOutput значение 0
895   Записывает в ViewMaxOutput значение 1
898 Если (FMath::IsNearlyEqual(ViewMinInput, ViewMaxInput))
900   Если (FMath::IsWithinInclusive(ViewMinInput, 0.0f, 1.0f))
902     Записывает в ViewMinInput значение 0
903     Записывает в ViewMaxInput значение 1
905   Иначе
907     Обновляет ViewMinInput операцией -= с 0.5f
908     Обновляет ViewMaxInput операцией += с 0.5f
912 Если (FMath::IsNearlyEqual(ViewMinOutput, ViewMaxOutput))
914   Если (FMath::IsWithinInclusive(ViewMinOutput, 0.0f, 1.0f))
916     Записывает в ViewMinOutput значение 0
917     Записывает в ViewMaxOutput значение 1
919   Иначе
921     Обновляет ViewMinOutput операцией -= с 0.5f
922     Обновляет ViewMaxOutput операцией += с 0.5f
926 Объявляет — float ViewInputRange = ViewMaxInput - ViewMinInput;
927 Объявляет — float ViewOutputRange = ViewMaxOutput - ViewMinOutput;
928 Объявляет — float ViewInputPadding = ViewInputRange * .05f;
929 Объявляет — float ViewOutputPadding = ViewOutputRange * .05f;
931 Вызывает CurveEditorOptions->InitializeView( ViewMinInput - ViewInputPadding, ViewMaxInput + ViewInputPadding, ViewMinOutput - ViewOutputPadding, ViewMaxOutput + ViewOutputPadding)
```

<a id="sym-393338"></a>

## SNiagaraDistributionCurveEditor::CreateToolbarWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 938 · function

```
TSharedRef<SWidget> SNiagaraDistributionCurveEditor::CreateToolbarWidget()
```

AST · строки 938–994

```
940 Объявляет — FToolBarBuilder ToolBarBuilder(CurveEditor->GetCommands(), FMultiBoxCustomization::None, nullptr, true);
941 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), "CurveEditorToolBar")
942 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleInputSnapping)
943 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleOutputSnapping)
944 Вызывает ToolBarBuilder.AddSeparator()
945 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().FlipCurveHorizontal)
946 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().FlipCurveVertical)
947 Вызывает ToolBarBuilder.AddSeparator()
949 Объявляет — const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>();
950 Если (EditorSettings->GetCurveTemplates().Num() > 0)
952   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
953   Объявляет — TSharedRef<INiagaraEditorWidgetProvider> WidgetProvider = NiagaraEditorModule.GetWidgetProvider();
955   Вызывает ToolBarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(3, 0, 5, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CurveTemplateLabel", "Templates")) ] )
965   Перебор — for (const FNiagaraCurveTemplate& CurveTemplate : EditorSettings->GetCurveTemplates())
967     Объявляет — UCurveFloat* FloatCurveAsset = Cast<UCurveFloat>(CurveTemplate.CurveAsset.TryLoad());
968     Если (FloatCurveAsset == nullptr)
970       Переходит к следующей итерации — continue;
973     Объявляет — FText CurveDisplayName = CurveTemplate.DisplayNameOverride.IsEmpty() ? FText::FromName(FloatCurveAsset->GetFName()) //FText::FromString(FName::NameToDisplayString(FloatCurveAsset->GetName(), false)) : FText::FromString(CurveTemplate.DisplayNameOverride);
978     Объявляет — TWeakObjectPtr<UCurveFloat> WeakCurveAsset(FloatCurveAsset);
979     Вызывает ToolBarBuilder.AddWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraDistributionCurveEditor::ApplyCurveTemplate, WeakCurveAsset) .ToolTipText(FText::Format(LOCTEXT("ApplyCurveTemplateFormat", "{0}\nClick to apply this template to the selected curves."), CurveDisplayName)) .ContentPadding(FMargin(3, 10, 3, 0)) .Content() [ WidgetProvider->CreateCurveThumbnail(FloatCurveAsset->FloatCurve) ] )
993 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-393339"></a>

## SNiagaraDistributionCurveEditor::ApplyCurveTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.cpp, строка 996 · function

```
FReply SNiagaraDistributionCurveEditor::ApplyCurveTemplate(TWeakObjectPtr<UCurveFloat> WeakCurveAsset)
```

AST · строки 996–1056

```
998 Объявляет — UCurveFloat* FloatCurveAsset = WeakCurveAsset.Get();
999 Если (FloatCurveAsset != nullptr)
1001   Объявляет — TArray<FCurveModelID> CurveModelIdsToSet;
1002   Если (CurveEditor->GetRootTreeItems().Num() == 1)
1004     Объявляет — const FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(CurveEditor->GetRootTreeItems()[0]);
1005     Перебор — for (const FCurveModelID& CurveModelId : TreeItem.GetCurves())
1007       Вызывает CurveModelIdsToSet.Add(CurveModelId)
1010   Иначе
1012     Перебор — for (const TPair<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& TreeItemSelectionState : CurveEditor->GetTreeSelection())
1014       Если (TreeItemSelectionState.Value != ECurveEditorTreeSelectionState::None)
1016         Объявляет — const FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(TreeItemSelectionState.Key);
1017         Перебор — for (const FCurveModelID& CurveModelId : TreeItem.GetCurves())
1019           Вызывает CurveModelIdsToSet.Add(CurveModelId)
1025   Если (CurveModelIdsToSet.Num() > 0)
1027     Объявляет — FScopedTransaction ApplyTemplateTransaction(LOCTEXT("ApplyCurveTemplateTransaction", "Apply curve template"));
1028     Перебор — for (const FCurveModelID& CurveModelId : CurveModelIdsToSet)
1030       Объявляет — FCurveModel* CurveModel = CurveEditor->GetCurves()[CurveModelId].Get();
1031       Если (CurveModel != nullptr)
1033         Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModel->GetAllKeys();
1034         Вызывает CurveModel->RemoveKeys(KeyHandles, 0.0)
1036         Объявляет — const FRichCurve& FloatCurve = FloatCurveAsset->FloatCurve;
1037         Цикл — for (auto KeyIterator = FloatCurve.GetKeyHandleIterator(); KeyIterator; ++KeyIterator)
1039           Объявляет — const FRichCurveKey& Key = FloatCurve.GetKey(*KeyIterator);
1040           Объявляет — FKeyPosition KeyPosition;
1041           Записывает в KeyPosition.InputValue значение Key.Time
1042           Записывает в KeyPosition.OutputValue значение Key.Value
1043           Объявляет — FKeyAttributes KeyAttributes;
1044           Вызывает KeyAttributes.SetInterpMode(Key.InterpMode)
1045           Вызывает KeyAttributes.SetTangentMode(Key.TangentMode)
1046           Вызывает KeyAttributes.SetArriveTangent(Key.ArriveTangent)
1047           Вызывает KeyAttributes.SetLeaveTangent(Key.LeaveTangent)
1048           Вызывает CurveModel->AddKey(KeyPosition, KeyAttributes)
1052     Вызывает CurveEditor->ZoomToFit()
1055 Возвращает FReply::Handled()
```

<a id="sym-393340"></a>

## FNiagaraDistributionCurveEditorOptions::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 17 · function

```
void FNiagaraDistributionCurveEditorOptions::InitializeView(float InViewMinInput,float InViewMaxInput,float InViewMinOutput,float InViewMaxOutput)
```

AST · строки 17–24

```
19 Записывает в ViewMinInput значение InViewMinInput
20 Записывает в ViewMaxInput значение InViewMaxInput
21 Записывает в ViewMinOutput значение InViewMinOutput
22 Записывает в ViewMaxOutput значение InViewMaxOutput
23 Записывает в bNeedsInitializeView значение false
```

<a id="sym-393341"></a>

## FNiagaraDistributionCurveEditorOptions::GetNeedsInitializeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 26 · function

```
bool FNiagaraDistributionCurveEditorOptions::GetNeedsInitializeView() const
```

AST · строки 26–26

```
26 Возвращает bNeedsInitializeView
```

<a id="sym-393342"></a>

## FNiagaraDistributionCurveEditorOptions::GetViewMinInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 28 · function

```
float FNiagaraDistributionCurveEditorOptions::GetViewMinInput() const
```

AST · строки 28–28

```
28 Возвращает ViewMinInput
```

<a id="sym-393343"></a>

## FNiagaraDistributionCurveEditorOptions::GetViewMaxInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 29 · function

```
float FNiagaraDistributionCurveEditorOptions::GetViewMaxInput() const
```

AST · строки 29–29

```
29 Возвращает ViewMaxInput
```

<a id="sym-393344"></a>

## FNiagaraDistributionCurveEditorOptions::SetInputViewRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 30 · function

```
void FNiagaraDistributionCurveEditorOptions::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 30–30

```
30 Записывает в ViewMinInput значение InViewMinInput
30 Записывает в ViewMaxInput значение InViewMaxInput
```

<a id="sym-393345"></a>

## FNiagaraDistributionCurveEditorOptions::GetViewMinOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 32 · function

```
float FNiagaraDistributionCurveEditorOptions::GetViewMinOutput() const
```

AST · строки 32–32

```
32 Возвращает ViewMinOutput
```

<a id="sym-393346"></a>

## FNiagaraDistributionCurveEditorOptions::GetViewMaxOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 33 · function

```
float FNiagaraDistributionCurveEditorOptions::GetViewMaxOutput() const
```

AST · строки 33–33

```
33 Возвращает ViewMaxOutput
```

<a id="sym-393347"></a>

## FNiagaraDistributionCurveEditorOptions::SetOutputViewRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 34 · function

```
void FNiagaraDistributionCurveEditorOptions::SetOutputViewRange(float InViewMinOutput,float InViewMaxOutput)
```

AST · строки 34–34

```
34 Записывает в ViewMinOutput значение InViewMinOutput
34 Записывает в ViewMaxOutput значение InViewMaxOutput
```

<a id="sym-393348"></a>

## FNiagaraDistributionCurveEditorOptions::GetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 36 · function

```
bool FNiagaraDistributionCurveEditorOptions::GetIsGradientVisible() const
```

AST · строки 36–36

```
36 Возвращает bIsGradientVisible
```

<a id="sym-393349"></a>

## FNiagaraDistributionCurveEditorOptions::SetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 37 · function

```
void FNiagaraDistributionCurveEditorOptions::SetIsGradientVisible(bool bInIsGradientVisible)
```

Выполняет присваивание bIsGradientVisible из bInIsGradientVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bIsGradientVisible значение bInIsGradientVisible
```

<a id="sym-393350"></a>

## FNiagaraDistributionCurveEditorOptions::GetTimelineLength

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 39 · function

```
float FNiagaraDistributionCurveEditorOptions::GetTimelineLength() const
```

AST · строки 39–39

```
39 Возвращает ViewMaxInput - ViewMinInput
```

<a id="sym-393351"></a>

## FNiagaraDistributionCurveEditorOptions::GetHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 41 · function

```
float FNiagaraDistributionCurveEditorOptions::GetHeight() const
```

AST · строки 41–41

```
41 Возвращает Height
```

<a id="sym-393352"></a>

## FNiagaraDistributionCurveEditorOptions::SetHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 42 · function

```
void FNiagaraDistributionCurveEditorOptions::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в Height значение InHeight
```

<a id="sym-393353"></a>

## SNiagaraDistributionCurveEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 59 · function

```
SNiagaraDistributionCurveEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionCurveEditor)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-393354"></a>

## SNiagaraDistributionCurveEditor::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 61 · prototype

```
SNiagaraDistributionCurveEditor::SLATE_ARGUMENT(TSharedPtr<FNiagaraDistributionCurveEditorOptions>,CurveEditorOptions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393355"></a>

## SNiagaraDistributionCurveEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 64 · prototype

```
void SNiagaraDistributionCurveEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InCurveEditorAdapter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393336)

<a id="sym-393356"></a>

## SNiagaraDistributionCurveEditor::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 67 · prototype

```
void SNiagaraDistributionCurveEditor::InitializeView()
```

[Разбор связанной реализации](symbols-0394.md#sym-393337)

<a id="sym-393357"></a>

## SNiagaraDistributionCurveEditor::CreateToolbarWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 68 · prototype

```
TSharedRef<SWidget> SNiagaraDistributionCurveEditor::CreateToolbarWidget()
```

[Разбор связанной реализации](symbols-0394.md#sym-393338)

<a id="sym-393358"></a>

## SNiagaraDistributionCurveEditor::ApplyCurveTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionCurveEditor.h, строка 69 · prototype

```
FReply SNiagaraDistributionCurveEditor::ApplyCurveTemplate(TWeakObjectPtr<UCurveFloat> WeakCurveAsset)
```

[Разбор связанной реализации](symbols-0394.md#sym-393339)

<a id="sym-393359"></a>

## SNiagaraDistributionModeSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 42 · function

```
SNiagaraDistributionModeSelector::SLATE_BEGIN_ARGS(SNiagaraDistributionModeSelector)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-393360"></a>

## SNiagaraDistributionModeSelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 43 · prototype

```
SNiagaraDistributionModeSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393361"></a>

## SNiagaraDistributionModeSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 45 · function

```
void SNiagaraDistributionModeSelector::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 45–58

```
47 Записывает в DistributionAdapter значение InDistributionAdapter
48 Вызывает SComboButton::Construct(SComboButton::FArguments() .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(0)) .OnGetMenuContent(this, &SNiagaraDistributionModeSelector::OnGetMenuContent) .ButtonContent() [ SNew(SImage) .Image(this, &SNiagaraDistributionModeSelector::GetModeIcon) .ToolTipText(this, &SNiagaraDistributionModeSelector::GetModeToolTip) ])
```

<a id="sym-393362"></a>

## SNiagaraDistributionModeSelector::GetModeIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 61 · function

```
const FSlateBrush * SNiagaraDistributionModeSelector::GetModeIcon() const
```

AST · строки 61–65

```
63 Вызывает UpdateCachedValues()
64 Возвращает ModeIconCache
```

<a id="sym-393363"></a>

## SNiagaraDistributionModeSelector::GetModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 67 · function

```
FText SNiagaraDistributionModeSelector::GetModeToolTip() const
```

AST · строки 67–71

```
69 Вызывает UpdateCachedValues()
70 Возвращает ModeToolTipCache
```

<a id="sym-393364"></a>

## SNiagaraDistributionModeSelector::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 73 · function

```
TSharedRef<SWidget> SNiagaraDistributionModeSelector::OnGetMenuContent()
```

AST · строки 73–95

```
75 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
76 Объявляет — TArray<ENiagaraDistributionEditorMode> SupportedModes;
77 Вызывает DistributionAdapter->GetSupportedDistributionModes(SupportedModes)
78 Перебор — for (ENiagaraDistributionEditorMode SupportedMode : SupportedModes)
80   Вызывает MenuBuilder.AddMenuEntry( FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName(SupportedMode), FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(SupportedMode), FNiagaraDistributionEditorUtilities::DistributionModeToIcon(SupportedMode), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDistributionModeSelector::DistributionModeSelected, SupportedMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNiagaraDistributionModeSelector::IsDistributionModeSelected, SupportedMode) ), NAME_None, EUserInterfaceActionType::RadioButton )
94 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393365"></a>

## SNiagaraDistributionModeSelector::UpdateCachedValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 97 · function

```
void SNiagaraDistributionModeSelector::UpdateCachedValues() const
```

AST · строки 97–108

```
99 Объявляет — ENiagaraDistributionEditorMode CurrentMode = DistributionAdapter->GetDistributionMode();
100 Если (ModeCache.IsSet() == false || ModeCache.GetValue() != CurrentMode)
102   Записывает в ModeCache значение CurrentMode
103   Записывает в ModeIconCache значение FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush(CurrentMode)
104   Записывает в ModeToolTipCache значение FText::Format(LOCTEXT("ModeSelectorToolTip", "{0} - {1}"), FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName(CurrentMode), FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(CurrentMode))
```

<a id="sym-393366"></a>

## SNiagaraDistributionModeSelector::IsDistributionModeSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 110 · function

```
bool SNiagaraDistributionModeSelector::IsDistributionModeSelected(ENiagaraDistributionEditorMode InSelectedMode) const
```

AST · строки 110–114

```
112 Вызывает UpdateCachedValues()
113 Возвращает ModeCache == InSelectedMode
```

<a id="sym-393367"></a>

## SNiagaraDistributionModeSelector::DistributionModeSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 116 · function

```
void SNiagaraDistributionModeSelector::DistributionModeSelected(ENiagaraDistributionEditorMode InSelectedMode)
```

AST · строки 116–120

```
118 Вызывает DistributionAdapter->SetDistributionMode(InSelectedMode)
119 Вызывает UpdateCachedValues()
```

<a id="sym-393368"></a>

## SNiagaraDistributionBindingEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 133 · function

```
SNiagaraDistributionBindingEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionBindingEditor)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-393369"></a>

## SNiagaraDistributionBindingEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 134 · prototype

```
SNiagaraDistributionBindingEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393370"></a>

## SNiagaraDistributionBindingEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 136 · function

```
void SNiagaraDistributionBindingEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 136–153

```
138 Записывает в DistributionAdapter значение InDistributionAdapter
140 Операция — ChildSlot [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(0)) .OnGetMenuContent(this, &SNiagaraDistributionBindingEditor::OnGetMenuContent) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &SNiagaraDistributionBindingEditor::GetBindingName) .IsReadOnly(true) ] ]
```

<a id="sym-393371"></a>

## SNiagaraDistributionBindingEditor::GetBindingName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 156 · function

```
FName SNiagaraDistributionBindingEditor::GetBindingName() const
```

AST · строки 156–160

```
158 Объявляет — FNiagaraVariableBase Binding = DistributionAdapter->GetBindingValue();
159 Возвращает Binding.IsValid() ? Binding.GetName() : NAME_None
```

<a id="sym-393372"></a>

## SNiagaraDistributionBindingEditor::SetBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 162 · function

```
void SNiagaraDistributionBindingEditor::SetBinding(FNiagaraVariableBase Binding)
```

Передаёт управление DistributionAdapter->SetBindingValue с аргументами Binding. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает DistributionAdapter->SetBindingValue(Binding)
```

<a id="sym-393373"></a>

## SNiagaraDistributionBindingEditor::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 167 · function

```
TSharedRef<SWidget> SNiagaraDistributionBindingEditor::OnGetMenuContent()
```

AST · строки 167–211

```
169 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
171 Объявляет — const TArray<FNiagaraVariableBase> AvailableBindings = DistributionAdapter->GetAvailableBindings();
172 Если (AvailableBindings.Num() > 0)
174   Перебор — for (const FNiagaraVariableBase& Variable : AvailableBindings)
176     Объявляет — TSharedRef<SWidget> Widget = SNew(SNiagaraParameterName) .ParameterName(Variable.GetName()) .IsReadOnly(true);
180     Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDistributionBindingEditor::SetBinding, Variable) ), Widget )
188 Иначе
190   Объявляет — const FNiagaraTypeDefinition AllowedTypeDef = DistributionAdapter->GetExpressionTypeDef();
191   Если (AllowedTypeDef.IsValid())
193     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("NoBindings", "No bindings of type '{0}' found"), AllowedTypeDef.GetNameText()), LOCTEXT("NoBindingsDesc", "No bindings for the property type were found."), FSlateIcon(), FUIAction() )
200   Иначе
202     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InvalidTypeDef", "Bindings Unavailable"), LOCTEXT("InvalidTypeDefDesc", "Bindings can not be set on this property."), FSlateIcon(), FUIAction() )
210 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393374"></a>

## SNiagaraDistributionValueEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 220 · function

```
SNiagaraDistributionValueEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionValueEditor)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-393375"></a>

## SNiagaraDistributionValueEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 221 · prototype

```
SNiagaraDistributionValueEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393376"></a>

## SNiagaraDistributionValueEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 223 · function

```
void SNiagaraDistributionValueEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 223–329

```
225 Записывает в DistributionAdapter значение InDistributionAdapter
226 Объявляет — bool bIsUniform = FNiagaraDistributionEditorUtilities::IsUniform(DistributionAdapter->GetDistributionMode());
227 Объявляет — bool bIsColor = FNiagaraDistributionEditorUtilities::IsColor(DistributionAdapter->GetDistributionMode());
228 Объявляет — bool bIsConstant = FNiagaraDistributionEditorUtilities::IsConstant(DistributionAdapter->GetDistributionMode());
229 Объявляет — bool bLayoutHorizontal = bIsUniform || bIsColor;
231 Объявляет — static const FText MinLabelText = LOCTEXT("MinLabel", "Min");
232 Объявляет — static const FText MaxLabelText = LOCTEXT("MaxLabel", "Max");
234 Объявляет — TSharedPtr<SWidget> ChildWidget;
235 Если (bIsConstant)
237   Объявляет — TSharedPtr<SWidget> ValueWidget;
238   Если (bIsUniform)
240     Записывает в ValueWidget значение ConstructCustomizableFloatWidget(0, 0)
242   Иначе
242     Если (bIsColor)
244       Записывает в ValueWidget значение ConstructColorWidget(DistributionAdapter->GetNumChannels(), 0, true, FText())
246     Иначе
248       Записывает в ValueWidget значение ConstructVectorWidget(DistributionAdapter->GetNumChannels(), 0)
250   Записывает в ChildWidget значение SNew(SBox) .HAlign(HAlign_Left) [ ValueWidget.ToSharedRef() ]
256 Иначе
258   Если (bIsUniform)
260     Записывает в ChildWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 10, 0) [ ConstructFloatWidget(0, 0, MinLabelText) ] + SHorizontalBox::Slot() [ ConstructFloatWidget(0, 1, MaxLabelText) ]
271   Иначе
271     Если (bIsColor)
273       Записывает в ChildWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ ConstructColorWidget(DistributionAdapter->GetNumChannels(), 0, true, MinLabelText) ] + SHorizontalBox::Slot() .AutoWidth() [ ConstructColorWidget(DistributionAdapter->GetNumChannels(), 1, false, MaxLabelText) ]
286     Иначе
288       Если (bIsConstant)
290         Записывает в ChildWidget значение ConstructVectorWidget(DistributionAdapter->GetNumChannels(), 0)
292       Иначе
294         Записывает в ChildWidget значение SNew(SGridPanel) .FillColumn(1, 1) + SGridPanel::Slot(0, 0) .VAlign(VAlign_Center) .Padding(0, 0, 5, 3) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(MinLabelText) ] + SGridPanel::Slot(1, 0) .Padding(0, 0, 0, 3) [ ConstructVectorWidget(DistributionAdapter->GetNumChannels(), 0) ] + SGridPanel::Slot(0, 1) .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(MaxLabelText) ] + SGridPanel::Slot(1, 1) [ ConstructVectorWidget(DistributionAdapter->GetNumChannels(), 1) ]
325 Операция — ChildSlot [ ChildWidget.ToSharedRef() ]
```

<a id="sym-393377"></a>

## SNiagaraDistributionValueEditor::GetColorComponentsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 332 · function

```
bool SNiagaraDistributionValueEditor::GetColorComponentsExpanded() const
```

AST · строки 332–335

```
334 Возвращает bColorComponentsExpanded
```

<a id="sym-393378"></a>

## SNiagaraDistributionValueEditor::ColorComponentsExandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 337 · function

```
void SNiagaraDistributionValueEditor::ColorComponentsExandedChanged(bool bExpanded)
```

Выполняет присваивание bColorComponentsExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в bColorComponentsExpanded значение bExpanded
```

<a id="sym-393379"></a>

## SNiagaraDistributionValueEditor::ConstructFloatWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 342 · function

```
TSharedRef<SWidget> SNiagaraDistributionValueEditor::ConstructFloatWidget(int32 ChannelIndex,int32 ValueIndex,FText LabelText)
```

AST · строки 342–372

```
344 Объявляет — TSharedRef<SWidget> LabelWidget = LabelText.IsEmpty() ? SNullWidget::NullWidget : SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LabelText);
349 Объявляет — EUnit DisplayUnit = DistributionAdapter->GetDisplayUnit();
351 Возвращает SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraDistributionValueEditor::GetValue, ChannelIndex, ValueIndex) .OnValueChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, ChannelIndex, ValueIndex) .OnValueCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, ChannelIndex, ValueIndex) .OnBeginSliderMovement(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndSliderMovement(this, &SNiagaraDistributionValueEditor::EndValueChange) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .BroadcastValueChangesPerKey(false) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<float>(DisplayUnit))) .MinDesiredValueWidth(SNiagaraDistributionEditor::DefaultInputSize - 18) .LabelVAlign(EVerticalAlignment::VAlign_Center) .Label() [ LabelWidget ]
```

<a id="sym-393380"></a>

## SNiagaraDistributionValueEditor::ConstructCustomizableFloatWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 374 · function

```
TSharedRef<SWidget> SNiagaraDistributionValueEditor::ConstructCustomizableFloatWidget(int32 ChannelIndex,int32 ValueIndex)
```

AST · строки 374–385

```
376 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FNiagaraEditorModule::Get();
377 Объявляет — TSharedPtr<INiagaraEditorTypeUtilities> TypeUtilities = NiagaraEditorModule.GetTypeUtilities(FNiagaraTypeDefinition::GetFloatDef());
378 Объявляет — FNiagaraInputParameterCustomization WidgetCustomization = DistributionAdapter->GetWidgetCustomization();
379 Объявляет — EUnit DisplayUnit = DistributionAdapter->GetDisplayUnit();
380 Возвращает SNew(SNiagaraFloatParameterEditor, DisplayUnit, WidgetCustomization) .Value(this, &SNiagaraDistributionValueEditor::GetValueFloat, ChannelIndex, ValueIndex) .OnValueChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, ChannelIndex, ValueIndex) .OnBeginValueChange(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndValueChange(this, &SNiagaraDistributionValueEditor::EndValueChange)
```

<a id="sym-393381"></a>

## SNiagaraDistributionValueEditor::ConstructVectorWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 391 · function

```
TSharedRef<SWidget> SNiagaraDistributionValueEditor::ConstructVectorWidget(int32 ChannelCount,int32 ValueIndex)
```

AST · строки 391–473

```
393 Объявляет — const EUnit DisplayUnit = DistributionAdapter->GetDisplayUnit();
394 Если (ChannelCount == 2)
396   Возвращает SNew(SBox) .MinDesiredWidth(2 * SNiagaraDistributionEditor::DefaultInputSize) [ SNew(SNumericVectorInputBox2) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .AllowSpin(true) .bColorAxisLabels(true) .X(this, &SNiagaraDistributionValueEditor::GetValue, 0, ValueIndex) .XDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 0) .OnXChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 0, ValueIndex) .OnXCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 0, ValueIndex) .Y(this, &SNiagaraDistributionValueEditor::GetValue, 1, ValueIndex) .YDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 1) .OnYChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 1, ValueIndex) .OnYCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 1, ValueIndex) .OnBeginSliderMovement(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndSliderMovement(this, &SNiagaraDistributionValueEditor::EndValueChange) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<float>(DisplayUnit))) ]
416 Если (ChannelCount == 3)
418   Возвращает SNew(SBox) .MinDesiredWidth(3 * SNiagaraDistributionEditor::DefaultInputSize) [ SNew(SNumericVectorInputBox3) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .AllowSpin(true) .bColorAxisLabels(true) .X(this, &SNiagaraDistributionValueEditor::GetValue, 0, ValueIndex) .XDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 0) .OnXChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 0, ValueIndex) .OnXCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 0, ValueIndex) .Y(this, &SNiagaraDistributionValueEditor::GetValue, 1, ValueIndex) .YDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 1) .OnYChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 1, ValueIndex) .OnYCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 1, ValueIndex) .Z(this, &SNiagaraDistributionValueEditor::GetValue, 2, ValueIndex) .ZDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 2) .OnZChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 2, ValueIndex) .OnZCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 2, ValueIndex) .OnBeginSliderMovement(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndSliderMovement(this, &SNiagaraDistributionValueEditor::EndValueChange) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<float>(DisplayUnit))) ]
442 Если (ChannelCount == 4)
444   Возвращает SNew(SBox) .MinDesiredWidth(4 * SNiagaraDistributionEditor::DefaultInputSize) [ SNew(SNumericVectorInputBox4) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .AllowSpin(true) .bColorAxisLabels(true) .X(this, &SNiagaraDistributionValueEditor::GetValue, 0, ValueIndex) .XDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 0) .OnXChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 0, ValueIndex) .OnXCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 0, ValueIndex) .Y(this, &SNiagaraDistributionValueEditor::GetValue, 1, ValueIndex) .YDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 1) .OnYChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 1, ValueIndex) .OnYCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 1, ValueIndex) .Z(this, &SNiagaraDistributionValueEditor::GetValue, 2, ValueIndex) .ZDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 2) .OnZChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 2, ValueIndex) .OnZCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 2, ValueIndex) .W(this, &SNiagaraDistributionValueEditor::GetValue, 3, ValueIndex) .WDisplayName(this, &SNiagaraDistributionValueEditor::GetChannelDisplayName, 3) .OnWChanged(this, &SNiagaraDistributionValueEditor::ValueChanged, 3, ValueIndex) .OnWCommitted(this, &SNiagaraDistributionValueEditor::ValueCommitted, 3, ValueIndex) .OnBeginSliderMovement(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndSliderMovement(this, &SNiagaraDistributionValueEditor::EndValueChange) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<float>(DisplayUnit))) ]
472 Возвращает SNullWidget::NullWidget
```

<a id="sym-393382"></a>

## SNiagaraDistributionValueEditor::ConstructColorWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 475 · function

```
TSharedRef<SWidget> SNiagaraDistributionValueEditor::ConstructColorWidget(int32 ChannelCount,int32 ValueIndex,bool bShowExpander,FText LabelText)
```

AST · строки 475–489

```
477 Возвращает SNew(SNiagaraColorEditor) .ShowAlpha(ChannelCount == 4) .ShowExpander(bShowExpander) .ExpandComponents(this, &SNiagaraDistributionValueEditor::GetColorComponentsExpanded) .Color(this, &SNiagaraDistributionValueEditor::GetColorValue, ValueIndex) .LabelText(LabelText) .MinDesiredColorBlockWidth(SNiagaraDistributionEditor::DefaultInputSize) .OnColorChanged(this, &SNiagaraDistributionValueEditor::ColorValueChanged, ValueIndex) .OnBeginEditing(this, &SNiagaraDistributionValueEditor::BeginValueChange) .OnEndEditing(this, &SNiagaraDistributionValueEditor::EndValueChange, 0.0f) .OnCancelEditing(this, &SNiagaraDistributionValueEditor::CancelValueChange, ValueIndex) .OnExpandComponentsChanged(this, &SNiagaraDistributionValueEditor::ColorComponentsExandedChanged)
```

<a id="sym-393383"></a>

## SNiagaraDistributionValueEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 491 · function

```
TOptional<float> SNiagaraDistributionValueEditor::GetValue(int32 ChannelIndex,int32 ValueIndex) const
```

Возвращает результат DistributionAdapter->GetConstantOrRangeValue с аргументами ChannelIndex, ValueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает DistributionAdapter->GetConstantOrRangeValue(ChannelIndex, ValueIndex)
```

<a id="sym-393384"></a>

## SNiagaraDistributionValueEditor::GetValueFloat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 496 · function

```
float SNiagaraDistributionValueEditor::GetValueFloat(int32 ChannelIndex,int32 ValueIndex) const
```

Возвращает результат DistributionAdapter->GetConstantOrRangeValue с аргументами ChannelIndex, ValueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает DistributionAdapter->GetConstantOrRangeValue(ChannelIndex, ValueIndex)
```

<a id="sym-393385"></a>

## SNiagaraDistributionValueEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 501 · function

```
void SNiagaraDistributionValueEditor::ValueChanged(float Value,int32 ChannelIndex,int32 ValueIndex)
```

Передаёт управление DistributionAdapter->SetConstantOrRangeValue с аргументами ChannelIndex, ValueIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает DistributionAdapter->SetConstantOrRangeValue(ChannelIndex, ValueIndex, Value)
```

<a id="sym-393386"></a>

## SNiagaraDistributionValueEditor::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 506 · function

```
void SNiagaraDistributionValueEditor::ValueCommitted(float Value,ETextCommit::Type CommitInfo,int32 ChannelIndex,int32 ValueIndex)
```

AST · строки 506–512

```
508 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
510   Вызывает DistributionAdapter->SetConstantOrRangeValue(ChannelIndex, ValueIndex, Value)
```

<a id="sym-393387"></a>

## SNiagaraDistributionValueEditor::GetChannelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 514 · function

```
FText SNiagaraDistributionValueEditor::GetChannelDisplayName(int32 ChannelIndex) const
```

Возвращает результат DistributionAdapter->GetChannelDisplayName с аргументами ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает DistributionAdapter->GetChannelDisplayName(ChannelIndex)
```

<a id="sym-393388"></a>

## SNiagaraDistributionValueEditor::GetColorValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 519 · function

```
FLinearColor SNiagaraDistributionValueEditor::GetColorValue(int32 ValueIndex) const
```

AST · строки 519–537

```
521 Если (DistributionAdapter->GetNumChannels() == 3)
523   Возвращает FLinearColor( DistributionAdapter->GetConstantOrRangeValue(0, ValueIndex), DistributionAdapter->GetConstantOrRangeValue(1, ValueIndex), DistributionAdapter->GetConstantOrRangeValue(2, ValueIndex))
528 Иначе
528   Если (DistributionAdapter->GetNumChannels() == 4)
530     Возвращает FLinearColor( DistributionAdapter->GetConstantOrRangeValue(0, ValueIndex), DistributionAdapter->GetConstantOrRangeValue(1, ValueIndex), DistributionAdapter->GetConstantOrRangeValue(2, ValueIndex), DistributionAdapter->GetConstantOrRangeValue(3, ValueIndex))
536 Возвращает FLinearColor::White
```

<a id="sym-393389"></a>

## SNiagaraDistributionValueEditor::ColorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 539 · function

```
void SNiagaraDistributionValueEditor::ColorValueChanged(FLinearColor InColorValue,int32 ValueIndex)
```

Передаёт управление UpdateColorValue с аргументами ValueIndex, InColorValue. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает UpdateColorValue(ValueIndex, InColorValue)
```

<a id="sym-393390"></a>

## SNiagaraDistributionValueEditor::BeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 544 · function

```
void SNiagaraDistributionValueEditor::BeginValueChange()
```

Передаёт управление DistributionAdapter->BeginContinuousChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает DistributionAdapter->BeginContinuousChange()
```

<a id="sym-393391"></a>

## SNiagaraDistributionValueEditor::EndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 549 · function

```
void SNiagaraDistributionValueEditor::EndValueChange(float Value)
```

Передаёт управление DistributionAdapter->EndContinuousChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает DistributionAdapter->EndContinuousChange()
```

<a id="sym-393392"></a>

## SNiagaraDistributionValueEditor::CancelValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 554 · function

```
void SNiagaraDistributionValueEditor::CancelValueChange(FLinearColor OriginalColor,int32 ValueIndex)
```

AST · строки 554–558

```
556 Вызывает UpdateColorValue(ValueIndex, OriginalColor)
557 Вызывает DistributionAdapter->CancelContinuousChange()
```

<a id="sym-393393"></a>

## SNiagaraDistributionValueEditor::UpdateColorValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 560 · function

```
void SNiagaraDistributionValueEditor::UpdateColorValue(int32 ValueIndex,const FLinearColor & InColorValue)
```

AST · строки 560–568

```
562 Объявляет — TArray<float> ColorValues{ InColorValue.R, InColorValue.G, InColorValue.B };
563 Если (DistributionAdapter->GetNumChannels() == 4)
565   Вызывает ColorValues.Add(InColorValue.A)
567 Вызывает DistributionAdapter->SetConstantOrRangeValues(ValueIndex, ColorValues)
```

<a id="sym-393394"></a>

## FNiagaraDistributionColorCurveOwner::FNiagaraDistributionColorCurveOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 578 · function

```
FNiagaraDistributionColorCurveOwner::FNiagaraDistributionColorCurveOwner(TSharedPtr<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 578–595

```
580 Записывает в DistributionAdapter значение InDistributionAdapter
581 Если (DistributionAdapter->GetDistributionMode() == ENiagaraDistributionEditorMode::ColorGradient && DistributionAdapter->GetNumChannels() >= 3)
586   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
588     Объявляет — FRichCurve& EditCurve = EditCurves.Add_GetRef(ChannelIndex < InDistributionAdapter->GetNumChannels() ? *DistributionAdapter->GetCurveValue(ChannelIndex) : FRichCurve());
591     Вызывает ConstCurveInfos.Add(FRichCurveEditInfoConst(&EditCurve, *DistributionAdapter->GetChannelDisplayName(ChannelIndex).ToString()))
592     Вызывает CurveInfos.Add(FRichCurveEditInfo(&EditCurve, *DistributionAdapter->GetChannelDisplayName(ChannelIndex).ToString()))
```

<a id="sym-393395"></a>

## FNiagaraDistributionColorCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 598 · function

```
TArray<FRichCurveEditInfoConst> FNiagaraDistributionColorCurveOwner::GetCurves() const
```

AST · строки 598–598

```
598 Возвращает ConstCurveInfos
```

<a id="sym-393396"></a>

## FNiagaraDistributionColorCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 599 · function

```
void FNiagaraDistributionColorCurveOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 599–605

```
601 Перебор — for (const FRichCurveEditInfoConst& ConstCurve: ConstCurveInfos)
603   Вызывает Curves.Add(ConstCurve)
```

<a id="sym-393397"></a>

## FNiagaraDistributionColorCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 607 · function

```
TArray<FRichCurveEditInfo> FNiagaraDistributionColorCurveOwner::GetCurves()
```

AST · строки 607–607

```
607 Возвращает CurveInfos
```

<a id="sym-393398"></a>

## FNiagaraDistributionColorCurveOwner::ModifyOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 609 · function

```
void FNiagaraDistributionColorCurveOwner::ModifyOwner()
```

Передаёт управление DistributionAdapter->ModifyOwners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает DistributionAdapter->ModifyOwners()
```

<a id="sym-393399"></a>

## FNiagaraDistributionColorCurveOwner::GetOwners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 614 · function

```
TArray<const UObject * > FNiagaraDistributionColorCurveOwner::GetOwners() const
```

AST · строки 614–618

```
616 Объявляет — static TArray<const UObject*> Owners;
617 Возвращает Owners
```

<a id="sym-393400"></a>

## FNiagaraDistributionColorCurveOwner::MakeTransactional

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 620 · function

```
void FNiagaraDistributionColorCurveOwner::MakeTransactional()
```

AST · строки 620–620

```
620 Пустое тело функции.
```

<a id="sym-393401"></a>

## FNiagaraDistributionColorCurveOwner::OnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 622 · function

```
void FNiagaraDistributionColorCurveOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 622–633

```
624 Перебор — for (const FRichCurveEditInfo& ChangedCurveEditInfo : ChangedCurveEditInfos)
626   Объявляет — int32 CurveIndex = EditCurves.IndexOfByPredicate([ChangedCurveEditInfo] (const FRichCurve& EditCurve) { return &EditCurve == ChangedCurveEditInfo.CurveToEdit; });
628   Если (CurveIndex != INDEX_NONE && CurveIndex < DistributionAdapter->GetNumChannels())
630     Вызывает DistributionAdapter->SetCurveValue(CurveIndex, EditCurves[CurveIndex])
```

<a id="sym-393402"></a>

## FNiagaraDistributionColorCurveOwner::OnCurveChanged::__anon85b885dc0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 627 · function

```
FNiagaraDistributionColorCurveOwner::OnCurveChanged::__anon85b885dc0102(const FRichCurve& EditCurve)
```

Лямбда AST · строки 627–627

```
626 Захват лямбды — [ChangedCurveEditInfo]
627 Возвращает &EditCurve == ChangedCurveEditInfo.CurveToEdit
```

<a id="sym-393403"></a>

## FNiagaraDistributionColorCurveOwner::IsLinearColorCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 635 · function

```
bool FNiagaraDistributionColorCurveOwner::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 635–638

```
637 Возвращает true
```

<a id="sym-393404"></a>

## FNiagaraDistributionColorCurveOwner::GetLinearColorValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 640 · function

```
FLinearColor FNiagaraDistributionColorCurveOwner::GetLinearColorValue(float InTime) const
```

AST · строки 640–647

```
642 Возвращает FLinearColor( EditCurves[0].Eval(InTime), EditCurves[1].Eval(InTime), EditCurves[2].Eval(InTime), EditCurves[3].Eval(InTime))
```

<a id="sym-393405"></a>

## FNiagaraDistributionColorCurveOwner::HasAnyAlphaKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 649 · function

```
bool FNiagaraDistributionColorCurveOwner::HasAnyAlphaKeys() const
```

AST · строки 649–652

```
651 Возвращает EditCurves[3].GetNumKeys() > 0
```

<a id="sym-393406"></a>

## FNiagaraDistributionColorCurveOwner::IsValidCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 654 · function

```
bool FNiagaraDistributionColorCurveOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Возвращает результат CurveInfos.Contains с аргументами CurveInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает CurveInfos.Contains(CurveInfo)
```

<a id="sym-393407"></a>

## FNiagaraDistributionColorCurveOwner::GetCurveColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 659 · function

```
FLinearColor FNiagaraDistributionColorCurveOwner::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 659–662

```
661 Возвращает FLinearColor::White
```

<a id="sym-393408"></a>

## SNiagaraDistributionGradientEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 674 · function

```
SNiagaraDistributionGradientEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionGradientEditor)
```

AST · строки 674–674

```
674 Пустое тело функции.
```

<a id="sym-393409"></a>

## SNiagaraDistributionGradientEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 675 · prototype

```
SNiagaraDistributionGradientEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393410"></a>

## SNiagaraDistributionGradientEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 677 · function

```
void SNiagaraDistributionGradientEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 677–705

```
679 Записывает в DistributionAdapter значение InDistributionAdapter
680 Записывает в ColorCurveOwner значение MakeShared<FNiagaraDistributionColorCurveOwner>(DistributionAdapter)
681 Объявляет — TSharedRef<SColorGradientEditor> GradientEditor = SNew(SColorGradientEditor) .ViewMinInput(0.0f) .ViewMaxInput(1.0f) .ClampStopsToViewRange(true);
686 Вызывает GradientEditor->SetCurveOwner(ColorCurveOwner.Get())
687 Операция — ChildSlot [ SNew(SBox) .Padding(2) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GradientEditor ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraDistributionLookupValueWidget, DistributionAdapter) ] ] ]
```

<a id="sym-393411"></a>

## SNiagaraDistributionEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 712 · function

```
void SNiagaraDistributionEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 712–733

```
714 Записывает в DistributionAdapter значение InDistributionAdapter
715 Вызывает DistributionAdapter->OnDistributionEditorModeChanged().AddSP(this, &SNiagaraDistributionEditor::OnDistributionModeChanged)
716 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SNiagaraDistributionModeSelector, InDistributionAdapter) ] + SHorizontalBox::Slot() [ SAssignNew(ContentBox, SBox) [ ConstructContentForMode() ] ] ]
```

<a id="sym-393412"></a>

## SNiagaraDistributionEditor::OnDistributionModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 737 · function

```
void SNiagaraDistributionEditor::OnDistributionModeChanged()
```

AST · строки 737–740

```
739 Вызывает ContentBox->SetContent(ConstructContentForMode())
```

<a id="sym-393413"></a>

## SNiagaraDistributionEditor::ConstructContentForMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.cpp, строка 742 · function

```
TSharedRef<SWidget> SNiagaraDistributionEditor::ConstructContentForMode()
```

AST · строки 742–805

```
744 Объявляет — ENiagaraDistributionEditorMode Mode = DistributionAdapter->GetDistributionMode();
745 Если (FNiagaraDistributionEditorUtilities::IsArray(Mode))
747   Возвращает SNew(SNiagaraDistributionArrayEditor, DistributionAdapter.ToSharedRef())
749 Иначе
749   Если (FNiagaraDistributionEditorUtilities::IsBinding(Mode))
751     Возвращает SNew(SNiagaraDistributionBindingEditor, DistributionAdapter.ToSharedRef())
753   Иначе
753     Если (FNiagaraDistributionEditorUtilities::IsExpression(Mode))
755       Возвращает SNew(SNiagaraStatelessExpressionWidget, DistributionAdapter.ToSharedRef())
757     Иначе
757       Если (FNiagaraDistributionEditorUtilities::IsConstant(Mode) || FNiagaraDistributionEditorUtilities::IsRange(Mode))
759         Возвращает SNew(SNiagaraDistributionValueEditor, DistributionAdapter.ToSharedRef())
761       Иначе
761         Если (FNiagaraDistributionEditorUtilities::IsCurve(Mode))
763           Объявляет — TSharedRef<SVerticalBox> CurveBox = SNew(SVerticalBox);
765           Если (SNiagaraDistributionEditorPrivate::GUseCompactEditor)
767             Объявляет — int32 NumberOfChannels = FNiagaraDistributionEditorUtilities::IsUniform(Mode) ? 1 : DistributionAdapter->GetNumChannels();
768             Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumberOfChannels; ChannelIndex++)
770               Операция — CurveBox->AddSlot() .AutoHeight() .Padding(0, 0, 0, 3) [ SNew(SNiagaraDistributionCompactCurveEditor, DistributionAdapter.ToSharedRef(), ChannelIndex) .CurveColor(DistributionAdapter->GetChannelColor(ChannelIndex)) ]
779           Иначе
781             Операция — CurveBox->AddSlot() .AutoHeight() .Padding(0, 0, 0, 3) [ SNew(SNiagaraDistributionCurveEditor, DistributionAdapter.ToSharedRef()) ]
789           Операция — CurveBox->AddSlot() .AutoHeight() [ SNew(SNiagaraDistributionLookupValueWidget, DistributionAdapter) ]
795           Возвращает CurveBox
797         Иначе
797           Если (FNiagaraDistributionEditorUtilities::IsGradient(Mode))
799             Возвращает SNew(SNiagaraDistributionGradientEditor, DistributionAdapter.ToSharedRef())
801           Иначе
803             Возвращает SNullWidget::NullWidget
```

<a id="sym-393414"></a>

## SNiagaraDistributionEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.h, строка 16 · function

```
SNiagaraDistributionEditor::SLATE_BEGIN_ARGS(SNiagaraDistributionEditor)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-393415"></a>

## SNiagaraDistributionEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.h, строка 17 · prototype

```
SNiagaraDistributionEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393416"></a>

## SNiagaraDistributionEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.h, строка 19 · prototype

```
void SNiagaraDistributionEditor::Construct(const FArguments & InArgs,TSharedRef<INiagaraDistributionAdapter> InDistributionAdapter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393411)

<a id="sym-393417"></a>

## SNiagaraDistributionEditor::OnDistributionModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.h, строка 24 · prototype

```
void SNiagaraDistributionEditor::OnDistributionModeChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393412)

<a id="sym-393418"></a>

## SNiagaraDistributionEditor::ConstructContentForMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionEditor.h, строка 26 · prototype

```
TSharedRef<SWidget> SNiagaraDistributionEditor::ConstructContentForMode()
```

[Разбор связанной реализации](symbols-0394.md#sym-393413)

<a id="sym-393419"></a>

## SNiagaraDistributionLookupValueWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.cpp, строка 14 · function

```
void SNiagaraDistributionLookupValueWidget::Construct(const FArguments & InArgs,TSharedPtr<INiagaraDistributionAdapter> InDistributionAdapter)
```

AST · строки 14–59

```
16 Записывает в DistributionAdapter значение InDistributionAdapter
17 Если (DistributionAdapter == nullptr || !DistributionAdapter->AllowLookupValueMode())
19   Завершает вызов без значения
22 Записывает в LookupValueModeEnum значение DistributionAdapter->GetLookupValueModeEnum()
23 Если (LookupValueModeEnum == nullptr)
25   Завершает вызов без значения
28 Объявляет — TSharedRef<SHorizontalBox> BoxWidget = SNew(SHorizontalBox);
29 Если (InArgs._ShowValueOnly == false)
31   Операция — BoxWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("LookupValueMode", "Lookup Value")) ]
41 Операция — BoxWidget->AddSlot() .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &SNiagaraDistributionLookupValueWidget::OnGetLookupValueModeOptions) .ContentPadding(1) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &SNiagaraDistributionLookupValueWidget::GetLookupValueModeName) .IsReadOnly(true) ] ]
55 Операция — ChildSlot [ BoxWidget ]
```

<a id="sym-393420"></a>

## SNiagaraDistributionLookupValueWidget::OnGetLookupValueModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.cpp, строка 61 · function

```
TSharedRef<SWidget> SNiagaraDistributionLookupValueWidget::OnGetLookupValueModeOptions()
```

AST · строки 61–88

```
63 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
64 Вызывает MenuBuilder.BeginSection("Actions")
65 Если (LookupValueModeEnum)
67   Цикл — for (int64 iValue = 0; iValue < LookupValueModeEnum->GetMaxEnumValue(); ++iValue)
69     Если (LookupValueModeEnum->IsValidEnumValue(iValue) == false)
71       Переходит к следующей итерации — continue;
74     Объявляет — const int64 iIndex = LookupValueModeEnum->GetIndexByValue(iValue);
76     Вызывает MenuBuilder.AddMenuEntry( LookupValueModeEnum->GetDisplayNameTextByIndex(iIndex), LookupValueModeEnum->GetToolTipTextByIndex(iIndex), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraDistributionLookupValueWidget::SetLookupValueMode, uint8(iValue)) ) )
86 Вызывает MenuBuilder.EndSection()
87 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393421"></a>

## SNiagaraDistributionLookupValueWidget::GetLookupValueModeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.cpp, строка 90 · function

```
FName SNiagaraDistributionLookupValueWidget::GetLookupValueModeName() const
```

AST · строки 90–94

```
92 Объявляет — const uint8 Mode = DistributionAdapter->GetLookupValueMode();
93 Возвращает FName(LookupValueModeEnum->GetDisplayNameTextByValue(Mode).ToString())
```

<a id="sym-393422"></a>

## SNiagaraDistributionLookupValueWidget::GetLookupValueModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.cpp, строка 96 · function

```
FText SNiagaraDistributionLookupValueWidget::GetLookupValueModeToolTip() const
```

AST · строки 96–101

```
98 Объявляет — const uint8 Mode = DistributionAdapter->GetLookupValueMode();
99 Объявляет — const int64 Index = LookupValueModeEnum->GetIndexByValue(Mode);
100 Возвращает Index != INDEX_NONE ? LookupValueModeEnum->GetToolTipTextByIndex(Index) : FText()
```

<a id="sym-393423"></a>

## SNiagaraDistributionLookupValueWidget::SetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.cpp, строка 103 · function

```
void SNiagaraDistributionLookupValueWidget::SetLookupValueMode(uint8 Mode)
```

Передаёт управление DistributionAdapter->SetLookupValueMode с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает DistributionAdapter->SetLookupValueMode(Mode)
```

<a id="sym-393424"></a>

## SNiagaraDistributionLookupValueWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 16 · function

```
SNiagaraDistributionLookupValueWidget::SLATE_BEGIN_ARGS(SNiagaraDistributionLookupValueWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-393425"></a>

## SNiagaraDistributionLookupValueWidget::SLATE_ARGUMENT_DEFAULT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 17 · prototype

```
SNiagaraDistributionLookupValueWidget::SLATE_ARGUMENT_DEFAULT(bool,ShowValueOnly)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-393426"></a>

## SNiagaraDistributionLookupValueWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 18 · prototype

```
SNiagaraDistributionLookupValueWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393427"></a>

## SNiagaraDistributionLookupValueWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 20 · prototype

```
void SNiagaraDistributionLookupValueWidget::Construct(const FArguments & InArgs,TSharedPtr<INiagaraDistributionAdapter> InDistributionAdapter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393419)

<a id="sym-393428"></a>

## SNiagaraDistributionLookupValueWidget::OnGetLookupValueModeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 23 · prototype

```
TSharedRef<SWidget> SNiagaraDistributionLookupValueWidget::OnGetLookupValueModeOptions()
```

[Разбор связанной реализации](symbols-0394.md#sym-393420)

<a id="sym-393429"></a>

## SNiagaraDistributionLookupValueWidget::GetLookupValueModeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 25 · prototype

```
FName SNiagaraDistributionLookupValueWidget::GetLookupValueModeName() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393421)

<a id="sym-393430"></a>

## SNiagaraDistributionLookupValueWidget::GetLookupValueModeToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 26 · prototype

```
FText SNiagaraDistributionLookupValueWidget::GetLookupValueModeToolTip() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393422)

<a id="sym-393431"></a>

## SNiagaraDistributionLookupValueWidget::SetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDistributionLookupValueWidget.h, строка 28 · prototype

```
void SNiagaraDistributionLookupValueWidget::SetLookupValueMode(uint8 Mode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393423)

<a id="sym-393432"></a>

## SNiagaraEmitterVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.cpp, строка 13 · function

```
void SNiagaraEmitterVersionWidget::Construct(const FArguments & InArgs,UNiagaraEmitter * InEmitter,UNiagaraVersionMetaData * InMetadata,const FString & InBasePackageName)
```

AST · строки 13–18

```
15 Записывает в Emitter значение InEmitter
16 Вызывает SNiagaraVersionWidget::Construct(InArgs, InEmitter, InMetadata)
17 Записывает в BasePackageName значение InBasePackageName
```

<a id="sym-393433"></a>

## SNiagaraEmitterVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.cpp, строка 20 · function

```
FText SNiagaraEmitterVersionWidget::GetInfoHeaderText() const
```

AST · строки 20–32

```
22 Если (Emitter == nullptr)
24   Возвращает LOCTEXT("NiagaraManageVersionWrongAsset", "Versioning is not available for the selected asset type. Currently, Niagara only supports versioning for standalone emitter or script assets.\nYou probably see this window because you opened it in another asset and the editor remembers you choice of opened tabs.")
27 Если (Emitter->IsVersioningEnabled())
29   Возвращает LOCTEXT("NiagaraManageVersionInfoHeader", "Here you can see and manage available emitter versions. Adding versions allows you to make changes without breaking existing child assets.\nThe exposed version is the one that users will see when adding the emitter to a system. If the exposed version has a higher major version than the one used in an asset, the user will see a prompt to upgrade to the new version.")
31 Возвращает LOCTEXT("NiagaraManageVersionInfoHeaderDisabled", "Versioning is not yet enabled for this emitter. Enabling versioning allows you to make changes to a parent emitter without breaking exising usages from child emitters. But it also forces users to manually upgrade to new versions, as changes are no longer pushed out automatically.\n\nDo you want to enable versioning for this emitter? This will convert the current asset to version 1.0 and automatically exposes it.")
```

<a id="sym-393434"></a>

## SNiagaraEmitterVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.cpp, строка 34 · function

```
void SNiagaraEmitterVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 34–47

```
36 Объявляет — FString Name;
37 Объявляет — FString PackageName;
38 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
39 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), PackageName, Name)
41 Объявляет — UNiagaraEmitter* NewAssetEmitter = Cast<UNiagaraEmitter>(AssetToolsModule.Get().DuplicateAssetWithDialogAndTitle(Name, FPackageName::GetLongPackagePath(PackageName), Emitter, LOCTEXT("SaveVersionAsAssetTitle", "Create Emitter As")));
42 Если (NewAssetEmitter != nullptr)
44   Вызывает NewAssetEmitter->DisableVersioning(AssetVersion.VersionGuid)
45   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAssetEmitter)
```

<a id="sym-393435"></a>

## SNiagaraEmitterVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.h, строка 15 · prototype

```
void SNiagaraEmitterVersionWidget::Construct(const FArguments & InArgs,UNiagaraEmitter * InEmitter,UNiagaraVersionMetaData * InMetadata,const FString & BasePackageName)
```

[Разбор связанной реализации](symbols-0394.md#sym-393432)

<a id="sym-393436"></a>

## SNiagaraEmitterVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.h, строка 18 · prototype

```
FText SNiagaraEmitterVersionWidget::GetInfoHeaderText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393433)

<a id="sym-393437"></a>

## SNiagaraEmitterVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraEmitterVersionWidget.h, строка 19 · prototype

```
void SNiagaraEmitterVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0394.md#sym-393434)

<a id="sym-393438"></a>

## SNiagaraExpandedToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.cpp, строка 9 · function

```
void SNiagaraExpandedToggle::Construct(const FArguments & InArgs)
```

AST · строки 9–24

```
11 Записывает в Expanded значение InArgs._Expanded
12 Записывает в OnExpandedChangedDelegate значение InArgs._OnExpandedChanged
13 Операция — ChildSlot [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("TransparentCheckBox")) .IsChecked(this, &SNiagaraExpandedToggle::GetExpandedCheckBoxState) .OnCheckStateChanged(this, &SNiagaraExpandedToggle::ExpandedCheckBoxStateChanged) [ SNew(SImage) .Image(this, &SNiagaraExpandedToggle::GetExpandedBrush) ] ]
```

<a id="sym-393439"></a>

## SNiagaraExpandedToggle::GetExpandedCheckBoxState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.cpp, строка 26 · function

```
ECheckBoxState SNiagaraExpandedToggle::GetExpandedCheckBoxState() const
```

AST · строки 26–29

```
28 Возвращает Expanded.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393440"></a>

## SNiagaraExpandedToggle::ExpandedCheckBoxStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.cpp, строка 31 · function

```
void SNiagaraExpandedToggle::ExpandedCheckBoxStateChanged(ECheckBoxState InCheckState)
```

AST · строки 31–43

```
33 Объявляет — bool bExpanded = InCheckState == ECheckBoxState::Checked;
34 Если (Expanded.Get(false) != bExpanded)
36   Если (Expanded.IsBound() == false)
38     Записывает в Expanded значение bExpanded
40   Вызывает ExpandedBrushCache.Reset()
41   Вызывает OnExpandedChangedDelegate.ExecuteIfBound(bExpanded)
```

<a id="sym-393441"></a>

## SNiagaraExpandedToggle::GetExpandedBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.cpp, строка 45 · function

```
const FSlateBrush * SNiagaraExpandedToggle::GetExpandedBrush() const
```

AST · строки 45–54

```
47 Если (ExpandedBrushCache.IsSet() == false)
49   Записывает в ExpandedBrushCache значение Expanded.Get(false) ? FCoreStyle::Get().GetBrush("TreeArrow_Expanded") : FCoreStyle::Get().GetBrush("TreeArrow_Collapsed")
53 Возвращает ExpandedBrushCache.GetValue()
```

<a id="sym-393442"></a>

## SNiagaraExpandedToggle::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 11 · prototype

```
SNiagaraExpandedToggle::DECLARE_DELEGATE_OneParam(FOnExpandedChanged,bool)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExpandedChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-393443"></a>

## SNiagaraExpandedToggle::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 14 · function

```
SNiagaraExpandedToggle::SLATE_BEGIN_ARGS(SNiagaraExpandedToggle)
```

AST · строки 14–16

```
15 Инициализирует — : _Expanded(false)
16 Пустое тело функции.
```

<a id="sym-393444"></a>

## SNiagaraExpandedToggle::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 17 · prototype

```
SNiagaraExpandedToggle::SLATE_ATTRIBUTE(bool,Expanded)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-393445"></a>

## SNiagaraExpandedToggle::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 21 · prototype

```
void SNiagaraExpandedToggle::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0394.md#sym-393438)

<a id="sym-393446"></a>

## SNiagaraExpandedToggle::GetExpandedCheckBoxState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 24 · prototype

```
ECheckBoxState SNiagaraExpandedToggle::GetExpandedCheckBoxState() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393439)

<a id="sym-393447"></a>

## SNiagaraExpandedToggle::ExpandedCheckBoxStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 25 · prototype

```
void SNiagaraExpandedToggle::ExpandedCheckBoxStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0394.md#sym-393440)

<a id="sym-393448"></a>

## SNiagaraExpandedToggle::GetExpandedBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraExpandedToggle.h, строка 26 · prototype

```
const FSlateBrush * SNiagaraExpandedToggle::GetExpandedBrush() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393441)

<a id="sym-393449"></a>

## SNiagaraSourceFilterCheckBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 25 · function

```
void SNiagaraSourceFilterCheckBox::Construct(const FArguments & Args,EScriptSource InSource)
```

AST · строки 25–74

```
27 Записывает в Source значение InSource
28 Записывает в OnSourceStateChanged значение Args._OnSourceStateChanged
29 Записывает в OnShiftClicked значение Args._OnShiftClicked
31 Объявляет — UEnum* ScriptSourceEnum = StaticEnum<EScriptSource>();
32 Объявляет — FText DisplayName = ScriptSourceEnum->GetDisplayNameTextByValue((int64) Source);
33 Объявляет — FText ToolTipText = LOCTEXT("SourceFilterToolTip", "Display actions from source: {0}.\nUse Shift+Click to exclusively select this filter.");
34 Записывает в ToolTipText значение FText::Format(ToolTipText, DisplayName)
36 Объявляет — SCheckBox::FArguments ParentArgs;
37 Вызывает ParentArgs .Style(FAppStyle::Get(), "ContentBrowser.FilterButton") .IsChecked(Args._IsChecked) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([this](ECheckBoxState NewState) { OnSourceStateChanged.ExecuteIfBound(Source, NewState == ECheckBoxState::Checked ? true : false); }))
44 Вызывает SCheckBox::Construct(ParentArgs)
46 Вызывает SetToolTipText(ToolTipText)
48 Вызывает SetContent( SNew(SBorder) .Padding(1.0f) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("GraphActionMenu.FilterCheckBox.Border")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ContentBrowser.FilterImage")) .ColorAndOpacity(this, &SNiagaraSourceFilterCheckBox::GetScriptSourceColor) ] +SHorizontalBox::Slot() .Padding(TAttribute<FMargin>(this, &SNiagaraSourceFilterCheckBox::GetFilterNamePadding)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(DisplayName) .ColorAndOpacity_Raw(this, &SNiagaraSourceFilterCheckBox::GetTextColor) .TextStyle(FNiagaraEditorStyle::Get(), "GraphActionMenu.ActionFilterTextBlock") ] ] )
```

<a id="sym-393450"></a>

## SNiagaraSourceFilterCheckBox::Construct::__anon433365240102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 41 · function

```
SNiagaraSourceFilterCheckBox::Construct::__anon433365240102(ECheckBoxState NewState)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Вызывает OnSourceStateChanged.ExecuteIfBound(Source, NewState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-393451"></a>

## SNiagaraSourceFilterCheckBox::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 76 · function

```
FReply SNiagaraSourceFilterCheckBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–87

```
78 Объявляет — FReply Reply = SCheckBox::OnMouseButtonUp(MyGeometry, MouseEvent);
80 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
82   Объявляет — bool bExecuted = OnShiftClicked.ExecuteIfBound(Source, !IsChecked());
83   Возвращает FReply::Handled().ReleaseMouseCapture()
86 Возвращает Reply
```

<a id="sym-393452"></a>

## SNiagaraSourceFilterCheckBox::GetTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 89 · function

```
FSlateColor SNiagaraSourceFilterCheckBox::GetTextColor() const
```

AST · строки 89–93

```
91 Объявляет — const float DimFactor = 0.75f;
92 Возвращает IsHovered() ? FLinearColor(DimFactor, DimFactor, DimFactor, 1.0f) : IsChecked() ? FLinearColor::White : FLinearColor::Gray
```

<a id="sym-393453"></a>

## SNiagaraSourceFilterCheckBox::GetScriptSourceColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 95 · function

```
FSlateColor SNiagaraSourceFilterCheckBox::GetScriptSourceColor() const
```

AST · строки 95–104

```
97 Объявляет — FLinearColor ScriptSourceColor = FNiagaraEditorUtilities::GetScriptSourceColor(Source);
98 Если (!IsChecked())
100   Записывает в ScriptSourceColor.A значение 0.1f
103 Возвращает ScriptSourceColor
```

<a id="sym-393454"></a>

## SNiagaraSourceFilterCheckBox::GetFilterNamePadding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 106 · function

```
FMargin SNiagaraSourceFilterCheckBox::GetFilterNamePadding() const
```

AST · строки 106–109

```
108 Возвращает bIsPressed ? FMargin(2,2,1,0) : FMargin(2,1,1,1)
```

<a id="sym-393455"></a>

## SNiagaraSourceFilterBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 111 · function

```
void SNiagaraSourceFilterBox::Construct(const FArguments & Args)
```

AST · строки 111–246

```
113 Записывает в OnFiltersChanged значение Args._OnFiltersChanged
115 Объявляет — TSharedRef<SHorizontalBox> SourceContainer = SNew(SHorizontalBox);
116 Объявляет — UEnum* ScriptSourceEnum = StaticEnum<EScriptSource>();
119 Операция — SourceContainer->AddSlot() .AutoWidth() .Padding(5.f) [ SNew(SBorder) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("GraphActionMenu.FilterCheckBox.Border")) .ToolTipText(LOCTEXT("ShowAllToolTip", "Show all")) .Padding(3.f) [ SNew(SCheckBox) .Style(FNiagaraEditorStyle::Get(), "GraphActionMenu.FilterCheckBox") .BorderBackgroundColor_Lambda([=]() -> FSlateColor { bool bChecked = true; for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++) { bChecked &= SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]; } return bChecked ? FLinearColor::White : FSlateColor::UseForeground(); }) .IsChecked_Lambda([=]() -> ECheckBoxState { bool bChecked = true; for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++) { bChecked &= SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]; } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([this, ScriptSourceEnum](ECheckBoxState NewState) { bool bAnyChange = false; // we always want to "Show all" so we always set the source filters to true for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++) { // we are assuming the map has a key value pair for every enum entry (aside from Unknown) if(SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)] == false) { bAnyChange = true; } } if(bAnyChange) { for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++) { SourceState.Add((EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex), true); } BroadcastFiltersChanged(); } })) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("ShowAll", "Show all")) .ShadowOffset(0.0f) .ColorAndOpacity_Lambda([=]() -> FSlateColor { bool bChecked = true; for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++) { bChecked &= SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]; } return bChecked ? FLinearColor::Black : FLinearColor::Gray; }) .TextStyle(FNiagaraEditorStyle::Get(), "GraphActionMenu.ActionFilterTextBlock") ] ] ] ]
199 Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
201   Операция — SourceContainer->AddSlot() .AutoWidth() .Padding(2.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("NoBorder"))) .Padding(3.f) [ SNew(SNiagaraSourceFilterCheckBox, (EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)) .IsChecked_Lambda([=]() { return SourceState[(EScriptSource)ScriptSourceEnum->GetValueByIndex(SourceIndex)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnSourceStateChanged_Lambda([this](EScriptSource Source, bool bState) { SourceState.Add(Source, bState); BroadcastFiltersChanged(); }) .OnShiftClicked_Lambda([this](EScriptSource ChangedSource, bool bState) { TArray<EScriptSource> Keys; SourceState.GenerateKeyArray(Keys); for(EScriptSource& Source : Keys) { if(Source == ChangedSource) { SourceState.Add(Source, true); } else { SourceState.Add(Source, false); } } BroadcastFiltersChanged(); }) ] ]
242 Операция — ChildSlot [ SourceContainer ]
```

<a id="sym-393456"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 131 · function

```
FSlateColor SNiagaraSourceFilterBox::Construct::__anon433365240202()
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [=]
132 Объявляет — bool bChecked = true;
133 Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
135   Обновляет bChecked операцией &= с SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]
138 Возвращает bChecked ? FLinearColor::White : FSlateColor::UseForeground()
```

<a id="sym-393457"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 141 · function

```
ECheckBoxState SNiagaraSourceFilterBox::Construct::__anon433365240302()
```

Лямбда AST · строки 141–149

```
140 Захват лямбды — [=]
142 Объявляет — bool bChecked = true;
143 Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
145   Обновляет bChecked операцией &= с SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]
148 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393458"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 151 · function

```
SNiagaraSourceFilterBox::Construct::__anon433365240402(ECheckBoxState NewState)
```

Лямбда AST · строки 151–172

```
150 Захват лямбды — [this, ScriptSourceEnum]
152 Объявляет — bool bAnyChange = false;
154 Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
157   Если (SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)] == false)
159     Записывает в bAnyChange значение true
163 Если (bAnyChange)
165   Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
167     Вызывает SourceState.Add((EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex), true)
170   Вызывает BroadcastFiltersChanged()
```

<a id="sym-393459"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 184 · function

```
FSlateColor SNiagaraSourceFilterBox::Construct::__anon433365240502()
```

Лямбда AST · строки 184–191

```
183 Захват лямбды — [=]
185 Объявляет — bool bChecked = true;
186 Цикл — for(int32 SourceIndex = 0; SourceIndex < (int32) EScriptSource::Unknown; SourceIndex++)
188   Обновляет bChecked операцией &= с SourceState[(EScriptSource) ScriptSourceEnum->GetValueByIndex(SourceIndex)]
190 Возвращает bChecked ? FLinearColor::Black : FLinearColor::Gray
```

<a id="sym-393460"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 211 · function

```
SNiagaraSourceFilterBox::Construct::__anon433365240602()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [=]
212 Возвращает SourceState[(EScriptSource)ScriptSourceEnum->GetValueByIndex(SourceIndex)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393461"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 215 · function

```
SNiagaraSourceFilterBox::Construct::__anon433365240702(EScriptSource Source, bool bState)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [this]
216 Вызывает SourceState.Add(Source, bState)
217 Вызывает BroadcastFiltersChanged()
```

<a id="sym-393462"></a>

## SNiagaraSourceFilterBox::Construct::__anon433365240802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 220 · function

```
SNiagaraSourceFilterBox::Construct::__anon433365240802(EScriptSource ChangedSource, bool bState)
```

Лямбда AST · строки 220–237

```
219 Захват лямбды — [this]
221 Объявляет — TArray<EScriptSource> Keys;
222 Вызывает SourceState.GenerateKeyArray(Keys)
224 Перебор — for(EScriptSource& Source : Keys)
226   Если (Source == ChangedSource)
228     Вызывает SourceState.Add(Source, true)
230   Иначе
232     Вызывает SourceState.Add(Source, false)
236 Вызывает BroadcastFiltersChanged()
```

<a id="sym-393463"></a>

## SNiagaraSourceFilterBox::IsFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 248 · function

```
bool SNiagaraSourceFilterBox::IsFilterActive(EScriptSource Source) const
```

AST · строки 248–256

```
250 Если (SourceState.Contains(Source))
252   Возвращает SourceState[Source]
255 Возвращает true
```

<a id="sym-393464"></a>

## SNiagaraSourceFilterBox::OnIsFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 258 · function

```
ECheckBoxState SNiagaraSourceFilterBox::OnIsFilterActive(EScriptSource Source) const
```

AST · строки 258–261

```
260 Возвращает IsFilterActive(Source) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393465"></a>

## SNiagaraTemplateTabBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 263 · function

```
void SNiagaraTemplateTabBox::Construct(const FArguments & InArgs,FNiagaraTemplateTabOptions InTabOptions)
```

AST · строки 263–330

```
265 Записывает в TabOptions значение InTabOptions
267 Записывает в OnTabActivatedDelegate значение InArgs._OnTabActivated
268 Записывает в Class значение InArgs._Class
270 Записывает в TabContainer значение SNew(SSegmentedControl<ENiagaraScriptTemplateSpecification>) .Value(TAttribute<ENiagaraScriptTemplateSpecification>::CreateSP(this, &SNiagaraTemplateTabBox::GetActiveTab)) .OnValueChanged(this, &SNiagaraTemplateTabBox::OnTabActivated)
274 Вызывает checkf(TabOptions.GetNumAvailableTabs() >= 1, TEXT("At least one tab option needs to be set to true."))
277 Если (CachedActiveTab.IsSet() && TabOptions.IsTabAvailable(CachedActiveTab.GetValue()))
279   Записывает в ActiveTab значение CachedActiveTab
282 Если (TabOptions.IsTabAvailable(ENiagaraScriptTemplateSpecification::Template))
285   Если (!ActiveTab.IsSet())
287     Записывает в ActiveTab значение ENiagaraScriptTemplateSpecification::Template
290   Вызывает TabContainer->AddSlot(ENiagaraScriptTemplateSpecification::Template, false) .Text(DetermineControlLabel(ENiagaraScriptTemplateSpecification::Template)) .ToolTip(DetermineControlTooltip(ENiagaraScriptTemplateSpecification::Template))
295 Если (TabOptions.IsTabAvailable(ENiagaraScriptTemplateSpecification::None))
297   Если (!ActiveTab.IsSet())
299     Записывает в ActiveTab значение ENiagaraScriptTemplateSpecification::None
302   Вызывает TabContainer->AddSlot(ENiagaraScriptTemplateSpecification::None, false) .Text(DetermineControlLabel(ENiagaraScriptTemplateSpecification::None)) .ToolTip(DetermineControlTooltip(ENiagaraScriptTemplateSpecification::None))
307 Если (TabOptions.IsTabAvailable(ENiagaraScriptTemplateSpecification::Behavior))
309   Если (!ActiveTab.IsSet())
311     Записывает в ActiveTab значение ENiagaraScriptTemplateSpecification::Behavior
314   Вызывает TabContainer->AddSlot(ENiagaraScriptTemplateSpecification::Behavior, false) .Text(DetermineControlLabel(ENiagaraScriptTemplateSpecification::Behavior)) .ToolTip(DetermineControlTooltip(ENiagaraScriptTemplateSpecification::Behavior))
319 Вызывает TabContainer->RebuildChildren()
321 Если (TabOptions.GetNumAvailableTabs() > 1 && ActiveTab.IsSet())
323   Записывает в CachedActiveTab значение ActiveTab.GetValue()
326 Операция — ChildSlot [ TabContainer.ToSharedRef() ]
```

<a id="sym-393466"></a>

## SNiagaraTemplateTabBox::GetActiveTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 332 · function

```
ENiagaraScriptTemplateSpecification SNiagaraTemplateTabBox::GetActiveTab() const
```

AST · строки 332–340

```
334 Если (ActiveTab.IsSet())
336   Возвращает ActiveTab.GetValue()
339 Возвращает ENiagaraScriptTemplateSpecification::None
```

<a id="sym-393467"></a>

## SNiagaraTemplateTabBox::GetActiveTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 342 · function

```
bool SNiagaraTemplateTabBox::GetActiveTab(ENiagaraScriptTemplateSpecification & OutTemplateSpecification) const
```

AST · строки 342–351

```
344 Если (ActiveTab.IsSet())
346   Записывает в OutTemplateSpecification значение ActiveTab.GetValue()
347   Возвращает true
350 Возвращает false
```

<a id="sym-393468"></a>

## SNiagaraTemplateTabBox::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 353 · function

```
void SNiagaraTemplateTabBox::OnTabActivated(ENiagaraScriptTemplateSpecification AssetTab)
```

AST · строки 353–361

```
355 Если (ActiveTab != AssetTab)
357   Записывает в ActiveTab значение AssetTab
358   Записывает в CachedActiveTab значение ActiveTab
359   Вызывает OnTabActivatedDelegate.ExecuteIfBound(AssetTab)
```

<a id="sym-393469"></a>

## SNiagaraTemplateTabBox::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 363 · function

```
void SNiagaraTemplateTabBox::OnTabActivated(ECheckBoxState NewState,ENiagaraScriptTemplateSpecification AssetTab)
```

AST · строки 363–371

```
365 Если (ActiveTab != AssetTab)
367   Записывает в ActiveTab значение AssetTab
368   Записывает в CachedActiveTab значение ActiveTab
369   Вызывает OnTabActivatedDelegate.ExecuteIfBound(AssetTab)
```

<a id="sym-393470"></a>

## SNiagaraTemplateTabBox::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 373 · function

```
FSlateColor SNiagaraTemplateTabBox::GetBackgroundColor(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

AST · строки 373–381

```
375 Если (ActiveTab == TemplateSpecification)
377   Возвращает FCoreStyle::Get().GetSlateColor("SelectionColor")
380 Возвращает FLinearColor::Transparent
```

<a id="sym-393471"></a>

## SNiagaraTemplateTabBox::GetTabForegroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 383 · function

```
FSlateColor SNiagaraTemplateTabBox::GetTabForegroundColor(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

AST · строки 383–391

```
385 Если (ActiveTab == TemplateSpecification)
387   Возвращает FLinearColor::Black
390 Возвращает FLinearColor::White
```

<a id="sym-393472"></a>

## SNiagaraTemplateTabBox::DetermineControlLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 393 · function

```
FText SNiagaraTemplateTabBox::DetermineControlLabel(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

AST · строки 393–429

```
395 Если (Class.IsValid())
397   Если (Class == UNiagaraEmitter::StaticClass())
399     Выбор ветви — switch(TemplateSpecification)
401       Ветка ENiagaraScriptTemplateSpecification::None
402         Возвращает LOCTEXT("EmitterNoneTabLabel", "Parent Emitters")
403       Ветка ENiagaraScriptTemplateSpecification::Template
404         Возвращает LOCTEXT("EmitterTemplateTabLabel", "Templates")
405       Ветка ENiagaraScriptTemplateSpecification::Behavior
406         Возвращает LOCTEXT("EmitterLearningExampleTabLabel", "Learning Examples")
407       Ветка default
408         Возвращает FText::GetEmpty()
411   Иначе
411     Если (Class == UNiagaraSystem::StaticClass())
413       Выбор ветви — switch(TemplateSpecification)
415         Ветка ENiagaraScriptTemplateSpecification::None
416           Возвращает LOCTEXT("SystemNoneTabLabel", "Standard")
417         Ветка ENiagaraScriptTemplateSpecification::Template
418           Возвращает LOCTEXT("SystemTemplateTabLabel", "Templates")
419         Ветка ENiagaraScriptTemplateSpecification::Behavior
420           Возвращает LOCTEXT("SystemLearningExampleTabLabel", "Learning Examples")
421         Ветка default
422           Возвращает FText::GetEmpty()
427 Вызывает check(false)
428 Возвращает FText::GetEmpty()
```

<a id="sym-393473"></a>

## SNiagaraTemplateTabBox::DetermineControlTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 431 · function

```
FText SNiagaraTemplateTabBox::DetermineControlTooltip(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

AST · строки 431–472

```
433 Если (Class.IsValid())
435   Если (Class == UNiagaraEmitter::StaticClass())
437     Выбор ветви — switch(TemplateSpecification)
439       Ветка ENiagaraScriptTemplateSpecification::None
440         Возвращает LOCTEXT("EmitterNoneTabTooltip", "Parent Emitters are inherited as children and will receive changes from the parent emitter,\n" "and are meant to serve as art directed initial behaviors which can be propagated throughout a project quickly and easily.\n" "Over time, a library of parent emitters can be used to speed up the construction of complex effects specific to your project.")
443       Ветка ENiagaraScriptTemplateSpecification::Template
444         Возвращает LOCTEXT("EmitterTemplateTabTooltip", "Templates are intended as starting points for building functional emitters of different types,\n" "Emitter templates are copied into a system as a unique emitter with no inheritance")
446       Ветка ENiagaraScriptTemplateSpecification::Behavior
447         Возвращает LOCTEXT("EmitterBehaviorExampleTabTooltip", "Learning Examples are intended to serve as a guide to how Niagara works at a feature level.\n" "Each example shows a simplified setup used to achieve specific outcomes and are intended as starting points, building blocks, or simply as reference.\n" "Learning Example emitters are copied into a system as a unique emitter with no inheritance")
450       Ветка default
451         Возвращает FText::GetEmpty()
454   Иначе
454     Если (Class == UNiagaraSystem::StaticClass())
456       Выбор ветви — switch(TemplateSpecification)
458         Ветка ENiagaraScriptTemplateSpecification::None
459           Возвращает LOCTEXT("SystemNoneTabTooltip", "By default, any system will be categorized as a standard system.")
460         Ветка ENiagaraScriptTemplateSpecification::Template
461           Возвращает LOCTEXT("SystemTemplateTabTooltip", "Template systems ")
462         Ветка ENiagaraScriptTemplateSpecification::Behavior
463           Возвращает LOCTEXT("SystemBehaviorExampleTabTooltip", "Learning Example systems serve to demonstrate different Niagara features that rely on multiple emitters interacting in some way.")
464         Ветка default
465           Возвращает FText::GetEmpty()
470 Вызывает check(false)
471 Возвращает FText::GetEmpty()
```

<a id="sym-393474"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::IsTabAvailable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 474 · function

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::IsTabAvailable(ENiagaraScriptTemplateSpecification AssetTab) const
```

Границы Ctags · строки 474–482

```
476 Если (TabData.Contains(AssetTab))
478   Возвращает TabData[AssetTab]
481 Возвращает false
```

<a id="sym-393475"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetNumAvailableTabs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 484 · function

```
int32 SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetNumAvailableTabs() const
```

Границы Ctags · строки 484–499

```
486 Объявляет — TArray<bool> StateArray;
487 Вызывает TabData.GenerateValueArray(StateArray)
489 Объявляет — int32 NumAvailableTabs = 0;
490 Перебор — for(const bool& State : StateArray)
492   Если (State)
494     Операция — NumAvailableTabs++
498 Возвращает NumAvailableTabs
```

<a id="sym-393476"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyAvailableTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 501 · function

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyAvailableTab(ENiagaraScriptTemplateSpecification & OutTab) const
```

Границы Ctags · строки 501–521

```
503 Объявляет — int32 ActiveCount = 0;
504 Объявляет — ENiagaraScriptTemplateSpecification Tab = ENiagaraScriptTemplateSpecification::None;
505 Перебор — for(const auto& TabEntry : TabData)
507   Если (TabEntry.Value == true)
509     Операция — ActiveCount++
510     Записывает в Tab значение TabEntry.Key
514 Если (ActiveCount == 1)
516   Записывает в OutTab значение Tab
517   Возвращает true
520 Возвращает false
```

<a id="sym-393477"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyShowTemplates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 523 · function

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyShowTemplates() const
```

Границы Ctags · строки 523–528

```
525 Объявляет — ENiagaraScriptTemplateSpecification Tab;
526 Объявляет — bool bFound = GetOnlyAvailableTab(Tab);
527 Возвращает bFound && Tab == ENiagaraScriptTemplateSpecification::Template
```

<a id="sym-393478"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetTabData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 530 · function

```
const TMap<ENiagaraScriptTemplateSpecification,bool> & SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetTabData() const
```

Границы Ctags · строки 530–533

```
532 Возвращает TabData
```

<a id="sym-393479"></a>

## SNiagaraFilterBox::FFilterOptions::IsAnyFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 535 · function

```
bool SNiagaraFilterBox::FFilterOptions::IsAnyFilterActive()
```

Границы Ctags · строки 535–538

```
537 Возвращает bAddLibraryFilter || bAddSourceFilter || (bAddTemplateFilter && TabOptions.GetNumAvailableTabs() > 0)
```

<a id="sym-393480"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 540 · function

```
void SNiagaraFilterBox::FFilterOptions::SetAddSourceFilter(bool bInAddSourceFilter)
```

Выполняет присваивание this->bAddSourceFilter из bInAddSourceFilter. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 540–543

```
542 Записывает в this->bAddSourceFilter значение bInAddSourceFilter
```

<a id="sym-393481"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 545 · function

```
void SNiagaraFilterBox::FFilterOptions::SetAddLibraryFilter(bool bInAddLibraryFilter)
```

Выполняет присваивание this->bAddLibraryFilter из bInAddLibraryFilter. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 545–548

```
547 Записывает в this->bAddLibraryFilter значение bInAddLibraryFilter
```

<a id="sym-393482"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddTemplateFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 550 · function

```
void SNiagaraFilterBox::FFilterOptions::SetAddTemplateFilter(bool bInAddTemplateFilter)
```

Выполняет присваивание this->bAddTemplateFilter из bInAddTemplateFilter. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 550–553

```
552 Записывает в this->bAddTemplateFilter значение bInAddTemplateFilter
```

<a id="sym-393483"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 555 · function

```
bool SNiagaraFilterBox::FFilterOptions::GetAddSourceFilter() const
```

Границы Ctags · строки 555–558

```
557 Возвращает bAddSourceFilter
```

<a id="sym-393484"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 560 · function

```
bool SNiagaraFilterBox::FFilterOptions::GetAddLibraryFilter() const
```

Границы Ctags · строки 560–563

```
562 Возвращает bAddLibraryFilter
```

<a id="sym-393485"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddTemplateFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 565 · function

```
bool SNiagaraFilterBox::FFilterOptions::GetAddTemplateFilter() const
```

Границы Ctags · строки 565–568

```
567 Возвращает bAddTemplateFilter
```

<a id="sym-393486"></a>

## SNiagaraFilterBox::FFilterOptions::GetTabOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 570 · function

```
SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions SNiagaraFilterBox::FFilterOptions::GetTabOptions() const
```

Границы Ctags · строки 570–573

```
572 Возвращает TabOptions
```

<a id="sym-393487"></a>

## SNiagaraFilterBox::FFilterOptions::SetTabOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 575 · function

```
void SNiagaraFilterBox::FFilterOptions::SetTabOptions(const SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions & InTabOptions)
```

Выполняет присваивание this->TabOptions из InTabOptions. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 575–578

```
577 Записывает в this->TabOptions значение InTabOptions
```

<a id="sym-393488"></a>

## SNiagaraFilterBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 580 · function

```
void SNiagaraFilterBox::Construct(const FArguments & InArgs,FFilterOptions InFilterOptions)
```

AST · строки 580–677

```
582 Объявляет — TSharedPtr<SVerticalBox> MainContainer = SNew(SVerticalBox);
584 Объявляет — TSharedPtr<SHorizontalBox> FirstRowContainer = SNew(SHorizontalBox);
586 Если (InFilterOptions.GetAddSourceFilter())
588   Вызывает SAssignNew(SourceFilterBox, SNiagaraSourceFilterBox) .OnFiltersChanged(InArgs._OnSourceFiltersChanged)
591   Операция — FirstRowContainer->AddSlot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3, 1) [ SNew(STextBlock) .Text(LOCTEXT("ActionSourceLabel", "Source Filtering")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3, 1) [ SourceFilterBox.ToSharedRef() ] ]
611 Если (InFilterOptions.GetAddLibraryFilter())
613   Вызывает SAssignNew(LibraryOnlyToggleHeader, SNiagaraLibraryOnlyToggleHeader) .bShowHeaderLabel(false) .LibraryOnly(InArgs._bLibraryOnly) .LibraryOnlyChanged(InArgs._OnLibraryOnlyChanged)
618   Операция — FirstRowContainer->AddSlot() .MaxWidth(150.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5, 1) [ SNew(STextBlock) .Text(LOCTEXT("LibraryVisiblityLabel", "Library Filtering")) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(5, 1) [ LibraryOnlyToggleHeader.ToSharedRef() ] ]
638 Операция — MainContainer->AddSlot() [ FirstRowContainer.ToSharedRef() ]
643 Если (InFilterOptions.GetAddTemplateFilter())
645   Вызывает ensureMsgf(InArgs._Class != nullptr, TEXT("If the template filter is added, the class must be valid as depending on class the control labels and tooltips are generated."))
647   Записывает в TemplateTabBox значение SNew(SNiagaraTemplateTabBox, InFilterOptions.GetTabOptions()) .OnTabActivated(InArgs._OnTabActivated) .Class(InArgs._Class)
652   Операция — MainContainer->AddSlot() .AutoHeight() [ // we only show the filter if we have more than 1 tab available SNew(SVerticalBox) .Visibility(InFilterOptions.GetTabOptions().GetNumAvailableTabs() > 1 ? EVisibility::Visible : EVisibility::Collapsed) + SVerticalBox::Slot() .AutoHeight() .Padding(3, 1) [ SNew(STextBlock) .Text(LOCTEXT("TemplateTabFilterLabel", "Asset Type Filtering")) ] + SVerticalBox::Slot() .Padding(3, 1) [ TemplateTabBox.ToSharedRef() ] ]
673 Операция — ChildSlot [ MainContainer.ToSharedRef() ]
```

<a id="sym-393489"></a>

## SNiagaraFilterBox::IsSourceFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 679 · function

```
bool SNiagaraFilterBox::IsSourceFilterActive(EScriptSource Source) const
```

AST · строки 679–689

```
681 Объявляет — bool bSuccess = false;
683 Если (SourceFilterBox.IsValid())
685   Записывает в bSuccess значение SourceFilterBox->IsFilterActive(Source)
688 Возвращает bSuccess
```

<a id="sym-393490"></a>

## SNiagaraFilterBox::GetActiveTemplateTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraFilterBox.cpp, строка 691 · function

```
bool SNiagaraFilterBox::GetActiveTemplateTab(ENiagaraScriptTemplateSpecification & OutTemplateSpecification) const
```

AST · строки 691–701

```
693 Объявляет — bool bSuccess = false;
695 Если (TemplateTabBox.IsValid())
697   Записывает в bSuccess значение TemplateTabBox->GetActiveTab(OutTemplateSpecification)
700 Возвращает bSuccess
```

<a id="sym-393491"></a>

## SNiagaraGeneratedCodeView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 30 · function

```
void SNiagaraGeneratedCodeView::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<SDockTab> InOwnerTab)
```

AST · строки 30–186

```
32 Записывает в OwnerTab значение InOwnerTab
34 Записывает в TabState значение 0
35 Записывает в ScriptEnum значение StaticEnum<ENiagaraScriptUsage>()
36 Вызывает ensure(ScriptEnum)
37 Записывает в SyntaxHighlighter значение FNiagaraHLSLSyntaxHighlighter::Create()
39 Записывает в SystemViewModel значение InSystemViewModel
40 Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &SNiagaraGeneratedCodeView::SystemSelectionChanged)
41 Вызывает SystemViewModel->GetSystemScriptViewModel()->OnSystemCompiled().AddRaw(this, &SNiagaraGeneratedCodeView::OnCodeCompiled)
43 Объявляет — TSharedRef<SWidget> HeaderContentsFirstLine = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SNiagaraGeneratedCodeView::OnCopyPressed) .Text(LOCTEXT("CopyOutput", "Copy")) .ToolTipText(LOCTEXT("CopyOutputToolitp", "Press this button to put the contents of this tab in the clipboard.")) ] + SHorizontalBox::Slot() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(2, 4, 2, 4) [ SAssignNew(SearchBox, SSearchBox) .OnTextCommitted(this, &SNiagaraGeneratedCodeView::OnSearchTextCommitted) .HintText(NSLOCTEXT("SearchBox", "HelpHint", "Search For Text")) .OnTextChanged(this, &SNiagaraGeneratedCodeView::OnSearchTextChanged) .SelectAllTextWhenFocused(false) .DelayChangeNotificationsWhileTyping(true) .MinDesiredWidth(200) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 4, 2, 4) [ SAssignNew(SearchFoundMOfNText, STextBlock) .MinDesiredWidth(25) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 4, 2, 4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(LOCTEXT("UpToolTip", "Focus to previous found search term")) .OnClicked(this, &SNiagaraGeneratedCodeView::SearchUpClicked) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FText::FromString(FString(TEXT("\xf062")))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 4, 2, 4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(LOCTEXT("DownToolTip", "Focus to next found search term")) .OnClicked(this, &SNiagaraGeneratedCodeView::SearchDownClicked) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FText::FromString(FString(TEXT("\xf063")))) ] ];
113 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() // Header block [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ HeaderContentsFirstLine ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ScriptNameContainer, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 4, 2, 4) [ SAssignNew(ScriptNameCombo, SComboButton) .OnGetMenuContent(this, &SNiagaraGeneratedCodeView::MakeScriptMenu) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .ContentPadding(0) .ToolTipText(LOCTEXT("ScriptsToolTip", "Select a script to view below.")) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("Scripts", "Scripts")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(20, 4, 2, 4) [ SNew(STextBlock) .MinDesiredWidth(25) .Text(this, &SNiagaraGeneratedCodeView::GetCurrentScriptNameText) ] // We'll insert here on UI updating.. ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("NoDataText", "Generated code not available.  Either data was pulled from DDC (do a Full Rebuild of the System) or the script failed to be generated.")) .Visibility_Lambda([&]() { if (TabHasScriptData()) return EVisibility::Collapsed; return EVisibility::Visible; }) ] ] ] + SVerticalBox::Slot() // Text body block [ SAssignNew(TextBodyContainer, SVerticalBox) ] ]
185 Вызывает UpdateUI()
```

<a id="sym-393492"></a>

## SNiagaraGeneratedCodeView::Construct::__anoncc04053a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 172 · function

```
SNiagaraGeneratedCodeView::Construct::__anoncc04053a0102()
```

Лямбда AST · строки 172–176

```
172 Захват лямбды — [&]
173 Если (TabHasScriptData())
174   Возвращает EVisibility::Collapsed
175 Возвращает EVisibility::Visible
```

<a id="sym-393493"></a>

## SNiagaraGeneratedCodeView::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 188 · function

```
void SNiagaraGeneratedCodeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 188–196

```
191 Если (OwnerTab && OwnerTab->IsForeground() && bUIUpdatePending)
193   Вызывает UpdateUI_Internal()
195 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-393494"></a>

## SNiagaraGeneratedCodeView::GetCurrentScriptNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 198 · function

```
FText SNiagaraGeneratedCodeView::GetCurrentScriptNameText() const
```

AST · строки 198–208

```
200 Если (TabState < (uint32)GeneratedCode.Num())
202   Возвращает GeneratedCode[TabState].UsageName
204 Иначе
206   Возвращает FText::GetEmpty()
```

<a id="sym-393495"></a>

## SNiagaraGeneratedCodeView::MakeScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 210 · function

```
TSharedRef<SWidget> SNiagaraGeneratedCodeView::MakeScriptMenu()
```

AST · строки 210–224

```
212 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
214 Цикл — for (int32 i = 0; i < GeneratedCode.Num(); i++)
216   Вызывает MenuBuilder.AddMenuEntry( GeneratedCode[i].UsageName, FText::Format(LOCTEXT("MakeScriptMenuTooltip", "View {0}"), GeneratedCode[i].UsageName), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraGeneratedCodeView::OnTabChanged, (uint32)i)))
223 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393496"></a>

## SNiagaraGeneratedCodeView::SearchDownClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 226 · function

```
FReply SNiagaraGeneratedCodeView::SearchDownClicked()
```

AST · строки 226–241

```
228 Если (ActiveFoundTextEntries.Num() > 0)
230   Операция — CurrentFoundTextEntry++
231   Если (CurrentFoundTextEntry == ActiveFoundTextEntries.Num())
233     Записывает в CurrentFoundTextEntry значение 0
236 Вызывает GeneratedCode[TabState].Text->AdvanceSearch(false)
238 Вызывает SetSearchMofN()
240 Возвращает FReply::Handled()
```

<a id="sym-393497"></a>

## SNiagaraGeneratedCodeView::SearchUpClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 243 · function

```
FReply SNiagaraGeneratedCodeView::SearchUpClicked()
```

AST · строки 243–258

```
245 Если (ActiveFoundTextEntries.Num() > 0)
247   Операция — CurrentFoundTextEntry--
248   Если (CurrentFoundTextEntry < 0)
250     Записывает в CurrentFoundTextEntry значение ActiveFoundTextEntries.Num() - 1
253 Вызывает GeneratedCode[TabState].Text->AdvanceSearch(true)
255 Вызывает SetSearchMofN()
257 Возвращает FReply::Handled()
```

<a id="sym-393498"></a>

## SNiagaraGeneratedCodeView::OnCopyPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 260 · function

```
FReply SNiagaraGeneratedCodeView::OnCopyPressed()
```

AST · строки 260–267

```
262 Если (TabState < (uint32)GeneratedCode.Num())
264   Вызывает FPlatformApplicationMisc::ClipboardCopy(*GeneratedCode[TabState].Hlsl.ToString())
266 Возвращает FReply::Handled()
```

<a id="sym-393499"></a>

## SNiagaraGeneratedCodeView::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 269 · function

```
void SNiagaraGeneratedCodeView::OnSearchTextChanged(const FText & InFilterText)
```

Передаёт управление DoSearch с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает DoSearch(InFilterText)
```

<a id="sym-393500"></a>

## SNiagaraGeneratedCodeView::DoSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 274 · function

```
void SNiagaraGeneratedCodeView::DoSearch(const FText & InFilterText)
```

AST · строки 274–319

```
276 Объявляет — const FText OldText = GeneratedCode[TabState].Text->GetSearchText();
277 Вызывает GeneratedCode[TabState].Text->SetSearchText(InFilterText)
278 Вызывает GeneratedCode[TabState].Text->BeginSearch(InFilterText, ESearchCase::IgnoreCase, false)
280 Объявляет — FString SearchString = InFilterText.ToString();
281 Вызывает ActiveFoundTextEntries.Empty()
282 Если (SearchString.IsEmpty())
284   Вызывает SetSearchMofN()
285   Завершает вызов без значения
288 Вызывает ActiveFoundTextEntries.Empty()
289 Цикл — for (int32 i = 0; i < GeneratedCode[TabState].HlslByLines.Num(); i++)
291   Объявляет — const FString& Line = GeneratedCode[TabState].HlslByLines[i];
292   Объявляет — int32 FoundPos = Line.Find(SearchString, ESearchCase::IgnoreCase);
293   Цикл с условием — while (FoundPos != INDEX_NONE && ActiveFoundTextEntries.Num() < 1000) // guard against a runaway loop
295     Вызывает ActiveFoundTextEntries.Add(FTextLocation(i, FoundPos))
296     Объявляет — int32 LastPos = FoundPos + SearchString.Len();
297     Если (LastPos < Line.Len())
299       Записывает в FoundPos значение Line.Find(SearchString, ESearchCase::IgnoreCase, ESearchDir::FromStart, LastPos)
301     Иначе
303       Записывает в FoundPos значение INDEX_NONE
308 Если (ActiveFoundTextEntries.Num() > 0 && OldText.CompareTo(InFilterText) != 0)
310   Записывает в CurrentFoundTextEntry значение 0
313 Иначе
313   Если (ActiveFoundTextEntries.Num() == 0)
315     Записывает в CurrentFoundTextEntry значение INDEX_NONE
318 Вызывает SetSearchMofN()
```

<a id="sym-393501"></a>

## SNiagaraGeneratedCodeView::SetSearchMofN

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 321 · function

```
void SNiagaraGeneratedCodeView::SetSearchMofN()
```

AST · строки 321–325

```
323 Вызывает SearchFoundMOfNText->SetText(FText::Format(LOCTEXT("MOfN", "{0} of {1}"), FText::AsNumber(CurrentFoundTextEntry + 1), FText::AsNumber(ActiveFoundTextEntries.Num())))
```

<a id="sym-393502"></a>

## SNiagaraGeneratedCodeView::OnSearchTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 327 · function

```
void SNiagaraGeneratedCodeView::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

AST · строки 327–342

```
329 Вызывает OnSearchTextChanged(InFilterText)
330 Если (ActiveFoundTextEntries.Num() > 0)
332   Операция — CurrentFoundTextEntry++
333   Если (CurrentFoundTextEntry == ActiveFoundTextEntries.Num())
335     Записывает в CurrentFoundTextEntry значение 0
339 Вызывает GeneratedCode[TabState].Text->AdvanceSearch(true)
341 Вызывает SetSearchMofN()
```

<a id="sym-393503"></a>

## SNiagaraGeneratedCodeView::OnCodeCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 344 · function

```
void SNiagaraGeneratedCodeView::OnCodeCompiled()
```

Передаёт управление UpdateUI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает UpdateUI()
```

<a id="sym-393504"></a>

## SNiagaraGeneratedCodeView::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 349 · function

```
void SNiagaraGeneratedCodeView::SystemSelectionChanged()
```

Передаёт управление UpdateUI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает UpdateUI()
```

<a id="sym-393505"></a>

## SNiagaraGeneratedCodeView::UpdateUI

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 354 · function

```
void SNiagaraGeneratedCodeView::UpdateUI()
```

AST · строки 354–516

```
356 Операция — enum EScriptDisplayType { HLSL_SCRIPT_TYPE, GPU_SCRIPT_TYPE, ASSEMBLY_SCRIPT_TYPE, EVVM_ASSEMBLY_SCRIPT_TYPE, }
366 Записывает в bUIUpdatePending значение true
368 Объявляет — TArray<UNiagaraScript*> Scripts;
369 Объявляет — TArray<EScriptDisplayType> ScriptDisplayTypes;
370 Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
371 Вызывает Scripts.Add(System.GetSystemSpawnScript())
372 Вызывает Scripts.Add(System.GetSystemUpdateScript())
374 Объявляет — TArray<FGuid> SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
375 Если (SelectedEmitterHandleIds.Num() == 1)
377   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> SelectedEmitterHandleViewModel = SystemViewModel->GetEmitterHandleViewModelById(SelectedEmitterHandleIds[0]);
379   Объявляет — FNiagaraEmitterHandle* Handle = SelectedEmitterHandleViewModel.IsValid() ? SelectedEmitterHandleViewModel->GetEmitterHandle() : nullptr;
380   Объявляет — const FVersionedNiagaraEmitterData* EmitterData = Handle ? Handle->GetEmitterData() : nullptr;
381   Если (EmitterData)
383     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
384     Вызывает EmitterData->GetScripts(EmitterScripts)
385     Вызывает Scripts.Append(EmitterScripts)
390 Объявляет — int32 OriginalScriptCount = Scripts.Num();
391 Вызывает ScriptDisplayTypes.AddUninitialized(OriginalScriptCount)
392 Цикл — for (int32 i = 0; i < OriginalScriptCount; i++)
394   Объявляет — UNiagaraScript* Script = Scripts[i];
395   Если (Script->GetUsage() == ENiagaraScriptUsage::ParticleGPUComputeScript)
397     Записывает в ScriptDisplayTypes[i] значение GPU_SCRIPT_TYPE
399   Иначе
401     Записывает в ScriptDisplayTypes[i] значение HLSL_SCRIPT_TYPE
403     Вызывает Scripts.Add(Script)
404     Вызывает ScriptDisplayTypes.Add(ASSEMBLY_SCRIPT_TYPE)
406     Вызывает Scripts.Add(Script)
407     Вызывает ScriptDisplayTypes.Add(EVVM_ASSEMBLY_SCRIPT_TYPE)
411 Вызывает GeneratedCode.SetNum(Scripts.Num())
413 Если (TabState >= (uint32)GeneratedCode.Num())
415   Записывает в TabState значение 0
418 Вызывает TextBodyContainer->ClearChildren()
420 Цикл — for (int32 i = 0; i < GeneratedCode.Num(); i++)
422   Записывает в GeneratedCode[i].Hlsl значение FText::GetEmpty()
424   Если (Scripts[i] != nullptr)
426     Объявляет — const FNiagaraVMExecutableData& ExeData = Scripts[i]->GetVMExecutableData();
428     Записывает в GeneratedCode[i].Usage значение Scripts[i]->Usage
429     Записывает в GeneratedCode[i].UsageId значение Scripts[i]->GetUsageId()
431     Если (ExeData.IsValid())
433       Объявляет — const FString* SourceText = nullptr;
434       Объявляет — bool bAddLineNumbers = false;
436       Объявляет — FText AssemblyIdText = FText::GetEmpty();
438       Выбор ветви — switch (ScriptDisplayTypes[i])
441         Ветка GPU_SCRIPT_TYPE
442           Записывает в SourceText значение &ExeData.LastHlslTranslationGPU
443           Записывает в bAddLineNumbers значение true
444           Выходит из ближайшего цикла или switch — break;
446         Ветка ASSEMBLY_SCRIPT_TYPE
447           Записывает в SourceText значение &ExeData.LastAssemblyTranslation
448           Записывает в AssemblyIdText значение LOCTEXT("IsAssembly", "Assembly")
449           Выходит из ближайшего цикла или switch — break;
451         Ветка EVVM_ASSEMBLY_SCRIPT_TYPE
452           Записывает в SourceText значение &ExeData.LastExperimentalAssemblyScript
453           Записывает в AssemblyIdText значение LOCTEXT("IsEVVMAssembly", "EVVM Assembly")
454           Выходит из ближайшего цикла или switch — break;
456         Ветка default
457           Записывает в SourceText значение &ExeData.LastHlslTranslation
458           Записывает в bAddLineNumbers значение true
459           Выходит из ближайшего цикла или switch — break;
462       Если (Scripts[i]->Usage == ENiagaraScriptUsage::ParticleEventScript)
464         Объявляет — FText EventName;
465         Если (FNiagaraEditorUtilities::TryGetEventDisplayName(Scripts[i]->GetTypedOuter<UNiagaraEmitter>(), Scripts[i]->GetUsageId(), EventName) == false)
467           Записывает в EventName значение NSLOCTEXT("NiagaraNodeOutput", "UnknownEventName", "Unknown")
469         Записывает в GeneratedCode[i].UsageName значение FText::Format(LOCTEXT("UsageNameEvent", "{0}-{1}{2}"), ScriptEnum->GetDisplayNameTextByValue((int64)Scripts[i]->Usage), EventName, AssemblyIdText)
472       Иначе
472         Если (ScriptDisplayTypes[i] == GPU_SCRIPT_TYPE && i == GeneratedCode.Num() - 1 && Scripts[i]->IsParticleSpawnScript())
474           Записывает в GeneratedCode[i].UsageName значение LOCTEXT("UsageNameGPU", "GPU Spawn/Update")
476         Иначе
478           Записывает в GeneratedCode[i].UsageName значение FText::Format(LOCTEXT("UsageName", "{0}{1}"), ScriptEnum->GetDisplayNameTextByValue((int64)Scripts[i]->Usage), AssemblyIdText)
481       Если (SourceText && SourceText->Len() > 0)
483         Если (bAddLineNumbers)
485           Объявляет — FString SumString;
486           Объявляет — TArray<FString> OutputByLines;
488           Вызывает SourceText->ParseIntoArrayLines(OutputByLines, false)
490           Вызывает SumString.Reserve(SourceText->Len() + OutputByLines.Num() * 10)
491           Вызывает GeneratedCode[i].HlslByLines.Reset(OutputByLines.Num())
493           Цикл — for (int32 k = 0; k < OutputByLines.Num(); k++)
495             Вызывает GeneratedCode[i].HlslByLines.Add(FString::Printf(TEXT("/*%04d*/\t\t%s\r\n"), k, *OutputByLines[k]))
496             Вызывает SumString.Append(GeneratedCode[i].HlslByLines[k])
498           Записывает в GeneratedCode[i].Hlsl значение FText::FromString(SumString)
500         Иначе
502           Записывает в GeneratedCode[i].Hlsl значение FText::FromString(*SourceText)
503           Вызывает SourceText->ParseIntoArrayLines(GeneratedCode[i].HlslByLines, false)
508   Иначе
510     Записывает в GeneratedCode[i].Usage значение ENiagaraScriptUsage::ParticleSpawnScript
511     Записывает в GeneratedCode[i].UsageName значение LOCTEXT("UsageNameInvalid", "Invalid")
```

<a id="sym-393506"></a>

## SNiagaraGeneratedCodeView::UpdateUI_Internal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 518 · function

```
void SNiagaraGeneratedCodeView::UpdateUI_Internal()
```

AST · строки 518–576

```
520 Записывает в bUIUpdatePending значение false
522 Цикл — for (int32 i = 0; i < GeneratedCode.Num(); i++)
524   Если (!GeneratedCode[i].HorizontalScrollBar.IsValid())
526     Записывает в GeneratedCode[i].HorizontalScrollBar значение SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f))
531   Если (!GeneratedCode[i].VerticalScrollBar.IsValid())
533     Записывает в GeneratedCode[i].VerticalScrollBar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f))
538   Если (!GeneratedCode[i].Container.IsValid())
540     Операция — SAssignNew(GeneratedCode[i].Container, SVerticalBox) .Visibility(this, &SNiagaraGeneratedCodeView::GetViewVisibility, (uint32)i) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(GeneratedCode[i].Text, SMultiLineEditableTextBox) .ClearTextSelectionOnFocusLoss(false) .IsReadOnly(true) .Marshaller(SyntaxHighlighter) .SearchText(this, &SNiagaraGeneratedCodeView::GetSearchText) ] + SHorizontalBox::Slot() .AutoWidth() [ GeneratedCode[i].VerticalScrollBar.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ GeneratedCode[i].HorizontalScrollBar.ToSharedRef() ]
567   Вызывает GeneratedCode[i].Text->SetText(GeneratedCode[i].Hlsl)
569   Операция — TextBodyContainer->AddSlot() [ GeneratedCode[i].Container.ToSharedRef() ]
575 Вызывает DoSearch(SearchBox->GetText())
```

<a id="sym-393507"></a>

## SNiagaraGeneratedCodeView::~SNiagaraGeneratedCodeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 578 · function

```
SNiagaraGeneratedCodeView::~SNiagaraGeneratedCodeView()
```

AST · строки 578–593

```
580 Если (SystemViewModel.IsValid())
582   Если (SystemViewModel->GetSelectionViewModel())
584     Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().RemoveAll(this)
587   Если (SystemViewModel->GetSystemScriptViewModel().IsValid())
589     Вызывает SystemViewModel->GetSystemScriptViewModel()->OnSystemCompiled().RemoveAll(this)
```

<a id="sym-393508"></a>

## SNiagaraGeneratedCodeView::GetSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 595 · function

```
FText SNiagaraGeneratedCodeView::GetSearchText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает SearchBox->GetText()
```

<a id="sym-393509"></a>

## SNiagaraGeneratedCodeView::OnTabChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 600 · function

```
void SNiagaraGeneratedCodeView::OnTabChanged(uint32 Tab)
```

AST · строки 600–604

```
602 Записывает в TabState значение Tab
603 Вызывает DoSearch(SearchBox->GetText())
```

<a id="sym-393510"></a>

## SNiagaraGeneratedCodeView::TabHasScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 607 · function

```
bool SNiagaraGeneratedCodeView::TabHasScriptData() const
```

AST · строки 607–610

```
609 Возвращает !GeneratedCode[TabState].Hlsl.IsEmpty()
```

<a id="sym-393511"></a>

## SNiagaraGeneratedCodeView::GetTabCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 612 · function

```
bool SNiagaraGeneratedCodeView::GetTabCheckedState(uint32 Tab) const
```

AST · строки 612–615

```
614 Возвращает TabState == Tab ? true : false
```

<a id="sym-393512"></a>

## SNiagaraGeneratedCodeView::GetViewVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.cpp, строка 617 · function

```
EVisibility SNiagaraGeneratedCodeView::GetViewVisibility(uint32 Tab) const
```

AST · строки 617–620

```
619 Возвращает TabState == Tab ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393513"></a>

## SNiagaraGeneratedCodeView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 28 · function

```
SNiagaraGeneratedCodeView::SLATE_BEGIN_ARGS(SNiagaraGeneratedCodeView)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-393514"></a>

## SNiagaraGeneratedCodeView::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 31 · prototype

```
SNiagaraGeneratedCodeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393515"></a>

## SNiagaraGeneratedCodeView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 33 · prototype

```
void SNiagaraGeneratedCodeView::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<SDockTab> InOwnerTab)
```

[Разбор связанной реализации](symbols-0394.md#sym-393491)

<a id="sym-393516"></a>

## SNiagaraGeneratedCodeView::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 34 · prototype

```
void SNiagaraGeneratedCodeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0394.md#sym-393493)

<a id="sym-393517"></a>

## SNiagaraGeneratedCodeView::~SNiagaraGeneratedCodeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 35 · prototype

```
SNiagaraGeneratedCodeView::~SNiagaraGeneratedCodeView()
```

[Разбор связанной реализации](symbols-0394.md#sym-393507)

<a id="sym-393518"></a>

## SNiagaraGeneratedCodeView::OnCodeCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 37 · prototype

```
void SNiagaraGeneratedCodeView::OnCodeCompiled()
```

[Разбор связанной реализации](symbols-0394.md#sym-393503)

<a id="sym-393519"></a>

## SNiagaraGeneratedCodeView::UpdateUI

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 41 · prototype

```
void SNiagaraGeneratedCodeView::UpdateUI()
```

[Разбор связанной реализации](symbols-0394.md#sym-393505)

<a id="sym-393520"></a>

## SNiagaraGeneratedCodeView::UpdateUI_Internal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 42 · prototype

```
void SNiagaraGeneratedCodeView::UpdateUI_Internal()
```

[Разбор связанной реализации](symbols-0394.md#sym-393506)

<a id="sym-393521"></a>

## SNiagaraGeneratedCodeView::SetSearchMofN

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 70 · prototype

```
void SNiagaraGeneratedCodeView::SetSearchMofN()
```

[Разбор связанной реализации](symbols-0394.md#sym-393501)

<a id="sym-393522"></a>

## SNiagaraGeneratedCodeView::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 72 · prototype

```
void SNiagaraGeneratedCodeView::SystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393504)

<a id="sym-393523"></a>

## SNiagaraGeneratedCodeView::OnTabChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 73 · prototype

```
void SNiagaraGeneratedCodeView::OnTabChanged(uint32 Tab)
```

[Разбор связанной реализации](symbols-0394.md#sym-393509)

<a id="sym-393524"></a>

## SNiagaraGeneratedCodeView::GetTabCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 74 · prototype

```
bool SNiagaraGeneratedCodeView::GetTabCheckedState(uint32 Tab) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393511)

<a id="sym-393525"></a>

## SNiagaraGeneratedCodeView::GetViewVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 75 · prototype

```
EVisibility SNiagaraGeneratedCodeView::GetViewVisibility(uint32 Tab) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393512)

<a id="sym-393526"></a>

## SNiagaraGeneratedCodeView::TabHasScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 76 · prototype

```
bool SNiagaraGeneratedCodeView::TabHasScriptData() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393510)

<a id="sym-393527"></a>

## SNiagaraGeneratedCodeView::OnCopyPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 77 · prototype

```
FReply SNiagaraGeneratedCodeView::OnCopyPressed()
```

[Разбор связанной реализации](symbols-0394.md#sym-393498)

<a id="sym-393528"></a>

## SNiagaraGeneratedCodeView::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 78 · prototype

```
void SNiagaraGeneratedCodeView::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0394.md#sym-393499)

<a id="sym-393529"></a>

## SNiagaraGeneratedCodeView::OnSearchTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 79 · prototype

```
void SNiagaraGeneratedCodeView::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0394.md#sym-393502)

<a id="sym-393530"></a>

## SNiagaraGeneratedCodeView::SearchUpClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 80 · prototype

```
FReply SNiagaraGeneratedCodeView::SearchUpClicked()
```

[Разбор связанной реализации](symbols-0394.md#sym-393497)

<a id="sym-393531"></a>

## SNiagaraGeneratedCodeView::SearchDownClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 81 · prototype

```
FReply SNiagaraGeneratedCodeView::SearchDownClicked()
```

[Разбор связанной реализации](symbols-0394.md#sym-393496)

<a id="sym-393532"></a>

## SNiagaraGeneratedCodeView::MakeScriptMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 82 · prototype

```
TSharedRef<SWidget> SNiagaraGeneratedCodeView::MakeScriptMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393495)

<a id="sym-393533"></a>

## SNiagaraGeneratedCodeView::DoSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 83 · prototype

```
void SNiagaraGeneratedCodeView::DoSearch(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0394.md#sym-393500)

<a id="sym-393534"></a>

## SNiagaraGeneratedCodeView::GetCurrentScriptNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 84 · prototype

```
FText SNiagaraGeneratedCodeView::GetCurrentScriptNameText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393494)

<a id="sym-393535"></a>

## SNiagaraGeneratedCodeView::GetSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGeneratedCodeView.h, строка 86 · prototype

```
FText SNiagaraGeneratedCodeView::GetSearchText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393508)

<a id="sym-393536"></a>

## SNiagaraGraphActionMenu::~SNiagaraGraphActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 24 · function

```
SNiagaraGraphActionMenu::~SNiagaraGraphActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-393537"></a>

## SNiagaraGraphActionMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 29 · function

```
void SNiagaraGraphActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 29–104

```
31 Записывает в this->GraphObj значение InArgs._GraphObj
32 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
33 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
34 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
35 Записывает в this->AutoExpandActionMenu значение InArgs._AutoExpandActionMenu
37 Вызывает SAssignNew(FilterBox, SNiagaraFilterBox, SNiagaraFilterBox::FFilterOptions()) .bLibraryOnly(this, &SNiagaraGraphActionMenu::GetLibraryOnly) .OnLibraryOnlyChanged(this, &SNiagaraGraphActionMenu::SetLibraryOnly) .OnSourceFiltersChanged(this, &SNiagaraGraphActionMenu::TriggerRefresh)
43 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(1.0f) .AutoHeight() [ FilterBox.ToSharedRef() ] + SVerticalBox::Slot() [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(450) .HeightOverride(400) [ SAssignNew(ActionSelector, SNiagaraMenuActionSelector) .Items(CollectAllActions()) .OnGetCategoriesForItem(this, &SNiagaraGraphActionMenu::OnGetCategoriesForItem) .OnGetSectionsForItem(this, &SNiagaraGraphActionMenu::OnGetSectionsForItem) .OnCompareSectionsForEquality(this, &SNiagaraGraphActionMenu::OnCompareSectionsForEquality) .OnCompareSectionsForSorting(this, &SNiagaraGraphActionMenu::OnCompareSectionsForSorting) .OnCompareCategoriesForEquality(this, &SNiagaraGraphActionMenu::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraGraphActionMenu::OnCompareCategoriesForSorting) .OnCompareItemsForSorting(this, &SNiagaraGraphActionMenu::OnCompareItemsForSorting) .OnDoesItemMatchFilterText_Lambda([](const FText& FilterText, const TSharedPtr<FNiagaraAction_NewNode>& Item) { return FNiagaraEditorUtilities::DoesItemMatchFilterText(FilterText, Item); }) .OnGenerateWidgetForSection(this, &SNiagaraGraphActionMenu::OnGenerateWidgetForSection) .OnGenerateWidgetForCategory(this, &SNiagaraGraphActionMenu::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraGraphActionMenu::OnGenerateWidgetForItem) .OnGetItemWeight_Lambda([](const TSharedPtr<FNiagaraAction_NewNode>& InCurrentAction, const TArray<FString>& InFilterTerms) { return FNiagaraEditorUtilities::GetWeightForItem(InCurrentAction, SNiagaraGraphActionMenu::FavoriteActionsProfile, InFilterTerms); }) .OnItemActivated(this, &SNiagaraGraphActionMenu::OnItemActivated) .AllowMultiselect(false) .OnDoesItemPassCustomFilter(this, &SNiagaraGraphActionMenu::DoesItemPassCustomFilter) .OnDoesSectionPassCustomFilter(this, &SNiagaraGraphActionMenu::DoesSectionPassCustomFilter) .ClickActivateMode(EItemSelectorClickActivateMode::SingleClick) .ExpandInitially(false) .OnItemRowHoverEvent_Lambda([](const TSharedPtr<FNiagaraAction_NewNode>& Item, bool bHover) { Item->bIsHovered = bHover; }) .OnGetSectionData_Lambda([](const ENiagaraMenuSections& Section) { if(Section == ENiagaraMenuSections::Suggested) { return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true); } return SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false); }) ] ] ] )
```

<a id="sym-393538"></a>

## SNiagaraGraphActionMenu::Construct::__anon21683e1a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 71 · function

```
SNiagaraGraphActionMenu::Construct::__anon21683e1a0102(const FText& FilterText, const TSharedPtr<FNiagaraAction_NewNode>& Item)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает FNiagaraEditorUtilities::DoesItemMatchFilterText(FilterText, Item)
```

<a id="sym-393539"></a>

## SNiagaraGraphActionMenu::Construct::__anon21683e1a0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 78 · function

```
SNiagaraGraphActionMenu::Construct::__anon21683e1a0202(const TSharedPtr<FNiagaraAction_NewNode>& InCurrentAction, const TArray<FString>& InFilterTerms)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает FNiagaraEditorUtilities::GetWeightForItem(InCurrentAction, SNiagaraGraphActionMenu::FavoriteActionsProfile, InFilterTerms)
```

<a id="sym-393540"></a>

## SNiagaraGraphActionMenu::Construct::__anon21683e1a0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 88 · function

```
SNiagaraGraphActionMenu::Construct::__anon21683e1a0302(const TSharedPtr<FNiagaraAction_NewNode>& Item, bool bHover)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Записывает в Item->bIsHovered значение bHover
```

<a id="sym-393541"></a>

## SNiagaraGraphActionMenu::Construct::__anon21683e1a0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 92 · function

```
SNiagaraGraphActionMenu::Construct::__anon21683e1a0402(const ENiagaraMenuSections& Section)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — []
93 Если (Section == ENiagaraMenuSections::Suggested)
95   Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::List, true)
98 Возвращает SNiagaraMenuActionSelector::FSectionData(SNiagaraMenuActionSelector::FSectionData::Tree, false)
```

<a id="sym-393542"></a>

## SNiagaraGraphActionMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 107 · function

```
TArray<TSharedPtr<FNiagaraAction_NewNode>> SNiagaraGraphActionMenu::CollectAllActions()
```

AST · строки 107–115

```
109 Записывает в OwnerOfTemporaries значение NewObject<UEdGraph>((UObject*)GetTransientPackage())
111 Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(GraphObj->GetSchema());
113 Объявляет — TArray<TSharedPtr<FNiagaraAction_NewNode>> Actions = Schema->GetGraphActions(GraphObj, DraggedFromPins.Num() > 0 ? DraggedFromPins[0] : nullptr, OwnerOfTemporaries);
114 Возвращает Actions
```

<a id="sym-393543"></a>

## SNiagaraGraphActionMenu::GetFilterTextBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 117 · function

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::GetFilterTextBox()
```

Возвращает результат ActionSelector->GetSearchBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает ActionSelector->GetSearchBox()
```

<a id="sym-393544"></a>

## SNiagaraGraphActionMenu::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 122 · function

```
TArray<FString> SNiagaraGraphActionMenu::OnGetCategoriesForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

AST · строки 122–125

```
124 Возвращает Item->Categories
```

<a id="sym-393545"></a>

## SNiagaraGraphActionMenu::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 127 · function

```
TArray<ENiagaraMenuSections> SNiagaraGraphActionMenu::OnGetSectionsForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

AST · строки 127–142

```
129 Объявляет — TArray<ENiagaraMenuSections> Sections{ENiagaraMenuSections::General};
131 Если (Item->FavoritesActionData.IsSet())
133   Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(SNiagaraGraphActionMenu::FavoriteActionsProfile);
134   Объявляет — TOptional<bool> bIsFavorite = ActionsProfile.IsFavorite(Item->FavoritesActionData.GetValue());
135   Если (bIsFavorite.IsSet() && bIsFavorite.GetValue())
137     Вызывает Sections.Add(ENiagaraMenuSections::Suggested)
141 Возвращает Sections
```

<a id="sym-393546"></a>

## SNiagaraGraphActionMenu::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 144 · function

```
bool SNiagaraGraphActionMenu::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор == для левого операнда SectionA и правого операнда SectionB.

AST · строки 144–147

```
146 Возвращает SectionA == SectionB
```

<a id="sym-393547"></a>

## SNiagaraGraphActionMenu::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 149 · function

```
bool SNiagaraGraphActionMenu::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

Результат определяет оператор < для левого операнда SectionA и правого операнда SectionB.

AST · строки 149–152

```
151 Возвращает SectionA < SectionB
```

<a id="sym-393548"></a>

## SNiagaraGraphActionMenu::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 154 · function

```
bool SNiagaraGraphActionMenu::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 154–157

```
156 Возвращает CategoryA.Compare(CategoryB) == 0
```

<a id="sym-393549"></a>

## SNiagaraGraphActionMenu::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 159 · function

```
bool SNiagaraGraphActionMenu::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

AST · строки 159–163

```
162 Возвращает CategoryA.Compare(CategoryB) < 0
```

<a id="sym-393550"></a>

## SNiagaraGraphActionMenu::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 165 · function

```
bool SNiagaraGraphActionMenu::OnCompareItemsForEquality(const TSharedPtr<FNiagaraAction_NewNode> & ItemA,const TSharedPtr<FNiagaraAction_NewNode> & ItemB)
```

Возвращает результат ItemA->DisplayName.EqualTo с аргументами ItemB->DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает ItemA->DisplayName.EqualTo(ItemB->DisplayName)
```

<a id="sym-393551"></a>

## SNiagaraGraphActionMenu::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 170 · function

```
bool SNiagaraGraphActionMenu::OnCompareItemsForSorting(const TSharedPtr<FNiagaraAction_NewNode> & ItemA,const TSharedPtr<FNiagaraAction_NewNode> & ItemB)
```

AST · строки 170–173

```
172 Возвращает ItemA->DisplayName.CompareTo(ItemB->DisplayName) == -1
```

<a id="sym-393552"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 175 · function

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

AST · строки 175–183

```
177 Объявляет — UEnum* SectionEnum = StaticEnum<ENiagaraMenuSections>();
178 Объявляет — FText TextContent = SectionEnum->GetDisplayNameTextByValue((int64) Section);
180 Возвращает SNew(STextBlock) .Text(TextContent) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.AssetPickerAssetCategoryText")
```

<a id="sym-393553"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 185 · function

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForCategory(const FString & Category)
```

AST · строки 185–193

```
187 Объявляет — FText TextContent = FText::FromString(Category);
189 Возвращает SNew(SRichTextBlock) .Text(TextContent) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FNiagaraEditorStyle::Get(), "ActionMenu.HeadingTextBlock")
```

<a id="sym-393554"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 195 · function

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

AST · строки 195–202

```
197 Объявляет — FCreateNiagaraWidgetForActionData ActionData(Item);
198 Записывает в ActionData.HighlightText значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SNiagaraGraphActionMenu::GetFilterText))
199 Записывает в ActionData.FavoriteActionsProfileName значение SNiagaraGraphActionMenu::FavoriteActionsProfile
200 Записывает в ActionData.PreviewMovieViewModel значение ViewModel ? ViewModel->GetPreviewMovieViewModel() : nullptr
201 Возвращает SNew(SNiagaraActionWidget, ActionData)
```

<a id="sym-393555"></a>

## SNiagaraGraphActionMenu::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 204 · function

```
void SNiagaraGraphActionMenu::OnItemActivated(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

AST · строки 204–208

```
206 Вызывает Item->CreateNode(GraphObj, DraggedFromPins, NewNodePosition)
207 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-393556"></a>

## SNiagaraGraphActionMenu::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 210 · function

```
void SNiagaraGraphActionMenu::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

AST · строки 210–227

```
212 Вызывает ActionSelector->RefreshAllCurrentItems()
214 Объявляет — TArray<bool> States;
215 Вызывает SourceState.GenerateValueArray(States)
217 Объявляет — int32 NumActive = 0;
218 Перебор — for(bool& State : States)
220   Если (State == true)
222     Операция — NumActive++
226 Вызывает ActionSelector->ExpandTree()
```

<a id="sym-393557"></a>

## SNiagaraGraphActionMenu::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 229 · function

```
void SNiagaraGraphActionMenu::SetLibraryOnly(bool bInIsLibraryOnly)
```

AST · строки 229–233

```
231 Записывает в bLibraryOnly значение bInIsLibraryOnly
232 Вызывает ActionSelector->RefreshAllCurrentItems(true)
```

<a id="sym-393558"></a>

## SNiagaraGraphActionMenu::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 235 · function

```
bool SNiagaraGraphActionMenu::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

AST · строки 235–239

```
237 Объявляет — bool bLibraryConditionFulfilled = (bLibraryOnly && Item->bIsInLibrary) || !bLibraryOnly;
238 Возвращает FilterBox->IsSourceFilterActive(Item->SourceData.Source) && bLibraryConditionFulfilled
```

<a id="sym-393559"></a>

## SNiagaraGraphActionMenu::DoesSectionPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionMenu.cpp, строка 241 · function

```
bool SNiagaraGraphActionMenu::DoesSectionPassCustomFilter(const ENiagaraMenuSections & Section)
```

AST · строки 241–249

```
243 Если (Section == ENiagaraMenuSections::Suggested && !ActionSelector->IsSearching())
245   Возвращает false
248 Возвращает true
```

<a id="sym-393560"></a>

## SNiagaraGraphActionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 21 · function

```
void SNiagaraGraphActionWidget::Construct(const FArguments & InArgs,const FCreateWidgetForActionData * InCreateData)
```

AST · строки 21–73

```
23 Записывает в ActionPtr значение InCreateData->Action
24 Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
26 Объявляет — TSharedPtr<FNiagaraMenuAction> NiagaraAction = StaticCastSharedPtr<FNiagaraMenuAction>(InCreateData->Action);
28 Объявляет — TSharedPtr<SWidget> NameWidget;
29 Если (NiagaraAction->GetParameterVariable().IsSet())
31   Записывает в NameWidget значение SNew(SNiagaraParameterName) .ParameterName(NiagaraAction->GetParameterVariable()->GetName()) .IsReadOnly(true) .HighlightText(InArgs._HighlightText) .DecoratorHAlign(HAlign_Right) .DecoratorPadding(FMargin(7.0f, 0.0f, 0.0f, 0.0f)) .Decorator() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterName.TypeText") .Text(NiagaraAction->GetParameterVariable()->GetType().GetNameText()) ]
44 Иначе
46   Записывает в NameWidget значение SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InCreateData->Action->GetMenuDescription()) .HighlightText(InArgs._HighlightText)
52 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InCreateData->Action->GetTooltipDescription()) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ NameWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SImage) .Image(NiagaraAction->IsExperimental ? FAppStyle::GetBrush("Icons.Info") : nullptr) .Visibility(NiagaraAction->IsExperimental ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(NiagaraAction->IsExperimental ? LOCTEXT("ScriptExperimentalToolTip", "This script is experimental, use with care!") : FText::GetEmpty()) ] ]
```

<a id="sym-393561"></a>

## SNiagaraGraphActionWidget::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 75 · function

```
FReply SNiagaraGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 75–83

```
77 Если (MouseButtonDownDelegate.Execute(ActionPtr))
79   Возвращает FReply::Handled()
82 Возвращает FReply::Unhandled()
```

<a id="sym-393562"></a>

## SNiagaraActionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 85 · function

```
void SNiagaraActionWidget::Construct(const FArguments & InArgs,const FCreateNiagaraWidgetForActionData & InCreateData)
```

AST · строки 85–179

```
87 Записывает в ActionPtr значение InCreateData.Action
88 Записывает в FavoriteProfileName значение InCreateData.FavoriteActionsProfileName
89 Записывает в PreviewMovieViewModel значение InCreateData.PreviewMovieViewModel
91 Объявляет — TSharedPtr<SWidget> NameWidget;
92 Если (ActionPtr->GetParameterVariable().IsSet())
94   Объявляет — TSharedRef<SNiagaraParameterName> ParameterNameWidget = SNew(SNiagaraParameterName) .ParameterName(ActionPtr->GetParameterVariable()->GetName()) .IsReadOnly(true) .HighlightText(InCreateData.HighlightText) .DecoratorHAlign(HAlign_Right) .DecoratorPadding(FMargin(7.0f, 0.0f, 0.0f, 0.0f));
101   Если (InArgs._bShowTypeIfParameter)
103     Вызывает ParameterNameWidget->UpdateDecorator( SNew(STextBlock) .Text(ActionPtr->GetParameterVariable()->GetType().GetNameText()) .HighlightText(InCreateData.HighlightText) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterName.TypeText"))
109   Записывает в NameWidget значение ParameterNameWidget
111 Иначе
113   Записывает в NameWidget значение SNew(STextBlock) .Text(ActionPtr->DisplayName) .WrapTextAt(300.f) .TextStyle(FNiagaraEditorStyle::Get(), "ActionMenu.ActionTextBlock") .HighlightText(InCreateData.HighlightText)
120 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTip(this, &SNiagaraActionWidget::GetCustomTooltip) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ NameWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SImage) .Image(ActionPtr->bIsExperimental ? FAppStyle::GetBrush("Icons.Info") : nullptr) .Visibility(ActionPtr->bIsExperimental ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(ActionPtr->bIsExperimental ? LOCTEXT("ScriptExperimentalToolTip", "This script is experimental, use with care!") : FText::GetEmpty()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreateFavoriteActionWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Orientation(EOrientation::Orient_Vertical) .Visibility(ActionPtr->SourceData.bDisplaySource ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(SBox) .WidthOverride(90.f) .Visibility(ActionPtr->SourceData.bDisplaySource ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(STextBlock) .Text(ActionPtr->SourceData.SourceText) .ColorAndOpacity(FNiagaraEditorUtilities::GetScriptSourceColor(ActionPtr->SourceData.Source)) .TextStyle(FNiagaraEditorStyle::Get(), "GraphActionMenu.ActionSourceTextBlock") ] ] ]
```

<a id="sym-393563"></a>

## SNiagaraActionWidget::CreateFavoriteActionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 181 · function

```
TSharedRef<SWidget> SNiagaraActionWidget::CreateFavoriteActionWidget()
```

AST · строки 181–199

```
183 Возвращает SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SButton) .ContentPadding(FMargin(0.f)) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SNiagaraActionWidget::OnFavoriteStateChanged) .Visibility(this, &SNiagaraActionWidget::OnShouldShowFavoriteButton) .ToolTipText(this, &SNiagaraActionWidget::GetFavoriteButtonTooltipText) [ SNew(SImage) .Image(this, &SNiagaraActionWidget::GetFavoriteBrush) ] ]
```

<a id="sym-393564"></a>

## SNiagaraActionWidget::OnFavoriteStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 201 · function

```
FReply SNiagaraActionWidget::OnFavoriteStateChanged()
```

AST · строки 201–213

```
204 Если (FavoriteProfileName.IsSet() == false || ActionPtr->FavoritesActionData.IsSet() == false)
206   Возвращает FReply::Handled()
209 Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(FavoriteProfileName.GetValue());
210 Вызывает ActionsProfile.ToggleFavoriteAction(ActionPtr->FavoritesActionData.GetValue())
212 Возвращает FReply::Handled()
```

<a id="sym-393565"></a>

## SNiagaraActionWidget::OnGetIsFavorite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 215 · function

```
ECheckBoxState SNiagaraActionWidget::OnGetIsFavorite() const
```

AST · строки 215–224

```
217 Если (FavoriteProfileName.IsSet() == false || ActionPtr->FavoritesActionData.IsSet() == false)
219   Возвращает ECheckBoxState::Undetermined
222 Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(FavoriteProfileName.GetValue());
223 Возвращает ActionsProfile.IsFavorite(ActionPtr->FavoritesActionData.GetValue()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393566"></a>

## SNiagaraActionWidget::OnShouldShowFavoriteButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 226 · function

```
EVisibility SNiagaraActionWidget::OnShouldShowFavoriteButton() const
```

AST · строки 226–234

```
228 Если (FavoriteProfileName.IsSet() == false || ActionPtr->FavoritesActionData.IsSet() == false)
230   Возвращает EVisibility::Collapsed
233 Возвращает ActionPtr->bIsHovered ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393567"></a>

## SNiagaraActionWidget::GetFavoriteBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 236 · function

```
const FSlateBrush * SNiagaraActionWidget::GetFavoriteBrush() const
```

AST · строки 236–250

```
238 Если (FavoriteProfileName.IsSet() == false || ActionPtr->FavoritesActionData.IsSet() == false)
240   Возвращает FAppStyle::GetNoBrush()
243 Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(FavoriteProfileName.GetValue());
244 Если (ActionsProfile.IsFavorite(ActionPtr->FavoritesActionData.GetValue()))
246   Возвращает FAppStyle::GetBrush("Icons.Star")
249 Возвращает FAppStyle::GetBrush("Icons.Star.Outline")
```

<a id="sym-393568"></a>

## SNiagaraActionWidget::GetFavoriteButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 252 · function

```
FText SNiagaraActionWidget::GetFavoriteButtonTooltipText() const
```

AST · строки 252–266

```
254 Если (FavoriteProfileName.IsSet() == false || ActionPtr->FavoritesActionData.IsSet() == false)
256   Возвращает FText::GetEmpty()
259 Объявляет — FNiagaraFavoriteActionsProfile& ActionsProfile = UNiagaraFavoriteActionsConfig::Get()->GetActionsProfile(FavoriteProfileName.GetValue());
260 Если (ActionsProfile.IsFavorite(ActionPtr->FavoritesActionData.GetValue()))
262   Возвращает LOCTEXT("UnfavoriteButtonTooltip", "Remove this action from favorites")
265 Возвращает LOCTEXT("FavoriteButtonTooltip", "Add this action to favorites")
```

<a id="sym-393569"></a>

## SNiagaraActionWidget::GetCustomTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphActionWidget.cpp, строка 268 · function

```
TSharedPtr<IToolTip> SNiagaraActionWidget::GetCustomTooltip() const
```

AST · строки 268–286

```
270 Объявляет — using namespace FNiagaraEditorUtilities::Tooltips;
272 Если (PreviewMovieViewModel.IsValid() && ActionPtr->PreviewMoviePath.IsSet())
274   Вызывает PreviewMovieViewModel.Pin()->PlayMovie(ActionPtr->PreviewMoviePath.GetValue())
277 Если (TooltipCache.IsValid() == false)
279   Объявляет — FCreateTooltipArguments CreateTooltipArguments;
280   Записывает в CreateTooltipArguments.bTryCreatePreviewMovie значение GetDefault<UNiagaraEditorSettings>()->bDisplayPreviewMoviesInTooltips
281   Записывает в CreateTooltipArguments.PreviewMovieOwner значение PreviewMovieViewModel.IsValid() ? PreviewMovieViewModel.Pin() : nullptr
282   Записывает в TooltipCache значение CreateTooltipForNiagaraAction(ActionPtr.ToSharedRef(), CreateTooltipArguments)
285 Возвращает TooltipCache.ToSharedRef()
```

<a id="sym-393570"></a>

## SNiagaraGraphNode::SNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 21 · function

```
SNiagaraGraphNode::SNiagaraGraphNode()
```

AST · строки 21–24

```
21 Инициализирует — : SGraphNode()
23 Записывает в NiagaraNode значение nullptr
```

<a id="sym-393571"></a>

## SNiagaraGraphNode::~SNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 26 · function

```
SNiagaraGraphNode::~SNiagaraGraphNode()
```

AST · строки 26–32

```
28 Если (NiagaraNode.IsValid())
30   Вызывает NiagaraNode->OnVisualsChanged().RemoveAll(this)
```

<a id="sym-393572"></a>

## SNiagaraGraphNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 34 · function

```
void SNiagaraGraphNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 34–43

```
36 Записывает в GraphNode значение InGraphNode
37 Записывает в NiagaraNode значение Cast<UNiagaraNode>(InGraphNode)
38 Записывает в CompactTitle значение NiagaraNode->GetCompactTitle()
39 Записывает в bShowPinNamesInCompactMode значение NiagaraNode->ShouldShowPinNamesInCompactMode()
40 Записывает в CompactNodeTitleFontSizeOverride значение NiagaraNode->GetCompactModeFontSizeOverride()
41 Вызывает RegisterNiagaraGraphNode(InGraphNode)
42 Вызывает UpdateGraphNode()
```

<a id="sym-393573"></a>

## SNiagaraGraphNode::HandleNiagaraNodeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 45 · function

```
void SNiagaraGraphNode::HandleNiagaraNodeChanged(UNiagaraNode * InNode)
```

AST · строки 45–49

```
47 Вызывает check(InNode == NiagaraNode)
48 Вызывает UpdateGraphNode()
```

<a id="sym-393574"></a>

## SNiagaraGraphNode::RegisterNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 51 · function

```
void SNiagaraGraphNode::RegisterNiagaraGraphNode(UEdGraphNode * InNode)
```

AST · строки 51–55

```
53 Записывает в NiagaraNode значение Cast<UNiagaraNode>(InNode)
54 Вызывает NiagaraNode->OnVisualsChanged().AddSP(this, &SNiagaraGraphNode::HandleNiagaraNodeChanged)
```

<a id="sym-393575"></a>

## SNiagaraGraphNode::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 57 · function

```
void SNiagaraGraphNode::UpdateGraphNode()
```

AST · строки 57–69

```
59 Вызывает check(NiagaraNode.IsValid())
60 Если (ShouldDrawCompact())
62   Вызывает UpdateGraphNodeCompact()
64 Иначе
66   Вызывает SGraphNode::UpdateGraphNode()
68 Записывает в LastSyncedNodeChangeId значение NiagaraNode->GetChangeId()
```

<a id="sym-393576"></a>

## SNiagaraGraphNode::CreateInputSideAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 71 · function

```
void SNiagaraGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

Передаёт управление NiagaraNode->AddWidgetsToInputBox с аргументами InputBox. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает NiagaraNode->AddWidgetsToInputBox(InputBox)
```

<a id="sym-393577"></a>

## SNiagaraGraphNode::CreateOutputSideAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 76 · function

```
void SNiagaraGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

Передаёт управление NiagaraNode->AddWidgetsToOutputBox с аргументами OutputBox. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает NiagaraNode->AddWidgetsToOutputBox(OutputBox)
```

<a id="sym-393578"></a>

## SNiagaraGraphNode::UpdateErrorInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 81 · function

```
void SNiagaraGraphNode::UpdateErrorInfo()
```

AST · строки 81–99

```
83 Объявляет — const UNiagaraEditorSettings* NiagaraEditorSettings = GetDefault<UNiagaraEditorSettings>();
84 Вызывает ErrorMsg.Reset()
85 Если (NiagaraNode.IsValid())
87   Если (NiagaraEditorSettings->IsReferenceableClass(GraphNode->GetClass()) == false || (NiagaraNode->GetReferencedAsset() != nullptr && NiagaraEditorSettings->IsAllowedAssetObjectByClassUsage(*NiagaraNode->GetReferencedAsset()) == false))
90     Записывает в ErrorMsg значение FString(TEXT("UNSUPPORTED!"))
91     Записывает в ErrorColor значение FAppStyle::GetColor("ErrorReporting.BackgroundColor")
95 Если (ErrorMsg.IsEmpty())
97   Вызывает SGraphNode::UpdateErrorInfo()
```

<a id="sym-393579"></a>

## SNiagaraGraphNode::CreatePinWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 101 · function

```
void SNiagaraGraphNode::CreatePinWidgets()
```

AST · строки 101–137

```
104 Вызывает SGraphNode::CreatePinWidgets()
106 Объявляет — TSet<TSharedRef<SWidget>> AllPins;
107 Вызывает GetPins(AllPins)
109 Вызывает LoadCachedIcons()
112 Перебор — for(TSharedRef<SWidget>& Widget : AllPins)
114   Если (TSharedPtr<SGraphPin> Pin = StaticCastSharedRef<SGraphPin>(Widget))
116     Объявляет — UEdGraphPin* SourcePin = Pin->GetPinObj();
119     Если (!SourcePin || SourcePin->ParentPin)
121       Переходит к следующей итерации — continue;
124     Если (SourcePin->PinType == UEdGraphSchema_Niagara::TypeDefinitionToPinType(FNiagaraTypeDefinition::GetWildcardDef()) || SourcePin->PinType == UEdGraphSchema_Niagara::TypeDefinitionToPinType(FNiagaraTypeDefinition::GetGenericNumericDef()))
126       Если (TSharedPtr<SLayeredImage> PinImage = StaticCastSharedPtr<SLayeredImage>(Pin->GetPinImageWidget()))
129         Вызывает PinImage->SetLayerBrush(0, CachedOuterIcon)
132         Вызывает PinImage->AddLayer(CachedInnerIcon, GetDefault<UGraphEditorSettings>()->WildcardPinTypeColor)
```

<a id="sym-393580"></a>

## SNiagaraGraphNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 139 · function

```
TSharedRef<SWidget> SNiagaraGraphNode::CreateTitleRightWidget()
```

AST · строки 139–147

```
141 Если (NiagaraNode.IsValid())
143   Возвращает NiagaraNode->CreateTitleRightWidget()
146 Возвращает SGraphNode::CreateTitleRightWidget()
```

<a id="sym-393581"></a>

## SNiagaraGraphNode::UpdateGraphNodeCompact

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 149 · function

```
void SNiagaraGraphNode::UpdateGraphNodeCompact()
```

AST · строки 149–346

```
151 Вызывает InputPins.Empty()
152 Вызывает OutputPins.Empty()
155 Вызывает SetupErrorReporting()
158 Вызывает RightNodeBox.Reset()
159 Вызывает LeftNodeBox.Reset()
161 Объявляет — TSharedPtr<SToolTip> NodeToolTip = SNew( SToolTip );
162 Если (!SWidget::GetToolTip().IsValid())
164   Записывает в NodeToolTip значение IDocumentation::Get()->CreateToolTip( TAttribute< FText >( this, &SGraphNode::GetNodeTooltip ), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() )
165   Вызывает SetToolTip(NodeToolTip)
169 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
170 Вызывает PopulateMetaTag(&TagMeta)
172 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode) .Text(this, &SNiagaraGraphNode::GetNodeCompactTitle);
175 Объявляет — TSharedRef<SHorizontalBox> NodeContent = SNew(SHorizontalBox);
177 Объявляет — EVerticalAlignment PinVerticalAlignment = VAlign_Center;
181 Объявляет — bool bAnyInputExists = false;
182 Перебор — for(UEdGraphPin* Pin : GraphNode->GetAllPins())
184   Если (Pin->Direction == EGPD_Input && Pin->bHidden == false)
186     Записывает в bAnyInputExists значение true
187     Выходит из ближайшего цикла или switch — break;
191 Операция — NodeContent->AddSlot() .HAlign(HAlign_Left) .VAlign(PinVerticalAlignment) .AutoWidth() .Padding(/* left */ 0.f, 0.f, 5.f, /* bottom */ 0.f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ]
201 Операция — NodeContent->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(bAnyInputExists ? 5.f : 25.f, 0.f, 5.f, 0.f) [ // MIDDLE SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Graph.CompactNode.Title" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .WrapTextAt(128.0f) .Font(GetCompactNodeTitleFont()) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ]
227 Операция — NodeContent->AddSlot() .HAlign(HAlign_Right) .VAlign(PinVerticalAlignment) .AutoWidth() .Padding(5.f, 0.f, 0.f, 0.f) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ]
246 Объявляет — TSharedRef<SVerticalBox> InnerVerticalBox = SNew(SVerticalBox) +SVerticalBox::Slot() [ // NODE CONTENT AREA SNew( SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Body") ) ] + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Gloss") ) ] +SOverlay::Slot() .Padding( FMargin(0,3) ) [ NodeContent ] ];
269 Объявляет — TSharedPtr<SWidget> EnabledStateWidget = GetEnabledStateWidget();
270 Если (EnabledStateWidget.IsValid())
272   Операция — InnerVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(2, 0)) [ EnabledStateWidget.ToSharedRef() ]
282 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding( FMargin(5.0f, 1.0f) ) [ ErrorReporting->AsWidget() ]
289 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ InnerVerticalBox ]
296 Вызывает CreatePinWidgets()
299 Если (bShowPinNamesInCompactMode == false)
301   Перебор — for (auto InputPin: this->InputPins)
303     Если (InputPin->GetPinObj()->ParentPin == nullptr)
305       Вызывает InputPin->SetShowLabel(false)
312 Перебор — for (auto OutputPin : this->OutputPins)
314   Если (OutputPin->GetPinObj()->ParentPin == nullptr)
316     Вызывает OutputPin->SetShowLabel(false)
321 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
322 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
324 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
335 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
344 Вызывает CreateInputSideAddButton(LeftNodeBox)
345 Вызывает CreateOutputSideAddButton(RightNodeBox)
```

<a id="sym-393582"></a>

## SNiagaraGraphNode::GetCompactNodeTitleFont

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 348 · function

```
TAttribute<FSlateFontInfo> SNiagaraGraphNode::GetCompactNodeTitleFont()
```

AST · строки 348–360

```
350 Объявляет — const FTextBlockStyle& CompactStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("Graph.CompactNode.Title");
352 Если (CompactNodeTitleFontSizeOverride.IsSet())
354   Объявляет — FSlateFontInfo FontInfo = CompactStyle.Font;
355   Записывает в FontInfo.Size значение CompactNodeTitleFontSizeOverride.GetValue()
356   Возвращает FontInfo
359 Возвращает CompactStyle.Font
```

<a id="sym-393583"></a>

## SNiagaraGraphNode::LoadCachedIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.cpp, строка 362 · function

```
void SNiagaraGraphNode::LoadCachedIcons()
```

AST · строки 362–377

```
364 Объявляет — static const FName PromotableTypeOuterName("Kismet.VariableList.PromotableTypeOuterIcon");
365 Объявляет — static const FName PromotableTypeInnerName("Kismet.VariableList.PromotableTypeInnerIcon");
368 Если (!CachedOuterIcon)
370   Записывает в CachedOuterIcon значение FAppStyle::GetBrush(PromotableTypeOuterName)
373 Если (!CachedInnerIcon)
375   Записывает в CachedInnerIcon значение FAppStyle::GetBrush(PromotableTypeInnerName)
```

<a id="sym-393584"></a>

## SNiagaraGraphNode::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 12 · function

```
SNiagaraGraphNode::SLATE_BEGIN_ARGS(SNiagaraGraphNode)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-393585"></a>

## SNiagaraGraphNode::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 13 · prototype

```
SNiagaraGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393586"></a>

## SNiagaraGraphNode::SNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 15 · prototype

```
SNiagaraGraphNode::SNiagaraGraphNode()
```

[Разбор связанной реализации](symbols-0394.md#sym-393570)

<a id="sym-393587"></a>

## SNiagaraGraphNode::~SNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 16 · prototype

```
SNiagaraGraphNode::~SNiagaraGraphNode()
```

[Разбор связанной реализации](symbols-0394.md#sym-393571)

<a id="sym-393588"></a>

## SNiagaraGraphNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 18 · prototype

```
void SNiagaraGraphNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393572)

<a id="sym-393589"></a>

## SNiagaraGraphNode::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 21 · prototype

```
void SNiagaraGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0394.md#sym-393575)

Комментарий исходника

```
~ SGraphNode api
```

<a id="sym-393590"></a>

## SNiagaraGraphNode::CreateInputSideAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 22 · prototype

```
void SNiagaraGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0394.md#sym-393576)

<a id="sym-393591"></a>

## SNiagaraGraphNode::CreateOutputSideAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 23 · prototype

```
void SNiagaraGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0394.md#sym-393577)

<a id="sym-393592"></a>

## SNiagaraGraphNode::UpdateErrorInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 24 · prototype

```
void SNiagaraGraphNode::UpdateErrorInfo()
```

[Разбор связанной реализации](symbols-0394.md#sym-393578)

<a id="sym-393593"></a>

## SNiagaraGraphNode::CreatePinWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 25 · prototype

```
void SNiagaraGraphNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0394.md#sym-393579)

<a id="sym-393594"></a>

## SNiagaraGraphNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 26 · prototype

```
TSharedRef<SWidget> SNiagaraGraphNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0394.md#sym-393580)

<a id="sym-393595"></a>

## SNiagaraGraphNode::UpdateGraphNodeCompact

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 29 · prototype

```
void SNiagaraGraphNode::UpdateGraphNodeCompact()
```

[Разбор связанной реализации](symbols-0394.md#sym-393581)

<a id="sym-393596"></a>

## SNiagaraGraphNode::ShouldDrawCompact

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 30 · function

```
bool SNiagaraGraphNode::ShouldDrawCompact() const
```

AST · строки 30–30

```
30 Возвращает CompactTitle.IsEmpty() == false
```

<a id="sym-393597"></a>

## SNiagaraGraphNode::GetNodeCompactTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 32 · function

```
FText SNiagaraGraphNode::GetNodeCompactTitle() const
```

AST · строки 32–32

```
32 Возвращает CompactTitle
```

<a id="sym-393598"></a>

## SNiagaraGraphNode::GetCompactNodeTitleFont

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 34 · prototype

```
TAttribute<FSlateFontInfo> SNiagaraGraphNode::GetCompactNodeTitleFont()
```

[Разбор связанной реализации](symbols-0394.md#sym-393582)

Комментарий исходника

```
To allow customization of the node title font size
```

<a id="sym-393599"></a>

## SNiagaraGraphNode::LoadCachedIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 36 · prototype

```
void SNiagaraGraphNode::LoadCachedIcons()
```

[Разбор связанной реализации](symbols-0394.md#sym-393583)

<a id="sym-393600"></a>

## SNiagaraGraphNode::RegisterNiagaraGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 38 · prototype

```
void SNiagaraGraphNode::RegisterNiagaraGraphNode(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393574)

<a id="sym-393601"></a>

## SNiagaraGraphNode::HandleNiagaraNodeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNode.h, строка 39 · prototype

```
void SNiagaraGraphNode::HandleNiagaraNodeChanged(UNiagaraNode * InNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393573)

<a id="sym-393602"></a>

## SNiagaraGraphNodeConvert::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 17 · function

```
void SNiagaraGraphNodeConvert::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 17–23

```
19 Записывает в GraphNode значение InGraphNode
20 Вызывает RegisterNiagaraGraphNode(InGraphNode)
22 Вызывает UpdateGraphNode()
```

<a id="sym-393603"></a>

## SNiagaraGraphNodeConvert::SetDefaultTitleAreaWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 25 · function

```
void SNiagaraGraphNodeConvert::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 25–49

```
27 Операция — DefaultTitleAreaWidget->AddSlot() .Padding(5) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SNiagaraGraphNodeConvert::ToggleShowWiring) .IsChecked(this, &SNiagaraGraphNodeConvert::GetToggleButtonChecked) .Cursor(EMouseCursor::Default) .ToolTipText(LOCTEXT("ToggleConvertNode_Tooltip", "Toggle visibility of convert node wiring.")) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SNiagaraGraphNodeConvert::GetToggleButtonArrow) ] ] ]
```

<a id="sym-393604"></a>

## SNiagaraGraphNodeConvert::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 51 · function

```
FReply SNiagaraGraphNodeConvert::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 51–63

```
53 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
55   Если (UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode))
57     Вызывает ConvertNode->SetWiringShown(true)
59   Вызывает OnDoubleClick.ExecuteIfBound(GraphNode)
60   Возвращает FReply::Handled()
62 Возвращает FReply::Unhandled()
```

<a id="sym-393605"></a>

## SNiagaraGraphNodeConvert::ToggleShowWiring

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 65 · function

```
void SNiagaraGraphNodeConvert::ToggleShowWiring(const ECheckBoxState NewState)
```

AST · строки 65–71

```
67 Если (UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode))
69   Вызывает ConvertNode->SetWiringShown(NewState == ECheckBoxState::Unchecked ? false : true)
```

<a id="sym-393606"></a>

## SNiagaraGraphNodeConvert::GetToggleButtonChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 73 · function

```
ECheckBoxState SNiagaraGraphNodeConvert::GetToggleButtonChecked() const
```

AST · строки 73–80

```
75 Если (UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode))
77   Возвращает ConvertNode->IsWiringShown() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
79 Возвращает ECheckBoxState::Checked
```

<a id="sym-393607"></a>

## SNiagaraGraphNodeConvert::GetToggleButtonArrow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 82 · function

```
const FSlateBrush * SNiagaraGraphNodeConvert::GetToggleButtonArrow() const
```

AST · строки 82–89

```
84 Если (UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode))
86   Возвращает FAppStyle::GetBrush(ConvertNode->IsWiringShown() ? TEXT("Icons.ChevronUp") : TEXT("Icons.ChevronDown"))
88 Возвращает FAppStyle::GetBrush(TEXT("Icons.ChevronUp"))
```

<a id="sym-393608"></a>

## ConstructPinSocketsRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 91 · function

```
TSharedRef<SWidget> ConstructPinSocketsRecursive(const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & SocketViewModels)
```

AST · строки 91–118

```
93 Объявляет — TSharedRef<SVerticalBox> SocketBox = SNew(SVerticalBox);
94 Перебор — for (const TSharedRef<FNiagaraConvertPinSocketViewModel>& SocketViewModel : SocketViewModels)
96   Если (SocketViewModel->CanBeConnected())
98     Операция — SocketBox->AddSlot() .AutoHeight() .Padding(TAttribute<FMargin>(SocketViewModel, &FNiagaraConvertPinSocketViewModel::GetSlotMargin)) [ SNew(SNiagaraConvertPinSocket, SocketViewModel) .Visibility(SocketViewModel, &FNiagaraConvertPinSocketViewModel::GetSocketVisibility) ]
107   Если (SocketViewModel->GetChildSockets().Num() > 0)
109     Операция — SocketBox->AddSlot() .AutoHeight() .Padding(TAttribute<FMargin>(SocketViewModel, &FNiagaraConvertPinSocketViewModel::GetChildSlotMargin)) [ ConstructPinSocketsRecursive(SocketViewModel->GetChildSockets()) ]
117 Возвращает SocketBox
```

<a id="sym-393609"></a>

## ConstructPinSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 120 · function

```
TSharedRef<SWidget> ConstructPinSockets(TSharedRef<FNiagaraConvertPinViewModel> PinViewModel)
```

AST · строки 120–123

```
122 Возвращает ConstructPinSocketsRecursive(PinViewModel->GetSocketViewModels())
```

<a id="sym-393610"></a>

## SNiagaraGraphNodeConvert::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 125 · function

```
void SNiagaraGraphNodeConvert::UpdateGraphNode()
```

AST · строки 125–140

```
127 Объявляет — UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode);
128 Если (ConvertNode != nullptr)
130   Записывает в ConvertNodeViewModel значение MakeShareable(new FNiagaraConvertNodeViewModel(*ConvertNode))
132 Вызывает SNiagaraGraphNode::UpdateGraphNode()
135 Если (InputPins.Num() > 0 && OutputPins.Num() > 0 && ConvertNode)
137   Вызывает InputPins.Last()->SetVisibility(ConvertNode->IsWiringShown() ? EVisibility::Visible : EVisibility::Collapsed)
138   Вызывает OutputPins.Last()->SetVisibility(ConvertNode->IsWiringShown() ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-393611"></a>

## SNiagaraGraphNodeConvert::AddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 142 · function

```
void SNiagaraGraphNodeConvert::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 142–221

```
144 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> ConvertPinViewModel = GetViewModelForPinWidget(PinToAdd);
145 Если (ConvertPinViewModel.IsValid() == false)
147   Вызывает SGraphNode::AddPin(PinToAdd)
149 Иначе
151   Вызывает PinToAdd->SetOwner(SharedThis(this))
153   Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
154   Объявляет — const bool bAdvancedParameter = (PinObj != nullptr) && PinObj->bAdvancedView;
155   Если (bAdvancedParameter)
157     Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
160   Объявляет — float WirePadding = 20;
161   Объявляет — float SocketPinPadding = 30;
163   Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
165     Объявляет — FMargin InputPinPadding = Settings->GetInputPinPadding();
166     Записывает в InputPinPadding.Bottom значение 3
167     Обновляет InputPinPadding.Right операцией += с WirePadding
169     Объявляет — FMargin InputSocketPadding = InputPinPadding;
170     Записывает в InputSocketPadding.Top значение 0
171     Обновляет InputSocketPadding.Left операцией += с SocketPinPadding
173     Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(InputPinPadding) [ PinToAdd ]
181     Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(InputSocketPadding) [ ConstructPinSockets(ConvertPinViewModel.ToSharedRef()) ]
190     Вызывает InputPins.Add(PinToAdd)
192   Иначе
194     Объявляет — FMargin OutputPinPadding = Settings->GetOutputPinPadding();
195     Записывает в OutputPinPadding.Bottom значение 3
196     Обновляет OutputPinPadding.Left операцией += с WirePadding
198     Объявляет — FMargin OutputSocketPadding = OutputPinPadding;
199     Записывает в OutputSocketPadding.Top значение 0
200     Обновляет OutputSocketPadding.Right операцией += с SocketPinPadding
202     Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutputPinPadding) [ PinToAdd ]
210     Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(OutputSocketPadding) [ ConstructPinSockets(ConvertPinViewModel.ToSharedRef()) ]
218     Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-393612"></a>

## SNiagaraGraphNodeConvert::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 225 · function

```
int32 SNiagaraGraphNodeConvert::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 225–301

```
227 Объявляет — int32 NewLayerId = SGraphNode::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
229 Объявляет — UNiagaraNodeConvert* ConvertNode = Cast<UNiagaraNodeConvert>(GraphNode);
230 Если (ConvertNode != nullptr && ConvertNode->IsWiringShown() == false)
232   Возвращает NewLayerId
235 Операция — NewLayerId++
237 Перебор — for (const TSharedRef<FNiagaraConvertConnectionViewModel>& ConnectionViewModel : ConvertNodeViewModel->GetConnectionViewModels())
239   Объявляет — FVector2D AbsStart = ConnectionViewModel->SourceSocket->GetAbsoluteConnectionPosition();
240   Объявляет — FVector2D LocalStart = AllottedGeometry.AbsoluteToLocal(AbsStart) ;
241   Объявляет — FVector2D StartDirection = FVector2D(DirectionOffset, 0);
243   Объявляет — FVector2D AbsEnd = ConnectionViewModel->DestinationSocket->GetAbsoluteConnectionPosition();
244   Объявляет — FVector2D LocalEnd = AllottedGeometry.AbsoluteToLocal(AbsEnd);
245   Объявляет — FVector2D EndDirection = FVector2D(DirectionOffset, 0);
247   Объявляет — bool bAllValuesValid = (AbsStart.X != -FLT_MAX) && (AbsStart.Y != -FLT_MAX) && (AbsEnd.X != -FLT_MAX) && (AbsEnd.Y != -FLT_MAX);
249   Если (ConnectionViewModel->SourceSocket->GetSocketVisibility().IsVisible() && ConnectionViewModel->DestinationSocket->GetSocketVisibility().IsVisible() && bAllValuesValid)
253     Вызывает FSlateDrawElement::MakeSpline( OutDrawElements, NewLayerId, AllottedGeometry.ToPaintGeometry(), LocalStart, StartDirection, LocalEnd, EndDirection, 2)
266 Если (ConvertNodeViewModel->GetDraggedSocketViewModel().IsValid())
268   Объявляет — FVector2D AbsStart = ConvertNodeViewModel->GetDraggedSocketViewModel()->GetAbsoluteConnectionPosition();
269   Объявляет — FVector2D LocalStart = AllottedGeometry.AbsoluteToLocal(AbsStart);
270   Объявляет — FVector2D StartDirection = FVector2D(DirectionOffset, 0);
272   Объявляет — FVector2D AbsEnd = ConvertNodeViewModel->GetDraggedSocketViewModel()->GetAbsoluteDragPosition() + FVector2D(Inverse(Args.GetWindowToDesktopTransform()));
273   Объявляет — FVector2D LocalEnd = AllottedGeometry.AbsoluteToLocal(AbsEnd);
274   Объявляет — FVector2D EndDirection = FVector2D(DirectionOffset, 0);
277   Если (ConvertNodeViewModel->GetDraggedSocketViewModel()->GetDirection() == EGPD_Output)
279     Объявляет — FVector2D Temp = LocalEnd;
280     Записывает в LocalEnd значение LocalStart
281     Записывает в LocalStart значение Temp
284   Объявляет — bool bAllValuesValid = (AbsStart.X != -FLT_MAX) && (AbsStart.Y != -FLT_MAX) && (AbsEnd.X != -FLT_MAX) && (AbsEnd.Y != -FLT_MAX);
286   Если (bAllValuesValid)
288     Вызывает FSlateDrawElement::MakeSpline( OutDrawElements, NewLayerId, AllottedGeometry.ToPaintGeometry(), LocalStart, StartDirection, LocalEnd, EndDirection, 2)
300 Возвращает NewLayerId
```

<a id="sym-393613"></a>

## SNiagaraGraphNodeConvert::GetViewModelForPinWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 303 · function

```
TSharedPtr<FNiagaraConvertPinViewModel> SNiagaraGraphNodeConvert::GetViewModelForPinWidget(TSharedRef<SGraphPin> GraphPin)
```

AST · строки 303–315

```
305 Объявляет — const TArray<TSharedRef<FNiagaraConvertPinViewModel>>& ViewModels = GraphPin->GetDirection() == EGPD_Input ? ConvertNodeViewModel->GetInputPinViewModels() : ConvertNodeViewModel->GetOutputPinViewModels();
309 Объявляет — auto FindByPin = [GraphPin](const TSharedRef<FNiagaraConvertPinViewModel> PinViewModel) { return &PinViewModel->GetGraphPin() == GraphPin->GetPinObj(); };
310 Объявляет — const TSharedRef<FNiagaraConvertPinViewModel>* ViewModelPtr = ViewModels.FindByPredicate(FindByPin);
312 Возвращает ViewModelPtr != nullptr ? *ViewModelPtr : TSharedPtr<FNiagaraConvertPinViewModel>()
```

<a id="sym-393614"></a>

## SNiagaraGraphNodeConvert::GetViewModelForPinWidget::__anonbbe427ce0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.cpp, строка 309 · function

```
SNiagaraGraphNodeConvert::GetViewModelForPinWidget::__anonbbe427ce0102(const TSharedRef<FNiagaraConvertPinViewModel> PinViewModel)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [GraphPin]
309 Возвращает &PinViewModel->GetGraphPin() == GraphPin->GetPinObj()
```

<a id="sym-393615"></a>

## SNiagaraGraphNodeConvert::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 14 · function

```
SNiagaraGraphNodeConvert::SLATE_BEGIN_ARGS(SNiagaraGraphNodeConvert)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-393616"></a>

## SNiagaraGraphNodeConvert::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 15 · prototype

```
SNiagaraGraphNodeConvert::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393617"></a>

## SNiagaraGraphNodeConvert::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 17 · prototype

```
void SNiagaraGraphNodeConvert::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393602)

<a id="sym-393618"></a>

## SNiagaraGraphNodeConvert::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 20 · prototype

```
void SNiagaraGraphNodeConvert::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0394.md#sym-393610)

Комментарий исходника

```
~ SGraphNode api
```

<a id="sym-393619"></a>

## SNiagaraGraphNodeConvert::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 22 · prototype

```
int32 SNiagaraGraphNodeConvert::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393612)

<a id="sym-393620"></a>

## SNiagaraGraphNodeConvert::SetDefaultTitleAreaWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 24 · prototype

```
void SNiagaraGraphNodeConvert::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0394.md#sym-393603)

<a id="sym-393621"></a>

## SNiagaraGraphNodeConvert::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 25 · prototype

```
FReply SNiagaraGraphNodeConvert::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393604)

<a id="sym-393622"></a>

## SNiagaraGraphNodeConvert::AddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 28 · prototype

```
void SNiagaraGraphNodeConvert::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0394.md#sym-393611)

<a id="sym-393623"></a>

## SNiagaraGraphNodeConvert::ToggleShowWiring

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 30 · prototype

```
void SNiagaraGraphNodeConvert::ToggleShowWiring(const ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0394.md#sym-393605)

<a id="sym-393624"></a>

## SNiagaraGraphNodeConvert::GetToggleButtonChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 31 · prototype

```
ECheckBoxState SNiagaraGraphNodeConvert::GetToggleButtonChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393606)

<a id="sym-393625"></a>

## SNiagaraGraphNodeConvert::GetToggleButtonArrow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 32 · prototype

```
const FSlateBrush * SNiagaraGraphNodeConvert::GetToggleButtonArrow() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393607)

<a id="sym-393626"></a>

## SNiagaraGraphNodeConvert::GetViewModelForPinWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeConvert.h, строка 35 · prototype

```
TSharedPtr<FNiagaraConvertPinViewModel> SNiagaraGraphNodeConvert::GetViewModelForPinWidget(TSharedRef<SGraphPin> GraphPin)
```

[Разбор связанной реализации](symbols-0394.md#sym-393613)

<a id="sym-393627"></a>

## SNiagaraGraphNodeCustomHlsl::SNiagaraGraphNodeCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 14 · function

```
SNiagaraGraphNodeCustomHlsl::SNiagaraGraphNodeCustomHlsl()
```

AST · строки 14–17

```
14 Инициализирует — : SNiagaraGraphNode()
15 Пустое тело функции.
```

<a id="sym-393628"></a>

## SNiagaraGraphNodeCustomHlsl::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 19 · function

```
void SNiagaraGraphNodeCustomHlsl::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 19–25

```
21 Записывает в GraphNode значение InGraphNode
22 Записывает в SyntaxHighlighter значение FNiagaraHLSLSyntaxHighlighter::Create()
23 Вызывает RegisterNiagaraGraphNode(InGraphNode)
24 Вызывает UpdateGraphNode()
```

<a id="sym-393629"></a>

## SNiagaraGraphNodeCustomHlsl::IsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 27 · function

```
bool SNiagaraGraphNodeCustomHlsl::IsNameReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-393630"></a>

## SNiagaraGraphNodeCustomHlsl::RequestRenameOnSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 32 · function

```
void SNiagaraGraphNodeCustomHlsl::RequestRenameOnSpawn()
```

AST · строки 32–58

```
35 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
36 Объявляет — UNiagaraGraph* Graph = CastChecked<UNiagaraGraph>(CustomNode->GetGraph());
37 Объявляет — TArray<UNiagaraNodeCustomHlsl*> CustomNodes;
38 Вызывает Graph->GetNodesOfClass<UNiagaraNodeCustomHlsl>(CustomNodes)
40 Объявляет — int32 NumMatches = 0;
41 Перебор — for (UNiagaraNodeCustomHlsl* Node : CustomNodes)
43   Если (Node == CustomNode)
45     Переходит к следующей итерации — continue;
48   Объявляет — bool bNeedsSync = Node->Signature.Name == CustomNode->Signature.Name;
49   Если (bNeedsSync)
51     Операция — NumMatches++
54 Если (NumMatches == 0)
56   Вызывает RequestRename()
```

<a id="sym-393631"></a>

## SNiagaraGraphNodeCustomHlsl::SetDefaultTitleAreaWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 60 · function

```
void SNiagaraGraphNodeCustomHlsl::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 60–84

```
62 Операция — DefaultTitleAreaWidget->AddSlot() .Padding(5) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SNiagaraGraphNodeCustomHlsl::ToggleShowShaderCode) .IsChecked(this, &SNiagaraGraphNodeCustomHlsl::GetToggleButtonChecked) .Cursor(EMouseCursor::Default) .ToolTipText(LOCTEXT("ToggleShaderCode_Tooltip", "Toggle visibility of shader code.")) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SNiagaraGraphNodeCustomHlsl::GetToggleButtonArrow) ] ] ]
```

<a id="sym-393632"></a>

## SNiagaraGraphNodeCustomHlsl::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 86 · function

```
FReply SNiagaraGraphNodeCustomHlsl::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 86–96

```
88 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
90   Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
91   Вызывает CustomNode->SetShaderCodeShown(true)
92   Вызывает OnDoubleClick.ExecuteIfBound(CustomNode)
93   Возвращает FReply::Handled()
95 Возвращает FReply::Unhandled()
```

<a id="sym-393633"></a>

## SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 98 · function

```
void SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 98–164

```
100 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
102 Объявляет — TAttribute<FText> GetText;
103 Вызывает GetText.BindUObject(CustomNode, &UNiagaraNodeCustomHlsl::GetHlslText)
105 Объявляет — FOnTextCommitted TextCommit;
106 Вызывает TextCommit.BindUObject(CustomNode, &UNiagaraNodeCustomHlsl::OnCustomHlslTextCommitted)
108 Вызывает SAssignNew(ShaderTextBox, SMultiLineEditableTextBox) .AutoWrapText(false) .Margin(FMargin(5, 5, 5, 5)) .Text(GetText) .Marshaller(SyntaxHighlighter) .OnKeyDownHandler(this, &SNiagaraGraphNodeCustomHlsl::OnKeyDown) .OnKeyCharHandler(this, &SNiagaraGraphNodeCustomHlsl::OnShaderTextKeyChar) .OnTextCommitted(TextCommit) .Visibility(this, &SNiagaraGraphNodeCustomHlsl::GetShaderTextVisibility)
121 Вызывает SAssignNew(MenuAnchor, SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .Method(EPopupMethod::CreateNewWindow) .Visibility(EVisibility::HitTestInvisible) .OnGetMenuContent_Lambda([this]() { return SNew(STextBlock) .Margin(5) .Text_Lambda([this]() { TStringBuilder<256> Options; for (int i = 0; (i + AutoCompletePageIndex * 9) < FunctionPrototypes.Num() && i < 9; i++) { const FString& Prototype = FunctionPrototypes[i + AutoCompletePageIndex * 9].Get<0>(); Options.Appendf(TEXT("\n(%i) %s"), i + 1, *Prototype); } FText HiddenText = FText::GetEmpty(); if (FunctionPrototypes.Num() > (AutoCompletePageIndex + 1) * 9) { HiddenText = LOCTEXT("Autocomplete_HiddenFormat", "\n(0) more..."); } return FText::Format(LOCTEXT("Autocomplete_Format", "Select auto-complete option:{0}{1}"), FText::FromString(Options.ToString()), HiddenText); }); })
146 Операция — MainBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(10.f, 5.f, 10.f, 10.f)) [ ShaderTextBox.ToSharedRef() ] ]
158 Операция — MainBox->AddSlot() .MaxHeight(0) .AutoHeight() [ MenuAnchor.ToSharedRef() ]
```

<a id="sym-393634"></a>

## SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls::__anoncda69fdb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 126 · function

```
SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls::__anoncda69fdb0102()
```

Лямбда AST · строки 126–144

```
125 Захват лямбды — [this]
127 Возвращает SNew(STextBlock) .Margin(5) .Text_Lambda([this]() { TStringBuilder<256> Options; for (int i = 0; (i + AutoCompletePageIndex * 9) < FunctionPrototypes.Num() && i < 9; i++) { const FString& Prototype = FunctionPrototypes[i + AutoCompletePageIndex * 9].Get<0>(); Options.Appendf(TEXT("\n(%i) %s"), i + 1, *Prototype); } FText HiddenText = FText::GetEmpty(); if (FunctionPrototypes.Num() > (AutoCompletePageIndex + 1) * 9) { HiddenText = LOCTEXT("Autocomplete_HiddenFormat", "\n(0) more..."); } return FText::Format(LOCTEXT("Autocomplete_Format", "Select auto-complete option:{0}{1}"), FText::FromString(Options.ToString()), HiddenText); })
```

<a id="sym-393635"></a>

## SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls::__anoncda69fdb0102::__anoncda69fdb0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 130 · function

```
SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls::__anoncda69fdb0102::__anoncda69fdb0202()
```

Лямбда AST · строки 130–143

```
129 Захват лямбды — [this]
131 Объявляет — TStringBuilder<256> Options;
132 Цикл — for (int i = 0; (i + AutoCompletePageIndex * 9) < FunctionPrototypes.Num() && i < 9; i++)
134   Объявляет — const FString& Prototype = FunctionPrototypes[i + AutoCompletePageIndex * 9].Get<0>();
135   Вызывает Options.Appendf(TEXT("\n(%i) %s"), i + 1, *Prototype)
137 Объявляет — FText HiddenText = FText::GetEmpty();
138 Если (FunctionPrototypes.Num() > (AutoCompletePageIndex + 1) * 9)
140   Записывает в HiddenText значение LOCTEXT("Autocomplete_HiddenFormat", "\n(0) more...")
142 Возвращает FText::Format(LOCTEXT("Autocomplete_Format", "Select auto-complete option:{0}{1}"), FText::FromString(Options.ToString()), HiddenText)
```

<a id="sym-393636"></a>

## IsValidIdentifierChar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 166 · function

```
bool IsValidIdentifierChar(const TCHAR & Char)
```

AST · строки 166–172

```
168 Возвращает ((Char >= TCHAR('0') && Char <= TCHAR('9')) || (Char >= TCHAR('A') && Char <= TCHAR('Z')) || (Char >= TCHAR('a') && Char <= TCHAR('z')) || Char == TCHAR('_'))
```

<a id="sym-393637"></a>

## SNiagaraGraphNodeCustomHlsl::GetIdentifierUnderCursor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 174 · function

```
FString SNiagaraGraphNodeCustomHlsl::GetIdentifierUnderCursor() const
```

AST · строки 174–199

```
176 Объявляет — FString CurrentLine;
177 Вызывает ShaderTextBox->GetCurrentTextLine(CurrentLine)
178 Объявляет — FTextLocation CursorLocation = ShaderTextBox->GetCursorLocation();
179 Объявляет — int32 Offset = CursorLocation.GetOffset();
180 Объявляет — int32 StartIndex = Offset - 1;
181 Цикл с условием — while (StartIndex >= 0)
183   Если (IsValidIdentifierChar(CurrentLine[StartIndex]))
185     Операция — StartIndex--
187   Иначе
189     Выходит из ближайшего цикла или switch — break;
192 Операция — StartIndex++
194 Если (StartIndex >= 0 && Offset >= 0 && StartIndex < Offset)
196   Возвращает CurrentLine.Mid(StartIndex, Offset - StartIndex)
198 Возвращает FString()
```

<a id="sym-393638"></a>

## SNiagaraGraphNodeCustomHlsl::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 201 · function

```
FReply SNiagaraGraphNodeCustomHlsl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 201–252

```
203 Если (InKeyEvent.GetKey() == EKeys::Tab)
205   Объявляет — constexpr int TabToSpaceLen = 4;
207   Объявляет — const FTextLocation CursorLocation = ShaderTextBox->GetCursorLocation();
208   Если (InKeyEvent.IsShiftDown())
210     Объявляет — const FTextLocation NewCursorLocation(CursorLocation.GetLineIndex(), FMath::Max(AlignDown(CursorLocation.GetOffset() - 1, TabToSpaceLen), 0));
212     Объявляет — FString CurrentLine;
213     Вызывает ShaderTextBox->GetCurrentTextLine(CurrentLine)
215     Если (NewCursorLocation.GetOffset() != CursorLocation.GetOffset())
217       Объявляет — bool bTrimWhitespace = true;
218       Цикл — for (int32 i = 0; i < CursorLocation.GetOffset() && bTrimWhitespace; ++i)
220         Записывает в bTrimWhitespace значение FChar::IsWhitespace(CurrentLine[i])
223       Если (bTrimWhitespace)
225         Вызывает CurrentLine.RemoveAt(NewCursorLocation.GetOffset(), CursorLocation.GetOffset() - NewCursorLocation.GetOffset())
228         Объявляет — TArray<FString> AllLines;
229         Вызывает ShaderTextBox->GetText().ToString().ParseIntoArrayLines(AllLines, false)
230         Записывает в AllLines[CursorLocation.GetLineIndex()] значение CurrentLine
232         Объявляет — const FString NewText = FString::Join(AllLines, TEXT("\n"));
233         Вызывает ShaderTextBox->SetText(FText::FromString(NewText))
237     Вызывает ShaderTextBox->GoTo(NewCursorLocation)
239     Возвращает FReply::Handled()
241   Иначе
243     Объявляет — const FTextLocation NewCursorLocation(CursorLocation.GetLineIndex(), Align(CursorLocation.GetOffset() + 1, TabToSpaceLen));
244     Объявляет — const FString SpaceString = FString::ChrN(NewCursorLocation.GetOffset() - CursorLocation.GetOffset(), TEXT(' '));
245     Вызывает ShaderTextBox->InsertTextAtCursor(SpaceString)
246     Вызывает ShaderTextBox->GoTo(NewCursorLocation)
247     Возвращает FReply::Handled()
251 Возвращает FReply::Unhandled()
```

<a id="sym-393639"></a>

## SNiagaraGraphNodeCustomHlsl::OnShaderTextKeyChar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 254 · function

```
FReply SNiagaraGraphNodeCustomHlsl::OnShaderTextKeyChar(const FGeometry &,const FCharacterEvent & InCharacterEvent)
```

AST · строки 254–323

```
256 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
258 Если (bIsAutoCompleteActive)
260   Если (Character == TCHAR('0') && FunctionPrototypes.Num() > (AutoCompletePageIndex + 1) * 9)
262     Операция — AutoCompletePageIndex++
263     Возвращает FReply::Handled()
265   Если ((Character >= TCHAR('1') && Character <= TCHAR('9')))
267     Объявляет — int32 SelectedOption = (Character - TCHAR('1')) + AutoCompletePageIndex * 9;
268     Если (AutoCompleteOptions.IsValidIndex(SelectedOption))
270       Вызывает ShaderTextBox->InsertTextAtCursor(AutoCompleteOptions[SelectedOption])
271       Записывает в bIsAutoCompleteActive значение false
272       Вызывает MenuAnchor->SetIsOpen(false)
273       Возвращает FReply::Handled()
277 Вызывает MenuAnchor->SetIsOpen(false)
278 Записывает в bIsAutoCompleteActive значение false
280 Если (Character == TEXT('.'))
283   Объявляет — FString Identifier = GetIdentifierUnderCursor();
284   Если (Identifier.Len() > 0)
286     Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
287     Объявляет — FPinCollectorArray NodeInputPins;
288     Вызывает CustomNode->GetInputPins(NodeInputPins)
289     Перебор — for (UEdGraphPin* Pin : NodeInputPins)
291       Если (Pin->GetName().Equals(Identifier, ESearchCase::IgnoreCase))
293         Записывает в FunctionPrototypes значение UEdGraphSchema_Niagara::GetDataInterfaceFunctionPrototypes(Pin)
294         Если (FunctionPrototypes.Num() > 0)
296           Записывает в bIsAutoCompleteActive значение true
297           Записывает в AutoCompletePageIndex значение 0
298           Вызывает AutoCompleteOptions.Empty()
300           Цикл — for (int i = 0; i < FunctionPrototypes.Num(); i++)
302             Объявляет — FString Prototype = FunctionPrototypes[i].Get<1>();
303             Объявляет — int32 NameDot = 0;
304             Если (Prototype.FindChar('.', NameDot))
306               Вызывает Prototype.RightChopInline(NameDot + 1)
308             Вызывает Prototype.TrimStartAndEndInline()
309             Вызывает AutoCompleteOptions.Add(Prototype)
311           Вызывает MenuAnchor->SetIsOpen(true, false)
312           Выходит из ближайшего цикла или switch — break;
317   Вызывает ShaderTextBox->InsertTextAtCursor(TEXT("."))
318   Возвращает FReply::Handled()
322 Возвращает FReply::Unhandled()
```

<a id="sym-393640"></a>

## SNiagaraGraphNodeCustomHlsl::GetShaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 325 · function

```
EVisibility SNiagaraGraphNodeCustomHlsl::GetShaderTextVisibility() const
```

AST · строки 325–329

```
327 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
328 Возвращает CustomNode->IsShaderCodeShown() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393641"></a>

## SNiagaraGraphNodeCustomHlsl::ToggleShowShaderCode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 331 · function

```
void SNiagaraGraphNodeCustomHlsl::ToggleShowShaderCode(const ECheckBoxState NewCheckedState)
```

AST · строки 331–335

```
333 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
334 Вызывает CustomNode->SetShaderCodeShown(NewCheckedState == ECheckBoxState::Unchecked ? false : true)
```

<a id="sym-393642"></a>

## SNiagaraGraphNodeCustomHlsl::GetToggleButtonChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 337 · function

```
ECheckBoxState SNiagaraGraphNodeCustomHlsl::GetToggleButtonChecked() const
```

AST · строки 337–341

```
339 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
340 Возвращает CustomNode->IsShaderCodeShown() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393643"></a>

## SNiagaraGraphNodeCustomHlsl::GetToggleButtonArrow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.cpp, строка 343 · function

```
const FSlateBrush * SNiagaraGraphNodeCustomHlsl::GetToggleButtonArrow() const
```

AST · строки 343–347

```
345 Объявляет — UNiagaraNodeCustomHlsl* CustomNode = CastChecked<UNiagaraNodeCustomHlsl>(GraphNode);
346 Возвращает FAppStyle::GetBrush(CustomNode->IsShaderCodeShown() ? TEXT("Icons.ChevronUp") : TEXT("Icons.ChevronDown"))
```

<a id="sym-393644"></a>

## SNiagaraGraphNodeCustomHlsl::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 15 · function

```
SNiagaraGraphNodeCustomHlsl::SLATE_BEGIN_ARGS(SNiagaraGraphNodeCustomHlsl)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-393645"></a>

## SNiagaraGraphNodeCustomHlsl::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 16 · prototype

```
SNiagaraGraphNodeCustomHlsl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393646"></a>

## SNiagaraGraphNodeCustomHlsl::SNiagaraGraphNodeCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 18 · prototype

```
SNiagaraGraphNodeCustomHlsl::SNiagaraGraphNodeCustomHlsl()
```

[Разбор связанной реализации](symbols-0394.md#sym-393627)

<a id="sym-393647"></a>

## SNiagaraGraphNodeCustomHlsl::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 20 · prototype

```
void SNiagaraGraphNodeCustomHlsl::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393628)

<a id="sym-393648"></a>

## SNiagaraGraphNodeCustomHlsl::SetDefaultTitleAreaWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 23 · prototype

```
void SNiagaraGraphNodeCustomHlsl::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0394.md#sym-393631)

Комментарий исходника

```
~ SGraphNode api
```

<a id="sym-393649"></a>

## SNiagaraGraphNodeCustomHlsl::IsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 24 · prototype

```
bool SNiagaraGraphNodeCustomHlsl::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393629)

<a id="sym-393650"></a>

## SNiagaraGraphNodeCustomHlsl::RequestRenameOnSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 25 · prototype

```
void SNiagaraGraphNodeCustomHlsl::RequestRenameOnSpawn()
```

[Разбор связанной реализации](symbols-0394.md#sym-393630)

<a id="sym-393651"></a>

## SNiagaraGraphNodeCustomHlsl::ShouldAllowCulling

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 26 · function

```
bool SNiagaraGraphNodeCustomHlsl::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-393652"></a>

## SNiagaraGraphNodeCustomHlsl::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 27 · prototype

```
FReply SNiagaraGraphNodeCustomHlsl::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393632)

<a id="sym-393653"></a>

## SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 28 · prototype

```
void SNiagaraGraphNodeCustomHlsl::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0394.md#sym-393633)

<a id="sym-393654"></a>

## SNiagaraGraphNodeCustomHlsl::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 36 · prototype

```
FReply SNiagaraGraphNodeCustomHlsl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393638)

<a id="sym-393655"></a>

## SNiagaraGraphNodeCustomHlsl::OnShaderTextKeyChar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 37 · prototype

```
FReply SNiagaraGraphNodeCustomHlsl::OnShaderTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393639)

<a id="sym-393656"></a>

## SNiagaraGraphNodeCustomHlsl::GetIdentifierUnderCursor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 38 · prototype

```
FString SNiagaraGraphNodeCustomHlsl::GetIdentifierUnderCursor() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393637)

<a id="sym-393657"></a>

## SNiagaraGraphNodeCustomHlsl::GetShaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 40 · prototype

```
EVisibility SNiagaraGraphNodeCustomHlsl::GetShaderTextVisibility() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393640)

<a id="sym-393658"></a>

## SNiagaraGraphNodeCustomHlsl::ToggleShowShaderCode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 41 · prototype

```
void SNiagaraGraphNodeCustomHlsl::ToggleShowShaderCode(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0394.md#sym-393641)

<a id="sym-393659"></a>

## SNiagaraGraphNodeCustomHlsl::GetToggleButtonChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 42 · prototype

```
ECheckBoxState SNiagaraGraphNodeCustomHlsl::GetToggleButtonChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393642)

<a id="sym-393660"></a>

## SNiagaraGraphNodeCustomHlsl::GetToggleButtonArrow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeCustomHlsl.h, строка 43 · prototype

```
const FSlateBrush * SNiagaraGraphNodeCustomHlsl::GetToggleButtonArrow() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393643)

<a id="sym-393661"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 13 · function

```
void SNiagaraGraphNodeFunctionCallWithSpecifiers::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 13–19

```
15 Записывает в GraphNode значение InGraphNode
16 Записывает в this->FunctionSpecifiers значение &(dynamic_cast<UNiagaraNodeFunctionCall*>(GraphNode)->FunctionSpecifiers)
17 Вызывает RegisterNiagaraGraphNode(InGraphNode)
18 Вызывает this->UpdateGraphNode()
```

<a id="sym-393662"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 21 · function

```
TSharedRef<SWidget> SNiagaraGraphNodeFunctionCallWithSpecifiers::CreateNodeContentArea()
```

AST · строки 21–63

```
23 Объявляет — TSharedPtr<SWidget> FunctionSpecifierWidget = nullptr;
25 Объявляет — UNiagaraNodeFunctionCall* FuncNode = CastChecked<UNiagaraNodeFunctionCall>(GraphNode);
26 Если (FuncNode)
28   Записывает в FunctionSpecifierWidget значение INiagaraDataInterfaceNodeActionProvider::GetCustomFunctionSpecifierWidget(FuncNode->GetDIClass(), FuncNode)
32 Если (FunctionSpecifierWidget == nullptr)
34   Объявляет — TSharedPtr<SVerticalBox> DefaultFunctionSpecifierWidget = SNew(SVerticalBox);
35   Перебор — for (TTuple<FName, FName>& Entry : *FunctionSpecifiers)
37     Операция — DefaultFunctionSpecifierWidget->AddSlot() .VAlign(VAlign_Center) [ SNew(SNiagaraFunctionSpecifier, Entry.Key, Entry.Value, *FunctionSpecifiers) .OnValueNameChanged(this, &SNiagaraGraphNodeFunctionCallWithSpecifiers::OnValueNameChanged) ]
44   Записывает в FunctionSpecifierWidget значение DefaultFunctionSpecifierWidget
47 Объявляет — TSharedRef<SWidget> ContentAreaWidget = SGraphNode::CreateNodeContentArea();
48 Объявляет — TSharedPtr<SVerticalBox> VertContainer = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ FunctionSpecifierWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ ContentAreaWidget ];
61 Объявляет — TSharedRef<SWidget> RetWidget = VertContainer.ToSharedRef();
62 Возвращает RetWidget
```

<a id="sym-393663"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::OnValueNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 65 · function

```
void SNiagaraGraphNodeFunctionCallWithSpecifiers::OnValueNameChanged()
```

AST · строки 65–68

```
67 Вызывает Cast<UNiagaraNodeFunctionCall>(GraphNode)->MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-393664"></a>

## SNiagaraFunctionSpecifier::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 70 · function

```
void SNiagaraFunctionSpecifier::Construct(const FArguments & InArgs,FName InAttributeName,FName InValueName,TMap<FName,FName> & InSpecifiers)
```

AST · строки 70–102

```
72 Записывает в OnValueNameChanged значение InArgs._OnValueNameChanged
74 Записывает в AttributeName значение InAttributeName
75 Записывает в ValueName значение InValueName
76 Записывает в Specifiers значение &InSpecifiers
78 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(5) [ SNew(STextBlock) .Text(FText::FromName(AttributeName)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(5) [ SNew(SEditableTextBox) .Text(FText::FromName(ValueName)) .OnVerifyTextChanged(this, &SNiagaraFunctionSpecifier::VerifyNameTextChanged) .OnTextCommitted(this, &SNiagaraFunctionSpecifier::OnValueNameCommitted) ] ]
```

<a id="sym-393665"></a>

## SNiagaraFunctionSpecifier::VerifyNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 104 · function

```
bool SNiagaraFunctionSpecifier::VerifyNameTextChanged(const FText & NewText,FText & OutErrorMessage) const
```

AST · строки 104–112

```
106 Если (NewText.ToString().Len() >= FNiagaraConstants::MaxParameterLength)
108   Записывает в OutErrorMessage значение FText::FormatOrdered(LOCTEXT("NameToLongError", "Name cannot exceed {0} characters."), FNiagaraConstants::MaxParameterLength)
109   Возвращает false
111 Возвращает true
```

<a id="sym-393666"></a>

## SNiagaraFunctionSpecifier::OnValueNameCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.cpp, строка 114 · function

```
void SNiagaraFunctionSpecifier::OnValueNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 114–122

```
116 Записывает в ValueName значение FName(*InText.ToString())
117 Если (Specifiers)
119   Вызывает Specifiers->Add(AttributeName, ValueName)
120   Вызывает OnValueNameChanged.ExecuteIfBound()
```

<a id="sym-393667"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 11 · function

```
SNiagaraGraphNodeFunctionCallWithSpecifiers::SLATE_BEGIN_ARGS(SNiagaraGraphNodeFunctionCallWithSpecifiers)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-393668"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 12 · prototype

```
SNiagaraGraphNodeFunctionCallWithSpecifiers::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393669"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 14 · prototype

```
void SNiagaraGraphNodeFunctionCallWithSpecifiers::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393661)

<a id="sym-393670"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 15 · prototype

```
TSharedRef<SWidget> SNiagaraGraphNodeFunctionCallWithSpecifiers::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0394.md#sym-393662)

<a id="sym-393671"></a>

## SNiagaraGraphNodeFunctionCallWithSpecifiers::OnValueNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 17 · prototype

```
void SNiagaraGraphNodeFunctionCallWithSpecifiers::OnValueNameChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393663)

<a id="sym-393672"></a>

## SNiagaraFunctionSpecifier::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 25 · function

```
SNiagaraFunctionSpecifier::SLATE_BEGIN_ARGS(SNiagaraFunctionSpecifier)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-393673"></a>

## SNiagaraFunctionSpecifier::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 26 · prototype

```
SNiagaraFunctionSpecifier::SLATE_EVENT(FSimpleDelegate,OnValueNameChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-393674"></a>

## SNiagaraFunctionSpecifier::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 30 · prototype

```
void SNiagaraFunctionSpecifier::Construct(const FArguments & InArgs,FName InAttributeName,FName InValueName,TMap<FName,FName> & InSpecifiers)
```

[Разбор связанной реализации](symbols-0394.md#sym-393664)

<a id="sym-393675"></a>

## SNiagaraFunctionSpecifier::VerifyNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 32 · prototype

```
bool SNiagaraFunctionSpecifier::VerifyNameTextChanged(const FText & NewText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393665)

<a id="sym-393676"></a>

## SNiagaraFunctionSpecifier::OnValueNameCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeFunctionCallWithSpecifiers.h, строка 33 · prototype

```
void SNiagaraFunctionSpecifier::OnValueNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0394.md#sym-393666)

<a id="sym-393677"></a>

## FNiagaraGraphNodeInputCommands::FNiagaraGraphNodeInputCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 23 · function

```
FNiagaraGraphNodeInputCommands::FNiagaraGraphNodeInputCommands()
```

AST · строки 23–25

```
24 Инициализирует — : TCommands<FNiagaraGraphNodeInputCommands>("NiagaraInputNodeEditor", NSLOCTEXT("Contexts", "NiagaraInputNodeEditor", "Niagara Input Node Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-393678"></a>

## FNiagaraGraphNodeInputCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 31 · function

```
void FNiagaraGraphNodeInputCommands::RegisterCommands()
```

AST · строки 31–37

```
33 Вызывает UI_COMMAND(ToggleExposed, "Expose Input", "If true then this is exposed as an input to it's caller - turning this off makes sense when the input is defined in a function script and should not be visible to the caller.", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(ToggleRequired, "Suppress Default Value", "If true then this input is required to be set by the caller. For optional values (e.g. values behind an edit condition) this can be set to false, so the translator uses the default value instead.", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(ToggleCanAutoBind, "CanAutoBind", "Toggles whether or not this parameter can auto-bind to system parameters and emitter attributes. Will never auto bind to custom parameters.", EUserInterfaceActionType::ToggleButton, FInputChord())
36 Вызывает UI_COMMAND(ToggleHidden, "Advanced Display", "If this input should be hidden in the advanced pin section of it's caller.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-393679"></a>

## SNiagaraGraphNodeInput::SNiagaraGraphNodeInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 47 · function

```
SNiagaraGraphNodeInput::SNiagaraGraphNodeInput()
```

AST · строки 47–52

```
47 Инициализирует — : SNiagaraGraphNode(), ToolkitCommands(new FUICommandList()), bRequestedSyncExposureOptions(false)
50 Пустое тело функции.
```

<a id="sym-393680"></a>

## SNiagaraGraphNodeInput::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 54 · function

```
void SNiagaraGraphNodeInput::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 54–62

```
56 Записывает в GraphNode значение InGraphNode
57 Вызывает RegisterNiagaraGraphNode(InGraphNode)
59 Вызывает FNiagaraGraphNodeInputCommands::Register()
60 Вызывает BindCommands()
61 Вызывает UpdateGraphNode()
```

<a id="sym-393681"></a>

## SNiagaraGraphNodeInput::IsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 64 · function

```
bool SNiagaraGraphNodeInput::IsNameReadOnly() const
```

AST · строки 64–73

```
66 Объявляет — const UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
67 Если (InputNode->Usage == ENiagaraInputNodeUsage::Parameter || InputNode->Usage == ENiagaraInputNodeUsage::RapidIterationParameter)
70   Возвращает false
72 Возвращает true
```

<a id="sym-393682"></a>

## SNiagaraGraphNodeInput::RequestRenameOnSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 75 · function

```
void SNiagaraGraphNodeInput::RequestRenameOnSpawn()
```

AST · строки 75–101

```
78 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
79 Объявляет — UNiagaraGraph* Graph = CastChecked<UNiagaraGraph>(InputNode->GetGraph());
80 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
81 Вызывает Graph->GetNodesOfClass<UNiagaraNodeInput>(InputNodes)
83 Объявляет — int32 NumMatches = 0;
84 Перебор — for (UNiagaraNodeInput* Node : InputNodes)
86   Если (Node == InputNode)
88     Переходит к следующей итерации — continue;
91   Объявляет — bool bNeedsSync = Node->ReferencesSameInput(InputNode);
92   Если (bNeedsSync)
94     Операция — NumMatches++
97 Если (NumMatches == 0)
99   Вызывает RequestRename()
```

<a id="sym-393683"></a>

## SNiagaraGraphNodeInput::CreateTitleWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 103 · function

```
TSharedRef<SWidget> SNiagaraGraphNodeInput::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 103–143

```
105 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SGraphNode::CreateTitleWidget(NodeTitle) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(ExposureOptionsMenuAnchor, SMenuAnchor) .OnGetMenuContent(this, &SNiagaraGraphNodeInput::GenerateExposureOptionsMenu) .OnMenuOpenChanged(this, &SNiagaraGraphNodeInput::ExposureOptionsMenuOpenChanged) .Placement(MenuPlacement_ComboBox) [ SNew(SButton) .ClickMethod(EButtonClickMethod::MouseDown) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText(LOCTEXT("ShowExposureOptions_Tooltip", "Set the Exposure Options for this Input node.")) .OnClicked(this, &SNiagaraGraphNodeInput::HandleExposureOptionsMenuButtonClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("ComboButton.Arrow")) .Visibility(this, &SNiagaraGraphNodeInput::GetExposureOptionsVisibility) ] ] ] ]
```

<a id="sym-393684"></a>

## SNiagaraGraphNodeInput::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 145 · function

```
void SNiagaraGraphNodeInput::BindCommands()
```

AST · строки 145–172

```
147 Объявляет — const FNiagaraGraphNodeInputCommands& Commands = FNiagaraGraphNodeInputCommands::Get();
149 Вызывает ToolkitCommands->MapAction( Commands.ToggleExposed, FExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleExposedActionExecute), FCanExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleExposedActionCanExecute), FIsActionChecked::CreateRaw(this, &SNiagaraGraphNodeInput::HandleExposedActionIsChecked))
155 Вызывает ToolkitCommands->MapAction( Commands.ToggleRequired, FExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleRequiredActionExecute), FCanExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleRequiredActionCanExecute), FIsActionChecked::CreateRaw(this, &SNiagaraGraphNodeInput::HandleRequiredActionIsChecked))
161 Вызывает ToolkitCommands->MapAction( Commands.ToggleCanAutoBind, FExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleAutoBindActionExecute), FCanExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleAutoBindActionCanExecute), FIsActionChecked::CreateRaw(this, &SNiagaraGraphNodeInput::HandleAutoBindActionIsChecked))
167 Вызывает ToolkitCommands->MapAction( Commands.ToggleHidden, FExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleHiddenActionExecute), FCanExecuteAction::CreateRaw(this, &SNiagaraGraphNodeInput::HandleHiddenActionCanExecute), FIsActionChecked::CreateRaw(this, &SNiagaraGraphNodeInput::HandleHiddenActionIsChecked))
```

<a id="sym-393685"></a>

## SNiagaraGraphNodeInput::HandleExposedActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 174 · function

```
void SNiagaraGraphNodeInput::HandleExposedActionExecute()
```

AST · строки 174–181

```
176 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
177 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ExposedChanged", "Toggle Input Node Exposure."));
178 Вызывает InputNode->Modify()
179 Записывает в InputNode->ExposureOptions.bExposed значение !InputNode->ExposureOptions.bExposed
180 Вызывает SynchronizeGraphNodes()
```

<a id="sym-393686"></a>

## SNiagaraGraphNodeInput::HandleExposedActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 183 · function

```
bool SNiagaraGraphNodeInput::HandleExposedActionCanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–186

```
185 Возвращает true
```

<a id="sym-393687"></a>

## SNiagaraGraphNodeInput::HandleExposedActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 188 · function

```
bool SNiagaraGraphNodeInput::HandleExposedActionIsChecked() const
```

AST · строки 188–192

```
190 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
191 Возвращает InputNode->ExposureOptions.bExposed
```

<a id="sym-393688"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 194 · function

```
void SNiagaraGraphNodeInput::HandleRequiredActionExecute()
```

AST · строки 194–201

```
196 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
197 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RequiredChanged", "Toggle Input Node Required."));
198 Вызывает InputNode->Modify()
199 Записывает в InputNode->ExposureOptions.bRequired значение !InputNode->ExposureOptions.bRequired
200 Записывает в bRequestedSyncExposureOptions значение true
```

<a id="sym-393689"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 203 · function

```
bool SNiagaraGraphNodeInput::HandleRequiredActionCanExecute() const
```

AST · строки 203–207

```
205 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
206 Возвращает InputNode->ExposureOptions.bExposed
```

<a id="sym-393690"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 209 · function

```
bool SNiagaraGraphNodeInput::HandleRequiredActionIsChecked() const
```

AST · строки 209–213

```
211 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
212 Возвращает InputNode->ExposureOptions.bRequired
```

<a id="sym-393691"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 215 · function

```
void SNiagaraGraphNodeInput::HandleAutoBindActionExecute()
```

AST · строки 215–222

```
217 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
218 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AutoBindChanged", "Toggle Input Node Auto Bind."));
219 Вызывает InputNode->Modify()
220 Записывает в InputNode->ExposureOptions.bCanAutoBind значение !InputNode->ExposureOptions.bCanAutoBind
221 Записывает в bRequestedSyncExposureOptions значение true
```

<a id="sym-393692"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 223 · function

```
bool SNiagaraGraphNodeInput::HandleAutoBindActionCanExecute() const
```

AST · строки 223–227

```
225 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
226 Возвращает InputNode->ExposureOptions.bExposed
```

<a id="sym-393693"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 228 · function

```
bool SNiagaraGraphNodeInput::HandleAutoBindActionIsChecked() const
```

AST · строки 228–232

```
230 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
231 Возвращает InputNode->ExposureOptions.bCanAutoBind
```

<a id="sym-393694"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 234 · function

```
void SNiagaraGraphNodeInput::HandleHiddenActionExecute()
```

AST · строки 234–241

```
236 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
237 Объявляет — const FScopedTransaction Transaction(LOCTEXT("HiddenChanged", "Toggle Input Node Hidden."));
238 Вызывает InputNode->Modify()
239 Записывает в InputNode->ExposureOptions.bHidden значение !InputNode->ExposureOptions.bHidden
240 Записывает в bRequestedSyncExposureOptions значение true
```

<a id="sym-393695"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 242 · function

```
bool SNiagaraGraphNodeInput::HandleHiddenActionCanExecute() const
```

AST · строки 242–246

```
244 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
245 Возвращает InputNode->ExposureOptions.bExposed
```

<a id="sym-393696"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 247 · function

```
bool SNiagaraGraphNodeInput::HandleHiddenActionIsChecked() const
```

AST · строки 247–251

```
249 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
250 Возвращает InputNode->ExposureOptions.bHidden
```

<a id="sym-393697"></a>

## SNiagaraGraphNodeInput::SynchronizeGraphNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 253 · function

```
void SNiagaraGraphNodeInput::SynchronizeGraphNodes()
```

AST · строки 253–276

```
255 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
256 Объявляет — UNiagaraGraph* Graph = CastChecked<UNiagaraGraph>(InputNode->GetGraph());
257 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
258 Вызывает Graph->GetNodesOfClass<UNiagaraNodeInput>(InputNodes)
260 Перебор — for (UNiagaraNodeInput* Node : InputNodes)
262   Если (Node == InputNode)
264     Вызывает Node->NotifyExposureOptionsChanged()
265     Переходит к следующей итерации — continue;
268   Объявляет — bool bNeedsSync = Node->ReferencesSameInput(InputNode);
269   Если (bNeedsSync)
271     Вызывает Node->Modify()
272     Записывает в Node->ExposureOptions значение InputNode->ExposureOptions
273     Вызывает Node->NotifyExposureOptionsChanged()
```

<a id="sym-393698"></a>

## SNiagaraGraphNodeInput::GenerateExposureOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 279 · function

```
TSharedRef<SWidget> SNiagaraGraphNodeInput::GenerateExposureOptionsMenu() const
```

AST · строки 279–293

```
281 Объявляет — FMenuBuilder OptionsMenuBuilder(true, ToolkitCommands);
283 Вызывает OptionsMenuBuilder.BeginSection("InputNodeExposureOptions", LOCTEXT("OptionsMenuHeader", "Exposure Options"))
285 Вызывает OptionsMenuBuilder.AddMenuEntry(FNiagaraGraphNodeInputCommands::Get().ToggleExposed)
286 Вызывает OptionsMenuBuilder.AddMenuEntry(FNiagaraGraphNodeInputCommands::Get().ToggleRequired)
287 Вызывает OptionsMenuBuilder.AddMenuEntry(FNiagaraGraphNodeInputCommands::Get().ToggleHidden)
290 Вызывает OptionsMenuBuilder.EndSection()
292 Возвращает OptionsMenuBuilder.MakeWidget()
```

<a id="sym-393699"></a>

## SNiagaraGraphNodeInput::ExposureOptionsMenuOpenChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 295 · function

```
void SNiagaraGraphNodeInput::ExposureOptionsMenuOpenChanged(bool bOpened)
```

AST · строки 295–303

```
298 Если (bRequestedSyncExposureOptions && !bOpened)
300   Вызывает SynchronizeGraphNodes()
301   Записывает в bRequestedSyncExposureOptions значение false
```

<a id="sym-393700"></a>

## SNiagaraGraphNodeInput::GetExposureOptionsVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 305 · function

```
EVisibility SNiagaraGraphNodeInput::GetExposureOptionsVisibility() const
```

AST · строки 305–309

```
307 Объявляет — UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(GraphNode);
308 Возвращает InputNode->Usage == ENiagaraInputNodeUsage::Parameter ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393701"></a>

## SNiagaraGraphNodeInput::HandleExposureOptionsMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.cpp, строка 311 · function

```
FReply SNiagaraGraphNodeInput::HandleExposureOptionsMenuButtonClicked()
```

AST · строки 311–323

```
313 Если (ExposureOptionsMenuAnchor->ShouldOpenDueToClick())
315   Вызывает ExposureOptionsMenuAnchor->SetIsOpen(true)
317 Иначе
319   Вызывает ExposureOptionsMenuAnchor->SetIsOpen(false)
322 Возвращает FReply::Handled()
```

<a id="sym-393702"></a>

## SNiagaraGraphNodeInput::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 13 · function

```
SNiagaraGraphNodeInput::SLATE_BEGIN_ARGS(SNiagaraGraphNodeInput)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-393703"></a>

## SNiagaraGraphNodeInput::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 14 · prototype

```
SNiagaraGraphNodeInput::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393704"></a>

## SNiagaraGraphNodeInput::SNiagaraGraphNodeInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 16 · prototype

```
SNiagaraGraphNodeInput::SNiagaraGraphNodeInput()
```

[Разбор связанной реализации](symbols-0394.md#sym-393679)

<a id="sym-393705"></a>

## SNiagaraGraphNodeInput::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 18 · prototype

```
void SNiagaraGraphNodeInput::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393680)

<a id="sym-393706"></a>

## SNiagaraGraphNodeInput::CreateTitleWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 21 · prototype

```
TSharedRef<SWidget> SNiagaraGraphNodeInput::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0394.md#sym-393683)

Комментарий исходника

```
~ SGraphNode api
```

<a id="sym-393707"></a>

## SNiagaraGraphNodeInput::IsNameReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 22 · prototype

```
bool SNiagaraGraphNodeInput::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393681)

<a id="sym-393708"></a>

## SNiagaraGraphNodeInput::RequestRenameOnSpawn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 23 · prototype

```
void SNiagaraGraphNodeInput::RequestRenameOnSpawn()
```

[Разбор связанной реализации](symbols-0394.md#sym-393682)

<a id="sym-393709"></a>

## SNiagaraGraphNodeInput::GenerateExposureOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 30 · prototype

```
TSharedRef<SWidget> SNiagaraGraphNodeInput::GenerateExposureOptionsMenu() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393698)

Комментарий исходника

```
Generates the Exposure options menu widget.
```

<a id="sym-393710"></a>

## SNiagaraGraphNodeInput::ExposureOptionsMenuOpenChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 32 · prototype

```
void SNiagaraGraphNodeInput::ExposureOptionsMenuOpenChanged(bool bOpened)
```

[Разбор связанной реализации](symbols-0394.md#sym-393699)

<a id="sym-393711"></a>

## SNiagaraGraphNodeInput::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 34 · prototype

```
void SNiagaraGraphNodeInput::BindCommands()
```

[Разбор связанной реализации](symbols-0394.md#sym-393684)

<a id="sym-393712"></a>

## SNiagaraGraphNodeInput::HandleExposedActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 36 · prototype

```
void SNiagaraGraphNodeInput::HandleExposedActionExecute()
```

[Разбор связанной реализации](symbols-0394.md#sym-393685)

<a id="sym-393713"></a>

## SNiagaraGraphNodeInput::HandleExposedActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 37 · prototype

```
bool SNiagaraGraphNodeInput::HandleExposedActionCanExecute() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393686)

<a id="sym-393714"></a>

## SNiagaraGraphNodeInput::HandleExposedActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 38 · prototype

```
bool SNiagaraGraphNodeInput::HandleExposedActionIsChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393687)

<a id="sym-393715"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 40 · prototype

```
void SNiagaraGraphNodeInput::HandleRequiredActionExecute()
```

[Разбор связанной реализации](symbols-0394.md#sym-393688)

<a id="sym-393716"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 41 · prototype

```
bool SNiagaraGraphNodeInput::HandleRequiredActionCanExecute() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393689)

<a id="sym-393717"></a>

## SNiagaraGraphNodeInput::HandleRequiredActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 42 · prototype

```
bool SNiagaraGraphNodeInput::HandleRequiredActionIsChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393690)

<a id="sym-393718"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 44 · prototype

```
void SNiagaraGraphNodeInput::HandleAutoBindActionExecute()
```

[Разбор связанной реализации](symbols-0394.md#sym-393691)

<a id="sym-393719"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 45 · prototype

```
bool SNiagaraGraphNodeInput::HandleAutoBindActionCanExecute() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393692)

<a id="sym-393720"></a>

## SNiagaraGraphNodeInput::HandleAutoBindActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 46 · prototype

```
bool SNiagaraGraphNodeInput::HandleAutoBindActionIsChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393693)

<a id="sym-393721"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 48 · prototype

```
void SNiagaraGraphNodeInput::HandleHiddenActionExecute()
```

[Разбор связанной реализации](symbols-0394.md#sym-393694)

<a id="sym-393722"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionCanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 49 · prototype

```
bool SNiagaraGraphNodeInput::HandleHiddenActionCanExecute() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393695)

<a id="sym-393723"></a>

## SNiagaraGraphNodeInput::HandleHiddenActionIsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 50 · prototype

```
bool SNiagaraGraphNodeInput::HandleHiddenActionIsChecked() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393696)

<a id="sym-393724"></a>

## SNiagaraGraphNodeInput::GetExposureOptionsVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 52 · prototype

```
EVisibility SNiagaraGraphNodeInput::GetExposureOptionsVisibility() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393700)

<a id="sym-393725"></a>

## SNiagaraGraphNodeInput::SynchronizeGraphNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 54 · prototype

```
void SNiagaraGraphNodeInput::SynchronizeGraphNodes()
```

[Разбор связанной реализации](symbols-0394.md#sym-393697)

<a id="sym-393726"></a>

## SNiagaraGraphNodeInput::HandleExposureOptionsMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeInput.h, строка 58 · prototype

```
FReply SNiagaraGraphNodeInput::HandleExposureOptionsMenuButtonClicked()
```

[Разбор связанной реализации](symbols-0394.md#sym-393701)

Комментарий исходника

```
Callback for clicking the Exposure Options menu button.
```

<a id="sym-393727"></a>

## SNiagaraGraphNodeWriteDataSet::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.cpp, строка 18 · function

```
void SNiagaraGraphNodeWriteDataSet::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 18–24

```
20 Записывает в GraphNode значение InGraphNode
21 Вызывает RegisterNiagaraGraphNode(InGraphNode)
23 Вызывает this->UpdateGraphNode()
```

<a id="sym-393728"></a>

## SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.cpp, строка 26 · function

```
TSharedRef<SWidget> SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea()
```

AST · строки 26–72

```
28 Объявляет — TSharedRef<SWidget> ContentAreaWidget = SGraphNode::CreateNodeContentArea();
29 Объявляет — TSharedPtr<SVerticalBox> VertContainer = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() .Padding(Settings->GetInputPinPadding()) [ SNew(STextBlock) .Text(LOCTEXT("EventName","Event Name")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SNew(SEditableTextBox) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { if (UNiagaraNodeWriteDataSet* WriteDataSetNode = Cast<UNiagaraNodeWriteDataSet>(GraphNode)) { WriteDataSetNode->EventName = FName(*NewText.ToString()); } }) .Text_Lambda([this]() { if (UNiagaraNodeWriteDataSet* WriteDataSetNode = Cast<UNiagaraNodeWriteDataSet>(GraphNode)) { return FText::FromName(WriteDataSetNode->EventName); } return FText(); }) ] ] + SVerticalBox::Slot() .AutoHeight() [ ContentAreaWidget ];
70 Объявляет — TSharedRef<SWidget> RetWidget = VertContainer.ToSharedRef();
71 Возвращает RetWidget
```

<a id="sym-393729"></a>

## SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea::__anonaf7790be0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.cpp, строка 49 · function

```
SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea::__anonaf7790be0102(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 49–54

```
48 Захват лямбды — [this]
50 Если (UNiagaraNodeWriteDataSet* WriteDataSetNode = Cast<UNiagaraNodeWriteDataSet>(GraphNode))
52   Записывает в WriteDataSetNode->EventName значение FName(*NewText.ToString())
```

<a id="sym-393730"></a>

## SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea::__anonaf7790be0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.cpp, строка 56 · function

```
SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea::__anonaf7790be0202()
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — [this]
57 Если (UNiagaraNodeWriteDataSet* WriteDataSetNode = Cast<UNiagaraNodeWriteDataSet>(GraphNode))
59   Возвращает FText::FromName(WriteDataSetNode->EventName)
61 Возвращает FText()
```

<a id="sym-393731"></a>

## SNiagaraGraphNodeWriteDataSet::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.h, строка 13 · function

```
SNiagaraGraphNodeWriteDataSet::SLATE_BEGIN_ARGS(SNiagaraGraphNodeWriteDataSet)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-393732"></a>

## SNiagaraGraphNodeWriteDataSet::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.h, строка 14 · prototype

```
SNiagaraGraphNodeWriteDataSet::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393733"></a>

## SNiagaraGraphNodeWriteDataSet::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.h, строка 16 · prototype

```
void SNiagaraGraphNodeWriteDataSet::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393727)

<a id="sym-393734"></a>

## SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphNodeWriteDataSet.h, строка 17 · prototype

```
TSharedRef<SWidget> SNiagaraGraphNodeWriteDataSet::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0394.md#sym-393728)

<a id="sym-393735"></a>

## SNiagaraGraphParameterMapGetNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 19 · function

```
void SNiagaraGraphParameterMapGetNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 19–28

```
21 Записывает в BackgroundBrush значение FAppStyle::GetBrush("Graph.Pin.Background")
22 Записывает в BackgroundHoveredBrush значение FAppStyle::GetBrush("PlainBorder")
24 Записывает в GraphNode значение InGraphNode
25 Вызывает RegisterNiagaraGraphNode(InGraphNode)
27 Вызывает UpdateGraphNode()
```

<a id="sym-393736"></a>

## SNiagaraGraphParameterMapGetNode::AddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 30 · function

```
void SNiagaraGraphParameterMapGetNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 30–56

```
32 Вызывает PinToAdd->SetOwner(SharedThis(this))
34 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
35 Объявляет — const bool bAdvancedParameter = (PinObj != nullptr) && PinObj->bAdvancedView;
36 Объявляет — const bool bInvisiblePin = (PinObj != nullptr) && PinObj->bDefaultValueIsReadOnly;
37 Если (bAdvancedParameter)
39   Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
43 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
45   Если (bInvisiblePin)
48     Вызывает PinToAdd->SetPinColorModifier(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
50   Вызывает InputPins.Add(PinToAdd)
52 Иначе
54   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-393737"></a>

## SNiagaraGraphParameterMapGetNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 58 · function

```
TSharedRef<SWidget> SNiagaraGraphParameterMapGetNode::CreateNodeContentArea()
```

AST · строки 58–75

```
61 Возвращает SNew(SDropTarget) .OnDropped(this, &SNiagaraGraphParameterMapGetNode::OnDroppedOnTarget) .OnAllowDrop(this, &SNiagaraGraphParameterMapGetNode::OnAllowDrop) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ SAssignNew(PinContainerRoot, SVerticalBox) ] ]
```

<a id="sym-393738"></a>

## SNiagaraGraphParameterMapGetNode::CreatePinWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 77 · function

```
void SNiagaraGraphParameterMapGetNode::CreatePinWidgets()
```

AST · строки 77–219

```
79 Вызывает SGraphNode::CreatePinWidgets()
81 Объявляет — UNiagaraNodeParameterMapGet* GetNode = Cast<UNiagaraNodeParameterMapGet>(GraphNode);
83 Объявляет — TSet<TSharedRef<SGraphPin>> AddedPins;
85 Объявляет — auto AddRowWidgetToNode = [this](TSharedPtr<SWidget> RowWidget) { TSharedRef<SBorder> Border = SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) //.OnMouseButtonDown(this, &SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown, i) [ RowWidget.ToSharedRef() ]; Border->SetBorderImage(TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateRaw(this, &SNiagaraGraphParameterMapGetNode::GetBackgroundBrush, RowWidget))); PinContainerRoot->AddSlot() .AutoHeight() [ Border ]; };
106 Объявляет — TSharedPtr<SGraphPin> SourcePin = nullptr;
107 Если (InputPins.Num() > 0)
109   Записывает в SourcePin значение InputPins[0]
112 Объявляет — TSharedPtr<SWidget> SourceRowWidget = SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(Settings->GetInputPinPadding()) [ (SourcePin.IsValid() ? SourcePin.ToSharedRef() : SNullWidget::NullWidget) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(Settings->GetOutputPinPadding()) [ SNullWidget::NullWidget ];
129 Если (SourcePin.IsValid())
131   Вызывает AddedPins.Add(InputPins[0])
134 Вызывает AddRowWidgetToNode(SourceRowWidget)
137 Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
139   Объявляет — TSharedRef<SGraphPin> OutputPin = OutputPins[i];
140   Объявляет — UEdGraphPin* SrcOutputPin = OutputPin->GetPinObj();
142   Объявляет — UEdGraphPin* MatchingInputPin = GetNode->GetDefaultPin(SrcOutputPin);
144   Объявляет — TSharedPtr<SGraphPin> InputPin = nullptr;
145   Перебор — for (TSharedRef<SGraphPin> Pin : InputPins)
147     Объявляет — UEdGraphPin* SrcInputPin = Pin->GetPinObj();
148     Если (SrcInputPin == MatchingInputPin)
150       Записывает в InputPin значение Pin
151       Вызывает Pin->SetShowLabel(false)
155   Объявляет — TSharedPtr<SWidget> ParameterRow = SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(Settings->GetInputPinPadding()) [ (InputPin.IsValid() ? InputPin.ToSharedRef() : SNullWidget::NullWidget) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(Settings->GetOutputPinPadding()) [ OutputPin ];
172   Если (InputPin.IsValid())
174     Вызывает AddedPins.Add(InputPin.ToSharedRef())
176   Вызывает AddedPins.Add(OutputPin)
178   Вызывает AddRowWidgetToNode(ParameterRow)
182 Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
184   Если (!AddedPins.Contains(InputPins[i]))
186     Объявляет — TSharedRef<SGraphPin> UnaddedInputPin = InputPins[i];
188     Объявляет — TSharedRef<SGraphPin>* SomeUnaddedOutputPin = OutputPins.FindByPredicate([&](TSharedRef<SGraphPin> Pin) { return !AddedPins.Contains(Pin); });
193     Объявляет — TSharedPtr<SWidget> LeftoverPinContainer = SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(Settings->GetInputPinPadding()) [ UnaddedInputPin ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(Settings->GetOutputPinPadding()) [ (SomeUnaddedOutputPin != nullptr ? (*SomeUnaddedOutputPin) : SNullWidget::NullWidget) ];
210     Вызывает AddedPins.Add(UnaddedInputPin)
211     Если (SomeUnaddedOutputPin != nullptr)
213       Вызывает AddedPins.Add(*SomeUnaddedOutputPin)
216     Вызывает AddRowWidgetToNode(LeftoverPinContainer)
```

<a id="sym-393739"></a>

## SNiagaraGraphParameterMapGetNode::CreatePinWidgets::__anonc4556e6c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 86 · function

```
SNiagaraGraphParameterMapGetNode::CreatePinWidgets::__anonc4556e6c0102(TSharedPtr<SWidget> RowWidget)
```

Лямбда AST · строки 86–103

```
85 Захват лямбды — [this]
87 Объявляет — TSharedRef<SBorder> Border = SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) //.OnMouseButtonDown(this, &SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown, i) [ RowWidget.ToSharedRef() ];
96 Вызывает Border->SetBorderImage(TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateRaw(this, &SNiagaraGraphParameterMapGetNode::GetBackgroundBrush, RowWidget)))
98 Операция — PinContainerRoot->AddSlot() .AutoHeight() [ Border ]
```

<a id="sym-393740"></a>

## SNiagaraGraphParameterMapGetNode::CreatePinWidgets::__anonc4556e6c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 189 · function

```
SNiagaraGraphParameterMapGetNode::CreatePinWidgets::__anonc4556e6c0202(TSharedRef<SGraphPin> Pin)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [&]
190 Возвращает !AddedPins.Contains(Pin)
```

<a id="sym-393741"></a>

## SNiagaraGraphParameterMapGetNode::GetBackgroundBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 222 · function

```
const FSlateBrush * SNiagaraGraphParameterMapGetNode::GetBackgroundBrush(TSharedPtr<SWidget> Border) const
```

AST · строки 222–225

```
224 Возвращает Border->IsHovered() ? BackgroundHoveredBrush : BackgroundBrush
```

<a id="sym-393742"></a>

## SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 228 · function

```
FReply SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 InWhichPin)
```

AST · строки 228–253

```
230 Если (InWhichPin >= 0 && InWhichPin < OutputPins.Num() + 1)
232   Объявляет — UNiagaraNodeParameterMapGet* GetNode = Cast<UNiagaraNodeParameterMapGet>(GraphNode);
233   Если (GetNode)
235     Объявляет — UNiagaraGraph* Graph = GetNode->GetNiagaraGraph();
236     Если (Graph && InWhichPin > 0)
238       Объявляет — const UEdGraphSchema_Niagara* Schema = Graph->GetNiagaraSchema();
239       Если (Schema)
241         Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(OutputPins[InWhichPin-1]->GetPinObj());
242         Объявляет — TObjectPtr<UNiagaraScriptVariable>* PinAssociatedScriptVariable = Graph->GetAllMetaData().Find(Var);
243         Если (PinAssociatedScriptVariable != nullptr)
245           Вызывает Graph->OnSubObjectSelectionChanged().Broadcast(*PinAssociatedScriptVariable)
252 Возвращает FReply::Unhandled()
```

<a id="sym-393743"></a>

## SNiagaraGraphParameterMapGetNode::OnDroppedOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 255 · function

```
FReply SNiagaraGraphParameterMapGetNode::OnDroppedOnTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 255–267

```
257 Объявляет — TSharedPtr<FDragDropOperation> DragDropOperation = InDragDropEvent.GetOperation();
258 Если (DragDropOperation)
260   Объявляет — UNiagaraNodeParameterMapBase* MapNode = Cast<UNiagaraNodeParameterMapBase>(GraphNode);
261   Если (MapNode != nullptr && MapNode->HandleDropOperation(DragDropOperation))
263     Возвращает FReply::Handled()
266 Возвращает FReply::Unhandled()
```

<a id="sym-393744"></a>

## SNiagaraGraphParameterMapGetNode::OnAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.cpp, строка 269 · function

```
bool SNiagaraGraphParameterMapGetNode::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 269–273

```
271 Объявляет — UNiagaraNodeParameterMapBase* MapNode = Cast<UNiagaraNodeParameterMapBase>(GraphNode);
272 Возвращает MapNode != nullptr && MapNode->CanHandleDropOperation(DragDropOperation)
```

<a id="sym-393745"></a>

## SNiagaraGraphParameterMapGetNode::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 9 · function

```
SNiagaraGraphParameterMapGetNode::SLATE_BEGIN_ARGS(SNiagaraGraphParameterMapGetNode)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-393746"></a>

## SNiagaraGraphParameterMapGetNode::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 10 · prototype

```
SNiagaraGraphParameterMapGetNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393747"></a>

## SNiagaraGraphParameterMapGetNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 12 · prototype

```
void SNiagaraGraphParameterMapGetNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393735)

<a id="sym-393748"></a>

## SNiagaraGraphParameterMapGetNode::AddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 14 · prototype

```
void SNiagaraGraphParameterMapGetNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0394.md#sym-393736)

<a id="sym-393749"></a>

## SNiagaraGraphParameterMapGetNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 15 · prototype

```
TSharedRef<SWidget> SNiagaraGraphParameterMapGetNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0394.md#sym-393737)

<a id="sym-393750"></a>

## SNiagaraGraphParameterMapGetNode::CreatePinWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 16 · prototype

```
void SNiagaraGraphParameterMapGetNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0394.md#sym-393738)

<a id="sym-393751"></a>

## SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 19 · prototype

```
FReply SNiagaraGraphParameterMapGetNode::OnBorderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 InWhichPin)
```

[Разбор связанной реализации](symbols-0394.md#sym-393742)

<a id="sym-393752"></a>

## SNiagaraGraphParameterMapGetNode::GetBackgroundBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 20 · prototype

```
const FSlateBrush * SNiagaraGraphParameterMapGetNode::GetBackgroundBrush(TSharedPtr<SWidget> Border) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393741)

<a id="sym-393753"></a>

## SNiagaraGraphParameterMapGetNode::OnDroppedOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 21 · prototype

```
FReply SNiagaraGraphParameterMapGetNode::OnDroppedOnTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393743)

<a id="sym-393754"></a>

## SNiagaraGraphParameterMapGetNode::OnAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapGetNode.h, строка 22 · prototype

```
bool SNiagaraGraphParameterMapGetNode::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0394.md#sym-393744)

<a id="sym-393755"></a>

## SNiagaraGraphParameterMapSetNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.cpp, строка 14 · function

```
void SNiagaraGraphParameterMapSetNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 14–21

```
17 Записывает в GraphNode значение InGraphNode
18 Вызывает RegisterNiagaraGraphNode(InGraphNode)
20 Вызывает UpdateGraphNode()
```

<a id="sym-393756"></a>

## SNiagaraGraphParameterMapSetNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.cpp, строка 23 · function

```
TSharedRef<SWidget> SNiagaraGraphParameterMapSetNode::CreateNodeContentArea()
```

AST · строки 23–41

```
25 Объявляет — TSharedRef<SWidget> ExistingContent = SNiagaraGraphNode::CreateNodeContentArea();
27 Возвращает SNew(SDropTarget) .OnDropped(this, &SNiagaraGraphParameterMapSetNode::OnDroppedOnTarget) .OnAllowDrop(this, &SNiagaraGraphParameterMapSetNode::OnAllowDrop) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ ExistingContent ] ]
```

<a id="sym-393757"></a>

## SNiagaraGraphParameterMapSetNode::OnDroppedOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.cpp, строка 43 · function

```
FReply SNiagaraGraphParameterMapSetNode::OnDroppedOnTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 43–55

```
45 Объявляет — TSharedPtr<FDragDropOperation> DragDropOperation = InDragDropEvent.GetOperation();
46 Если (DragDropOperation)
48   Объявляет — UNiagaraNodeParameterMapBase* MapNode = Cast<UNiagaraNodeParameterMapBase>(GraphNode);
49   Если (MapNode != nullptr && MapNode->HandleDropOperation(DragDropOperation))
51     Возвращает FReply::Handled()
54 Возвращает FReply::Unhandled()
```

<a id="sym-393758"></a>

## SNiagaraGraphParameterMapSetNode::OnAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.cpp, строка 57 · function

```
bool SNiagaraGraphParameterMapSetNode::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 57–61

```
59 Объявляет — UNiagaraNodeParameterMapBase* MapNode = Cast<UNiagaraNodeParameterMapBase>(GraphNode);
60 Возвращает MapNode != nullptr && MapNode->CanHandleDropOperation(DragDropOperation)
```

<a id="sym-393759"></a>

## SNiagaraGraphParameterMapSetNode::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 9 · function

```
SNiagaraGraphParameterMapSetNode::SLATE_BEGIN_ARGS(SNiagaraGraphParameterMapSetNode)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-393760"></a>

## SNiagaraGraphParameterMapSetNode::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 10 · prototype

```
SNiagaraGraphParameterMapSetNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393761"></a>

## SNiagaraGraphParameterMapSetNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 12 · prototype

```
void SNiagaraGraphParameterMapSetNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0394.md#sym-393755)

<a id="sym-393762"></a>

## SNiagaraGraphParameterMapSetNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 13 · prototype

```
TSharedRef<SWidget> SNiagaraGraphParameterMapSetNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0394.md#sym-393756)

<a id="sym-393763"></a>

## SNiagaraGraphParameterMapSetNode::OnDroppedOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 16 · prototype

```
FReply SNiagaraGraphParameterMapSetNode::OnDroppedOnTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393757)

<a id="sym-393764"></a>

## SNiagaraGraphParameterMapSetNode::OnAllowDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphParameterMapSetNode.h, строка 17 · prototype

```
bool SNiagaraGraphParameterMapSetNode::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0394.md#sym-393758)

<a id="sym-393765"></a>

## SNiagaraGraphPinAdd::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.cpp, строка 28 · function

```
void SNiagaraGraphPinAdd::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 28–51

```
30 Вызывает SetShowLabel(false)
31 Записывает в OwningNode значение Cast<UNiagaraNodeWithDynamicPins>(InGraphPinObj->GetOwningNode())
32 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
33 Объявляет — TSharedPtr<SHorizontalBox> PinBox = GetFullPinHorizontalRowWidget().Pin();
34 Если (PinBox.IsValid())
36   Если (InGraphPinObj->Direction == EGPD_Input)
38     Операция — PinBox->AddSlot() [ ConstructAddButton() ]
43   Иначе
45     Операция — PinBox->InsertSlot(0) [ ConstructAddButton() ]
```

<a id="sym-393766"></a>

## SNiagaraGraphPinAdd::ConstructAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.cpp, строка 53 · function

```
TSharedRef<SWidget> SNiagaraGraphPinAdd::ConstructAddButton()
```

AST · строки 53–72

```
55 Записывает в AddButton значение SNew(SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraGraphPinAdd::OnGetAddButtonMenuContent) .ContentPadding(FMargin(2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("AddPinButtonToolTip", "Connect this pin to add a new typed pin, or choose from the drop-down.")) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Plus")) ]
71 Возвращает AddButton.ToSharedRef()
```

<a id="sym-393767"></a>

## SNiagaraGraphPinAdd::OnGetAddButtonMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.cpp, строка 74 · function

```
TSharedRef<SWidget> SNiagaraGraphPinAdd::OnGetAddButtonMenuContent()
```

AST · строки 74–155

```
76 Если (OwningNode == nullptr)
78   Возвращает SNullWidget::NullWidget
81 Объявляет — UEdGraphPin* AddPin = GetPinObj();
82 Объявляет — const UEdGraphPin* ConstAddPin = AddPin;
84 Если (OwningNode->IsA<UNiagaraNodeParameterMapBase>())
87   Объявляет — UNiagaraGraph* OwningNodeGraph = CastChecked<UNiagaraGraph>(OwningNode->GetOuter());
88   Объявляет — TArray<UNiagaraGraph*> InGraphs = { OwningNodeGraph };
90   Объявляет — UNiagaraScriptSource* OwningScriptSource = CastChecked<UNiagaraScriptSource>(OwningNodeGraph->GetOuter());
91   Объявляет — UNiagaraScript* OwningScript = CastChecked<UNiagaraScript>(OwningScriptSource->GetOuter());
93   Объявляет — TArray<TSharedPtr<FNiagaraScriptViewModel>> ExistingViewModels;
94   Вызывает TNiagaraViewModelManager<UNiagaraScript, FNiagaraScriptViewModel>::GetAllViewModelsForObject(OwningScript, ExistingViewModels)
95   Если (ExistingViewModels.Num() != 1)
97     Вызывает ensureMsgf(false, TEXT("Missing or duplicate script view models detected.  Can not create SNiagaraGraphPinAdd button menu content."))
98     Возвращает SNullWidget::NullWidget
101   Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModel = ExistingViewModels[0];
102   Объявляет — const bool bSkipSubscribedLibraries = false;
105   Объявляет — TArray<UEdGraphPin*> Pins;
106   Если (OwningNode->GetPinDirectionForNewParameters() == EEdGraphPinDirection::EGPD_Input)
108     Вызывает OwningNode->GetInputPins(Pins)
110   Иначе
112     Вызывает OwningNode->GetOutputPins(Pins)
115   Объявляет — TSet<FName> AdditionalCulledParameterNames;
116   Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
117   Перебор — for (UEdGraphPin* Pin : Pins)
119     Если (OwningNode->IsAddPin(Pin) == false && Schema->PinToTypeDefinition(Pin) != FNiagaraTypeDefinition::GetParameterMapDef())
121       Вызывает AdditionalCulledParameterNames.Add(Pin->GetFName())
126   Объявляет — TSharedRef<SNiagaraAddParameterFromPanelMenu> MenuWidget = SNew(SNiagaraAddParameterFromPanelMenu) .Graphs(InGraphs) .AvailableParameterDefinitions(ScriptViewModel->GetAvailableParameterDefinitions(bSkipSubscribedLibraries)) .SubscribedParameterDefinitions(ScriptViewModel->GetSubscribedParameterDefinitions()) .OnNewParameterRequested_UObject(OwningNode, &UNiagaraNodeWithDynamicPins::AddParameter, ConstAddPin->Direction) .OnSpecificParameterRequested_UObject(OwningNode, &UNiagaraNodeWithDynamicPins::AddExistingParameter, ConstAddPin) .OnAddScriptVar_UObject(OwningNode, &UNiagaraNodeWithDynamicPins::AddParameter, ConstAddPin->Direction) .OnAddParameterDefinitions(ScriptViewModel.ToSharedRef(), &FNiagaraScriptViewModel::SubscribeToParameterDefinitions) .OnAllowMakeType_UObject(OwningNode, &UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin) .AllowCreatingNew(true) .ShowNamespaceCategory(false) .ShowGraphParameters(true) .AutoExpandMenu(false) .IsParameterRead(AddPin->Direction == EEdGraphPinDirection::EGPD_Input ? false : true) .ForceCollectEngineNamespaceParameterActions(true) .AdditionalCulledParameterNames(AdditionalCulledParameterNames);
143   Вызывает AddButton->SetMenuContentWidgetToFocus(MenuWidget->GetSearchBox())
144   Возвращает MenuWidget
146 Иначе
148   Объявляет — TSharedRef<SNiagaraAddParameterFromPinMenu> MenuWidget = SNew(SNiagaraAddParameterFromPinMenu) .NiagaraNode(OwningNode) .AddPin(AddPin);
152   Вызывает AddButton->SetMenuContentWidgetToFocus(MenuWidget->GetSearchBox())
153   Возвращает MenuWidget
```

<a id="sym-393768"></a>

## SNiagaraGraphPinAdd::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 14 · function

```
SNiagaraGraphPinAdd::SLATE_BEGIN_ARGS(SNiagaraGraphPinAdd)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-393769"></a>

## SNiagaraGraphPinAdd::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 15 · prototype

```
SNiagaraGraphPinAdd::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393770"></a>

## SNiagaraGraphPinAdd::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 17 · prototype

```
void SNiagaraGraphPinAdd::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0394.md#sym-393765)

<a id="sym-393771"></a>

## SNiagaraGraphPinAdd::GetOwningNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 20 · function

```
UNiagaraNodeWithDynamicPins * SNiagaraGraphPinAdd::GetOwningNode()
```

AST · строки 20–20

```
20 Возвращает OwningNode
```

<a id="sym-393772"></a>

## SNiagaraGraphPinAdd::ConstructAddButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 23 · prototype

```
TSharedRef<SWidget> SNiagaraGraphPinAdd::ConstructAddButton()
```

[Разбор связанной реализации](symbols-0394.md#sym-393766)

<a id="sym-393773"></a>

## SNiagaraGraphPinAdd::OnGetAddButtonMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraGraphPinAdd.h, строка 25 · prototype

```
TSharedRef<SWidget> SNiagaraGraphPinAdd::OnGetAddButtonMenuContent()
```

[Разбор связанной реализации](symbols-0394.md#sym-393767)

<a id="sym-393774"></a>

## SNiagaraHierarchyAssignment::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyAssignment.cpp, строка 11 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNiagaraHierarchyAssignment::Construct(const FArguments & InArgs,UNiagaraNodeAssignment & InAssignmentNode)
```

AST · строки 11–47

```
13 Если (InAssignmentNode.GetAssignmentTargets().Num() > 0)
15   Объявляет — TSharedRef<SHorizontalBox> DisplayWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Set:")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ FNiagaraParameterUtilities::GetParameterWidget(InAssignmentNode.GetAssignmentTargets()[0], false, false) ];
30   Если (InAssignmentNode.GetAssignmentTargets().Num() > 1)
32     Операция — DisplayWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FormatOrdered(FText::FromString("(+{0})"), InAssignmentNode.GetAssignmentTargets().Num() - 1)) .ColorAndOpacity(FSlateColor::UseForeground()) ]
42   Операция — ChildSlot [ DisplayWidget ]
```

<a id="sym-393775"></a>

## SNiagaraHierarchyAssignment::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyAssignment.h, строка 15 · function

```
SNiagaraHierarchyAssignment::SLATE_BEGIN_ARGS(SNiagaraHierarchyAssignment)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-393776"></a>

## SNiagaraHierarchyAssignment::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyAssignment.h, строка 19 · prototype

```
SNiagaraHierarchyAssignment::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393777"></a>

## SNiagaraHierarchyModuleInput::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyModuleInput.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNiagaraHierarchyModuleInput::Construct(const FArguments & InArgs,TSharedRef<FNiagaraModuleInputViewModel> InputViewModel)
```

AST · строки 13–34

```
15 Записывает в InputViewModelWeakPtr значение InputViewModel
16 Объявляет — FNiagaraParameterUtilities::FNiagaraParameterWidgetOptions Options;
17 Записывает в Options.bShowVisibilityConditionIcon значение true
18 Записывает в Options.bShowEditConditionIcon значение true
19 Записывает в Options.bShowAdvanced значение true
20 Записывает в Options.NameOverride значение TAttribute<FText>::CreateSP(this, &SNiagaraHierarchyModuleInput::GetDisplayNameOverride)
21 Записывает в Options.NameOverrideVisibility значение TAttribute<EVisibility>::CreateSP(this, &SNiagaraHierarchyModuleInput::GetDisplayNameOverrideVisibility)
22 Записывает в Options.NameOverrideTooltip значение TAttribute<FText>::CreateSP(this, &SNiagaraHierarchyModuleInput::GetDisplayNameOverrideTooltip)
24 Объявляет — FInputData InputData = InputViewModel->GetInputData().GetValue();
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable(InputData.Type, InputData.InputName), InputData.MetaData, Options) ] ]
```

<a id="sym-393778"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyModuleInput.cpp, строка 36 · function

```
FText SNiagaraHierarchyModuleInput::GetDisplayNameOverride() const
```

AST · строки 36–44

```
38 Если (InputViewModelWeakPtr.IsValid())
40   Возвращает InputViewModelWeakPtr.Pin()->GetSummaryInputNameOverride()
43 Возвращает FText::GetEmpty()
```

<a id="sym-393779"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverrideVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyModuleInput.cpp, строка 46 · function

```
EVisibility SNiagaraHierarchyModuleInput::GetDisplayNameOverrideVisibility() const
```

AST · строки 46–49

```
48 Возвращает GetDisplayNameOverride().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-393780"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverrideTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraHierarchyModuleInput.cpp, строка 51 · function

```
FText SNiagaraHierarchyModuleInput::GetDisplayNameOverrideTooltip() const
```

AST · строки 51–54

```
53 Возвращает FText::FormatOrdered(LOCTEXT("InputNameOverrideTooltip", "This input will be displayed as {0} in the summary view."), GetDisplayNameOverride())
```

<a id="sym-393781"></a>

## SNiagaraLibraryOnlyToggleHeader::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraLibraryOnlyToggleHeader.cpp, строка 9 · function

```
void SNiagaraLibraryOnlyToggleHeader::Construct(const FArguments & InArgs)
```

AST · строки 9–41

```
11 Записывает в LibraryOnly значение InArgs._LibraryOnly
12 Записывает в LibraryOnlyChanged значение InArgs._LibraryOnlyChanged
13 Операция — ChildSlot [ SNew(SHorizontalBox) // Search context description +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility(InArgs._bShowHeaderLabel ? EVisibility::Visible : EVisibility::Collapsed) .Text(InArgs._HeaderLabelText) ] // Library Only Toggle +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SNiagaraLibraryOnlyToggleHeader::OnCheckStateChanged) .IsChecked(this, &SNiagaraLibraryOnlyToggleHeader::GetCheckState) [ SNew(STextBlock) .Text(NSLOCTEXT("LibraryOnlyToggle", "LibraryOnly", "Library Only")) ] ] ]
```

<a id="sym-393782"></a>

## SNiagaraLibraryOnlyToggleHeader::SetActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraLibraryOnlyToggleHeader.cpp, строка 43 · function

```
void SNiagaraLibraryOnlyToggleHeader::SetActionMenu(TSharedRef<SGraphActionMenu> InActionMenu)
```

Выполняет присваивание ActionMenuWeak из InActionMenu. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в ActionMenuWeak значение InActionMenu
```

<a id="sym-393783"></a>

## SNiagaraLibraryOnlyToggleHeader::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraLibraryOnlyToggleHeader.cpp, строка 48 · function

```
void SNiagaraLibraryOnlyToggleHeader::OnCheckStateChanged(ECheckBoxState InCheckState)
```

AST · строки 48–56

```
50 Вызывает LibraryOnlyChanged.ExecuteIfBound(InCheckState == ECheckBoxState::Checked)
51 Объявляет — TSharedPtr<SGraphActionMenu> ActionMenu = ActionMenuWeak.Pin();
52 Если (ActionMenu.IsValid())
54   Вызывает ActionMenu->RefreshAllActions(true, false)
```

<a id="sym-393784"></a>

## SNiagaraLibraryOnlyToggleHeader::GetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraLibraryOnlyToggleHeader.cpp, строка 58 · function

```
ECheckBoxState SNiagaraLibraryOnlyToggleHeader::GetCheckState() const
```

AST · строки 58–61

```
60 Возвращает LibraryOnly.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393785"></a>

## SNiagaraNumericDropDown::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 30 · prototype

```
SNiagaraNumericDropDown::DECLARE_DELEGATE_OneParam(FOnValueChanged,NumericType)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-393786"></a>

## SNiagaraNumericDropDown::FNamedValue::FNamedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 41 · function

```
SNiagaraNumericDropDown::FNamedValue::FNamedValue(NumericType InValue,FText InName,FText InDescription)
```

AST · строки 41–46

```
43 Записывает в Value значение InValue
44 Записывает в Name значение InName
45 Записывает в Description значение InDescription
```

<a id="sym-393787"></a>

## SNiagaraNumericDropDown::FNamedValue::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 48 · function

```
NumericType SNiagaraNumericDropDown::FNamedValue::GetValue() const
```

AST · строки 48–51

```
50 Возвращает Value
```

<a id="sym-393788"></a>

## SNiagaraNumericDropDown::FNamedValue::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 53 · function

```
FText SNiagaraNumericDropDown::FNamedValue::GetName() const
```

AST · строки 53–56

```
55 Возвращает Name
```

<a id="sym-393789"></a>

## SNiagaraNumericDropDown::FNamedValue::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 58 · function

```
FText SNiagaraNumericDropDown::FNamedValue::GetDescription() const
```

AST · строки 58–61

```
60 Возвращает Description
```

<a id="sym-393790"></a>

## SNiagaraNumericDropDown::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 70 · function

```
SNiagaraNumericDropDown::SLATE_BEGIN_ARGS(SNiagaraNumericDropDown<NumericType>)
```

AST · строки 70–75

```
71 Инициализирует — : _DropDownValues() , _bAllowTyping(true) , _MinDesiredValueWidth( 40 ) , _bShowNamedValue(false)
75 Пустое тело функции.
```

<a id="sym-393791"></a>

## SNiagaraNumericDropDown::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 78 · function

```
SNiagaraNumericDropDown::SLATE_ATTRIBUTE(TArray<FNamedValue>,DropDownValues)
```

Границы Ctags · строки 78–149

```
96 Записывает в DropDownValues значение InArgs._DropDownValues
97 Записывает в bAllowTyping значение InArgs._bAllowTyping
98 Записывает в bShowNamedValue значение InArgs._bShowNamedValue
99 Записывает в Value значение InArgs._Value
100 Записывает в OnValueChanged значение InArgs._OnValueChanged
102 Объявляет — TSharedPtr<SWidget> ValueWidget;
104 Если (bAllowTyping)
106   Записывает в ValueWidget значение SNew(SEditableTextBox) .Padding(0) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.Stack.NumericDropdownInput") .MinDesiredWidth( InArgs._MinDesiredValueWidth ) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text( this, &SNiagaraNumericDropDown<NumericType>::GetValueText ) .OnTextCommitted( this, &SNiagaraNumericDropDown<NumericType>::ValueTextComitted )
115 Иначе
117   Записывает в ValueWidget значение SNew(STextBlock) .MinDesiredWidth( InArgs._MinDesiredValueWidth ) .Text( this, &SNiagaraNumericDropDown<NumericType>::GetValueText ) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Stack.IntegerAsEnum")
123 Операция — ChildSlot [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign( EVerticalAlignment::VAlign_Center ) .AutoWidth() .Padding( FMargin( 0, 0, 3, 0 ) ) [ SNew(SImage) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(InArgs._PillType.Get(FNiagaraTypeDefinition::GetFloatDef()))) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) .Visibility(bAllowTyping ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew( SComboButton ) .OnGetMenuContent( this, &SNiagaraNumericDropDown<NumericType>::BuildMenu ) .ButtonContent() [ ValueWidget.ToSharedRef() ] ] ]
148 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SNiagaraNumericDropDown::GetValueTooltip))
```

<a id="sym-393792"></a>

## SNiagaraNumericDropDown::GetValueText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 153 · function

```
FText SNiagaraNumericDropDown::GetValueText() const
```

AST · строки 153–166

```
155 Если (bShowNamedValue.Get())
157   Перебор — for ( FNamedValue DropDownValue : DropDownValues.Get() )
159     Если (FMath::IsNearlyEqual(static_cast<float>(DropDownValue.GetValue()), static_cast<float>(Value.Get())))
161       Возвращает DropDownValue.GetName()
165 Возвращает FText::AsNumber( Value.Get() )
```

<a id="sym-393793"></a>

## SNiagaraNumericDropDown::ValueTextComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 168 · function

```
void SNiagaraNumericDropDown::ValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 168–176

```
170 Если ( InNewText.IsNumeric() )
172   Объявляет — NumericType NewValue;
173   Вызывает TTypeFromString<NumericType>::FromString( NewValue, *InNewText.ToString() )
174   Вызывает OnValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-393794"></a>

## SNiagaraNumericDropDown::GetValueTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 178 · function

```
FText SNiagaraNumericDropDown::GetValueTooltip() const
```

AST · строки 178–192

```
180 Если (bShowNamedValue.Get())
182   Перебор — for ( FNamedValue DropDownValue : DropDownValues.Get() )
184     Если (FMath::IsNearlyEqual(static_cast<float>(DropDownValue.GetValue()), static_cast<float>(Value.Get())))
186       Возвращает DropDownValue.GetDescription()
191 Возвращает FText::GetEmpty()
```

<a id="sym-393795"></a>

## SNiagaraNumericDropDown::BuildMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 194 · function

```
TSharedRef<SWidget> SNiagaraNumericDropDown::BuildMenu()
```

AST · строки 194–205

```
196 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
198 Перебор — for ( FNamedValue DropDownValue : DropDownValues.Get() )
200   Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SNiagaraNumericDropDown::SetValue, DropDownValue.GetValue()));
201   Вызывает MenuBuilder.AddMenuEntry(DropDownValue.GetName(), DropDownValue.GetDescription(), FSlateIcon(), MenuAction)
204 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393796"></a>

## SNiagaraNumericDropDown::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraNumericDropDown.h, строка 207 · function

```
void SNiagaraNumericDropDown::SetValue(NumericType InValue)
```

AST · строки 207–211

```
209 Вызывает FSlateApplication::Get().ClearKeyboardFocus( EFocusCause::Cleared )
210 Вызывает OnValueChanged.ExecuteIfBound(InValue)
```

<a id="sym-393797"></a>

## SSimpleExpander::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 36 · function

```
SSimpleExpander::SLATE_BEGIN_ARGS(SSimpleExpander)
```

AST · строки 36–38

```
37 Инициализирует — :_IsExpanded(false)
38 Пустое тело функции.
```

<a id="sym-393798"></a>

## SSimpleExpander::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 39 · prototype

```
SSimpleExpander::SLATE_ARGUMENT(bool,IsExpanded)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-393799"></a>

## SSimpleExpander::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 45 · function

```
void SSimpleExpander::Construct(const FArguments & InArgs)
```

AST · строки 45–88

```
47 Записывает в bIsExpanded значение InArgs._IsExpanded
48 Записывает в ExpandedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Expanded")
49 Записывает в CollapsedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Collapsed")
51 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .OnClicked(this, &SSimpleExpander::ExpandButtonClicked) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(this, &SSimpleExpander::GetExpandButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() [ InArgs._Header.Widget ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility(this, &SSimpleExpander::GetBodyVisibility) [ InArgs._Body.Widget ] ] ]
```

<a id="sym-393800"></a>

## SSimpleExpander::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 90 · function

```
FReply SSimpleExpander::ExpandButtonClicked()
```

AST · строки 90–94

```
92 Записывает в bIsExpanded значение !bIsExpanded
93 Возвращает FReply::Handled()
```

<a id="sym-393801"></a>

## SSimpleExpander::GetExpandButtonImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 96 · function

```
const FSlateBrush * SSimpleExpander::GetExpandButtonImage() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется ExpandedImage, при ложном — CollapsedImage.

AST · строки 96–99

```
98 Возвращает bIsExpanded ? ExpandedImage : CollapsedImage
```

<a id="sym-393802"></a>

## SSimpleExpander::GetBodyVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 101 · function

```
EVisibility SSimpleExpander::GetBodyVisibility() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 101–104

```
103 Возвращает bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393803"></a>

## FParamCollectionDragDropAction::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 121 · prototype

```
FParamCollectionDragDropAction::DRAG_DROP_OPERATOR_TYPE(FParamCollectionDragDropAction,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-393804"></a>

## FParamCollectionDragDropAction::GetDefaultDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 127 · prototype

```
TSharedPtr<SWidget> FParamCollectionDragDropAction::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393814)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-393805"></a>

## FParamCollectionDragDropAction::OnDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 128 · prototype

```
void FParamCollectionDragDropAction::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393815)

<a id="sym-393806"></a>

## FParamCollectionDragDropAction::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 129 · prototype

```
void FParamCollectionDragDropAction::Construct()
```

[Разбор связанной реализации](symbols-0394.md#sym-393816)

<a id="sym-393807"></a>

## FParamCollectionDragDropAction::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 130 · prototype

```
void FParamCollectionDragDropAction::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393817)

<a id="sym-393808"></a>

## FParamCollectionDragDropAction::GetBodyText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 133 · function

```
FText FParamCollectionDragDropAction::GetBodyText() const
```

AST · строки 133–133

```
133 Возвращает BodyText
```

<a id="sym-393809"></a>

## FParamCollectionDragDropAction::SetHoverTargetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 135 · prototype

```
void FParamCollectionDragDropAction::SetHoverTargetItem(TSharedRef<INiagaraParameterViewModel> DropItem,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0394.md#sym-393819)

<a id="sym-393810"></a>

## FParamCollectionDragDropAction::SetDefaultTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 137 · prototype

```
void FParamCollectionDragDropAction::SetDefaultTooltip()
```

[Разбор связанной реализации](symbols-0394.md#sym-393818)

<a id="sym-393811"></a>

## FParamCollectionDragDropAction::SetCanDropHere

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 139 · function

```
void FParamCollectionDragDropAction::SetCanDropHere(bool bCanDropHere)
```

AST · строки 139–142

```
141 Записывает в MouseCursor значение bCanDropHere ? EMouseCursor::TextEditBeam : EMouseCursor::SlashedCircle
```

<a id="sym-393812"></a>

## FParamCollectionDragDropAction::New

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 144 · prototype

```
TSharedRef<FParamCollectionDragDropAction> FParamCollectionDragDropAction::New()
```

[Разбор связанной реализации](symbols-0394.md#sym-393820)

<a id="sym-393813"></a>

## FParamCollectionDragDropAction::FParamCollectionDragDropAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 147 · prototype

```
FParamCollectionDragDropAction::FParamCollectionDragDropAction()
```

[Разбор связанной реализации](symbols-0394.md#sym-393821)

<a id="sym-393814"></a>

## FParamCollectionDragDropAction::GetDefaultDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 150 · function

```
TSharedPtr<SWidget> FParamCollectionDragDropAction::GetDefaultDecorator() const
```

AST · строки 150–162

```
152 Возвращает SNew(SBox) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(STextBlock) .ColorAndOpacity(FAppStyle::GetColor("DefaultForeground")) .Text(this, &FParamCollectionDragDropAction::GetBodyText) ] ]
```

<a id="sym-393815"></a>

## FParamCollectionDragDropAction::OnDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 164 · function

```
void FParamCollectionDragDropAction::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 164–170

```
166 Если (CursorDecoratorWindow.IsValid())
168   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-393816"></a>

## FParamCollectionDragDropAction::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 173 · function

```
void FParamCollectionDragDropAction::Construct()
```

AST · строки 173–180

```
175 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
177 Вызывает SetDefaultTooltip()
179 Вызывает FDragDropOperation::Construct()
```

<a id="sym-393817"></a>

## FParamCollectionDragDropAction::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 182 · function

```
void FParamCollectionDragDropAction::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 182–188

```
184 Если (!bDropWasHandled)
186   Вызывает Transaction.Cancel()
```

<a id="sym-393818"></a>

## FParamCollectionDragDropAction::SetDefaultTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 190 · function

```
void FParamCollectionDragDropAction::SetDefaultTooltip()
```

AST · строки 190–193

```
192 Записывает в BodyText значение LOCTEXT("DragDropHoverDefault", "Cannot drop here")
```

<a id="sym-393819"></a>

## FParamCollectionDragDropAction::SetHoverTargetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 195 · function

```
void FParamCollectionDragDropAction::SetHoverTargetItem(TSharedRef<INiagaraParameterViewModel> DropItem,EItemDropZone DropZone)
```

AST · строки 195–210

```
197 Выбор ветви — switch (DropZone)
199   Ветка default
200   Ветка EItemDropZone::AboveItem
201     Записывает в BodyText значение FText::Format(LOCTEXT("DragDropHoverTextBefore", "Place before {0}"), DropItem->GetNameText())
202     Выходит из ближайшего цикла или switch — break;
203   Ветка EItemDropZone::OntoItem
204     Записывает в BodyText значение FText::Format(LOCTEXT("DragDropHoverTextOnto", "Place onto {0}"), DropItem->GetNameText())
205     Выходит из ближайшего цикла или switch — break;
206   Ветка EItemDropZone::BelowItem
207     Записывает в BodyText значение FText::Format(LOCTEXT("DragDropHoverTextAfter", "Place after {0}"), DropItem->GetNameText())
208     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-393820"></a>

## FParamCollectionDragDropAction::New

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 212 · function

```
TSharedRef<FParamCollectionDragDropAction> FParamCollectionDragDropAction::New()
```

AST · строки 212–219

```
215 Объявляет — TSharedRef<FParamCollectionDragDropAction> Operation = MakeShareable(new FParamCollectionDragDropAction);
216 Вызывает Operation->Construct()
218 Возвращает Operation
```

<a id="sym-393821"></a>

## FParamCollectionDragDropAction::FParamCollectionDragDropAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 221 · function

```
FParamCollectionDragDropAction::FParamCollectionDragDropAction()
```

AST · строки 221–225

```
222 Инициализирует — : Transaction(LOCTEXT("MovedParametersInList", "Reorder parameters"))
223 Пустое тело функции.
```

<a id="sym-393822"></a>

## SNiagaraParameterCollection::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 228 · function

```
void SNiagaraParameterCollection::Construct(const FArguments & InArgs,TSharedRef<INiagaraParameterCollectionViewModel> InCollection)
```

AST · строки 228–319

```
230 Записывает в Collection значение InCollection
231 Вызывает Collection->OnCollectionChanged().AddSP(this, &SNiagaraParameterCollection::ViewModelCollectionChanged)
232 Вызывает Collection->GetSelection().OnSelectedObjectsChanged().AddSP(this, &SNiagaraParameterCollection::ViewModelSelectionChanged)
233 Вызывает Collection->OnExpandedChanged().AddSP(this, &SNiagaraParameterCollection::ViewModelIsExpandedChanged)
235 Записывает в NameColumnWidth значение InArgs._NameColumnWidth
236 Записывает в ContentColumnWidth значение InArgs._ContentColumnWidth
237 Записывает в OnNameColumnWidthChanged значение InArgs._OnNameColumnWidthChanged
238 Записывает в OnContentColumnWidthChanged значение InArgs._OnContentColumnWidthChanged
240 Вызывает BindCommands()
242 Записывает в bUpdatingListSelectionFromViewModel значение false
244 Вызывает SAssignNew(ParameterListView, SListView<TSharedRef<INiagaraParameterViewModel>>) .ListItemsSource(&Collection->GetParameters()) .OnGenerateRow(this, &SNiagaraParameterCollection::OnGenerateRowForParameter) .OnSelectionChanged(this, &SNiagaraParameterCollection::OnParameterListSelectionChanged)
249 Если (Collection->GetParameters().Num() > 0)
251   Вызывает ParameterListView->SetSelection(Collection->GetParameters()[0], ESelectInfo::Direct)
254 Операция — ChildSlot [ SAssignNew(ExpandableArea, SExpandableArea) .InitiallyCollapsed(false) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .OnAreaExpansionChanged(this, &SNiagaraParameterCollection::AreaExpandedChanged) .Padding(0) .HeaderContent() [ SAssignNew(HeaderBox, SBox) [ //~ Title SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::GetDisplayName) ] //~ Add button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(AddButton, SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraParameterCollection::GetAddMenuContent) .Visibility(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::GetAddButtonVisibility) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 1, 2, 1) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::GetAddButtonText) .Visibility(this, &SNiagaraParameterCollection::GetAddButtonTextVisibility) ] ] ] ] ] .BodyContent() [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ParameterListView.ToSharedRef() ] ] ]
```

<a id="sym-393823"></a>

## SNiagaraParameterCollection::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 321 · function

```
void SNiagaraParameterCollection::BindCommands()
```

AST · строки 321–328

```
323 Записывает в Commands значение MakeShareable(new FUICommandList())
324 Вызывает Commands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::DeleteSelectedParameters), FCanExecuteAction::CreateSP(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::CanDeleteParameters))
```

<a id="sym-393824"></a>

## SNiagaraParameterCollection::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 330 · function

```
FReply SNiagaraParameterCollection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 330–337

```
332 Если (Commands->ProcessCommandBindings(InKeyEvent))
334   Возвращает FReply::Handled()
336 Возвращает FReply::Unhandled()
```

<a id="sym-393825"></a>

## SNiagaraParameterCollection::ViewModelCollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 339 · function

```
void SNiagaraParameterCollection::ViewModelCollectionChanged()
```

Передаёт управление ParameterListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает ParameterListView->RequestListRefresh()
```

<a id="sym-393826"></a>

## SNiagaraParameterCollection::ViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 344 · function

```
void SNiagaraParameterCollection::ViewModelSelectionChanged()
```

AST · строки 344–358

```
346 Если (FNiagaraEditorUtilities::ArrayMatchesSet(ParameterListView->GetSelectedItems(), Collection->GetSelection().GetSelectedObjects()) == false)
348   Записывает в bUpdatingListSelectionFromViewModel значение true
350   Вызывает ParameterListView->ClearSelection()
351   Перебор — for (TSharedRef<INiagaraParameterViewModel> Parameter : Collection->GetSelection().GetSelectedObjects())
353     Вызывает ParameterListView->SetItemSelection(Parameter, true)
356   Записывает в bUpdatingListSelectionFromViewModel значение false
```

<a id="sym-393827"></a>

## SNiagaraParameterCollection::ViewModelIsExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 360 · function

```
void SNiagaraParameterCollection::ViewModelIsExpandedChanged()
```

Передаёт управление ExpandableArea->SetExpanded с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 360–364

```
363 Вызывает ExpandableArea->SetExpanded(true)
```

<a id="sym-393828"></a>

## SNiagaraParameterCollection::AreaExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 366 · function

```
void SNiagaraParameterCollection::AreaExpandedChanged(bool bIsExpanded)
```

Передаёт управление Collection->SetIsExpanded с аргументами bIsExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Collection->SetIsExpanded(bIsExpanded)
```

<a id="sym-393829"></a>

## SNiagaraParameterCollection::GetAddButtonTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 371 · function

```
EVisibility SNiagaraParameterCollection::GetAddButtonTextVisibility() const
```

AST · строки 371–374

```
373 Возвращает HeaderBox->IsHovered() || AddButton->IsOpen() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-393830"></a>

## SNiagaraParameterCollection::GetAddMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 376 · function

```
TSharedRef<SWidget> SNiagaraParameterCollection::GetAddMenuContent()
```

AST · строки 376–419

```
378 Объявляет — FMenuBuilder AddMenuBuilder(true, nullptr);
379 Объявляет — TSortedMap<FString, TArray<TSharedPtr<FNiagaraTypeDefinition>>> SubmenusToAdd;
380 Перебор — for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : Collection->GetAvailableTypesSorted())
382   Если (AvailableType->GetStruct() != nullptr || AvailableType->GetEnum() != nullptr)
384     Объявляет — FText SubmenuText = FNiagaraEditorUtilities::GetTypeDefinitionCategory(*AvailableType);
385     Если (SubmenuText.IsEmptyOrWhitespace())
387       Вызывает AddMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) )
395     Иначе
397       Вызывает SubmenusToAdd.FindOrAdd(SubmenuText.ToString()).Add(AvailableType)
401 Перебор — for (const auto& Entry : SubmenusToAdd)
403   Объявляет — TArray<TSharedPtr<FNiagaraTypeDefinition>> SubmenuEntries = Entry.Value;
404   Вызывает AddMenuBuilder.AddSubMenu(FText::FromString(Entry.Key), FText(), FNewMenuDelegate::CreateLambda([SubmenuEntries, this](FMenuBuilder& InSubMenuBuilder) { for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : SubmenuEntries) { InSubMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) ); } }))
418 Возвращает AddMenuBuilder.MakeWidget()
```

<a id="sym-393831"></a>

## SNiagaraParameterCollection::GetAddMenuContent::__anon4b2546a20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 405 · function

```
SNiagaraParameterCollection::GetAddMenuContent::__anon4b2546a20102(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 405–416

```
404 Захват лямбды — [SubmenuEntries, this]
406 Перебор — for (TSharedPtr<FNiagaraTypeDefinition> AvailableType : SubmenuEntries)
408   Вызывает InSubMenuBuilder.AddMenuEntry ( AvailableType->GetNameText(), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Collection.ToSharedRef(), &INiagaraParameterCollectionViewModel::AddParameter, AvailableType)) )
```

<a id="sym-393832"></a>

## SNiagaraParameterCollection::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 421 · function

```
FReply SNiagaraParameterCollection::DeleteParameter(TSharedRef<INiagaraParameterViewModel> Item) const
```

AST · строки 421–425

```
423 Вызывает Collection->DeleteParameters({FNiagaraVariable(Item->GetType(), Item->GetName())})
424 Возвращает FReply::Handled()
```

<a id="sym-393833"></a>

## SNiagaraParameterCollection::OnGenerateRowForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 427 · function

```
TSharedRef<ITableRow> SNiagaraParameterCollection::OnGenerateRowForParameter(TSharedRef<INiagaraParameterViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 427–717

```
430 Объявляет — TSharedPtr<SHorizontalBox> NameWidget;
431 Вызывает SAssignNew(NameWidget, SHorizontalBox)
433 Если (Item->IsOptional())
435   Операция — NameWidget->AddSlot() .AutoWidth() .Padding(FMargin(3, 0, 0, 0)) [ SNew(SCheckBox) .OnCheckStateChanged(Item, &INiagaraParameterViewModel::SetProvided) .IsChecked(Item, &INiagaraParameterViewModel::IsProvided) //How do I grey all the other stuff out if it's optional but not provided? ]
445 Если (Item->CanRenameParameter())
447   Операция — NameWidget->AddSlot() .AutoWidth() .Padding(FMargin(3, 0, 0, 0)) [ SNew(SInlineEditableTextBlock) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterInlineEditableText") .Text(Item, &INiagaraParameterViewModel::GetNameText) .OnVerifyTextChanged(Item, &INiagaraParameterViewModel::VerifyNodeNameTextChanged) .OnTextCommitted(Item, &INiagaraParameterViewModel::NameTextCommitted) .IsSelected(this, &SNiagaraParameterCollection::IsItemSelected, Item) .IsEnabled(TAttribute<bool>(Item, &INiagaraParameterViewModel::IsEditingEnabled)) ]
460 Иначе
462   Операция — NameWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(3, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(Item, &INiagaraParameterViewModel::GetNameText) ]
474 Ветка препроцессора — #if defined(DEBUG_SORT_ORDER)
475   Объявляет — TSharedPtr<SWidget> SortOrderWidget;
477   Записывает в SortOrderWidget значение SNew(SSpinBox<int32>) .Delta(1) .MinValue(0) .MaxValue(INT_MAX) .IsEnabled(false) .Value(Item, &INiagaraParameterViewModel::GetSortOrder)
487 Объявляет — TSharedPtr<SWidget> CustomValueEditor;
488 Объявляет — TSharedPtr<SWidget> DetailsWidget;
489 Если (Item->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::Struct)
491   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
492   Объявляет — FNiagaraTypeDefinition ParameterType = Item->GetType();
493   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(ParameterType);
494   Объявляет — TSharedPtr<SNiagaraParameterEditor> ParameterEditor;
495   Если (TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanCreateParameterEditor())
497     Записывает в ParameterEditor значение TypeEditorUtilities->CreateParameterEditor(ParameterType)
498     Вызывает ParameterEditor->UpdateInternalValueFromStruct(Item->GetDefaultValueStruct())
499     Вызывает ParameterEditor->SetOnBeginValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraParameterCollection::ParameterEditorBeginValueChange, Item))
501     Вызывает ParameterEditor->SetOnEndValueChange(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraParameterCollection::ParameterEditorEndValueChange, Item))
503     Вызывает ParameterEditor->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP( this, &SNiagaraParameterCollection::ParameterEditorValueChanged, ParameterEditor.ToSharedRef(), Item))
507   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
509   Объявляет — FDetailsViewArgs DetailsViewArgs;
510   Записывает в DetailsViewArgs.bAllowSearch значение false
511   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
512   Записывает в DetailsViewArgs.bHideSelectionTip значение true
514   Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView( DetailsViewArgs, FStructureDetailsViewArgs(), nullptr);
519   Вызывает StructureDetailsView->SetStructureData(Item->GetDefaultValueStruct())
520   Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(Item, &INiagaraParameterViewModel::NotifyDefaultValuePropertyChanged)
522   Вызывает Item->OnDefaultValueChanged().AddSP(this, &SNiagaraParameterCollection::ParameterViewModelDefaultValueChanged, Item, ParameterEditor, StructureDetailsView)
523   Вызывает Item->OnTypeChanged().AddSP(this, &SNiagaraParameterCollection::ParameterViewModelTypeChanged)
525   Записывает в CustomValueEditor значение ParameterEditor
526   Записывает в DetailsWidget значение StructureDetailsView->GetWidget()
527   Вызывает DetailsWidget->SetEnabled(Item->IsEditingEnabled())
529 Иначе
529   Если (Item->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::DataInterface)
531     Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
532     Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(Item->GetType());
533     Если (TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanCreateDataInterfaceEditor())
535       Записывает в CustomValueEditor значение TypeEditorUtilities->CreateDataInterfaceEditor(Item->GetDefaultValueDataInterface(), INiagaraEditorTypeUtilities::FNotifyValueChanged::CreateSP(Item, &INiagaraParameterViewModel::NotifyDefaultValueChanged))
539     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
541     Объявляет — FDetailsViewArgs DetailsViewArgs;
542     Записывает в DetailsViewArgs.bAllowSearch значение false
543     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
544     Записывает в DetailsViewArgs.bHideSelectionTip значение true
545     Записывает в DetailsViewArgs.NotifyHook значение this
547     Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
548     Вызывает DetailsView->SetObject(Item->GetDefaultValueDataInterface())
549     Записывает в DetailsWidget значение DetailsView
551   Иначе
551     Если (Item->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::ObjectAsset)
553       Объявляет — const FNiagaraTypeDefinition ParameterType = Item->GetType();
555       Записывает в CustomValueEditor значение SNew(SObjectPropertyEntryBox) .AllowedClass(ParameterType.GetClass()) .ObjectPath_Lambda( [Item]() -> FString { TObjectPtr<UObject> DefaultValue = Item->GetDefaultValueObjectAsset(); return DefaultValue ? DefaultValue.GetPathName() : FString(); } ) .DisplayBrowse(true) .DisplayUseSelected(true) .DisplayThumbnail(true) .EnableContentPicker(true) .OnObjectChanged_Lambda( [Item](const FAssetData& AssetData) { Item->SetDefaultValueObjectAsset(AssetData.GetAsset()); } )
574       Записывает в DetailsWidget значение SNullWidget::NullWidget
576     Иначе
578       Записывает в DetailsWidget значение SNullWidget::NullWidget
581 Объявляет — TSharedRef<SWidget> ParameterDeleteButton = SNew(SButton) .OnClicked(this, &SNiagaraParameterCollection::DeleteParameter, Item) .Visibility(this, &SNiagaraParameterCollection::ShowParameterDeleteButton, Item) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ];
590 Если (CustomValueEditor.IsValid())
593   Вызывает CustomValueEditor->SetEnabled(Item->IsEditingEnabled())
595   Возвращает SNew(STableRow<TSharedRef<INiagaraParameterViewModel>>, OwnerTable) //.IsEnabled(TAttribute<bool>(Item, &INiagaraParameterViewModel::IsEditingEnabled)) .ToolTipText(TAttribute<FText>(Item, &INiagaraParameterViewModel::GetTooltip)) .OnCanAcceptDrop(this, &SNiagaraParameterCollection::OnItemCanAcceptDrop) .OnAcceptDrop(this, &SNiagaraParameterCollection::OnItemAcceptDrop) .OnDragDetected(this, &SNiagaraParameterCollection::OnItemDragDetected) .OnDragEnter(this, &SNiagaraParameterCollection::OnItemDragEnter, Item) .OnDragLeave(this, &SNiagaraParameterCollection::OnItemDragLeave, Item) .Padding(FMargin(2, 3, 2, 3)) .Content() [ SNew(SSimpleExpander) .IsExpanded(false) .Header() [ SNew(SSplitter) + SSplitter::Slot() .Value(NameColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraParameterCollection::ParameterNameColumnWidthChanged)) [ NameWidget.ToSharedRef() ] + SSplitter::Slot() .Value(ContentColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraParameterCollection::ParameterContentColumnWidthChanged)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3, 0, 0, 0)) [ CustomValueEditor.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.f) [ ParameterDeleteButton ] #if defined(DEBUG_SORT_ORDER) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(FMargin(3, 0, 0, 0)) [ SortOrderWidget.ToSharedRef() ] #endif ] ] .Body() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(25, 2, 0, 0) [ DetailsWidget.ToSharedRef() ] ] ]
659 Иначе
661   Возвращает SNew(STableRow<TSharedRef<INiagaraParameterViewModel>>, OwnerTable) //.IsEnabled(TAttribute<bool>(Item, &INiagaraParameterViewModel::IsEditingEnabled)) .ToolTipText(TAttribute<FText>(Item, &INiagaraParameterViewModel::GetTooltip)) .OnCanAcceptDrop(this, &SNiagaraParameterCollection::OnItemCanAcceptDrop) .OnAcceptDrop(this, &SNiagaraParameterCollection::OnItemAcceptDrop) .OnDragDetected(this, &SNiagaraParameterCollection::OnItemDragDetected) .OnDragEnter(this, &SNiagaraParameterCollection::OnItemDragEnter, Item) .OnDragLeave(this, &SNiagaraParameterCollection::OnItemDragLeave, Item) .Padding(FMargin(2)) .Content() [ SNew(SSimpleExpander) .IsExpanded(true) .Header() [ SNew(SSplitter) + SSplitter::Slot() .Value(NameColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraParameterCollection::ParameterNameColumnWidthChanged)) [ NameWidget.ToSharedRef() ] + SSplitter::Slot() .Value(ContentColumnWidth) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SNiagaraParameterCollection::ParameterContentColumnWidthChanged)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(4.f) [ ParameterDeleteButton ] #if defined(DEBUG_SORT_ORDER) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(FMargin(3, 0, 0, 0)) [ SortOrderWidget.ToSharedRef() ] #endif ] ] .Body() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(25, 2, 0, 0) [ DetailsWidget.ToSharedRef() ] ] ]
```

<a id="sym-393834"></a>

## SNiagaraParameterCollection::OnGenerateRowForParameter::__anon4b2546a20202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 559 · function

```
FString SNiagaraParameterCollection::OnGenerateRowForParameter::__anon4b2546a20202()
```

Лямбда AST · строки 559–562

```
558 Захват лямбды — [Item]
560 Объявляет — TObjectPtr<UObject> DefaultValue = Item->GetDefaultValueObjectAsset();
561 Возвращает DefaultValue ? DefaultValue.GetPathName() : FString()
```

<a id="sym-393835"></a>

## SNiagaraParameterCollection::OnGenerateRowForParameter::__anon4b2546a20302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 570 · function

```
SNiagaraParameterCollection::OnGenerateRowForParameter::__anon4b2546a20302(const FAssetData& AssetData)
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — [Item]
571 Вызывает Item->SetDefaultValueObjectAsset(AssetData.GetAsset())
```

<a id="sym-393836"></a>

## SNiagaraParameterCollection::OnGenerateWidgetForTypeComboBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 719 · function

```
TSharedRef<SWidget> SNiagaraParameterCollection::OnGenerateWidgetForTypeComboBox(TSharedPtr<FNiagaraTypeDefinition> Item)
```

AST · строки 719–723

```
721 Возвращает SNew(STextBlock) .Text(Collection->GetTypeDisplayName(Item))
```

<a id="sym-393837"></a>

## SNiagaraParameterCollection::ParameterViewModelDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 725 · function

```
void SNiagaraParameterCollection::ParameterViewModelDefaultValueChanged(TSharedRef<INiagaraParameterViewModel> Item,TSharedPtr<SNiagaraParameterEditor> ParameterEditor,TSharedRef<IStructureDetailsView> StructureDetailsView)
```

AST · строки 725–738

```
727 Если (ParameterEditor.IsValid())
729   Вызывает ParameterEditor->UpdateInternalValueFromStruct(Item->GetDefaultValueStruct())
733   Если (ParameterEditor->GetIsEditingExclusively() == false)
735     Вызывает StructureDetailsView->SetStructureData(Item->GetDefaultValueStruct())
```

<a id="sym-393838"></a>

## SNiagaraParameterCollection::OnItemDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 741 · function

```
FReply SNiagaraParameterCollection::OnItemDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 741–764

```
743 Объявляет — const TSet<TSharedRef<INiagaraParameterViewModel>>& SelectedItems = Collection->GetSelection().GetSelectedObjects();
744 Если (SelectedItems.Num() > 0)
746   Объявляет — bool bAllAreMovable = true;
747   Перебор — for (const TSharedRef<INiagaraParameterViewModel>& ParamViewModel : SelectedItems)
749     Если (ParamViewModel->CanChangeSortOrder() == false)
751       Записывает в bAllAreMovable значение false
755   Если (bAllAreMovable)
757     Объявляет — TSharedRef<FParamCollectionDragDropAction> Operation = FParamCollectionDragDropAction::New();
759     Возвращает FReply::Handled().BeginDragDrop(Operation)
763 Возвращает FReply::Unhandled()
```

<a id="sym-393839"></a>

## SNiagaraParameterCollection::OnItemDragEnter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 766 · function

```
void SNiagaraParameterCollection::OnItemDragEnter(const FDragDropEvent & DragDropEvent,TSharedRef<INiagaraParameterViewModel> DropItem)
```

AST · строки 766–769

```
767 Пустое тело функции.
```

<a id="sym-393840"></a>

## SNiagaraParameterCollection::OnItemDragLeave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 771 · function

```
void SNiagaraParameterCollection::OnItemDragLeave(const FDragDropEvent & DragDropEvent,TSharedRef<INiagaraParameterViewModel> DropItem)
```

AST · строки 771–785

```
773 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
774 Если (!Operation.IsValid())
776   Завершает вызов без значения
779 Если (Operation->IsOfType<FParamCollectionDragDropAction>())
782   Объявляет — TSharedPtr<FParamCollectionDragDropAction> DragConnectionOp = StaticCastSharedPtr<FParamCollectionDragDropAction>(Operation);
783   Вызывает DragConnectionOp->SetDefaultTooltip()
```

<a id="sym-393841"></a>

## SNiagaraParameterCollection::OnItemCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 787 · function

```
TOptional<EItemDropZone> SNiagaraParameterCollection::OnItemCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<INiagaraParameterViewModel> DropItem)
```

AST · строки 787–816

```
789 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
792 Если (DropZone == EItemDropZone::OntoItem)
794   Записывает в DropZone значение EItemDropZone::AboveItem
797 Если (!Operation.IsValid())
799   Возвращает DropZone
802 Если (Operation->IsOfType<FParamCollectionDragDropAction>())
805   Объявляет — TSharedPtr<FParamCollectionDragDropAction> DragConnectionOp = StaticCastSharedPtr<FParamCollectionDragDropAction>(Operation);
806   Если (!IsItemSelected(DropItem))
808     Вызывает DragConnectionOp->SetHoverTargetItem(DropItem, DropZone)
810   Иначе
812     Вызывает DragConnectionOp->SetDefaultTooltip()
815 Возвращает DropZone
```

<a id="sym-393842"></a>

## SNiagaraParameterCollection::OnItemAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 818 · function

```
FReply SNiagaraParameterCollection::OnItemAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone,TSharedRef<INiagaraParameterViewModel> DropItem)
```

AST · строки 818–863

```
820 Объявляет — bool bWasDropHandled = false;
822 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
823 Если (Operation.IsValid() && Operation->IsOfType<FParamCollectionDragDropAction>())
826   Если (!IsItemSelected(DropItem))
828     Объявляет — const auto& FrameDragDropOp = StaticCastSharedPtr<FParamCollectionDragDropAction>(Operation);
829     Объявляет — TArray<TSharedRef<INiagaraParameterViewModel>> SelectedItems = ParameterListView->GetSelectedItems();
830     Вызывает INiagaraParameterCollectionViewModel::SortViewModels(SelectedItems)
832     Объявляет — TArray<TSharedRef<INiagaraParameterViewModel>> AllItems = Collection->GetParameters();
835     Цикл — for (int32 i = 0; i < SelectedItems.Num(); i++)
837       Вызывает AllItems.Remove(SelectedItems[i])
841     Объявляет — int32 ItemIdx = AllItems.Find(DropItem);
843     Если (DropZone == EItemDropZone::BelowItem)
845       Операция — ItemIdx++
849     Вызывает AllItems.Insert(SelectedItems, ItemIdx)
852     Цикл — for (int32 i = 0; i < AllItems.Num(); i++)
854       Вызывает AllItems[i]->SetSortOrder(i)
857     Вызывает Collection->RefreshParameterViewModels()
858     Записывает в bWasDropHandled значение true
862 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-393843"></a>

## SNiagaraParameterCollection::ShowParameterDeleteButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 865 · function

```
EVisibility SNiagaraParameterCollection::ShowParameterDeleteButton(TSharedRef<INiagaraParameterViewModel> Item) const
```

AST · строки 865–874

```
868 Если (Item->IsEditingEnabled())
870   Возвращает Collection->GetAddButtonVisibility()
873 Возвращает EVisibility::Hidden
```

<a id="sym-393844"></a>

## SNiagaraParameterCollection::ParameterViewModelTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 876 · function

```
void SNiagaraParameterCollection::ParameterViewModelTypeChanged()
```

AST · строки 876–882

```
878 Если (ParameterListView.IsValid())
880   Вызывает ParameterListView->RequestListRefresh()
```

<a id="sym-393845"></a>

## SNiagaraParameterCollection::OnParameterListSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 884 · function

```
void SNiagaraParameterCollection::OnParameterListSelectionChanged(TSharedPtr<INiagaraParameterViewModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 884–890

```
886 Если (bUpdatingListSelectionFromViewModel == false)
888   Вызывает Collection->GetSelection().SetSelectedObjects(ParameterListView->GetSelectedItems())
```

<a id="sym-393846"></a>

## SNiagaraParameterCollection::IsItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 892 · function

```
bool SNiagaraParameterCollection::IsItemSelected(TSharedRef<INiagaraParameterViewModel> Item)
```

AST · строки 892–895

```
894 Возвращает Collection->GetSelection().GetSelectedObjects().Contains(Item)
```

<a id="sym-393847"></a>

## SNiagaraParameterCollection::ParameterEditorBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 897 · function

```
void SNiagaraParameterCollection::ParameterEditorBeginValueChange(TSharedRef<INiagaraParameterViewModel> Item)
```

Передаёт управление Item->NotifyBeginDefaultValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает Item->NotifyBeginDefaultValueChange()
```

<a id="sym-393848"></a>

## SNiagaraParameterCollection::ParameterEditorEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 902 · function

```
void SNiagaraParameterCollection::ParameterEditorEndValueChange(TSharedRef<INiagaraParameterViewModel> Item)
```

Передаёт управление Item->NotifyEndDefaultValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 902–905

```
904 Вызывает Item->NotifyEndDefaultValueChange()
```

<a id="sym-393849"></a>

## SNiagaraParameterCollection::ParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 907 · function

```
void SNiagaraParameterCollection::ParameterEditorValueChanged(TSharedRef<SNiagaraParameterEditor> ParameterEditor,TSharedRef<INiagaraParameterViewModel> Item)
```

AST · строки 907–911

```
909 Вызывает ParameterEditor->UpdateStructFromInternalValue(Item->GetDefaultValueStruct())
910 Вызывает Item->NotifyDefaultValueChanged()
```

<a id="sym-393850"></a>

## SNiagaraParameterCollection::ParameterNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 913 · function

```
void SNiagaraParameterCollection::ParameterNameColumnWidthChanged(float Width)
```

AST · строки 913–920

```
915 Если (NameColumnWidth.IsBound() == false)
917   Вызывает NameColumnWidth.Set(Width)
919 Вызывает OnNameColumnWidthChanged.ExecuteIfBound(Width)
```

<a id="sym-393851"></a>

## SNiagaraParameterCollection::ParameterContentColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 922 · function

```
void SNiagaraParameterCollection::ParameterContentColumnWidthChanged(float Width)
```

AST · строки 922–929

```
924 Если (ContentColumnWidth.IsBound() == false)
926   Вызывает ContentColumnWidth.Set(Width)
928 Вызывает OnContentColumnWidthChanged.ExecuteIfBound(Width)
```

<a id="sym-393852"></a>

## SNiagaraParameterCollection::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.cpp, строка 931 · function

```
void SNiagaraParameterCollection::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 931–965

```
933 Если (PropertyChangedEvent.GetNumObjectsBeingEdited() == 0)
935   Завершает вызов без значения
938 Перебор — for (TSharedRef<INiagaraParameterViewModel> Parameter : Collection->GetParameters())
940   Если (Parameter->GetDefaultValueType() == INiagaraParameterViewModel::EDefaultValueType::DataInterface)
942     Объявляет — UObject* ParameterObject = Parameter->GetDefaultValueDataInterface();
943     Объявляет — const UObject* ChangedObject = PropertyChangedEvent.GetObjectBeingEdited(0);
944     Объявляет — const UObject* CurrentObject = ChangedObject;
945     Объявляет — bool ParameterIsInObjectChain = false;
946     Цикл с условием — while (ParameterIsInObjectChain == false && CurrentObject != nullptr)
948       Если (ParameterObject == CurrentObject)
950         Записывает в ParameterIsInObjectChain значение true
952       Иначе
954         Записывает в CurrentObject значение CurrentObject->GetOuter()
957     Если (ParameterIsInObjectChain)
960       Вызывает Parameter->NotifyDefaultValuePropertyChanged(PropertyChangedEvent)
961       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-393853"></a>

## SNiagaraParameterCollection::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 28 · prototype

```
SNiagaraParameterCollection::DECLARE_DELEGATE_OneParam(FOnColumnWidthChanged,float)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColumnWidthChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-393854"></a>

## SNiagaraParameterCollection::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 31 · function

```
SNiagaraParameterCollection::SLATE_BEGIN_ARGS(SNiagaraParameterCollection)
```

AST · строки 31–34

```
32 Инициализирует — : _NameColumnWidth(.3f) , _ContentColumnWidth(.7f)
34 Пустое тело функции.
```

<a id="sym-393855"></a>

## SNiagaraParameterCollection::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 35 · prototype

```
SNiagaraParameterCollection::SLATE_ATTRIBUTE(float,NameColumnWidth)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-393856"></a>

## SNiagaraParameterCollection::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 41 · prototype

```
void SNiagaraParameterCollection::Construct(const FArguments & InArgs,TSharedRef<INiagaraParameterCollectionViewModel> InCollection)
```

[Разбор связанной реализации](symbols-0394.md#sym-393822)

<a id="sym-393857"></a>

## SNiagaraParameterCollection::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 45 · prototype

```
FReply SNiagaraParameterCollection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393824)

Комментарий исходника

```
SWidget interface
```

<a id="sym-393858"></a>

## SNiagaraParameterCollection::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 49 · prototype

```
void SNiagaraParameterCollection::BindCommands()
```

[Разбор связанной реализации](symbols-0394.md#sym-393823)

Комментарий исходника

```
Sets up the commands for the editor.
```

<a id="sym-393859"></a>

## SNiagaraParameterCollection::ViewModelCollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 52 · prototype

```
void SNiagaraParameterCollection::ViewModelCollectionChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393825)

Комментарий исходника

```
Handles the view model parameter collection changing.
```

<a id="sym-393860"></a>

## SNiagaraParameterCollection::ViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 55 · prototype

```
void SNiagaraParameterCollection::ViewModelSelectionChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393826)

Комментарий исходника

```
Handles the view model selection changing .
```

<a id="sym-393861"></a>

## SNiagaraParameterCollection::ViewModelIsExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 58 · prototype

```
void SNiagaraParameterCollection::ViewModelIsExpandedChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393827)

Комментарий исходника

```
Handles the view model expanded state changing .
```

<a id="sym-393862"></a>

## SNiagaraParameterCollection::AreaExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 61 · prototype

```
void SNiagaraParameterCollection::AreaExpandedChanged(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0394.md#sym-393828)

Комментарий исходника

```
Handles the expander widget expanded state changing .
```

<a id="sym-393863"></a>

## SNiagaraParameterCollection::GetAddButtonTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 64 · prototype

```
EVisibility SNiagaraParameterCollection::GetAddButtonTextVisibility() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393829)

Комментарий исходника

```
Provides the visibility of the add button text.
```

<a id="sym-393864"></a>

## SNiagaraParameterCollection::GetAddMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 67 · prototype

```
TSharedRef<SWidget> SNiagaraParameterCollection::GetAddMenuContent()
```

[Разбор связанной реализации](symbols-0394.md#sym-393830)

Комментарий исходника

```
Gets the content for the add menu.
```

<a id="sym-393865"></a>

## SNiagaraParameterCollection::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 69 · prototype

```
FReply SNiagaraParameterCollection::DeleteParameter(TSharedRef<INiagaraParameterViewModel> Item) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393832)

<a id="sym-393866"></a>

## SNiagaraParameterCollection::OnGenerateRowForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 72 · prototype

```
TSharedRef<ITableRow> SNiagaraParameterCollection::OnGenerateRowForParameter(TSharedRef<INiagaraParameterViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0394.md#sym-393833)

Комментарий исходника

```
Generates a row for the parameter list view.
```

<a id="sym-393867"></a>

## SNiagaraParameterCollection::OnGenerateWidgetForTypeComboBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 75 · prototype

```
TSharedRef<SWidget> SNiagaraParameterCollection::OnGenerateWidgetForTypeComboBox(TSharedPtr<FNiagaraTypeDefinition> Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393836)

Комментарий исходника

```
Generates a widget for an entry in the type combo box.
```

<a id="sym-393868"></a>

## SNiagaraParameterCollection::ParameterViewModelDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 78 · prototype

```
void SNiagaraParameterCollection::ParameterViewModelDefaultValueChanged(TSharedRef<INiagaraParameterViewModel> Item,TSharedPtr<SNiagaraParameterEditor> ParameterEditor,TSharedRef<IStructureDetailsView> StructureDetailsView)
```

[Разбор связанной реализации](symbols-0394.md#sym-393837)

Комментарий исходника

```
Handles a change to a property by a parameter details view.
```

<a id="sym-393869"></a>

## SNiagaraParameterCollection::ParameterViewModelTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 81 · prototype

```
void SNiagaraParameterCollection::ParameterViewModelTypeChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393844)

Комментарий исходника

```
Called when the type of a parameter changes.
```

<a id="sym-393870"></a>

## SNiagaraParameterCollection::OnParameterListSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 84 · prototype

```
void SNiagaraParameterCollection::OnParameterListSelectionChanged(TSharedPtr<INiagaraParameterViewModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0394.md#sym-393845)

Комментарий исходника

```
Called whenever the list view selection changes.
```

<a id="sym-393871"></a>

## SNiagaraParameterCollection::IsItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 87 · prototype

```
bool SNiagaraParameterCollection::IsItemSelected(TSharedRef<INiagaraParameterViewModel> Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393846)

Комментарий исходника

```
Gets whether or not a parameter is selected.
```

<a id="sym-393872"></a>

## SNiagaraParameterCollection::ParameterEditorBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 90 · prototype

```
void SNiagaraParameterCollection::ParameterEditorBeginValueChange(TSharedRef<INiagaraParameterViewModel> Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393847)

Комментарий исходника

```
Called when a parameter editor begins a continuous change to the parameter value.
```

<a id="sym-393873"></a>

## SNiagaraParameterCollection::ParameterEditorEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 93 · prototype

```
void SNiagaraParameterCollection::ParameterEditorEndValueChange(TSharedRef<INiagaraParameterViewModel> Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393848)

Комментарий исходника

```
Called when a parameter editor ends a continuous change to the parameter value.
```

<a id="sym-393874"></a>

## SNiagaraParameterCollection::ParameterEditorValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 96 · prototype

```
void SNiagaraParameterCollection::ParameterEditorValueChanged(TSharedRef<SNiagaraParameterEditor> ParameterEditor,TSharedRef<INiagaraParameterViewModel> Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393849)

Комментарий исходника

```
Called when a parameter editor changes the parameter value.
```

<a id="sym-393875"></a>

## SNiagaraParameterCollection::ParameterNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 99 · prototype

```
void SNiagaraParameterCollection::ParameterNameColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0394.md#sym-393850)

Комментарий исходника

```
Called when the width of the parameter name column changes.
```

<a id="sym-393876"></a>

## SNiagaraParameterCollection::ParameterContentColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 102 · prototype

```
void SNiagaraParameterCollection::ParameterContentColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0394.md#sym-393851)

Комментарий исходника

```
Called when the width of the parameter name column changes.
```

<a id="sym-393877"></a>

## SNiagaraParameterCollection::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 105 · prototype

```
void SNiagaraParameterCollection::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0394.md#sym-393852)

Комментарий исходника

```
~ FNotifyHook interface
```

<a id="sym-393878"></a>

## SNiagaraParameterCollection::OnItemDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 108 · prototype

```
FReply SNiagaraParameterCollection::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393838)

Комментарий исходника

```
~ Drag and drop interfaces for the view models
```

<a id="sym-393879"></a>

## SNiagaraParameterCollection::OnItemDragEnter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 109 · prototype

```
void SNiagaraParameterCollection::OnItemDragEnter(const FDragDropEvent & DragDropEvent,TSharedRef<INiagaraParameterViewModel> DropItem)
```

[Разбор связанной реализации](symbols-0394.md#sym-393839)

<a id="sym-393880"></a>

## SNiagaraParameterCollection::OnItemDragLeave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 110 · prototype

```
void SNiagaraParameterCollection::OnItemDragLeave(const FDragDropEvent & DragDropEvent,TSharedRef<INiagaraParameterViewModel> DropItem)
```

[Разбор связанной реализации](symbols-0394.md#sym-393840)

<a id="sym-393881"></a>

## SNiagaraParameterCollection::OnItemCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 111 · prototype

```
TOptional<EItemDropZone> SNiagaraParameterCollection::OnItemCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedRef<INiagaraParameterViewModel> DropItem)
```

[Разбор связанной реализации](symbols-0394.md#sym-393841)

<a id="sym-393882"></a>

## SNiagaraParameterCollection::OnItemAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 112 · prototype

```
FReply SNiagaraParameterCollection::OnItemAcceptDrop(FDragDropEvent const & DragDropEvent,EItemDropZone DropZone,TSharedRef<INiagaraParameterViewModel> DropItem)
```

[Разбор связанной реализации](symbols-0394.md#sym-393842)

<a id="sym-393883"></a>

## SNiagaraParameterCollection::ShowParameterDeleteButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterCollection.h, строка 114 · prototype

```
EVisibility SNiagaraParameterCollection::ShowParameterDeleteButton(TSharedRef<INiagaraParameterViewModel> Item) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393843)

<a id="sym-393884"></a>

## SNiagaraParameterDefinitionsPanel::~SNiagaraParameterDefinitionsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 30 · function

```
SNiagaraParameterDefinitionsPanel::~SNiagaraParameterDefinitionsPanel()
```

AST · строки 30–33

```
32 Вызывает ParameterDefinitionsPanelViewModel->GetOnRequestRefreshDelegate().Unbind()
```

<a id="sym-393885"></a>

## SNiagaraParameterDefinitionsPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 35 · function

```
void SNiagaraParameterDefinitionsPanel::Construct(const FArguments & InArgs,const TSharedPtr<INiagaraParameterDefinitionsPanelViewModel> & InParameterDefinitionsPanelViewModel,const TSharedPtr<FUICommandList> & InToolkitCommands)
```

AST · строки 35–74

```
37 Записывает в ToolkitCommands значение InToolkitCommands
38 Записывает в ParameterDefinitionsPanelViewModel значение InParameterDefinitionsPanelViewModel
39 Вызывает ParameterDefinitionsPanelViewModel->GetOnRequestRefreshDelegate().BindSP(this, &SNiagaraParameterDefinitionsPanel::Refresh)
41 Операция — SAssignNew(ItemSelector, SNiagaraParameterDefinitionsPanelSelector) .Items(GetViewedParameterDefinitionsItems()) .OnGetCategoriesForItem(this, &SNiagaraParameterDefinitionsPanel::OnGetCategoriesForItem) .OnCompareCategoriesForEquality(this, &SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForSorting) .OnCompareItemsForEquality(this, &SNiagaraParameterDefinitionsPanel::OnCompareItemsForEquality) .OnCompareItemsForSorting(this, &SNiagaraParameterDefinitionsPanel::OnCompareItemsForSorting) .OnDoesItemMatchFilterText(this, &SNiagaraParameterDefinitionsPanel::OnDoesItemMatchFilterText) .OnGenerateWidgetForCategory(this, &SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForItem) .OnContextMenuOpening(this, &SNiagaraParameterDefinitionsPanel::OnContextMenuOpening) .OnItemSelected(this, &SNiagaraParameterDefinitionsPanel::OnParameterItemSelected) .OnItemsDragged(this, &SNiagaraParameterDefinitionsPanel::OnParameterItemsDragged) .AllowMultiselect(false) .DefaultCategories(GetDefaultCategories()) .ClearSelectionOnClick(true) .CategoryRowStyle(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .OnGetCategoryBackgroundImage(this, &SNiagaraParameterDefinitionsPanel::GetCategoryBackgroundImage) .CategoryBorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .CategoryChildSlotPadding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .CategoryBorderBackgroundPadding(FMargin(0.0f, 3.0f)) .SearchBoxAdjacentContent() [ CreateAddLibraryButton() ]
66 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(300) [ ItemSelector.ToSharedRef() ] ]
```

<a id="sym-393886"></a>

## SNiagaraParameterDefinitionsPanel::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 76 · function

```
TArray<FNiagaraParameterDefinitionsPanelCategory> SNiagaraParameterDefinitionsPanel::OnGetCategoriesForItem(const FNiagaraParameterDefinitionsPanelItem & Item)
```

AST · строки 76–79

```
78 Возвращает { FNiagaraParameterDefinitionsPanelCategory(Item.ParameterDefinitionsNameText, Item.ParameterDefinitionsUniqueId) }
```

<a id="sym-393887"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 81 · function

```
bool SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForEquality(const FNiagaraParameterDefinitionsPanelCategory & CategoryA,const FNiagaraParameterDefinitionsPanelCategory & CategoryB) const
```

Результат определяет оператор == для левого операнда CategoryA.ParameterDefinitionsUniqueId и правого операнда CategoryB.ParameterDefinitionsUniqueId.

AST · строки 81–84

```
83 Возвращает CategoryA.ParameterDefinitionsUniqueId == CategoryB.ParameterDefinitionsUniqueId
```

<a id="sym-393888"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 86 · function

```
bool SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForSorting(const FNiagaraParameterDefinitionsPanelCategory & CategoryA,const FNiagaraParameterDefinitionsPanelCategory & CategoryB) const
```

AST · строки 86–89

```
88 Возвращает CategoryA.ParameterDefinitionsNameText.CompareTo(CategoryB.ParameterDefinitionsNameText) > 0
```

<a id="sym-393889"></a>

## SNiagaraParameterDefinitionsPanel::GetViewedParameterDefinitionsItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 91 · function

```
TArray<FNiagaraParameterDefinitionsPanelItem> SNiagaraParameterDefinitionsPanel::GetViewedParameterDefinitionsItems() const
```

AST · строки 91–106

```
93 Объявляет — TArray<FNiagaraParameterDefinitionsPanelItem> OutItems;
94 Объявляет — const TArray<UNiagaraParameterDefinitions*> ParameterDefinitionsAssets = ParameterDefinitionsPanelViewModel->GetParameterDefinitionsAssets();
95 Перебор — for (const UNiagaraParameterDefinitions* ParameterDefinitions : ParameterDefinitionsAssets)
97   Перебор — for (const UNiagaraScriptVariable* ScriptVar : ParameterDefinitions->GetParametersConst())
99     Объявляет — const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(ScriptVar->Variable.GetName());
100     Объявляет — const FText ParameterDefinitionsNameText = FText::FromString(*ParameterDefinitions->GetName());
101     Объявляет — const FGuid& ParameterDefinitionsId = ParameterDefinitions->GetDefinitionsUniqueId();
102     Вызывает OutItems.Emplace(ScriptVar, NamespaceMetaData, ParameterDefinitionsNameText, ParameterDefinitionsId)
105 Возвращает OutItems
```

<a id="sym-393890"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 108 · function

```
bool SNiagaraParameterDefinitionsPanel::OnCompareItemsForEquality(const FNiagaraParameterDefinitionsPanelItem & ItemA,const FNiagaraParameterDefinitionsPanelItem & ItemB) const
```

AST · строки 108–111

```
110 Возвращает ItemA.GetVariable() == ItemB.GetVariable()
```

<a id="sym-393891"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 113 · function

```
bool SNiagaraParameterDefinitionsPanel::OnCompareItemsForSorting(const FNiagaraParameterDefinitionsPanelItem & ItemA,const FNiagaraParameterDefinitionsPanelItem & ItemB) const
```

AST · строки 113–116

```
115 Возвращает ItemA.GetVariable().GetName().LexicalLess(ItemB.GetVariable().GetName())
```

<a id="sym-393892"></a>

## SNiagaraParameterDefinitionsPanel::OnDoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 118 · function

```
bool SNiagaraParameterDefinitionsPanel::OnDoesItemMatchFilterText(const FText & FilterText,const FNiagaraParameterDefinitionsPanelItem & Item)
```

AST · строки 118–121

```
120 Возвращает Item.GetVariable().GetName().ToString().Contains(FilterText.ToString())
```

<a id="sym-393893"></a>

## SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 123 · function

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForCategory(const FNiagaraParameterDefinitionsPanelCategory & Category)
```

AST · строки 123–133

```
125 Возвращает SNew(SBox) .Padding(FMargin(3, 0, 0, 0)) [ SNew(SRichTextBlock) .Text(Category.ParameterDefinitionsNameText) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
```

<a id="sym-393894"></a>

## SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 135 · function

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForItem(const FNiagaraParameterDefinitionsPanelItem & Item)
```

AST · строки 135–175

```
138 Объявляет — FText IconToolTip = FText::GetEmpty();
139 Объявляет — FSlateBrush const* IconBrush = FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"));
140 Объявляет — const FLinearColor TypeColor = UEdGraphSchema_Niagara::GetTypeColor(Item.GetVariable().GetType());
141 Объявляет — FSlateColor IconColor = FSlateColor(TypeColor);
142 Объявляет — FString IconDocLink, IconDocExcerpt;
143 Объявляет — FSlateBrush const* SecondaryIconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
144 Объявляет — FSlateColor SecondaryIconColor = IconColor;
145 Объявляет — TSharedRef<SWidget> IconWidget = SNew(SNiagaraIconWidget) .IconToolTip(IconToolTip) .IconBrush(IconBrush) .IconColor(IconColor) .DocLink(IconDocLink) .DocExcerpt(IconDocExcerpt) .SecondaryIconBrush(SecondaryIconBrush) .SecondaryIconColor(SecondaryIconColor);
154 Объявляет — TSharedPtr<SNiagaraParameterNameTextBlock> ParameterNameTextBlock = SNew(SNiagaraParameterNameTextBlock) .ParameterText(FText::FromName(Item.GetVariable().GetName())) .HighlightText(ItemSelector.ToSharedRef(), &SNiagaraParameterDefinitionsPanelSelector::GetFilterTextNoRef) .IsSelected(ItemSelector.ToSharedRef(), &SNiagaraParameterDefinitionsPanelSelector::IsItemSelected, Item) .IsReadOnly(true);
161 Возвращает SNew(SHorizontalBox) // icon slot + SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] // name slot + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5, 0) [ ParameterNameTextBlock.ToSharedRef() ]
```

<a id="sym-393895"></a>

## SNiagaraParameterDefinitionsPanel::OnContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 177 · function

```
TSharedPtr<SWidget> SNiagaraParameterDefinitionsPanel::OnContextMenuOpening()
```

AST · строки 177–249

```
179 Объявляет — const TArray<FNiagaraParameterDefinitionsPanelItem>& SelectedItems = ItemSelector->GetSelectedItems();
180 Объявляет — const TArray<FNiagaraParameterDefinitionsPanelCategory>& SelectedCategories = ItemSelector->GetSelectedCategories();
181 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
183 Если (SelectedItems.Num() == 1)
186   Объявляет — const FNiagaraParameterPanelItemBase& SelectedItemBase = SelectedItems[0];
188   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ToolkitCommands);
189   Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
191   Объявляет — const FText CopyReferenceToolTip = LOCTEXT("LibraryCopyReferenceToolTip", "Copy a string reference for this parameter to the clipboard.\nThis reference can be used in expressions and custom HLSL nodes.");
192   Вызывает MenuBuilder.AddMenuEntry( FGenericCommands::Get().Copy, NAME_None, LOCTEXT("CopyReference", "Copy Reference"), CopyReferenceToolTip)
198   Объявляет — FText CopyParameterMetaDataToolTip;
199   Объявляет — const bool bCanCopyParameterMetaData = ParameterDefinitionsPanelViewModel->GetCanCopyParameterMetaDataAndToolTip(SelectedItemBase, CopyParameterMetaDataToolTip);
200   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyParameterMetadata", "Copy Metadata"), CopyParameterMetaDataToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ParameterDefinitionsPanelViewModel->AsShared(), &INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData, SelectedItemBase), FCanExecuteAction::CreateLambda([bCanCopyParameterMetaData](){ return bCanCopyParameterMetaData; })))
209   Вызывает MenuBuilder.EndSection()
210   Возвращает MenuBuilder.MakeWidget()
212 Иначе
212   Если (SelectedCategories.Num() == 1)
215     Объявляет — const FNiagaraParameterDefinitionsPanelCategory& SelectedCategory = SelectedCategories[0];
216     Если (SelectedCategory.ParameterDefinitionsUniqueId.IsValid() == false)
219       Возвращает SNullWidget::NullWidget
222     Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ToolkitCommands);
223     Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
225     Объявляет — FText UnsubscribeToolTip;
226     Объявляет — const bool bCanUnsubscribe = ParameterDefinitionsPanelViewModel->GetCanRemoveParameterDefinitionsAndToolTip(SelectedCategory, UnsubscribeToolTip);
227     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnlinkAllParameters", "Unlink All Parameters from Definitions"), UnsubscribeToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraParameterDefinitionsPanel::RemoveParameterDefinitions, SelectedCategory), FCanExecuteAction::CreateLambda([bCanUnsubscribe](){ return bCanUnsubscribe; })))
235     Объявляет — FText SubscribeAllToolTip;
236     Объявляет — const bool bCanSynchronizeAll = ParameterDefinitionsPanelViewModel->GetCanSubscribeAllParametersToDefinitionsAndToolTip(SelectedCategory, SubscribeAllToolTip);
237     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LinkAllParameters", "Link All Parameters to Definitions"), SubscribeAllToolTip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraParameterDefinitionsPanel::SetAllParametersToSynchronizeWithParameterDefinitions, SelectedCategory)))
244     Вызывает MenuBuilder.EndSection()
245     Возвращает MenuBuilder.MakeWidget()
248 Возвращает SNullWidget::NullWidget
```

<a id="sym-393896"></a>

## SNiagaraParameterDefinitionsPanel::OnContextMenuOpening::__anon4116f0220102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 206 · function

```
SNiagaraParameterDefinitionsPanel::OnContextMenuOpening::__anon4116f0220102()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [bCanCopyParameterMetaData]
206 Возвращает bCanCopyParameterMetaData
```

<a id="sym-393897"></a>

## SNiagaraParameterDefinitionsPanel::OnContextMenuOpening::__anon4116f0220202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 233 · function

```
SNiagaraParameterDefinitionsPanel::OnContextMenuOpening::__anon4116f0220202()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [bCanUnsubscribe]
233 Возвращает bCanUnsubscribe
```

<a id="sym-393898"></a>

## SNiagaraParameterDefinitionsPanel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 251 · function

```
void SNiagaraParameterDefinitionsPanel::OnParameterItemSelected(const FNiagaraParameterDefinitionsPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

Передаёт управление ParameterDefinitionsPanelViewModel->OnParameterItemSelected с аргументами SelectedItem, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает ParameterDefinitionsPanelViewModel->OnParameterItemSelected(SelectedItem, SelectInfo)
```

<a id="sym-393899"></a>

## SNiagaraParameterDefinitionsPanel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 256 · function

```
FReply SNiagaraParameterDefinitionsPanel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

Возвращает результат ParameterDefinitionsPanelViewModel->OnParameterItemsDragged с аргументами DraggedItems, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает ParameterDefinitionsPanelViewModel->OnParameterItemsDragged(DraggedItems, MouseEvent)
```

<a id="sym-393900"></a>

## SNiagaraParameterDefinitionsPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 261 · function

```
void SNiagaraParameterDefinitionsPanel::Refresh(bool bExpandCategories)
```

AST · строки 261–264

```
263 Вызывает ItemSelector->RefreshItemsAndDefaultCategories(GetViewedParameterDefinitionsItems(), GetDefaultCategories())
```

<a id="sym-393901"></a>

## SNiagaraParameterDefinitionsPanel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 266 · function

```
const TArray<FNiagaraParameterDefinitionsPanelCategory> SNiagaraParameterDefinitionsPanel::GetDefaultCategories() const
```

AST · строки 266–273

```
268 Если (ParameterDefinitionsPanelViewModel->GetParameterDefinitionsAssets().Num() == 0)
270   Возвращает DefaultCategoryNoLibraries
272 Возвращает TArray<FNiagaraParameterDefinitionsPanelCategory>()
```

<a id="sym-393902"></a>

## SNiagaraParameterDefinitionsPanel::OnCategoryActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 275 · function

```
void SNiagaraParameterDefinitionsPanel::OnCategoryActivated(const FNiagaraParameterDefinitionsPanelCategory & ActivatedCategory) const
```

AST · строки 275–285

```
277 Объявляет — const UNiagaraParameterDefinitions* FoundLibraryForCategory = ParameterDefinitionsPanelViewModel->FindSubscribedParameterDefinitionsById(ActivatedCategory.ParameterDefinitionsUniqueId);
278 Если (FoundLibraryForCategory == nullptr)
280   Вызывает ensureMsgf(false, TEXT("Tried to activate category but failed to find parameter definitions associated with category by Guid!"))
281   Завершает вызов без значения
284 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(const_cast<UNiagaraParameterDefinitions*>(FoundLibraryForCategory), EToolkitMode::Standalone)
```

<a id="sym-393903"></a>

## SNiagaraParameterDefinitionsPanel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 287 · function

```
void SNiagaraParameterDefinitionsPanel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

Передаёт управление ParameterDefinitionsPanelViewModel->AddParameterDefinitions с аргументами NewParameterDefinitions. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает ParameterDefinitionsPanelViewModel->AddParameterDefinitions(NewParameterDefinitions)
```

<a id="sym-393904"></a>

## SNiagaraParameterDefinitionsPanel::CreateAddLibraryButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 292 · function

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::CreateAddLibraryButton()
```

AST · строки 292–319

```
294 Объявляет — const bool bButtonEnabled = GetAvailableParameterDefinitionsAssetsToAdd().Num() > 0;
296 Объявляет — TSharedPtr<SComboButton> Button;
297 Операция — SAssignNew(AddParameterDefinitionsButton, SComboButton) .IsEnabled(bButtonEnabled) //@todo(ng) tooltip you cannot add parameter libraries if there are none valid .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnGetMenuContent(this, &SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .HasDownArrow(false) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] ]
318 Возвращает AddParameterDefinitionsButton.ToSharedRef()
```

<a id="sym-393905"></a>

## SNiagaraParameterDefinitionsPanel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 321 · function

```
void SNiagaraParameterDefinitionsPanel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory CategoryToRemove) const
```

Передаёт управление ParameterDefinitionsPanelViewModel->RemoveParameterDefinitions с аргументами CategoryToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает ParameterDefinitionsPanelViewModel->RemoveParameterDefinitions(CategoryToRemove)
```

<a id="sym-393906"></a>

## SNiagaraParameterDefinitionsPanel::SetAllParametersToSynchronizeWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 326 · function

```
void SNiagaraParameterDefinitionsPanel::SetAllParametersToSynchronizeWithParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory CategoryToSync) const
```

Передаёт управление ParameterDefinitionsPanelViewModel->SubscribeAllParametersToDefinitions с аргументами CategoryToSync. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает ParameterDefinitionsPanelViewModel->SubscribeAllParametersToDefinitions(CategoryToSync)
```

<a id="sym-393907"></a>

## SNiagaraParameterDefinitionsPanel::GetAvailableParameterDefinitionsAssetsToAdd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 331 · function

```
const TArray<UNiagaraParameterDefinitions * > SNiagaraParameterDefinitionsPanel::GetAvailableParameterDefinitionsAssetsToAdd() const
```

AST · строки 331–335

```
333 Объявляет — const bool bSkipSubscribed = true;
334 Возвращает ParameterDefinitionsPanelViewModel->GetAvailableParameterDefinitionsAssets(bSkipSubscribed)
```

<a id="sym-393908"></a>

## SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 337 · function

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu()
```

AST · строки 337–354

```
340 Объявляет — auto MakeWidgetForParameterDefinitions = [](const UNiagaraParameterDefinitions* ParameterDefinitions)->TSharedRef<SWidget> { return SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterName.TypeText") .Text(FText::FromString(*ParameterDefinitions->GetName())); };
346 Объявляет — FMenuBuilder MenuBuilder = FMenuBuilder(true, nullptr);
347 Перебор — for(UNiagaraParameterDefinitions* ParameterDefinitions : GetAvailableParameterDefinitionsAssetsToAdd())
349   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateSP(this, &SNiagaraParameterDefinitionsPanel::AddParameterDefinitions, ParameterDefinitions));
350   Объявляет — TSharedRef<SWidget> Widget = MakeWidgetForParameterDefinitions(ParameterDefinitions);
351   Вызывает MenuBuilder.AddMenuEntry(Action, Widget)
353 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393909"></a>

## SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu::__anon4116f0220302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 340 · function

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu::__anon4116f0220302(const UNiagaraParameterDefinitions* ParameterDefinitions)
```

Лямбда AST · строки 340–344

```
340 Захват лямбды — []
341 Возвращает SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterName.TypeText") .Text(FText::FromString(*ParameterDefinitions->GetName()))
```

<a id="sym-393910"></a>

## SNiagaraParameterDefinitionsPanel::GetCategoryBackgroundImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.cpp, строка 356 · function

```
const FSlateBrush * SNiagaraParameterDefinitionsPanel::GetCategoryBackgroundImage(bool bIsCategoryHovered,bool bIsCategoryExpanded) const
```

AST · строки 356–366

```
358 Если (bIsCategoryHovered)
360   Возвращает bIsCategoryExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
362 Иначе
364   Возвращает bIsCategoryExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-393911"></a>

## FNiagaraParameterDefinitionsPanelCommands::FNiagaraParameterDefinitionsPanelCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 24 · function

```
FNiagaraParameterDefinitionsPanelCommands::FNiagaraParameterDefinitionsPanelCommands()
```

AST · строки 24–27

```
25 Инициализирует — : TCommands<FNiagaraParameterDefinitionsPanelCommands>(TEXT("NiagaraParameterDefinitionsPanelCommands"), NSLOCTEXT("Contexts", "NiagaraParameterDefinitionsPanel", "NiagaraParameterDefinitionsPanel"), NAME_None, FAppStyle::GetAppStyleSetName())
26 Пустое тело функции.
```

<a id="sym-393912"></a>

## FNiagaraParameterDefinitionsPanelCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 33 · prototype

```
void FNiagaraParameterDefinitionsPanelCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands
```

<a id="sym-393913"></a>

## SNiagaraParameterDefinitionsPanel::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 40 · function

```
SNiagaraParameterDefinitionsPanel::SLATE_BEGIN_ARGS(SNiagaraParameterDefinitionsPanel)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-393914"></a>

## SNiagaraParameterDefinitionsPanel::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 42 · prototype

```
SNiagaraParameterDefinitionsPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393915"></a>

## SNiagaraParameterDefinitionsPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 46 · prototype

```
void SNiagaraParameterDefinitionsPanel::Construct(const FArguments & InArgs,const TSharedPtr<INiagaraParameterDefinitionsPanelViewModel> & InParameterDefinitionsPanelViewModel,const TSharedPtr<FUICommandList> & InToolkitCommands)
```

[Разбор связанной реализации](symbols-0394.md#sym-393885)

<a id="sym-393916"></a>

## SNiagaraParameterDefinitionsPanel::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 49 · prototype

```
TArray<FNiagaraParameterDefinitionsPanelCategory> SNiagaraParameterDefinitionsPanel::OnGetCategoriesForItem(const FNiagaraParameterDefinitionsPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393886)

Комментарий исходника

```
~ Begin SItemSelector
```

<a id="sym-393917"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 50 · prototype

```
bool SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForEquality(const FNiagaraParameterDefinitionsPanelCategory & CategoryA,const FNiagaraParameterDefinitionsPanelCategory & CategoryB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393887)

<a id="sym-393918"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 51 · prototype

```
bool SNiagaraParameterDefinitionsPanel::OnCompareCategoriesForSorting(const FNiagaraParameterDefinitionsPanelCategory & CategoryA,const FNiagaraParameterDefinitionsPanelCategory & CategoryB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393888)

<a id="sym-393919"></a>

## SNiagaraParameterDefinitionsPanel::GetViewedParameterDefinitionsItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 52 · prototype

```
TArray<FNiagaraParameterDefinitionsPanelItem> SNiagaraParameterDefinitionsPanel::GetViewedParameterDefinitionsItems() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393889)

<a id="sym-393920"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 53 · prototype

```
bool SNiagaraParameterDefinitionsPanel::OnCompareItemsForEquality(const FNiagaraParameterDefinitionsPanelItem & ItemA,const FNiagaraParameterDefinitionsPanelItem & ItemB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393890)

<a id="sym-393921"></a>

## SNiagaraParameterDefinitionsPanel::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 54 · prototype

```
bool SNiagaraParameterDefinitionsPanel::OnCompareItemsForSorting(const FNiagaraParameterDefinitionsPanelItem & ItemA,const FNiagaraParameterDefinitionsPanelItem & ItemB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393891)

<a id="sym-393922"></a>

## SNiagaraParameterDefinitionsPanel::OnDoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 55 · prototype

```
bool SNiagaraParameterDefinitionsPanel::OnDoesItemMatchFilterText(const FText & FilterText,const FNiagaraParameterDefinitionsPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393892)

<a id="sym-393923"></a>

## SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 56 · prototype

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForCategory(const FNiagaraParameterDefinitionsPanelCategory & Category)
```

[Разбор связанной реализации](symbols-0394.md#sym-393893)

<a id="sym-393924"></a>

## SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 57 · prototype

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::OnGenerateWidgetForItem(const FNiagaraParameterDefinitionsPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393894)

<a id="sym-393925"></a>

## SNiagaraParameterDefinitionsPanel::OnContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 58 · prototype

```
TSharedPtr<SWidget> SNiagaraParameterDefinitionsPanel::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0394.md#sym-393895)

<a id="sym-393926"></a>

## SNiagaraParameterDefinitionsPanel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 59 · prototype

```
const TArray<FNiagaraParameterDefinitionsPanelCategory> SNiagaraParameterDefinitionsPanel::GetDefaultCategories() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393901)

<a id="sym-393927"></a>

## SNiagaraParameterDefinitionsPanel::OnCategoryActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 60 · prototype

```
void SNiagaraParameterDefinitionsPanel::OnCategoryActivated(const FNiagaraParameterDefinitionsPanelCategory & ActivatedCategory) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393902)

<a id="sym-393928"></a>

## SNiagaraParameterDefinitionsPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 63 · prototype

```
void SNiagaraParameterDefinitionsPanel::Refresh(bool bExpandCategories)
```

[Разбор связанной реализации](symbols-0394.md#sym-393900)

<a id="sym-393929"></a>

## SNiagaraParameterDefinitionsPanel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 64 · prototype

```
void SNiagaraParameterDefinitionsPanel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393903)

<a id="sym-393930"></a>

## SNiagaraParameterDefinitionsPanel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 65 · prototype

```
void SNiagaraParameterDefinitionsPanel::OnParameterItemSelected(const FNiagaraParameterDefinitionsPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393898)

<a id="sym-393931"></a>

## SNiagaraParameterDefinitionsPanel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 66 · prototype

```
FReply SNiagaraParameterDefinitionsPanel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393899)

<a id="sym-393932"></a>

## SNiagaraParameterDefinitionsPanel::CreateAddLibraryButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 69 · prototype

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::CreateAddLibraryButton()
```

[Разбор связанной реализации](symbols-0394.md#sym-393904)

<a id="sym-393933"></a>

## SNiagaraParameterDefinitionsPanel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 70 · prototype

```
void SNiagaraParameterDefinitionsPanel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory CategoryToRemove) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393905)

<a id="sym-393934"></a>

## SNiagaraParameterDefinitionsPanel::SetAllParametersToSynchronizeWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 71 · prototype

```
void SNiagaraParameterDefinitionsPanel::SetAllParametersToSynchronizeWithParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory CategoryToSync) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393906)

<a id="sym-393935"></a>

## SNiagaraParameterDefinitionsPanel::GetAvailableParameterDefinitionsAssetsToAdd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 72 · prototype

```
const TArray<UNiagaraParameterDefinitions * > SNiagaraParameterDefinitionsPanel::GetAvailableParameterDefinitionsAssetsToAdd() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393907)

<a id="sym-393936"></a>

## SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 73 · prototype

```
TSharedRef<SWidget> SNiagaraParameterDefinitionsPanel::CreateAddLibraryMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393908)

<a id="sym-393937"></a>

## SNiagaraParameterDefinitionsPanel::GetCategoryBackgroundImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterDefinitionsPanel.h, строка 74 · prototype

```
const FSlateBrush * SNiagaraParameterDefinitionsPanel::GetCategoryBackgroundImage(bool bIsCategoryHovered,bool bIsCategoryExpanded) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393910)

<a id="sym-393938"></a>

## SNiagaraParameterPanel::~SNiagaraParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 33 · function

```
SNiagaraParameterPanel::~SNiagaraParameterPanel()
```

AST · строки 33–46

```
35 Вызывает ParameterPanelViewModel->GetOnRequestRefreshDelegate().Unbind()
36 Вызывает ParameterPanelViewModel->GetOnRequestRefreshNextTickDelegate().Unbind()
37 Вызывает ParameterPanelViewModel->GetOnSelectParameterItemByNameDelegate().Unbind()
38 Вызывает ParameterPanelViewModel->GetOnNotifyParameterPendingRenameDelegate().Unbind()
39 Вызывает ParameterPanelViewModel->GetOnNotifyParameterPendingNamespaceModifierRenameDelegate().Unbind()
40 Вызывает ParameterPanelViewModel->GetParametersWithNamespaceModifierRenamePendingDelegate().Unbind()
43 Вызывает ToolkitCommands->UnmapAction(FNiagaraParameterPanelCommands::Get().DeleteItem)
44 Вызывает ToolkitCommands->UnmapAction(FGenericCommands::Get().Rename)
45 Вызывает ToolkitCommands->UnmapAction(FGenericCommands::Get().Copy)
```

<a id="sym-393939"></a>

## FNiagaraParameterPanelCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 48 · function

```
void FNiagaraParameterPanelCommands::RegisterCommands()
```

AST · строки 48–51

```
50 Вызывает UI_COMMAND(DeleteItem, "Delete", "Delete this parameter", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
```

<a id="sym-393940"></a>

## SNiagaraParameterPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 53 · function

```
void SNiagaraParameterPanel::Construct(const FArguments & InArgs,const TSharedPtr<INiagaraParameterPanelViewModel> & InParameterPanelViewModel,const TSharedPtr<FUICommandList> & InToolkitCommands)
```

AST · строки 53–151

```
55 Записывает в bShowParameterSynchronizingWithLibraryIcon значение InArgs._ShowParameterSynchronizingWithLibraryIcon
56 Записывает в bShowParameterSynchronizingWithLibraryIconExternallyReferenced значение InArgs._ShowParameterSynchronizingWithLibraryIconExternallyReferenced
57 Записывает в bShowParameterReferenceCounter значение InArgs._ShowParameterReferenceCounter
59 Записывает в ParameterPanelViewModel значение InParameterPanelViewModel
60 Записывает в ToolkitCommands значение InToolkitCommands
61 Записывает в bPendingRefresh значение false
62 Записывает в bParameterItemsPendingChange значение false
63 Записывает в ParametersWithNamespaceModifierRenamePending значение MakeShared<TArray<FName>>()
65 Вызывает ParameterPanelViewModel->GetOnRequestRefreshDelegate().BindSP(this, &SNiagaraParameterPanel::Refresh)
66 Вызывает ParameterPanelViewModel->GetOnRequestRefreshNextTickDelegate().BindSP(this, &SNiagaraParameterPanel::RefreshNextTick)
67 Вызывает ParameterPanelViewModel->GetOnExternalSelectionChangedDelegate().AddSP(this, &SNiagaraParameterPanel::HandleExternalSelectionChanged)
68 Вызывает ParameterPanelViewModel->GetOnSelectParameterItemByNameDelegate().BindSP(this, &SNiagaraParameterPanel::SelectParameterItemByName)
69 Вызывает ParameterPanelViewModel->GetOnNotifyParameterPendingRenameDelegate().BindSP(this, &SNiagaraParameterPanel::AddParameterPendingRename)
70 Вызывает ParameterPanelViewModel->GetOnNotifyParameterPendingNamespaceModifierRenameDelegate().BindSP(this, &SNiagaraParameterPanel::AddParameterPendingNamespaceModifierRename)
71 Вызывает ParameterPanelViewModel->GetParametersWithNamespaceModifierRenamePendingDelegate().BindSP(this, &SNiagaraParameterPanel::GetParametersWithNamespaceModifierRenamePending)
73 Если (ParameterPanelViewModel->UsesCategoryFilteringForInitialExpansion())
75   Вызывает FilterCategoryExpandedDelegate.BindRaw(ParameterPanelViewModel.Get(), &INiagaraImmutableParameterPanelViewModel::IsCategoryExpandedByDefault)
78 Операция — SAssignNew(ItemSelector, SNiagaraParameterPanelSelector) .PreserveSelectionOnRefresh(true) .PreserveExpansionOnRefresh(true) .DefaultCategories(GetDefaultCategories()) .Items(ParameterPanelViewModel->GetViewedParameterItems()) .OnGetCategoriesForItem(this, &SNiagaraParameterPanel::OnGetCategoriesForItem) .OnCompareCategoriesForEquality(this, &SNiagaraParameterPanel::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraParameterPanel::OnCompareCategoriesForSorting) .OnCompareItemsForEquality(this, &SNiagaraParameterPanel::OnCompareItemsForEquality) .OnCompareItemsForSorting(this, &SNiagaraParameterPanel::OnCompareItemsForSorting) .OnDoesItemMatchFilterText(this, &SNiagaraParameterPanel::OnDoesItemMatchFilterText) .OnGenerateWidgetForCategory(this, &SNiagaraParameterPanel::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraParameterPanel::OnGenerateWidgetForItem) .OnContextMenuOpening(this, &SNiagaraParameterPanel::OnContextMenuOpening) .OnItemSelected(this, &SNiagaraParameterPanel::OnParameterItemSelected) .OnItemsDragged(this, &SNiagaraParameterPanel::OnParameterItemsDragged) .OnItemActivated(this, &SNiagaraParameterPanel::OnParameterItemActived) .AllowMultiselect(ParameterPanelViewModel->GetAllowMultiSelect()) .ClearSelectionOnClick(true) .CategoryRowStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Parameters.TableRow") .OnGetCategoryBackgroundImage(this, &SNiagaraParameterPanel::GetCategoryBackgroundImage) .OnGetCategoryExpandedInitially(FilterCategoryExpandedDelegate) .CategoryBorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .CategoryChildSlotPadding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .CategoryBorderBackgroundPadding(FMargin(0.0f, 3.0f)) .OnGetKeyForItem(this, &SNiagaraParameterPanel::OnGetKeyForItem) .OnGetKeyForCategory(this, &SNiagaraParameterPanel::OnGetKeyForCategory) .OnCategoryExpansionChanged(this, &SNiagaraParameterPanel::OnCategoryExpansionChanged) .ExpandInitially(false) .SearchBoxAdjacentContent() [ InArgs._SearchAdjacentWidget.Widget ]
113 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4, 2) [ SAssignNew(SectionSelectorBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4, 4)) ] + SVerticalBox::Slot() .Padding(0, 2) [ // Drop target SNew(SDropTarget) .OnDropped(this, &SNiagaraParameterPanel::HandleDragDropOperation) .OnAllowDrop(this, &SNiagaraParameterPanel::GetCanHandleDragDropOperation) .Content() [ ItemSelector.ToSharedRef() ] ] ]
139 Вызывает FNiagaraParameterPanelCommands::Register()
140 Вызывает ToolkitCommands->MapAction(FNiagaraParameterPanelCommands::Get().DeleteItem, FExecuteAction::CreateSP(this, &SNiagaraParameterPanel::DeleteSelectedItems), FCanExecuteAction::CreateSP(this, &SNiagaraParameterPanel::CanDeleteSelectedItems))
143 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SNiagaraParameterPanel::RequestRenameSelectedItem), FCanExecuteAction::CreateSP(this, &SNiagaraParameterPanel::CanRequestRenameSelectedItem))
146 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SNiagaraParameterPanel::CopyParameterReference), FCanExecuteAction::CreateSP(this, &SNiagaraParameterPanel::CanCopyParameterReference))
150 Вызывает ConstructSectionButtons()
```

<a id="sym-393941"></a>

## SNiagaraParameterPanel::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 154 · function

```
void SNiagaraParameterPanel::ConstructSectionButtons()
```

AST · строки 154–176

```
156 Вызывает SectionSelectorBox->ClearChildren()
158 Вызывает SectionSelectorBox->SetVisibility(ParameterPanelViewModel->GetShowSections() ? EVisibility::Visible : EVisibility::Collapsed)
159 Перебор — for (const INiagaraParameterPanelViewModel::FSectionDesc& Section : ParameterPanelViewModel->GetSections())
161   Операция — SectionSelectorBox->AddSlot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SNiagaraParameterPanel::OnSectionChecked, Section.DisplayName) .IsChecked(this, &SNiagaraParameterPanel::GetSectionCheckState, Section.DisplayName) .IsEnabled(this, &SNiagaraParameterPanel::GetSectionEnabled, Section.DisplayName) .ToolTipText(Section.Description) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Section.DisplayName) ] ]
```

<a id="sym-393942"></a>

## SNiagaraParameterPanel::GetSectionCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 178 · function

```
ECheckBoxState SNiagaraParameterPanel::GetSectionCheckState(FText Section) const
```

AST · строки 178–181

```
180 Возвращает Section.IdenticalTo(ParameterPanelViewModel->GetActiveSection()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-393943"></a>

## SNiagaraParameterPanel::GetSectionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 184 · function

```
bool SNiagaraParameterPanel::GetSectionEnabled(FText Section) const
```

Возвращает результат ParameterPanelViewModel->GetSectionEnabled с аргументами Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает ParameterPanelViewModel->GetSectionEnabled(Section)
```

<a id="sym-393944"></a>

## SNiagaraParameterPanel::OnSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 190 · function

```
void SNiagaraParameterPanel::OnSectionChecked(ECheckBoxState CheckState,FText Section)
```

AST · строки 190–197

```
192 Если (CheckState == ECheckBoxState::Checked)
194   Вызывает ParameterPanelViewModel->SetActiveSection(Section)
195   Вызывает Refresh()
```

<a id="sym-393945"></a>

## SNiagaraParameterPanel::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 199 · function

```
TArray<FNiagaraParameterPanelCategory> SNiagaraParameterPanel::OnGetCategoriesForItem(const FNiagaraParameterPanelItem & Item)
```

AST · строки 199–202

```
201 Возвращает {Item.NamespaceMetaData}
```

<a id="sym-393946"></a>

## SNiagaraParameterPanel::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 204 · function

```
bool SNiagaraParameterPanel::OnCompareCategoriesForEquality(const FNiagaraParameterPanelCategory & CategoryA,const FNiagaraParameterPanelCategory & CategoryB) const
```

Результат определяет оператор == для левого операнда CategoryA.NamespaceMetaData и правого операнда CategoryB.NamespaceMetaData.

AST · строки 204–207

```
206 Возвращает CategoryA.NamespaceMetaData == CategoryB.NamespaceMetaData
```

<a id="sym-393947"></a>

## SNiagaraParameterPanel::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 209 · function

```
bool SNiagaraParameterPanel::OnCompareCategoriesForSorting(const FNiagaraParameterPanelCategory & CategoryA,const FNiagaraParameterPanelCategory & CategoryB) const
```

Результат определяет оператор < для левого операнда CategoryA.NamespaceMetaData.SortId и правого операнда CategoryB.NamespaceMetaData.SortId.

AST · строки 209–212

```
211 Возвращает CategoryA.NamespaceMetaData.SortId < CategoryB.NamespaceMetaData.SortId
```

<a id="sym-393948"></a>

## SNiagaraParameterPanel::OnGetKeyForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 214 · function

```
const FGuid & SNiagaraParameterPanel::OnGetKeyForCategory(const FNiagaraParameterPanelCategory & Category) const
```

Возвращает результат Category.NamespaceMetaData.GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает Category.NamespaceMetaData.GetGuid()
```

<a id="sym-393949"></a>

## SNiagaraParameterPanel::OnCategoryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 219 · function

```
void SNiagaraParameterPanel::OnCategoryExpansionChanged(const FNiagaraParameterPanelCategory & Category,bool bIsExpanded)
```

Передаёт управление ParameterPanelViewModel->UpdateCategoryExpansionState с аргументами Category, bIsExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает ParameterPanelViewModel->UpdateCategoryExpansionState(Category, bIsExpanded)
```

<a id="sym-393950"></a>

## SNiagaraParameterPanel::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 224 · function

```
bool SNiagaraParameterPanel::OnCompareItemsForEquality(const FNiagaraParameterPanelItem & ItemA,const FNiagaraParameterPanelItem & ItemB) const
```

AST · строки 224–227

```
226 Возвращает ItemA.GetVariable() == ItemB.GetVariable()
```

<a id="sym-393951"></a>

## SNiagaraParameterPanel::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 229 · function

```
bool SNiagaraParameterPanel::OnCompareItemsForSorting(const FNiagaraParameterPanelItem & ItemA,const FNiagaraParameterPanelItem & ItemB) const
```

AST · строки 229–232

```
231 Возвращает ItemA.GetVariable().GetName().LexicalLess(ItemB.GetVariable().GetName())
```

<a id="sym-393952"></a>

## SNiagaraParameterPanel::OnGetKeyForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 234 · function

```
const FNiagaraVariableBase & SNiagaraParameterPanel::OnGetKeyForItem(const FNiagaraParameterPanelItem & Item) const
```

Возвращает результат Item.GetVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает Item.GetVariable()
```

<a id="sym-393953"></a>

## SNiagaraParameterPanel::OnDoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 239 · function

```
bool SNiagaraParameterPanel::OnDoesItemMatchFilterText(const FText & FilterText,const FNiagaraParameterPanelItem & Item)
```

AST · строки 239–242

```
241 Возвращает Item.GetVariable().GetName().ToString().Contains(FilterText.ToString())
```

<a id="sym-393954"></a>

## SNiagaraParameterPanel::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 244 · function

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGenerateWidgetForCategory(const FNiagaraParameterPanelCategory & Category)
```

AST · строки 244–276

```
246 Объявляет — const FText& CategoryText = Category.NamespaceMetaData.DisplayNameLong.IsEmptyOrWhitespace() == false ? Category.NamespaceMetaData.DisplayNameLong : Category.NamespaceMetaData.DisplayName;
248 Объявляет — TSharedRef<SHorizontalBox> ParameterPanelCategoryHorizontalBox = SNew(SHorizontalBox);
250 Операция — ParameterPanelCategoryHorizontalBox->AddSlot() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SRichTextBlock) .Text(CategoryText) .ToolTip(SNew(SToolTip).Text(Category.NamespaceMetaData.Description)) .DecoratorStyleSet(&FNiagaraEditorStyle::Get()) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Parameters.HeaderText") ]
262 Если (GetCanAddParametersToCategory(Category))
264   Объявляет — FText AddNewText = LOCTEXT("AddNewParameter", "Add Parameter");
265   Объявляет — FName MetaDataTag = TEXT("AddNewParameter");
267   Операция — ParameterPanelCategoryHorizontalBox->AddSlot() .AutoWidth() .Padding(0.0f, 4.0f, 3.0f, 4.0f) [ CreateAddToCategoryButton(Category, AddNewText, MetaDataTag) ]
275 Возвращает ParameterPanelCategoryHorizontalBox
```

<a id="sym-393955"></a>

## SNiagaraParameterPanel::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 278 · function

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGenerateWidgetForItem(const FNiagaraParameterPanelItem & Item)
```

AST · строки 278–534

```
281 Объявляет — FText IconToolTip = Item.ScriptVariable->Variable.GetType().GetNameText();
282 Объявляет — FSlateBrush const* IconBrush = Item.GetVariable().GetType().IsStatic() ? FNiagaraEditorStyle::Get().GetBrush(TEXT("NiagaraEditor.StaticIcon")) : FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"));
283 Объявляет — const FLinearColor TypeColor = UEdGraphSchema_Niagara::GetTypeColor(Item.GetVariable().GetType());
284 Объявляет — FSlateColor IconColor = FSlateColor(TypeColor);
285 Объявляет — FString IconDocLink, IconDocExcerpt;
286 Объявляет — FSlateBrush const* SecondaryIconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
287 Объявляет — FSlateColor SecondaryIconColor = IconColor;
288 Объявляет — TSharedRef<SWidget> IconWidget = SNew(SScaleBox) [ SNew(SNiagaraIconWidget) .IconToolTip(IconToolTip) .IconBrush(IconBrush) .IconColor(IconColor) .DocLink(IconDocLink) .DocExcerpt(IconDocExcerpt) .SecondaryIconBrush(SecondaryIconBrush) .SecondaryIconColor(SecondaryIconColor) ];
301 Объявляет — bool bItemReadOnly = Item.NamespaceMetaData.IsValid() == false || Item.NamespaceMetaData.Options.Contains(ENiagaraNamespaceMetadataOptions::PreventEditingName) || Item.bExternallyReferenced;
303 Объявляет — TSharedPtr<SHorizontalBox> ParameterNameTextBlockDecorator = SNew(SHorizontalBox);
304 Если ( bShowParameterSynchronizingWithLibraryIcon && (bShowParameterSynchronizingWithLibraryIconExternallyReferenced || !Item.bExternallyReferenced) )
306   Если (Item.ScriptVariable->GetIsSubscribedToParameterDefinitions())
308     Если (Item.ScriptVariable->GetIsOverridingParameterDefinitionsDefaultValue())
310       Операция — ParameterNameTextBlockDecorator->AddSlot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Share_Alt) .ToolTipText(LOCTEXT("ParameterDefinitionDefaultValueOverridingToolTip", "Parameter is overriding the linked Parameter Definition default value.")) ] ]
324     Операция — ParameterNameTextBlockDecorator->AddSlot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Book) .ToolTipText(LOCTEXT("ParameterDefinitionSubscribedToolTip", "Parameter is linked to a Parameter Definition.")) ] ]
337   Иначе
337     Если ( Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingOneDefinition || Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingMoreThanOneDefinition || Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingDefinitionNameButNotType)
342       Объявляет — FText LinkedParameterToolTipText;
343       Если (Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingOneDefinition)
345         Записывает в LinkedParameterToolTipText значение LOCTEXT("ParameterDefinitionMatchToolTip", "Parameter has the same name and type as a Parameter Definition, but is not linked to the Parameter Definition.")
347       Иначе
347         Если (Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingMoreThanOneDefinition)
349           Записывает в LinkedParameterToolTipText значение LOCTEXT("ParameterDefinitionMultipleMatchToolTip", "Parameter has the same name and type as multiple Parameter Definitions.")
351         Иначе
351           Если (Item.DefinitionMatchState == EParameterDefinitionMatchState::MatchingDefinitionNameButNotType)
353             Записывает в LinkedParameterToolTipText значение LOCTEXT("ParameterDefinitionMultipleNameAliasToolTip", "Parameter has the same name but not the same type as a Parameter Definition.")
355           Иначе
357             Вызывает ensureMsgf(false, TEXT("Encountered unexepcted definition match state when getting tooltip for linked parameter icon!"))
360       Операция — ParameterNameTextBlockDecorator->AddSlot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Book) .ColorAndOpacity(FLinearColor::Red) .ToolTipText(LinkedParameterToolTipText) .ShadowOffset(FVector2D(1, 1)) ] ]
377 Если (Item.bExternallyReferenced)
379   Операция — ParameterNameTextBlockDecorator->AddSlot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Lock) .ToolTipText(LOCTEXT("LockedToolTip", "This parameter is used in a referenced external graph and can't be edited directly.")) ] ]
392 Если (Item.bSourcedFromCustomStackContext)
394   Операция — ParameterNameTextBlockDecorator->AddSlot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Database) .ToolTipText(LOCTEXT("DataInterfaceSourceToolTip", "This parameter is a child variable of an existing Data Interface, meant to be used in Simulation Stage based stacks where the parent Data Interface is the Iteration Source.")) ] ]
410 Объявляет — TSharedPtr<SNiagaraParameterNameTextBlock> ParameterNameTextBlock = SNew(SNiagaraParameterNameTextBlock) .ParameterText(FText::FromName(Item.GetVariable().GetName())) .HighlightText(ItemSelector.ToSharedRef(), &SNiagaraParameterPanelSelector::GetFilterTextNoRef) .ToolTipText_Lambda([Item] { return Item.ScriptVariable->Metadata.Description; }) .OnTextCommitted(this, &SNiagaraParameterPanel::OnParameterNameTextCommitted, Item) .OnVerifyTextChanged(this, &SNiagaraParameterPanel::OnParameterNameTextVerifyChanged, Item) .IsSelected(ItemSelector.ToSharedRef(), &SNiagaraParameterPanelSelector::IsItemSelected, Item) .IsReadOnly(bItemReadOnly);
423 Вызывает Item.GetOnRequestRename().BindSP(ParameterNameTextBlock.ToSharedRef(), &SNiagaraParameterNameTextBlock::EnterEditingMode)
424 Вызывает Item.GetOnRequestRenameNamespaceModifier().BindSP(ParameterNameTextBlock.ToSharedRef(), &SNiagaraParameterNameTextBlock::EnterNamespaceModifierEditingMode)
427 Объявляет — TSharedPtr<SHorizontalBox> ItemWidgetHorizontalBox = SNew(SHorizontalBox);
429 Операция — ItemWidgetHorizontalBox->AddSlot() [ SNew(SHorizontalBox) // icon slot + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ IconWidget ] // name slot + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(5, 0) [ ParameterNameTextBlock.ToSharedRef() ] // name slot decorators + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ ParameterNameTextBlockDecorator.ToSharedRef() ] ]
458 Если (bShowParameterReferenceCounter)
460   Объявляет — TMap<FName, TArray<FNiagaraParameterReferencePath>> PathByParent;
461   Перебор — for (const FNiagaraParameterReferencePath& Path : Item.ReferencePaths)
463     Если (const UObject* SourceObject = Path.SourceObject.Get())
465       Объявляет — FName ParentName = SourceObject->GetFName();
466       Объявляет — const UNiagaraGraph* SourceGraph = Cast<const UNiagaraGraph>(SourceObject);
467       Если (SourceGraph && SourceGraph->GetOwningEmitter().Emitter)
469         Записывает в ParentName значение SourceGraph->GetOwningEmitter().Emitter.GetFName()
471       Вызывает PathByParent.FindOrAdd(ParentName).Add(Path)
475   Объявляет — FString DetailReferences;
476   Перебор — for (const TPair<FName, TArray<FNiagaraParameterReferencePath>>& Pair : PathByParent)
478     Обновляет DetailReferences операцией += с "\n" + Pair.Key.GetDisplayNameEntry()->GetPlainNameString() + ":\n"
479     Перебор — for (const FNiagaraParameterReferencePath& Path : Pair.Value)
481       Объявляет — FString Prefix = (Path.bRead && Path.bWrite) ? "R+W" : (Path.bRead ? "R" : "W");
482       Обновляет DetailReferences операцией += с FString("\t") + Prefix + ": " + Path.ModuleName.ToString() + "\n"
485   Объявляет — FText TooltipBaseText = LOCTEXT("ReferenceCountTooltip", "Shows the total number of references for this parameter across all selected emitters in the format 'Reads / Writes'.\nThis includes usages inside module scripts. If no emitter is selected then it only shows usages in the system script.");
486   Объявляет — FText FormattedTooltip = DetailReferences.IsEmpty() ? TooltipBaseText : FText::Format(LOCTEXT("DetailReferenceFmt", "{0}\nDetailed references:\n{1}"), TooltipBaseText, FText::FromString(DetailReferences));
488   Операция — ItemWidgetHorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ToolTipText(FormattedTooltip) .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Parameters.ReadColor")) .Text(FText::AsNumber(Item.ReadReferenceCount)) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(2, 0)) .Text(FText::FromString(TEXT("|"))) .Font(FCoreStyle::GetDefaultFontStyle(FName("Regular"), 10)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Parameters.WriteColor")) .Text(FText::AsNumber(Item.WriteReferenceCount)) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) ] ] ]
529 Возвращает SNew(SBox) .MinDesiredHeight(20.0f) [ ItemWidgetHorizontalBox.ToSharedRef() ]
```

<a id="sym-393956"></a>

## SNiagaraParameterPanel::OnGenerateWidgetForItem::__anon110fb5c60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 414 · function

```
SNiagaraParameterPanel::OnGenerateWidgetForItem::__anon110fb5c60102
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [Item]
415 Возвращает Item.ScriptVariable->Metadata.Description
```

<a id="sym-393957"></a>

## SNiagaraParameterPanel::OnContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 536 · function

```
TSharedPtr<SWidget> SNiagaraParameterPanel::OnContextMenuOpening()
```

AST · строки 536–540

```
538 Объявляет — const TArray<FNiagaraParameterPanelItem>& SelectedItems = ItemSelector->GetSelectedItems();
539 Возвращает ParameterPanelViewModel->CreateContextMenuForItems(SelectedItems, ToolkitCommands)
```

<a id="sym-393958"></a>

## SNiagaraParameterPanel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 542 · function

```
void SNiagaraParameterPanel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

Передаёт управление ParameterPanelViewModel->OnParameterItemSelected с аргументами SelectedItem, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает ParameterPanelViewModel->OnParameterItemSelected(SelectedItem, SelectInfo)
```

<a id="sym-393959"></a>

## SNiagaraParameterPanel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 547 · function

```
FReply SNiagaraParameterPanel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

Возвращает результат ParameterPanelViewModel->OnParameterItemsDragged с аргументами DraggedItems, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает ParameterPanelViewModel->OnParameterItemsDragged(DraggedItems, MouseEvent)
```

<a id="sym-393960"></a>

## SNiagaraParameterPanel::OnParameterItemActived

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 552 · function

```
void SNiagaraParameterPanel::OnParameterItemActived(const FNiagaraParameterPanelItem & ActivatedItem) const
```

Передаёт управление ParameterPanelViewModel->OnParameterItemActivated с аргументами ActivatedItem. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает ParameterPanelViewModel->OnParameterItemActivated(ActivatedItem)
```

<a id="sym-393961"></a>

## SNiagaraParameterPanel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 557 · function

```
const TArray<FNiagaraParameterPanelCategory> & SNiagaraParameterPanel::GetDefaultCategories() const
```

Возвращает результат ParameterPanelViewModel->GetDefaultCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 557–560

```
559 Возвращает ParameterPanelViewModel->GetDefaultCategories()
```

<a id="sym-393962"></a>

## SNiagaraParameterPanel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 562 · function

```
void SNiagaraParameterPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 562–578

```
564 Если (!ItemSelector->IsPendingRefresh())
566   Если (bPendingRefresh)
568     Записывает в bPendingRefresh значение false
569     Вызывает Refresh(bRunCategoryExpansionFilter)
570     Записывает в bRunCategoryExpansionFilter значение false
572   Иначе
572     Если (bParameterItemsPendingChange)
574       Записывает в bParameterItemsPendingChange значение false
575       Вызывает ProcessParameterItemsPendingChange()
```

<a id="sym-393963"></a>

## SNiagaraParameterPanel::HandleExternalSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 580 · function

```
void SNiagaraParameterPanel::HandleExternalSelectionChanged(const UObject * Obj)
```

AST · строки 580–590

```
582 Если (Obj && Obj->IsA< UNiagaraScriptVariable>())
584   Объявляет — const UNiagaraScriptVariable* Var = Cast< UNiagaraScriptVariable>(Obj);
585   Если (Var)
587     Вызывает SelectParameterItemByName(Var->Variable.GetName())
```

<a id="sym-393964"></a>

## SNiagaraParameterPanel::CreateAddToCategoryButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 592 · function

```
TSharedRef<SWidget> SNiagaraParameterPanel::CreateAddToCategoryButton(const FNiagaraParameterPanelCategory & Category,FText AddNewText,FName MetaDataTag)
```

AST · строки 592–619

```
594 Объявляет — TSharedPtr<SComboButton> Button;
595 Операция — SAssignNew(Button, SComboButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnGetMenuContent(this, &SNiagaraParameterPanel::OnGetParameterMenu, Category) .IsEnabled(this, &SNiagaraParameterPanel::GetCanAddParametersToCategory, Category) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .HasDownArrow(false) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] ]
617 Записывает в CategoryToButtonMap.FindOrAdd(Category.NamespaceMetaData, Button) значение Button
618 Возвращает Button.ToSharedRef()
```

<a id="sym-393965"></a>

## SNiagaraParameterPanel::OnGetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 621 · function

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGetParameterMenu(FNiagaraParameterPanelCategory Category)
```

AST · строки 621–629

```
623 Объявляет — FMenuAndSearchBoxWidgets MenuAndSearchBoxWidgets = ParameterPanelViewModel->GetParameterMenu(Category);
624 Если (MenuAndSearchBoxWidgets.MenuSearchBoxWidget.IsValid())
626   Вызывает CategoryToButtonMap.FindChecked(Category.NamespaceMetaData)->SetMenuContentWidgetToFocus(MenuAndSearchBoxWidgets.MenuSearchBoxWidget.ToSharedRef())
628 Возвращает MenuAndSearchBoxWidgets.MenuWidget.ToSharedRef()
```

<a id="sym-393966"></a>

## SNiagaraParameterPanel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 631 · function

```
bool SNiagaraParameterPanel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

Возвращает результат ParameterPanelViewModel->GetCanAddParametersToCategory с аргументами Category. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает ParameterPanelViewModel->GetCanAddParametersToCategory(Category)
```

<a id="sym-393967"></a>

## SNiagaraParameterPanel::DeleteSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 636 · function

```
void SNiagaraParameterPanel::DeleteSelectedItems() const
```

AST · строки 636–639

```
638 Вызывает ParameterPanelViewModel->DeleteParameters(ItemSelector->GetSelectedItems())
```

<a id="sym-393968"></a>

## SNiagaraParameterPanel::CanDeleteSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 641 · function

```
bool SNiagaraParameterPanel::CanDeleteSelectedItems() const
```

AST · строки 641–650

```
643 Объявляет — bool bCanDelete = true;
644 Объявляет — FText Unused;
645 Перебор — for (const FNiagaraParameterPanelItem& Item : ItemSelector->GetSelectedItems())
647   Обновляет bCanDelete операцией &= с ParameterPanelViewModel->GetCanDeleteParameterAndToolTip(Item, Unused)
649 Возвращает bCanDelete
```

<a id="sym-393969"></a>

## SNiagaraParameterPanel::RequestRenameSelectedItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 652 · function

```
void SNiagaraParameterPanel::RequestRenameSelectedItem() const
```

AST · строки 652–664

```
654 Если (CanRequestRenameSelectedItem() == false)
656   Завершает вызов без значения
659 Объявляет — TArray<FNiagaraParameterPanelItem> SelectedItems = ItemSelector->GetSelectedItems();
660 Если (SelectedItems.Num() == 1)
662   Вызывает SelectedItems[0].RequestRename()
```

<a id="sym-393970"></a>

## SNiagaraParameterPanel::CanRequestRenameSelectedItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 666 · function

```
bool SNiagaraParameterPanel::CanRequestRenameSelectedItem() const
```

AST · строки 666–677

```
668 Объявляет — const TArray<FNiagaraParameterPanelItem>& SelectedItems = ItemSelector->GetSelectedItems();
670 Если (SelectedItems.Num() == 1 && SelectedItems[0].GetOnRequestRename().IsBound())
672   Объявляет — FText Unused;
673   Объявляет — bool bCheckEmptyNameText = false;
674   Возвращает ParameterPanelViewModel->GetCanRenameParameterAndToolTip(SelectedItems[0], Unused, bCheckEmptyNameText, Unused)
676 Возвращает false
```

<a id="sym-393971"></a>

## SNiagaraParameterPanel::CopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 679 · function

```
void SNiagaraParameterPanel::CopyParameterReference() const
```

AST · строки 679–686

```
681 Объявляет — const TArray<FNiagaraParameterPanelItem>& SelectedItems = ItemSelector->GetSelectedItems();
682 Если (SelectedItems.Num() == 1)
684   Вызывает ParameterPanelViewModel->CopyParameterReference(SelectedItems[0])
```

<a id="sym-393972"></a>

## SNiagaraParameterPanel::CanCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 688 · function

```
bool SNiagaraParameterPanel::CanCopyParameterReference() const
```

AST · строки 688–697

```
690 Объявляет — const TArray<FNiagaraParameterPanelItem>& SelectedItems = ItemSelector->GetSelectedItems();
691 Если (SelectedItems.Num() == 1)
693   Объявляет — FText Unused;
694   Возвращает ParameterPanelViewModel->GetCanCopyParameterReferenceAndToolTip(SelectedItems[0], Unused)
696 Возвращает false
```

<a id="sym-393973"></a>

## SNiagaraParameterPanel::OnParameterNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 699 · function

```
void SNiagaraParameterPanel::OnParameterNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,const FNiagaraParameterPanelItem ItemToBeRenamed) const
```

AST · строки 699–702

```
701 Вызывает ParameterPanelViewModel->RenameParameter(ItemToBeRenamed, FName(*NewText.ToString()))
```

<a id="sym-393974"></a>

## SNiagaraParameterPanel::OnParameterNameTextVerifyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 704 · function

```
bool SNiagaraParameterPanel::OnParameterNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage,const FNiagaraParameterPanelItem ItemToBeRenamed) const
```

AST · строки 704–708

```
706 Объявляет — bool bCheckEmptyNameText = true;
707 Возвращает ParameterPanelViewModel->GetCanRenameParameterAndToolTip(ItemToBeRenamed, InNewText, bCheckEmptyNameText, OutErrorMessage)
```

<a id="sym-393975"></a>

## SNiagaraParameterPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 710 · function

```
void SNiagaraParameterPanel::Refresh(bool bInRunCategoryExpansionFilter)
```

AST · строки 710–717

```
712 Вызывает ItemSelector->RefreshItemsAndDefaultCategories(ParameterPanelViewModel->GetViewedParameterItems(), ParameterPanelViewModel->GetDefaultCategories())
713 Если (bInRunCategoryExpansionFilter && FilterCategoryExpandedDelegate.IsBound() && ParameterPanelViewModel->UsesCategoryFilteringForInitialExpansion())
715   Вызывает ItemSelector->ExpandTreeByFilter(FilterCategoryExpandedDelegate)
```

<a id="sym-393976"></a>

## SNiagaraParameterPanel::RefreshNextTick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 719 · function

```
void SNiagaraParameterPanel::RefreshNextTick(bool bInRunCategoryExpansionFilter)
```

AST · строки 719–728

```
721 Записывает в bPendingRefresh значение true
724 Если (!bRunCategoryExpansionFilter)
726   Записывает в bRunCategoryExpansionFilter значение bInRunCategoryExpansionFilter
```

<a id="sym-393977"></a>

## SNiagaraParameterPanel::SelectParameterItemByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 731 · function

```
void SNiagaraParameterPanel::SelectParameterItemByName(const FName ParameterName) const
```

AST · строки 731–744

```
733 Перебор — for (const FNiagaraParameterPanelItem& Item : ParameterPanelViewModel->GetCachedViewedParameterItems())
735   Если (Item.GetVariable().GetName() == ParameterName)
737     Объявляет — const TArray<FNiagaraParameterPanelItem> ItemsToSelect = { Item };
738     Вызывает ItemSelector->SetSelectedItems(ItemsToSelect, true)
739     Вызывает ItemSelector->RequestScrollIntoView(Item)
741     Завершает вызов без значения
```

<a id="sym-393978"></a>

## SNiagaraParameterPanel::AddParameterPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 746 · function

```
void SNiagaraParameterPanel::AddParameterPendingRename(const FName ParameterName)
```

AST · строки 746–751

```
748 Записывает в bParameterItemsPendingChange значение true
749 Вызывает SelectParameterItemByName(ParameterName)
750 Вызывает ParametersWithRenamePending.Add(ParameterName)
```

<a id="sym-393979"></a>

## SNiagaraParameterPanel::AddParameterPendingNamespaceModifierRename

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 753 · function

```
void SNiagaraParameterPanel::AddParameterPendingNamespaceModifierRename(const FName ParameterName)
```

AST · строки 753–758

```
755 Записывает в bParameterItemsPendingChange значение true
756 Вызывает SelectParameterItemByName(ParameterName)
757 Вызывает ParametersWithNamespaceModifierRenamePending->Add(ParameterName)
```

<a id="sym-393980"></a>

## SNiagaraParameterPanel::GetParametersWithNamespaceModifierRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 760 · function

```
TSharedPtr<TArray<FName>> SNiagaraParameterPanel::GetParametersWithNamespaceModifierRenamePending()
```

AST · строки 760–763

```
762 Возвращает ParametersWithNamespaceModifierRenamePending
```

<a id="sym-393981"></a>

## SNiagaraParameterPanel::ProcessParameterItemsPendingChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 765 · function

```
void SNiagaraParameterPanel::ProcessParameterItemsPendingChange()
```

AST · строки 765–797

```
767 Объявляет — auto FindItemByParameterName = [](const TArray<FNiagaraParameterPanelItem>& ItemsToSearch, const FName ParameterName)->const FNiagaraParameterPanelItem* { return ItemsToSearch.FindByPredicate([ParameterName](const FNiagaraParameterPanelItem& Item) {return Item.GetVariable().GetName() == ParameterName; }); };
771 Объявляет — const TArray<FNiagaraParameterPanelItem> SelectedItems = ItemSelector->GetSelectedItems();
772 Перебор — for (const FName PendingName : ParametersWithRenamePending)
774   Если (const FNiagaraParameterPanelItem* PendingItemPtr = FindItemByParameterName(SelectedItems, PendingName))
776     Объявляет — const FNiagaraParameterPanelItem& PendingItem = *PendingItemPtr;
777     Объявляет — const TArray<FNiagaraParameterPanelItem> ItemsToSelect = { PendingItem };
778     Вызывает ItemSelector->RequestScrollIntoView(PendingItem)
779     Вызывает PendingItemPtr->RequestRename()
783 Объявляет — const TArray<FName>& PendingNames = *ParametersWithNamespaceModifierRenamePending.Get();
784 Перебор — for (const FName PendingName : PendingNames)
786   Если (const FNiagaraParameterPanelItem* PendingItemPtr = FindItemByParameterName(SelectedItems, PendingName))
788     Объявляет — const FNiagaraParameterPanelItem& PendingItem = *PendingItemPtr;
789     Объявляет — const TArray<FNiagaraParameterPanelItem> ItemsToSelect = { PendingItem };
790     Вызывает ItemSelector->RequestScrollIntoView(PendingItem)
791     Вызывает PendingItemPtr->RequestRenameNamespaceModifier()
795 Вызывает ParametersWithRenamePending.Reset()
796 Вызывает ParametersWithNamespaceModifierRenamePending->Reset()
```

<a id="sym-393982"></a>

## SNiagaraParameterPanel::ProcessParameterItemsPendingChange::__anon110fb5c60202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 767 · function

```
const FNiagaraParameterPanelItem * SNiagaraParameterPanel::ProcessParameterItemsPendingChange::__anon110fb5c60202(const TArray<FNiagaraParameterPanelItem>& ItemsToSearch, const FName ParameterName)
```

Лямбда AST · строки 767–769

```
767 Захват лямбды — []
768 Возвращает ItemsToSearch.FindByPredicate([ParameterName](const FNiagaraParameterPanelItem& Item) {return Item.GetVariable().GetName() == ParameterName; })
```

<a id="sym-393983"></a>

## SNiagaraParameterPanel::ProcessParameterItemsPendingChange::__anon110fb5c60202::__anon110fb5c60302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 768 · function

```
SNiagaraParameterPanel::ProcessParameterItemsPendingChange::__anon110fb5c60202::__anon110fb5c60302(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [ParameterName]
768 Возвращает Item.GetVariable().GetName() == ParameterName
```

<a id="sym-393984"></a>

## SNiagaraParameterPanel::GetCategoryBackgroundImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 799 · function

```
const FSlateBrush * SNiagaraParameterPanel::GetCategoryBackgroundImage(bool bIsCategoryHovered,bool bIsCategoryExpanded) const
```

AST · строки 799–809

```
801 Если (bIsCategoryHovered)
803   Возвращает bIsCategoryExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
805 Иначе
807   Возвращает bIsCategoryExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-393985"></a>

## SNiagaraParameterPanel::GetViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 811 · function

```
TSharedRef<SWidget> SNiagaraParameterPanel::GetViewOptionsMenu()
```

AST · строки 811–840

```
813 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
815 Объявляет — auto ToggleShowAdvancedCategoriesActionLambda = [this]() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); Settings->SetDisplayAdvancedParameterPanelCategories(!Settings->GetDisplayAdvancedParameterPanelCategories()); // Force a refresh as the SItemSelector categories need to be regenerated. Refresh(); };
822 Объявляет — auto GetShowAdvancedCategoriesCheckStateActionLambda = []() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); return Settings->GetDisplayAdvancedParameterPanelCategories() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;; };
827 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowAdvancedCategoriesLabel", "Show Advanced Categories"), LOCTEXT("ShowAdvancedCategoriesToolTip", "Display advanced categories for the parameter panel."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleShowAdvancedCategoriesActionLambda), FCanExecuteAction(), FGetActionCheckState::CreateLambda(GetShowAdvancedCategoriesCheckStateActionLambda)), NAME_None, EUserInterfaceActionType::Check )
839 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-393986"></a>

## SNiagaraParameterPanel::GetViewOptionsMenu::__anon110fb5c60402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 815 · function

```
SNiagaraParameterPanel::GetViewOptionsMenu::__anon110fb5c60402()
```

Лямбда AST · строки 815–820

```
815 Захват лямбды — [this]
816 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
817 Вызывает Settings->SetDisplayAdvancedParameterPanelCategories(!Settings->GetDisplayAdvancedParameterPanelCategories())
819 Вызывает Refresh()
```

<a id="sym-393987"></a>

## SNiagaraParameterPanel::GetViewOptionsMenu::__anon110fb5c60502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 822 · function

```
SNiagaraParameterPanel::GetViewOptionsMenu::__anon110fb5c60502()
```

Лямбда AST · строки 822–825

```
822 Захват лямбды — []
823 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
824 Возвращает Settings->GetDisplayAdvancedParameterPanelCategories() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
824 Операция — ;
```

<a id="sym-393988"></a>

## SNiagaraParameterPanel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 842 · function

```
FReply SNiagaraParameterPanel::HandleDragDropOperation(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 842–851

```
844 Объявляет — TSharedPtr<FDragDropOperation> DragDropOperation = InDragDropEvent.GetOperation();
845 Если (DragDropOperation)
847   Возвращает ParameterPanelViewModel->HandleDragDropOperation(DragDropOperation)
850 Возвращает FReply::Unhandled()
```

<a id="sym-393989"></a>

## SNiagaraParameterPanel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 853 · function

```
bool SNiagaraParameterPanel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

Возвращает результат ParameterPanelViewModel->GetCanHandleDragDropOperation с аргументами DragDropOperation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает ParameterPanelViewModel->GetCanHandleDragDropOperation(DragDropOperation)
```

<a id="sym-393990"></a>

## SNiagaraParameterPanel::GetViewOptionsBorderBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanel.cpp, строка 858 · function

```
const FSlateBrush * SNiagaraParameterPanel::GetViewOptionsBorderBrush()
```

AST · строки 858–864

```
860 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
861 Возвращает Settings->GetDisplayAdvancedParameterPanelCategories() ? FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.DepressedHighlightedButtonBrush") : FAppStyle::GetBrush("NoBrush")
```

<a id="sym-393991"></a>

## SNiagaraParameterPanelPaletteItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanelPaletteItem.cpp, строка 10 · function

```
void SNiagaraParameterPanelPaletteItem::Construct(const FArguments & InArgs,TSharedRef<SWidget> ParameterNameViewWidget)
```

AST · строки 10–50

```
16 Объявляет — FTutorialMetaData TagMeta("PaletteItem");
18 Объявляет — const FLinearColor TypeColor = FLinearColor(1, 1, 1, 0);
19 Объявляет — FSlateBrush const* IconBrush = FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"));
20 Объявляет — FSlateBrush const* SecondaryBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
21 Объявляет — FSlateColor IconColor = FSlateColor(TypeColor);
22 Объявляет — FSlateColor SecondaryIconColor = IconColor;
23 Объявляет — FText IconToolTip = FText::GetEmpty();
24 Объявляет — FString IconDocLink, IconDocExcerpt;
25 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget(IconToolTip, IconBrush, IconColor, IconDocLink, IconDocExcerpt, SecondaryBrush, SecondaryIconColor);
26 Вызывает IconWidget->SetEnabled(true)
28 Объявляет — static const FName BoldFontName = FName("Bold");
29 Объявляет — static const FName ItalicFontName = FName("Italic");
30 Объявляет — const FName FontType = ItalicFontName;
31 Объявляет — FSlateFontInfo Font = FCoreStyle::GetDefaultFontStyle(FontType, 10);
34 Операция — ChildSlot [ SNew(SHorizontalBox) .AddMetaData<FTutorialMetaData>(TagMeta) //.ToolTipText(Action->GetTooltipDescription()) // icon slot +SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] +SHorizontalBox::Slot() [ ParameterNameViewWidget ] ]
```

<a id="sym-393992"></a>

## SNiagaraParameterPanelPaletteItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanelPaletteItem.h, строка 13 · function

```
SNiagaraParameterPanelPaletteItem::SLATE_BEGIN_ARGS(SNiagaraParameterPanelPaletteItem)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-393993"></a>

## SNiagaraParameterPanelPaletteItem::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanelPaletteItem.h, строка 15 · prototype

```
SNiagaraParameterPanelPaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-393994"></a>

## SNiagaraParameterPanelPaletteItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraParameterPanelPaletteItem.h, строка 17 · prototype

```
void SNiagaraParameterPanelPaletteItem::Construct(const FArguments & InArgs,TSharedRef<SWidget> ParameterNameViewWidget)
```

[Разбор связанной реализации](symbols-0394.md#sym-393991)

<a id="sym-393995"></a>

## SNiagaraPinTypeSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraPinTypeSelector.cpp, строка 14 · function

```
void SNiagaraPinTypeSelector::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPin)
```

AST · строки 14–33

```
16 Вызывает ensure(InGraphPin)
17 Записывает в Pin значение InGraphPin
19 Операция — ChildSlot [ SAssignNew(SelectorButton, SComboButton) .ContentPadding(0.f) .HasDownArrow(false) .ButtonStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Module.Pin.TypeSelector.Button") .ToolTipText(GetTooltipText()) .OnGetMenuContent(this, &SNiagaraPinTypeSelector::GetMenuContent) .ButtonContent() [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.Pin.TypeSelector")) ] ]
```

<a id="sym-393996"></a>

## SNiagaraPinTypeSelector::GetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraPinTypeSelector.cpp, строка 35 · function

```
TSharedRef<SWidget> SNiagaraPinTypeSelector::GetMenuContent()
```

AST · строки 35–47

```
37 Объявляет — TArray<TWeakObjectPtr<UNiagaraGraph>> Graphs;
38 Объявляет — UNiagaraNode* NiagaraNode = Cast<UNiagaraNode>(Pin->GetOwningNode());
39 Вызывает Graphs.Add(NiagaraNode->GetNiagaraGraph())
41 Объявляет — TSharedRef<SNiagaraChangePinTypeMenu> MenuWidget = SNew(SNiagaraChangePinTypeMenu) .PinToModify(Pin) .AutoExpandMenu(true);
45 Вызывает SelectorButton->SetMenuContentWidgetToFocus(MenuWidget->GetSearchBox())
46 Возвращает MenuWidget
```

<a id="sym-393997"></a>

## SNiagaraPinTypeSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraPinTypeSelector.cpp, строка 49 · function

```
FText SNiagaraPinTypeSelector::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "PinTypeSelectorTooltip", "Choose a different type for this pin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("PinTypeSelectorTooltip", "Choose a different type for this pin")
```

<a id="sym-393998"></a>

## FNiagaraScriptZoomLevelsContainer::FZoomLevelEntry::FZoomLevelEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 44 · function

```
FNiagaraScriptZoomLevelsContainer::FZoomLevelEntry::FZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 44–49

```
45 Инициализирует — : DisplayText(FText::Format(LOCTEXT("Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
48 Пустое тело функции.
```

<a id="sym-393999"></a>

## FNiagaraScriptZoomLevelsContainer::FNiagaraScriptZoomLevelsContainer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 57 · function

```
FNiagaraScriptZoomLevelsContainer::FNiagaraScriptZoomLevelsContainer()
```

AST · строки 57–80

```
59 Вызывает ZoomLevels.Reserve(20)
60 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.100f, FText::FromString(TEXT("-12")), EGraphRenderingLOD::LowestDetail))
61 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.125f, FText::FromString(TEXT("-11")), EGraphRenderingLOD::LowestDetail))
62 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.150f, FText::FromString(TEXT("-10")), EGraphRenderingLOD::LowestDetail))
63 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.175f, FText::FromString(TEXT("-9")), EGraphRenderingLOD::LowestDetail))
64 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.200f, FText::FromString(TEXT("-8")), EGraphRenderingLOD::LowestDetail))
65 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.225f, FText::FromString(TEXT("-7")), EGraphRenderingLOD::LowDetail))
66 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.250f, FText::FromString(TEXT("-6")), EGraphRenderingLOD::LowDetail))
67 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.375f, FText::FromString(TEXT("-5")), EGraphRenderingLOD::MediumDetail))
68 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.500f, FText::FromString(TEXT("-4")), EGraphRenderingLOD::MediumDetail))
69 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.675f, FText::FromString(TEXT("-3")), EGraphRenderingLOD::MediumDetail))
70 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.750f, FText::FromString(TEXT("-2")), EGraphRenderingLOD::DefaultDetail))
71 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.875f, FText::FromString(TEXT("-1")), EGraphRenderingLOD::DefaultDetail))
72 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.000f, FText::FromString(TEXT("1:1")), EGraphRenderingLOD::DefaultDetail))
73 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.250f, FText::FromString(TEXT("+1")), EGraphRenderingLOD::DefaultDetail))
74 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.375f, FText::FromString(TEXT("+2")), EGraphRenderingLOD::DefaultDetail))
75 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.500f, FText::FromString(TEXT("+3")), EGraphRenderingLOD::FullyZoomedIn))
76 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.675f, FText::FromString(TEXT("+4")), EGraphRenderingLOD::FullyZoomedIn))
77 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.750f, FText::FromString(TEXT("+5")), EGraphRenderingLOD::FullyZoomedIn))
78 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.875f, FText::FromString(TEXT("+6")), EGraphRenderingLOD::FullyZoomedIn))
79 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.000f, FText::FromString(TEXT("+7")), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-394000"></a>

## FNiagaraScriptZoomLevelsContainer::GetZoomAmount

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 82 · function

```
float FNiagaraScriptZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 82–86

```
84 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
85 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

