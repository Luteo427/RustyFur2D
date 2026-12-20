# Записи 61001–62000

[По модулям](README.md) · [Предыдущий том](symbols-0061.md) · [Следующий том](symbols-0063.md)

<a id="sym-61001"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 512 · function

```
EEaseCurveToolOperation UE::EaseCurveTool::FEaseCurveTool::GetToolOperation() const
```

AST · строки 512–515

```
514 Возвращает OperationMode
```

<a id="sym-61002"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 517 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetToolOperation(const EEaseCurveToolOperation InNewOperation)
```

Выполняет присваивание OperationMode из InNewOperation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 517–520

```
519 Записывает в OperationMode значение InNewOperation
```

<a id="sym-61003"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 522 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::IsToolOperation(const EEaseCurveToolOperation InNewOperation) const
```

Результат определяет оператор == для левого операнда OperationMode и правого операнда InNewOperation.

AST · строки 522–525

```
524 Возвращает OperationMode == InNewOperation
```

<a id="sym-61004"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanCopyTangentsToClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 527 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::CanCopyTangentsToClipboard() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 527–530

```
529 Возвращает true
```

<a id="sym-61005"></a>

## UE::EaseCurveTool::FEaseCurveTool::CopyTangentsToClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 532 · function

```
void UE::EaseCurveTool::FEaseCurveTool::CopyTangentsToClipboard() const
```

AST · строки 532–537

```
534 Вызывает FPlatformApplicationMisc::ClipboardCopy(*EaseCurve->GetTangents().ToJson())
536 Вызывает ShowNotificationMessage(LOCTEXT("EaseCurveToolTangentsCopied", "Ease Curve Tool Tangents Copied!"))
```

<a id="sym-61006"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanPasteTangentsFromClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 539 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::CanPasteTangentsFromClipboard() const
```

AST · строки 539–543

```
541 Объявляет — FEaseCurveTangents Tangents;
542 Возвращает TangentsFromClipboardPaste(Tangents)
```

<a id="sym-61007"></a>

## UE::EaseCurveTool::FEaseCurveTool::PasteTangentsFromClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 545 · function

```
void UE::EaseCurveTool::FEaseCurveTool::PasteTangentsFromClipboard() const
```

AST · строки 545–552

```
547 Объявляет — FEaseCurveTangents Tangents;
548 Если (TangentsFromClipboardPaste(Tangents))
550   Вызывает EaseCurve->SetTangents(Tangents)
```

<a id="sym-61008"></a>

## UE::EaseCurveTool::FEaseCurveTool::TangentsFromClipboardPaste

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 554 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::TangentsFromClipboardPaste(FEaseCurveTangents & OutTangents)
```

AST · строки 554–561

```
556 Объявляет — FString ClipboardString;
557 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardString)
560 Возвращает FEaseCurveTangents::FromString(ClipboardString, OutTangents)
```

<a id="sym-61009"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsKeyInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 563 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::IsKeyInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode) const
```

AST · строки 563–568

```
565 Объявляет — const FKeyHandle StartKeyHandle = EaseCurve->GetStartKeyHandle();
566 Возвращает (EaseCurve->FloatCurve.GetKeyInterpMode(StartKeyHandle) == InInterpMode && EaseCurve->FloatCurve.GetKeyTangentMode(StartKeyHandle) == InTangentMode)
```

<a id="sym-61010"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetKeyInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 570 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetKeyInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode) const
```

AST · строки 570–592

```
572 Объявляет — const FKeyHandle StartKeyHandle = EaseCurve->GetStartKeyHandle();
574 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_SetInterpolationMode", "Select Interpolation Mode"));
575 Вызывает EaseCurve->ModifyOwner()
577 Вызывает EaseCurve->FloatCurve.SetKeyInterpMode(StartKeyHandle, InInterpMode)
578 Вызывает EaseCurve->FloatCurve.SetKeyTangentMode(StartKeyHandle, InTangentMode)
580 Если (InInterpMode != ERichCurveInterpMode::RCIM_Cubic)
582   Объявляет — FRichCurveKey& StartKey = EaseCurve->GetStartKey();
583   Записывает в StartKey.LeaveTangentWeight значение 0.f
585   Объявляет — FRichCurveKey& EndKey = EaseCurve->GetEndKey();
586   Записывает в EndKey.ArriveTangentWeight значение 0.f
589 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
590 Вызывает ChangedCurveEditInfos.Add(FRichCurveEditInfo(&EaseCurve->FloatCurve))
591 Вызывает EaseCurve->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-61011"></a>

## UE::EaseCurveTool::FEaseCurveTool::BeginTransaction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 594 · function

```
void UE::EaseCurveTool::FEaseCurveTool::BeginTransaction(const FText & InDescription) const
```

AST · строки 594–602

```
596 Если (GEditor)
598   Вызывает EaseCurve->ModifyOwnerChange()
600   Вызывает GEditor->BeginTransaction(InDescription)
```

<a id="sym-61012"></a>

## UE::EaseCurveTool::FEaseCurveTool::EndTransaction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 604 · function

```
void UE::EaseCurveTool::FEaseCurveTool::EndTransaction() const
```

AST · строки 604–610

```
606 Если (GEditor)
608   Вызывает GEditor->EndTransaction()
```

<a id="sym-61013"></a>

## UE::EaseCurveTool::FEaseCurveTool::PostUndo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 612 · function

```
void UE::EaseCurveTool::FEaseCurveTool::PostUndo(const bool bInSuccess)
```

Передаёт управление UpdateEaseCurveFromKeySelections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 612–615

```
614 Вызывает UpdateEaseCurveFromKeySelections()
```

<a id="sym-61014"></a>

## UE::EaseCurveTool::FEaseCurveTool::PostRedo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 617 · function

```
void UE::EaseCurveTool::FEaseCurveTool::PostRedo(const bool bInSuccess)
```

Передаёт управление UpdateEaseCurveFromKeySelections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 617–620

```
619 Вызывает UpdateEaseCurveFromKeySelections()
```

<a id="sym-61015"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsTickable

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 622 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 622–625

```
624 Возвращает true
```

<a id="sym-61016"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetTickableTickType

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 627 · function

```
ETickableTickType UE::EaseCurveTool::FEaseCurveTool::GetTickableTickType() const
```

AST · строки 627–630

```
629 Возвращает ETickableTickType::Always
```

<a id="sym-61017"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetStatId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 632 · function

```
TStatId UE::EaseCurveTool::FEaseCurveTool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FEaseCurveTool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 632–635

```
634 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FEaseCurveTool, STATGROUP_Tickables)
```

<a id="sym-61018"></a>

## UE::EaseCurveTool::FEaseCurveTool::Tick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 637 · function

```
void UE::EaseCurveTool::FEaseCurveTool::Tick(float InDeltaTime)
```

AST · строки 637–645

```
639 Объявляет — using namespace UE::EaseCurveTool;
641 Если (bRefreshForKeySelectionChange)
643   Вызывает UpdateEaseCurveFromKeySelections()
```

<a id="sym-61019"></a>

## UE::EaseCurveTool::FEaseCurveTool::OpenToolSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 647 · function

```
void UE::EaseCurveTool::FEaseCurveTool::OpenToolSettings() const
```

AST · строки 647–653

```
649 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
651   Вызывает SettingsModule->ShowViewer(ToolSettings->GetContainerName(), ToolSettings->GetCategoryName(), ToolSettings->GetSectionName())
```

<a id="sym-61020"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetTickResolution

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 655 · function

```
FFrameRate UE::EaseCurveTool::FEaseCurveTool::GetTickResolution() const
```

AST · строки 655–663

```
657 Если (const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
659   Возвращает Sequencer->GetFocusedTickResolution()
662 Возвращает FFrameRate()
```

<a id="sym-61021"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 665 · function

```
FFrameRate UE::EaseCurveTool::FEaseCurveTool::GetDisplayRate() const
```

AST · строки 665–672

```
667 Если (const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
669   Возвращает Sequencer->GetFocusedDisplayRate()
671 Возвращает FFrameRate()
```

<a id="sym-61022"></a>

## UE::EaseCurveTool::FEaseCurveTool::ShowNotificationMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 674 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ShowNotificationMessage(const FText & InMessageText)
```

AST · строки 674–679

```
676 Объявляет — FNotificationInfo Info(InMessageText);
677 Записывает в Info.ExpireDuration значение 3.0f
678 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-61023"></a>

## UE::EaseCurveTool::FEaseCurveTool::RecordPresetAnalytics

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 681 · function

```
void UE::EaseCurveTool::FEaseCurveTool::RecordPresetAnalytics(const TSharedPtr<FEaseCurvePreset> & InPreset,const FString & InLocation)
```

AST · строки 681–700

```
683 Если (!FEngineAnalytics::IsAvailable() || !InPreset.IsValid())
685   Завершает вызов без значения
689 Объявляет — const TArray<FEaseCurvePreset> DefaultPresets = UEaseCurveLibrary::GetDefaultPresets();
691 Если (DefaultPresets.Contains(*InPreset))
693   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
694   Вызывает Attributes.Emplace(TEXT("Category"), InPreset->Category.ToString())
695   Вызывает Attributes.Emplace(TEXT("Name"), InPreset->Name.ToString())
696   Вызывает Attributes.Emplace(TEXT("Location"), InLocation)
698   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.EaseCurveTool.SetTangentsPreset"), Attributes)
```

<a id="sym-61024"></a>

## UE::EaseCurveTool::FEaseCurveTool::HasCachedKeysToEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 702 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::HasCachedKeysToEase() const
```

Возвращает результат KeyCache.HasCachedKeysToEase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает KeyCache.HasCachedKeysToEase()
```

<a id="sym-61025"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSelectionError

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 707 · function

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveTool::GetSelectionError() const
```

Возвращает результат KeyCache.GetSelectionError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает KeyCache.GetSelectionError()
```

<a id="sym-61026"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSelectionErrorText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 712 · function

```
FText UE::EaseCurveTool::FEaseCurveTool::GetSelectionErrorText() const
```

AST · строки 712–726

```
714 Выбор ветви — switch (GetSelectionError())
716   Ветка EEaseCurveToolError::None
717     Возвращает FText::GetEmpty()
718   Ветка EEaseCurveToolError::LastKey
719     Возвращает LOCTEXT("LastSelectedKey", "No next key to ease to!")
720   Ветка EEaseCurveToolError::SameValues
721     Возвращает LOCTEXT("EqualValueKeys", "No different key values!")
722   Ветка EEaseCurveToolError::NoWeightedBrokenCubicTangents
723     Возвращает LOCTEXT("NoEaseCurve", "No weighted, broken, cubic tangents!")
725 Возвращает FText::GetEmpty()
```

<a id="sym-61027"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsCurveEditorSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 728 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::IsCurveEditorSelection() const
```

Возвращает результат KeyCache.IsCurveEditorSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает KeyCache.IsCurveEditorSelection()
```

<a id="sym-61028"></a>

## UE::EaseCurveTool::FEaseCurveTool::ApplyTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 733 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ApplyTangents()
```

AST · строки 733–736

```
735 Вызывает SetEaseCurveTangents(GetEaseCurveTangents(), GetToolOperation(), /*bInBroadcastUpdate=*/true, /*bInSetSequencerTangents=*/true)
```

<a id="sym-61029"></a>

## UE::EaseCurveTool::FEaseCurveTool::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 738 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ZoomToFit() const
```

AST · строки 738–744

```
740 Если (ToolWidget.IsValid())
742   Вызывает ToolWidget->ZoomToFit()
```

<a id="sym-61030"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetCommandList

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 746 · function

```
TSharedPtr<FUICommandList> UE::EaseCurveTool::FEaseCurveTool::GetCommandList() const
```

AST · строки 746–749

```
748 Возвращает CommandList
```

<a id="sym-61031"></a>

## UE::EaseCurveTool::FEaseCurveTool::BindCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 751 · function

```
void UE::EaseCurveTool::FEaseCurveTool::BindCommands()
```

AST · строки 751–870

```
753 Объявляет — const FEaseCurveToolCommands& EaseCurveToolCommands = FEaseCurveToolCommands::Get();
755 Записывает в CommandList значение MakeShared<FUICommandList>()
757 Вызывает CommandList->MapAction(EaseCurveToolCommands.OpenToolSettings , FExecuteAction::CreateSP(this, &FEaseCurveTool::OpenToolSettings))
760 Вызывает CommandList->MapAction(EaseCurveToolCommands.Refresh , FExecuteAction::CreateSP(this, &FEaseCurveTool::UpdateEaseCurveFromKeySelections))
763 Вызывает CommandList->MapAction(EaseCurveToolCommands.Apply , FExecuteAction::CreateSP(this, &FEaseCurveTool::ApplyTangents))
766 Вызывает CommandList->MapAction(EaseCurveToolCommands.ZoomToFit , FExecuteAction::CreateSP(this, &FEaseCurveTool::ZoomToFit))
769 Вызывает CommandList->MapAction(EaseCurveToolCommands.ToggleGridSnap , FExecuteAction::CreateUObject(ToolSettings, &UEaseCurveToolSettings::ToggleGridSnap) , FCanExecuteAction() , FIsActionChecked::CreateUObject(ToolSettings, &UEaseCurveToolSettings::GetGridSnap))
774 Вызывает CommandList->MapAction(EaseCurveToolCommands.ToggleAutoFlipTangents , FExecuteAction::CreateUObject(ToolSettings, &UEaseCurveToolSettings::ToggleAutoFlipTangents) , FCanExecuteAction() , FIsActionChecked::CreateUObject(ToolSettings, &UEaseCurveToolSettings::GetAutoFlipTangents))
779 Вызывает CommandList->MapAction(EaseCurveToolCommands.ToggleAutoZoomToFit , FExecuteAction::CreateUObject(ToolSettings, &UEaseCurveToolSettings::ToggleAutoZoomToFit) , FCanExecuteAction() , FIsActionChecked::CreateUObject(ToolSettings, &UEaseCurveToolSettings::GetAutoZoomToFit))
784 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetOperationToEaseOut , FExecuteAction::CreateSP(this, &FEaseCurveTool::SetToolOperation, EEaseCurveToolOperation::Out) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsToolOperation, EEaseCurveToolOperation::Out))
789 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetOperationToEaseInOut , FExecuteAction::CreateSP(this, &FEaseCurveTool::SetToolOperation, EEaseCurveToolOperation::InOut) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsToolOperation, EEaseCurveToolOperation::InOut))
794 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetOperationToEaseIn , FExecuteAction::CreateSP(this, &FEaseCurveTool::SetToolOperation, EEaseCurveToolOperation::In) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsToolOperation, EEaseCurveToolOperation::In))
799 Вызывает CommandList->MapAction(EaseCurveToolCommands.ResetTangents , FExecuteAction::CreateSP(this, &FEaseCurveTool::ResetEaseCurveTangents, EEaseCurveToolOperation::InOut))
802 Вызывает CommandList->MapAction(EaseCurveToolCommands.ResetStartTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::ResetEaseCurveTangents, EEaseCurveToolOperation::Out))
805 Вызывает CommandList->MapAction(EaseCurveToolCommands.ResetEndTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::ResetEaseCurveTangents, EEaseCurveToolOperation::In))
808 Вызывает CommandList->MapAction(EaseCurveToolCommands.FlattenTangents , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::InOut, true))
811 Вызывает CommandList->MapAction(EaseCurveToolCommands.FlattenStartTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::Out, true))
814 Вызывает CommandList->MapAction(EaseCurveToolCommands.FlattenEndTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::In, true))
817 Вызывает CommandList->MapAction(EaseCurveToolCommands.StraightenTangents , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::InOut, false))
820 Вызывает CommandList->MapAction(EaseCurveToolCommands.StraightenStartTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::Out, false))
823 Вызывает CommandList->MapAction(EaseCurveToolCommands.StraightenEndTangent , FExecuteAction::CreateSP(this, &FEaseCurveTool::FlattenOrStraightenTangents, EEaseCurveToolOperation::In, false))
826 Вызывает CommandList->MapAction(EaseCurveToolCommands.CopyTangents , FExecuteAction::CreateSP(this, &FEaseCurveTool::CopyTangentsToClipboard) , FCanExecuteAction::CreateSP(this, &FEaseCurveTool::CanCopyTangentsToClipboard))
830 Вызывает CommandList->MapAction(EaseCurveToolCommands.PasteTangents , FExecuteAction::CreateSP(this, &FEaseCurveTool::PasteTangentsFromClipboard) , FCanExecuteAction::CreateSP(this, &FEaseCurveTool::CanPasteTangentsFromClipboard))
834 Вызывает CommandList->MapAction(EaseCurveToolCommands.CreateExternalCurveAsset , FExecuteAction::CreateSPLambda(this, [this]() { CreateCurveAsset(); }) , FCanExecuteAction())
841 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpConstant, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Constant, RCTM_Auto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Constant, RCTM_Auto))
846 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpLinear, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Linear, RCTM_Auto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Linear, RCTM_Auto))
851 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpCubicAuto, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Cubic, RCTM_Auto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Cubic, RCTM_Auto))
856 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpCubicSmartAuto, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Cubic, RCTM_SmartAuto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Cubic, RCTM_SmartAuto))
861 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpCubicUser, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Cubic, RCTM_User), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Cubic, RCTM_User))
866 Вызывает CommandList->MapAction(EaseCurveToolCommands.SetKeyInterpCubicBreak, FExecuteAction::CreateSP(this, &FEaseCurveTool::SetKeyInterpMode, RCIM_Cubic, RCTM_Break), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FEaseCurveTool::IsKeyInterpMode, RCIM_Cubic, RCTM_Break))
```

<a id="sym-61032"></a>

## UE::EaseCurveTool::FEaseCurveTool::BindCommands::__anon280711c10102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 836 · function

```
UE::EaseCurveTool::FEaseCurveTool::BindCommands::__anon280711c10102()
```

Лямбда AST · строки 836–838

```
835 Захват лямбды — [this]
837 Вызывает CreateCurveAsset()
```

<a id="sym-61033"></a>

## UE::EaseCurveTool::FEaseCurveTool::ShowNotificationMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 59 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ShowNotificationMessage(const FText & InMessageText)
```

[Разбор связанной реализации](symbols-0062.md#sym-61022)

<a id="sym-61034"></a>

## UE::EaseCurveTool::FEaseCurveTool::RecordPresetAnalytics

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 61 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::RecordPresetAnalytics(const TSharedPtr<FEaseCurvePreset> & InPreset,const FString & InLocation)
```

[Разбор связанной реализации](symbols-0062.md#sym-61023)

<a id="sym-61035"></a>

## UE::EaseCurveTool::FEaseCurveTool::TangentsFromClipboardPaste

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 64 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::TangentsFromClipboardPaste(FEaseCurveTangents & OutTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61008)

Комментарий исходника

```
Returns true if the clipboard paste data contains tangent information.
```

<a id="sym-61036"></a>

## UE::EaseCurveTool::FEaseCurveTool::FEaseCurveTool

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 66 · prototype

```
UE::EaseCurveTool::FEaseCurveTool::FEaseCurveTool(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0061.md#sym-60971)

<a id="sym-61037"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSequencer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 70 · prototype

```
TSharedPtr<ISequencer> UE::EaseCurveTool::FEaseCurveTool::GetSequencer() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60977)

<a id="sym-61038"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 72 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::IsToolTabVisible() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60978)

<a id="sym-61039"></a>

## UE::EaseCurveTool::FEaseCurveTool::ShowHideToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 73 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ShowHideToolTab(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0061.md#sym-60979)

<a id="sym-61040"></a>

## UE::EaseCurveTool::FEaseCurveTool::ToggleToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 74 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ToggleToolTabVisible()
```

[Разбор связанной реализации](symbols-0061.md#sym-60980)

<a id="sym-61041"></a>

## UE::EaseCurveTool::FEaseCurveTool::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 76 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveTool::GenerateWidget()
```

[Разбор связанной реализации](symbols-0061.md#sym-60983)

<a id="sym-61042"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 77 · prototype

```
TSharedPtr<SEaseCurveTool> UE::EaseCurveTool::FEaseCurveTool::GetToolWidget() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60984)

<a id="sym-61043"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 79 · prototype

```
UEaseCurveLibrary * UE::EaseCurveTool::FEaseCurveTool::GetPresetLibrary() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60985)

<a id="sym-61044"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 80 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetPresetLibrary(const TWeakObjectPtr<UEaseCurveLibrary> & InPresetLibrary)
```

[Разбор связанной реализации](symbols-0061.md#sym-60986)

<a id="sym-61045"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnPresetLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 83 · function

```
FOnEaseCurveLibraryChanged & UE::EaseCurveTool::FEaseCurveTool::OnPresetLibraryChanged()
```

Границы Ctags · строки 83–83

```
83 Возвращает PresetLibraryChangedDelegate
```

<a id="sym-61046"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 85 · prototype

```
TObjectPtr<UEaseCurve> UE::EaseCurveTool::FEaseCurveTool::GetToolCurve() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60987)

<a id="sym-61047"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolRichCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 86 · prototype

```
FRichCurve * UE::EaseCurveTool::FEaseCurveTool::GetToolRichCurve() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60988)

<a id="sym-61048"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 88 · prototype

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveTool::GetEaseCurveTangents() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60989)

<a id="sym-61049"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 95 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const bool bInBroadcastUpdate,const bool bInSetSequencerTangents,const FText & InTransactionText=NSLOCTEXT ("EaseCurveTool","SetEaseCurveTangents","Set Ease Curve Tangents"))
```

[Разбор связанной реализации](symbols-0061.md#sym-60991)

Комментарий исходника

```
Sets the internal ease curve tangents and optionally broadcasts a change event for the curve object.
This is different from SetEaseCurveTangents_Internal in that it performs undo/redo transactions and
optionally sets the selected tangents in the actual sequence.
```

<a id="sym-61050"></a>

## UE::EaseCurveTool::FEaseCurveTool::ResetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 101 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ResetEaseCurveTangents(const EEaseCurveToolOperation InOperation)
```

[Разбор связанной реализации](symbols-0061.md#sym-60992)

<a id="sym-61051"></a>

## UE::EaseCurveTool::FEaseCurveTool::FlattenOrStraightenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 103 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::FlattenOrStraightenTangents(const EEaseCurveToolOperation InOperation,const bool bInFlattenTangents)
```

[Разбор связанной реализации](symbols-0061.md#sym-60993)

<a id="sym-61052"></a>

## UE::EaseCurveTool::FEaseCurveTool::CreateCurveAsset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 106 · prototype

```
UCurveBase * UE::EaseCurveTool::FEaseCurveTool::CreateCurveAsset() const
```

[Разбор связанной реализации](symbols-0061.md#sym-61000)

Комментарий исходника

```
Creates a new external float curve from the internet curve editor curve.
```

<a id="sym-61053"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetSequencerKeySelectionTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 108 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetSequencerKeySelectionTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation=EEaseCurveToolOperation::InOut)
```

[Разбор связанной реализации](symbols-0061.md#sym-60996)

<a id="sym-61054"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanApplyQuickEaseToSequencerKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 110 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::CanApplyQuickEaseToSequencerKeySelections() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60994)

<a id="sym-61055"></a>

## UE::EaseCurveTool::FEaseCurveTool::ApplyQuickEaseToSequencerKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 111 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ApplyQuickEaseToSequencerKeySelections(const EEaseCurveToolOperation InOperation=EEaseCurveToolOperation::InOut)
```

[Разбор связанной реализации](symbols-0061.md#sym-60995)

<a id="sym-61056"></a>

## UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 114 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeySelections()
```

[Разбор связанной реализации](symbols-0061.md#sym-60997)

Комментарий исходника

```
Updates the ease curve graph view based on the active sequencer or curve editor key selection.
```

<a id="sym-61057"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 116 · prototype

```
EEaseCurveToolOperation UE::EaseCurveTool::FEaseCurveTool::GetToolOperation() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61001)

<a id="sym-61058"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 117 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetToolOperation(const EEaseCurveToolOperation InNewOperation)
```

[Разбор связанной реализации](symbols-0062.md#sym-61002)

<a id="sym-61059"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 118 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::IsToolOperation(const EEaseCurveToolOperation InNewOperation) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61003)

<a id="sym-61060"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanCopyTangentsToClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 120 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::CanCopyTangentsToClipboard() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61004)

<a id="sym-61061"></a>

## UE::EaseCurveTool::FEaseCurveTool::CopyTangentsToClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 121 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::CopyTangentsToClipboard() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61005)

<a id="sym-61062"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanPasteTangentsFromClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 122 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::CanPasteTangentsFromClipboard() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61006)

<a id="sym-61063"></a>

## UE::EaseCurveTool::FEaseCurveTool::PasteTangentsFromClipboard

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 123 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::PasteTangentsFromClipboard() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61007)

<a id="sym-61064"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsKeyInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 125 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::IsKeyInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61009)

<a id="sym-61065"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetKeyInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 126 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetKeyInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61010)

<a id="sym-61066"></a>

## UE::EaseCurveTool::FEaseCurveTool::BeginTransaction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 128 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::BeginTransaction(const FText & InDescription) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61011)

<a id="sym-61067"></a>

## UE::EaseCurveTool::FEaseCurveTool::EndTransaction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 129 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::EndTransaction() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61012)

<a id="sym-61068"></a>

## UE::EaseCurveTool::FEaseCurveTool::OpenToolSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 131 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::OpenToolSettings() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61019)

<a id="sym-61069"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetTickResolution

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 133 · prototype

```
FFrameRate UE::EaseCurveTool::FEaseCurveTool::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61020)

<a id="sym-61070"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 134 · prototype

```
FFrameRate UE::EaseCurveTool::FEaseCurveTool::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61021)

<a id="sym-61071"></a>

## UE::EaseCurveTool::FEaseCurveTool::HasCachedKeysToEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 136 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::HasCachedKeysToEase() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61024)

<a id="sym-61072"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSelectionError

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 138 · prototype

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveTool::GetSelectionError() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61025)

<a id="sym-61073"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSelectionErrorText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 139 · prototype

```
FText UE::EaseCurveTool::FEaseCurveTool::GetSelectionErrorText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61026)

<a id="sym-61074"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsCurveEditorSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 142 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::IsCurveEditorSelection() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61027)

Комментарий исходника

```
@return True if the tool is operating on a curve editor key selection, False if operating on a Sequencer key selection
```

<a id="sym-61075"></a>

## UE::EaseCurveTool::FEaseCurveTool::AddReferencedObjects

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 145 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0061.md#sym-60975)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-61076"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetReferencerName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 146 · prototype

```
FString UE::EaseCurveTool::FEaseCurveTool::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60976)

<a id="sym-61077"></a>

## UE::EaseCurveTool::FEaseCurveTool::PostUndo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 150 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::PostUndo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0062.md#sym-61013)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-61078"></a>

## UE::EaseCurveTool::FEaseCurveTool::PostRedo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 151 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::PostRedo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0062.md#sym-61014)

<a id="sym-61079"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsTickable

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 155 · prototype

```
bool UE::EaseCurveTool::FEaseCurveTool::IsTickable() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61015)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-61080"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetTickableTickType

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 156 · prototype

```
ETickableTickType UE::EaseCurveTool::FEaseCurveTool::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61016)

<a id="sym-61081"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetStatId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 157 · prototype

```
TStatId UE::EaseCurveTool::FEaseCurveTool::GetStatId() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61017)

<a id="sym-61082"></a>

## UE::EaseCurveTool::FEaseCurveTool::Tick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 158 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0062.md#sym-61018)

<a id="sym-61083"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetCommandList

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 161 · prototype

```
TSharedPtr<FUICommandList> UE::EaseCurveTool::FEaseCurveTool::GetCommandList() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61030)

<a id="sym-61084"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSelectedKeyCache

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 163 · function

```
FEaseCurveKeySelection & UE::EaseCurveTool::FEaseCurveTool::GetSelectedKeyCache()
```

Границы Ctags · строки 163–163

```
163 Возвращает KeyCache
```

<a id="sym-61085"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetAverageTangentsFromKeyCache

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 165 · prototype

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveTool::GetAverageTangentsFromKeyCache()
```

[Разбор связанной реализации](symbols-0061.md#sym-60998)

<a id="sym-61086"></a>

## UE::EaseCurveTool::FEaseCurveTool::ApplyTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 168 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ApplyTangents()
```

[Разбор связанной реализации](symbols-0062.md#sym-61028)

<a id="sym-61087"></a>

## UE::EaseCurveTool::FEaseCurveTool::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 169 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::ZoomToFit() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61029)

<a id="sym-61088"></a>

## UE::EaseCurveTool::FEaseCurveTool::BindCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 171 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::BindCommands()
```

[Разбор связанной реализации](symbols-0062.md#sym-61031)

<a id="sym-61089"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 177 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents_Internal(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const bool bInBroadcastUpdate) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60990)

Комментарий исходника

```
Sets the internal ease curve tangents and optionally broadcasts a change event for the curve object.
Changing the internal ease curve tangents will be directly reflected in the ease curve editor graph.
```

<a id="sym-61090"></a>

## UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeyCache

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 179 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeyCache()
```

[Разбор связанной реализации](symbols-0061.md#sym-60999)

<a id="sym-61091"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnSequencerSelectionChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 207 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::OnSequencerSelectionChanged(TArray<FGuid> InObjectGuids)
```

[Разбор связанной реализации](symbols-0061.md#sym-60973)

<a id="sym-61092"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnMovieSceneDataChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 208 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::OnMovieSceneDataChanged(const EMovieSceneDataChangeType InMetaData)
```

[Разбор связанной реализации](symbols-0061.md#sym-60974)

<a id="sym-61093"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnTabVisibilityChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 210 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::OnTabVisibilityChanged(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0061.md#sym-60981)

<a id="sym-61094"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnCurveEditorSelectionChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.h, строка 212 · prototype

```
void UE::EaseCurveTool::FEaseCurveTool::OnCurveEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60982)

<a id="sym-61095"></a>

## FEaseCurveToolCommands::RegisterCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolCommands.cpp, строка 7 · function

```
void FEaseCurveToolCommands::RegisterCommands()
```

AST · строки 7–255

```
9 Объявляет — const TSharedRef<FBindingContext> SharedThis = AsShared();
11 Вызывает UI_COMMAND(ToggleToolTabVisible , "Ease Curve Tool" , "Toggle the visibility of the Ease Curve Tool tab window" , EUserInterfaceActionType::ToggleButton , FInputChord())
17 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , OpenToolSettings , TEXT("OpenToolSettings") , LOCTEXT("OpenToolSettings_Label", "Open Tool Settings...") , LOCTEXT("OpenToolSettings_ToolTip", "Open the editor settings for the the curve ease tool.") , FSlateIcon() , EUserInterfaceActionType::Button , FInputChord())
26 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , Refresh , TEXT("Refresh") , LOCTEXT("Refresh_Label", "Refresh") , LOCTEXT("Refresh_ToolTip", "Refresh the ease curve editor graph tangents from the selected sequencer key(s).") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Refresh")) , EUserInterfaceActionType::Button , FInputChord(EKeys::F5))
35 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , Apply , TEXT("Apply") , LOCTEXT("Apply_Label", "Apply") , LOCTEXT("Apply_ToolTip", "Applies the ease curve to the selected sequencer key(s).") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("AssetEditor.Apply")) , EUserInterfaceActionType::Button , FInputChord())
44 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ZoomToFit , TEXT("ZoomToFit") , LOCTEXT("ZoomToFit_Label", "Zoom to Fit") , LOCTEXT("ZoomToFit_ToolTip", "Zoom the curve graph view to fit tangent handles.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("CurveEditorTools.SetFocusPlaybackRange")) , EUserInterfaceActionType::Button , FInputChord(EKeys::F))
53 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , SetOperationToEaseOut , TEXT("SetOperationToEaseOut") , LOCTEXT("SetOperationToEaseOut_Label", "Ease Out") , LOCTEXT("SetOperationToEaseOut_ToolTip", "Set the operation of the Curve Ease Tool to Ease Out only. This will only set the Out (Leave) tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.ChevronLeft")) , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::O))
62 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , SetOperationToEaseInOut , TEXT("SetOperationToEaseInOut") , LOCTEXT("SetOperationToEaseInOut_Label", "Ease In Out") , LOCTEXT("SetOperationToEaseInOut_ToolTip", "Set the operation of the Curve Ease Tool to both Ease Out and Ease In. This will set the Out (Leave) and In (Arrive) tangents.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.BulletPoint")) , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::U))
71 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , SetOperationToEaseIn , TEXT("SetOperationToEaseIn") , LOCTEXT("SetOperationToEaseIn_Label", "Ease In") , LOCTEXT("SetOperationToEaseIn_ToolTip", "Set the operation of the Curve Ease Tool to Ease In only. This will only set the In (Arrive) tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.ChevronRight")) , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::I))
80 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ToggleGridSnap , TEXT("ToggleGridSnap") , LOCTEXT("ToggleGridSnap_Label", "Snap To Grid") , LOCTEXT("ToggleGridSnap_ToolTip", "Toggle snapping of tangents to grid.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Snap")) , EUserInterfaceActionType::Check , FInputChord(EKeys::G))
89 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ToggleAutoFlipTangents , TEXT("ToggleAutoFlipTangents") , LOCTEXT("ToggleAutoFlipTangents_Label", "Auto Flip Tangents") , LOCTEXT("ToggleAutoFlipTangents_ToolTip", "Toggle flipping of tangents when sequential key frame curve values are descending.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.InterpolationCubicAuto.Small")) , EUserInterfaceActionType::Check , FInputChord())
98 Вызывает UI_COMMAND(ToggleAutoZoomToFit , "Auto Zoom To Fit" , "Auto zoom the graph editor to fit the tangent handles after they have been changed." , EUserInterfaceActionType::Check , FInputChord())
104 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ResetTangents , TEXT("ResetBothTangents") , LOCTEXT("ResetBothTangents_Label", "Both Tangents") , LOCTEXT("ResetBothTangents_ToolTip", "Set the In / Out tangent values and weights to 0.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) , EUserInterfaceActionType::Button , FInputChord(EKeys::R))
113 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ResetStartTangent , TEXT("ResetStartTangent") , LOCTEXT("ResetStartTangent_Label", "Start Tangent") , LOCTEXT("ResetStartTangent_ToolTip", "Set the start tangent value and weight to 0.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) , EUserInterfaceActionType::Button , FInputChord(EKeys::R, EModifierKey::Control))
122 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , ResetEndTangent , TEXT("ResetEndTangent") , LOCTEXT("ResetEndTangent_Label", "End Tangent") , LOCTEXT("ResetEndTangent_ToolTip", "Set the end tangent value and weight to 0.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) , EUserInterfaceActionType::Button , FInputChord(EKeys::R, EModifierKey::Alt))
131 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , FlattenTangents , TEXT("FlattenBothTangents") , LOCTEXT("FlattenBothTangents_Label", "Both Tangents") , LOCTEXT("FlattenBothTangents_ToolTip", "Flatten the start and end tangents.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.FlattenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::T))
140 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , FlattenStartTangent , TEXT("FlattenStartTangent") , LOCTEXT("FlattenStartTangent_Label", "Start Tangent") , LOCTEXT("FlattenStartTangent_ToolTip", "Flatten the start tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.FlattenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::T, EModifierKey::Control))
149 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , FlattenEndTangent , TEXT("FlattenEndTangent") , LOCTEXT("FlattenEndTangent_Label", "End Tangent") , LOCTEXT("FlattenEndTangent_ToolTip", "Flatten the end tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.FlattenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::T, EModifierKey::Alt))
158 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , StraightenTangents , TEXT("StraightenBothTangents") , LOCTEXT("StraightenBothTangents_Label", "Both Tangents") , LOCTEXT("StraightenBothTangents_ToolTip", "Straighten the start and end tangents.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.StraightenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::S))
167 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , StraightenStartTangent , TEXT("StraightenStartTangent") , LOCTEXT("StraightenStartTangent_Label", "Start Tangent") , LOCTEXT("StraightenStartTangent_ToolTip", "Straighten the start tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.StraightenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::S, EModifierKey::Control))
176 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , StraightenEndTangent , TEXT("StraightenEndTangent") , LOCTEXT("StraightenEndTangent_Label", "End Tangent") , LOCTEXT("StraightenEndTangent_ToolTip", "Straighten the end tangent.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.StraightenTangents")) , EUserInterfaceActionType::Button , FInputChord(EKeys::S, EModifierKey::Alt))
185 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , CopyTangents , TEXT("CopyTangents") , LOCTEXT("CopyTangents_Label", "Copy Tangents") , LOCTEXT("CopyTangents_ToolTip", "Copy the set of In / Out tangent values and weights.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCommands.Copy")) , EUserInterfaceActionType::Button , FInputChord(EKeys::C, EModifierKey::Control))
194 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , PasteTangents , TEXT("PasteTangents") , LOCTEXT("PasteTangents_Label", "Paste Tangents") , LOCTEXT("PasteTangents_ToolTip", "Paste the set of In / Out tangent values and weights.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCommands.Paste")) , EUserInterfaceActionType::Button , FInputChord(EKeys::V, EModifierKey::Control))
203 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , CreateExternalCurveAsset , TEXT("CreateExternalCurve") , LOCTEXT("CreateExternalCurve_Label", "Create External Curve...") , LOCTEXT("CreateExternalCurve_ToolTip", "Create an external curve asset using this internal curve.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "TimelineEditor.AddCurveAssetTrack") , EUserInterfaceActionType::Button , FInputChord())
212 Вызывает UI_COMMAND(SetKeyInterpConstant, "Constant", "Constant interpolation", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Five))
213 Вызывает UI_COMMAND(SetKeyInterpLinear, "Linear", "Linear interpolation", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Four))
214 Вызывает UI_COMMAND(SetKeyInterpCubicSmartAuto, "Smart Auto", "Cubic interpolation - Smart Automatic tangents", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Zero))
215 Вызывает UI_COMMAND(SetKeyInterpCubicAuto, "Auto", "Cubic interpolation - Automatic tangents", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::One))
216 Вызывает UI_COMMAND(SetKeyInterpCubicUser, "User", "Cubic interpolation - User flat tangents", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Two))
217 Вызывает UI_COMMAND(SetKeyInterpCubicBreak, "Break", "Cubic interpolation - User broken tangents", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Three))
218 Вызывает UI_COMMAND(SetKeyInterpToggleWeighted, "Weighted Tangents", "Toggle weighted tangents for cubic interpolation modes. Only supported on some curve types", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::W))
220 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , QuickEase , TEXT("QuickEase") , LOCTEXT("QuickEase_Label", "Quick Ease") , LOCTEXT("QuickEase_ToolTip", "Apply the quick ease preset. This will be disabled if there is no valid quick ease preset setup.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.BulletPoint")) , EUserInterfaceActionType::Button , FInputChord(EKeys::F8))
229 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , QuickEaseIn , TEXT("QuickEaseIn") , LOCTEXT("QuickEaseIn_Label", "Quick Ease In") , LOCTEXT("QuickEaseIn_ToolTip", "Apply the quick ease in preset. This will be disabled if there is no valid quick ease preset setup.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.ChevronRight")) , EUserInterfaceActionType::Button , FInputChord(EKeys::F8, EModifierKey::Shift))
238 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , QuickEaseOut , TEXT("QuickEaseOut") , LOCTEXT("QuickEaseOut_Label", "Quick Ease Out") , LOCTEXT("QuickEaseOut_ToolTip", "Apply the quick ease out preset. This will be disabled if there is no valid quick ease preset setup.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.ChevronLeft")) , EUserInterfaceActionType::Button , FInputChord(EKeys::F8, EModifierKey::Command | EModifierKey::Shift))
247 Вызывает FUICommandInfo::MakeCommandInfo(SharedThis , SaveCurveEditorSelection , TEXT("SaveCurveEditorSelection") , LOCTEXT("SaveCurveEditorSelection_Label", "Save Curve Editor Selection") , LOCTEXT("SaveCurveEditorSelection_ToolTip", "Saves the current curve editor key selection as a new ease curve preset\n\n*NOTE* The selected key must be using broken and weighted tangents") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.ChevronLeft")) , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-61096"></a>

## FEaseCurveToolCommands::FEaseCurveToolCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolCommands.h, строка 11 · function

```
FEaseCurveToolCommands::FEaseCurveToolCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands<FEaseCurveToolCommands>(TEXT("EaseCurveTool") , NSLOCTEXT("EaseCurveToolCommands", "EaseCurveToolCommands", "Ease Curve Tool Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-61097"></a>

## FEaseCurveToolCommands::RegisterCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolCommands.h, строка 19 · prototype

```
void FEaseCurveToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0062.md#sym-61095)

<a id="sym-61098"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::Get

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 29 · function

```
FEaseCurveToolExtender & UE::EaseCurveTool::FEaseCurveToolExtender::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FEaseCurveToolExtender Instance;
32 Возвращает Instance
```

<a id="sym-61099"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FEaseCurveToolExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 35 · function

```
UE::EaseCurveTool::FEaseCurveToolExtender::FEaseCurveToolExtender()
```

AST · строки 35–44

```
37 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
39 Если (ISequencerModule* const SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
41   Записывает в SequencerCreatedHandle значение SequencerModule->RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FEaseCurveToolExtender::OnSequencerCreated))
```

<a id="sym-61100"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::~FEaseCurveToolExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 46 · function

```
UE::EaseCurveTool::FEaseCurveToolExtender::~FEaseCurveToolExtender()
```

AST · строки 46–59

```
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
50 Если (ISequencerModule* const SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
52   Вызывает SequencerModule->UnregisterOnSequencerCreated(SequencerCreatedHandle)
55 Перебор — for (TPair<FName, FEaseCurveToolInstance>& ToolInstance : ToolInstances)
57   Вызывает RemoveSidebarExtension(ToolInstance.Value)
```

<a id="sym-61101"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindOrAddToolInstance_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 61 · function

```
FEaseCurveToolExtender::FEaseCurveToolInstance * UE::EaseCurveTool::FEaseCurveToolExtender::FindOrAddToolInstance_Internal(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 61–79

```
64 Объявляет — const FName NewToolId = GetToolInstanceId(*InSequencer);
65 Если (NewToolId.IsNone())
67   Возвращает nullptr
70 Объявляет — FEaseCurveToolInstance& NewToolInstance = ToolInstances.FindOrAdd(NewToolId);
71 Записывает в NewToolInstance.ToolId значение NewToolId
72 Записывает в NewToolInstance.Instance значение MakeShared<FEaseCurveTool>(InSequencer)
73 Записывает в NewToolInstance.WeakSequencer значение InSequencer
74 Записывает в NewToolInstance.SequencerClosedHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FEaseCurveToolExtender::OnSequencerClosed, NewToolId)
76 Вызывает AddSidebarExtension(NewToolInstance)
78 Возвращает &NewToolInstance
```

<a id="sym-61102"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerCreated

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 81 · function

```
void UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 81–102

```
83 Объявляет — FEaseCurveToolInstance* const NewToolInstance = FindOrAddToolInstance_Internal(InSequencer);
84 Если (!NewToolInstance || !NewToolInstance->Instance.IsValid())
86   Завершает вызов без значения
92 Если (!bFirstTimeSequencerCreated)
94   Объявляет — const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>();
95   Если (ToolSettings && ToolSettings->IsToolVisible())
97     Вызывает NewToolInstance->Instance->ShowHideToolTab(true)
101 Записывает в bFirstTimeSequencerCreated значение true
```

<a id="sym-61103"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerClosed

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 104 · function

```
void UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer,const FName InToolId)
```

AST · строки 104–136

```
106 Объявляет — const FName ToolId = GetToolInstanceId(InSequencer);
108 Если (ToolId.IsNone() || !ToolInstances.Contains(ToolId))
110   Завершает вызов без значения
113 Если (!ToolInstances[ToolId].WeakSequencer.IsValid() || ToolInstances[ToolId].WeakSequencer.Pin().ToSharedRef() != InSequencer)
116   Завершает вызов без значения
119 Если (ToolInstances[ToolId].SequencerClosedHandle.IsValid())
121   Вызывает InSequencer->OnCloseEvent().Remove(ToolInstances[ToolId].SequencerClosedHandle)
124 Если (ToolInstances[ToolId].SidebarExtender.IsValid())
126   Если (ISequencerModule* const SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
128     Вызывает SequencerModule->GetSidebarExtensibilityManager()->RemoveExtender(ToolInstances[ToolId].SidebarExtender)
130   Вызывает ToolInstances[ToolId].SidebarExtender.Reset()
133 Вызывает RemoveSidebarExtension(ToolInstances[ToolId])
135 Вызывает ToolInstances.Remove(ToolId)
```

<a id="sym-61104"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetModularFeatureName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 138 · function

```
FName UE::EaseCurveTool::FEaseCurveToolExtender::GetModularFeatureName()
```

AST · строки 138–142

```
140 Объявляет — static FName FeatureName = TEXT("EaseCurveTool");
141 Возвращает FeatureName
```

<a id="sym-61105"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 144 · function

```
FName UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId(const ISequencer & InSequencer)
```

AST · строки 144–148

```
146 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer.GetSequencerSettings();
147 Возвращает SequencerSettings ? SequencerSettings->GetFName() : NAME_None
```

<a id="sym-61106"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 150 · function

```
FName UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId(const FEaseCurveTool & InTool)
```

AST · строки 150–157

```
152 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
154   Возвращает GetToolInstanceId(*Sequencer)
156 Возвращает NAME_None
```

<a id="sym-61107"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 159 · function

```
TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstance(const FName InToolId)
```

AST · строки 159–166

```
161 Если (FEaseCurveToolInstance* const ToolInstance = Get().ToolInstances.Find(InToolId))
163   Возвращает ToolInstance->Instance
165 Возвращает nullptr
```

<a id="sym-61108"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 168 · function

```
TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstance(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 168–176

```
170 Объявляет — const FName ToolId = GetToolInstanceId(*InSequencer);
171 Если (!ToolId.IsNone())
173   Возвращает GetToolInstance(ToolId)
175 Возвращает nullptr
```

<a id="sym-61109"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstanceByCurveEditor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 178 · function

```
TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstanceByCurveEditor(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 178–194

```
180 Перебор — for (const TPair<FName, FEaseCurveToolInstance>& ToolInstance : Get().ToolInstances)
182   Если (const TSharedPtr<ISequencer> Sequencer = ToolInstance.Value.WeakSequencer.Pin())
184     Если (const TSharedPtr<FCurveEditor> CurveEditor = FEaseCurveToolUtils::GetCurveEditorFromSequencer(Sequencer.ToSharedRef()))
186       Если (CurveEditor == InCurveEditor)
188         Возвращает ToolInstance.Value.Instance
193 Возвращает nullptr
```

<a id="sym-61110"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 196 · function

```
void UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarExtension(FEaseCurveToolInstance & InToolInstance)
```

AST · строки 196–212

```
198 Вызывает check(InToolInstance.Instance.IsValid())
200 Записывает в InToolInstance.SidebarExtender значение MakeShared<FExtender>()
202 Вызывает InToolInstance.SidebarExtender->AddMenuExtension(TEXT("KeyEdit") , EExtensionHook::After , InToolInstance.Instance->GetCommandList() , FMenuExtensionDelegate::CreateStatic(&FEaseCurveToolExtender::AddSidebarWidget, InToolInstance.ToolId) )
208 Если (ISequencerModule* const SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
210   Вызывает SequencerModule->GetSidebarExtensibilityManager()->AddExtender(InToolInstance.SidebarExtender)
```

<a id="sym-61111"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::RemoveSidebarExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 214 · function

```
void UE::EaseCurveTool::FEaseCurveToolExtender::RemoveSidebarExtension(FEaseCurveToolInstance & InToolInstance)
```

AST · строки 214–225

```
216 Если (InToolInstance.SidebarExtender.IsValid())
218   Если (ISequencerModule* const SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
220     Вызывает SequencerModule->GetSidebarExtensibilityManager()->RemoveExtender(InToolInstance.SidebarExtender)
223   Вызывает InToolInstance.SidebarExtender.Reset()
```

<a id="sym-61112"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 227 · function

```
void UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarWidget(FMenuBuilder & MenuBuilder,const FName InToolId)
```

AST · строки 227–260

```
229 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance(InToolId);
230 Если (!ToolInstance.IsValid())
232   Завершает вызов без значения
235 Объявляет — const TSharedRef<SExpandableArea> ToolMenuWidget = SNew(SExpandableArea) .AreaTitle(LOCTEXT("EaseCurveToolTitle", "Ease Curve Tool")) .InitiallyCollapsed(false) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(2.f, 5.f)) .Visibility_Static(&FEaseCurveToolExtender::GetSidebarVisibility, InToolId) .BodyContent() [ ToolInstance->GenerateWidget() ];
248 Объявляет — FMenuEntryStyleParams StyleParams;
249 Записывает в StyleParams.bNoIndent значение true
250 Записывает в StyleParams.HorizontalAlignment значение HAlign_Fill
251 Записывает в StyleParams.VerticalAlignment значение VAlign_Top
253 Вызывает MenuBuilder.AddWidget(ToolMenuWidget , FText::GetEmpty() , StyleParams , /*bInSearchable=*/true , FText::GetEmpty() , FSlateIcon() )
```

<a id="sym-61113"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetSidebarVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 262 · function

```
EVisibility UE::EaseCurveTool::FEaseCurveToolExtender::GetSidebarVisibility(const FName InToolId)
```

AST · строки 262–275

```
264 Если (const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance(InToolId))
266   Если (const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>())
268     Возвращает (ToolSettings->ShouldShowInSidebar() && !ToolInstance->IsToolTabVisible() && ToolInstance->HasCachedKeysToEase()) ? EVisibility::Visible : EVisibility::Collapsed
274 Возвращает EVisibility::Collapsed
```

<a id="sym-61114"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::MakeQuickPresetMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.cpp, строка 277 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolExtender::MakeQuickPresetMenu(const FName InToolId)
```

AST · строки 277–308

```
279 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
280 Если (!ToolMenus)
282   Возвращает SNullWidget::NullWidget
285 Объявляет — FEaseCurveToolInstance* const ToolInstance = Get().ToolInstances.Find(InToolId);
286 Если (!ToolInstance || !ToolInstance->Instance.IsValid())
288   Возвращает SNullWidget::NullWidget
291 Объявляет — constexpr const TCHAR* MenuName = TEXT("EaseCurveTool.QuickPreset");
293 Если (!ToolMenus->IsMenuRegistered(MenuName))
295   Объявляет — UToolMenu* const ToolMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
297   Объявляет — const FEaseCurveToolCommands& EaseCurveToolCommands = FEaseCurveToolCommands::Get();
299   Объявляет — FToolMenuSection& EaseCurveToolSection = ToolMenu->FindOrAddSection(TEXT("EaseCurveToolActions") , LOCTEXT("EaseCurveToolActions", "Ease Curve Tool"));
302   Вызывает EaseCurveToolSection.AddMenuEntry(EaseCurveToolCommands.QuickEase)
303   Вызывает EaseCurveToolSection.AddMenuEntry(EaseCurveToolCommands.QuickEaseIn)
304   Вызывает EaseCurveToolSection.AddMenuEntry(EaseCurveToolCommands.QuickEaseOut)
307 Возвращает ToolMenus->GenerateWidget(MenuName, FToolMenuContext(ToolInstance->Instance->GetCommandList()))
```

<a id="sym-61115"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::Get

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 30 · prototype

```
UE_API FEaseCurveToolExtender & UE::EaseCurveTool::FEaseCurveToolExtender::Get()
```

[Разбор связанной реализации](symbols-0062.md#sym-61098)

<a id="sym-61116"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FEaseCurveToolExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 32 · prototype

```
UE::EaseCurveTool::FEaseCurveToolExtender::FEaseCurveToolExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61099)

<a id="sym-61117"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::~FEaseCurveToolExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 33 · prototype

```
UE::EaseCurveTool::FEaseCurveToolExtender::~FEaseCurveToolExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61100)

<a id="sym-61118"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetModularFeatureName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 35 · prototype

```
FName UE::EaseCurveTool::FEaseCurveToolExtender::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-0062.md#sym-61104)

<a id="sym-61119"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 44 · prototype

```
UE_API FName UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61105)

Комментарий исходника

```
Retrieves the unique name for the provided Sequencer instance.
The tool instance name is based on its associated sequencer settings
object name. This provides a unique instance name for each Sequencer type.
@param InSequencer The Sequencer instance for which the name is being retrieved.
@return The name of the tool instance if available; otherwise, NAME_None.
```

<a id="sym-61120"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 45 · prototype

```
UE_API FName UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstanceId(const FEaseCurveTool & InTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61106)

<a id="sym-61121"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 47 · prototype

```
UE_API TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::GetToolInstance(const FName InToolId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61107)

<a id="sym-61122"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 50 · prototype

```
UE_API TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstance(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61108)

Комментарий исходника

```
Find the tool instance associated with the given Sequencer instance
```

<a id="sym-61123"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstanceByCurveEditor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 52 · prototype

```
UE_API TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveToolExtender::FindToolInstanceByCurveEditor(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-0062.md#sym-61109)

<a id="sym-61124"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::MakeQuickPresetMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolExtender::MakeQuickPresetMenu(const FName InToolId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61114)

<a id="sym-61125"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::FindOrAddToolInstance_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 70 · prototype

```
FEaseCurveToolInstance * UE::EaseCurveTool::FEaseCurveToolExtender::FindOrAddToolInstance_Internal(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61101)

<a id="sym-61126"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerCreated

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 72 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61102)

<a id="sym-61127"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerClosed

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 73 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolExtender::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer,const FName InToolId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61103)

<a id="sym-61128"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 75 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarExtension(FEaseCurveToolInstance & InToolInstance)
```

[Разбор связанной реализации](symbols-0062.md#sym-61110)

<a id="sym-61129"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::RemoveSidebarExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 76 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolExtender::RemoveSidebarExtension(FEaseCurveToolInstance & InToolInstance)
```

[Разбор связанной реализации](symbols-0062.md#sym-61111)

<a id="sym-61130"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 78 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolExtender::AddSidebarWidget(FMenuBuilder & MenuBuilder,const FName InToolId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61112)

<a id="sym-61131"></a>

## UE::EaseCurveTool::FEaseCurveToolExtender::GetSidebarVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolExtender.h, строка 80 · prototype

```
EVisibility UE::EaseCurveTool::FEaseCurveToolExtender::GetSidebarVisibility(const FName InToolId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61113)

<a id="sym-61132"></a>

## FEaseCurveToolModule::StartupModule

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 12 · function

```
void FEaseCurveToolModule::StartupModule()
```

AST · строки 12–24

```
14 Объявляет — using namespace UE::EaseCurveTool;
16 Вызывает FEaseCurveToolCommands::Register()
19 Вызывает FEaseCurveStyle::Get()
20 Вызывает FEaseCurveToolExtender::Get()
22 Вызывает RegisterContentBrowserExtender()
23 Вызывает RegisterCurveEditorExtender()
```

<a id="sym-61133"></a>

## FEaseCurveToolModule::ShutdownModule

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 26 · function

```
void FEaseCurveToolModule::ShutdownModule()
```

AST · строки 26–32

```
28 Вызывает UnregisterCurveEditorExtender()
29 Вызывает UnregisterContentBrowserExtender()
31 Вызывает FEaseCurveToolCommands::Unregister()
```

<a id="sym-61134"></a>

## FEaseCurveToolModule::RegisterContentBrowserExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 34 · function

```
void FEaseCurveToolModule::RegisterContentBrowserExtender()
```

AST · строки 34–43

```
36 Объявляет — static FDelayedAutoRegisterHelper DelayedAutoRegister(EDelayedRegisterRunPhase::EndOfEngineInit, [] { UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus(); })); });
```

<a id="sym-61135"></a>

## FEaseCurveToolModule::RegisterContentBrowserExtender::__anondc0d6f070102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 37 · function

```
FEaseCurveToolModule::RegisterContentBrowserExtender::__anondc0d6f070102
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — []
38 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus(); }))
```

<a id="sym-61136"></a>

## FEaseCurveToolModule::RegisterContentBrowserExtender::__anondc0d6f070102::__anondc0d6f070202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 39 · function

```
FEaseCurveToolModule::RegisterContentBrowserExtender::__anondc0d6f070102::__anondc0d6f070202()
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Вызывает UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus()
```

<a id="sym-61137"></a>

## FEaseCurveToolModule::UnregisterContentBrowserExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 45 · function

```
void FEaseCurveToolModule::UnregisterContentBrowserExtender()
```

Передаёт управление UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus()
```

<a id="sym-61138"></a>

## FEaseCurveToolModule::RegisterCurveEditorExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 50 · function

```
void FEaseCurveToolModule::RegisterCurveEditorExtender()
```

AST · строки 50–65

```
52 Объявляет — using namespace UE::EaseCurveTool;
54 Объявляет — ICurveEditorModule* const CurveEditorModule = FModuleManager::GetModulePtr<ICurveEditorModule>(TEXT("CurveEditor"));
55 Если (!CurveEditorModule)
57   Завершает вызов без значения
60 Записывает в CurveEditorExtenderHandle значение CurveEditorModule->RegisterEditorExtension( FOnCreateCurveEditorExtension::CreateLambda([](const TWeakPtr<FCurveEditor> InCurveEditor) { return MakeShared<FEaseCurveEditorExtension>(InCurveEditor); }))
```

<a id="sym-61139"></a>

## FEaseCurveToolModule::RegisterCurveEditorExtender::__anondc0d6f070302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 62 · function

```
FEaseCurveToolModule::RegisterCurveEditorExtender::__anondc0d6f070302(const TWeakPtr<FCurveEditor> InCurveEditor)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает MakeShared<FEaseCurveEditorExtension>(InCurveEditor)
```

<a id="sym-61140"></a>

## FEaseCurveToolModule::UnregisterCurveEditorExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.cpp, строка 67 · function

```
void FEaseCurveToolModule::UnregisterCurveEditorExtender()
```

AST · строки 67–80

```
69 Если (!CurveEditorExtenderHandle.IsValid())
71   Завершает вызов без значения
74 Если (ICurveEditorModule* const CurveEditorModule = FModuleManager::GetModulePtr<ICurveEditorModule>(TEXT("CurveEditor")))
76   Вызывает CurveEditorModule->UnregisterEditorExtension(CurveEditorExtenderHandle)
79 Вызывает CurveEditorExtenderHandle.Reset()
```

<a id="sym-61141"></a>

## FEaseCurveToolModule::StartupModule

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 12 · prototype

```
void FEaseCurveToolModule::StartupModule()
```

[Разбор связанной реализации](symbols-0062.md#sym-61132)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-61142"></a>

## FEaseCurveToolModule::ShutdownModule

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 13 · prototype

```
void FEaseCurveToolModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0062.md#sym-61133)

<a id="sym-61143"></a>

## FEaseCurveToolModule::RegisterContentBrowserExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 17 · prototype

```
void FEaseCurveToolModule::RegisterContentBrowserExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61134)

<a id="sym-61144"></a>

## FEaseCurveToolModule::UnregisterContentBrowserExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 18 · prototype

```
void FEaseCurveToolModule::UnregisterContentBrowserExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61137)

<a id="sym-61145"></a>

## FEaseCurveToolModule::RegisterCurveEditorExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 20 · prototype

```
void FEaseCurveToolModule::RegisterCurveEditorExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61138)

<a id="sym-61146"></a>

## FEaseCurveToolModule::UnregisterCurveEditorExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolModule.h, строка 21 · prototype

```
void FEaseCurveToolModule::UnregisterCurveEditorExtender()
```

[Разбор связанной реализации](symbols-0062.md#sym-61140)

<a id="sym-61147"></a>

## UEaseCurveToolSettings::UEaseCurveToolSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.cpp, строка 7 · function

```
UEaseCurveToolSettings::UEaseCurveToolSettings()
```

AST · строки 7–15

```
9 Записывает в CategoryName значение TEXT("Sequencer")
10 Записывает в SectionName значение TEXT("Ease Curve Tool")
12 Записывает в DefaultPresetLibrary значение FSoftObjectPath(TEXT("/EaseCurveTool/DefaultPresetLibrary.DefaultPresetLibrary"))
14 Записывает в NewPresetCategory значение LOCTEXT("NewPresetCategory", "Custom")
```

<a id="sym-61148"></a>

## UEaseCurveToolSettings::UEaseCurveToolSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 18 · prototype

```
UEaseCurveToolSettings::UEaseCurveToolSettings()
```

[Разбор связанной реализации](symbols-0062.md#sym-61147)

<a id="sym-61149"></a>

## UEaseCurveToolSettings::ShouldShowInSidebar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 20 · function

```
bool UEaseCurveToolSettings::ShouldShowInSidebar() const
```

AST · строки 20–20

```
20 Возвращает bShowInSidebar
```

<a id="sym-61150"></a>

## UEaseCurveToolSettings::SetShowInSidebar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 21 · function

```
void UEaseCurveToolSettings::SetShowInSidebar(const bool bInSpawnInTabWindow)
```

Выполняет присваивание bShowInSidebar из bInSpawnInTabWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в bShowInSidebar значение bInSpawnInTabWindow
```

<a id="sym-61151"></a>

## UEaseCurveToolSettings::ToggleShowInSidebar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 22 · function

```
void UEaseCurveToolSettings::ToggleShowInSidebar()
```

AST · строки 22–22

```
22 Записывает в bShowInSidebar значение !bShowInSidebar
```

<a id="sym-61152"></a>

## UEaseCurveToolSettings::IsToolVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 24 · function

```
bool UEaseCurveToolSettings::IsToolVisible() const
```

AST · строки 24–24

```
24 Возвращает bToolTabVisible
```

<a id="sym-61153"></a>

## UEaseCurveToolSettings::SetToolVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 25 · function

```
void UEaseCurveToolSettings::SetToolVisible(const bool bInVisible)
```

Выполняет присваивание bToolTabVisible из bInVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bToolTabVisible значение bInVisible
```

<a id="sym-61154"></a>

## UEaseCurveToolSettings::ShouldShowCurveEditorToolbar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 27 · function

```
bool UEaseCurveToolSettings::ShouldShowCurveEditorToolbar() const
```

AST · строки 27–27

```
27 Возвращает bShowCurveEditorToolbarButton
```

<a id="sym-61155"></a>

## UEaseCurveToolSettings::SetShowCurveEditorToolbar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 28 · function

```
void UEaseCurveToolSettings::SetShowCurveEditorToolbar(const bool bInShowCurveEditorToolbarButton)
```

Выполняет присваивание bShowCurveEditorToolbarButton из bInShowCurveEditorToolbarButton. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bShowCurveEditorToolbarButton значение bInShowCurveEditorToolbarButton
```

<a id="sym-61156"></a>

## UEaseCurveToolSettings::ToggleShowCurveEditorToolbar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 29 · function

```
void UEaseCurveToolSettings::ToggleShowCurveEditorToolbar()
```

AST · строки 29–29

```
29 Записывает в bShowCurveEditorToolbarButton значение !bShowCurveEditorToolbarButton
```

<a id="sym-61157"></a>

## UEaseCurveToolSettings::GetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 31 · function

```
TObjectPtr<UEaseCurveLibrary> UEaseCurveToolSettings::GetPresetLibrary() const
```

Возвращает результат DefaultPresetLibrary.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает DefaultPresetLibrary.LoadSynchronous()
```

<a id="sym-61158"></a>

## UEaseCurveToolSettings::SetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 32 · function

```
void UEaseCurveToolSettings::SetPresetLibrary(const TObjectPtr<UEaseCurveLibrary> & InWeakPresetLibrary)
```

Выполняет присваивание DefaultPresetLibrary из InWeakPresetLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в DefaultPresetLibrary значение InWeakPresetLibrary
```

<a id="sym-61159"></a>

## UEaseCurveToolSettings::GetNewPresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 34 · function

```
FText UEaseCurveToolSettings::GetNewPresetCategory() const
```

AST · строки 34–34

```
34 Возвращает NewPresetCategory
```

<a id="sym-61160"></a>

## UEaseCurveToolSettings::SetNewPresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 35 · function

```
void UEaseCurveToolSettings::SetNewPresetCategory(const FText & InNewPresetCategory)
```

Выполняет присваивание NewPresetCategory из InNewPresetCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в NewPresetCategory значение InNewPresetCategory
```

<a id="sym-61161"></a>

## UEaseCurveToolSettings::GetQuickEaseTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 37 · function

```
FString UEaseCurveToolSettings::GetQuickEaseTangents() const
```

AST · строки 37–37

```
37 Возвращает QuickEaseTangents
```

<a id="sym-61162"></a>

## UEaseCurveToolSettings::SetQuickEaseTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 38 · function

```
void UEaseCurveToolSettings::SetQuickEaseTangents(const FString & InTangents)
```

Выполняет присваивание QuickEaseTangents из InTangents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в QuickEaseTangents значение InTangents
```

<a id="sym-61163"></a>

## UEaseCurveToolSettings::GetGraphSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 40 · function

```
int32 UEaseCurveToolSettings::GetGraphSize() const
```

AST · строки 40–40

```
40 Возвращает GraphSize
```

<a id="sym-61164"></a>

## UEaseCurveToolSettings::SetGraphSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 41 · function

```
void UEaseCurveToolSettings::SetGraphSize(const int32 InSize)
```

Выполняет присваивание GraphSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в GraphSize значение InSize
```

<a id="sym-61165"></a>

## UEaseCurveToolSettings::GetGridSnap

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 43 · function

```
bool UEaseCurveToolSettings::GetGridSnap() const
```

AST · строки 43–43

```
43 Возвращает bGridSnap
```

<a id="sym-61166"></a>

## UEaseCurveToolSettings::SetGridSnap

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 44 · function

```
void UEaseCurveToolSettings::SetGridSnap(const bool bInGridSnap)
```

Выполняет присваивание bGridSnap из bInGridSnap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bGridSnap значение bInGridSnap
```

<a id="sym-61167"></a>

## UEaseCurveToolSettings::ToggleGridSnap

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 45 · function

```
void UEaseCurveToolSettings::ToggleGridSnap()
```

AST · строки 45–45

```
45 Записывает в bGridSnap значение !bGridSnap
```

<a id="sym-61168"></a>

## UEaseCurveToolSettings::GetGridSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 47 · function

```
int32 UEaseCurveToolSettings::GetGridSize() const
```

AST · строки 47–47

```
47 Возвращает GridSize
```

<a id="sym-61169"></a>

## UEaseCurveToolSettings::SetGridSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 48 · function

```
void UEaseCurveToolSettings::SetGridSize(const int32 InSize)
```

Выполняет присваивание GridSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в GridSize значение InSize
```

<a id="sym-61170"></a>

## UEaseCurveToolSettings::GetAutoZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 50 · function

```
bool UEaseCurveToolSettings::GetAutoZoomToFit() const
```

AST · строки 50–50

```
50 Возвращает bAutoZoomToFit
```

<a id="sym-61171"></a>

## UEaseCurveToolSettings::SetAutoZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 51 · function

```
void UEaseCurveToolSettings::SetAutoZoomToFit(const bool bInAutoZoomToFit)
```

Выполняет присваивание bAutoZoomToFit из bInAutoZoomToFit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bAutoZoomToFit значение bInAutoZoomToFit
```

<a id="sym-61172"></a>

## UEaseCurveToolSettings::ToggleAutoZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 52 · function

```
void UEaseCurveToolSettings::ToggleAutoZoomToFit()
```

AST · строки 52–52

```
52 Записывает в bAutoZoomToFit значение !bAutoZoomToFit
```

<a id="sym-61173"></a>

## UEaseCurveToolSettings::GetAutoFlipTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 54 · function

```
bool UEaseCurveToolSettings::GetAutoFlipTangents() const
```

AST · строки 54–54

```
54 Возвращает bAutoFlipTangents
```

<a id="sym-61174"></a>

## UEaseCurveToolSettings::SetAutoFlipTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 55 · function

```
void UEaseCurveToolSettings::SetAutoFlipTangents(const bool bInAutoFlipTangents)
```

Выполняет присваивание bAutoFlipTangents из bInAutoFlipTangents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в bAutoFlipTangents значение bInAutoFlipTangents
```

<a id="sym-61175"></a>

## UEaseCurveToolSettings::ToggleAutoFlipTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSettings.h, строка 56 · function

```
void UEaseCurveToolSettings::ToggleAutoFlipTangents()
```

AST · строки 56–56

```
56 Записывает в bAutoFlipTangents значение !bAutoFlipTangents
```

<a id="sym-61176"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::FEaseCurveToolSidebarSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 17 · function

```
UE::EaseCurveTool::FEaseCurveToolSidebarSection::FEaseCurveToolSidebarSection(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 17–20

```
18 Инициализирует — : WeakSequencer(InSequencer)
19 Пустое тело функции.
```

<a id="sym-61177"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetUniqueId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 22 · function

```
FName UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetUniqueId() const
```

AST · строки 22–25

```
24 Возвращает UniqueId
```

<a id="sym-61178"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 27 · function

```
FName UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionId() const
```

Возвращает результат TEXT с аргументами "Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("Selection")
```

<a id="sym-61179"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionDisplayText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 32 · function

```
FText UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "EaseCurveToolLabel", "Ease Curve Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("EaseCurveToolLabel", "Ease Curve Tool")
```

<a id="sym-61180"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::ShouldShowSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 37 · function

```
bool UE::EaseCurveTool::FEaseCurveToolSidebarSection::ShouldShowSection() const
```

AST · строки 37–55

```
39 Если (const UEaseCurveToolSettings* const EaseCurveToolSettings = GetDefault<UEaseCurveToolSettings>())
41   Если (!EaseCurveToolSettings->ShouldShowInSidebar())
43     Возвращает false
46   Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
48     Если (const TSharedPtr<FEaseCurveTool> ToolInstance = FEaseCurveToolExtender::Get().FindToolInstance(Sequencer.ToSharedRef()))
50       Возвращает !ToolInstance->IsToolTabVisible()
54 Возвращает false
```

<a id="sym-61181"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSortOrder

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 57 · function

```
int32 UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSortOrder() const
```

AST · строки 57–60

```
59 Возвращает -1
```

<a id="sym-61182"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::CreateContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.cpp, строка 62 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolSidebarSection::CreateContentWidget()
```

AST · строки 62–72

```
64 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
66   Если (const TSharedPtr<FEaseCurveTool> Tool = FEaseCurveToolExtender::FindToolInstance(Sequencer.ToSharedRef()))
68     Возвращает Tool->GenerateWidget()
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-61183"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::FEaseCurveToolSidebarSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 21 · prototype

```
UE::EaseCurveTool::FEaseCurveToolSidebarSection::FEaseCurveToolSidebarSection(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61176)

<a id="sym-61184"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetUniqueId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 24 · prototype

```
FName UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61177)

Комментарий исходника

```
~ Begin ISidebarDrawerContent
```

<a id="sym-61185"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 25 · prototype

```
FName UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionId() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61178)

<a id="sym-61186"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionDisplayText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 26 · prototype

```
FText UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSectionDisplayText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61179)

<a id="sym-61187"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::ShouldShowSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 27 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolSidebarSection::ShouldShowSection() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61180)

<a id="sym-61188"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSortOrder

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 28 · prototype

```
int32 UE::EaseCurveTool::FEaseCurveToolSidebarSection::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61181)

<a id="sym-61189"></a>

## UE::EaseCurveTool::FEaseCurveToolSidebarSection::CreateContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolSidebarSection.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolSidebarSection::CreateContentWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61182)

<a id="sym-61190"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::FEaseCurveToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 19 · function

```
UE::EaseCurveTool::FEaseCurveToolTab::FEaseCurveToolTab(FEaseCurveTool & InOwnerTool)
```

AST · строки 19–22

```
20 Инициализирует — : OwnerTool(InOwnerTool)
21 Пустое тело функции.
```

<a id="sym-61191"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::Init

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 24 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::Init()
```

AST · строки 24–29

```
26 Записывает в bShuttingDown значение false
28 Вызывает RegisterToolTab()
```

<a id="sym-61192"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::Shutdown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 31 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::Shutdown()
```

AST · строки 31–37

```
33 Записывает в bShuttingDown значение true
35 Вызывает CloseToolTab()
36 Вызывает UnregisterToolTab()
```

<a id="sym-61193"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ShouldShowToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 39 · function

```
bool UE::EaseCurveTool::FEaseCurveToolTab::ShouldShowToolTab() const
```

AST · строки 39–46

```
41 Если (const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>())
43   Возвращает ToolSettings->IsToolVisible()
45 Возвращает false
```

<a id="sym-61194"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::IsToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 48 · function

```
bool UE::EaseCurveTool::FEaseCurveToolTab::IsToolTabVisible() const
```

AST · строки 48–56

```
50 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
52   Объявляет — const TSharedPtr<SDockTab> LiveTab = TabManager->FindExistingLiveTab(ToolTabId);
53   Возвращает LiveTab.IsValid()
55 Возвращает false
```

<a id="sym-61195"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ShowHideToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 58 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::ShowHideToolTab(const bool bInVisible)
```

AST · строки 58–71

```
60 Если (bInVisible)
62   Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
64     Вызывает TabManager->TryInvokeTab(ToolTabId)
67 Иначе
69   Вызывает CloseToolTab()
```

<a id="sym-61196"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ToggleToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 73 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::ToggleToolTabVisible()
```

AST · строки 73–76

```
75 Вызывает ShowHideToolTab(!IsToolTabVisible())
```

<a id="sym-61197"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::StaticToolTabId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 78 · function

```
FName UE::EaseCurveTool::FEaseCurveToolTab::StaticToolTabId(const ISequencer & InSequencer)
```

AST · строки 78–89

```
80 Объявляет — const FString DefaultTabId = TEXT("EaseCurveTool");
82 Если (const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>())
84   Объявляет — const FString TabName = DefaultTabId + TEXT(".") + ToolSettings->GetName();
85   Возвращает *TabName
88 Возвращает *DefaultTabId
```

<a id="sym-61198"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetToolkitHost

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 91 · function

```
TSharedPtr<IToolkitHost> UE::EaseCurveTool::FEaseCurveToolTab::GetToolkitHost() const
```

AST · строки 91–98

```
93 Если (const TSharedPtr<ISequencer> SequencerHost = OwnerTool.GetSequencer())
95   Возвращает SequencerHost->GetToolkitHost()
97 Возвращает nullptr
```

<a id="sym-61199"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetTabManager

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 100 · function

```
TSharedPtr<FTabManager> UE::EaseCurveTool::FEaseCurveToolTab::GetTabManager() const
```

AST · строки 100–107

```
102 Если (const TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
104   Возвращает ToolkitHost->GetTabManager()
106 Возвращает nullptr
```

<a id="sym-61200"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetSequencerSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 109 · function

```
USequencerSettings * UE::EaseCurveTool::FEaseCurveToolTab::GetSequencerSettings() const
```

AST · строки 109–116

```
111 Если (const TSharedPtr<ISequencer> SequencerHost = OwnerTool.GetSequencer())
113   Возвращает SequencerHost->GetSequencerSettings()
115 Возвращает nullptr
```

<a id="sym-61201"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::RegisterToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 118 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::RegisterToolTab()
```

AST · строки 118–151

```
120 Объявляет — static bool bAlreadyDoneOnce = false;
122 Если (bAlreadyDoneOnce || !ToolTabId.IsNone())
124   Завершает вызов без значения
127 Объявляет — const TSharedPtr<ISequencer> Sequencer = OwnerTool.GetSequencer();
128 Если (!Sequencer.IsValid())
130   Завершает вызов без значения
133 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
134 Если (!TabManager.IsValid())
136   Завершает вызов без значения
139 Если (TabManager->HasTabSpawner(ToolTabId))
141   Завершает вызов без значения
144 Записывает в ToolTabId значение StaticToolTabId(*Sequencer)
146 Вызывает TabManager->RegisterTabSpawner(ToolTabId, FOnSpawnTab::CreateSP(this, &FEaseCurveToolTab::SpawnToolTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .SetDisplayName(LOCTEXT("EaseCurveToolTab", "Ease Curve Tool")) .SetIcon(FSlateIcon(FEaseCurveStyle::Get().GetStyleSetName(), TEXT("Icon.Tab")))
150 Записывает в bAlreadyDoneOnce значение true
```

<a id="sym-61202"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::UnregisterToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 153 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::UnregisterToolTab()
```

AST · строки 153–159

```
155 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
157   Вызывает TabManager->UnregisterTabSpawner(ToolTabId)
```

<a id="sym-61203"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 161 · function

```
TSharedRef<SDockTab> UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab(const FSpawnTabArgs & InArgs)
```

AST · строки 161–192

```
163 Объявляет — const TSharedRef<SDockTab> ToolTab = SNew(SDockTab) .ShouldAutosize(false) .OnTabClosed_Lambda([this](const TSharedRef<SDockTab> InDockTab) { UEaseCurveToolSettings* const ToolSettings = GetMutableDefault<UEaseCurveToolSettings>(); if (ToolSettings && !bShuttingDown) { ToolSettings->SetToolVisible(false); } VisibilityChangedDelegate.Broadcast(false); }) [ SNew(SBox) .MinDesiredWidth(100.f) .MinDesiredHeight(100.f) [ OwnerTool.GenerateWidget() ] ];
184 Если (UEaseCurveToolSettings* const ToolSettings = GetMutableDefault<UEaseCurveToolSettings>())
186   Вызывает ToolSettings->SetToolVisible(true)
189 Вызывает VisibilityChangedDelegate.Broadcast(true)
191 Возвращает ToolTab
```

<a id="sym-61204"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab::__anon6fbe25780102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 166 · function

```
UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab::__anon6fbe25780102(const TSharedRef<SDockTab> InDockTab)
```

Лямбда AST · строки 166–174

```
165 Захват лямбды — [this]
167 Объявляет — UEaseCurveToolSettings* const ToolSettings = GetMutableDefault<UEaseCurveToolSettings>();
168 Если (ToolSettings && !bShuttingDown)
170   Вызывает ToolSettings->SetToolVisible(false)
173 Вызывает VisibilityChangedDelegate.Broadcast(false)
```

<a id="sym-61205"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::CloseToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.cpp, строка 194 · function

```
void UE::EaseCurveTool::FEaseCurveToolTab::CloseToolTab()
```

AST · строки 194–209

```
196 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
197 Если (!TabManager.IsValid())
199   Завершает вызов без значения
202 Объявляет — const TSharedPtr<SDockTab> LiveTab = TabManager->FindExistingLiveTab(ToolTabId);
203 Если (!LiveTab.IsValid())
205   Завершает вызов без значения
208 Вызывает LiveTab->RequestCloseTab()
```

<a id="sym-61206"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 22 · prototype

```
UE::EaseCurveTool::FEaseCurveToolTab::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisibilityChanged,const bool)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibilityChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-61207"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::StaticToolTabId

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 26 · prototype

```
FName UE::EaseCurveTool::FEaseCurveToolTab::StaticToolTabId(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61197)

Комментарий исходника

```
@return Returns the auto generated tool tab id using the passed in ISequencer.
Tool tab ids are based on the sequencer instance settings name.
```

<a id="sym-61208"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::FEaseCurveToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 28 · prototype

```
UE::EaseCurveTool::FEaseCurveToolTab::FEaseCurveToolTab(FEaseCurveTool & InOwnerTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61190)

<a id="sym-61209"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::Init

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 30 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::Init()
```

[Разбор связанной реализации](symbols-0062.md#sym-61191)

<a id="sym-61210"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::Shutdown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 31 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::Shutdown()
```

[Разбор связанной реализации](symbols-0062.md#sym-61192)

<a id="sym-61211"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ShouldShowToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 34 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolTab::ShouldShowToolTab() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61193)

Комментарий исходника

```
@return True if the USequencerSettings setting for the tool is set to visible
```

<a id="sym-61212"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::IsToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 37 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolTab::IsToolTabVisible() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61194)

Комментарий исходника

```
@return True if the tool tab is visible
```

<a id="sym-61213"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ShowHideToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 40 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::ShowHideToolTab(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0062.md#sym-61195)

Комментарий исходника

```
Shows or hides the tool tab and toggles the state in the saved settings
```

<a id="sym-61214"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::ToggleToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 42 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::ToggleToolTabVisible()
```

[Разбор связанной реализации](symbols-0062.md#sym-61196)

<a id="sym-61215"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::OnVisibilityChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 44 · function

```
FOnVisibilityChanged & UE::EaseCurveTool::FEaseCurveToolTab::OnVisibilityChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает VisibilityChangedDelegate
```

<a id="sym-61216"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetToolkitHost

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 47 · prototype

```
TSharedPtr<IToolkitHost> UE::EaseCurveTool::FEaseCurveToolTab::GetToolkitHost() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61198)

<a id="sym-61217"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetTabManager

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 48 · prototype

```
TSharedPtr<FTabManager> UE::EaseCurveTool::FEaseCurveToolTab::GetTabManager() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61199)

<a id="sym-61218"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::GetSequencerSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 49 · prototype

```
USequencerSettings * UE::EaseCurveTool::FEaseCurveToolTab::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61200)

<a id="sym-61219"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::RegisterToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 51 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::RegisterToolTab()
```

[Разбор связанной реализации](symbols-0062.md#sym-61201)

<a id="sym-61220"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::UnregisterToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 52 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::UnregisterToolTab()
```

[Разбор связанной реализации](symbols-0062.md#sym-61202)

<a id="sym-61221"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 54 · prototype

```
TSharedRef<SDockTab> UE::EaseCurveTool::FEaseCurveToolTab::SpawnToolTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0062.md#sym-61203)

<a id="sym-61222"></a>

## UE::EaseCurveTool::FEaseCurveToolTab::CloseToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolTab.h, строка 55 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolTab::CloseToolTab()
```

[Разбор связанной реализации](symbols-0062.md#sym-61205)

<a id="sym-61223"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::GetToolPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 14 · function

```
UEaseCurveLibrary * UE::EaseCurveTool::FEaseCurveToolUtils::GetToolPresetLibrary(const TWeakPtr<FEaseCurveTool> & InWeakTool)
```

AST · строки 14–21

```
16 Если (const TSharedPtr<FEaseCurveTool> Tool = InWeakTool.Pin())
18   Возвращает Tool->GetPresetLibrary()
20 Возвращает nullptr
```

<a id="sym-61224"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::CompareCurveEditorSelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 23 · function

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::CompareCurveEditorSelections(const FCurveEditorSelection & InSelectionA,const FCurveEditorSelection & InSelectionB)
```

AST · строки 23–51

```
25 Объявляет — const TMap<FCurveModelID, FKeyHandleSet> SelectionMapA = InSelectionA.GetAll();
26 Объявляет — const TMap<FCurveModelID, FKeyHandleSet> SelectionMapB = InSelectionB.GetAll();
28 Если (SelectionMapA.Num() != SelectionMapB.Num())
30   Возвращает false
33 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& PairA : SelectionMapA)
35   Объявляет — const FKeyHandleSet* const KeySetB = SelectionMapB.Find(PairA.Key);
36   Если (!KeySetB || KeySetB->Num() != PairA.Value.Num())
38     Возвращает false
41   Перебор — for (const FKeyHandle& KeyHandle : PairA.Value.AsArray())
43     Если (!KeySetB->Contains(KeyHandle, ECurvePointType::Key))
45       Возвращает false
50 Возвращает true
```

<a id="sym-61225"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::GetCurveEditorFromSequencer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 53 · function

```
TSharedPtr<FCurveEditor> UE::EaseCurveTool::FEaseCurveToolUtils::GetCurveEditorFromSequencer(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 53–69

```
55 Объявляет — using namespace Sequencer;
57 Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer->GetViewModel())
59   Если (const FViewModelPtr RootModel = ViewModel->GetRootModel())
61     Если (FCurveEditorExtension* const CurveEditorExtension = ViewModel->CastDynamic<FCurveEditorExtension>())
63       Возвращает CurveEditorExtension->GetCurveEditor()
68 Возвращает nullptr
```

<a id="sym-61226"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::FindChannelHandleFromCurveModel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 71 · function

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::FindChannelHandleFromCurveModel(const FCurveModel & InCurveModel,FMovieSceneChannelHandle & OutChannelHandle)
```

AST · строки 71–102

```
73 Объявляет — UMovieSceneSection* const Section = InCurveModel.GetOwningObjectOrOuter<UMovieSceneSection>();
74 Если (!Section)
76   Возвращает false
79 Объявляет — const void* RawCurve = InCurveModel.GetCurve();
80 Если (!RawCurve)
82   Возвращает false
85 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
86 Объявляет — const TWeakPtr<FMovieSceneChannelProxy> WeakProxy = ChannelProxy.AsWeak();
88 Перебор — for (const FMovieSceneChannelEntry& Entry : ChannelProxy.GetAllEntries())
90   Объявляет — const TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
91   Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
93     Если (Channels[Index] == RawCurve)
95       Записывает в OutChannelHandle значение FMovieSceneChannelHandle(WeakProxy, Entry.GetChannelTypeName(), Index)
96       Возвращает true
101 Возвращает false
```

<a id="sym-61227"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 104 · function

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FRichCurveKey & InKey)
```

AST · строки 104–109

```
106 Возвращает InKey.TangentMode == RCTM_Break && InKey.TangentWeightMode == RCTWM_WeightedBoth && InKey.InterpMode == RCIM_Cubic
```

<a id="sym-61228"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 111 · function

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FMovieSceneDoubleValue & InValue)
```

AST · строки 111–116

```
113 Возвращает InValue.TangentMode == RCTM_Break && InValue.Tangent.TangentWeightMode == RCTWM_WeightedBoth && InValue.InterpMode == RCIM_Cubic
```

<a id="sym-61229"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.cpp, строка 118 · function

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FMovieSceneFloatValue & InValue)
```

AST · строки 118–123

```
120 Возвращает InValue.TangentMode == RCTM_Break && InValue.Tangent.TangentWeightMode == RCTWM_WeightedBoth && InValue.InterpMode == RCIM_Cubic
```

<a id="sym-61230"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::GetToolPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 22 · prototype

```
UEaseCurveLibrary * UE::EaseCurveTool::FEaseCurveToolUtils::GetToolPresetLibrary(const TWeakPtr<FEaseCurveTool> & InWeakTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61223)

<a id="sym-61231"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::CompareCurveEditorSelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 25 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::CompareCurveEditorSelections(const FCurveEditorSelection & InSelectionA,const FCurveEditorSelection & InSelectionB)
```

[Разбор связанной реализации](symbols-0062.md#sym-61224)

Комментарий исходника

```
Returns True if the curve editor selections match
```

<a id="sym-61232"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::GetCurveEditorFromSequencer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 27 · prototype

```
TSharedPtr<FCurveEditor> UE::EaseCurveTool::FEaseCurveToolUtils::GetCurveEditorFromSequencer(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0062.md#sym-61225)

<a id="sym-61233"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::FindChannelHandleFromCurveModel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 29 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::FindChannelHandleFromCurveModel(const FCurveModel & InCurveModel,FMovieSceneChannelHandle & OutChannelHandle)
```

[Разбор связанной реализации](symbols-0062.md#sym-61226)

<a id="sym-61234"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 31 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FRichCurveKey & InKey)
```

[Разбор связанной реализации](symbols-0062.md#sym-61227)

<a id="sym-61235"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 32 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FMovieSceneDoubleValue & InValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61228)

<a id="sym-61236"></a>

## UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveToolUtils.h, строка 33 · prototype

```
bool UE::EaseCurveTool::FEaseCurveToolUtils::HasWeightedBrokenTangents(const FMovieSceneFloatValue & InValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61229)

<a id="sym-61237"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::FCurveEditorToolBarMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 21 · function

```
UE::EaseCurveTool::FCurveEditorToolBarMenu::FCurveEditorToolBarMenu(const TWeakPtr<FEaseCurveTool> & InWeakTool)
```

AST · строки 21–24

```
22 Инициализирует — : WeakTool(InWeakTool)
23 Пустое тело функции.
```

<a id="sym-61238"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 26 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget()
```

AST · строки 26–58

```
28 Объявляет — const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin();
29 Если (!Tool.IsValid())
31   Возвращает SNullWidget::NullWidget
34 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
35 Если (!ToolMenus)
37   Возвращает SNullWidget::NullWidget
40 Если (!ToolMenus->IsMenuRegistered(MenuName))
42   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
43   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (UEaseCurveToolMenuContext* const Context = InMenu->FindContext<UEaseCurveToolMenuContext>()) { Context->OnPopulateMenu.ExecuteIfBound(InMenu); } }))
52 Объявляет — UEaseCurveToolMenuContext* const ContextObject = NewObject<UEaseCurveToolMenuContext>();
53 Вызывает ContextObject->Init(WeakTool)
54 Записывает в ContextObject->OnPopulateMenu значение UEaseCurveToolMenuContext::FOnPopulateMenu::CreateRaw(this, &FCurveEditorToolBarMenu::PopulateMenu)
56 Объявляет — FToolMenuContext MenuContext(Tool->GetCommandList(), nullptr, ContextObject);
57 Возвращает ToolMenus->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-61239"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget::__anon216f478b0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 44 · function

```
UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget::__anon216f478b0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [this]
45 Если (UEaseCurveToolMenuContext* const Context = InMenu->FindContext<UEaseCurveToolMenuContext>())
47   Вызывает Context->OnPopulateMenu.ExecuteIfBound(InMenu)
```

<a id="sym-61240"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::PopulateMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 60 · function

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 60–98

```
62 Если (!InMenu)
64   Завершает вызов без значения
67 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = WeakTool.Pin();
68 Если (!ToolInstance.IsValid())
70   Завершает вызов без значения
73 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("EaseCurveTool"), LOCTEXT("EaseCurveToolActions", "Ease Curve Tool Actions"));
75 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("Library") , SNew(SEaseCurveLibraryComboBox, ToolInstance.ToSharedRef()) , FText::GetEmpty()))
79 Объявляет — const TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateSP(this, &FCurveEditorToolBarMenu::GetVisibilityForLibrary);
81 Объявляет — FToolMenuEntry& SeparatorEntry = Section.AddSeparator(NAME_None);
82 Записывает в SeparatorEntry.Visibility значение VisibilityAttribute
84 Объявляет — FToolMenuEntry AddNewEntry = FToolMenuEntry::InitWidget(TEXT("AddNew") , SNew(SEaseCurveAddNew, ToolInstance.ToSharedRef()) , FText::GetEmpty());
87 Записывает в AddNewEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus"))
88 Записывает в AddNewEntry.Visibility значение VisibilityAttribute
89 Вызывает Section.AddEntry(AddNewEntry)
91 Объявляет — FToolMenuEntry& PresetListEntry = Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("PresetList") , SNew(SEaseCurvePresetList, ToolInstance.ToSharedRef()) .DisplayRate(this, &FCurveEditorToolBarMenu::GetDisplayRate) .OnPresetChanged(this, &FCurveEditorToolBarMenu::HandlePresetChanged) .OnQuickPresetChanged(this, &FCurveEditorToolBarMenu::HandleQuickPresetChanged) , FText::GetEmpty()));
97 Записывает в PresetListEntry.Visibility значение VisibilityAttribute
```

<a id="sym-61241"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 100 · function

```
FFrameRate UE::EaseCurveTool::FCurveEditorToolBarMenu::GetDisplayRate() const
```

AST · строки 100–107

```
102 Если (const TSharedPtr<FEaseCurveTool> ToolInstance = WeakTool.Pin())
104   Возвращает ToolInstance->GetDisplayRate()
106 Возвращает FFrameRate()
```

<a id="sym-61242"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 109 · function

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::HandlePresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 109–140

```
111 Если (!InPreset.IsValid())
113   Завершает вызов без значения
116 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = WeakTool.Pin();
117 Если (!ToolInstance.IsValid())
119   Завершает вызов без значения
122 Если (!ToolInstance->HasCachedKeysToEase())
124   Вызывает ToolInstance->SetEaseCurveTangents(FEaseCurveTangents() , EEaseCurveToolOperation::InOut , /*bInBroadcastUpdate=*/true , /*bInSetSequencerTangents=*/false)
129   Вызывает FEaseCurveTool::ShowNotificationMessage(LOCTEXT("EqualValueKeys", "No different key values!"))
131   Завершает вызов без значения
134 Вызывает ToolInstance->SetEaseCurveTangents(InPreset->Tangents , EEaseCurveToolOperation::InOut , /*bInBroadcastUpdate=*/true , /*bInSetSequencerTangents=*/true)
139 Вызывает ToolInstance->RecordPresetAnalytics(InPreset, TEXT("CurveEditorExtension"))
```

<a id="sym-61243"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::HandleQuickPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 142 · function

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::HandleQuickPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 142–145

```
143 Пустое тело функции.
```

<a id="sym-61244"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GetVisibilityForLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.cpp, строка 147 · function

```
EVisibility UE::EaseCurveTool::FCurveEditorToolBarMenu::GetVisibilityForLibrary() const
```

AST · строки 147–154

```
149 Если (const TSharedPtr<FEaseCurveTool> ToolInstance = WeakTool.Pin())
151   Возвращает (ToolInstance->GetPresetLibrary() != nullptr) ? EVisibility::Visible : EVisibility::Collapsed
153 Возвращает EVisibility::Collapsed
```

<a id="sym-61245"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::FCurveEditorToolBarMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 24 · prototype

```
UE::EaseCurveTool::FCurveEditorToolBarMenu::FCurveEditorToolBarMenu(const TWeakPtr<FEaseCurveTool> & InWeakTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61237)

<a id="sym-61246"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FCurveEditorToolBarMenu::GenerateWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61238)

<a id="sym-61247"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::PopulateMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 29 · prototype

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0062.md#sym-61240)

<a id="sym-61248"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 31 · prototype

```
FFrameRate UE::EaseCurveTool::FCurveEditorToolBarMenu::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61241)

<a id="sym-61249"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 32 · prototype

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::HandlePresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61242)

<a id="sym-61250"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::HandleQuickPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 33 · prototype

```
void UE::EaseCurveTool::FCurveEditorToolBarMenu::HandleQuickPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61243)

<a id="sym-61251"></a>

## UE::EaseCurveTool::FCurveEditorToolBarMenu::GetVisibilityForLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/CurveEditorToolBarMenu.h, строка 35 · prototype

```
EVisibility UE::EaseCurveTool::FCurveEditorToolBarMenu::GetVisibilityForLibrary() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61244)

<a id="sym-61252"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 17 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus()
```

AST · строки 17–32

```
19 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
21 Объявляет — UToolMenu* const AssetContextMenu = ContentBrowser::ExtendToolMenu_AssetContextMenu(UEaseCurveLibrary::StaticClass());
22 Если (!AssetContextMenu)
24   Завершает вызов без значения
27 Объявляет — FToolMenuSection& Section = AssetContextMenu->FindOrAddSection(TEXT("GetAssetActions"));
28 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { AddMenuImportExportSection(InSection); }))
```

<a id="sym-61253"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus::__anon9bcc6e640102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 29 · function

```
UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus::__anon9bcc6e640102(FToolMenuSection& InSection)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Вызывает AddMenuImportExportSection(InSection)
```

<a id="sym-61254"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 34 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus()
```

AST · строки 34–40

```
36 Если (UToolMenus* const ToolMenus = UToolMenus::Get())
38   Вызывает ToolMenus->UnregisterOwnerByName(UE_MODULE_NAME)
```

<a id="sym-61255"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForNoSerializers

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 42 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForNoSerializers(FMenuBuilder & InMenuBuilder)
```

AST · строки 42–49

```
44 Вызывает InMenuBuilder.AddMenuEntry(LOCTEXT("NoSerializersName", "No serializers found") , LOCTEXT("NoSerializersTooltip", "To enable import/export options, a custom serializer should be setup") , FSlateIcon() , FExecuteAction() )
```

<a id="sym-61256"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForSerializer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 51 · function

```
bool UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForSerializer(FMenuBuilder & InMenuBuilder,UEaseCurveSerializer & InSerializer,const bool bInImport,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 51–80

```
56 Если (InSerializer.HasAnyFlags(RF_ClassDefaultObject) && !InSerializer.GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
59   Если (bInImport)
61     Вызывает InMenuBuilder.AddMenuEntry(InSerializer.GetDisplayName(), InSerializer.GetDisplayTooltip(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Import")), FExecuteAction::CreateStatic(&FEaseCurveLibraryMenu::PromptForImport, &InSerializer, InWeakLibraryAssets) )
67   Иначе
69     Вызывает InMenuBuilder.AddMenuEntry(InSerializer.GetDisplayName(), InSerializer.GetDisplayTooltip(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Export")), FExecuteAction::CreateStatic(&FEaseCurveLibraryMenu::PromptForExport, &InSerializer, InWeakLibraryAssets) )
76   Возвращает true
79 Возвращает false
```

<a id="sym-61257"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 82 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection(FToolMenuSection & InSection)
```

AST · строки 82–136

```
84 Объявляет — const UContentBrowserAssetContextMenuContext* const Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
85 Если (!Context)
87   Завершает вызов без значения
90 Объявляет — TSet<TWeakObjectPtr<UEaseCurveLibrary>> WeakLibraryAssets;
92 Перебор — for (const FAssetData& SelectedAsset : Context->SelectedAssets)
94   Если (SelectedAsset.GetClass() == UEaseCurveLibrary::StaticClass())
96     Если (UEaseCurveLibrary* const LibraryAsset = Cast<UEaseCurveLibrary>(SelectedAsset.GetAsset()))
98       Вызывает WeakLibraryAssets.Add(LibraryAsset)
103 Если (WeakLibraryAssets.IsEmpty())
105   Завершает вызов без значения
108 Вызывает InSection.AddSubMenu(TEXT("EaseCurveLibrary_Import") , LOCTEXT("Import", "Import") , LOCTEXT("ImportTooltip", "Import presets to this library from external file sources") , FNewMenuDelegate::CreateStatic(&FEaseCurveLibraryMenu::PopulateImportMenu, WeakLibraryAssets) , false , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Import")))
115 Вызывает InSection.AddSubMenu(TEXT("EaseCurveLibrary_Export") , LOCTEXT("Export", "Export") , LOCTEXT("ExportTooltip", "Export presets from this library to external file sources") , FNewMenuDelegate::CreateStatic(&FEaseCurveLibraryMenu::PopulateExportMenu, WeakLibraryAssets) , false , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Export")))
123 Объявляет — FToolUIAction SetToDefaultPresetsAction;
124 Записывает в SetToDefaultPresetsAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [WeakLibraryAssets](const FToolMenuContext& InContext) { SetToDefaultPresets(WeakLibraryAssets); })
130 Вызывает InSection.AddMenuEntry(TEXT("EaseCurveLibrary_SetToDefaultPresets") , LOCTEXT("SetToDefaultPresets", "Set to Default Presets") , LOCTEXT("SetToDefaultPresetsTooltip", "Removes all current presets and adds all default presets") , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Import")) , SetToDefaultPresetsAction)
```

<a id="sym-61258"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection::__anon9bcc6e640202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 126 · function

```
UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection::__anon9bcc6e640202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [WeakLibraryAssets]
127 Вызывает SetToDefaultPresets(WeakLibraryAssets)
```

<a id="sym-61259"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateImportMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 138 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateImportMenu(FMenuBuilder & InMenuBuilder,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 138–164

```
141 Вызывает InMenuBuilder.BeginSection(TEXT("EaseCurveLibrary_Import"), LOCTEXT("ImportSection", "Import"))
143 Объявляет — bool bIsEmpty = true;
145 Цикл — for (TObjectIterator<UEaseCurveSerializer> SerializerIt(RF_NoFlags); SerializerIt; ++SerializerIt)
147   Если (UEaseCurveSerializer* const Serializer = *SerializerIt)
149     Если (Serializer->SupportsImport() && AddMenuEntryForSerializer(InMenuBuilder, *Serializer, /*bInImport=*/true, InWeakLibraryAssets))
152       Записывает в bIsEmpty значение false
158 Если (bIsEmpty)
160   Вызывает AddMenuEntryForNoSerializers(InMenuBuilder)
163 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-61260"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateExportMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 166 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateExportMenu(FMenuBuilder & InMenuBuilder,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 166–192

```
169 Вызывает InMenuBuilder.BeginSection(TEXT("EaseCurveLibrary_Export"), LOCTEXT("ExportSection", "Export"))
171 Объявляет — bool bIsEmpty = true;
173 Цикл — for (TObjectIterator<UEaseCurveSerializer> SerializerIt(RF_NoFlags); SerializerIt; ++SerializerIt)
175   Если (UEaseCurveSerializer* const Serializer = *SerializerIt)
177     Если (Serializer->SupportsExport() && AddMenuEntryForSerializer(InMenuBuilder, *Serializer, /*bInImport=*/false, InWeakLibraryAssets))
180       Записывает в bIsEmpty значение false
186 Если (bIsEmpty)
188   Вызывает AddMenuEntryForNoSerializers(InMenuBuilder)
191 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-61261"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 194 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForImport(UEaseCurveSerializer * const InSerializer,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 194–212

```
197 Если (!InSerializer || !InSerializer->SupportsImport())
199   Завершает вызов без значения
202 Объявляет — FString FilePath;
205 Если (InSerializer->IsFileImport() && !InSerializer->PromptUserForFilePath(FilePath, /*bInImport=*/true))
208   Завершает вызов без значения
211 Вызывает InSerializer->Import(FilePath, InWeakLibraryAssets)
```

<a id="sym-61262"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 214 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForExport(UEaseCurveSerializer * const InSerializer,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 214–232

```
217 Если (!InSerializer || !InSerializer->SupportsExport())
219   Завершает вызов без значения
222 Объявляет — FString FilePath;
225 Если (InSerializer->IsFileExport() && !InSerializer->PromptUserForFilePath(FilePath, /*bInImport=*/false))
228   Завершает вызов без значения
231 Вызывает InSerializer->Export(FilePath, InWeakLibraryAssets)
```

<a id="sym-61263"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::SetToDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.cpp, строка 234 · function

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::SetToDefaultPresets(const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

AST · строки 234–245

```
236 Объявляет — TSet<UEaseCurveLibrary*> LibraryAssets;
238 Перебор — for (const TWeakObjectPtr<UEaseCurveLibrary>& WeakLibraryAsset : InWeakLibraryAssets)
240   Если (WeakLibraryAsset.IsValid())
242     Вызывает WeakLibraryAsset->SetToDefaultPresets()
```

<a id="sym-61264"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 22 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::RegisterMenus()
```

[Разбор связанной реализации](symbols-0062.md#sym-61252)

<a id="sym-61265"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 23 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::UnregisterMenus()
```

[Разбор связанной реализации](symbols-0062.md#sym-61254)

<a id="sym-61266"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 26 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuImportExportSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0062.md#sym-61257)

<a id="sym-61267"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForNoSerializers

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 28 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForNoSerializers(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0062.md#sym-61255)

<a id="sym-61268"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForSerializer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 30 · prototype

```
bool UE::EaseCurveTool::FEaseCurveLibraryMenu::AddMenuEntryForSerializer(FMenuBuilder & InMenuBuilder,UEaseCurveSerializer & InSerializer,const bool bInImport,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61256)

<a id="sym-61269"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateImportMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 35 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateImportMenu(FMenuBuilder & InMenuBuilder,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61259)

<a id="sym-61270"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateExportMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 37 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PopulateExportMenu(FMenuBuilder & InMenuBuilder,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61260)

<a id="sym-61271"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 40 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForImport(UEaseCurveSerializer * const InSerializer,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61261)

<a id="sym-61272"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 42 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::PromptForExport(UEaseCurveSerializer * const InSerializer,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61262)

<a id="sym-61273"></a>

## UE::EaseCurveTool::FEaseCurveLibraryMenu::SetToDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveLibraryMenu.h, строка 45 · prototype

```
void UE::EaseCurveTool::FEaseCurveLibraryMenu::SetToDefaultPresets(const TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraryAssets)
```

[Разбор связанной реализации](symbols-0062.md#sym-61263)

<a id="sym-61274"></a>

## UE::EaseCurveTool::ExtractNumericMetadata

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 16 · function

```
void UE::EaseCurveTool::ExtractNumericMetadata(FProperty * InProperty,TOptional<NumericType> & OutMinValue,TOptional<NumericType> & OutMaxValue,TOptional<NumericType> & OutSliderMinValue,TOptional<NumericType> & OutSliderMaxValue,NumericType & OutSliderExponent,NumericType & OutDelta,float & OutShiftMultiplier,float & OutCtrlMultiplier,bool & OutSupportDynamicSliderMaxValue,bool & OutSupportDynamicSliderMinValue)
```

AST · строки 16–97

```
28 Объявляет — const FString& MetaUIMinString = InProperty->GetMetaData(TEXT("UIMin"));
29 Объявляет — const FString& MetaUIMaxString = InProperty->GetMetaData(TEXT("UIMax"));
30 Объявляет — const FString& SliderExponentString = InProperty->GetMetaData(TEXT("SliderExponent"));
31 Объявляет — const FString& DeltaString = InProperty->GetMetaData(TEXT("Delta"));
32 Объявляет — const FString& ShiftMultiplierString = InProperty->GetMetaData(TEXT("ShiftMultiplier"));
33 Объявляет — const FString& CtrlMultiplierString = InProperty->GetMetaData(TEXT("CtrlMultiplier"));
34 Объявляет — const FString& SupportDynamicSliderMaxValueString = InProperty->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
35 Объявляет — const FString& SupportDynamicSliderMinValueString = InProperty->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
36 Объявляет — const FString& ClampMinString = InProperty->GetMetaData(TEXT("ClampMin"));
37 Объявляет — const FString& ClampMaxString = InProperty->GetMetaData(TEXT("ClampMax"));
40 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
41 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
43 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
44 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
46 Если (!ClampMinString.IsEmpty())
48   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
51 Если (!ClampMaxString.IsEmpty())
53   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
56 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
57 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
58 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
59 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
61 Записывает в OutSliderExponent значение NumericType(1)
63 Если (SliderExponentString.Len())
65   Вызывает TTypeFromString<NumericType>::FromString(OutSliderExponent, *SliderExponentString)
68 Записывает в OutDelta значение NumericType(0)
70 Если (DeltaString.Len())
72   Вызывает TTypeFromString<NumericType>::FromString(OutDelta, *DeltaString)
75 Записывает в OutShiftMultiplier значение 10.f
76 Если (ShiftMultiplierString.Len())
78   Вызывает TTypeFromString<float>::FromString(OutShiftMultiplier, *ShiftMultiplierString)
81 Записывает в OutCtrlMultiplier значение 0.1f
82 Если (CtrlMultiplierString.Len())
84   Вызывает TTypeFromString<float>::FromString(OutCtrlMultiplier, *CtrlMultiplierString)
87 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
88 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
90 Записывает в OutMinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
91 Записывает в OutMaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
92 Записывает в OutSliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
93 Записывает в OutSliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
95 Записывает в OutSupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
96 Записывает в OutSupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
```

<a id="sym-61275"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::FEaseCurveToolContextMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 99 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::FEaseCurveToolContextMenu(const TWeakPtr<FUICommandList> & InCommandListWeak,const FEaseCurveToolOnGraphSizeChanged & InOnGraphSizeChanged)
```

AST · строки 99–105

```
100 Инициализирует — : CommandListWeak(InCommandListWeak), OnGraphSizeChanged(InOnGraphSizeChanged)
102 Объявляет — const UEaseCurveToolSettings* const EaseCurveToolSettings = GetDefault<UEaseCurveToolSettings>();
103 Вызывает check(EaseCurveToolSettings)
104 Записывает в GraphSize значение EaseCurveToolSettings->GetGraphSize()
```

<a id="sym-61276"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 107 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget()
```

AST · строки 107–220

```
109 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
110 Если (!ToolMenus)
112   Возвращает SNullWidget::NullWidget
115 Объявляет — constexpr const TCHAR* MenuName = TEXT("EaseCurveToolMenu");
117 Если (!ToolMenus->IsMenuRegistered(MenuName))
119   Объявляет — UToolMenu* const ToolMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
121   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection(TEXT("EaseCurveTool"), LOCTEXT("EaseCurveToolActions", "Curve Ease Tool Actions"));
123   Объявляет — const FEaseCurveToolCommands& EaseCurveToolCommands = FEaseCurveToolCommands::Get();
125   Вызывает Section.AddSubMenu(TEXT("Settings"), LOCTEXT("SettingsSubMenuLabel", "Settings"), FText::GetEmpty(), FNewToolMenuDelegate::CreateSP(this, &FEaseCurveToolContextMenu::PopulateContextMenuSettings), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
132   Вызывает Section.AddSeparator(NAME_None)
134   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.CreateExternalCurveAsset)
136   Вызывает Section.AddSeparator(NAME_None)
138   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.CopyTangents)
140   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.PasteTangents)
142   Вызывает Section.AddSeparator(NAME_None)
144   Вызывает Section.AddSubMenu(TEXT("StraightenTangents"), LOCTEXT("StraightenTangentsSubMenuLabel", "Straighten Tangents"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([&EaseCurveToolCommands](UToolMenu* InToolMenu) { FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("StraightenTangents")); NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenTangents); NewSection.AddSeparator(NAME_None); NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenStartTangent); NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenEndTangent); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.StraightenTangents")))
157   Вызывает Section.AddSubMenu(TEXT("FlattenTangents"), LOCTEXT("FlattenTangentsSubMenuLabel", "Flatten Tangents"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([&EaseCurveToolCommands](UToolMenu* InToolMenu) { FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("FlattenTangents")); NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenTangents); NewSection.AddSeparator(NAME_None); NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenStartTangent); NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenEndTangent); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("GenericCurveEditor.FlattenTangents")))
170   Вызывает Section.AddSubMenu(TEXT("ResetTangents"), LOCTEXT("ResetTangentsSubMenuLabel", "Reset Tangents"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([&EaseCurveToolCommands](UToolMenu* InToolMenu) { FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("ResetTangents")); NewSection.AddMenuEntry(EaseCurveToolCommands.ResetTangents); NewSection.AddSeparator(NAME_None); NewSection.AddMenuEntry(EaseCurveToolCommands.ResetStartTangent); NewSection.AddMenuEntry(EaseCurveToolCommands.ResetEndTangent); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
183   Вызывает Section.AddSeparator(NAME_None)
200   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.SetOperationToEaseOut)
202   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.SetOperationToEaseInOut)
204   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.SetOperationToEaseIn)
206   Вызывает Section.AddSeparator(NAME_None)
208   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.ToggleGridSnap)
210   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.ZoomToFit)
212   Вызывает Section.AddSeparator(NAME_None)
214   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.Refresh)
216   Вызывает Section.AddMenuEntry(EaseCurveToolCommands.Apply)
219 Возвращает ToolMenus->GenerateWidget(MenuName, FToolMenuContext(CommandListWeak.Pin()))
```

<a id="sym-61277"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 148 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720102(UToolMenu* InToolMenu)
```

Лямбда AST · строки 148–154

```
147 Захват лямбды — [&EaseCurveToolCommands]
149 Объявляет — FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("StraightenTangents"));
150 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenTangents)
151 Вызывает NewSection.AddSeparator(NAME_None)
152 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenStartTangent)
153 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.StraightenEndTangent)
```

<a id="sym-61278"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 161 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 161–167

```
160 Захват лямбды — [&EaseCurveToolCommands]
162 Объявляет — FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("FlattenTangents"));
163 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenTangents)
164 Вызывает NewSection.AddSeparator(NAME_None)
165 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenStartTangent)
166 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.FlattenEndTangent)
```

<a id="sym-61279"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 174 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget::__anond4126f720302(UToolMenu* InToolMenu)
```

Лямбда AST · строки 174–180

```
173 Захват лямбды — [&EaseCurveToolCommands]
175 Объявляет — FToolMenuSection& NewSection = InToolMenu->FindOrAddSection(TEXT("ResetTangents"));
176 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.ResetTangents)
177 Вызывает NewSection.AddSeparator(NAME_None)
178 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.ResetStartTangent)
179 Вызывает NewSection.AddMenuEntry(EaseCurveToolCommands.ResetEndTangent)
```

<a id="sym-61280"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 222 · function

```
void UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings(UToolMenu * const InToolMenu)
```

AST · строки 222–354

```
224 Если (!InToolMenu)
226   Завершает вызов без значения
229 Объявляет — const FEaseCurveToolCommands& EaseCurveToolCommands = FEaseCurveToolCommands::Get();
231 Объявляет — FToolMenuSection& Section = InToolMenu->FindOrAddSection(TEXT("EaseCurveToolSettings"), LOCTEXT("EaseCurveToolSettingsActions", "Settings"));
233 Вызывает Section.AddMenuEntry(EaseCurveToolCommands.OpenToolSettings)
235 Вызывает Section.AddSeparator(NAME_None)
237 Вызывает Section.AddMenuEntry(EaseCurveToolCommands.ToggleAutoFlipTangents)
239 Вызывает Section.AddSeparator(NAME_None)
243 Объявляет — FProperty* const GraphSizeProperty = UEaseCurveToolSettings::StaticClass()->FindPropertyByName(TEXT("GraphSize"));
244 Вызывает check(GraphSizeProperty)
246 Объявляет — TOptional<int32> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
247 Объявляет — int32 SliderExponent, Delta;
248 Объявляет — float ShiftMultiplier = 10.f;
249 Объявляет — float CtrlMultiplier = 0.1f;
250 Объявляет — bool SupportDynamicSliderMaxValue = false;
251 Объявляет — bool SupportDynamicSliderMinValue = false;
252 Вызывает ExtractNumericMetadata(GraphSizeProperty , MinValue, MaxValue , SliderMinValue, SliderMaxValue , SliderExponent, Delta , ShiftMultiplier , CtrlMultiplier , SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
260 Объявляет — const TSharedRef<SNumericEntryBox<int32>> GraphSizeWidget = SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(SliderMinValue) .MaxSliderValue(SliderMaxValue) .SliderExponent(SliderExponent) .Delta(Delta) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .Value_Lambda([this]() { return GraphSize; }) .OnValueChanged_Lambda([this](const int32 InNewValue) { GraphSize = InNewValue; OnGraphSizeChanged.ExecuteIfBound(InNewValue); }) .OnValueCommitted_Lambda([this](const int32 InNewValue, ETextCommit::Type InCommitType) { GraphSize = InNewValue; OnGraphSizeChanged.ExecuteIfBound(InNewValue); UEaseCurveToolSettings* const EaseCurveToolSettings = GetMutableDefault<UEaseCurveToolSettings>(); check(EaseCurveToolSettings); EaseCurveToolSettings->SetGraphSize(InNewValue); EaseCurveToolSettings->SaveConfig(); });
295 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("ToolSize"), GraphSizeWidget, LOCTEXT("ToolSizeLabel", "Tool Size"), true))
300 Объявляет — FProperty* const GridSizeProperty = UEaseCurveToolSettings::StaticClass()->FindPropertyByName(TEXT("GridSize"));
301 Вызывает check(GridSizeProperty)
303 Объявляет — TOptional<int32> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
304 Объявляет — int32 SliderExponent, Delta;
305 Объявляет — float ShiftMultiplier = 10.f;
306 Объявляет — float CtrlMultiplier = 0.1f;
307 Объявляет — bool SupportDynamicSliderMaxValue = false;
308 Объявляет — bool SupportDynamicSliderMinValue = false;
309 Вызывает ExtractNumericMetadata(GridSizeProperty , MinValue, MaxValue , SliderMinValue, SliderMaxValue , SliderExponent, Delta , ShiftMultiplier , CtrlMultiplier , SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
317 Объявляет — auto SetEaseCurveToolGridSize = [](const int32 InNewValue) { UEaseCurveToolSettings* const EaseCurveToolSettings = GetMutableDefault<UEaseCurveToolSettings>(); check(EaseCurveToolSettings); EaseCurveToolSettings->SetGridSize(InNewValue); EaseCurveToolSettings->SaveConfig(); };
325 Объявляет — const TSharedRef<SNumericEntryBox<int32>> GridSizeWidget = SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(SliderMinValue) .MaxSliderValue(SliderMaxValue) .SliderExponent(SliderExponent) .Delta(Delta) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .Value_Lambda([this]() { return GetDefault<UEaseCurveToolSettings>()->GetGridSize(); }) .OnValueChanged_Lambda(SetEaseCurveToolGridSize) .OnValueCommitted_Lambda([SetEaseCurveToolGridSize](const int32 InNewValue, ETextCommit::Type InCommitType) { SetEaseCurveToolGridSize(InNewValue); });
348 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("GridSize"), GridSizeWidget, LOCTEXT("GridSizeLabel", "Grid Size"), true))
351 Вызывает Section.AddSeparator(NAME_None)
353 Вызывает Section.AddMenuEntry(EaseCurveToolCommands.ToggleAutoZoomToFit)
```

<a id="sym-61281"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 274 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720402()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [this]
275 Возвращает GraphSize
```

<a id="sym-61282"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720502

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 278 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720502(const int32 InNewValue)
```

Лямбда AST · строки 278–282

```
277 Захват лямбды — [this]
279 Записывает в GraphSize значение InNewValue
281 Вызывает OnGraphSizeChanged.ExecuteIfBound(InNewValue)
```

<a id="sym-61283"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720602

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 284 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720602(const int32 InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 284–293

```
283 Захват лямбды — [this]
285 Записывает в GraphSize значение InNewValue
287 Вызывает OnGraphSizeChanged.ExecuteIfBound(InNewValue)
289 Объявляет — UEaseCurveToolSettings* const EaseCurveToolSettings = GetMutableDefault<UEaseCurveToolSettings>();
290 Вызывает check(EaseCurveToolSettings)
291 Вызывает EaseCurveToolSettings->SetGraphSize(InNewValue)
292 Вызывает EaseCurveToolSettings->SaveConfig()
```

<a id="sym-61284"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720702

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 318 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720702(const int32 InNewValue)
```

Лямбда AST · строки 318–323

```
317 Захват лямбды — []
319 Объявляет — UEaseCurveToolSettings* const EaseCurveToolSettings = GetMutableDefault<UEaseCurveToolSettings>();
320 Вызывает check(EaseCurveToolSettings)
321 Вызывает EaseCurveToolSettings->SetGridSize(InNewValue)
322 Вызывает EaseCurveToolSettings->SaveConfig()
```

<a id="sym-61285"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720802

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 339 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720802()
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [this]
340 Возвращает GetDefault<UEaseCurveToolSettings>()->GetGridSize()
```

<a id="sym-61286"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720902

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.cpp, строка 344 · function

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings::__anond4126f720902(const int32 InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [SetEaseCurveToolGridSize]
345 Вызывает SetEaseCurveToolGridSize(InNewValue)
```

<a id="sym-61287"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::FEaseCurveToolContextMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.h, строка 20 · prototype

```
UE::EaseCurveTool::FEaseCurveToolContextMenu::FEaseCurveToolContextMenu(const TWeakPtr<FUICommandList> & InCommandListWeak,const FEaseCurveToolOnGraphSizeChanged & InOnGraphSizeChanged)
```

[Разбор связанной реализации](symbols-0062.md#sym-61275)

<a id="sym-61288"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveToolContextMenu::GenerateWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61276)

<a id="sym-61289"></a>

## UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolContextMenu.h, строка 25 · prototype

```
void UE::EaseCurveTool::FEaseCurveToolContextMenu::PopulateContextMenuSettings(UToolMenu * const InToolMenu)
```

[Разбор связанной реализации](symbols-0062.md#sym-61280)

<a id="sym-61290"></a>

## UEaseCurveToolMenuContext::Init

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolMenuContext.h, строка 17 · function

```
void UEaseCurveToolMenuContext::Init(const TWeakPtr<UE::EaseCurveTool::FEaseCurveTool> & InWeakTool)
```

Выполняет присваивание WeakTool из InWeakTool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в WeakTool значение InWeakTool
```

<a id="sym-61291"></a>

## UEaseCurveToolMenuContext::GetTool

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolMenuContext.h, строка 22 · function

```
TSharedPtr<UE::EaseCurveTool::FEaseCurveTool> UEaseCurveToolMenuContext::GetTool() const
```

Возвращает результат WeakTool.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает WeakTool.Pin()
```

<a id="sym-61292"></a>

## UEaseCurveToolMenuContext::DECLARE_DELEGATE_OneParam

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Menus/EaseCurveToolMenuContext.h, строка 27 · prototype

```
UEaseCurveToolMenuContext::DECLARE_DELEGATE_OneParam(FOnPopulateMenu,UToolMenu *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-61293"></a>

## UCubicBezierCurveSerializer::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 10 · function

```
FText UCubicBezierCurveSerializer::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CubicBezierCurve_Name", "Cubic Bezier Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("CubicBezierCurve_Name", "Cubic Bezier Curve")
```

<a id="sym-61294"></a>

## UCubicBezierCurveSerializer::GetDisplayTooltip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 16 · function

```
FText UCubicBezierCurveSerializer::GetDisplayTooltip() const
```

Возвращает результат LOCTEXT с аргументами "CubicBezierCurve_Tooltip", "Import a cubic bezier curve as a preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("CubicBezierCurve_Tooltip", "Import a cubic bezier curve as a preset")
```

<a id="sym-61295"></a>

## UCubicBezierCurveSerializer::IsFileExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 21 · function

```
bool UCubicBezierCurveSerializer::IsFileExport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-61296"></a>

## UCubicBezierCurveSerializer::SupportsExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 26 · function

```
bool UCubicBezierCurveSerializer::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-61297"></a>

## UCubicBezierCurveSerializer::Export

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 31 · function

```
bool UCubicBezierCurveSerializer::Export(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-61298"></a>

## UCubicBezierCurveSerializer::IsFileImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 36 · function

```
bool UCubicBezierCurveSerializer::IsFileImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-61299"></a>

## UCubicBezierCurveSerializer::SupportsImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 41 · function

```
bool UCubicBezierCurveSerializer::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-61300"></a>

## UCubicBezierCurveSerializer::Import

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.cpp, строка 46 · function

```
bool UCubicBezierCurveSerializer::Import(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

Возвращает результат UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt с аргументами InWeakLibraries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt(InWeakLibraries)
```

<a id="sym-61301"></a>

## UCubicBezierCurveSerializer::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 24 · prototype

```
FText UCubicBezierCurveSerializer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61293)

<a id="sym-61302"></a>

## UCubicBezierCurveSerializer::GetDisplayTooltip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 25 · prototype

```
FText UCubicBezierCurveSerializer::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61294)

<a id="sym-61303"></a>

## UCubicBezierCurveSerializer::IsFileExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 27 · prototype

```
bool UCubicBezierCurveSerializer::IsFileExport() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61295)

<a id="sym-61304"></a>

## UCubicBezierCurveSerializer::SupportsExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 28 · prototype

```
bool UCubicBezierCurveSerializer::SupportsExport() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61296)

<a id="sym-61305"></a>

## UCubicBezierCurveSerializer::Export

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 29 · prototype

```
bool UCubicBezierCurveSerializer::Export(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

[Разбор связанной реализации](symbols-0062.md#sym-61297)

<a id="sym-61306"></a>

## UCubicBezierCurveSerializer::IsFileImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 31 · prototype

```
bool UCubicBezierCurveSerializer::IsFileImport() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61298)

<a id="sym-61307"></a>

## UCubicBezierCurveSerializer::SupportsImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 32 · prototype

```
bool UCubicBezierCurveSerializer::SupportsImport() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61299)

<a id="sym-61308"></a>

## UCubicBezierCurveSerializer::Import

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierCurveSerializer.h, строка 33 · prototype

```
bool UCubicBezierCurveSerializer::Import(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

[Разбор связанной реализации](symbols-0062.md#sym-61300)

<a id="sym-61309"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 25 · function

```
bool UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt(const TSet<TWeakObjectPtr<UEaseCurveLibrary>> & InWeakLibraries)
```

AST · строки 25–49

```
27 Если (!GEditor)
29   Возвращает false
32 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("AddCubicBezierPreset", "Add Cubic Bezier Preset")) .SupportsMinimize(false) .SupportsMaximize(false) .HasCloseButton(true) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea);
40 Объявляет — const TSharedRef<FCubicBezierPointEntryDialog> Dialog = MakeShared<FCubicBezierPointEntryDialog>();
41 Записывает в Dialog->WeakLibraries значение InWeakLibraries
42 Записывает в Dialog->Window значение Window
44 Вызывает Window->SetContent(Dialog->BuildContent())
46 Вызывает GEditor->EditorAddModalWindow(Window)
48 Возвращает Dialog->bHasAdded
```

<a id="sym-61310"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ConstructLabel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FCubicBezierPointEntryDialog::ConstructLabel(const FText & InLabel)
```

AST · строки 51–56

```
53 Возвращает SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(InLabel)
```

<a id="sym-61311"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 58 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent()
```

AST · строки 58–257

```
60 Операция — using SNumericVectorInputBox2D = SNumericVectorInputBox<double, UE::Math::TVector2<double>, 2>;
62 Объявляет — static constexpr float Padding = 12.f;
64 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, Padding, Padding, 3.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("PresetCategory", "Preset Category")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 0.f, Padding, 6.f) [ SNew(SEaseCurveCategoryComboBox, WeakLibraries) .OnChanged_Lambda([this](const FText& InCategory, const ESelectInfo::Type InSelectInfo) { NewCategoryName = InCategory; bLastAddedSuccessfully = false; }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 0.f, Padding, 3.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("PresetName", "Preset Name")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 0.f, Padding, Padding) [ SNew(SEditableTextBox) .OnTextChanged_Lambda([this](const FText& InText) { NewPresetName = InText; bLastAddedSuccessfully = false; }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { NewPresetName = InText; bLastAddedSuccessfully = false; }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 0.f, Padding, 6.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, Padding, 0.f) [ ConstructLabel(LOCTEXT("Point1", "Point 1")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SNumericVectorInputBox2D) .bColorAxisLabels(true) .AllowSpin(true) .X_Lambda([this]() { return Point1.X; }) .Y_Lambda([this]() { return Point1.Y; }) .OnXChanged_Lambda([this](const double InNewValue) { Point1.X = InNewValue; bLastAddedSuccessfully = false; }) .OnYChanged_Lambda([this](const double InNewValue) { Point1.Y = InNewValue; bLastAddedSuccessfully = false; }) .OnXCommitted_Lambda([this](const double InNewValue, const ETextCommit::Type) { Point1.X = InNewValue; bLastAddedSuccessfully = false; }) .OnYCommitted_Lambda([this](const double InNewValue, const ETextCommit::Type) { Point1.Y = InNewValue; bLastAddedSuccessfully = false; }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 0.f, Padding, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, Padding, 0.f) [ ConstructLabel(LOCTEXT("Point2", "Point 2")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SNumericVectorInputBox2D) .bColorAxisLabels(true) .AllowSpin(true) .X_Lambda([this]() { return Point2.X; }) .Y_Lambda([this]() { return Point2.Y; }) .OnXChanged_Lambda([this](const double InNewValue) { Point2.X = InNewValue; bLastAddedSuccessfully = false; }) .OnYChanged_Lambda([this](const double InNewValue) { Point2.Y = InNewValue; bLastAddedSuccessfully = false; }) .OnXCommitted_Lambda([this](const double InNewValue, const ETextCommit::Type) { Point2.X = InNewValue; bLastAddedSuccessfully = false; }) .OnYCommitted_Lambda([this](const double InNewValue, const ETextCommit::Type) { Point2.Y = InNewValue; bLastAddedSuccessfully = false; }) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(Padding, Padding, Padding, 0.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity_Lambda([this]() { return StatusColor; }) .Text_Lambda([this]() { return StatusText; }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(Padding) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(4.f, 0.f)) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .IsEnabled(this, &FCubicBezierPointEntryDialog::CanAdd) .OnClicked(this, &FCubicBezierPointEntryDialog::HandleAddButtonClick) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AddButton", "Add")) ] ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &FCubicBezierPointEntryDialog::HandleCloseButtonClick) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CloseButton", "Close")) ] ] ]
```

<a id="sym-61312"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 80 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0102(const FText& InCategory, const ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [this]
81 Записывает в NewCategoryName значение InCategory
82 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61313"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 99 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0202(const FText& InText)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [this]
100 Записывает в NewPresetName значение InText
101 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61314"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 104 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [this]
105 Записывает в NewPresetName значение InText
106 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61315"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 129 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0402()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Возвращает Point1.X
```

<a id="sym-61316"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0502

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 133 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0502()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Возвращает Point1.Y
```

<a id="sym-61317"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0602

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 137 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0602(const double InNewValue)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [this]
138 Записывает в Point1.X значение InNewValue
139 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61318"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0702

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 142 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0702(const double InNewValue)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [this]
143 Записывает в Point1.Y значение InNewValue
144 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61319"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0802

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 147 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0802(const double InNewValue, const ETextCommit::Type)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this]
148 Записывает в Point1.X значение InNewValue
149 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61320"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0902

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 152 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0902(const double InNewValue, const ETextCommit::Type)
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this]
153 Записывает в Point1.Y значение InNewValue
154 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61321"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0a02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 178 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0a02()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Возвращает Point2.X
```

<a id="sym-61322"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0b02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 182 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0b02()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this]
183 Возвращает Point2.Y
```

<a id="sym-61323"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0c02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 186 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0c02(const double InNewValue)
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [this]
187 Записывает в Point2.X значение InNewValue
188 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61324"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0d02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 191 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0d02(const double InNewValue)
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [this]
192 Записывает в Point2.Y значение InNewValue
193 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61325"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0e02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 196 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0e02(const double InNewValue, const ETextCommit::Type)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [this]
197 Записывает в Point2.X значение InNewValue
198 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61326"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0f02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 201 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af0f02(const double InNewValue, const ETextCommit::Type)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [this]
202 Записывает в Point2.Y значение InNewValue
203 Записывает в bLastAddedSuccessfully значение false
```

<a id="sym-61327"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af1002

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 216 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af1002()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Возвращает StatusColor
```

<a id="sym-61328"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af1102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 220 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent::__anone54730af1102()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Возвращает StatusText
```

<a id="sym-61329"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 259 · function

```
bool UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd() const
```

AST · строки 259–311

```
261 Если (bLastAddedSuccessfully || NewPresetName.IsEmpty())
263   Возвращает false
266 Объявляет — const FText CategoryToCheck = GetNewCategoryName();
267 Если (CategoryToCheck.IsEmpty())
269   Вызывает SetStatus(FStyleColors::Error, LOCTEXT("NoDefaultCategory", "No default category in tool settings!"))
270   Возвращает false
273 Объявляет — const FText DefaultCategoryName = GetDefaultCategoryName();
275 Объявляет — bool bNoExistingCategory = false;
276 Объявляет — bool bPresetNameExists = false;
278 Вызывает ForEachLibrary([this, &CategoryToCheck, &DefaultCategoryName, &bNoExistingCategory, &bPresetNameExists] (const UEaseCurveLibrary* const InLibrary) { if (!InLibrary->DoesPresetCategoryExist(CategoryToCheck) && !CategoryToCheck.EqualToCaseIgnored(DefaultCategoryName)) { bNoExistingCategory = true; return false; } if (InLibrary->DoesPresetExist(FEaseCurvePresetHandle(CategoryToCheck, NewPresetName))) { bPresetNameExists = true; return false; } return true; })
297 Если (bNoExistingCategory)
299   Вызывает SetStatus(FStyleColors::Error, LOCTEXT("NoCategoryExists", "No category exists in library!"))
301 Иначе
301   Если (bPresetNameExists)
303     Вызывает SetStatus(FStyleColors::Error, LOCTEXT("PresetNameExists", "Preset name already exists in category!"))
305   Иначе
307     Вызывает SetStatus()
310 Возвращает !bNoExistingCategory && !bPresetNameExists
```

<a id="sym-61330"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd::__anone54730af1202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 280 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd::__anone54730af1202(const UEaseCurveLibrary* const InLibrary)
```

Лямбда AST · строки 280–295

```
278 Захват лямбды — [this, &CategoryToCheck, &DefaultCategoryName, &bNoExistingCategory, &bPresetNameExists]
281 Если (!InLibrary->DoesPresetCategoryExist(CategoryToCheck) && !CategoryToCheck.EqualToCaseIgnored(DefaultCategoryName))
284   Записывает в bNoExistingCategory значение true
285   Возвращает false
288 Если (InLibrary->DoesPresetExist(FEaseCurvePresetHandle(CategoryToCheck, NewPresetName)))
290   Записывает в bPresetNameExists значение true
291   Возвращает false
294 Возвращает true
```

<a id="sym-61331"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 313 · function

```
FReply UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick()
```

AST · строки 313–337

```
315 Если (!CanAdd())
317   Возвращает FReply::Handled()
320 Объявляет — const FText CategoryToAdd = GetNewCategoryName();
322 Вызывает ForEachLibrary([this, &CategoryToAdd](UEaseCurveLibrary* const InLibrary) { const FEaseCurvePreset NewPreset(CategoryToAdd, NewPresetName , FEaseCurveTangents::MakeFromCubicBezier({ Point1.X, Point1.Y, Point2.X, Point2.Y })); InLibrary->AddPreset(NewPreset); return true; })
330 Записывает в bHasAdded значение true
331 Записывает в bLastAddedSuccessfully значение true
333 Вызывает SetStatus(FStyleColors::Success, LOCTEXT("AddedSuccessfully", "Added successfully!"))
334 Вызывает ResetDialog()
336 Возвращает FReply::Handled()
```

<a id="sym-61332"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick::__anone54730af1302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 323 · function

```
UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick::__anone54730af1302(UEaseCurveLibrary* const InLibrary)
```

Лямбда AST · строки 323–328

```
322 Захват лямбды — [this, &CategoryToAdd]
324 Объявляет — const FEaseCurvePreset NewPreset(CategoryToAdd, NewPresetName , FEaseCurveTangents::MakeFromCubicBezier({ Point1.X, Point1.Y, Point2.X, Point2.Y }));
326 Вызывает InLibrary->AddPreset(NewPreset)
327 Возвращает true
```

<a id="sym-61333"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleCloseButtonClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 339 · function

```
FReply UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleCloseButtonClick()
```

AST · строки 339–346

```
341 Если (Window.IsValid())
343   Вызывает Window->RequestDestroyWindow()
345 Возвращает FReply::Handled()
```

<a id="sym-61334"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ForEachLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 348 · function

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::ForEachLibrary(const TFunction<bool (UEaseCurveLibrary *)> InFunctor) const
```

AST · строки 348–360

```
350 Перебор — for (const TWeakObjectPtr<UEaseCurveLibrary>& Library : WeakLibraries)
352   Если (Library.IsValid())
354     Если (!InFunctor(Library.Get()))
356       Завершает вызов без значения
```

<a id="sym-61335"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::SetStatus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 362 · function

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::SetStatus(const FSlateColor & InColor,const FText & InText) const
```

AST · строки 362–366

```
364 Записывает в StatusColor значение InColor
365 Записывает в StatusText значение InText
```

<a id="sym-61336"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetDefaultCategoryName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 368 · function

```
FText UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetDefaultCategoryName() const
```

AST · строки 368–375

```
370 Если (const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>())
372   Возвращает ToolSettings->GetNewPresetCategory()
374 Возвращает FText::GetEmpty()
```

<a id="sym-61337"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetNewCategoryName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 377 · function

```
FText UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetNewCategoryName() const
```

AST · строки 377–380

```
379 Возвращает NewCategoryName.IsEmpty() ? GetDefaultCategoryName() : NewCategoryName
```

<a id="sym-61338"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ResetDialog

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.cpp, строка 382 · function

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::ResetDialog()
```

AST · строки 382–388

```
384 Записывает в NewPresetName значение FText::GetEmpty()
386 Записывает в Point1 значение FVector2d::ZeroVector
387 Записывает в Point2 значение FVector2d::ZeroVector
```

<a id="sym-61339"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 25 · prototype

```
bool UE::EaseCurveTool::FCubicBezierPointEntryDialog::Prompt(const TSet<TWeakObjectPtr<UEaseCurveLibrary>> & InWeakLibraries)
```

[Разбор связанной реализации](symbols-0062.md#sym-61309)

<a id="sym-61340"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ConstructLabel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FCubicBezierPointEntryDialog::ConstructLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0062.md#sym-61310)

<a id="sym-61341"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FCubicBezierPointEntryDialog::BuildContent()
```

[Разбор связанной реализации](symbols-0062.md#sym-61311)

<a id="sym-61342"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 31 · prototype

```
bool UE::EaseCurveTool::FCubicBezierPointEntryDialog::CanAdd() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61329)

<a id="sym-61343"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 33 · prototype

```
FReply UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleAddButtonClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61331)

<a id="sym-61344"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleCloseButtonClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 34 · prototype

```
FReply UE::EaseCurveTool::FCubicBezierPointEntryDialog::HandleCloseButtonClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61333)

<a id="sym-61345"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ForEachLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 36 · prototype

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::ForEachLibrary(const TFunction<bool (UEaseCurveLibrary *)> InFunctor) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61334)

<a id="sym-61346"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::SetStatus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 38 · prototype

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::SetStatus(const FSlateColor & InColor=FStyleColors::Foreground,const FText & InText=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61335)

<a id="sym-61347"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetDefaultCategoryName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 40 · prototype

```
FText UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetDefaultCategoryName() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61336)

<a id="sym-61348"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetNewCategoryName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 44 · prototype

```
FText UE::EaseCurveTool::FCubicBezierPointEntryDialog::GetNewCategoryName() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61337)

Комментарий исходника

```
@return The current selected category name.
If the category dropdown is set to "(Default)", this will return the default category from the tool settings.
```

<a id="sym-61349"></a>

## UE::EaseCurveTool::FCubicBezierPointEntryDialog::ResetDialog

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Serializers/CubicBezierPointEntryDialog.h, строка 46 · prototype

```
void UE::EaseCurveTool::FCubicBezierPointEntryDialog::ResetDialog()
```

[Разбор связанной реализации](symbols-0062.md#sym-61338)

<a id="sym-61350"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 21 · function

```
void UE::EaseCurveTool::SEaseCurveAddNew::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 21–74

```
23 Записывает в WeakTool значение InTool
25 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return bIsCreatingNewPreset ? 1 : 0; }) + SWidgetSwitcher::Slot() [ SAssignNew(NewPresetButton, SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("MenuHoverHintOnly")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("AddNewPresetToolTip", "Save the current ease curve as a new preset")) .IsEnabled(this, &SEaseCurveAddNew::IsButtonEnabled) .OnClicked(this, &SEaseCurveAddNew::OnCreateNewPresetClick) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Text(LOCTEXT("AddNewPresetText", "Add New Preset")) ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(NewPresetNameTextBox, SEditableTextBox) .OnKeyDownHandler(this, &SEaseCurveAddNew::OnNewPresetKeyDownHandler) .OnTextCommitted(this, &SEaseCurveAddNew::OnNewPresetTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("CancelNewPresetToolTip", "Cancels the current new ease curve preset operation")) .IsEnabled(this, &SEaseCurveAddNew::IsButtonEnabled) .OnClicked(this, &SEaseCurveAddNew::OnCancelNewPresetClick) [ SNew(SImage) .DesiredSizeOverride(FVector2D(FEaseCurveStyle::Get().GetFloat(TEXT("ToolButton.ImageSize")))) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.X"))) ] ] ] ]
```

<a id="sym-61351"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::Construct::__anon350fdeef0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 29 · function

```
UE::EaseCurveTool::SEaseCurveAddNew::Construct::__anon350fdeef0102()
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [this]
30 Возвращает bIsCreatingNewPreset ? 1 : 0
```

<a id="sym-61352"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::IsButtonEnabled

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 76 · function

```
bool UE::EaseCurveTool::SEaseCurveAddNew::IsButtonEnabled() const
```

AST · строки 76–90

```
78 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
80   Объявляет — FEaseCurveKeySelection& KeySelection = Tool->GetSelectedKeyCache();
81   Объявляет — const int32 SelectedKeyCount = KeySelection.GetTotalSelectedKeys();
82   Объявляет — const int32 KeyChannelCount = KeySelection.GetKeyChannelCount();
83   Объявляет — const bool bValidKeyCount = KeyChannelCount == 1 && SelectedKeyCount > 0 && SelectedKeyCount < 3;
84   Возвращает bValidKeyCount && Tool->GetPresetLibrary() && Tool->HasCachedKeysToEase() && Tool->GetSelectionError() == EEaseCurveToolError::None
89 Возвращает false
```

<a id="sym-61353"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnCreateNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 92 · function

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnCreateNewPresetClick()
```

AST · строки 92–99

```
94 Записывает в bIsCreatingNewPreset значение true
96 Вызывает FSlateApplication::Get().SetAllUserFocus(NewPresetNameTextBox)
98 Возвращает FReply::Handled()
```

<a id="sym-61354"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnCancelNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 101 · function

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnCancelNewPresetClick()
```

AST · строки 101–107

```
103 Записывает в bIsCreatingNewPreset значение false
104 Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
106 Возвращает FReply::Handled()
```

<a id="sym-61355"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetKeyDownHandler

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 109 · function

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 109–120

```
111 Если (InKeyEvent.GetKey() == EKeys::Escape)
113   Записывает в bIsCreatingNewPreset значение false
114   Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
116   Возвращает FReply::Handled()
119 Возвращает FReply::Unhandled()
```

<a id="sym-61356"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.cpp, строка 122 · function

```
void UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 122–153

```
124 Если (InCommitType == ETextCommit::OnEnter && !InNewText.IsEmpty() && IsButtonEnabled())
128   Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
130     Если (UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool))
132       Если (const TSharedPtr<ISequencer> Sequencer = Tool->GetSequencer())
134         Объявляет — FEaseCurveKeySelection& KeySelection = Tool->GetSelectedKeyCache();
135         Объявляет — const int32 SelectedKeyCount = KeySelection.GetTotalSelectedKeys();
136         Объявляет — const int32 KeyChannelCount = KeySelection.GetKeyChannelCount();
137         Объявляет — const bool bValidKeyCount = KeyChannelCount == 1 && SelectedKeyCount > 0 && SelectedKeyCount < 3;
138         Если (bValidKeyCount)
140           Объявляет — FEaseCurvePreset NewPreset;
141           Если (!PresetLibrary->AddPresetToNewCategory(InNewText, Tool->GetAverageTangentsFromKeyCache(), NewPreset))
143             Вызывает FEaseCurveTool::ShowNotificationMessage(LOCTEXT("AlreadyExistsError", "Fail: Preset name already exists!"))
151 Записывает в bIsCreatingNewPreset значение false
152 Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
```

<a id="sym-61357"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 19 · function

```
UE::EaseCurveTool::SEaseCurveAddNew::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGetNewPresetTangents,FEaseCurveTangents &)
```

Границы Ctags · строки 19–21

```
21 Пустое тело функции.
```

<a id="sym-61358"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::SLATE_END_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 22 · prototype

```
UE::EaseCurveTool::SEaseCurveAddNew::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-61359"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::IsButtonEnabled

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 27 · prototype

```
bool UE::EaseCurveTool::SEaseCurveAddNew::IsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61352)

<a id="sym-61360"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnCreateNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 29 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnCreateNewPresetClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61353)

<a id="sym-61361"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnCancelNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 30 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnCancelNewPresetClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61354)

<a id="sym-61362"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetKeyDownHandler

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 32 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61355)

<a id="sym-61363"></a>

## UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveAddNew.h, строка 33 · prototype

```
void UE::EaseCurveTool::SEaseCurveAddNew::OnNewPresetTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0062.md#sym-61356)

<a id="sym-61364"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 16 · function

```
void UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct(const FArguments & InArgs,const TWeakObjectPtr<UEaseCurveLibrary> & InWeakLibrary)
```

Передаёт управление Construct с аргументами InArgs, TSet<TWeakObjectPtr<UEaseCurveLibrary>>{ InWeakLibrary }. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Construct(InArgs, TSet<TWeakObjectPtr<UEaseCurveLibrary>>{ InWeakLibrary })
```

<a id="sym-61365"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 21 · function

```
void UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct(const FArguments & InArgs,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> & InWeakLibraries)
```

AST · строки 21–77

```
23 Записывает в WeakLibraries значение InWeakLibraries
25 Записывает в OnCategoryChanged значение InArgs._OnChanged
27 Если (InArgs._UseDefault)
29   Записывает в DefaultCategory значение MakeShared<FText>(LOCTEXT("DefaultCategory", "(Default)"))
30   Вызывает AllCategories.Add(DefaultCategory)
32   Записывает в SelectedCategory значение DefaultCategory
35 Цикл — for (auto Iter = WeakLibraries.CreateIterator(); Iter; ++Iter)
37   Объявляет — const TWeakObjectPtr<UEaseCurveLibrary> Library = *Iter;
38   Если (Library.IsValid())
40     Перебор — for (const FText& Category : Library->GetCategories())
42       Вызывает AllCategories.Add(MakeShared<FText>(Category))
45   Иначе
47     Вызывает Iter.RemoveCurrent()
51 Вызывает AllCategories.Sort([this](const TSharedPtr<FText>& InA, const TSharedPtr<FText>& InB) { if (DefaultCategory.IsValid() && InA == DefaultCategory) { return true; } return InA->CompareToCaseIgnored(*InB) < 0; })
60 Операция — ChildSlot [ SNew(SComboBox<TSharedPtr<FText>>) .OptionsSource(&AllCategories) .OnGenerateWidget_Lambda([](const TSharedPtr<FText> InItem) { return SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(*InItem); }) .OnSelectionChanged(this, &SEaseCurveCategoryComboBox::HandleCategoryChanged) .Content() [ SNew(STextBlock) .Text(this, &SEaseCurveCategoryComboBox::GetSelectedCategory) ] ]
```

<a id="sym-61366"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct::__anona5391a930102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 52 · function

```
UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct::__anona5391a930102(const TSharedPtr<FText>& InA, const TSharedPtr<FText>& InB)
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [this]
53 Если (DefaultCategory.IsValid() && InA == DefaultCategory)
55   Возвращает true
57 Возвращает InA->CompareToCaseIgnored(*InB) < 0
```

<a id="sym-61367"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct::__anona5391a930202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 65 · function

```
UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct::__anona5391a930202(const TSharedPtr<FText> InItem)
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — []
66 Возвращает SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(*InItem)
```

<a id="sym-61368"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 79 · function

```
FText UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategory() const
```

AST · строки 79–86

```
81 Если (SelectedCategory.IsValid())
83   Возвращает *SelectedCategory
85 Возвращает FText::GetEmpty()
```

<a id="sym-61369"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategoryItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 88 · function

```
TSharedPtr<FText> UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategoryItem() const
```

AST · строки 88–91

```
90 Возвращает SelectedCategory
```

<a id="sym-61370"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::HandleCategoryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.cpp, строка 93 · function

```
void UE::EaseCurveTool::SEaseCurveCategoryComboBox::HandleCategoryChanged(const TSharedPtr<FText> InNewCategory,const ESelectInfo::Type InSelectInfo)
```

AST · строки 93–104

```
95 Если (WeakLibraries.IsEmpty())
97   Завершает вызов без значения
100 Записывает в SelectedCategory значение InNewCategory
102 Объявляет — const FText CategoryName = (SelectedCategory == DefaultCategory) ? FText::GetEmpty() : *SelectedCategory;
103 Вызывает OnCategoryChanged.ExecuteIfBound(CategoryName, InSelectInfo)
```

<a id="sym-61371"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::DECLARE_DELEGATE_TwoParams

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 17 · function

```
UE::EaseCurveTool::SEaseCurveCategoryComboBox::DECLARE_DELEGATE_TwoParams(FOnCategoryChanged,const FText &,const ESelectInfo::Type)
```

Границы Ctags · строки 17–19

```
19 Пустое тело функции.
```

<a id="sym-61372"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::SLATE_ARGUMENT

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 20 · prototype

```
UE::EaseCurveTool::SEaseCurveCategoryComboBox::SLATE_ARGUMENT(bool,UseDefault)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-61373"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 25 · prototype

```
void UE::EaseCurveTool::SEaseCurveCategoryComboBox::Construct(const FArguments & InArgs,const TSet<TWeakObjectPtr<UEaseCurveLibrary>> & InWeakLibraries)
```

[Разбор связанной реализации](symbols-0062.md#sym-61365)

<a id="sym-61374"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 27 · prototype

```
FText UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategory() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61368)

<a id="sym-61375"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategoryItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 30 · prototype

```
TSharedPtr<FText> UE::EaseCurveTool::SEaseCurveCategoryComboBox::GetSelectedCategoryItem() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61369)

<a id="sym-61376"></a>

## UE::EaseCurveTool::SEaseCurveCategoryComboBox::HandleCategoryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveCategoryComboBox.h, строка 31 · prototype

```
void UE::EaseCurveTool::SEaseCurveCategoryComboBox::HandleCategoryChanged(const TSharedPtr<FText> InNewCategory,const ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0062.md#sym-61370)

<a id="sym-61377"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CalcTangentDir

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 56 · function

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::CalcTangentDir(const double InTangent)
```

AST · строки 56–60

```
58 Объявляет — const double Angle = FMath::Atan(InTangent);
59 Возвращает FVector2d(FMath::Cos(Angle), FMath::Sin(Angle))
```

<a id="sym-61378"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CalcTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 62 · function

```
float UE::EaseCurveTool::SEaseCurveEditor::CalcTangent(const FVector2d & InHandleDelta)
```

AST · строки 62–65

```
64 Возвращает InHandleDelta.Y / FMath::Max<double>(InHandleDelta.X, KINDA_SMALL_NUMBER)
```

<a id="sym-61379"></a>

## UE::EaseCurveTool::SEaseCurveEditor::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 67 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 67–119

```
69 Записывает в Tool значение InTool
70 Записывает в EaseCurve значение InTool->GetToolCurve()
72 Записывает в DataMinInput значение InArgs._DataMinInput
73 Записывает в DataMaxInput значение InArgs._DataMaxInput
75 Записывает в DesiredSize значение InArgs._DesiredSize
76 Записывает в DisplayRate значение InArgs._DisplayRate
78 Записывает в bShowInputGridNumbers значение InArgs._ShowInputGridNumbers
79 Записывает в bShowOutputGridNumbers значение InArgs._ShowOutputGridNumbers
81 Записывает в NormalAreaColor значение InArgs._NormalAreaColor
82 Записывает в NormalBoundsColor значение InArgs._NormalBoundsColor
83 Записывает в bGridSnap значение InArgs._GridSnap
84 Записывает в GridSize значение InArgs._GridSize
85 Записывает в GridColor значение InArgs._GridColor
86 Записывает в ExtendedGridColor значение InArgs._ExtendedGridColor
87 Записывает в CurveThickness значение InArgs._CurveThickness
88 Записывает в CurveColor значение InArgs._CurveColor
89 Записывает в Operation значение InArgs._Operation
91 Записывает в bCanEditCurve значение InArgs._CanEditCurve
92 Записывает в ErrorMessage значение InArgs._ErrorMessage
94 Записывает в StartText значение InArgs._StartText
95 Записывает в StartTooltipText значение InArgs._StartTooltipText
96 Записывает в EndText значение InArgs._EndText
97 Записывает в EndTooltipText значение InArgs._EndTooltipText
99 Записывает в OnTangentsChanged значение InArgs._OnTangentsChanged
100 Записывает в GetContextMenuContent значение InArgs._GetContextMenuContent
101 Записывает в OnKeyDownEvent значение InArgs._OnKeyDown
102 Записывает в OnDragStart значение InArgs._OnDragStart
103 Записывает в OnDragEnd значение InArgs._OnDragEnd
105 Если (GEditor)
107   Вызывает GEditor->RegisterForUndo(this)
110 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SEaseCurveEditor::OnObjectPropertyChanged)
112 Вызывает ZoomToFit()
114 Операция — ChildSlot [ SNew(SColorBlock) .Color(FStyleColors::Background.GetSpecifiedColor()) ]
```

<a id="sym-61380"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipInputText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 121 · function

```
FText UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipInputText() const
```

AST · строки 121–124

```
123 Возвращает CurveToolTipInputText
```

<a id="sym-61381"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipOutputText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 126 · function

```
FText UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipOutputText() const
```

AST · строки 126–129

```
128 Возвращает CurveToolTipOutputText
```

<a id="sym-61382"></a>

## UE::EaseCurveTool::SEaseCurveEditor::~SEaseCurveEditor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 131 · function

```
UE::EaseCurveTool::SEaseCurveEditor::~SEaseCurveEditor()
```

AST · строки 131–139

```
133 Если (GEditor)
135   Вызывает GEditor->UnregisterForUndo(this)
138 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-61383"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 141 · function

```
FVector2D UE::EaseCurveTool::SEaseCurveEditor::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

AST · строки 141–145

```
143 Объявляет — const TOptional<FVector2D> SizeFromAttribute = DesiredSize.Get(TOptional<FVector2D>());
144 Возвращает SizeFromAttribute.Get(FVector2D::ZeroVector)
```

<a id="sym-61384"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnPaint

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 147 · function

```
int32 UE::EaseCurveTool::SEaseCurveEditor::OnPaint(const FPaintArgs & InArgs,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

AST · строки 147–261

```
155 Записывает в InLayerId значение SCompoundWidget::OnPaint(InArgs, InGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
157 Объявляет — const bool bEnabled = ShouldBeEnabled(bInParentEnabled);
158 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
159 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InGeometry.GetLocalSize());
161 Если (FMath::IsNearlyEqual(ViewMinInput, ViewMaxInput) || FMath::IsNearlyEqual(ViewMinOutput, ViewMaxOutput))
163   Возвращает InLayerId
166 Объявляет — const float ZeroInputX = ScaleInfo.InputToLocalX(0.f);
167 Объявляет — const float ZeroOutputY = ScaleInfo.OutputToLocalY(0.f);
168 Объявляет — const float OneInputX = ScaleInfo.InputToLocalX(1.f);
169 Объявляет — const float OneOutputY = ScaleInfo.OutputToLocalY(1.f);
173 Объявляет — const float InputSize = OneInputX - ZeroInputX;
174 Объявляет — const float OutputSize = (OneOutputY - ZeroOutputY) * -1;
175 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
177 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++InLayerId, InGeometry.ToPaintGeometry(FVector2D(InputSize, OutputSize), FSlateLayoutTransform(FVector2D(ZeroInputX, OneOutputY))), WhiteBrush, DrawEffects, NormalAreaColor)
182 Объявляет — auto PaintCenteredText = [&InGeometry, &OutDrawElements, &InLayerId, DrawEffects, &ScaleInfo](const FText& InText) { const FSlateFontInfo FontInfo = FEaseCurveStyle::Get().GetFontStyle(TEXT("Editor.ErrorFont")); const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); const FVector2D TextSize = FontMeasure->Measure(InText, FontInfo); const float HalfInputX = ScaleInfo.InputToLocalX(0.5f); const float HalfOutputY = ScaleInfo.OutputToLocalY(0.5f); const FVector2D HalfTextSize = TextSize * 0.5f; const FVector2D ActualOffset(HalfInputX - HalfTextSize.X, HalfOutputY - HalfTextSize.Y); FSlateDrawElement::MakeText(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(InGeometry.Size, FSlateLayoutTransform(ActualOffset)) , InText, FontInfo, DrawEffects, FStyleColors::Foreground.GetSpecifiedColor()); };
200 Если (CanEditCurve())
202   Записывает в InLayerId значение PaintGrid(ScaleInfo, InGeometry, OutDrawElements, ++InLayerId, InCullingRect, DrawEffects)
204   Если (StartText.IsSet() || EndText.IsSet())
206     Объявляет — const FSlateFontInfo FontInfo = FEaseCurveStyle::Get().GetFontStyle(TEXT("Editor.LabelFont"));
207     Объявляет — constexpr FLinearColor TextColor = FLinearColor(0.1f, 0.1f, 0.1f, 1.f);
208     Объявляет — const FVector2D TextOffset = FVector2D(4.f);
210     Если (StartText.IsSet())
212       Объявляет — const FText& Text = StartText.Get();
213       Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
214       Объявляет — const FVector2D TextSize = FontMeasure->Measure(Text, FontInfo);
216       Объявляет — const FVector2D ActualOffset(ZeroInputX - (TextOffset.X + TextSize.X), ZeroOutputY - (TextOffset.Y + TextSize.Y));
218       Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(InGeometry.Size, FSlateLayoutTransform(ActualOffset)) , Text, FontInfo, DrawEffects, TextColor)
223     Если (EndText.IsSet())
225       Объявляет — const FVector2D ActualOffset(OneInputX + TextOffset.X, OneOutputY + TextOffset.Y);
227       Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(InGeometry.Size, FSlateLayoutTransform(ActualOffset)) , EndText.Get(), FontInfo, DrawEffects, TextColor)
233   Вызывает PaintNormalBounds(ScaleInfo, InGeometry, OutDrawElements, ++InLayerId, InCullingRect, DrawEffects, InWidgetStyle)
235   Вызывает PaintCurve(ScaleInfo, InGeometry, OutDrawElements, ++InLayerId, InCullingRect, DrawEffects, InWidgetStyle)
237   Записывает в InLayerId значение PaintKeys(ScaleInfo, InGeometry, OutDrawElements, ++InLayerId, DrawEffects, InWidgetStyle)
240 Если (HasDrawErrorMessage())
242   Вызывает PaintCenteredText(ErrorMessage.Get().GetValue())
245 Если (Tool->HasCachedKeysToEase())
247   Вызывает PaintSelectionText(ScaleInfo, InGeometry, OutDrawElements, ++InLayerId, DrawEffects)
250 Если (DragState == EDragState::MarqueeSelect)
252   Объявляет — const FVector2D MarqueTopLeft(FMath::Min(MouseDownLocation.X, MouseMoveLocation.X), FMath::Min(MouseDownLocation.Y, MouseMoveLocation.Y));
253   Объявляет — const FVector2D MarqueBottomRight(FMath::Max(MouseDownLocation.X, MouseMoveLocation.X), FMath::Max(MouseDownLocation.Y, MouseMoveLocation.Y));
255   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(MarqueBottomRight - MarqueTopLeft, FSlateLayoutTransform(MarqueTopLeft)) , FAppStyle::GetBrush(TEXT("MarqueeSelection")))
260 Возвращает InLayerId
```

<a id="sym-61385"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnPaint::__anon66a16c430102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 183 · function

```
UE::EaseCurveTool::SEaseCurveEditor::OnPaint::__anon66a16c430102(const FText& InText)
```

Лямбда AST · строки 183–198

```
182 Захват лямбды — [&InGeometry, &OutDrawElements, &InLayerId, DrawEffects, &ScaleInfo]
184 Объявляет — const FSlateFontInfo FontInfo = FEaseCurveStyle::Get().GetFontStyle(TEXT("Editor.ErrorFont"));
186 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
187 Объявляет — const FVector2D TextSize = FontMeasure->Measure(InText, FontInfo);
189 Объявляет — const float HalfInputX = ScaleInfo.InputToLocalX(0.5f);
190 Объявляет — const float HalfOutputY = ScaleInfo.OutputToLocalY(0.5f);
192 Объявляет — const FVector2D HalfTextSize = TextSize * 0.5f;
193 Объявляет — const FVector2D ActualOffset(HalfInputX - HalfTextSize.X, HalfOutputY - HalfTextSize.Y);
195 Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(InGeometry.Size, FSlateLayoutTransform(ActualOffset)) , InText, FontInfo, DrawEffects, FStyleColors::Foreground.GetSpecifiedColor())
```

<a id="sym-61386"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintGrid

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 263 · function

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintGrid(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FSlateRect & InMyCullingRect,const ESlateDrawEffect InDrawEffects) const
```

AST · строки 263–352

```
270 Если (!GridSize.IsSet())
272   Возвращает InLayerId
275 Объявляет — const float GridStep = 1.f / GridSize.Get();
279 Объявляет — const FVector2D LocalSize = InGeometry.GetLocalSize();
280 Объявляет — const float ScreenGridStepX = FMath::Abs(InScaleInfo.InputToLocalX(GridStep) - InScaleInfo.InputToLocalX(0.f));
281 Объявляет — const float ScreenGridStepY = FMath::Abs(InScaleInfo.OutputToLocalY(GridStep) - InScaleInfo.OutputToLocalY(0.f));
284 Объявляет — const float StartX = -FMath::Fractional(InScaleInfo.LocalXToInput(0.f) / GridStep) * ScreenGridStepX;
286 Если (ScreenGridStepX >= 1.f)
288   Цикл — for (float ScreenX = StartX; ScreenX < LocalSize.X; ScreenX += ScreenGridStepX)
290     Объявляет — TArray<FVector2D> LinePoints;
291     Вызывает LinePoints.Add(FVector2D(ScreenX, 0.f))
292     Вызывает LinePoints.Add(FVector2D(ScreenX, LocalSize.Y))
294     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, ExtendedGridColor, false)
299 Объявляет — const float StartY = FMath::Fractional(InScaleInfo.LocalYToOutput(0.f) / GridStep) * ScreenGridStepY;
301 Если (ScreenGridStepY >= 1.f)
303   Цикл — for (float ScreenY = StartY; ScreenY < LocalSize.Y; ScreenY += ScreenGridStepY)
305     Объявляет — TArray<FVector2D> LinePoints;
306     Вызывает LinePoints.Add(FVector2D(0.f, ScreenY))
307     Вызывает LinePoints.Add(FVector2D(LocalSize.X, ScreenY))
309     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId , InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, ExtendedGridColor, false)
316 Объявляет — const int32 NormalizedLayerId = InLayerId + 1;
319 Цикл — for (float X = 0.f; X < 1.f; X += GridStep)
321   Объявляет — const float ScreenX = InScaleInfo.InputToLocalX(X);
323   Объявляет — const float CurveZeroY1 = InScaleInfo.OutputToLocalY(0.f);
324   Объявляет — const float CurveZeroY2 = InScaleInfo.OutputToLocalY(1.f);
326   Объявляет — TArray<FVector2D> LinePoints;
327   Вызывает LinePoints.Add(FVector2D(ScreenX, CurveZeroY1))
328   Вызывает LinePoints.Add(FVector2D(ScreenX, CurveZeroY2))
330   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, NormalizedLayerId , InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, GridColor, false)
335 Цикл — for (float Y = 0.f; Y < 1.f; Y += GridStep)
337   Объявляет — const float ScreenY = InScaleInfo.OutputToLocalY(Y);
339   Объявляет — const float CurveZeroX1 = InScaleInfo.InputToLocalX(0.f);
340   Объявляет — const float CurveZeroX2 = InScaleInfo.InputToLocalX(1.f);
342   Объявляет — TArray<FVector2D> LinePoints;
343   Вызывает LinePoints.Add(FVector2D(CurveZeroX1, ScreenY))
344   Вызывает LinePoints.Add(FVector2D(CurveZeroX2, ScreenY))
346   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, NormalizedLayerId , InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, GridColor, false)
351 Возвращает NormalizedLayerId
```

<a id="sym-61387"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintNormalBounds

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 354 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::PaintNormalBounds(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FSlateRect & InMyCullingRect,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 354–394

```
362 Объявляет — const float ZeroInputX = InScaleInfo.InputToLocalX(0.f);
363 Объявляет — const float OneInputX = InScaleInfo.InputToLocalX(1.f);
364 Объявляет — const float ZeroOutputY = InScaleInfo.OutputToLocalY(0.f);
365 Объявляет — const float OneOutputY = InScaleInfo.OutputToLocalY(1.f);
368 Объявляет — TArray<FVector2D> ZeroTimeLinePoints;
369 Вызывает ZeroTimeLinePoints.Add(FVector2D(ZeroInputX, 0.f))
370 Вызывает ZeroTimeLinePoints.Add(FVector2D(ZeroInputX, InGeometry.GetLocalSize().Y))
371 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, InGeometry.ToPaintGeometry() , ZeroTimeLinePoints, InDrawEffects, NormalBoundsColor, false, NormalBoundsThickness)
375 Объявляет — TArray<FVector2D> OneTimeLinePoints;
376 Вызывает OneTimeLinePoints.Add(FVector2D(OneInputX, 0.f))
377 Вызывает OneTimeLinePoints.Add(FVector2D(OneInputX, InGeometry.GetLocalSize().Y))
378 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, InGeometry.ToPaintGeometry() , OneTimeLinePoints, InDrawEffects, NormalBoundsColor, false, NormalBoundsThickness)
382 Объявляет — TArray<FVector2D> ZeroValueLinePoints;
383 Вызывает ZeroValueLinePoints.Add(FVector2D(0.f, ZeroOutputY))
384 Вызывает ZeroValueLinePoints.Add(FVector2D(InGeometry.GetLocalSize().X, ZeroOutputY))
385 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, InGeometry.ToPaintGeometry() , ZeroValueLinePoints, InDrawEffects, NormalBoundsColor, false, NormalBoundsThickness)
389 Объявляет — TArray<FVector2D> OneValueLinePoints;
390 Вызывает OneValueLinePoints.Add(FVector2D(0.f, OneOutputY))
391 Вызывает OneValueLinePoints.Add(FVector2D(InGeometry.GetLocalSize().X, OneOutputY))
392 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, InGeometry.ToPaintGeometry() , OneValueLinePoints, InDrawEffects, NormalBoundsColor, false, NormalBoundsThickness)
```

<a id="sym-61388"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 396 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::PaintCurve(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,const ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 396–440

```
404 Объявляет — const float NumKeys = EaseCurve->FloatCurve.GetNumKeys();
405 Если (NumKeys != 2)
407   Завершает вызов без значения
411 Объявляет — TArray<FKeyHandle> KeyHandles;
412 Объявляет — TArray<TPair<float, float>> Key_TimeValuePairs;
414 Вызывает KeyHandles.Reserve(NumKeys)
415 Вызывает Key_TimeValuePairs.Reserve(NumKeys)
417 Цикл — for (auto It = EaseCurve->FloatCurve.GetKeyHandleIterator(); It; ++It)
419   Объявляет — const FKeyHandle& KeyHandle = *It;
421   Вызывает KeyHandles.Add(KeyHandle)
422   Вызывает Key_TimeValuePairs.Emplace(EaseCurve->FloatCurve.GetKeyTimeValuePair(KeyHandle))
426 Объявляет — TArray<FVector2D> LinePoints;
427 Объявляет — TArray<FLinearColor> LineColors;
429 Цикл — for (int32 Index = 0; Index < NumKeys - 1; ++Index)
431   Вызывает CreateLinesForSegment(EaseCurve->FloatCurve.GetKeyInterpMode(KeyHandles[Index]), EaseCurve->FloatCurve.GetKeyTangentMode(KeyHandles[Index]) , Key_TimeValuePairs[Index], Key_TimeValuePairs[Index + 1], LinePoints, LineColors, InScaleInfo)
434   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, InGeometry.ToPaintGeometry() , LinePoints, LineColors, DrawEffects, FLinearColor::White/*Color*/, true, CurveThickness * InGeometry.Scale)
437   Вызывает LinePoints.Reset()
438   Вызывает LineColors.Reset()
```

<a id="sym-61389"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 442 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode,const TPair<float,float> & InStartKeyTimeValue,const TPair<float,float> & InEndKeyTimeValue,TArray<FVector2D> & OutLinePoints,TArray<FLinearColor> & OutLineColors,const FTrackScaleInfo & InScaleInfo) const
```

AST · строки 442–540

```
448 Объявляет — static constexpr FLinearColor DisabledFadeFactor(0.03f, 0.03f, 0.03f, 1.f);
450 Объявляет — const bool bIsEaseCurve = CanEditCurve();
452 Объявляет — FLinearColor FadedCurveColor = CurveColor;
453 Записывает в FadedCurveColor.A значение 0.05f
455 Объявляет — auto AddSegment = [this, &OutLinePoints, &OutLineColors, &bIsEaseCurve](const FVector2D& InPoint, FLinearColor InColor) { OutLinePoints.Add(InPoint); OutLineColors.Add(bIsEaseCurve ? MoveTemp(InColor) : (CurveColor * DisabledFadeFactor)); };
461 Выбор ветви — switch (InInterpMode)
463   Ветка RCIM_Constant
466     Вызывает AddSegment(FVector2D(InStartKeyTimeValue.Key, InStartKeyTimeValue.Value), CurveColor)
467     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InStartKeyTimeValue.Value), CurveColor)
468     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InStartKeyTimeValue.Value), CurveColor)
469     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InEndKeyTimeValue.Value), CurveColor)
470     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InStartKeyTimeValue.Value), CurveColor)
472     Выходит из ближайшего цикла или switch — break;
475   Ветка RCIM_Linear
477     Вызывает AddSegment(FVector2D(InStartKeyTimeValue.Key, InStartKeyTimeValue.Value), CurveColor)
478     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InEndKeyTimeValue.Value), CurveColor)
480     Выходит из ближайшего цикла или switch — break;
483   Ветка RCIM_Cubic
486     Объявляет — const float StartX = FMath::Max(InScaleInfo.InputToLocalX(InStartKeyTimeValue.Key), 0.0f);
487     Объявляет — const float EndX = FMath::Min(InScaleInfo.InputToLocalX(InEndKeyTimeValue.Key), InScaleInfo.WidgetSize.X);
489     Объявляет — constexpr float StepSize = 1.0f;
490     Объявляет — const float CurveLengthX = EndX - StartX;
492     Цикл — for (float CurrentX = StartX; CurrentX < EndX; CurrentX += StepSize)
495       Объявляет — FLinearColor Color = CurveColor;
496       Выбор ветви — switch (Operation.Get(EEaseCurveToolOperation::InOut))
498         Ветка EEaseCurveToolOperation::Out
500           Объявляет — const float Alpha = CurrentX / CurveLengthX;
501           Записывает в Color значение FLinearColor::LerpUsingHSV(FadedCurveColor, CurveColor, 1.f - Alpha)
502           Выходит из ближайшего цикла или switch — break;
504         Ветка EEaseCurveToolOperation::In
506           Объявляет — const float Alpha = CurrentX / CurveLengthX;
507           Записывает в Color значение FLinearColor::LerpUsingHSV(FadedCurveColor, CurveColor, Alpha)
508           Выходит из ближайшего цикла или switch — break;
510         Ветка EEaseCurveToolOperation::InOut
511         Ветка default
513           Записывает в Color значение CurveColor
514           Выходит из ближайшего цикла или switch — break;
519       Объявляет — const float CurveIn = InScaleInfo.LocalXToInput(FMath::Min(CurrentX, EndX));
520       Объявляет — const float CurveOut = EaseCurve->FloatCurve.Eval(CurveIn);
521       Вызывает AddSegment(FVector2D(CurveIn, CurveOut), Color)
524     Вызывает AddSegment(FVector2D(InEndKeyTimeValue.Key, InEndKeyTimeValue.Value), CurveColor)
526     Выходит из ближайшего цикла или switch — break;
528   Ветка default
529     Выходит из ближайшего цикла или switch — break;
533 Цикл — for (auto It = OutLinePoints.CreateIterator(); It; ++It)
535   Объявляет — FVector2D Vec2D = *It;
536   Записывает в Vec2D.X значение InScaleInfo.InputToLocalX(Vec2D.X)
537   Записывает в Vec2D.Y значение InScaleInfo.OutputToLocalY(Vec2D.Y)
538   Записывает в *It значение Vec2D
```

<a id="sym-61390"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment::__anon66a16c430202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 456 · function

```
UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment::__anon66a16c430202(const FVector2D& InPoint, FLinearColor InColor)
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [this, &OutLinePoints, &OutLineColors, &bIsEaseCurve]
457 Вызывает OutLinePoints.Add(InPoint)
458 Вызывает OutLineColors.Add(bIsEaseCurve ? MoveTemp(InColor) : (CurveColor * DisabledFadeFactor))
```

<a id="sym-61391"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintKeys

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 542 · function

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintKeys(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 542–604

```
549 Если (EaseCurve->FloatCurve.GetNumKeys() < 2)
551   Возвращает InLayerId
554 Объявляет — const int32 LayerId = InLayerId;
555 Объявляет — const int32 SelectedLayerId = InLayerId + 1;
558 Объявляет — ERichCurveInterpMode LastInterpMode = RCIM_Linear;
559 Цикл — for (auto It(EaseCurve->FloatCurve.GetKeyHandleIterator()); It; ++It)
561   Объявляет — FKeyHandle KeyHandle = *It;
563   Объявляет — const FVector2D KeyLocation(InScaleInfo.InputToLocalX(EaseCurve->FloatCurve.GetKeyTime(KeyHandle)) , InScaleInfo.OutputToLocalY(EaseCurve->FloatCurve.GetKeyValue(KeyHandle)));
565   Объявляет — const FVector2D KeyIconLocation = KeyLocation - HalfKeyHitSize;
566   Объявляет — const bool bIsSelected = (KeyHandle == SelectedTangent.KeyHandle);
567   Объявляет — const FSlateBrush* KeyBrush = FAppStyle::GetBrush("CurveEd.CurveKey");
568   Объявляет — const int32 LayerToUse = bIsSelected ? SelectedLayerId : LayerId;
570   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerToUse, InGeometry.ToPaintGeometry(KeyHitSize, FSlateLayoutTransform(KeyIconLocation)), KeyBrush, InDrawEffects, KeyBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint())
576   Объявляет — const int32 KeyIndex = EaseCurve->FloatCurve.GetIndexSafe(KeyHandle);
578   Если (EaseCurve->FloatCurve.GetKeyInterpMode(KeyHandle) == RCIM_Cubic || LastInterpMode == RCIM_Cubic)
580     Если (KeyIndex == 0)
582       Вызывает PaintTangentHandle(InGeometry, OutDrawElements, LayerToUse, InDrawEffects, InWidgetStyle , KeyLocation, GetLeaveTangentScreenLocation(InScaleInfo, KeyHandle), bIsSelected)
585     Иначе
585       Если (KeyIndex == 1)
587         Вызывает PaintTangentHandle(InGeometry, OutDrawElements, LayerToUse, InDrawEffects, InWidgetStyle , KeyLocation, GetArriveTangentScreenLocation(InScaleInfo, KeyHandle), bIsSelected)
591   Иначе
593     Вызывает PaintTangentHandle(InGeometry, OutDrawElements, LayerToUse, InDrawEffects, InWidgetStyle , KeyLocation, GetLeaveTangentScreenLocation(InScaleInfo, KeyHandle), bIsSelected)
596     Вызывает PaintTangentHandle(InGeometry, OutDrawElements, LayerToUse, InDrawEffects, InWidgetStyle , KeyLocation, GetArriveTangentScreenLocation(InScaleInfo, KeyHandle), bIsSelected)
600   Записывает в LastInterpMode значение EaseCurve->FloatCurve.GetKeyInterpMode(KeyHandle)
603 Возвращает SelectedLayerId
```

<a id="sym-61392"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintTangentHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 606 · function

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintTangentHandle(const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle,const FVector2D & InKeyLocation,const FVector2D & InTangentLocation,const bool bInSelected) const
```

AST · строки 606–639

```
617 Объявляет — const FLinearColor LineColor = FAppStyle::GetColor("CurveEd.TangentColor");
619 Объявляет — TArray<FVector2D> LinePoints;
620 Вызывает LinePoints.Add(FVector2D(InKeyLocation))
621 Вызывает LinePoints.Add(FVector2D(InTangentLocation))
623 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId++, InGeometry.ToPaintGeometry() , LinePoints, InDrawEffects, LineColor, true, TangentHandleLineThickness)
629 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush(TEXT("Icons.BulletPoint"));
630 Объявляет — const FVector2D TangentIconLocation = InTangentLocation - HalfTangentDrawSize;
631 Объявляет — const FLinearColor HandleColor = bInSelected ? FStyleColors::AccentBlue.GetSpecifiedColor() : FLinearColor::White;
633 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InLayerId++ , InGeometry.ToPaintGeometry(TangentDrawSize, FSlateLayoutTransform(TangentIconLocation)) , ImageBrush, InDrawEffects, HandleColor * InWidgetStyle.GetColorAndOpacityTint())
638 Возвращает InLayerId
```

<a id="sym-61393"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintSelectionText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 641 · function

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintSelectionText(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects) const
```

AST · строки 641–668

```
647 Объявляет — const FSlateFontInfo FontInfo = FEaseCurveStyle::Get().GetFontStyle(TEXT("Editor.ErrorFont"));
648 Объявляет — const FText SelectionText = Tool->IsCurveEditorSelection() ? LOCTEXT("CurveEditorSelection", "Curve Editor Selection") : LOCTEXT("SequencerSelection", "Sequencer Selection");
652 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
653 Объявляет — const FVector2D TextSize = FontMeasure->Measure(SelectionText, FontInfo);
655 Объявляет — const float HalfInputX = InScaleInfo.InputToLocalX(0.5f);
656 Объявляет — const float FullOutputY = InScaleInfo.OutputToLocalY(1.0f);
658 Объявляет — const FVector2D HalfTextSize = TextSize * 0.5f;
659 Объявляет — const FVector2D ActualOffset(HalfInputX - HalfTextSize.X, FullOutputY - TextSize.Y);
661 Объявляет — static const FLinearColor TintColor = FStyleColors::Foreground.GetSpecifiedColor().CopyWithNewOpacity(0.5f);
663 Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++InLayerId , InGeometry.ToPaintGeometry(InGeometry.Size, FSlateLayoutTransform(ActualOffset)) , SelectionText, FontInfo, InDrawEffects, TintColor)
667 Возвращает InLayerId
```

<a id="sym-61394"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetRequireFocusToZoom

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 670 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::SetRequireFocusToZoom(const bool bInRequireFocusToZoom)
```

Выполняет присваивание bRequireFocusToZoom из bInRequireFocusToZoom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 670–673

```
672 Записывает в bRequireFocusToZoom значение bInRequireFocusToZoom
```

<a id="sym-61395"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnQueryShowFocus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 675 · function

```
TOptional<bool> UE::EaseCurveTool::SEaseCurveEditor::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 675–683

```
677 Если (bRequireFocusToZoom)
680   Возвращает TOptional<bool>(true)
682 Возвращает TOptional<bool>()
```

<a id="sym-61396"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 685 · function

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 685–715

```
687 Объявляет — const FKey EffectingButton = InMouseEvent.GetEffectingButton();
689 Записывает в DragState значение EDragState::PreDrag
691 Если (EffectingButton == EKeys::LeftMouseButton)
693   Записывает в MouseDownLocation значение InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition())
695   Если (!HasKeyboardFocus())
697     Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
700   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
702 Иначе
702   Если (EffectingButton == EKeys::RightMouseButton)
704     Если (HitTestCurves(InMyGeometry, InMouseEvent))
706       Вызывает FPlatformApplicationMisc::ClipboardCopy(*EaseCurve->GetTangents().ToJson())
708       Вызывает FEaseCurveTool::ShowNotificationMessage(LOCTEXT("EaseCurveToolTangentsCopied", "Ease Curve Tool Tangents Copied!"))
711     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
714 Возвращает FReply::Unhandled()
```

<a id="sym-61397"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseCaptureLost

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 717 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 717–725

```
719 Если (DragState == EDragState::DragTangent)
721   Вызывает OnDragEnd.ExecuteIfBound()
724 Записывает в DragState значение EDragState::None
```

<a id="sym-61398"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 727 · function

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 727–746

```
729 Если (this->HasMouseCapture())
731   Если (DragState == EDragState::PreDrag)
733     Вызывает ProcessClick(InMyGeometry, InMouseEvent)
735   Иначе
737     Вызывает EndDrag(InMyGeometry, InMouseEvent)
740   Вызывает ClearSelection()
742   Возвращает FReply::Handled().ReleaseMouseCapture()
745 Возвращает FReply::Unhandled()
```

<a id="sym-61399"></a>

## UE::EaseCurveTool::ClampViewRangeToDataIfBound

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 748 · function

```
void UE::EaseCurveTool::ClampViewRangeToDataIfBound(float & NewViewMin,float & NewViewMax,const TAttribute<TOptional<float>> & DataMin,const TAttribute<TOptional<float>> & DataMax,const float ViewRange)
```

AST · строки 748–763

```
751 Объявляет — const TOptional<float>& Min = DataMin.Get();
752 Объявляет — const TOptional<float>& Max = DataMax.Get();
753 Если (Min.IsSet() && NewViewMin < Min.GetValue())
755   Записывает в NewViewMin значение Min.GetValue()
756   Записывает в NewViewMax значение ViewRange
758 Иначе
758   Если (Max.IsSet() && NewViewMax > Max.GetValue())
760     Записывает в NewViewMin значение Max.GetValue() - ViewRange
761     Записывает в NewViewMax значение Max.GetValue()
```

<a id="sym-61400"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 765 · function

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 765–786

```
767 Вызывает UpdateCurveToolTip(InMyGeometry, InMouseEvent)
769 Если (this->HasMouseCapture())
771   Если (DragState == EDragState::PreDrag)
773     Вызывает TryStartDrag(InMyGeometry, InMouseEvent)
775   Если (DragState != EDragState::None)
777     Вызывает ProcessDrag(InMyGeometry, InMouseEvent)
780   Записывает в MouseMoveLocation значение InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition())
782   Возвращает FReply::Handled()
785 Возвращает FReply::Unhandled()
```

<a id="sym-61401"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 788 · function

```
TSharedRef<IToolTip> UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip()
```

AST · строки 788–846

```
790 Объявляет — const FEaseCurveTangents Tangents = EaseCurve->GetTangents();
792 Объявляет — SEaseCurvePreview::FArguments PreviewArgs;
793 Вызывает PreviewArgs.Tangents(Tangents) .PreviewSize(256.f) .CanExpandPreview(true) .CustomToolTip(false) .Animate(true) .DisplayRate(DisplayRate.Get()) .DrawMotionTrails(true)
801 Объявляет — const TSharedRef<SWidget> AdditionalContent = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 5.f, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SEaseCurveEditor::GetCurveToolTipInputText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 5.f, 0.f, 15.f) [ SNew(STextBlock) .Text(this, &SEaseCurveEditor::GetCurveToolTipOutputText) ];
817 Возвращает SNew(SToolTip) .TextMargin(0.f) .Visibility_Lambda([this]() { return (ToolTipIndex != INDEX_NONE) ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return (ToolTipIndex == INDEX_NONE) ? 0 : ToolTipIndex; }) + SWidgetSwitcher::Slot() [ SEaseCurvePreviewToolTip::CreateDefaultToolTip(PreviewArgs, AdditionalContent) ] + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Margin(FMargin(5.f)) .Text(StartTooltipText) ] + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Margin(FMargin(5.f)) .Text(EndTooltipText) ] ]
```

<a id="sym-61402"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip::__anon66a16c430302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 820 · function

```
UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip::__anon66a16c430302()
```

Лямбда AST · строки 820–822

```
819 Захват лямбды — [this]
821 Возвращает (ToolTipIndex != INDEX_NONE) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-61403"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip::__anon66a16c430402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 826 · function

```
UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip::__anon66a16c430402()
```

Лямбда AST · строки 826–828

```
825 Захват лямбды — [this]
827 Возвращает (ToolTipIndex == INDEX_NONE) ? 0 : ToolTipIndex
```

<a id="sym-61404"></a>

## UE::EaseCurveTool::SEaseCurveEditor::UpdateCurveToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 848 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::UpdateCurveToolTip(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 848–901

```
850 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InMyGeometry.GetLocalSize());
851 Объявляет — const FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
853 Объявляет — const float Time = ScaleInfo.LocalXToInput(MousePosition.X);
854 Объявляет — const float Value = EaseCurve->FloatCurve.Eval(Time);
855 Объявляет — const FVector2D TimeValueRange = FVector2D(Time, Value);
857 Объявляет — FNumberFormattingOptions FormattingOptions;
858 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
859 Записывает в CurveToolTipOutputText значение FText::Format(LOCTEXT("CurveToolTipValueFormat", "Value:\t{0}"), FText::AsNumber(TimeValueRange.Y, &FormattingOptions))
860 Записывает в CurveToolTipInputText значение FText::Format(LOCTEXT("CurveToolTipTimeFormat", "Time:\t{0}"), FText::AsNumber(TimeValueRange.X, &FormattingOptions))
862 Если (DragState != EDragState::None || HasDrawErrorMessage() || !CanEditCurve())
866   Записывает в ToolTipIndex значение INDEX_NONE
867   Вызывает CurveToolTip.Reset()
868   Вызывает SetToolTip(CurveToolTip)
869   Завершает вызов без значения
872 Если (StartTooltipText.IsSet() && HitTestKey(InMyGeometry, InMouseEvent, FVector2D(0.f, 0.f)))
874   Записывает в ToolTipIndex значение 1
876 Иначе
876   Если (EndTooltipText.IsSet() && HitTestKey(InMyGeometry, InMouseEvent, FVector2D(1.f, 1.f)))
878     Записывает в ToolTipIndex значение 2
880   Иначе
880     Если (HitTestCurves(InMyGeometry, InMouseEvent))
882       Записывает в ToolTipIndex значение 0
884     Иначе
886       Записывает в ToolTipIndex значение INDEX_NONE
889 Если (ToolTipIndex == INDEX_NONE)
891   Вызывает CurveToolTip.Reset()
892   Вызывает SetToolTip(CurveToolTip)
893   Завершает вызов без значения
896 Если (!CurveToolTip.IsValid())
898   Записывает в CurveToolTip значение CreateCurveToolTip()
899   Вызывает SetToolTip(CurveToolTip)
```

<a id="sym-61405"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseWheel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 903 · function

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 903–911

```
905 Если (!bRequireFocusToZoom || HasKeyboardFocus())
907   Вызывает ZoomView(FVector2D(MouseEvent.GetWheelDelta(), MouseEvent.GetWheelDelta()))
908   Возвращает FReply::Handled()
910 Возвращает FReply::Unhandled()
```

<a id="sym-61406"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ZoomView

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 913 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::ZoomView(const FVector2D & InDelta)
```

AST · строки 913–934

```
915 Объявляет — const FVector2D ZoomDelta = -0.1f * InDelta;
917 Объявляет — const float OutputViewSize = ViewMaxOutput - ViewMinOutput;
918 Объявляет — const float OutputChange = OutputViewSize * ZoomDelta.Y;
919 Объявляет — const float HalfOutputChange = OutputChange * 0.5f;
921 Объявляет — const float NewMinOutput = ViewMinOutput - HalfOutputChange;
922 Объявляет — const float NewMaxOutput = ViewMaxOutput + HalfOutputChange;
924 Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
926 Объявляет — const float InputViewSize = ViewMaxInput - ViewMinInput;
927 Объявляет — const float InputChange = InputViewSize * ZoomDelta.X;
928 Объявляет — const float HalfInputChange = InputChange * 0.5f;
930 Объявляет — const float NewMinInput = ViewMinInput - HalfInputChange;
931 Объявляет — const float NewMaxInput = ViewMaxInput + HalfInputChange;
933 Вызывает SetInputMinMax(NewMinInput, NewMaxInput)
```

<a id="sym-61407"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnKeyDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 936 · function

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 936–964

```
938 Объявляет — const FModifierKeysState& ModifierKeys = InKeyEvent.GetModifierKeys();
940 Объявляет — FReply Reply = FReply::Unhandled();
942 Если (ModifierKeys.IsAltDown())
944   Записывает в LockTangents значение MovingTangents
945   Записывает в Reply значение FReply::Handled()
947 Иначе
947   Если (ModifierKeys.IsControlDown())
949     Записывает в LockTangents значение MovingTangents
950     Записывает в Reply значение FReply::Handled()
952   Иначе
952     Если (ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown())
954       Записывает в LockTangents значение MovingTangents
955       Записывает в Reply значение FReply::Handled()
958 Если (OnKeyDownEvent.IsBound())
960   Записывает в Reply значение OnKeyDownEvent.Execute(MyGeometry, InKeyEvent)
963 Возвращает Reply
```

<a id="sym-61408"></a>

## UE::EaseCurveTool::SEaseCurveEditor::TryStartDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 966 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::TryStartDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 966–1015

```
968 Если (!CanEditCurve())
970   Завершает вызов без значения
973 Объявляет — const bool bLeftMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
974 Объявляет — const bool bMiddleMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
975 Объявляет — const bool bRightMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
977 Объявляет — const FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
978 Объявляет — const FVector2D DragVector = MousePosition - MouseDownLocation;
980 Если (DragVector.SizeSquared() >= FMath::Square(DragThreshold))
982   Если (bLeftMouseButton)
985     Объявляет — const FSelectedTangent HitTangent = HitTestTangentHandles(InMyGeometry, InMouseEvent);
986     Если (HitTangent.IsValid())
988       Записывает в SelectedTangent значение HitTangent
990       Вызывает OnDragStart.ExecuteIfBound()
992       Записывает в DragState значение EDragState::DragTangent
994       Записывает в PreDragTangents значение EaseCurve->GetTangents()
996     Иначе
999       Записывает в DragState значение EDragState::MarqueeSelect
1002   Иначе
1002     Если (bMiddleMouseButton)
1004       Записывает в DragState значение EDragState::Pan
1006     Иначе
1006       Если (bRightMouseButton)
1008         Записывает в DragState значение EDragState::Pan
1010       Иначе
1012         Записывает в DragState значение EDragState::None
```

<a id="sym-61409"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ProcessDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1017 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::ProcessDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1017–1057

```
1019 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InMyGeometry.GetLocalSize());
1020 Объявляет — const FVector2D ScreenDelta = InMouseEvent.GetCursorDelta();
1022 Объявляет — FVector2D InputDelta;
1023 Записывает в InputDelta.X значение ScreenDelta.X / ScaleInfo.PixelsPerInput
1024 Записывает в InputDelta.Y значение -ScreenDelta.Y / ScaleInfo.PixelsPerOutput
1026 Выбор ветви — switch (DragState)
1028   Ветка EDragState::DragTangent
1030     Объявляет — const FVector2D MousePositionScreen = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1031     Вызывает MoveSelectedTangent(ScaleInfo, MousePositionScreen - MouseDownLocation)
1032     Выходит из ближайшего цикла или switch — break;
1034   Ветка EDragState::Pan
1037     Объявляет — const float NewMinOutput = ViewMinOutput - InputDelta.Y;
1038     Объявляет — const float NewMaxOutput = ViewMaxOutput - InputDelta.Y;
1039     Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
1042     Объявляет — float NewMinInput = ViewMinInput - InputDelta.X;
1043     Объявляет — float NewMaxInput = ViewMaxInput - InputDelta.X;
1044     Вызывает ClampViewRangeToDataIfBound(NewMinInput, NewMaxInput, DataMinInput, DataMaxInput, ScaleInfo.ViewInputRange)
1045     Вызывает SetInputMinMax(NewMinInput, NewMaxInput)
1046     Выходит из ближайшего цикла или switch — break;
1048   Ветка EDragState::Zoom
1050     Объявляет — const FVector2D Delta = FVector2D(ScreenDelta.X * 0.05f, ScreenDelta.X * 0.05f);
1051     Вызывает ZoomView(Delta)
1052     Выходит из ближайшего цикла или switch — break;
1054   Ветка default
1055     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-61410"></a>

## UE::EaseCurveTool::SEaseCurveEditor::EndDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1059 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::EndDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1059–1074

```
1061 Если (DragState == EDragState::DragTangent)
1063   Вызывает OnDragEnd.ExecuteIfBound()
1065 Иначе
1065   Если (DragState == EDragState::MarqueeSelect)
1067     Если (!InMouseEvent.IsControlDown() && !InMouseEvent.IsShiftDown())
1069       Вызывает ClearSelection()
1073 Записывает в DragState значение EDragState::None
```

<a id="sym-61411"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ProcessClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1076 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::ProcessClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1076–1097

```
1078 Объявляет — const FKey EffectingButton = InMouseEvent.GetEffectingButton();
1080 Если (EffectingButton == EKeys::LeftMouseButton)
1082   Объявляет — const FSelectedTangent HitTangent = HitTestTangentHandles(InMyGeometry, InMouseEvent);
1083   Если (HitTangent.IsValid())
1085     Записывает в SelectedTangent значение HitTangent
1088 Иначе
1088   Если (EffectingButton == EKeys::RightMouseButton)
1090     Если (GetContextMenuContent.IsBound() && !HitTestCurves(InMyGeometry, InMouseEvent))
1092       Объявляет — const FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
1093       Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, GetContextMenuContent.Execute() , FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-61412"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1099 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::ClearSelection()
```

AST · строки 1099–1102

```
1101 Записывает в SelectedTangent значение FSelectedTangent()
```

<a id="sym-61413"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetDefaultOutput

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1104 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::SetDefaultOutput(const float InMinZoomRange)
```

AST · строки 1104–1111

```
1106 Объявляет — const float HalfMinZoomRange = InMinZoomRange * 0.5f;
1107 Объявляет — const float NewMinOutput = ViewMinOutput - HalfMinZoomRange;
1108 Объявляет — const float NewMaxOutput = ViewMaxOutput + HalfMinZoomRange;
1110 Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
```

<a id="sym-61414"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1113 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::ZoomToFit()
```

AST · строки 1113–1204

```
1115 Объявляет — const FRichCurveKey& StartKey = EaseCurve->GetStartKey();
1116 Объявляет — const FRichCurveKey& EndKey = EaseCurve->GetEndKey();
1118 Объявляет — const FVector2D ArriveTangentDir = CalcTangentDir(EndKey.ArriveTangent) * EndKey.ArriveTangentWeight;
1119 Объявляет — const FVector2D LeaveTangentDir = CalcTangentDir(StartKey.LeaveTangent) * StartKey.LeaveTangentWeight;
1121 Объявляет — const FVector2D StartKeyPosition(EaseCurve->FloatCurve.GetKeyTime(EaseCurve->GetStartKeyHandle()) , EaseCurve->FloatCurve.GetKeyValue(EaseCurve->GetStartKeyHandle()));
1123 Объявляет — const FVector2D EndKeyPosition(EaseCurve->FloatCurve.GetKeyTime(EaseCurve->GetEndKeyHandle()) , EaseCurve->FloatCurve.GetKeyValue(EaseCurve->GetEndKeyHandle()));
1125 Объявляет — const FVector2D ArrivePosition = -ArriveTangentDir + EndKeyPosition;
1126 Объявляет — const FVector2D LeavePosition = LeaveTangentDir - StartKeyPosition;
1130 Объявляет — float InMinX = FLT_MAX;
1131 Объявляет — float InMaxX = -FLT_MAX;
1133 Объявляет — float MinTimeX = 0.f;
1134 Объявляет — float MaxTimeX = 0.f;
1135 Вызывает EaseCurve->FloatCurve.GetTimeRange(MinTimeX, MaxTimeX)
1137 Записывает в InMinX значение FMath::Min(MinTimeX, InMinX)
1138 Записывает в InMaxX значение FMath::Max(MaxTimeX, InMaxX)
1140 Записывает в InMinX значение FMath::Min(LeavePosition.X, InMinX)
1141 Записывает в InMaxX значение FMath::Max(LeavePosition.X, InMaxX)
1143 Записывает в InMinX значение FMath::Min(ArrivePosition.X, InMinX)
1144 Записывает в InMaxX значение FMath::Max(ArrivePosition.X, InMaxX)
1147 Объявляет — float SizeX = InMaxX - InMinX;
1148 Если (SizeX < MinViewRange)
1150   Обновляет InMinX операцией -= с HalfMinViewRange
1151   Обновляет InMaxX операцией += с HalfMinViewRange
1152   Записывает в SizeX значение InMaxX - InMinX
1156 Обновляет InMinX операцией -= с FitMargin * SizeX
1157 Обновляет InMaxX операцией += с FitMargin * SizeX
1159 Вызывает SetInputMinMax(InMinX, InMaxX)
1164 Объявляет — float InMinY = FLT_MAX;
1165 Объявляет — float InMaxY = -FLT_MAX;
1167 Объявляет — float MinValY = 0.f;
1168 Объявляет — float MaxValY = 0.f;
1169 Вызывает EaseCurve->FloatCurve.GetValueRange(MinValY, MaxValY)
1171 Записывает в InMinY значение FMath::Min(MinValY, InMinY)
1172 Записывает в InMaxY значение FMath::Max(MaxValY, InMaxY)
1174 Записывает в InMinY значение FMath::Min(LeavePosition.Y, InMinY)
1175 Записывает в InMaxY значение FMath::Max(LeavePosition.Y, InMaxY)
1177 Записывает в InMinY значение FMath::Min(ArrivePosition.Y, InMinY)
1178 Записывает в InMaxY значение FMath::Max(ArrivePosition.Y, InMaxY)
1181 Если (InMaxY == InMinY)
1183   Записывает в InMaxY значение FMath::Max(InMaxY, 0.f)
1184   Записывает в InMinY значение FMath::Min(InMinY, 0.f)
1188 Объявляет — float SizeY = InMaxY - InMinY;
1189 Если (SizeY < MinViewRange)
1191   Вызывает SetDefaultOutput(MinViewRange)
1193   Записывает в InMinY значение ViewMinOutput
1194   Записывает в InMaxY значение ViewMaxOutput
1195   Записывает в SizeY значение InMaxY - InMinY
1199 Объявляет — const float NewMinOutputY = (InMinY - FitMargin * SizeY);
1200 Объявляет — const float NewMaxOutputY = (InMaxY + FitMargin * SizeY);
1202 Вызывает SetOutputMinMax(NewMinOutputY, NewMaxOutputY)
```

<a id="sym-61415"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetReferencerName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1206 · function

```
FString UE::EaseCurveTool::SEaseCurveEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SEaseCurveEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1209

```
1208 Возвращает TEXT("SEaseCurveEditor")
```

<a id="sym-61416"></a>

## UE::EaseCurveTool::SEaseCurveEditor::AddReferencedObjects

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1211 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EaseCurve. Сам вызов записан как отдельная инструкция.

AST · строки 1211–1214

```
1213 Вызывает Collector.AddReferencedObject(EaseCurve)
```

<a id="sym-61417"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetInputMinMax

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1216 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::SetInputMinMax(const float InNewMin,const float InNewMax)
```

AST · строки 1216–1220

```
1218 Записывает в ViewMinInput значение InNewMin
1219 Записывает в ViewMaxInput значение InNewMax
```

<a id="sym-61418"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetOutputMinMax

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1222 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::SetOutputMinMax(const float InNewMin,const float InNewMax)
```

AST · строки 1222–1226

```
1224 Записывает в ViewMinOutput значение InNewMin
1225 Записывает в ViewMaxOutput значение InNewMax
```

<a id="sym-61419"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestCurves

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1228 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::HitTestCurves(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent) const
```

AST · строки 1228–1243

```
1230 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InMyGeometry.GetLocalSize());
1231 Объявляет — const FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1233 Объявляет — const float Time = ScaleInfo.LocalXToInput(MousePosition.X);
1234 Объявляет — const float Value = ScaleInfo.OutputToLocalY(EaseCurve->FloatCurve.Eval(Time));
1236 Если (MousePosition.Y > (Value - HalfCurveHitSize.Y) && MousePosition.Y < (Value + HalfCurveHitSize.Y))
1239   Возвращает true
1242 Возвращает false
```

<a id="sym-61420"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1245 · function

```
SEaseCurveEditor::FSelectedTangent UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent) const
```

AST · строки 1245–1298

```
1247 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InMyGeometry.GetLocalSize());
1248 Объявляет — const FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1250 Объявляет — auto IsInside = [&MousePosition](const FVector2D& InPosition) -> bool { return MousePosition.Y > (InPosition.Y - HalfTangentHitSize.Y) && MousePosition.Y < (InPosition.Y + HalfTangentHitSize.Y) && MousePosition.X > (InPosition.X - HalfTangentHitSize.X) && MousePosition.X < (InPosition.X + HalfTangentHitSize.X); };
1258 Объявляет — FSelectedTangent OutTangent;
1260 Объявляет — const FKeyHandle StartKeyHandle = EaseCurve->FloatCurve.GetFirstKeyHandle();
1261 Вызывает check(StartKeyHandle != FKeyHandle::Invalid())
1262 Объявляет — const FKeyHandle EndKeyHandle = EaseCurve->FloatCurve.GetLastKeyHandle();
1263 Вызывает check(EndKeyHandle != FKeyHandle::Invalid())
1265 Объявляет — const FVector2D StartTangentScreenLocation = GetLeaveTangentScreenLocation(ScaleInfo, StartKeyHandle);
1266 Объявляет — const FVector2D EndTangentScreenLocation = GetArriveTangentScreenLocation(ScaleInfo, EndKeyHandle);
1268 Объявляет — const FVector2D StartKeyPosition(EaseCurve->FloatCurve.GetKeyTime(StartKeyHandle), EaseCurve->FloatCurve.GetKeyValue(StartKeyHandle));
1269 Объявляет — const FVector2D EndKeyPosition(EaseCurve->FloatCurve.GetKeyTime(EndKeyHandle), EaseCurve->FloatCurve.GetKeyValue(EndKeyHandle));
1271 Объявляет — const float StartDeltaPosition = (StartKeyPosition - StartTangentScreenLocation).Size();
1272 Объявляет — const float EndDeltaPosition = (EndKeyPosition - EndTangentScreenLocation).Size();
1274 Объявляет — const bool bIsInsideStartHandle = IsInside(StartTangentScreenLocation);
1275 Объявляет — const bool bIsInsideEndHandle = IsInside(EndTangentScreenLocation);
1277 Если (bIsInsideStartHandle && bIsInsideEndHandle)
1279   Если (StartDeltaPosition < EndDeltaPosition)
1281     Записывает в OutTangent значение FSelectedTangent(StartKeyHandle, false)
1283   Иначе
1283     Если (EndDeltaPosition < StartDeltaPosition)
1285       Записывает в OutTangent значение FSelectedTangent(EndKeyHandle, true)
1288 Иначе
1288   Если (bIsInsideStartHandle)
1290     Записывает в OutTangent значение FSelectedTangent(StartKeyHandle, false)
1292   Иначе
1292     Если (bIsInsideEndHandle)
1294       Записывает в OutTangent значение FSelectedTangent(EndKeyHandle, true)
1297 Возвращает OutTangent
```

<a id="sym-61421"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles::__anon66a16c430502

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1251 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles::__anon66a16c430502(const FVector2D& InPosition)
```

Лямбда AST · строки 1251–1256

```
1250 Захват лямбды — [&MousePosition]
1252 Возвращает MousePosition.Y > (InPosition.Y - HalfTangentHitSize.Y) && MousePosition.Y < (InPosition.Y + HalfTangentHitSize.Y) && MousePosition.X > (InPosition.X - HalfTangentHitSize.X) && MousePosition.X < (InPosition.X + HalfTangentHitSize.X)
```

<a id="sym-61422"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1300 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::HitTestKey(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent,const FVector2D & InInputPosition) const
```

AST · строки 1300–1312

```
1302 Объявляет — const FTrackScaleInfo ScaleInfo(ViewMinInput, ViewMaxInput, ViewMinOutput, ViewMaxOutput, InMyGeometry.GetLocalSize());
1303 Объявляет — const FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1305 Объявляет — const float Time = ScaleInfo.InputToLocalX(InInputPosition.X);
1306 Объявляет — const float Value = ScaleInfo.OutputToLocalY(InInputPosition.Y);
1308 Возвращает MousePosition.Y > (Value - HalfKeyHitSize.Y) && MousePosition.Y < (Value + HalfKeyHitSize.Y) && MousePosition.X > (Time - HalfKeyHitSize.X) && MousePosition.X < (Time + HalfKeyHitSize.X)
```

<a id="sym-61423"></a>

## UE::EaseCurveTool::SEaseCurveEditor::MoveSelectedTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1314 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::MoveSelectedTangent(const FTrackScaleInfo & InScaleInfo,const FVector2D & InScreenDelta)
```

AST · строки 1314–1418

```
1316 Если (!SelectedTangent.IsValid())
1318   Завершает вызов без значения
1321 Объявляет — const FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
1322 Объявляет — const bool bIsAltOnly = ModifierKeysState.IsAltDown() && !ModifierKeysState.IsControlDown() && !ModifierKeysState.IsShiftDown();
1323 Объявляет — const bool bIsControlOnly = !ModifierKeysState.IsAltDown() && ModifierKeysState.IsControlDown() && !ModifierKeysState.IsShiftDown();
1324 Объявляет — const bool bIsControlAlt = ModifierKeysState.IsAltDown() && ModifierKeysState.IsControlDown();
1326 Объявляет — const FVector2D SelectedKeyPosition(EaseCurve->FloatCurve.GetKeyTime(SelectedTangent.KeyHandle) , EaseCurve->FloatCurve.GetKeyValue(SelectedTangent.KeyHandle));
1329 Объявляет — const bool bSnapLocation = (bGridSnap.IsSet() && GridSize.IsSet()) ? (bGridSnap.Get() && !ModifierKeysState.IsShiftDown()) || (!bGridSnap.Get() && ModifierKeysState.IsShiftDown()) : false;
1333 Записывает в MovingTangents значение PreDragTangents
1334 Объявляет — FEaseCurveTangents NewTangents = MovingTangents;
1336 Если (!SelectedTangent.bIsArrival)
1338   Объявляет — const FVector2D LeaveTangentScreenLocation = InScreenDelta + GetLeaveTangentScreenLocation(InScaleInfo , SelectedKeyPosition, PreDragTangents.Start, PreDragTangents.StartWeight);
1341   Объявляет — FVector2D NewLeaveDir(InScaleInfo.LocalXToInput(LeaveTangentScreenLocation.X) , InScaleInfo.LocalYToOutput(LeaveTangentScreenLocation.Y));
1343   Записывает в NewLeaveDir.X значение FMath::Clamp(NewLeaveDir.X, 0.f, 1.f)
1344   Записывает в NewLeaveDir.Y значение FMath::Clamp(NewLeaveDir.Y, -10.f, 10.f)
1345   Если (bSnapLocation)
1347     Записывает в NewLeaveDir значение SnapLocation(NewLeaveDir)
1349   Объявляет — const FVector2D NewLeaveDirDelta = NewLeaveDir - SelectedKeyPosition;
1351   Записывает в MovingTangents.Start значение CalcTangent(NewLeaveDirDelta)
1352   Записывает в MovingTangents.StartWeight значение NewLeaveDirDelta.Size()
1354   Если (bIsAltOnly)
1356     Записывает в NewTangents.Start значение LockTangents.Start
1357     Записывает в NewTangents.StartWeight значение MovingTangents.StartWeight
1359   Иначе
1359     Если (bIsControlOnly)
1361       Записывает в NewTangents.Start значение MovingTangents.Start
1362       Записывает в NewTangents.StartWeight значение LockTangents.StartWeight
1364     Иначе
1366       Записывает в NewTangents.Start значение MovingTangents.Start
1367       Записывает в NewTangents.StartWeight значение MovingTangents.StartWeight
1369       Если (bIsControlAlt)
1371         Записывает в NewTangents.End значение NewTangents.Start
1372         Записывает в NewTangents.EndWeight значение MovingTangents.StartWeight
1376 Иначе
1378   Объявляет — const FVector2D ArriveTangentScreenLocation = InScreenDelta + GetArriveTangentScreenLocation(InScaleInfo , SelectedKeyPosition, PreDragTangents.End, PreDragTangents.EndWeight);
1381   Объявляет — FVector2D NewArriveDir(InScaleInfo.LocalXToInput(ArriveTangentScreenLocation.X) , InScaleInfo.LocalYToOutput(ArriveTangentScreenLocation.Y));
1383   Записывает в NewArriveDir.X значение FMath::Clamp(NewArriveDir.X, 0.f, 1.f)
1384   Записывает в NewArriveDir.Y значение FMath::Clamp(NewArriveDir.Y, -10.f, 10.f)
1385   Если (bSnapLocation)
1387     Записывает в NewArriveDir значение SnapLocation(NewArriveDir)
1389   Объявляет — const FVector2D NewArriveDirDelta = NewArriveDir - SelectedKeyPosition;
1391   Записывает в MovingTangents.End значение CalcTangent(-1.f * NewArriveDirDelta)
1392   Записывает в MovingTangents.EndWeight значение NewArriveDirDelta.Size()
1394   Если (bIsAltOnly)
1396     Записывает в NewTangents.End значение LockTangents.End
1397     Записывает в NewTangents.EndWeight значение MovingTangents.EndWeight
1399   Иначе
1399     Если (bIsControlOnly)
1401       Записывает в NewTangents.End значение MovingTangents.End
1402       Записывает в NewTangents.EndWeight значение LockTangents.EndWeight
1404     Иначе
1406       Записывает в NewTangents.End значение MovingTangents.End
1407       Записывает в NewTangents.EndWeight значение MovingTangents.EndWeight
1409       Если (bIsControlAlt)
1411         Записывает в NewTangents.Start значение NewTangents.End
1412         Записывает в NewTangents.StartWeight значение MovingTangents.EndWeight
1417 Вызывает OnTangentsChanged.ExecuteIfBound(NewTangents)
```

<a id="sym-61424"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1420 · function

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FKeyHandle & InKeyHandle) const
```

AST · строки 1420–1425

```
1422 Объявляет — const FVector2d KeyPosition(EaseCurve->FloatCurve.GetKeyTime(InKeyHandle), EaseCurve->FloatCurve.GetKeyValue(InKeyHandle));
1423 Объявляет — const FRichCurveKey& RichKey = EaseCurve->FloatCurve.GetKey(InKeyHandle);
1424 Возвращает GetArriveTangentScreenLocation(InScaleInfo, KeyPosition, RichKey.ArriveTangent, RichKey.ArriveTangentWeight)
```

<a id="sym-61425"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1427 · function

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FVector2d & InKeyPosition,const float InTangent,const float InWeight) const
```

AST · строки 1427–1443

```
1431 Объявляет — const FVector2d ArriveTangentDir = CalcTangentDir(InTangent);
1432 Объявляет — const FVector2d ArrivePosition = -ArriveTangentDir + InKeyPosition;
1434 Объявляет — FVector2d OutScreenArrivePosition = FVector2D(InScaleInfo.InputToLocalX(ArrivePosition.X), InScaleInfo.OutputToLocalY(ArrivePosition.Y));
1437 Объявляет — const FVector2d KeyScreenPosition = FVector2D(InScaleInfo.InputToLocalX(InKeyPosition.X), InScaleInfo.OutputToLocalY(InKeyPosition.Y));
1439 Объявляет — const FVector2d DeltaScreenPosition = OutScreenArrivePosition - KeyScreenPosition;
1440 Записывает в OutScreenArrivePosition значение KeyScreenPosition + (DeltaScreenPosition * InWeight)
1442 Возвращает OutScreenArrivePosition
```

<a id="sym-61426"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1445 · function

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FKeyHandle & InKeyHandle) const
```

AST · строки 1445–1450

```
1447 Объявляет — const FVector2d KeyPosition(EaseCurve->FloatCurve.GetKeyTime(InKeyHandle), EaseCurve->FloatCurve.GetKeyValue(InKeyHandle));
1448 Объявляет — const FRichCurveKey& RichKey = EaseCurve->FloatCurve.GetKey(InKeyHandle);
1449 Возвращает GetLeaveTangentScreenLocation(InScaleInfo, KeyPosition, RichKey.LeaveTangent, RichKey.LeaveTangentWeight)
```

<a id="sym-61427"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1452 · function

```
FVector2D UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FVector2d & InKeyPosition,const float InTangent,const float InWeight) const
```

AST · строки 1452–1468

```
1456 Объявляет — const FVector2d LeaveTangentDir = CalcTangentDir(InTangent);
1457 Объявляет — const FVector2d LeavePosition = LeaveTangentDir + InKeyPosition;
1459 Объявляет — FVector2d OutScreenLeavePosition = FVector2D(InScaleInfo.InputToLocalX(LeavePosition.X), InScaleInfo.OutputToLocalY(LeavePosition.Y));
1462 Объявляет — const FVector2d KeyScreenPosition = FVector2D(InScaleInfo.InputToLocalX(InKeyPosition.X), InScaleInfo.OutputToLocalY(InKeyPosition.Y));
1464 Объявляет — const FVector2d DeltaScreenPosition = OutScreenLeavePosition - KeyScreenPosition;
1465 Записывает в OutScreenLeavePosition значение KeyScreenPosition + (DeltaScreenPosition * InWeight)
1467 Возвращает OutScreenLeavePosition
```

<a id="sym-61428"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnObjectPropertyChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1470 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1470–1476

```
1472 Если (EaseCurve && EaseCurve->GetOwners().Contains(Object))
1474   Вызывает ClearSelection()
```

<a id="sym-61429"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PostUndo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1478 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::PostUndo(const bool bInSuccess)
```

Передаёт управление ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1478–1481

```
1480 Вызывает ClearSelection()
```

<a id="sym-61430"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PostRedo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1483 · function

```
void UE::EaseCurveTool::SEaseCurveEditor::PostRedo(const bool bInSuccess)
```

Передаёт управление PostUndo с аргументами bInSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1483–1486

```
1485 Вызывает PostUndo(bInSuccess)
```

<a id="sym-61431"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SnapLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1488 · function

```
FVector2D UE::EaseCurveTool::SEaseCurveEditor::SnapLocation(const FVector2D & InLocation) const
```

AST · строки 1488–1508

```
1490 Если (!GridSize.IsSet())
1492   Возвращает InLocation
1495 Объявляет — const double SnapGridSize = GridSize.Get();
1496 Если (SnapGridSize == 0.f)
1498   Возвращает InLocation
1501 Объявляет — const double SnapStep = 1.f / SnapGridSize;
1503 Объявляет — FVector2d OutLocation;
1504 Записывает в OutLocation.X значение FMath::RoundToInt(InLocation.X / SnapStep) * SnapStep
1505 Записывает в OutLocation.Y значение FMath::RoundToInt(InLocation.Y / SnapStep) * SnapStep
1507 Возвращает OutLocation
```

<a id="sym-61432"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HasDrawErrorMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1510 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::HasDrawErrorMessage() const
```

AST · строки 1510–1513

```
1512 Возвращает ErrorMessage.IsSet() && ErrorMessage.Get().IsSet()
```

<a id="sym-61433"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CanEditCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.cpp, строка 1515 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::CanEditCurve() const
```

Возвращает результат bCanEditCurve.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1518

```
1517 Возвращает bCanEditCurve.Get(false)
```

<a id="sym-61434"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 33 · function

```
UE::EaseCurveTool::SEaseCurveEditor::SLATE_BEGIN_ARGS(SEaseCurveEditor)
```

AST · строки 33–46

```
34 Инициализирует — : _DisplayRate(FFrameRate(30, 1)) , _ShowInputGridNumbers(true) , _ShowOutputGridNumbers(true) , _NormalAreaColor(FLinearColor(1.0f, 1.0f, 1.0f, 0.05f)) , _NormalBoundsColor(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) , _GridSnap(false) , _GridColor(FLinearColor(0.1f, 0.1f, 0.1f, 0.1f)) , _ExtendedGridColor(FLinearColor(0.02f, 0.02f, 0.02f, 0.5f)) , _CurveThickness(2.5f) , _CurveColor(FLinearColor::White)
45 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-61435"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SLATE_ATTRIBUTE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 47 · prototype

```
UE::EaseCurveTool::SEaseCurveEditor::SLATE_ATTRIBUTE(TOptional<float>,DataMinInput)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-61436"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CalcTangentDir

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 85 · prototype

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::CalcTangentDir(const double InTangent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61377)

<a id="sym-61437"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CalcTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 86 · prototype

```
float UE::EaseCurveTool::SEaseCurveEditor::CalcTangent(const FVector2d & InHandleDelta)
```

[Разбор связанной реализации](symbols-0062.md#sym-61378)

<a id="sym-61438"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 88 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::ZoomToFit()
```

[Разбор связанной реализации](symbols-0062.md#sym-61414)

<a id="sym-61439"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetRequireFocusToZoom

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 91 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::SetRequireFocusToZoom(const bool bInRequireFocusToZoom)
```

[Разбор связанной реализации](symbols-0062.md#sym-61394)

Комментарий исходника

```
Set flag that allows scrolling up/down over the widget from the outside without it handling the scroll wheel event.
```

<a id="sym-61440"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetSelectedKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 93 · function

```
FKeyHandle UE::EaseCurveTool::SEaseCurveEditor::GetSelectedKeyHandle() const
```

AST · строки 93–93

```
93 Возвращает SelectedTangent.KeyHandle
```

<a id="sym-61441"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HasDrawErrorMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 95 · prototype

```
bool UE::EaseCurveTool::SEaseCurveEditor::HasDrawErrorMessage() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61432)

<a id="sym-61442"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CanEditCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 96 · prototype

```
bool UE::EaseCurveTool::SEaseCurveEditor::CanEditCurve() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61433)

<a id="sym-61443"></a>

## UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::FSelectedTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 118 · function

```
UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::FSelectedTangent()
```

AST · строки 118–120

```
119 Инициализирует — : KeyHandle(FKeyHandle::Invalid()), bIsArrival(false)
120 Пустое тело функции.
```

<a id="sym-61444"></a>

## UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::FSelectedTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 121 · function

```
UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::FSelectedTangent(const FKeyHandle InKey,const bool bInIsArrival)
```

AST · строки 121–123

```
122 Инициализирует — : KeyHandle(InKey), bIsArrival(bInIsArrival)
123 Пустое тело функции.
```

<a id="sym-61445"></a>

## UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::operator ==

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 125 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::operator ==(const FSelectedTangent & InOther) const
```

AST · строки 125–128

```
127 Возвращает (KeyHandle == InOther.KeyHandle) && (bIsArrival == InOther.bIsArrival)
```

<a id="sym-61446"></a>

## UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::IsValid

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 130 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::FSelectedTangent::IsValid() const
```

AST · строки 130–133

```
132 Возвращает KeyHandle != FKeyHandle::Invalid()
```

<a id="sym-61447"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 141 · prototype

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FKeyHandle & InKeyHandle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61424)

<a id="sym-61448"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 142 · prototype

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetArriveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FVector2d & InKeyPosition,const float InTangent,const float InWeight) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61425)

<a id="sym-61449"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 145 · prototype

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FKeyHandle & InKeyHandle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61426)

<a id="sym-61450"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 146 · prototype

```
FVector2d UE::EaseCurveTool::SEaseCurveEditor::GetLeaveTangentScreenLocation(const FTrackScaleInfo & InScaleInfo,const FVector2d & InKeyPosition,const float InTangent,const float InWeight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-61451"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 149 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::ClearSelection()
```

[Разбор связанной реализации](symbols-0062.md#sym-61412)

<a id="sym-61452"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintGrid

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 151 · prototype

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintGrid(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FSlateRect & InMyCullingRect,const ESlateDrawEffect InDrawEffects) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61386)

<a id="sym-61453"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintNormalBounds

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 158 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::PaintNormalBounds(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FSlateRect & InMyCullingRect,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61387)

<a id="sym-61454"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 166 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::PaintCurve(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,const ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61388)

<a id="sym-61455"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintKeys

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 174 · prototype

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintKeys(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61391)

<a id="sym-61456"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintTangentHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 181 · prototype

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintTangentHandle(const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects,const FWidgetStyle & InWidgetStyle,const FVector2D & InKeyLocation,const FVector2D & InTangentLocation,const bool bInSelected) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61392)

<a id="sym-61457"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PaintSelectionText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 190 · prototype

```
int32 UE::EaseCurveTool::SEaseCurveEditor::PaintSelectionText(const FTrackScaleInfo & InScaleInfo,const FGeometry & InGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const ESlateDrawEffect InDrawEffects) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61393)

<a id="sym-61458"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PostUndo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 197 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::PostUndo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0062.md#sym-61429)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-61459"></a>

## UE::EaseCurveTool::SEaseCurveEditor::PostRedo

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 198 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::PostRedo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0062.md#sym-61430)

<a id="sym-61460"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetReferencerName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 202 · prototype

```
FString UE::EaseCurveTool::SEaseCurveEditor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61415)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-61461"></a>

## UE::EaseCurveTool::SEaseCurveEditor::AddReferencedObjects

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 203 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0062.md#sym-61416)

<a id="sym-61462"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SupportsKeyboardFocus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 207 · function

```
bool UE::EaseCurveTool::SEaseCurveEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–207

```
207 Возвращает true
```

<a id="sym-61463"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 208 · prototype

```
FVector2D UE::EaseCurveTool::SEaseCurveEditor::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61383)

<a id="sym-61464"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 210 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61396)

<a id="sym-61465"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 211 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61398)

<a id="sym-61466"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 212 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61400)

<a id="sym-61467"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseWheel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 213 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61405)

<a id="sym-61468"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnKeyDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 214 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61407)

<a id="sym-61469"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnMouseCaptureLost

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 215 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61397)

<a id="sym-61470"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnQueryShowFocus

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 217 · prototype

```
TOptional<bool> UE::EaseCurveTool::SEaseCurveEditor::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61395)

<a id="sym-61471"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnPaint

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 219 · prototype

```
int32 UE::EaseCurveTool::SEaseCurveEditor::OnPaint(const FPaintArgs & InArgs,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61384)

<a id="sym-61472"></a>

## UE::EaseCurveTool::SEaseCurveEditor::TryStartDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 228 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::TryStartDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61408)

<a id="sym-61473"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ProcessDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 229 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::ProcessDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61409)

<a id="sym-61474"></a>

## UE::EaseCurveTool::SEaseCurveEditor::EndDrag

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 230 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::EndDrag(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61410)

<a id="sym-61475"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ProcessClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 232 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::ProcessClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61411)

<a id="sym-61476"></a>

## UE::EaseCurveTool::SEaseCurveEditor::ZoomView

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 234 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::ZoomView(const FVector2D & InDelta)
```

[Разбор связанной реализации](symbols-0062.md#sym-61406)

<a id="sym-61477"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 237 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::CreateLinesForSegment(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode,const TPair<float,float> & InStartKeyTimeValue,const TPair<float,float> & InEndKeyTimeValue,TArray<FVector2D> & OutLinePoints,TArray<FLinearColor> & OutLineColors,const FTrackScaleInfo & InScaleInfo) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61389)

Комментарий исходника

```
Generates the line(s) for rendering between KeyIndex and the following key.
```

<a id="sym-61478"></a>

## UE::EaseCurveTool::SEaseCurveEditor::MoveSelectedTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 243 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::MoveSelectedTangent(const FTrackScaleInfo & InScaleInfo,const FVector2D & InScreenDelta)
```

[Разбор связанной реализации](symbols-0062.md#sym-61423)

<a id="sym-61479"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SnapLocation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 245 · prototype

```
FVector2D UE::EaseCurveTool::SEaseCurveEditor::SnapLocation(const FVector2D & InLocation) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61431)

<a id="sym-61480"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipInputText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 247 · prototype

```
FText UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipInputText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61380)

<a id="sym-61481"></a>

## UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipOutputText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 248 · prototype

```
FText UE::EaseCurveTool::SEaseCurveEditor::GetCurveToolTipOutputText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61381)

<a id="sym-61482"></a>

## UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 250 · prototype

```
TSharedRef<IToolTip> UE::EaseCurveTool::SEaseCurveEditor::CreateCurveToolTip()
```

[Разбор связанной реализации](symbols-0062.md#sym-61401)

<a id="sym-61483"></a>

## UE::EaseCurveTool::SEaseCurveEditor::UpdateCurveToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 251 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::UpdateCurveToolTip(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61404)

<a id="sym-61484"></a>

## UE::EaseCurveTool::SEaseCurveEditor::OnObjectPropertyChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 253 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61428)

<a id="sym-61485"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetDefaultOutput

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 256 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::SetDefaultOutput(const float InMinZoomRange)
```

[Разбор связанной реализации](symbols-0062.md#sym-61413)

Комментарий исходника

```
Set Default output values when range is too small
```

<a id="sym-61486"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetInputMinMax

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 258 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::SetInputMinMax(const float InNewMin,const float InNewMax)
```

[Разбор связанной реализации](symbols-0062.md#sym-61417)

<a id="sym-61487"></a>

## UE::EaseCurveTool::SEaseCurveEditor::SetOutputMinMax

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 259 · prototype

```
void UE::EaseCurveTool::SEaseCurveEditor::SetOutputMinMax(const float InNewMin,const float InNewMax)
```

[Разбор связанной реализации](symbols-0062.md#sym-61418)

<a id="sym-61488"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestCurves

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 261 · prototype

```
bool UE::EaseCurveTool::SEaseCurveEditor::HitTestCurves(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61419)

<a id="sym-61489"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 262 · prototype

```
FSelectedTangent UE::EaseCurveTool::SEaseCurveEditor::HitTestTangentHandles(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61420)

<a id="sym-61490"></a>

## UE::EaseCurveTool::SEaseCurveEditor::HitTestKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveEditor.h, строка 263 · prototype

```
bool UE::EaseCurveTool::SEaseCurveEditor::HitTestKey(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent,const FVector2D & InInputPosition) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61422)

<a id="sym-61491"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.cpp, строка 15 · function

```
void UE::EaseCurveTool::SEaseCurveLibraryComboBox::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 15–59

```
17 Записывает в WeakTool значение InTool
19 Записывает в PresetLibraryFactory значение TStrongObjectPtr(NewObject<UEaseCurveLibraryFactory>())
20 Вызывает PresetLibraryFactory->AddToRoot()
22 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("OpenEaseCurveToolTabToolTip", "Open the Ease Curve Tool in its own tab window")) .Visibility(this, &SEaseCurveLibraryComboBox::GetOpenTabButtonVisibility) .OnClicked(this, &SEaseCurveLibraryComboBox::OpenEaseCurveToolTab) [ SNew(SImage) .DesiredSizeOverride(FVector2D(FEaseCurveStyle::Get().GetFloat(TEXT("ToolButton.ImageSize")))) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Profiler.EventGraph.ExpandSelection"))) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UEaseCurveLibrary::StaticClass()) .NewAssetFactories(TArray<UFactory*> { PresetLibraryFactory.Get() }) .AllowClear(false) .AllowCreate(true) .DisplayThumbnail(true) .DisplayUseSelected(true) .DisplayBrowse(true) .ObjectPath(this, &SEaseCurveLibraryComboBox::GetSelectedPath) .OnObjectChanged(this, &SEaseCurveLibraryComboBox::HandleLibrarySelected) ] ]
```

<a id="sym-61492"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetSelectedPath

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.cpp, строка 61 · function

```
FString UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetSelectedPath() const
```

AST · строки 61–69

```
63 Объявляет — const UEaseCurveLibrary* const PresetLibrary = WeakTool.IsValid() ? WeakTool.Pin()->GetPresetLibrary() : nullptr;
64 Если (PresetLibrary)
66   Возвращает PresetLibrary->GetPathName()
68 Возвращает FString()
```

<a id="sym-61493"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::HandleLibrarySelected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.cpp, строка 71 · function

```
void UE::EaseCurveTool::SEaseCurveLibraryComboBox::HandleLibrarySelected(const FAssetData & InAssetData)
```

AST · строки 71–82

```
73 Объявляет — const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin();
74 Если (!Tool.IsValid())
76   Завершает вызов без значения
80 Объявляет — UEaseCurveLibrary* const PresetLibrary = Cast<UEaseCurveLibrary>(InAssetData.GetAsset());
81 Вызывает Tool->SetPresetLibrary(PresetLibrary)
```

<a id="sym-61494"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetOpenTabButtonVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.cpp, строка 84 · function

```
EVisibility UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetOpenTabButtonVisibility() const
```

AST · строки 84–92

```
86 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
88   Возвращает (!Tool->GetPresetLibrary() || Tool->IsToolTabVisible()) ? EVisibility::Collapsed : EVisibility::Visible
91 Возвращает EVisibility::Collapsed
```

<a id="sym-61495"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::OpenEaseCurveToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.cpp, строка 94 · function

```
FReply UE::EaseCurveTool::SEaseCurveLibraryComboBox::OpenEaseCurveToolTab()
```

AST · строки 94–101

```
96 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
98   Вызывает Tool->ShowHideToolTab(true)
100 Возвращает FReply::Handled()
```

<a id="sym-61496"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 17 · function

```
UE::EaseCurveTool::SEaseCurveLibraryComboBox::SLATE_BEGIN_ARGS(SEaseCurveLibraryComboBox)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-61497"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::SLATE_END_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 19 · prototype

```
UE::EaseCurveTool::SEaseCurveLibraryComboBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-61498"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetSelectedPath

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 24 · prototype

```
FString UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetSelectedPath() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61492)

<a id="sym-61499"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::HandleLibrarySelected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 25 · prototype

```
void UE::EaseCurveTool::SEaseCurveLibraryComboBox::HandleLibrarySelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0062.md#sym-61493)

<a id="sym-61500"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetOpenTabButtonVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 27 · prototype

```
EVisibility UE::EaseCurveTool::SEaseCurveLibraryComboBox::GetOpenTabButtonVisibility() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61494)

<a id="sym-61501"></a>

## UE::EaseCurveTool::SEaseCurveLibraryComboBox::OpenEaseCurveToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveLibraryComboBox.h, строка 28 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveLibraryComboBox::OpenEaseCurveToolTab()
```

[Разбор связанной реализации](symbols-0062.md#sym-61495)

<a id="sym-61502"></a>

## UE::EaseCurveTool::SEaseCurvePreset::~SEaseCurvePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 21 · function

```
UE::EaseCurveTool::SEaseCurvePreset::~SEaseCurvePreset()
```

AST · строки 21–32

```
23 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
25   Вызывает Tool->OnPresetLibraryChanged().RemoveAll(this)
28 Если (UEaseCurveLibrary* const CurrentLibrary = WeakCurrentLibrary.Get())
30   Вызывает CurrentLibrary->OnPresetChanged().RemoveAll(this)
```

<a id="sym-61503"></a>

## UE::EaseCurveTool::SEaseCurvePreset::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 34 · function

```
void UE::EaseCurveTool::SEaseCurvePreset::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 34–115

```
36 Записывает в WeakTool значение InTool
38 Записывает в DisplayRate значение InArgs._DisplayRate
39 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
40 Записывает в OnQuickPresetChanged значение InArgs._OnQuickPresetChanged
41 Записывает в OnGetNewPresetTangents значение InArgs._OnGetNewPresetTangents
43 Вызывает InTool->OnPresetLibraryChanged().AddSP(this, &SEaseCurvePreset::HandleLibraryChanged)
45 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return bIsCreatingNewPreset ? 1 : 0; }) + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(PresetComboBox, SEaseCurvePresetComboBox, InTool) .DisplayRate(DisplayRate) .OnPresetChanged(OnPresetChanged) .OnQuickPresetChanged(OnQuickPresetChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("AddNewPresetToolTip", "Save the current ease curve as a new preset")) .IsEnabled_Lambda([this]() { return !PresetComboBox->HasSelection(); }) .OnClicked(this, &SEaseCurvePreset::OnCreateNewPresetClick) [ SNew(SImage) .DesiredSizeOverride(FVector2D(FEaseCurveStyle::Get().GetFloat(TEXT("ToolButton.ImageSize")))) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Plus"))) ] ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(NewPresetNameTextBox, SEditableTextBox) .OnKeyDownHandler(this, &SEaseCurvePreset::OnNewPresetKeyDownHandler) .OnTextCommitted(this, &SEaseCurvePreset::OnNewPresetTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("CancelNewPresetToolTip", "Cancels the current new ease curve preset operation")) .IsEnabled_Lambda([this]() { return !PresetComboBox->HasSelection(); }) .OnClicked(this, &SEaseCurvePreset::OnCancelNewPresetClick) [ SNew(SImage) .DesiredSizeOverride(FVector2D(FEaseCurveStyle::Get().GetFloat(TEXT("ToolButton.ImageSize")))) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.X"))) ] ] ] ]
```

<a id="sym-61504"></a>

## UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 49 · function

```
UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0102()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает bIsCreatingNewPreset ? 1 : 0
```

<a id="sym-61505"></a>

## UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 72 · function

```
UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0202()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Возвращает !PresetComboBox->HasSelection()
```

<a id="sym-61506"></a>

## UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 102 · function

```
UE::EaseCurveTool::SEaseCurvePreset::Construct::__anondcb2e12f0302()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает !PresetComboBox->HasSelection()
```

<a id="sym-61507"></a>

## UE::EaseCurveTool::SEaseCurvePreset::HandleLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 117 · function

```
void UE::EaseCurveTool::SEaseCurvePreset::HandleLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InWeakLibrary)
```

AST · строки 117–132

```
119 Если (UEaseCurveLibrary* const CurrentLibrary = WeakCurrentLibrary.Get())
121   Вызывает CurrentLibrary->OnPresetChanged().RemoveAll(this)
124 Записывает в WeakCurrentLibrary значение InWeakLibrary
126 Если (InWeakLibrary.IsValid())
128   Вызывает InWeakLibrary->OnPresetChanged().AddSP(this, &SEaseCurvePreset::HandlePresetChanged)
131 Вызывает HandlePresetChanged()
```

<a id="sym-61508"></a>

## UE::EaseCurveTool::SEaseCurvePreset::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 134 · function

```
void UE::EaseCurveTool::SEaseCurvePreset::HandlePresetChanged()
```

AST · строки 134–150

```
136 Если (!PresetComboBox.IsValid())
138   Завершает вызов без значения
141 Объявляет — FEaseCurvePreset Preset;
142 Объявляет — const bool bHasSelectedItem = PresetComboBox->GetSelectedItem(Preset);
144 Вызывает PresetComboBox->Reload()
146 Если (bHasSelectedItem)
148   Вызывает PresetComboBox->SetSelectedItem(Preset.GetHandle())
```

<a id="sym-61509"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnCreateNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 152 · function

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnCreateNewPresetClick()
```

AST · строки 152–159

```
154 Записывает в bIsCreatingNewPreset значение true
156 Вызывает FSlateApplication::Get().SetAllUserFocus(NewPresetNameTextBox)
158 Возвращает FReply::Handled()
```

<a id="sym-61510"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnCancelNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 161 · function

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnCancelNewPresetClick()
```

AST · строки 161–167

```
163 Записывает в bIsCreatingNewPreset значение false
164 Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
166 Возвращает FReply::Handled()
```

<a id="sym-61511"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetKeyDownHandler

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 169 · function

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 169–180

```
171 Если (InKeyEvent.GetKey() == EKeys::Escape)
173   Записывает в bIsCreatingNewPreset значение false
174   Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
176   Возвращает FReply::Handled()
179 Возвращает FReply::Unhandled()
```

<a id="sym-61512"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 182 · function

```
void UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 182–203

```
184 Если (InCommitType == ETextCommit::OnEnter && !InNewText.IsEmpty())
186   Объявляет — FEaseCurveTangents NewTangents;
187   Если (OnGetNewPresetTangents.IsBound() && OnGetNewPresetTangents.Execute(NewTangents))
189     Если (UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool))
191       Объявляет — FEaseCurvePreset NewPreset;
192       Если (PresetLibrary->AddPresetToNewCategory(InNewText, NewTangents, NewPreset))
194         Вызывает PresetComboBox->Reload()
195         Вызывает PresetComboBox->SetSelectedItem(NewPreset.GetHandle())
201 Записывает в bIsCreatingNewPreset значение false
202 Вызывает NewPresetNameTextBox->SetText(FText::GetEmpty())
```

<a id="sym-61513"></a>

## UE::EaseCurveTool::SEaseCurvePreset::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 205 · function

```
void UE::EaseCurveTool::SEaseCurvePreset::ClearSelection()
```

Передаёт управление PresetComboBox->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает PresetComboBox->ClearSelection()
```

<a id="sym-61514"></a>

## UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 210 · function

```
bool UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

Возвращает результат PresetComboBox->SetSelectedItem с аргументами InPresetHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает PresetComboBox->SetSelectedItem(InPresetHandle)
```

<a id="sym-61515"></a>

## UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.cpp, строка 215 · function

```
bool UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

Возвращает результат PresetComboBox->SetSelectedItem с аргументами InTangents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает PresetComboBox->SetSelectedItem(InTangents)
```

<a id="sym-61516"></a>

## UE::EaseCurveTool::SEaseCurvePreset::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 22 · function

```
UE::EaseCurveTool::SEaseCurvePreset::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGetNewPresetTangents,FEaseCurveTangents &)
```

Границы Ctags · строки 22–26

```
26 Пустое тело функции.
```

<a id="sym-61517"></a>

## UE::EaseCurveTool::SEaseCurvePreset::SLATE_ATTRIBUTE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 28 · prototype

```
UE::EaseCurveTool::SEaseCurvePreset::SLATE_ATTRIBUTE(FFrameRate,DisplayRate)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Display rate used to draw the ease curve preview.
```

<a id="sym-61518"></a>

## UE::EaseCurveTool::SEaseCurvePreset::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 36 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreset::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61503)

<a id="sym-61519"></a>

## UE::EaseCurveTool::SEaseCurvePreset::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 38 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreset::ClearSelection()
```

[Разбор связанной реализации](symbols-0062.md#sym-61513)

<a id="sym-61520"></a>

## UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 40 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

[Разбор связанной реализации](symbols-0062.md#sym-61514)

<a id="sym-61521"></a>

## UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 41 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePreset::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61515)

<a id="sym-61522"></a>

## UE::EaseCurveTool::SEaseCurvePreset::HandleLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 44 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreset::HandleLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InWeakLibrary)
```

[Разбор связанной реализации](symbols-0062.md#sym-61507)

<a id="sym-61523"></a>

## UE::EaseCurveTool::SEaseCurvePreset::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 46 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreset::HandlePresetChanged()
```

[Разбор связанной реализации](symbols-0062.md#sym-61508)

<a id="sym-61524"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnCreateNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 48 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnCreateNewPresetClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61509)

<a id="sym-61525"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnCancelNewPresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 49 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnCancelNewPresetClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61510)

<a id="sym-61526"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetKeyDownHandler

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 51 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61511)

<a id="sym-61527"></a>

## UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreset.h, строка 52 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreset::OnNewPresetTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0062.md#sym-61512)

<a id="sym-61528"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::~SEaseCurvePresetComboBox

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 25 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::~SEaseCurvePresetComboBox()
```

AST · строки 25–31

```
27 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
29   Вызывает Tool->OnPresetLibraryChanged().RemoveAll(this)
```

<a id="sym-61529"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 33 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 33–60

```
35 Записывает в WeakTool значение InTool
37 Записывает в DisplayRate значение InArgs._DisplayRate
38 Записывает в bAllowEditMode значение InArgs._AllowEditMode
39 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
40 Записывает в OnQuickPresetChanged значение InArgs._OnQuickPresetChanged
42 Вызывает InTool->OnPresetLibraryChanged().AddSP(this, &SEaseCurvePresetComboBox::HandlePresetLibraryChanged)
44 Операция — ChildSlot [ SNew(SComboButton) .OnGetMenuContent(this, &SEaseCurvePresetComboBox::GeneratePresetDropdown) .OnMenuOpenChanged_Lambda([this](const bool bInOpening) { if (PresetList.IsValid()) { PresetList->EnableEditMode(false); } }) .ButtonContent() [ SAssignNew(SelectedRowContainer, SBox) ] ]
```

<a id="sym-61530"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct::__anon5ecfe5c80102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 49 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct::__anon5ecfe5c80102(const bool bInOpening)
```

Лямбда AST · строки 49–54

```
48 Захват лямбды — [this]
50 Если (PresetList.IsValid())
52   Вызывает PresetList->EnableEditMode(false)
```

<a id="sym-61531"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 62 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InLibrary)
```

AST · строки 62–70

```
64 Вызывает ClearSelection()
66 Если (PresetList.IsValid())
68   Вызывает PresetList->Reload()
```

<a id="sym-61532"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GeneratePresetDropdown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 72 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetComboBox::GeneratePresetDropdown()
```

AST · строки 72–79

```
74 Вызывает check(WeakTool.IsValid())
75 Возвращает SAssignNew(PresetList, SEaseCurvePresetList, WeakTool.Pin().ToSharedRef()) .DisplayRate(DisplayRate) .OnPresetChanged(this, &SEaseCurvePresetComboBox::HandlePresetChanged) .OnQuickPresetChanged(OnQuickPresetChanged)
```

<a id="sym-61533"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 81 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 81–88

```
83 Записывает в SelectedItem значение InPreset
85 Вызывает GenerateSelectedRowWidget()
87 Вызывает OnPresetChanged.ExecuteIfBound(InPreset)
```

<a id="sym-61534"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 90 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget()
```

AST · строки 90–156

```
92 Объявляет — TSharedPtr<SWidget> OutRowWidget;
94 Если (!SelectedItem.IsValid())
96   Записывает в OutRowWidget значение SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString("Select Preset..."))
100 Иначе
102   Записывает в OutRowWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.f, 2.f, 5.f, 2.f) [ SNew(SBorder) .BorderBackgroundColor(FStyleColors::White25) [ SNew(SEaseCurvePreview) .PreviewSize(12.f) .CustomToolTip(true) .DisplayRate(DisplayRate.Get()) .Tangents_Lambda([this]() { return SelectedItem.IsValid() ? SelectedItem->Tangents : FEaseCurveTangents(); }) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FStyleColors::Foreground) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([this]() { return SelectedItem.IsValid() ? SelectedItem->Name : FText::GetEmpty(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FStyleColors::White25) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([this]() { return SelectedItem.IsValid() ? SelectedItem->Category : FText::GetEmpty(); }) ] ]
155 Вызывает SelectedRowContainer->SetContent(OutRowWidget.ToSharedRef())
```

<a id="sym-61535"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 117 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80202()
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Возвращает SelectedItem.IsValid() ? SelectedItem->Tangents : FEaseCurveTangents()
```

<a id="sym-61536"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 136 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80302()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает SelectedItem.IsValid() ? SelectedItem->Name : FText::GetEmpty()
```

<a id="sym-61537"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 148 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget::__anon5ecfe5c80402()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает SelectedItem.IsValid() ? SelectedItem->Category : FText::GetEmpty()
```

<a id="sym-61538"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HasSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 158 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::HasSelection() const
```

Возвращает результат SelectedItem.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает SelectedItem.IsValid()
```

<a id="sym-61539"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 163 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::ClearSelection()
```

AST · строки 163–168

```
165 Вызывает SelectedItem.Reset()
167 Вызывает GenerateSelectedRowWidget()
```

<a id="sym-61540"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 170 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::GetSelectedItem(FEaseCurvePreset & OutPreset) const
```

AST · строки 170–180

```
172 Если (!SelectedItem.IsValid())
174   Возвращает false
177 Записывает в OutPreset значение *SelectedItem
179 Возвращает true
```

<a id="sym-61541"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 182 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

AST · строки 182–206

```
184 Если (!PresetList.IsValid())
186   Возвращает false
189 Объявляет — const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin();
190 Если (!Tool.IsValid())
192   Возвращает false
195 Объявляет — const TSharedPtr<FEaseCurvePreset> FoundItem = PresetList->FindItem(InPresetHandle);
196 Если (!FoundItem.IsValid())
198   Возвращает false
201 Записывает в SelectedItem значение FoundItem
203 Вызывает GenerateSelectedRowWidget()
205 Возвращает true
```

<a id="sym-61542"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 208 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

AST · строки 208–232

```
210 Если (!PresetList.IsValid())
212   Возвращает false
215 Объявляет — const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin();
216 Если (!Tool.IsValid())
218   Возвращает false
221 Объявляет — const TSharedPtr<FEaseCurvePreset> FoundItem = PresetList->FindItemByTangents(InTangents);
222 Если (!FoundItem.IsValid())
224   Возвращает false
227 Записывает в SelectedItem значение FoundItem
229 Вызывает GenerateSelectedRowWidget()
231 Возвращает true
```

<a id="sym-61543"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::Reload

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.cpp, строка 234 · function

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::Reload()
```

AST · строки 234–240

```
236 Если (PresetList.IsValid())
238   Вызывает PresetList->Reload()
```

<a id="sym-61544"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 23 · function

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::SLATE_BEGIN_ARGS(SEaseCurvePresetComboBox)
```

AST · строки 23–26

```
24 Инициализирует — : _DisplayRate(FFrameRate(30, 1)) , _AllowEditMode(true)
26 Пустое тело функции.
```

<a id="sym-61545"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SLATE_ARGUMENT

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 27 · prototype

```
UE::EaseCurveTool::SEaseCurvePresetComboBox::SLATE_ARGUMENT(TWeakObjectPtr<UEaseCurveLibrary>,Library)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-61546"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 37 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61529)

<a id="sym-61547"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HasSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 39 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::HasSelection() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61538)

<a id="sym-61548"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 41 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::ClearSelection()
```

[Разбор связанной реализации](symbols-0062.md#sym-61539)

<a id="sym-61549"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 43 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::GetSelectedItem(FEaseCurvePreset & OutPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61540)

<a id="sym-61550"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 45 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

[Разбор связанной реализации](symbols-0062.md#sym-61541)

<a id="sym-61551"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 46 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetComboBox::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61542)

<a id="sym-61552"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::Reload

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 48 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::Reload()
```

[Разбор связанной реализации](symbols-0062.md#sym-61543)

<a id="sym-61553"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 51 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InLibrary)
```

[Разбор связанной реализации](symbols-0062.md#sym-61531)

<a id="sym-61554"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GeneratePresetDropdown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetComboBox::GeneratePresetDropdown()
```

[Разбор связанной реализации](symbols-0062.md#sym-61532)

<a id="sym-61555"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 55 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::HandlePresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61533)

<a id="sym-61556"></a>

## UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetComboBox.h, строка 57 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetComboBox::GenerateSelectedRowWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61534)

<a id="sym-61557"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 25 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::Construct(const FArguments & InArgs)
```

AST · строки 25–99

```
27 Записывает в CategoryName значение InArgs._CategoryName
28 Записывает в Presets значение InArgs._Presets
29 Записывает в SelectedPreset значение InArgs._SelectedPreset
30 Записывает в SearchText значение InArgs._SearchText
31 Записывает в bIsEditMode значение InArgs._IsEditMode
32 Записывает в DisplayRate значение InArgs._DisplayRate
33 Записывает в OnCategoryDelete значение InArgs._OnCategoryDelete
34 Записывает в OnCategoryRename значение InArgs._OnCategoryRename
35 Записывает в OnPresetDelete значение InArgs._OnPresetDelete
36 Записывает в OnPresetRename значение InArgs._OnPresetRename
37 Записывает в OnBeginPresetMove значение InArgs._OnBeginPresetMove
38 Записывает в OnEndPresetMove значение InArgs._OnEndPresetMove
39 Записывает в OnPresetClick значение InArgs._OnPresetClick
40 Записывает в OnSetQuickEase значение InArgs._OnSetQuickEase
42 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Visibility(this, &SEaseCurvePresetGroup::GetEditModeVisibility) .BorderImage(this, &SEaseCurvePresetGroup::GetBorderImage) ] + SOverlay::Slot() .Padding(1.f) [ SNew(SBox) .WidthOverride(140.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ ConstructHeader() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SListView<TSharedPtr<FEaseCurvePreset>>) .ListItemsSource(&VisiblePresets) .SelectionMode_Lambda([this]() { return IsEditMode() ? ESelectionMode::None : ESelectionMode::Single; }) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>(TEXT("PropertyTable.InViewport.ListView"))) .OnGenerateRow(this, &SEaseCurvePresetGroup::GeneratePresetWidget) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(1.f) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton.NoPad")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("EditModeDeleteTooltip", "Delete this category and the json file associated with it on disk")) .Visibility(this, &SEaseCurvePresetGroup::GetEditModeVisibility) .OnClicked(this, &SEaseCurvePresetGroup::HandleCategoryDelete) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Delete"))) ] ] ]
98 Вызывает SetSearchText(SearchText)
```

<a id="sym-61558"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::Construct::__anone101ad1c0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 70 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroup::Construct::__anone101ad1c0102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Возвращает IsEditMode() ? ESelectionMode::None : ESelectionMode::Single
```

<a id="sym-61559"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 101 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader()
```

AST · строки 101–144

```
103 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 2.f) [ SNew(SBox) .MaxDesiredWidth(180.f) .Clipping(EWidgetClipping::ClipToBoundsAlways) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return IsEditMode() ? 1 : 0; }) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Menu.Heading")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(CategoryName) .ToolTipText(this, &SEaseCurvePresetGroup::GetPresetNameTooltipText) ] + SWidgetSwitcher::Slot() [ SAssignNew(RenameCategoryNameTextBox, SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(CategoryName) .ToolTipText(this, &SEaseCurvePresetGroup::GetPresetNameTooltipText) .OnTextCommitted(this, &SEaseCurvePresetGroup::HandleCategoryRenameCommitted) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.f, 0.f) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush(TEXT("Menu.Separator"))) .Thickness(1.1f) ]
```

<a id="sym-61560"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader::__anone101ad1c0202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 115 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader::__anone101ad1c0202()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Возвращает IsEditMode() ? 1 : 0
```

<a id="sym-61561"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GeneratePresetWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 146 · function

```
TSharedRef<ITableRow> UE::EaseCurveTool::SEaseCurvePresetGroup::GeneratePresetWidget(const TSharedPtr<FEaseCurvePreset> InPreset,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 146–162

```
148 Объявляет — TSharedRef<SEaseCurvePresetGroupItem> NewPresetWidget = SNew(SEaseCurvePresetGroupItem, InOwnerTable) .Preset(InPreset) .IsEditMode(bIsEditMode) .DisplayRate(DisplayRate) .IsSelected(this, &SEaseCurvePresetGroup::IsSelected, InPreset) .OnDelete(this, &SEaseCurvePresetGroup::HandlePresetDelete) .OnRename(this, &SEaseCurvePresetGroup::HandlePresetRename) .OnBeginMove(this, &SEaseCurvePresetGroup::HandlePresetBeginMove) .OnEndMove(this, &SEaseCurvePresetGroup::HandlePresetEndMove) .OnClick(this, &SEaseCurvePresetGroup::HandlePresetClick) .OnSetQuickEase(this, &SEaseCurvePresetGroup::HandleSetQuickEase);
159 Вызывает PresetWidgetsMap.Add(InPreset, NewPresetWidget)
161 Возвращает NewPresetWidget
```

<a id="sym-61562"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 164 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText(const FText & InText)
```

AST · строки 164–190

```
166 Записывает в SearchText значение InText
168 Вызывает VisiblePresets.Empty()
170 Объявляет — const FString SearchString = SearchText.ToString();
172 Перебор — for (TSharedPtr<FEaseCurvePreset> Preset : Presets)
174   Если (Preset.IsValid() && (Preset->Name.ToString().Contains(SearchString) || Preset->Category.ToString().Contains(SearchString)))
178     Вызывает VisiblePresets.Add(Preset)
182 Вызывает VisiblePresets.Sort([](const TSharedPtr<FEaseCurvePreset>& InPresetA , const TSharedPtr<FEaseCurvePreset>& InPresetB) { return *InPresetA < *InPresetB; })
188 Объявляет — const bool bIsVisible = SearchText.IsEmpty() || VisiblePresets.Num() > 0;
189 Вызывает SetVisibility(bIsVisible ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-61563"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText::__anone101ad1c0302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 184 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText::__anone101ad1c0302(const TSharedPtr<FEaseCurvePreset>& InPresetA , const TSharedPtr<FEaseCurvePreset>& InPresetB)
```

Лямбда AST · строки 184–186

```
182 Захват лямбды — []
185 Возвращает *InPresetA < *InPresetB
```

<a id="sym-61564"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetVisiblePresetCount

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 192 · function

```
int32 UE::EaseCurveTool::SEaseCurvePresetGroup::GetVisiblePresetCount() const
```

Возвращает результат VisiblePresets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает VisiblePresets.Num()
```

<a id="sym-61565"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::IsEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 197 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::IsEditMode() const
```

Возвращает результат bIsEditMode.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает bIsEditMode.Get(false)
```

<a id="sym-61566"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetEditModeVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 202 · function

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroup::GetEditModeVisibility() const
```

AST · строки 202–205

```
204 Возвращает IsEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-61567"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetBorderImage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 207 · function

```
const FSlateBrush * UE::EaseCurveTool::SEaseCurvePresetGroup::GetBorderImage() const
```

AST · строки 207–221

```
209 Объявляет — FName BrushName;
211 Если (bCanBeDroppedOn)
213   Записывает в BrushName значение bIsOverDifferentCategory ? TEXT("EditMode.Background.Over") : TEXT("EditMode.Background.Highlight")
215 Иначе
217   Записывает в BrushName значение TEXT("EditMode.Background")
220 Возвращает FEaseCurveStyle::Get().GetBrush(BrushName)
```

<a id="sym-61568"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetPresetNameTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 223 · function

```
FText UE::EaseCurveTool::SEaseCurvePresetGroup::GetPresetNameTooltipText() const
```

AST · строки 223–226

```
225 Возвращает FText::Format(LOCTEXT("CategoryTooltipText", "Category: {0}"), CategoryName)
```

<a id="sym-61569"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryRenameCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 228 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryRenameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 228–241

```
230 Объявляет — const FText NewCategoryName = InNewText;
232 Если (!NewCategoryName.IsEmpty() && !NewCategoryName.EqualToCaseIgnored(CategoryName) && OnCategoryRename.IsBound() && OnCategoryRename.Execute(CategoryName, NewCategoryName))
235   Записывает в CategoryName значение NewCategoryName
237 Иначе
239   Вызывает RenameCategoryNameTextBox->SetText(CategoryName)
```

<a id="sym-61570"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 243 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryDelete() const
```

AST · строки 243–251

```
245 Если (OnCategoryDelete.IsBound())
247   Вызывает OnCategoryDelete.Execute(CategoryName)
250 Возвращает FReply::Handled()
```

<a id="sym-61571"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 253 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetDelete(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 253–264

```
255 Если (OnPresetDelete.IsBound() && OnPresetDelete.Execute(InPreset))
257   Вызывает Presets.Remove(InPreset)
258   Вызывает VisiblePresets.Remove(InPreset)
260   Возвращает true
263 Возвращает false
```

<a id="sym-61572"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 266 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetRename(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewName)
```

AST · строки 266–280

```
268 Если (OnPresetRename.IsBound() && OnPresetRename.Execute(InPreset, InNewName))
270   Записывает в InPreset->Name значение InNewName
272   Возвращает true
274 Иначе
276   Вызывает PresetWidgetsMap[InPreset]->SetPreset(InPreset)
278   Возвращает false
```

<a id="sym-61573"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetBeginMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 282 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetBeginMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategoryName) const
```

AST · строки 282–290

```
284 Если (OnBeginPresetMove.IsBound())
286   Возвращает OnBeginPresetMove.Execute(InPreset, InNewCategoryName)
289 Возвращает false
```

<a id="sym-61574"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetEndMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 292 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetEndMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategoryName) const
```

AST · строки 292–302

```
294 Если (OnEndPresetMove.IsBound() && OnEndPresetMove.Execute(InPreset, InNewCategoryName))
296   Записывает в InPreset->Category значение InNewCategoryName
298   Возвращает true
301 Возвращает false
```

<a id="sym-61575"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 304 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetClick(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

AST · строки 304–314

```
306 Если (OnPresetClick.IsBound())
308   Вызывает OnPresetClick.Execute(InPreset)
310   Возвращает true
313 Возвращает false
```

<a id="sym-61576"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 316 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandleSetQuickEase(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

AST · строки 316–326

```
318 Если (OnSetQuickEase.IsBound())
320   Вызывает OnSetQuickEase.Execute(InPreset)
322   Возвращает true
325 Возвращает false
```

<a id="sym-61577"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragEnter

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 328 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 328–342

```
330 Вызывает SCompoundWidget::OnDragEnter(InGeometry, InDragDropEvent)
332 Объявляет — const TSharedPtr<FEaseCurvePresetDragDropOperation> Operation = InDragDropEvent.GetOperationAs<FEaseCurvePresetDragDropOperation>();
335 Если (Operation.IsValid())
337   Записывает в bIsOverDifferentCategory значение !CategoryName.EqualToCaseIgnored(Operation->GetPreset()->Category)
338   Записывает в bCanBeDroppedOn значение bIsOverDifferentCategory
340   Вызывает Operation->AddHoveredGroup(SharedThis(this))
```

<a id="sym-61578"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragLeave

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 344 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 344–356

```
346 Вызывает SCompoundWidget::OnDragLeave(InDragDropEvent)
348 Объявляет — const TSharedPtr<FEaseCurvePresetDragDropOperation> Operation = InDragDropEvent.GetOperationAs<FEaseCurvePresetDragDropOperation>();
351 Если (Operation.IsValid())
353   Записывает в bCanBeDroppedOn значение !CategoryName.EqualToCaseIgnored(Operation->GetPreset()->Category)
354   Записывает в bIsOverDifferentCategory значение false
```

<a id="sym-61579"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragOver

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 358 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 358–373

```
360 Вызывает SCompoundWidget::OnDragOver(InGeometry, InDragDropEvent)
362 Объявляет — const TSharedPtr<FEaseCurvePresetDragDropOperation> Operation = InDragDropEvent.GetOperationAs<FEaseCurvePresetDragDropOperation>();
365 Если (Operation.IsValid() && Operation->GetPreset().IsValid())
367   Записывает в bIsOverDifferentCategory значение !CategoryName.EqualToCaseIgnored(Operation->GetPreset()->Category)
369   Возвращает FReply::Handled()
372 Возвращает FReply::Unhandled()
```

<a id="sym-61580"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 375 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 375–393

```
377 Вызывает SCompoundWidget::OnDrop(InGeometry, InDragDropEvent)
379 Вызывает ResetDragBorder()
381 Объявляет — const TSharedPtr<FEaseCurvePresetDragDropOperation> Operation = InDragDropEvent.GetOperationAs<FEaseCurvePresetDragDropOperation>();
384 Если (Operation.IsValid())
386   Если (OnEndPresetMove.IsBound() && OnEndPresetMove.Execute(Operation->GetPreset(), CategoryName))
388     Возвращает FReply::Handled()
392 Возвращает FReply::Unhandled()
```

<a id="sym-61581"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::ResetDragBorder

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 395 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::ResetDragBorder()
```

AST · строки 395–399

```
397 Записывает в bCanBeDroppedOn значение false
398 Записывает в bIsOverDifferentCategory значение false
```

<a id="sym-61582"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::IsSelected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.cpp, строка 401 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::IsSelected(const TSharedPtr<FEaseCurvePreset> InPreset) const
```

AST · строки 401–409

```
403 Если (SelectedPreset.IsSet() && SelectedPreset.Get().IsValid())
405   Возвращает *InPreset == *SelectedPreset.Get()
408 Возвращает false
```

<a id="sym-61583"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 22 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroup::SLATE_BEGIN_ARGS(SEaseCurvePresetGroup)
```

AST · строки 22–24

```
23 Инициализирует — : _DisplayRate(FFrameRate(30, 1))
24 Пустое тело функции.
```

<a id="sym-61584"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::SLATE_ARGUMENT

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 25 · prototype

```
UE::EaseCurveTool::SEaseCurvePresetGroup::SLATE_ARGUMENT(FText,CategoryName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-61585"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 43 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::SetSearchText(const FText & InText)
```

[Разбор связанной реализации](symbols-0062.md#sym-61562)

<a id="sym-61586"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetVisiblePresetCount

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 45 · prototype

```
int32 UE::EaseCurveTool::SEaseCurvePresetGroup::GetVisiblePresetCount() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61564)

<a id="sym-61587"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::IsEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 47 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::IsEditMode() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61565)

<a id="sym-61588"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::ResetDragBorder

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 49 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::ResetDragBorder()
```

[Разбор связанной реализации](symbols-0062.md#sym-61581)

<a id="sym-61589"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::NotifyCanDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 51 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::NotifyCanDrop(const bool bInCanDrop)
```

Выполняет присваивание bCanBeDroppedOn из bInCanDrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bCanBeDroppedOn значение bInCanDrop
```

<a id="sym-61590"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetCategoryName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 53 · function

```
FText UE::EaseCurveTool::SEaseCurvePresetGroup::GetCategoryName() const
```

AST · строки 53–53

```
53 Возвращает CategoryName
```

<a id="sym-61591"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::IsSelected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 55 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::IsSelected(const TSharedPtr<FEaseCurvePreset> InPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61582)

<a id="sym-61592"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetGroup::ConstructHeader()
```

[Разбор связанной реализации](symbols-0062.md#sym-61559)

<a id="sym-61593"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GeneratePresetWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 60 · prototype

```
TSharedRef<ITableRow> UE::EaseCurveTool::SEaseCurvePresetGroup::GeneratePresetWidget(const TSharedPtr<FEaseCurvePreset> InPreset,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0062.md#sym-61561)

<a id="sym-61594"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetEditModeVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 62 · prototype

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroup::GetEditModeVisibility() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61566)

<a id="sym-61595"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetBorderImage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 64 · prototype

```
const FSlateBrush * UE::EaseCurveTool::SEaseCurvePresetGroup::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61567)

<a id="sym-61596"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::GetPresetNameTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 66 · prototype

```
FText UE::EaseCurveTool::SEaseCurvePresetGroup::GetPresetNameTooltipText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61568)

<a id="sym-61597"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryRenameCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 68 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryRenameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0062.md#sym-61569)

<a id="sym-61598"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 69 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::HandleCategoryDelete() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61570)

<a id="sym-61599"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 71 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetDelete(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61571)

<a id="sym-61600"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 72 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetRename(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewName)
```

[Разбор связанной реализации](symbols-0062.md#sym-61572)

<a id="sym-61601"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetBeginMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 73 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetBeginMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategoryName) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61573)

<a id="sym-61602"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetEndMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 74 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetEndMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategoryName) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61574)

<a id="sym-61603"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 75 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandlePresetClick(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61575)

<a id="sym-61604"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 76 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroup::HandleSetQuickEase(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61576)

<a id="sym-61605"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragEnter

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 79 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61577)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-61606"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragLeave

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 80 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61578)

<a id="sym-61607"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragOver

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 81 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61579)

<a id="sym-61608"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroup::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroup.h, строка 82 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroup::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61580)

<a id="sym-61609"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 29 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::Construct(const FArguments & InArgs,const TSharedPtr<STableViewBase> & InOwnerTableView)
```

AST · строки 29–170

```
31 Записывает в Preset значение InArgs._Preset
32 Записывает в bIsEditMode значение InArgs._IsEditMode
33 Записывает в IsSelected значение InArgs._IsSelected
34 Записывает в OnDelete значение InArgs._OnDelete
35 Записывает в OnRename значение InArgs._OnRename
36 Записывает в OnBeginMove значение InArgs._OnBeginMove
37 Записывает в OnEndMove значение InArgs._OnEndMove
38 Записывает в OnClick значение InArgs._OnClick
39 Записывает в OnSetQuickEase значение InArgs._OnSetQuickEase
41 Объявляет — const FText ItemTooltipText = FText::Format(LOCTEXT("ItemTooltip", "{0}\n\nShift + Click to set as active quick preset") , Preset->Name);
44 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Visibility(this, &SEaseCurvePresetGroupItem::GetBorderVisibility) .BorderImage(this, &SEaseCurvePresetGroupItem::GetBackgroundImage) ] + SOverlay::Slot() .Padding(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.f, 0.f) [ SNew(SBox) .WidthOverride(160) .Clipping(EWidgetClipping::ClipToBoundsAlways) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return IsEditMode() ? 1 : 0; }) // Normal mode + SWidgetSwitcher::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Menu.Label")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(Preset->Name) .ToolTipText(ItemTooltipText) ] // Edit mode + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton.NoPad")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("EditModeDeleteTooltip", "Delete this category and the json file associated with it on disk")) .Visibility(this, &SEaseCurvePresetGroupItem::GetEditModeVisibility) .OnClicked(this, &SEaseCurvePresetGroupItem::HandleDeleteClick) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Delete"))) ] ] + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) [ SAssignNew(RenameTextBox, SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(Preset->Name) .ToolTipText(Preset->Name) .OnTextCommitted(this, &SEaseCurvePresetGroupItem::HandleRenameTextCommitted) ] ] ] ] // Quick Ease Button + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SBorder) .Padding(0.f) .BorderImage(FEaseCurveStyle::Get().GetBrush(TEXT("ToolButton.Opaque"))) [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton.NoPad")) .ToolTipText(this, &SEaseCurvePresetGroupItem::GetQuickPresetIconToolTip) .Visibility(this, &SEaseCurvePresetGroupItem::GetQuickPresetIconVisibility) .OnClicked(this, &SEaseCurvePresetGroupItem::HandleSetQuickEase) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f)) .Image(FAppStyle::GetBrush(TEXT("Icons.Adjust"))) .ColorAndOpacity(this, &SEaseCurvePresetGroupItem::GetQuickPresetIconColor) ] ] ] // Preview Image + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SBorder) .BorderBackgroundColor(FStyleColors::White25) .Padding(2.f) .OnMouseButtonDown(this, &SEaseCurvePresetGroupItem::OnMouseButtonDown) [ SNew(SEaseCurvePreview) .PreviewSize(20.f) .CurveThickness(1.5f) .Tangents(Preset->Tangents) .CustomToolTip(true) .BackgroundColor(FStyleColors::Dropdown.GetSpecifiedColor()) .UnderCurveColor(FStyleColors::SelectInactive.GetSpecifiedColor()) .DisplayRate(InArgs._DisplayRate) ] ] ] ]
164 Вызывает STableRow<TSharedPtr<FEaseCurvePreset>>::ConstructInternal( STableRow::FArguments() .Style(&FAppStyle::GetWidgetStyle<FTableRowStyle>(TEXT("ComboBox.Row"))) .Padding(5.f) .ShowSelection(true) , InOwnerTableView.ToSharedRef())
```

<a id="sym-61610"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::Construct::__anona3d63cab0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 68 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroupItem::Construct::__anona3d63cab0102()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Возвращает IsEditMode() ? 1 : 0
```

<a id="sym-61611"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::SetPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 172 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::SetPreset(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

Выполняет присваивание Preset из InPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в Preset значение InPreset
```

<a id="sym-61612"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 177 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsEditMode() const
```

Возвращает результат bIsEditMode.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает bIsEditMode.Get(false)
```

<a id="sym-61613"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetEditModeVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 182 · function

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetEditModeVisibility() const
```

AST · строки 182–185

```
184 Возвращает IsEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-61614"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBorderVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 187 · function

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBorderVisibility() const
```

AST · строки 187–191

```
189 Возвращает ((bIsDragging && IsEditMode()) || (IsSelected.IsSet() && IsSelected.Get())) ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-61615"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBackgroundImage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 193 · function

```
const FSlateBrush * UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBackgroundImage() const
```

AST · строки 193–207

```
195 Объявляет — FName BrushName = NAME_None;
197 Если (bIsDragging)
199   Записывает в BrushName значение TEXT("EditMode.Background.Over")
201 Иначе
201   Если (IsSelected.IsSet() && IsSelected.Get())
203     Записывает в BrushName значение TEXT("Preset.Selected")
206 Возвращает BrushName.IsNone() ? nullptr : FEaseCurveStyle::Get().GetBrush(BrushName)
```

<a id="sym-61616"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleRenameTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 209 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleRenameTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType) const
```

AST · строки 209–222

```
211 Объявляет — const FText NewPresetName = InNewText;
213 Если (!NewPresetName.IsEmpty() && !NewPresetName.EqualToCaseIgnored(Preset->Name) && OnRename.IsBound() && OnRename.Execute(Preset, NewPresetName))
216   Записывает в Preset->Name значение NewPresetName
218 Иначе
220   Вызывает RenameTextBox->SetText(Preset->Name)
```

<a id="sym-61617"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleDeleteClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 224 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleDeleteClick() const
```

AST · строки 224–232

```
226 Если (OnDelete.IsBound())
228   Вызывает OnDelete.Execute(Preset)
231 Возвращает FReply::Handled()
```

<a id="sym-61618"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 234 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 234–247

```
236 Если (IsEditMode())
238   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
241 Если (OnClick.IsBound())
243   Вызывает OnClick.Execute(Preset)
246 Возвращает FReply::Handled()
```

<a id="sym-61619"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 249 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 249–254

```
251 Вызывает TriggerEndMove()
253 Возвращает STableRow::OnMouseButtonUp(InGeometry, InMouseEvent)
```

<a id="sym-61620"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDragDetected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 256 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 256–267

```
258 Если (!IsEditMode())
260   Возвращает FReply::Unhandled()
263 Вызывает TriggerBeginMove()
265 Объявляет — const TSharedRef<FEaseCurvePresetDragDropOperation> Operation = MakeShared<FEaseCurvePresetDragDropOperation>(SharedThis(this), Preset);
266 Возвращает FReply::Handled().BeginDragDrop(Operation)
```

<a id="sym-61621"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 269 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 269–274

```
271 Записывает в bIsDragging значение false
273 Возвращает STableRow::OnDrop(InGeometry, InDragDropEvent)
```

<a id="sym-61622"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerBeginMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 276 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerBeginMove()
```

AST · строки 276–284

```
278 Если (OnBeginMove.IsBound())
280   Вызывает OnBeginMove.Execute(Preset, Preset->Category)
283 Записывает в bIsDragging значение true
```

<a id="sym-61623"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerEndMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 286 · function

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerEndMove()
```

AST · строки 286–294

```
288 Если (OnEndMove.IsBound())
290   Вызывает OnEndMove.Execute(Preset, Preset->Category)
293 Записывает в bIsDragging значение false
```

<a id="sym-61624"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconColor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 296 · function

```
FSlateColor UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconColor() const
```

AST · строки 296–299

```
298 Возвращает (IsHovered() && IsQuickEasePreset()) ? FStyleColors::Select : FSlateColor::UseStyle()
```

<a id="sym-61625"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 301 · function

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconVisibility() const
```

AST · строки 301–304

```
303 Возвращает (IsHovered() || IsQuickEasePreset()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-61626"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 306 · function

```
FText UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconToolTip() const
```

AST · строки 306–336

```
308 Объявляет — static const FText QuickEaseText = IsQuickEasePreset() ? LOCTEXT("ActiveQuickEaseIconTooltip", "Active Quick Ease Preset") : LOCTEXT("QuickEaseIconTooltip", "Set to Active Quick Ease Preset");
312 Объявляет — const FEaseCurveToolCommands& EaseCurveToolCommands = FEaseCurveToolCommands::Get();
314 Объявляет — FText CommandText;
316 Если (EaseCurveToolCommands.QuickEase->GetFirstValidChord()->IsValidChord())
318   Записывает в CommandText значение FText::Format(LOCTEXT("QuickEaseIconInOutTooltip", "{0}{1} - Apply to Out (Leave) and In (Arrive) tangents\n") , CommandText, EaseCurveToolCommands.QuickEase->GetInputText())
322 Если (EaseCurveToolCommands.QuickEaseIn->GetFirstValidChord()->IsValidChord())
324   Записывает в CommandText значение FText::Format(LOCTEXT("QuickEaseIconInTooltip", "{0}{1} - Apply to In (Arrive) tangent only\n") , CommandText, EaseCurveToolCommands.QuickEaseIn->GetInputText())
328 Если (EaseCurveToolCommands.QuickEaseOut->GetFirstValidChord()->IsValidChord())
330   Записывает в CommandText значение FText::Format(LOCTEXT("QuickEaseIconOutTooltip", "{0}{1} - Apply to Out (Leave) tangent only\n") , CommandText, EaseCurveToolCommands.QuickEaseOut->GetInputText())
334 Возвращает CommandText.IsEmpty() ? QuickEaseText : FText::Format(LOCTEXT("QuickEasePresetIconTooltip", "{0}\n\n{1}") , QuickEaseText, CommandText)
```

<a id="sym-61627"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 338 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleSetQuickEase()
```

AST · строки 338–346

```
340 Если (OnSetQuickEase.IsBound())
342   Вызывает OnSetQuickEase.Execute(Preset)
345 Возвращает FReply::Handled()
```

<a id="sym-61628"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsQuickEasePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.cpp, строка 348 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsQuickEasePreset() const
```

AST · строки 348–366

```
350 Если (!Preset.IsValid())
352   Возвращает false
355 Объявляет — const UEaseCurveToolSettings* const Settings = GetDefault<UEaseCurveToolSettings>();
356 Вызывает check(Settings)
358 Объявляет — FEaseCurveTangents Tangents;
360 Если (!FEaseCurveTangents::FromString(Settings->GetQuickEaseTangents(), Tangents))
362   Возвращает false
365 Возвращает Tangents.IsNearlyEqual(Preset->Tangents)
```

<a id="sym-61629"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 26 · function

```
UE::EaseCurveTool::SEaseCurvePresetGroupItem::SLATE_BEGIN_ARGS(SEaseCurvePresetGroupItem)
```

AST · строки 26–28

```
27 Инициализирует — : _DisplayRate(FFrameRate(30, 1))
28 Пустое тело функции.
```

<a id="sym-61630"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::SLATE_ARGUMENT

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 29 · prototype

```
UE::EaseCurveTool::SEaseCurvePresetGroupItem::SLATE_ARGUMENT(TSharedPtr<FEaseCurvePreset>,Preset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-61631"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::SetPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 43 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::SetPreset(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61611)

<a id="sym-61632"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 45 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsEditMode() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61612)

<a id="sym-61633"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerBeginMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 47 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerBeginMove()
```

[Разбор связанной реализации](symbols-0062.md#sym-61622)

<a id="sym-61634"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerEndMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 48 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::TriggerEndMove()
```

[Разбор связанной реализации](symbols-0062.md#sym-61623)

<a id="sym-61635"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleRenameTextCommitted

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 51 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleRenameTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61616)

<a id="sym-61636"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleDeleteClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 53 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleDeleteClick() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61617)

<a id="sym-61637"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetEditModeVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 55 · prototype

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetEditModeVisibility() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61613)

<a id="sym-61638"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBorderVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 57 · prototype

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBorderVisibility() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61614)

<a id="sym-61639"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBackgroundImage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 58 · prototype

```
const FSlateBrush * UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61615)

<a id="sym-61640"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconColor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 60 · prototype

```
FSlateColor UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconColor() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61624)

<a id="sym-61641"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 61 · prototype

```
EVisibility UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconVisibility() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61625)

<a id="sym-61642"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 62 · prototype

```
FText UE::EaseCurveTool::SEaseCurvePresetGroupItem::GetQuickPresetIconToolTip() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61626)

<a id="sym-61643"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsQuickEasePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 64 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetGroupItem::IsQuickEasePreset() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61628)

<a id="sym-61644"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 66 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::HandleSetQuickEase()
```

[Разбор связанной реализации](symbols-0062.md#sym-61627)

<a id="sym-61645"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 69 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61618)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-61646"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 70 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61619)

<a id="sym-61647"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDragDetected

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 71 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61620)

<a id="sym-61648"></a>

## UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetGroupItem.h, строка 72 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetGroupItem::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61621)

<a id="sym-61649"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::~SEaseCurvePresetList

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 26 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::~SEaseCurvePresetList()
```

AST · строки 26–32

```
28 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
30   Вызывает Tool->OnPresetLibraryChanged().RemoveAll(this)
```

<a id="sym-61650"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 34 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 34–80

```
36 Записывает в WeakTool значение InTool
38 Записывает в DisplayRate значение InArgs._DisplayRate
39 Записывает в bAllowEditMode значение InArgs._AllowEditMode
40 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
41 Записывает в OnQuickPresetChanged значение InArgs._OnQuickPresetChanged
43 Вызывает InTool->OnPresetLibraryChanged().AddSP(this, &SEaseCurvePresetList::HandlePresetLibraryChanged)
45 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3.f) [ SNew(SBox) .Visibility_Lambda([this]() { return (FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool) != nullptr) ? EVisibility::Visible : EVisibility::Collapsed; }) [ GenerateSearchRowWidget() ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(3.f, 0.f, 3.f, 3.f) [ SNew(SBox) .MaxDesiredHeight(960.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(GroupWidgetsParent, SBox) ] ] ] ]
79 Вызывает Reload()
```

<a id="sym-61651"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::Construct::__anon558508eb0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 54 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::Construct::__anon558508eb0102()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [this]
55 Возвращает (FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool) != nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-61652"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget()
```

AST · строки 82–142

```
84 Объявляет — static const FVector2D ButtonImageSize = FVector2D(FEaseCurveStyle::Get().GetFloat(TEXT("ToolButton.ImageSize")));
86 Объявляет — TSharedRef<SHorizontalBox> RowWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHintLabel", "Search")) .OnTextChanged(this, &SEaseCurvePresetList::HandleSearchTextChanged) ];
95 Если (bAllowEditMode)
97   Операция — RowWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 0.f, 3.f, 0.f) [ SNew(SCheckBox) .Style(FEaseCurveStyle::Get(), TEXT("ToolToggleButton")) .Padding(4.f) .ToolTipText(LOCTEXT("ToggleEditModeToolTip", "Enable editing of ease curve presets and categories")) .IsChecked_Lambda([this]() { return bEditMode.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SEaseCurvePresetList::ToggleEditMode) [ SNew(SImage) .DesiredSizeOverride(ButtonImageSize) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Edit"))) ] ]
119   Операция — RowWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FEaseCurveStyle::Get(), TEXT("ToolButton")) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("CreateCategoryToolTip", "Create a new empty category")) .Visibility_Lambda([this]() { return bEditMode.Get(false) ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked(this, &SEaseCurvePresetList::CreateNewCategory) [ SNew(SImage) .DesiredSizeOverride(ButtonImageSize) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Plus"))) ] ]
141 Возвращает RowWidget
```

<a id="sym-61653"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget::__anon558508eb0202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 107 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget::__anon558508eb0202()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this]
108 Возвращает bEditMode.Get(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-61654"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget::__anon558508eb0302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 128 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget::__anon558508eb0302()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Возвращает bEditMode.Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-61655"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::Reload

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 144 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::Reload()
```

AST · строки 144–148

```
146 Вызывает ReloadPresetItems()
147 Вызывает RegenerateGroupWrapBox()
```

<a id="sym-61656"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ReloadPresetItems

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 150 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::ReloadPresetItems()
```

AST · строки 150–168

```
152 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
153 Если (!PresetLibrary)
155   Завершает вызов без значения
158 Объявляет — const TArray<FEaseCurvePreset>& PresetsToLoad = PresetLibrary->GetPresets();
160 Вызывает PresetItems.Reset(PresetsToLoad.Num())
162 Перебор — for (const FEaseCurvePreset& Preset : PresetsToLoad)
164   Вызывает PresetItems.Add(MakeShared<FEaseCurvePreset>(Preset))
167 Вызывает RegenerateGroupWrapBox()
```

<a id="sym-61657"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 170 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox()
```

AST · строки 170–236

```
172 Записывает в GroupWrapBox значение SNew(SUniformWrapPanel) .HAlign(HAlign_Center) .SlotPadding(FMargin(2.f, 1.f)) .EvenRowDistribution(true) .NumColumnsOverride_Lambda([this]() { if (UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool)) { const int32 EaseCurveCategoryCount = PresetLibrary->GetCategories().Num(); return FMath::Min(5, EaseCurveCategoryCount); } return 0; })
186 Если (UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool))
188   Объявляет — const TArray<FText>& PresetCategories = PresetLibrary->GetCategories();
189   Объявляет — const int32 CurvePresetCount = PresetCategories.Num();
191   Вызывает GroupWidgets.Empty(CurvePresetCount)
193   Перебор — for (const FText& Category : PresetCategories)
195     Объявляет — TArray<TSharedPtr<FEaseCurvePreset>> GroupItems;
196     Объявляет — TSet<FString> UniquePresetNames;
198     Перебор — for (const TSharedPtr<FEaseCurvePreset>& PresetItem : PresetItems)
200       Если (PresetItem->Category.EqualToCaseIgnored(Category))
202         Если (!UniquePresetNames.Contains(PresetItem->Name.ToString()))
204           Вызывает GroupItems.Add(PresetItem)
206         Вызывает UniquePresetNames.Add(PresetItem->Name.ToString())
210     Объявляет — const TSharedRef<SEaseCurvePresetGroup> NewGroupWidget = SNew(SEaseCurvePresetGroup) .CategoryName(Category) .Presets(GroupItems) .SelectedPreset(SelectedItem) .IsEditMode(bEditMode) .DisplayRate(DisplayRate.Get()) .OnCategoryDelete(this, &SEaseCurvePresetList::HandleCategoryDelete) .OnCategoryRename(this, &SEaseCurvePresetList::HandleCategoryRename) .OnPresetDelete(this, &SEaseCurvePresetList::HandlePresetDelete) .OnPresetRename(this, &SEaseCurvePresetList::HandlePresetRename) .OnBeginPresetMove(this, &SEaseCurvePresetList::HandleBeginPresetMove) .OnEndPresetMove(this, &SEaseCurvePresetList::HandleEndPresetMove) .OnPresetClick(this, &SEaseCurvePresetList::HandlePresetClick) .OnSetQuickEase(this, &SEaseCurvePresetList::HandleSetQuickEase);
225     Вызывает GroupWidgets.Add(NewGroupWidget)
227     Операция — GroupWrapBox->AddSlot() .HAlign(HAlign_Left) [ NewGroupWidget ]
235 Вызывает UpdateGroupsContent()
```

<a id="sym-61658"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox::__anon558508eb0402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 177 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox::__anon558508eb0402()
```

Лямбда AST · строки 177–184

```
176 Захват лямбды — [this]
178 Если (UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool))
180   Объявляет — const int32 EaseCurveCategoryCount = PresetLibrary->GetCategories().Num();
181   Возвращает FMath::Min(5, EaseCurveCategoryCount)
183 Возвращает 0
```

<a id="sym-61659"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 238 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent()
```

AST · строки 238–284

```
240 Объявляет — auto GenerateNoPresetsWidget = [](const FText& InText) { return SNew(SBox) .WidthOverride(140.f) .HeightOverride(30.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .TextStyle(FAppStyle::Get(), TEXT("HintText")) .Text(InText) ]; };
255 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
256 Если (!PresetLibrary)
258   Вызывает GroupWidgetsParent->SetContent(GenerateNoPresetsWidget(LOCTEXT("NoLibrarySelected", "No library selected")))
259   Завершает вызов без значения
262 Объявляет — const TArray<FText> EaseCurveCategories = PresetLibrary->GetCategories();
263 Если (EaseCurveCategories.Num() == 0)
265   Вызывает GroupWidgetsParent->SetContent(GenerateNoPresetsWidget(LOCTEXT("NoPresetsLabel", "No ease curve presets")))
266   Завершает вызов без значения
269 Если (!SearchText.IsEmpty())
271   Объявляет — int32 TotalVisiblePresets = 0;
272   Перебор — for (const TSharedPtr<SEaseCurvePresetGroup>& GroupWidget : GroupWidgets)
274     Обновляет TotalVisiblePresets операцией += с GroupWidget->GetVisiblePresetCount()
276   Если (TotalVisiblePresets == 0)
278     Вызывает GroupWidgetsParent->SetContent(GenerateNoPresetsWidget(LOCTEXT("NoPresetsFoundLabel", "No ease curve presets found")))
279     Завершает вызов без значения
283 Вызывает GroupWidgetsParent->SetContent(GroupWrapBox.ToSharedRef())
```

<a id="sym-61660"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent::__anon558508eb0502

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 241 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent::__anon558508eb0502(const FText& InText)
```

Лямбда AST · строки 241–253

```
240 Захват лямбды — []
242 Возвращает SNew(SBox) .WidthOverride(140.f) .HeightOverride(30.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .TextStyle(FAppStyle::Get(), TEXT("HintText")) .Text(InText) ]
```

<a id="sym-61661"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 286 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InLibrary)
```

AST · строки 286–290

```
288 Вызывает ClearSelection()
289 Вызывает Reload()
```

<a id="sym-61662"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ToggleEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 292 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::ToggleEditMode(const ECheckBoxState bInNewState)
```

AST · строки 292–297

```
294 Вызывает bEditMode.Set(bInNewState == ECheckBoxState::Checked ? true : false)
296 Вызывает RegenerateGroupWrapBox()
```

<a id="sym-61663"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HasSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 299 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HasSelection() const
```

Возвращает результат SelectedItem.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает SelectedItem.IsValid()
```

<a id="sym-61664"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 304 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::GetSelectedItem(FEaseCurvePreset & OutPreset) const
```

AST · строки 304–314

```
306 Если (!SelectedItem.IsValid())
308   Возвращает false
311 Записывает в OutPreset значение *SelectedItem
313 Возвращает true
```

<a id="sym-61665"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 316 · function

```
TSharedPtr<FEaseCurvePreset> UE::EaseCurveTool::SEaseCurvePresetList::FindItem(const FEaseCurvePresetHandle & InPresetHandle) const
```

AST · строки 316–330

```
318 Объявляет — const TSharedPtr<FEaseCurvePreset>* FoundPresetItem = PresetItems.FindByPredicate([&InPresetHandle] (const TSharedPtr<FEaseCurvePreset>& InThisPreset) { return InThisPreset.IsValid() && *InThisPreset == InPresetHandle; });
324 Если (FoundPresetItem)
326   Возвращает *FoundPresetItem
329 Возвращает nullptr
```

<a id="sym-61666"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItem::__anon558508eb0602

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 320 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::FindItem::__anon558508eb0602(const TSharedPtr<FEaseCurvePreset>& InThisPreset)
```

Лямбда AST · строки 320–322

```
318 Захват лямбды — [&InPresetHandle]
321 Возвращает InThisPreset.IsValid() && *InThisPreset == InPresetHandle
```

<a id="sym-61667"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 332 · function

```
TSharedPtr<FEaseCurvePreset> UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents(const FEaseCurveTangents & InTangents,const double InErrorTolerance) const
```

AST · строки 332–346

```
334 Объявляет — const TSharedPtr<FEaseCurvePreset>* FoundPresetItem = PresetItems.FindByPredicate([&InTangents, InErrorTolerance] (const TSharedPtr<FEaseCurvePreset>& InThisPreset) { return InThisPreset.IsValid() && InThisPreset->Tangents.IsNearlyEqual(InTangents, InErrorTolerance); });
340 Если (FoundPresetItem)
342   Возвращает *FoundPresetItem
345 Возвращает nullptr
```

<a id="sym-61668"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents::__anon558508eb0702

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 336 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents::__anon558508eb0702(const TSharedPtr<FEaseCurvePreset>& InThisPreset)
```

Лямбда AST · строки 336–338

```
334 Захват лямбды — [&InTangents, InErrorTolerance]
337 Возвращает InThisPreset.IsValid() && InThisPreset->Tangents.IsNearlyEqual(InTangents, InErrorTolerance)
```

<a id="sym-61669"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 348 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::ClearSelection()
```

AST · строки 348–352

```
350 Вызывает SelectedItem.Reset()
351 Вызывает OnPresetChanged.ExecuteIfBound(nullptr)
```

<a id="sym-61670"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 354 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

AST · строки 354–366

```
356 Объявляет — const TSharedPtr<FEaseCurvePreset> FoundItem = FindItem(InPresetHandle);
357 Если (!FoundItem.IsValid())
359   Возвращает false
362 Записывает в SelectedItem значение FoundItem
363 Вызывает OnPresetChanged.ExecuteIfBound(SelectedItem)
365 Возвращает true
```

<a id="sym-61671"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 368 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

AST · строки 368–380

```
370 Объявляет — const TSharedPtr<FEaseCurvePreset> FoundItem = FindItemByTangents(InTangents);
371 Если (!FoundItem.IsValid())
373   Возвращает false
376 Записывает в SelectedItem значение FoundItem
377 Вызывает OnPresetChanged.ExecuteIfBound(SelectedItem)
379 Возвращает true
```

<a id="sym-61672"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::IsInEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 382 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::IsInEditMode() const
```

Возвращает результат bEditMode.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает bEditMode.Get(false)
```

<a id="sym-61673"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::EnableEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 387 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::EnableEditMode(const bool bInEnable)
```

Передаёт управление bEditMode.Set с аргументами bInEnable. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает bEditMode.Set(bInEnable)
```

<a id="sym-61674"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleSearchTextChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 392 · function

```
void UE::EaseCurveTool::SEaseCurvePresetList::HandleSearchTextChanged(const FText & InSearchText)
```

AST · строки 392–402

```
394 Записывает в SearchText значение InSearchText
396 Перебор — for (const TSharedPtr<SEaseCurvePresetGroup>& GroupWidget : GroupWidgets)
398   Вызывает GroupWidget->SetSearchText(SearchText)
401 Вызывает UpdateGroupsContent()
```

<a id="sym-61675"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 404 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryDelete(const FText & InCategory)
```

AST · строки 404–420

```
406 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
407 Если (!PresetLibrary)
409   Возвращает false
412 Если (!PresetLibrary->RemovePresetCategory(InCategory))
414   Возвращает false
417 Вызывает ReloadPresetItems()
419 Возвращает true
```

<a id="sym-61676"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 422 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryRename(const FText & InCategory,const FText & InNewName)
```

AST · строки 422–438

```
424 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
425 Если (!PresetLibrary)
427   Возвращает false
430 Если (!PresetLibrary->RenamePresetCategory(InCategory, InNewName))
432   Возвращает false
435 Вызывает ReloadPresetItems()
437 Возвращает true
```

<a id="sym-61677"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 440 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetDelete(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 440–461

```
442 Если (!InPreset.IsValid())
444   Возвращает false
447 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
448 Если (!PresetLibrary)
450   Возвращает false
453 Если (!PresetLibrary->RemovePreset(InPreset->GetHandle()))
455   Возвращает false
458 Вызывает ReloadPresetItems()
460 Возвращает true
```

<a id="sym-61678"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 463 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetRename(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewName)
```

AST · строки 463–484

```
465 Если (!InPreset.IsValid())
467   Возвращает false
470 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
471 Если (!PresetLibrary)
473   Возвращает false
476 Если (!PresetLibrary->RenamePreset(InPreset->GetHandle(), InNewName))
478   Возвращает false
481 Вызывает ReloadPresetItems()
483 Возвращает true
```

<a id="sym-61679"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleBeginPresetMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 486 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleBeginPresetMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategory)
```

AST · строки 486–497

```
488 Перебор — for (const TSharedPtr<SEaseCurvePresetGroup>& GroupWidget : GroupWidgets)
490   Если (!GroupWidget->GetCategoryName().EqualToCaseIgnored(InNewCategory))
492     Вызывает GroupWidget->NotifyCanDrop(true)
496 Возвращает true
```

<a id="sym-61680"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleEndPresetMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 499 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleEndPresetMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategory)
```

AST · строки 499–533

```
501 Если (!InPreset.IsValid())
503   Возвращает false
506 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
507 Если (!PresetLibrary)
509   Возвращает false
512 Перебор — for (const TSharedPtr<SEaseCurvePresetGroup>& GroupWidget : GroupWidgets)
514   Если (!GroupWidget->GetCategoryName().EqualToCaseIgnored(InNewCategory))
516     Вызывает GroupWidget->NotifyCanDrop(false)
520 Если (!InPreset.IsValid() || InPreset->Category.EqualToCaseIgnored(InNewCategory))
522   Возвращает false
525 Если (!PresetLibrary->ChangePresetCategory(*InPreset, InNewCategory))
527   Возвращает false
530 Вызывает ReloadPresetItems()
532 Возвращает true
```

<a id="sym-61681"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 535 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetClick(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 535–543

```
537 Если (InPreset.IsValid())
539   Вызывает SetSelectedItem(InPreset->GetHandle())
540   Возвращает true
542 Возвращает false
```

<a id="sym-61682"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 545 · function

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleSetQuickEase(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

AST · строки 545–554

```
547 Объявляет — UEaseCurveToolSettings* const EaseCurveToolSettings = GetMutableDefault<UEaseCurveToolSettings>();
548 Вызывает EaseCurveToolSettings->SetQuickEaseTangents(InPreset->Tangents.ToJson())
549 Вызывает EaseCurveToolSettings->SaveConfig()
551 Вызывает OnQuickPresetChanged.ExecuteIfBound(InPreset)
553 Возвращает true
```

<a id="sym-61683"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::OnDeletePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 556 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetList::OnDeletePresetClick()
```

AST · строки 556–578

```
558 Если (!SelectedItem.IsValid())
560   Возвращает FReply::Handled()
563 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
564 Если (!PresetLibrary)
566   Возвращает FReply::Handled()
569 Если (!PresetLibrary->RemovePreset(SelectedItem->GetHandle()))
571   Возвращает FReply::Handled()
574 Вызывает ClearSelection()
575 Вызывает ReloadPresetItems()
577 Возвращает FReply::Handled()
```

<a id="sym-61684"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::CreateNewCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.cpp, строка 580 · function

```
FReply UE::EaseCurveTool::SEaseCurvePresetList::CreateNewCategory()
```

AST · строки 580–593

```
582 Объявляет — UEaseCurveLibrary* const PresetLibrary = FEaseCurveToolUtils::GetToolPresetLibrary(WeakTool);
583 Если (!PresetLibrary)
585   Возвращает FReply::Handled()
588 Вызывает PresetLibrary->GenerateNewEmptyCategory()
590 Вызывает ReloadPresetItems()
592 Возвращает FReply::Handled()
```

<a id="sym-61685"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 29 · function

```
UE::EaseCurveTool::SEaseCurvePresetList::SLATE_BEGIN_ARGS(SEaseCurvePresetList)
```

AST · строки 29–32

```
30 Инициализирует — : _DisplayRate(FFrameRate(30, 1)) , _AllowEditMode(true)
32 Пустое тело функции.
```

<a id="sym-61686"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SLATE_ATTRIBUTE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 34 · prototype

```
UE::EaseCurveTool::SEaseCurvePresetList::SLATE_ATTRIBUTE(FFrameRate,DisplayRate)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Display rate used to draw the ease curve preview.
```

<a id="sym-61687"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 42 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

[Разбор связанной реализации](symbols-0062.md#sym-61650)

<a id="sym-61688"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HasSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 44 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HasSelection() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61663)

<a id="sym-61689"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 46 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::GetSelectedItem(FEaseCurvePreset & OutPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61664)

<a id="sym-61690"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ClearSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 48 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::ClearSelection()
```

[Разбор связанной реализации](symbols-0062.md#sym-61669)

<a id="sym-61691"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 50 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem(const FEaseCurvePresetHandle & InPresetHandle)
```

[Разбор связанной реализации](symbols-0062.md#sym-61670)

<a id="sym-61692"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 51 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::SetSelectedItem(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61671)

<a id="sym-61693"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItem

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 53 · prototype

```
TSharedPtr<FEaseCurvePreset> UE::EaseCurveTool::SEaseCurvePresetList::FindItem(const FEaseCurvePresetHandle & InPresetHandle) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61665)

<a id="sym-61694"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 54 · prototype

```
TSharedPtr<FEaseCurvePreset> UE::EaseCurveTool::SEaseCurvePresetList::FindItemByTangents(const FEaseCurveTangents & InTangents,const double InErrorTolerance=0.01) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61667)

<a id="sym-61695"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::IsInEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 56 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::IsInEditMode() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61672)

<a id="sym-61696"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::EnableEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 57 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::EnableEditMode(const bool bInEnable)
```

[Разбор связанной реализации](symbols-0062.md#sym-61673)

<a id="sym-61697"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::Reload

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 59 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::Reload()
```

[Разбор связанной реализации](symbols-0062.md#sym-61655)

<a id="sym-61698"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePresetList::GenerateSearchRowWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61652)

<a id="sym-61699"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ReloadPresetItems

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 64 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::ReloadPresetItems()
```

[Разбор связанной реализации](symbols-0062.md#sym-61656)

<a id="sym-61700"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 66 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::RegenerateGroupWrapBox()
```

[Разбор связанной реализации](symbols-0062.md#sym-61657)

<a id="sym-61701"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 67 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::UpdateGroupsContent()
```

[Разбор связанной реализации](symbols-0062.md#sym-61659)

<a id="sym-61702"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 69 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InLibrary)
```

[Разбор связанной реализации](symbols-0062.md#sym-61661)

<a id="sym-61703"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::OnDeletePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 73 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetList::OnDeletePresetClick()
```

[Разбор связанной реализации](symbols-0062.md#sym-61683)

<a id="sym-61704"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::CreateNewCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 74 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePresetList::CreateNewCategory()
```

[Разбор связанной реализации](symbols-0062.md#sym-61684)

<a id="sym-61705"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::ToggleEditMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 76 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::ToggleEditMode(const ECheckBoxState bInNewState)
```

[Разбор связанной реализации](symbols-0062.md#sym-61662)

<a id="sym-61706"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleSearchTextChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 78 · prototype

```
void UE::EaseCurveTool::SEaseCurvePresetList::HandleSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0062.md#sym-61674)

<a id="sym-61707"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 80 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryDelete(const FText & InCategory)
```

[Разбор связанной реализации](symbols-0062.md#sym-61675)

<a id="sym-61708"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 81 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleCategoryRename(const FText & InCategory,const FText & InNewName)
```

[Разбор связанной реализации](symbols-0062.md#sym-61676)

<a id="sym-61709"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetDelete

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 82 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetDelete(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61677)

<a id="sym-61710"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetRename

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 83 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetRename(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewName)
```

[Разбор связанной реализации](symbols-0062.md#sym-61678)

<a id="sym-61711"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleBeginPresetMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 84 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleBeginPresetMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategory)
```

[Разбор связанной реализации](symbols-0062.md#sym-61679)

<a id="sym-61712"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleEndPresetMove

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 85 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleEndPresetMove(const TSharedPtr<FEaseCurvePreset> & InPreset,const FText & InNewCategory)
```

[Разбор связанной реализации](symbols-0062.md#sym-61680)

<a id="sym-61713"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetClick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 86 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandlePresetClick(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61681)

<a id="sym-61714"></a>

## UE::EaseCurveTool::SEaseCurvePresetList::HandleSetQuickEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePresetList.h, строка 87 · prototype

```
bool UE::EaseCurveTool::SEaseCurvePresetList::HandleSetQuickEase(const TSharedPtr<FEaseCurvePreset> & InPreset)
```

[Разбор связанной реализации](symbols-0062.md#sym-61682)

<a id="sym-61715"></a>

## UE::EaseCurveTool::SEaseCurvePreview::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 18 · function

```
void UE::EaseCurveTool::SEaseCurvePreview::Construct(const FArguments & InArgs)
```

AST · строки 18–53

```
20 Вызывает SetCanTick(InArgs._Animate)
22 Записывает в Tangents значение InArgs._Tangents
23 Записывает в PreviewSize значение InArgs._PreviewSize
24 Записывает в CanExpandPreview значение InArgs._CanExpandPreview
25 Записывает в CurveThickness значение InArgs._CurveThickness
26 Записывает в BackgroundColor значение InArgs._BackgroundColor
27 Записывает в CurveColor значение InArgs._CurveColor
28 Записывает в StraightColor значение InArgs._StraightColor
29 Записывает в UnderCurveColor значение InArgs._UnderCurveColor
30 Записывает в bAnimate значение InArgs._Animate
31 Записывает в IdleAnimationLength значение InArgs._IdleAnimationLength
32 Записывает в DisplayRate значение InArgs._DisplayRate
33 Записывает в AnimationColor значение InArgs._AnimationColor
34 Записывает в AnimationSize значение InArgs._AnimationSize
35 Записывает в bDrawMotionTrails значение InArgs._DrawMotionTrails
36 Записывает в MotionTrailColor значение InArgs._MotionTrailColor
37 Записывает в MotionTrailColorFade значение InArgs._MotionTrailColorFade
38 Записывает в MotionTrailSize значение InArgs._MotionTrailSize
39 Записывает в MotionTrailFadeLength значение InArgs._MotionTrailFadeLength
40 Записывает в MotionTrailOffset значение InArgs._MotionTrailOffset
42 Если (InArgs._CustomToolTip)
44   Записывает в ToolTipWidget значение MakeShared<SEaseCurvePreviewToolTip>(InArgs)
45   Вызывает SetToolTip(ToolTipWidget)
47 Иначе
49   Вызывает SetToolTipText(SEaseCurvePreviewToolTip::GetToolTipText(Tangents.Get(FEaseCurveTangents())))
52 Вызывает SetTangents(InArgs._Tangents)
```

<a id="sym-61716"></a>

## UE::EaseCurveTool::SEaseCurvePreview::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 55 · function

```
FEaseCurveTangents UE::EaseCurveTool::SEaseCurvePreview::GetTangents() const
```

AST · строки 55–58

```
57 Возвращает Tangents.Get(FEaseCurveTangents())
```

<a id="sym-61717"></a>

## UE::EaseCurveTool::SEaseCurvePreview::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 60 · function

```
void UE::EaseCurveTool::SEaseCurvePreview::SetTangents(const TAttribute<FEaseCurveTangents> & InTangents)
```

AST · строки 60–97

```
62 Записывает в Tangents значение InTangents
65 Объявляет — float MinInputValue = 0.f;
66 Объявляет — float MaxInputValue = 1.f;
69 Объявляет — const FEaseCurveTangents DrawTangents = Tangents.Get(FEaseCurveTangents());
70 Объявляет — const float SecondsPerFrame = DisplayRate.AsInterval();
71 Объявляет — const int32 FrameCount = DisplayRate.AsFrameNumber(1.f).Value;
73 Вызывает MotionTrails.Empty(FrameCount + 1)
75 Цикл — for (float Time = 0; Time < 1.f; Time += SecondsPerFrame)
77   Объявляет — const float CurrentValue = WeightedEvalForTwoKeys(DrawTangents, Time);
79   Объявляет — FMotionTrail NewMotionTrail;
80   Записывает в NewMotionTrail.Time значение Time
81   Записывает в NewMotionTrail.Color значение FLinearColor(1.f, 1.f, 1.f, 1.f)
82   Записывает в NewMotionTrail.Location значение FVector2D(CurrentValue, 0.f)
83   Вызывает MotionTrails.Add(MoveTemp(NewMotionTrail))
85   Записывает в MinInputValue значение FMath::Min(CurrentValue, MinInputValue)
86   Записывает в MaxInputValue значение FMath::Max(CurrentValue, MaxInputValue)
89 Объявляет — FMotionTrail LastMotionTrail;
90 Записывает в LastMotionTrail.Time значение 1.f
91 Записывает в LastMotionTrail.Color значение FLinearColor(1.f, 1.f, 1.f, 1.f)
92 Записывает в LastMotionTrail.Location значение FVector2D(1.f, 0.f)
93 Вызывает MotionTrails.Add(MoveTemp(LastMotionTrail))
95 Записывает в BelowZeroValue значение FMath::Abs(MinInputValue)
96 Записывает в AboveOneValue значение MaxInputValue - 1.f
```

<a id="sym-61718"></a>

## UE::EaseCurveTool::SEaseCurvePreview::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 99 · function

```
FVector2D UE::EaseCurveTool::SEaseCurvePreview::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

AST · строки 99–104

```
101 Объявляет — float AdditionalHeight = CanExpandPreview ? (BelowZeroValue + AboveOneValue) : 0.f;
102 Записывает в AdditionalHeight значение FMath::Min(PreviewSize, AdditionalHeight)
103 Возвращает FVector2D(PreviewSize) + FVector2D(AdditionalHeight * PreviewSize)
```

<a id="sym-61719"></a>

## UE::EaseCurveTool::SEaseCurvePreview::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 106 · function

```
FReply UE::EaseCurveTool::SEaseCurvePreview::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 106–118

```
108 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
110   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Tangents.Get(FEaseCurveTangents()).ToJson())
112   Вызывает FEaseCurveTool::ShowNotificationMessage(LOCTEXT("EaseCurveToolTangentsCopied", "Ease Curve Tool Tangents Copied!"))
114   Возвращает FReply::Handled()
117 Возвращает SLeafWidget::OnMouseButtonDown(InGeometry, InMouseEvent)
```

<a id="sym-61720"></a>

## UE::EaseCurveTool::SEaseCurvePreview::Tick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 120 · function

```
void UE::EaseCurveTool::SEaseCurvePreview::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 120–199

```
122 Вызывает SLeafWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
124 Если (IdleTimerHandle.IsValid())
126   Записывает в CurrentAnimateTime значение 1.f
129   Объявляет — const double IdlePlayTime = FMath::Min(IdleAnimationLength, InCurrentTime - MotionTrailFadeStartTime);
130   Объявляет — const double NewOpacity = UKismetMathLibrary::MapRangeClamped(IdlePlayTime, 0.f, IdleAnimationLength, 1.f, 0.f);
132   Записывает в AnimationColor.A значение NewOpacity
134   Если (bDrawMotionTrails)
136     Объявляет — const FLinearColor LerpColor = FLinearColor::LerpUsingHSV(FLinearColor(0.f, 0.f, 0.f, 0.f), AnimationColor, NewOpacity);
138     Перебор — for (FMotionTrail& MotionTrail : MotionTrails)
140       Записывает в MotionTrail.Color значение LerpColor
144 Иначе
146   Если (CurrentAnimateTime >= 1.f)
148     Записывает в CurrentAnimateTime значение 1.f
149     Записывает в MotionTrailFadeStartTime значение InCurrentTime
151     Записывает в IdleTimerHandle значение RegisterActiveTimer(IdleAnimationLength, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) -> EActiveTimerReturnType { IdleTimerHandle.Reset(); CurrentAnimateTime = 0.f; if (bDrawMotionTrails) { for (FMotionTrail& MotionTrail : MotionTrails) { MotionTrail.Color = FLinearColor::White; } } return EActiveTimerReturnType::Stop; }))
168   Иначе
170     Обновляет CurrentAnimateTime операцией += с InDeltaTime
171     Записывает в CurrentAnimateTime значение FMath::Min(1.f, CurrentAnimateTime)
173     Объявляет — const FTrackScaleInfo ScaleInfo(0.f, 1.f, 0.f, 1.f, FVector2f(PreviewSize)/*InAllottedGeometry.GetLocalSize()*/);
174     Объявляет — const FEaseCurveTangents DrawTangents = Tangents.Get(FEaseCurveTangents());
175     Объявляет — const float CurrentValue = WeightedEvalForTwoKeys(DrawTangents, CurrentAnimateTime);
177     Записывает в CurrentAnimateLocation значение FVector2D(ScaleInfo.InputToLocalX(CurrentAnimateTime), ScaleInfo.OutputToLocalY(CurrentValue))
179     Записывает в AnimationColor.A значение 1.f
181     Если (bDrawMotionTrails)
183       Перебор — for (FMotionTrail& MotionTrail : MotionTrails)
185         Объявляет — const float TimeSinceTrail = CurrentAnimateTime - MotionTrail.Time;
186         Объявляет — const float ClampedTimeSinceTrail = FMath::Min(MotionTrailFadeLength, TimeSinceTrail);
187         Объявляет — const float FadeOutAlpha = TimeSinceTrail <= MotionTrailFadeLength ? UKismetMathLibrary::MapRangeClamped(ClampedTimeSinceTrail, 0.f, MotionTrailFadeLength, 0.f, 1.f) : 1.f;
191         Объявляет — FLinearColor NewColor = FLinearColor::LerpUsingHSV(MotionTrailColor, MotionTrailColorFade, FadeOutAlpha);
192         Записывает в NewColor.A значение MotionTrail.Color.A
194         Записывает в MotionTrail.Color значение NewColor
```

<a id="sym-61721"></a>

## UE::EaseCurveTool::SEaseCurvePreview::Tick::__anon4dcbcd1e0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 152 · function

```
EActiveTimerReturnType UE::EaseCurveTool::SEaseCurvePreview::Tick::__anon4dcbcd1e0102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 152–166

```
151 Захват лямбды — [this]
153 Вызывает IdleTimerHandle.Reset()
155 Записывает в CurrentAnimateTime значение 0.f
157 Если (bDrawMotionTrails)
159   Перебор — for (FMotionTrail& MotionTrail : MotionTrails)
161     Записывает в MotionTrail.Color значение FLinearColor::White
165 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-61722"></a>

## UE::EaseCurveTool::SEaseCurvePreview::CreateAccessibleWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 202 · function

```
TSharedRef<FSlateAccessibleWidget> UE::EaseCurveTool::SEaseCurvePreview::CreateAccessibleWidget()
```

AST · строки 202–205

```
204 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleImage(SharedThis(this)))
```

<a id="sym-61723"></a>

## UE::EaseCurveTool::SEaseCurvePreview::OnPaint

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 208 · function

```
int32 UE::EaseCurveTool::SEaseCurvePreview::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 208–319

```
210 Объявляет — const bool bEnabled = ShouldBeEnabled(bInParentEnabled);
211 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
212 Объявляет — const FVector2D LocalSize = InAllottedGeometry.GetLocalSize();
213 Объявляет — const FTrackScaleInfo ScaleInfo(0.f, 1.f, 0.f, 1.f, FVector2f(PreviewSize));
215 Объявляет — const float ZeroOutputY = ScaleInfo.OutputToLocalY(0.f);
216 Объявляет — const float OneOutputY = ScaleInfo.OutputToLocalY(1.f);
218 Объявляет — int32 LayerId = InLayerId;
220 Объявляет — const FVector2D AdditionalAboveHeight(BelowZeroValue * PreviewSize, AboveOneValue * PreviewSize);
221 Объявляет — const FPaintGeometry AbovePaintGeometry = InAllottedGeometry.ToPaintGeometry(InAllottedGeometry.GetLocalSize(), FSlateLayoutTransform(AdditionalAboveHeight));
224 Если (BackgroundColor.IsSet())
226   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, InAllottedGeometry.ToPaintGeometry() , FAppStyle::GetBrush(TEXT("WhiteTexture")), DrawEffects, BackgroundColor.GetValue())
232 Объявляет — constexpr FLinearColor NormalLimitLineColor = FLinearColor(0.1f, 0.1f, 0.1f, 1.f);
233 Объявляет — const TArray<FLinearColor> ValueLineColors = { FLinearColor::Transparent, NormalLimitLineColor, NormalLimitLineColor, FLinearColor::Transparent};
234 Объявляет — const float LocalWidth = InAllottedGeometry.GetLocalSize().X;
235 Объявляет — const float OneFifthWidth = LocalWidth * 0.2f;
238 Если (BelowZeroValue > 0.f)
240   Объявляет — TArray<FVector2D> ZeroValueLinePoints;
241   Вызывает ZeroValueLinePoints.Add(FVector2D(0.f, ZeroOutputY))
242   Вызывает ZeroValueLinePoints.Add(FVector2D(OneFifthWidth, ZeroOutputY))
243   Вызывает ZeroValueLinePoints.Add(FVector2D(LocalWidth - OneFifthWidth, ZeroOutputY))
244   Вызывает ZeroValueLinePoints.Add(FVector2D(LocalWidth, ZeroOutputY))
245   Объявляет — TArray<FLinearColor> ZeroValueLineColors;
246   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId++, AbovePaintGeometry , ZeroValueLinePoints, ValueLineColors, DrawEffects, FLinearColor::White, false, InAllottedGeometry.Scale)
251 Если (AboveOneValue > 0.f)
253   Объявляет — TArray<FVector2D> OneValueLinePoints;
254   Вызывает OneValueLinePoints.Add(FVector2D(0.f, OneOutputY))
255   Вызывает OneValueLinePoints.Add(FVector2D(OneFifthWidth, OneOutputY))
256   Вызывает OneValueLinePoints.Add(FVector2D(LocalWidth - OneFifthWidth, OneOutputY))
257   Вызывает OneValueLinePoints.Add(FVector2D(LocalWidth, OneOutputY))
258   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId++, AbovePaintGeometry , OneValueLinePoints, ValueLineColors, DrawEffects, FLinearColor::White, false, InAllottedGeometry.Scale)
263 Объявляет — TArray<FVector2D> CurvePoints;
264 Объявляет — TArray<FLinearColor> CurveColors;
265 Вызывает MakeCurveData(InAllottedGeometry, CurvePoints, CurveColors)
268 Если (UnderCurveColor.IsSet())
270   Перебор — for (const FVector2D& Point : CurvePoints)
272     Объявляет — const TArray<FVector2D> LinePoints = { FVector2D(Point.X, LocalSize.Y), Point };
273     Объявляет — const TArray<FLinearColor> LineColors = { UnderCurveColor.GetValue(), UnderCurveColor.GetValue() };
275     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId++, AbovePaintGeometry, LinePoints, LineColors, DrawEffects, FLinearColor::White, true, 2.0f * InAllottedGeometry.Scale)
281 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId++, AbovePaintGeometry, CurvePoints, CurveColors, DrawEffects, FLinearColor::White, true, CurveThickness * InAllottedGeometry.Scale)
285 Если (bAnimate)
287   Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush(TEXT("Icons.BulletPoint"));
290   Если (bDrawMotionTrails)
292     Перебор — for (const FMotionTrail& MotionTrail : MotionTrails)
294       Если (MotionTrail.Time >= CurrentAnimateTime)
296         Переходит к следующей итерации — continue;
299       Объявляет — FVector2D MotionTrailLocation(ScaleInfo.InputToLocalX(MotionTrail.Location.X), ScaleInfo.OutputToLocalY(MotionTrail.Location.Y));
300       Обновляет MotionTrailLocation операцией -= с FVector2D(MotionTrailSize * 0.5f)
301       Обновляет MotionTrailLocation операцией += с MotionTrailOffset
302       Обновляет MotionTrailLocation операцией += с AdditionalAboveHeight
304       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++ , InAllottedGeometry.ToPaintGeometry(FVector2D(MotionTrailSize), FSlateLayoutTransform(MotionTrailLocation)) , ImageBrush, DrawEffects, MotionTrail.Color * InWidgetStyle.GetColorAndOpacityTint())
311   Объявляет — const FVector2D TangentIconLocation = CurrentAnimateLocation - (AnimationSize * 0.5f);
313   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++ , InAllottedGeometry.ToPaintGeometry(FVector2D(AnimationSize), FSlateLayoutTransform(TangentIconLocation + AdditionalAboveHeight)) , ImageBrush, DrawEffects, AnimationColor * InWidgetStyle.GetColorAndOpacityTint())
318 Возвращает LayerId
```

<a id="sym-61724"></a>

## UE::EaseCurveTool::SEaseCurvePreview::MakeCurveData

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 321 · function

```
void UE::EaseCurveTool::SEaseCurvePreview::MakeCurveData(const FGeometry & InGeometry,TArray<FVector2D> & OutCurvePoints,TArray<FLinearColor> & OutCurveColors) const
```

AST · строки 321–347

```
323 Объявляет — const FEaseCurveTangents DrawTangents = Tangents.Get(FEaseCurveTangents());
324 Объявляет — const FTrackScaleInfo ScaleInfo(0.f, 1.f, 0.f, 1.f, FVector2f(PreviewSize)/*InAllottedGeometry.GetLocalSize()InGeometry.GetLocalSize()*/);
327 Объявляет — float StartX = FMath::Max(ScaleInfo.InputToLocalX(0.f), 0.0f);
328 Объявляет — const float EndX = FMath::Min(ScaleInfo.InputToLocalX(1.f), ScaleInfo.WidgetSize.X);
330 Объявляет — constexpr float StepSize = 1.0f;
331 Объявляет — float LastOutputY = 0.0f;
333 Цикл — for (; StartX < EndX; StartX += StepSize)
335   Объявляет — const float CurveIn = ScaleInfo.LocalXToInput(FMath::Min(StartX, EndX));
336   Объявляет — const float CurveOut = WeightedEvalForTwoKeys(DrawTangents, CurveIn);
338   Объявляет — const FVector2D ScreenPoint(ScaleInfo.InputToLocalX(CurveIn), ScaleInfo.OutputToLocalY(CurveOut));
339   Вызывает OutCurvePoints.Add(ScreenPoint)
341   Объявляет — const float NewCurveStrength = CurveOut - LastOutputY;
342   Записывает в LastOutputY значение CurveOut
344   Объявляет — const float Alpha = UKismetMathLibrary::MapRangeClamped(FMath::Abs(NewCurveStrength), 0.f, 0.03f, 0.f, 1.f);
345   Вызывает OutCurveColors.Add(FLinearColor::LerpUsingHSV(StraightColor, CurveColor, Alpha))
```

<a id="sym-61725"></a>

## UE::EaseCurveTool::SEaseCurvePreview::WeightedEvalForTwoKeys

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.cpp, строка 349 · function

```
float UE::EaseCurveTool::SEaseCurvePreview::WeightedEvalForTwoKeys(const FEaseCurveTangents & InTangents,const float InTime) const
```

AST · строки 349–370

```
351 Объявляет — FRichCurveKey StartKey(0.f, 0.f);
352 Записывает в StartKey.InterpMode значение ERichCurveInterpMode::RCIM_Cubic
353 Записывает в StartKey.TangentMode значение ERichCurveTangentMode::RCTM_Break
354 Записывает в StartKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedLeave
355 Записывает в StartKey.ArriveTangent значение 0.f
356 Записывает в StartKey.ArriveTangentWeight значение 0.f
357 Записывает в StartKey.LeaveTangent значение InTangents.Start
358 Записывает в StartKey.LeaveTangentWeight значение InTangents.StartWeight
360 Объявляет — FRichCurveKey EndKey(1.f, 1.f);
361 Записывает в EndKey.InterpMode значение ERichCurveInterpMode::RCIM_Cubic
362 Записывает в EndKey.TangentMode значение ERichCurveTangentMode::RCTM_Break
363 Записывает в EndKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedArrive
364 Записывает в EndKey.ArriveTangent значение InTangents.End
365 Записывает в EndKey.ArriveTangentWeight значение InTangents.EndWeight
366 Записывает в EndKey.LeaveTangent значение 0.f
367 Записывает в EndKey.LeaveTangentWeight значение 0.f
369 Возвращает UE::Curves::EvalForTwoKeys(StartKey, EndKey, InTime)
```

<a id="sym-61726"></a>

## UE::EaseCurveTool::SEaseCurvePreview::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 25 · function

```
UE::EaseCurveTool::SEaseCurvePreview::SLATE_BEGIN_ARGS(SEaseCurvePreview)
```

AST · строки 25–44

```
26 Инициализирует — : _Tangents() , _PreviewSize(32.f) , _CanExpandPreview(false) , _CurveThickness(2.f) , _CurveColor(FLinearColor::White) , _StraightColor(FStyleColors::AccentBlue.GetSpecifiedColor()) , _CustomToolTip(false) , _Animate(false) , _IdleAnimationLength(1.f) , _DisplayRate(FFrameRate(30, 1)) , _AnimationColor(FLinearColor::White) , _AnimationSize(12.f) , _DrawMotionTrails(false) , _MotionTrailColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.f)) , _MotionTrailColorFade(FLinearColor(0.15f, 0.15f, 0.15f, 1.f)) , _MotionTrailSize(10.f) , _MotionTrailFadeLength(0.2f) , _MotionTrailOffset(FVector2D(0.f, 10.f))
44 Пустое тело функции.
```

<a id="sym-61727"></a>

## UE::EaseCurveTool::SEaseCurvePreview::SLATE_ATTRIBUTE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 45 · prototype

```
UE::EaseCurveTool::SEaseCurvePreview::SLATE_ATTRIBUTE(FEaseCurveTangents,Tangents)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-61728"></a>

## UE::EaseCurveTool::SEaseCurvePreview::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 75 · prototype

```
FEaseCurveTangents UE::EaseCurveTool::SEaseCurvePreview::GetTangents() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61716)

<a id="sym-61729"></a>

## UE::EaseCurveTool::SEaseCurvePreview::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 76 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreview::SetTangents(const TAttribute<FEaseCurveTangents> & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61717)

<a id="sym-61730"></a>

## UE::EaseCurveTool::SEaseCurvePreview::CreateAccessibleWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 80 · prototype

```
TSharedRef<FSlateAccessibleWidget> UE::EaseCurveTool::SEaseCurvePreview::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61722)

<a id="sym-61731"></a>

## UE::EaseCurveTool::SEaseCurvePreview::OnPaint

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 82 · prototype

```
int32 UE::EaseCurveTool::SEaseCurvePreview::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61723)

<a id="sym-61732"></a>

## UE::EaseCurveTool::SEaseCurvePreview::MakeCurveData

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 86 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreview::MakeCurveData(const FGeometry & InGeometry,TArray<FVector2D> & OutCurvePoints,TArray<FLinearColor> & OutCurveColors) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61724)

<a id="sym-61733"></a>

## UE::EaseCurveTool::SEaseCurvePreview::WeightedEvalForTwoKeys

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 88 · prototype

```
float UE::EaseCurveTool::SEaseCurvePreview::WeightedEvalForTwoKeys(const FEaseCurveTangents & InTangents,const float InTime) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61725)

<a id="sym-61734"></a>

## UE::EaseCurveTool::SEaseCurvePreview::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 91 · prototype

```
FVector2D UE::EaseCurveTool::SEaseCurvePreview::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61718)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-61735"></a>

## UE::EaseCurveTool::SEaseCurvePreview::OnMouseButtonDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 92 · prototype

```
FReply UE::EaseCurveTool::SEaseCurvePreview::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61719)

<a id="sym-61736"></a>

## UE::EaseCurveTool::SEaseCurvePreview::Tick

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreview.h, строка 93 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreview::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0062.md#sym-61720)

<a id="sym-61737"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::SEaseCurvePreviewToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 15 · function

```
UE::EaseCurveTool::SEaseCurvePreviewToolTip::SEaseCurvePreviewToolTip(const SEaseCurvePreview::FArguments & InPreviewArgs,const TSharedPtr<SWidget> & InAdditionalContent)
```

AST · строки 15–18

```
16 Инициализирует — : PreviewArgs(InPreviewArgs), AdditionalContent(InAdditionalContent)
17 Пустое тело функции.
```

<a id="sym-61738"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetToolTipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 20 · function

```
FText UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetToolTipText(const FEaseCurveTangents & InTangents)
```

AST · строки 20–23

```
22 Возвращает FText::Format(LOCTEXT("FullToolTipText", "{0}\n\nRight click to copy to Json values"), InTangents.ToDisplayText())
```

<a id="sym-61739"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateDefaultToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 25 · function

```
TSharedRef<SToolTip> UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateDefaultToolTip(const SEaseCurvePreview::FArguments & InPreviewArgs,const TSharedPtr<SWidget> & InAdditionalContent)
```

AST · строки 25–115

```
27 Объявляет — const TSharedRef<SVerticalBox> ContentWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FStyleColors::Background.GetSpecifiedColor()) ] + SOverlay::Slot() .Padding(15.f, 15.f, 15.f, 20.f) [ SNew(SEaseCurvePreview) .Tangents(InPreviewArgs._Tangents) .PreviewSize(256.f) .CanExpandPreview(true) .CurveThickness(InPreviewArgs._CurveThickness) .CurveColor(InPreviewArgs._CurveColor) .CustomToolTip(false) .Animate(true) .DisplayRate(InPreviewArgs._DisplayRate) .DrawMotionTrails(true) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 2.f, 15.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .ToolTipText(LOCTEXT("StartTangentTooltipText", "Start tangent and weight")) .Text(InPreviewArgs._Tangents.Get(FEaseCurveTangents()).GetStartTangentText()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .ToolTipText(LOCTEXT("EndTangentTooltipText", "End tangent and weight")) .Text(InPreviewArgs._Tangents.Get(FEaseCurveTangents()).GetEndTangentText()) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 5.f, 15.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("CubicBezierText", "Cubic Bezier Points:")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .ToolTipText(LOCTEXT("CubicBezierTooltipText", "Cubic bezier points")) .Text(InPreviewArgs._Tangents.Get(FEaseCurveTangents()).GetCubicBezierText()) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(20.f, 10.f, 0.f, 10.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("HintText")) .Text(LOCTEXT("ToolTipText", "Right click to copy to tangent values")) ];
101 Если (InAdditionalContent.IsValid())
103   Операция — ContentWidget->AddSlot() .Padding(15.f, 10.f, 15.f, 0.f) [ InAdditionalContent.ToSharedRef() ]
110 Возвращает SNew(SToolTip) .TextMargin(1.0f) [ ContentWidget ]
```

<a id="sym-61740"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateToolTipWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 117 · function

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateToolTipWidget()
```

AST · строки 117–125

```
119 Если (ToolTipWidget.IsValid())
121   Завершает вызов без значения
124 Записывает в ToolTipWidget значение CreateDefaultToolTip(PreviewArgs, AdditionalContent)
```

<a id="sym-61741"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::AsWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 127 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePreviewToolTip::AsWidget()
```

AST · строки 127–131

```
129 Вызывает CreateToolTipWidget()
130 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-61742"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 133 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetContentWidget()
```

AST · строки 133–137

```
135 Вызывает CreateToolTipWidget()
136 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-61743"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::SetContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 139 · function

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 139–143

```
141 Вызывает CreateToolTipWidget()
142 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-61744"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::InvalidateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.cpp, строка 145 · function

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ToolTipWidget.Reset()
```

<a id="sym-61745"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetToolTipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 18 · prototype

```
FText UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetToolTipText(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61738)

<a id="sym-61746"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateDefaultToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 20 · prototype

```
TSharedRef<SToolTip> UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateDefaultToolTip(const SEaseCurvePreview::FArguments & InPreviewArgs,const TSharedPtr<SWidget> & InAdditionalContent=nullptr)
```

[Разбор связанной реализации](symbols-0062.md#sym-61739)

<a id="sym-61747"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::SEaseCurvePreviewToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 22 · prototype

```
UE::EaseCurveTool::SEaseCurvePreviewToolTip::SEaseCurvePreviewToolTip(const SEaseCurvePreview::FArguments & InPreviewArgs,const TSharedPtr<SWidget> & InAdditionalContent=nullptr)
```

[Разбор связанной реализации](symbols-0062.md#sym-61737)

<a id="sym-61748"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::~SEaseCurvePreviewToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 23 · prototype

```
UE::EaseCurveTool::SEaseCurvePreviewToolTip::~SEaseCurvePreviewToolTip()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-61749"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateToolTipWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 26 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::CreateToolTipWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61740)

<a id="sym-61750"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::InvalidateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 28 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::InvalidateWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61744)

<a id="sym-61751"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::AsWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePreviewToolTip::AsWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61741)

Комментарий исходника

```
~ Begin IToolTip
```

<a id="sym-61752"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurvePreviewToolTip::GetContentWidget()
```

[Разбор связанной реализации](symbols-0062.md#sym-61742)

<a id="sym-61753"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::SetContentWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 33 · prototype

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-0062.md#sym-61743)

<a id="sym-61754"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::IsEmpty

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 34 · function

```
bool UE::EaseCurveTool::SEaseCurvePreviewToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-61755"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::IsInteractive

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 35 · function

```
bool UE::EaseCurveTool::SEaseCurvePreviewToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-61756"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::OnOpening

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 36 · function

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::OnOpening()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-61757"></a>

## UE::EaseCurveTool::SEaseCurvePreviewToolTip::OnClosed

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurvePreviewToolTip.h, строка 37 · function

```
void UE::EaseCurveTool::SEaseCurvePreviewToolTip::OnClosed()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-61758"></a>

## UE::EaseCurveTool::SEaseCurveTangents::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 16 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::Construct(const FArguments & InArgs)
```

AST · строки 16–123

```
18 Записывает в Tangents значение InArgs._InitialTangents
19 Записывает в OnStartTangentChanged значение InArgs._OnStartTangentChanged
20 Записывает в OnStartWeightChanged значение InArgs._OnStartWeightChanged
21 Записывает в OnEndTangentChanged значение InArgs._OnEndTangentChanged
22 Записывает в OnEndWeightChanged значение InArgs._OnEndWeightChanged
23 Записывает в OnBeginSliderMovement значение InArgs._OnBeginSliderMovement
24 Записывает в OnEndSliderMovement значение InArgs._OnEndSliderMovement
26 Объявляет — constexpr float WrapSize = 120.f;
28 Объявляет — constexpr double MinTangent = -180.0f;
29 Объявляет — constexpr double MaxTangent = 180.0f;
30 Объявляет — constexpr double MinWeight = 0.0f;
31 Объявляет — constexpr double MaxWeight = 10.0f;
33 Операция — ChildSlot [ SNew(SWrapBox) .UseAllottedSize(true) .HAlign(HAlign_Center) + SWrapBox::Slot() .FillLineWhenSizeLessThan(WrapSize) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 1.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(26.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OutLabel", "Out")) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ConstructTangentNumBox(LOCTEXT("OutTangentWeightLabel", "W") , LOCTEXT("OutTangentWeightToolTip", "Out Tangent Weight") , TAttribute<double>::CreateSP(this, &SEaseCurveTangents::GetStartTangentWeight) , SNumericEntryBox<double>::FOnValueChanged::CreateSP(this, &SEaseCurveTangents::OnStartTangentWeightSpinBoxChanged) , MinWeight, MaxWeight) ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ ConstructTangentNumBox(LOCTEXT("OutTangentLabel", "T") , LOCTEXT("OutTangentToolTip", "Out Tangent") , TAttribute<double>::CreateSP(this, &SEaseCurveTangents::GetStartTangent) , SNumericEntryBox<double>::FOnValueChanged::CreateSP(this, &SEaseCurveTangents::OnStartTangentSpinBoxChanged) , MinTangent, MaxTangent) ] ] + SWrapBox::Slot() .FillLineWhenSizeLessThan(WrapSize) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 1.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(26.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("InLabel", "In")) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ConstructTangentNumBox(LOCTEXT("InTangentWeightLabel", "W") , LOCTEXT("InTangentWeightToolTip", "In Tangent Weight") , TAttribute<double>::CreateSP(this, &SEaseCurveTangents::GetEndTangentWeight) , SNumericEntryBox<double>::FOnValueChanged::CreateSP(this, &SEaseCurveTangents::OnEndTangentWeightSpinBoxChanged) , MinWeight, MaxWeight) ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ ConstructTangentNumBox(LOCTEXT("InTangentLabel", "T") , LOCTEXT("InTangentToolTip", "In Tangent") , TAttribute<double>::CreateSP(this, &SEaseCurveTangents::GetEndTangent) , SNumericEntryBox<double>::FOnValueChanged::CreateSP(this, &SEaseCurveTangents::OnEndTangentSpinBoxChanged) , MinTangent, MaxTangent) ] ] ]
```

<a id="sym-61759"></a>

## UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox(const FText & InLabel,const FText & InToolTip,const TAttribute<double> & InValue,const SNumericEntryBox<double>::FOnValueChanged & InOnValueChanged,const TOptional<double> & InMinSliderValue,const TOptional<double> & InMaxSliderValue) const
```

AST · строки 125–172

```
132 Возвращает SNew(SBox) .MaxDesiredWidth(100.f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(STextBlock) .MinDesiredWidth(8.f) .Margin(FMargin(2.f, 5.f, 2.f, 3.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InLabel) .ToolTipText(InToolTip) ] + SHorizontalBox::Slot() [ SNew(SSpinBox<double>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinSliderValue(InMinSliderValue) .MaxSliderValue(InMaxSliderValue) .Delta(0.00001f) .WheelStep(0.001f) .MinFractionalDigits(4) .MaxFractionalDigits(6) .MinDesiredWidth(70.f) .Value(InValue) .OnBeginSliderMovement(OnBeginSliderMovement) .OnEndSliderMovement(OnEndSliderMovement) .OnValueChanged_Lambda([this, InOnValueChanged](const double InNewValue) { InOnValueChanged.ExecuteIfBound(InNewValue); }) .OnValueCommitted_Lambda([InOnValueChanged](const double InNewValue, ETextCommit::Type InCommitType) { InOnValueChanged.ExecuteIfBound(InNewValue); }) ] ]
```

<a id="sym-61760"></a>

## UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox::__anon428801600102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 163 · function

```
UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox::__anon428801600102(const double InNewValue)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this, InOnValueChanged]
164 Вызывает InOnValueChanged.ExecuteIfBound(InNewValue)
```

<a id="sym-61761"></a>

## UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox::__anon428801600202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 167 · function

```
UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox::__anon428801600202(const double InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [InOnValueChanged]
168 Вызывает InOnValueChanged.ExecuteIfBound(InNewValue)
```

<a id="sym-61762"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetStartTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 174 · function

```
double UE::EaseCurveTool::SEaseCurveTangents::GetStartTangent() const
```

AST · строки 174–177

```
176 Возвращает Tangents.Start
```

<a id="sym-61763"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetStartTangentWeight

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 179 · function

```
double UE::EaseCurveTool::SEaseCurveTangents::GetStartTangentWeight() const
```

AST · строки 179–182

```
181 Возвращает Tangents.StartWeight
```

<a id="sym-61764"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetEndTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 184 · function

```
double UE::EaseCurveTool::SEaseCurveTangents::GetEndTangent() const
```

AST · строки 184–187

```
186 Возвращает Tangents.End
```

<a id="sym-61765"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetEndTangentWeight

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 189 · function

```
double UE::EaseCurveTool::SEaseCurveTangents::GetEndTangentWeight() const
```

AST · строки 189–192

```
191 Возвращает Tangents.EndWeight
```

<a id="sym-61766"></a>

## UE::EaseCurveTool::SEaseCurveTangents::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 194 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::SetTangents(const FEaseCurveTangents & InTangents)
```

Выполняет присваивание Tangents из InTangents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в Tangents значение InTangents
```

<a id="sym-61767"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 199 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentSpinBoxChanged(const double InNewValue)
```

AST · строки 199–204

```
201 Записывает в Tangents.Start значение InNewValue
203 Вызывает OnStartTangentChanged.Execute(InNewValue)
```

<a id="sym-61768"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 206 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentWeightSpinBoxChanged(const double InNewValue)
```

AST · строки 206–211

```
208 Записывает в Tangents.StartWeight значение InNewValue
210 Вызывает OnStartWeightChanged.Execute(InNewValue)
```

<a id="sym-61769"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 213 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentSpinBoxChanged(const double InNewValue)
```

AST · строки 213–218

```
215 Записывает в Tangents.End значение InNewValue
217 Вызывает OnEndTangentChanged.Execute(InNewValue)
```

<a id="sym-61770"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.cpp, строка 220 · function

```
void UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentWeightSpinBoxChanged(const double InNewValue)
```

AST · строки 220–225

```
222 Записывает в Tangents.EndWeight значение InNewValue
224 Вызывает OnEndWeightChanged.Execute(InNewValue)
```

<a id="sym-61771"></a>

## UE::EaseCurveTool::SEaseCurveTangents::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 14 · function

```
UE::EaseCurveTool::SEaseCurveTangents::SLATE_BEGIN_ARGS(SEaseCurveTangents)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-61772"></a>

## UE::EaseCurveTool::SEaseCurveTangents::SLATE_ARGUMENT

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 16 · prototype

```
UE::EaseCurveTool::SEaseCurveTangents::SLATE_ARGUMENT(FEaseCurveTangents,InitialTangents)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-61773"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetStartTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 27 · prototype

```
double UE::EaseCurveTool::SEaseCurveTangents::GetStartTangent() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61762)

<a id="sym-61774"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetStartTangentWeight

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 28 · prototype

```
double UE::EaseCurveTool::SEaseCurveTangents::GetStartTangentWeight() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61763)

<a id="sym-61775"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetEndTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 29 · prototype

```
double UE::EaseCurveTool::SEaseCurveTangents::GetEndTangent() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61764)

<a id="sym-61776"></a>

## UE::EaseCurveTool::SEaseCurveTangents::GetEndTangentWeight

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 30 · prototype

```
double UE::EaseCurveTool::SEaseCurveTangents::GetEndTangentWeight() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61765)

<a id="sym-61777"></a>

## UE::EaseCurveTool::SEaseCurveTangents::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 32 · prototype

```
void UE::EaseCurveTool::SEaseCurveTangents::SetTangents(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0062.md#sym-61766)

<a id="sym-61778"></a>

## UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurveTangents::ConstructTangentNumBox(const FText & InLabel,const FText & InToolTip,const TAttribute<double> & InValue,const SNumericEntryBox<double>::FOnValueChanged & InOnValueChanged,const TOptional<double> & InMinSliderValue,const TOptional<double> & InMaxSliderValue) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61759)

<a id="sym-61779"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 42 · prototype

```
void UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentSpinBoxChanged(const double InNewValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61767)

<a id="sym-61780"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 43 · prototype

```
void UE::EaseCurveTool::SEaseCurveTangents::OnStartTangentWeightSpinBoxChanged(const double InNewValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61768)

<a id="sym-61781"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 44 · prototype

```
void UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentSpinBoxChanged(const double InNewValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61769)

<a id="sym-61782"></a>

## UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTangents.h, строка 45 · prototype

```
void UE::EaseCurveTool::SEaseCurveTangents::OnEndTangentWeightSpinBoxChanged(const double InNewValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61770)

<a id="sym-61783"></a>

## UE::EaseCurveTool::SEaseCurveTool::Construct

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 27 · function

```
void UE::EaseCurveTool::SEaseCurveTool::Construct(const FArguments & InArgs,const TSharedRef<FEaseCurveTool> & InTool)
```

AST · строки 27–99

```
29 Записывает в ToolMode значение InArgs._ToolMode
30 Записывает в ToolOperation значение InArgs._ToolOperation
32 Записывает в WeakTool значение InTool
34 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 2.f, 0.f, 0.f) [ SNew(SEaseCurveLibraryComboBox, InTool) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 2.f) .Expose(ToolWidgetSlot) [ SNew(SVerticalBox) .Visibility_Lambda([this]() { if (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin()) { return Tool->GetPresetLibrary() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 1.f, 0.f, 0.f) [ SAssignNew(CurvePresetWidget, SEaseCurvePreset, InTool) .OnPresetChanged(this, &SEaseCurveTool::OnPresetChanged) .OnQuickPresetChanged(this, &SEaseCurveTool::OnQuickPresetChanged) .OnGetNewPresetTangents(this, &SEaseCurveTool::OnGetNewPresetTangents) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 3.f, 0.f, 0.f) .Expose(GraphEditorSlot) [ ConstructCurveEditorPanel() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 3.f, 0.f, 0.f) [ SAssignNew(CurveTangentsWidget, SEaseCurveTangents) .InitialTangents(GetTangents()) .OnStartTangentChanged(this, &SEaseCurveTool::OnStartTangentSpinBoxChanged) .OnStartWeightChanged(this, &SEaseCurveTool::OnStartTangentWeightSpinBoxChanged) .OnEndTangentChanged(this, &SEaseCurveTool::OnEndTangentSpinBoxChanged) .OnEndWeightChanged(this, &SEaseCurveTool::OnEndTangentWeightSpinBoxChanged) .OnBeginSliderMovement(this, &SEaseCurveTool::OnBeginSliderMovement) .OnEndSliderMovement(this, &SEaseCurveTool::OnEndSliderMovement) ] ] ]
93 Если (GEditor)
95   Вызывает GEditor->RegisterForUndo(this)
98 Вызывает CurvePresetWidget->SetSelectedItem(InArgs._InitialTangents)
```

<a id="sym-61784"></a>

## UE::EaseCurveTool::SEaseCurveTool::Construct::__anon92bb11fa0102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 51 · function

```
UE::EaseCurveTool::SEaseCurveTool::Construct::__anon92bb11fa0102()
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [this]
52 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
54   Возвращает Tool->GetPresetLibrary() ? EVisibility::Visible : EVisibility::Collapsed
56 Возвращает EVisibility::Collapsed
```

<a id="sym-61785"></a>

## UE::EaseCurveTool::SEaseCurveTool::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 101 · function

```
FVector2D UE::EaseCurveTool::SEaseCurveTool::ComputeDesiredSize(const float InScaleMultiplier) const
```

AST · строки 101–118

```
103 Если (ToolWidgetSlot && GraphEditorSlot)
105   Если (GetDefault<UEaseCurveToolSettings>()->IsToolVisible())
107     Вызывает ToolWidgetSlot->SetFillHeight(1.f)
108     Вызывает GraphEditorSlot->SetFillHeight(1.f)
110   Иначе
112     Вызывает ToolWidgetSlot->SetAutoHeight()
113     Вызывает GraphEditorSlot->SetAutoHeight()
117 Возвращает SCompoundWidget::ComputeDesiredSize(InScaleMultiplier)
```

<a id="sym-61786"></a>

## UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 120 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel()
```

AST · строки 120–200

```
122 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
123 Вызывает check(EaseCurveTool.IsValid())
125 Записывает в CurrentGraphSize значение GetDefault<UEaseCurveToolSettings>()->GetGraphSize()
127 Записывает в ContextMenu значение MakeShared<FEaseCurveToolContextMenu>(EaseCurveTool->GetCommandList() , FEaseCurveToolOnGraphSizeChanged::CreateLambda([this](const int32 InNewSize) { CurrentGraphSize = InNewSize; }))
133 Возвращает SNew(SBorder) .BorderImage_Lambda([this] { const bool bIsFocusedOrHovered = CurveEaseEditorWidget.IsValid() && (CurveEaseEditorWidget->HasKeyboardFocus() || CurveEaseEditorWidget->IsHovered()); const FName BrushName = bIsFocusedOrHovered ? TEXT("Editor.Border.Hover") : TEXT("Editor.Border"); return FEaseCurveStyle::Get().GetBrush(BrushName); }) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(CurveEaseEditorWidget, SEaseCurveEditor, EaseCurveTool.ToSharedRef()) .DisplayRate(this, &SEaseCurveTool::GetDisplayRate) .Operation(this, &SEaseCurveTool::GetToolOperation) .DesiredSize(this, &SEaseCurveTool::GetEditorSize) .CanEditCurve(this, &SEaseCurveTool::CanEditCurve) .ErrorMessage(this, &SEaseCurveTool::GetErrorMessage) .OnTangentsChanged(this, &SEaseCurveTool::HandleEditorTangentsChanged) .GridSnap_UObject(GetDefault<UEaseCurveToolSettings>(), &UEaseCurveToolSettings::GetGridSnap) .GridSize_UObject(GetDefault<UEaseCurveToolSettings>(), &UEaseCurveToolSettings::GetGridSize) .GetContextMenuContent(ContextMenu.ToSharedRef(), &FEaseCurveToolContextMenu::GenerateWidget) .StartText(this, &SEaseCurveTool::GetStartText) .StartTooltipText(this, &SEaseCurveTool::GetStartTooltipText) .EndText(this, &SEaseCurveTool::GetEndText) .EndTooltipText(this, &SEaseCurveTool::GetEndTooltipText) .OnKeyDown(this, &SEaseCurveTool::OnKeyDown) .OnDragStart(this, &SEaseCurveTool::OnEditorDragStart) .OnDragEnd(this, &SEaseCurveTool::OnEditorDragEnd) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.5f)) .Image(&(FCoreStyle::Get().GetWidgetStyle<FScrollBoxStyle>(TEXT("ScrollBox")).TopShadowBrush)) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.5f)) .Image(&(FCoreStyle::Get().GetWidgetStyle<FScrollBoxStyle>(TEXT("ScrollBox")).BottomShadowBrush)) ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.5f)) .Image(&(FCoreStyle::Get().GetWidgetStyle<FScrollBoxStyle>(TEXT("ScrollBox")).LeftShadowBrush)) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.5f)) .Image(&(FCoreStyle::Get().GetWidgetStyle<FScrollBoxStyle>(TEXT("ScrollBox")).RightShadowBrush)) ] ]
```

<a id="sym-61787"></a>

## UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel::__anon92bb11fa0202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 129 · function

```
UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel::__anon92bb11fa0202(const int32 InNewSize)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Записывает в CurrentGraphSize значение InNewSize
```

<a id="sym-61788"></a>

## UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel::__anon92bb11fa0302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 135 · function

```
UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel::__anon92bb11fa0302
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [this]
136 Объявляет — const bool bIsFocusedOrHovered = CurveEaseEditorWidget.IsValid() && (CurveEaseEditorWidget->HasKeyboardFocus() || CurveEaseEditorWidget->IsHovered());
138 Объявляет — const FName BrushName = bIsFocusedOrHovered ? TEXT("Editor.Border.Hover") : TEXT("Editor.Border");
139 Возвращает FEaseCurveStyle::Get().GetBrush(BrushName)
```

<a id="sym-61789"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 202 · function

```
FFrameRate UE::EaseCurveTool::SEaseCurveTool::GetDisplayRate() const
```

AST · строки 202–205

```
204 Возвращает WeakTool.IsValid() ? WeakTool.Pin()->GetDisplayRate() : FFrameRate()
```

<a id="sym-61790"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 207 · function

```
EEaseCurveToolOperation UE::EaseCurveTool::SEaseCurveTool::GetToolOperation() const
```

AST · строки 207–210

```
209 Возвращает WeakTool.IsValid() ? WeakTool.Pin()->GetToolOperation() : EEaseCurveToolOperation::InOut
```

<a id="sym-61791"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEditorSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 212 · function

```
TOptional<FVector2D> UE::EaseCurveTool::SEaseCurveTool::GetEditorSize() const
```

AST · строки 212–216

```
214 Возвращает GetDefault<UEaseCurveToolSettings>()->IsToolVisible() ? TOptional<FVector2D>() : FVector2D(CurrentGraphSize)
```

<a id="sym-61792"></a>

## UE::EaseCurveTool::SEaseCurveTool::CanEditCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 218 · function

```
bool UE::EaseCurveTool::SEaseCurveTool::CanEditCurve() const
```

AST · строки 218–227

```
220 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
222   Объявляет — const EEaseCurveToolError SelectionError = Tool->GetSelectionError();
223   Возвращает SelectionError == EEaseCurveToolError::None || SelectionError == EEaseCurveToolError::NoWeightedBrokenCubicTangents
226 Возвращает false
```

<a id="sym-61793"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetErrorMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 229 · function

```
TOptional<FText> UE::EaseCurveTool::SEaseCurveTool::GetErrorMessage() const
```

AST · строки 229–236

```
231 Если (const TSharedPtr<FEaseCurveTool> Tool = WeakTool.Pin())
233   Возвращает Tool->GetSelectionErrorText()
235 Возвращает TOptional<FText>()
```

<a id="sym-61794"></a>

## UE::EaseCurveTool::SEaseCurveTool::HandleLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 238 · function

```
void UE::EaseCurveTool::SEaseCurveTool::HandleLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InWeakLibrary)
```

AST · строки 238–241

```
239 Пустое тело функции.
```

<a id="sym-61795"></a>

## UE::EaseCurveTool::SEaseCurveTool::HandleEditorTangentsChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 243 · function

```
void UE::EaseCurveTool::SEaseCurveTool::HandleEditorTangentsChanged(const FEaseCurveTangents & InTangents) const
```

AST · строки 243–246

```
245 Вызывает SetTangents(InTangents, ToolOperation.Get(), true, true, true)
```

<a id="sym-61796"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEditorDragStart

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 248 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnEditorDragStart() const
```

AST · строки 248–257

```
250 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
251 Если (!EaseCurveTool.IsValid())
253   Завершает вызов без значения
256 Вызывает EaseCurveTool->BeginTransaction(LOCTEXT("EditorDragStartLabel", "Ease Curve Graph Drag"))
```

<a id="sym-61797"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEditorDragEnd

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 259 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnEditorDragEnd() const
```

AST · строки 259–273

```
261 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
262 Если (!EaseCurveTool.IsValid())
264   Завершает вызов без значения
267 Вызывает EaseCurveTool->EndTransaction()
269 Если (!EaseCurveTool->HasCachedKeysToEase())
271   Вызывает ResetTangentsAndNotify()
```

<a id="sym-61798"></a>

## UE::EaseCurveTool::SEaseCurveTool::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 275 · function

```
void UE::EaseCurveTool::SEaseCurveTool::SetTangents(const FEaseCurveTangents & InTangents,EEaseCurveToolOperation InOperation,const bool bInSetEaseCurve,const bool bInBroadcastUpdate,const bool bInSetSequencerTangents) const
```

AST · строки 275–301

```
278 Если (CurvePresetWidget.IsValid() && !CurvePresetWidget->SetSelectedItem(InTangents))
280   Вызывает CurvePresetWidget->ClearSelection()
283 Если (CurveTangentsWidget.IsValid())
285   Вызывает CurveTangentsWidget->SetTangents(InTangents)
289 Если (bInSetEaseCurve)
291   Если (const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin())
293     Вызывает EaseCurveTool->SetEaseCurveTangents(InTangents, InOperation, bInBroadcastUpdate, bInSetSequencerTangents)
297 Если (GetDefault<UEaseCurveToolSettings>()->GetAutoZoomToFit())
299   Вызывает ZoomToFit()
```

<a id="sym-61799"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 303 · function

```
FEaseCurveTangents UE::EaseCurveTool::SEaseCurveTool::GetTangents() const
```

AST · строки 303–310

```
305 Если (const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin())
307   Возвращает EaseCurveTool->GetEaseCurveTangents()
309 Возвращает FEaseCurveTangents()
```

<a id="sym-61800"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnStartTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 312 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnStartTangentSpinBoxChanged(const double InNewValue) const
```

AST · строки 312–323

```
314 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
315 Если (!EaseCurveTool.IsValid())
317   Завершает вызов без значения
320 Объявляет — FEaseCurveTangents NewTangents = EaseCurveTool->GetEaseCurveTangents();
321 Записывает в NewTangents.Start значение InNewValue
322 Вызывает SetTangents(NewTangents, ToolOperation.Get(), true, true, true)
```

<a id="sym-61801"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnStartTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 325 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnStartTangentWeightSpinBoxChanged(const double InNewValue) const
```

AST · строки 325–336

```
327 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
328 Если (!EaseCurveTool.IsValid())
330   Завершает вызов без значения
333 Объявляет — FEaseCurveTangents NewTangents = EaseCurveTool->GetEaseCurveTangents();
334 Записывает в NewTangents.StartWeight значение InNewValue
335 Вызывает SetTangents(NewTangents, ToolOperation.Get(), true, true, true)
```

<a id="sym-61802"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 338 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndTangentSpinBoxChanged(const double InNewValue) const
```

AST · строки 338–349

```
340 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
341 Если (!EaseCurveTool.IsValid())
343   Завершает вызов без значения
346 Объявляет — FEaseCurveTangents NewTangents = EaseCurveTool->GetEaseCurveTangents();
347 Записывает в NewTangents.End значение InNewValue
348 Вызывает SetTangents(NewTangents, ToolOperation.Get(), true, true, true)
```

<a id="sym-61803"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 351 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndTangentWeightSpinBoxChanged(const double InNewValue) const
```

AST · строки 351–362

```
353 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
354 Если (!EaseCurveTool.IsValid())
356   Завершает вызов без значения
359 Объявляет — FEaseCurveTangents NewTangents = EaseCurveTool->GetEaseCurveTangents();
360 Записывает в NewTangents.EndWeight значение InNewValue
361 Вызывает SetTangents(NewTangents, ToolOperation.Get(), true, true, true)
```

<a id="sym-61804"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnBeginSliderMovement

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 364 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnBeginSliderMovement()
```

AST · строки 364–373

```
366 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
367 Если (!EaseCurveTool.IsValid())
369   Завершает вызов без значения
372 Вызывает EaseCurveTool->BeginTransaction(LOCTEXT("SliderDragStartLabel", "Ease Curve Slider Drag"))
```

<a id="sym-61805"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndSliderMovement

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 375 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndSliderMovement(const double InNewValue)
```

AST · строки 375–384

```
377 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
378 Если (!EaseCurveTool.IsValid())
380   Завершает вызов без значения
383 Вызывает EaseCurveTool->EndTransaction()
```

<a id="sym-61806"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 386 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

AST · строки 386–408

```
388 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
389 Если (!EaseCurveTool.IsValid())
391   Завершает вызов без значения
394 Если (!EaseCurveTool->HasCachedKeysToEase())
396   Вызывает ResetTangentsAndNotify()
397   Завершает вызов без значения
400 Если (InPreset.IsValid())
402   Вызывает SetTangents(InPreset->Tangents, ToolOperation.Get(), true, true, true)
404   Вызывает EaseCurveTool->RecordPresetAnalytics(InPreset, TEXT("WithGraphEditor"))
407 Вызывает FSlateApplication::Get().SetAllUserFocus(CurveEaseEditorWidget)
```

<a id="sym-61807"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnQuickPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 410 · function

```
void UE::EaseCurveTool::SEaseCurveTool::OnQuickPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

AST · строки 410–413

```
412 Вызывает FSlateApplication::Get().SetAllUserFocus(CurveEaseEditorWidget)
```

<a id="sym-61808"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnGetNewPresetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 415 · function

```
bool UE::EaseCurveTool::SEaseCurveTool::OnGetNewPresetTangents(FEaseCurveTangents & OutTangents) const
```

AST · строки 415–425

```
417 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
418 Если (!EaseCurveTool.IsValid())
420   Возвращает false
423 Записывает в OutTangents значение EaseCurveTool->GetEaseCurveTangents()
424 Возвращает true
```

<a id="sym-61809"></a>

## UE::EaseCurveTool::SEaseCurveTool::UndoAction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 427 · function

```
void UE::EaseCurveTool::SEaseCurveTool::UndoAction()
```

AST · строки 427–433

```
429 Если (GEditor)
431   Вызывает GEditor->UndoTransaction()
```

<a id="sym-61810"></a>

## UE::EaseCurveTool::SEaseCurveTool::RedoAction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 435 · function

```
void UE::EaseCurveTool::SEaseCurveTool::RedoAction()
```

AST · строки 435–441

```
437 Если (GEditor)
439   Вызывает GEditor->RedoTransaction()
```

<a id="sym-61811"></a>

## UE::EaseCurveTool::SEaseCurveTool::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 443 · function

```
void UE::EaseCurveTool::SEaseCurveTool::ZoomToFit() const
```

AST · строки 443–449

```
445 Если (CurveEaseEditorWidget.IsValid())
447   Вызывает CurveEaseEditorWidget->ZoomToFit()
```

<a id="sym-61812"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetSelectedKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 451 · function

```
FKeyHandle UE::EaseCurveTool::SEaseCurveTool::GetSelectedKeyHandle() const
```

AST · строки 451–458

```
453 Если (CurveEaseEditorWidget.IsValid())
455   Возвращает CurveEaseEditorWidget->GetSelectedKeyHandle()
457 Возвращает FKeyHandle::Invalid()
```

<a id="sym-61813"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnKeyDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 460 · function

```
FReply UE::EaseCurveTool::SEaseCurveTool::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 460–475

```
462 Объявляет — const TSharedPtr<FEaseCurveTool> EaseCurveTool = WeakTool.Pin();
463 Если (!EaseCurveTool.IsValid())
465   Возвращает FReply::Unhandled()
468 Объявляет — const TSharedPtr<FUICommandList> CommandList = EaseCurveTool->GetCommandList();
469 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
471   Возвращает FReply::Handled()
474 Возвращает FReply::Unhandled()
```

<a id="sym-61814"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetStartText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 477 · function

```
FText UE::EaseCurveTool::SEaseCurveTool::GetStartText() const
```

AST · строки 477–482

```
479 Возвращает (ToolMode.Get(EEaseCurveToolMode::DualKeyEdit) == EEaseCurveToolMode::DualKeyEdit) ? LOCTEXT("StartText", "Leave") : LOCTEXT("ArriveText", "Arrive")
```

<a id="sym-61815"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetStartTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 484 · function

```
FText UE::EaseCurveTool::SEaseCurveTool::GetStartTooltipText() const
```

AST · строки 484–489

```
486 Возвращает (ToolMode.Get(EEaseCurveToolMode::DualKeyEdit) == EEaseCurveToolMode::DualKeyEdit) ? LOCTEXT("StartTooltipText", "Start: The selected key's leave tangent") : LOCTEXT("ArriveTooltipText", "Arrive")
```

<a id="sym-61816"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEndText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 491 · function

```
FText UE::EaseCurveTool::SEaseCurveTool::GetEndText() const
```

AST · строки 491–496

```
493 Возвращает (ToolMode.Get(EEaseCurveToolMode::DualKeyEdit) == EEaseCurveToolMode::DualKeyEdit) ? LOCTEXT("EndText", "Arrive") : LOCTEXT("LeaveText", "Leave")
```

<a id="sym-61817"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEndTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 498 · function

```
FText UE::EaseCurveTool::SEaseCurveTool::GetEndTooltipText() const
```

AST · строки 498–503

```
500 Возвращает (ToolMode.Get(EEaseCurveToolMode::DualKeyEdit) == EEaseCurveToolMode::DualKeyEdit) ? LOCTEXT("EndTooltipText", "End: The next key's arrive tangent") : LOCTEXT("LeaveTooltipText", "Leave")
```

<a id="sym-61818"></a>

## UE::EaseCurveTool::SEaseCurveTool::ResetTangentsAndNotify

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.cpp, строка 505 · function

```
void UE::EaseCurveTool::SEaseCurveTool::ResetTangentsAndNotify() const
```

AST · строки 505–512

```
507 Вызывает CurvePresetWidget->ClearSelection()
509 Вызывает SetTangents(FEaseCurveTangents(), EEaseCurveToolOperation::InOut, true, true, false)
511 Вызывает FEaseCurveTool::ShowNotificationMessage(LOCTEXT("EqualValueKeys", "No different key values!"))
```

<a id="sym-61819"></a>

## UE::EaseCurveTool::SEaseCurveTool::SLATE_BEGIN_ARGS

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 29 · function

```
UE::EaseCurveTool::SEaseCurveTool::SLATE_BEGIN_ARGS(SEaseCurveTool)
```

AST · строки 29–32

```
30 Инициализирует — : _ToolMode(EEaseCurveToolMode::DualKeyEdit) , _ToolOperation(EEaseCurveToolOperation::InOut)
32 Пустое тело функции.
```

<a id="sym-61820"></a>

## UE::EaseCurveTool::SEaseCurveTool::SLATE_ATTRIBUTE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 33 · prototype

```
UE::EaseCurveTool::SEaseCurveTool::SLATE_ATTRIBUTE(EEaseCurveToolMode,ToolMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-61821"></a>

## UE::EaseCurveTool::SEaseCurveTool::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 40 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::SetTangents(const FEaseCurveTangents & InTangents,EEaseCurveToolOperation InOperation,const bool bInSetEaseCurve,const bool bInBroadcastUpdate,const bool bInSetSequencerTangents) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61798)

<a id="sym-61822"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 43 · prototype

```
FEaseCurveTangents UE::EaseCurveTool::SEaseCurveTool::GetTangents() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61799)

<a id="sym-61823"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetSelectedKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 45 · prototype

```
FKeyHandle UE::EaseCurveTool::SEaseCurveTool::GetSelectedKeyHandle() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61812)

<a id="sym-61824"></a>

## UE::EaseCurveTool::SEaseCurveTool::ZoomToFit

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 47 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::ZoomToFit() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61811)

<a id="sym-61825"></a>

## UE::EaseCurveTool::SEaseCurveTool::ResetTangentsAndNotify

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 49 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::ResetTangentsAndNotify() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61818)

<a id="sym-61826"></a>

## UE::EaseCurveTool::SEaseCurveTool::ComputeDesiredSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 53 · prototype

```
FVector2D UE::EaseCurveTool::SEaseCurveTool::ComputeDesiredSize(const float InScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61785)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-61827"></a>

## UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::SEaseCurveTool::ConstructCurveEditorPanel()
```

[Разбор связанной реализации](symbols-0062.md#sym-61786)

<a id="sym-61828"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetDisplayRate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 58 · prototype

```
FFrameRate UE::EaseCurveTool::SEaseCurveTool::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61789)

<a id="sym-61829"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetToolOperation

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 59 · prototype

```
EEaseCurveToolOperation UE::EaseCurveTool::SEaseCurveTool::GetToolOperation() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61790)

<a id="sym-61830"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEditorSize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 60 · prototype

```
TOptional<FVector2D> UE::EaseCurveTool::SEaseCurveTool::GetEditorSize() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61791)

<a id="sym-61831"></a>

## UE::EaseCurveTool::SEaseCurveTool::CanEditCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 62 · prototype

```
bool UE::EaseCurveTool::SEaseCurveTool::CanEditCurve() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61792)

<a id="sym-61832"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetErrorMessage

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 63 · prototype

```
TOptional<FText> UE::EaseCurveTool::SEaseCurveTool::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61793)

<a id="sym-61833"></a>

## UE::EaseCurveTool::SEaseCurveTool::HandleLibraryChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 65 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::HandleLibraryChanged(const TWeakObjectPtr<UEaseCurveLibrary> InWeakLibrary)
```

[Разбор связанной реализации](symbols-0062.md#sym-61794)

<a id="sym-61834"></a>

## UE::EaseCurveTool::SEaseCurveTool::HandleEditorTangentsChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 67 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::HandleEditorTangentsChanged(const FEaseCurveTangents & InTangents) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61795)

<a id="sym-61835"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnStartTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 69 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnStartTangentSpinBoxChanged(const double InNewValue) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61800)

<a id="sym-61836"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnStartTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 70 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnStartTangentWeightSpinBoxChanged(const double InNewValue) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61801)

<a id="sym-61837"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndTangentSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 71 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndTangentSpinBoxChanged(const double InNewValue) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61802)

<a id="sym-61838"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndTangentWeightSpinBoxChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 72 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndTangentWeightSpinBoxChanged(const double InNewValue) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61803)

<a id="sym-61839"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnBeginSliderMovement

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 73 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0062.md#sym-61804)

<a id="sym-61840"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEndSliderMovement

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 74 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnEndSliderMovement(const double InNewValue)
```

[Разбор связанной реализации](symbols-0062.md#sym-61805)

<a id="sym-61841"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 76 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61806)

<a id="sym-61842"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnQuickPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 77 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnQuickPresetChanged(const TSharedPtr<FEaseCurvePreset> & InPreset) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61807)

<a id="sym-61843"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnGetNewPresetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 78 · prototype

```
bool UE::EaseCurveTool::SEaseCurveTool::OnGetNewPresetTangents(FEaseCurveTangents & OutTangents) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61808)

<a id="sym-61844"></a>

## UE::EaseCurveTool::SEaseCurveTool::UndoAction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 80 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::UndoAction()
```

[Разбор связанной реализации](symbols-0062.md#sym-61809)

<a id="sym-61845"></a>

## UE::EaseCurveTool::SEaseCurveTool::RedoAction

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 81 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::RedoAction()
```

[Разбор связанной реализации](symbols-0062.md#sym-61810)

<a id="sym-61846"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEditorDragStart

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 83 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnEditorDragStart() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61796)

<a id="sym-61847"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnEditorDragEnd

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 84 · prototype

```
void UE::EaseCurveTool::SEaseCurveTool::OnEditorDragEnd() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61797)

<a id="sym-61848"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetStartText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 86 · prototype

```
FText UE::EaseCurveTool::SEaseCurveTool::GetStartText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61814)

<a id="sym-61849"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetStartTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 87 · prototype

```
FText UE::EaseCurveTool::SEaseCurveTool::GetStartTooltipText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61815)

<a id="sym-61850"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEndText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 88 · prototype

```
FText UE::EaseCurveTool::SEaseCurveTool::GetEndText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61816)

<a id="sym-61851"></a>

## UE::EaseCurveTool::SEaseCurveTool::GetEndTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 89 · prototype

```
FText UE::EaseCurveTool::SEaseCurveTool::GetEndTooltipText() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61817)

<a id="sym-61852"></a>

## UE::EaseCurveTool::SEaseCurveTool::OnKeyDown

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/Widgets/SEaseCurveTool.h, строка 92 · prototype

```
FReply UE::EaseCurveTool::SEaseCurveTool::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61813)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-61853"></a>

## UEaseCurveLibrary::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 18 · prototype

```
UEaseCurveLibrary::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPresetChangedDelegate,const FEaseCurvePreset &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetChangedDelegate,const FEaseCurvePreset &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-61854"></a>

## UEaseCurveLibrary::GetDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 25 · prototype

```
TArray<FEaseCurvePreset> UEaseCurveLibrary::GetDefaultPresets()
```

[Разбор связанной реализации](symbols-0061.md#sym-60845)

Комментарий исходника

```
Mainly used to compare clicked presets names for engine analytics, thus returns static category
and preset names of the default presets instead of looking on disk for the actual default names.
```

<a id="sym-61855"></a>

## UEaseCurveLibrary::OnPresetChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 27 · function

```
FSimpleMulticastDelegate & UEaseCurveLibrary::OnPresetChanged()
```

Границы Ctags · строки 27–27

```
27 Возвращает PresetChangedDelegate
```

<a id="sym-61856"></a>

## UEaseCurveLibrary::DoesPresetExist

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 29 · prototype

```
bool UEaseCurveLibrary::DoesPresetExist(const FEaseCurvePresetHandle & InPresetHandle) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60847)

<a id="sym-61857"></a>

## UEaseCurveLibrary::GetPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 31 · prototype

```
const TArray<FEaseCurvePreset> & UEaseCurveLibrary::GetPresets() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60849)

<a id="sym-61858"></a>

## UEaseCurveLibrary::GetCategories

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 33 · prototype

```
TArray<FText> UEaseCurveLibrary::GetCategories() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60850)

<a id="sym-61859"></a>

## UEaseCurveLibrary::GetCategoryPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 35 · prototype

```
TArray<FEaseCurvePreset> UEaseCurveLibrary::GetCategoryPresets(const FText & InCategory) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60852)

<a id="sym-61860"></a>

## UEaseCurveLibrary::AddPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 37 · prototype

```
bool UEaseCurveLibrary::AddPreset(const FEaseCurvePreset & InPreset)
```

[Разбор связанной реализации](symbols-0061.md#sym-60853)

<a id="sym-61861"></a>

## UEaseCurveLibrary::AddPresetToNewCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 38 · prototype

```
bool UEaseCurveLibrary::AddPresetToNewCategory(const FText & InName,const FEaseCurveTangents & InTangents,FEaseCurvePreset & OutNewPreset)
```

[Разбор связанной реализации](symbols-0061.md#sym-60854)

<a id="sym-61862"></a>

## UEaseCurveLibrary::RemovePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 40 · prototype

```
bool UEaseCurveLibrary::RemovePreset(const FEaseCurvePresetHandle & InPresetHandle)
```

[Разбор связанной реализации](symbols-0061.md#sym-60855)

<a id="sym-61863"></a>

## UEaseCurveLibrary::ChangePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 42 · prototype

```
bool UEaseCurveLibrary::ChangePresetCategory(const FEaseCurvePreset & InPreset,const FText & InNewCategory)
```

[Разбор связанной реализации](symbols-0061.md#sym-60857)

<a id="sym-61864"></a>

## UEaseCurveLibrary::FindPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 44 · prototype

```
bool UEaseCurveLibrary::FindPreset(const FEaseCurvePresetHandle & InPresetHandle,FEaseCurvePreset & OutPreset)
```

[Разбор связанной реализации](symbols-0061.md#sym-60860)

<a id="sym-61865"></a>

## UEaseCurveLibrary::FindPresetByTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 45 · prototype

```
bool UEaseCurveLibrary::FindPresetByTangents(const FEaseCurveTangents & InTangents,FEaseCurvePreset & OutPreset,const double InErrorTolerance=0.01)
```

[Разбор связанной реализации](symbols-0061.md#sym-60862)

<a id="sym-61866"></a>

## UEaseCurveLibrary::DoesPresetCategoryExist

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 48 · prototype

```
bool UEaseCurveLibrary::DoesPresetCategoryExist(const FText & InCategory) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60864)

<a id="sym-61867"></a>

## UEaseCurveLibrary::RenamePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 49 · prototype

```
bool UEaseCurveLibrary::RenamePresetCategory(const FText & InCategory,const FText & InNewCategory)
```

[Разбор связанной реализации](symbols-0061.md#sym-60867)

<a id="sym-61868"></a>

## UEaseCurveLibrary::RemovePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 50 · prototype

```
bool UEaseCurveLibrary::RemovePresetCategory(const FText & InCategory)
```

[Разбор связанной реализации](symbols-0061.md#sym-60870)

<a id="sym-61869"></a>

## UEaseCurveLibrary::RenamePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 52 · prototype

```
bool UEaseCurveLibrary::RenamePreset(const FEaseCurvePresetHandle & InPresetHandle,const FText & InNewPresetName)
```

[Разбор связанной реализации](symbols-0061.md#sym-60873)

<a id="sym-61870"></a>

## UEaseCurveLibrary::SetToDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 54 · prototype

```
void UEaseCurveLibrary::SetToDefaultPresets()
```

[Разбор связанной реализации](symbols-0061.md#sym-60875)

<a id="sym-61871"></a>

## UEaseCurveLibrary::GenerateNewEmptyCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 56 · prototype

```
FText UEaseCurveLibrary::GenerateNewEmptyCategory()
```

[Разбор связанной реализации](symbols-0061.md#sym-60869)

<a id="sym-61872"></a>

## UEaseCurveLibrary::Sort

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveLibrary.h, строка 58 · prototype

```
void UEaseCurveLibrary::Sort()
```

[Разбор связанной реализации](symbols-0061.md#sym-60876)

<a id="sym-61873"></a>

## UEaseCurveSerializer::PromptUserForFilePath

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 25 · prototype

```
bool UEaseCurveSerializer::PromptUserForFilePath(FString & OutFilePath,const bool bInImport)
```

[Разбор связанной реализации](symbols-0061.md#sym-60910)

<a id="sym-61874"></a>

## UEaseCurveSerializer::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 28 · prototype

```
UE_API FText UEaseCurveSerializer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60911)

Комментарий исходника

```
The display name text to show for menu entries
```

<a id="sym-61875"></a>

## UEaseCurveSerializer::GetDisplayTooltip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 31 · prototype

```
UE_API FText UEaseCurveSerializer::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60912)

Комментарий исходника

```
The display tooltip text to show for menu entries
```

<a id="sym-61876"></a>

## UEaseCurveSerializer::IsFileExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 34 · prototype

```
UE_API bool UEaseCurveSerializer::IsFileExport() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60913)

Комментарий исходника

```
@return True if the export operation should prompt for a file location
```

<a id="sym-61877"></a>

## UEaseCurveSerializer::SupportsExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 37 · prototype

```
UE_API bool UEaseCurveSerializer::SupportsExport() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60914)

Комментарий исходника

```
@return True if this serializer supports export of ease curve presets
```

<a id="sym-61878"></a>

## UEaseCurveSerializer::Export

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 48 · prototype

```
UE_API bool UEaseCurveSerializer::Export(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

[Разбор связанной реализации](symbols-0061.md#sym-60915)

Комментарий исходника

```
Exports an Ease Curve Library asset to an external file.
Override to implement custom export logic (for a specific file type for example)

@param InFilePath The path to the file where the library will be exported
@param InWeakLibraries The Ease Curve Library assets to export

@return True if the export operation was successful, false otherwise
```

<a id="sym-61879"></a>

## UEaseCurveSerializer::IsFileImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 51 · prototype

```
UE_API bool UEaseCurveSerializer::IsFileImport() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60916)

Комментарий исходника

```
@return True if the import operation should prompt for a file location
```

<a id="sym-61880"></a>

## UEaseCurveSerializer::SupportsImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 54 · prototype

```
UE_API bool UEaseCurveSerializer::SupportsImport() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60917)

Комментарий исходника

```
@return True if this serializer supports import of ease curve presets
```

<a id="sym-61881"></a>

## UEaseCurveSerializer::Import

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Public/EaseCurveSerializer.h, строка 65 · prototype

```
UE_API bool UEaseCurveSerializer::Import(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

[Разбор связанной реализации](symbols-0061.md#sym-60918)

Комментарий исходника

```
Imports an Ease Curve Library asset from an external file.
Override to implement custom import logic (for a specific file type for example)

@param InFilePath The path to the file where the library will be exported
@param InWeakLibraries The Ease Curve Library assets to import

@return True if the import operation was successful, false otherwise
```

<a id="sym-61882"></a>

## RewindDebugger::FAnimCurvesTrack::FAnimCurvesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 19 · function

```
RewindDebugger::FAnimCurvesTrack::FAnimCurvesTrack(uint64 InObjectId)
```

AST · строки 19–24

```
19 Инициализирует — : ObjectId(InObjectId)
21 Записывает в ChildPlaceholder значение MakeShared<FRewindDebuggerPlaceholderTrack>( "Child", LOCTEXT("No Curves", "No Curves to Display"))
22 Вызывает SetIsExpanded(false)
23 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
```

<a id="sym-61883"></a>

## RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 26 · function

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal()
```

AST · строки 26–32

```
28 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
29 Возвращает SNew(SAnimationCurvesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); })
```

<a id="sym-61884"></a>

## RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal::__anon81a866420102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 30 · function

```
RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal::__anon81a866420102
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [RewindDebugger]
30 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-61885"></a>

## RewindDebugger::FAnimCurvesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 34 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FAnimCurvesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 34–42

```
36 Если (Children.Num() == 0)
38   Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(&ChildPlaceholder), 1)
41 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-61886"></a>

## RewindDebugger::FAnimCurvesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 44 · function

```
bool RewindDebugger::FAnimCurvesTrack::UpdateInternal()
```

AST · строки 44–114

```
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimCurvesTrack::UpdateInternal)
47 Если (!GetIsExpanded())
49   Возвращает false
52 Объявляет — TArray<uint32> UniqueTrackIds;
54 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
55 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
56 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
57 Если (AnimationProvider == nullptr)
59   Возвращает false
62 Объявляет — bool bChanged = false;
65 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
66 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
67 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
71 Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
72 Вызывает UniqueTrackIds.SetNum(0, EAllowShrinking::No)
74 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [&UniqueTrackIds,AnimationProvider, StartTime, EndTime](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime, AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&UniqueTrackIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueTrackIds.AddUnique(InCurve.Id); }); } return TraceServices::EEventEnumerate::Continue; }); })
91 Вызывает UniqueTrackIds.StableSort()
93 Объявляет — const int32 CurveCount = UniqueTrackIds.Num();
95 Если (Children.Num() != UniqueTrackIds.Num())
96   Записывает в bChanged значение true
98 Вызывает Children.SetNum(CurveCount)
99 Цикл — for (int i = 0; i < CurveCount; i++)
101   Если (!Children[i].IsValid() || Children[i].Get()->GetCurveId() != UniqueTrackIds[i])
103     Записывает в Children[i] значение MakeShared<FAnimCurveTrack>(ObjectId, UniqueTrackIds[i])
104     Записывает в bChanged значение true
107   Если (Children[i]->Update())
109     Записывает в bChanged значение true
113 Возвращает bChanged
```

<a id="sym-61887"></a>

## RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 75 · function

```
RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 75–88

```
74 Захват лямбды — [&UniqueTrackIds,AnimationProvider, StartTime, EndTime]
77 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime, AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&UniqueTrackIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueTrackIds.AddUnique(InCurve.Id); }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61888"></a>

## RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202::__anon81a866420302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 78 · function

```
RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202::__anon81a866420302(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [&UniqueTrackIds, StartTime, EndTime, AnimationProvider]
79 Если (InEndTime > StartTime && InStartTime < EndTime)
81   Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&UniqueTrackIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueTrackIds.AddUnique(InCurve.Id); })
86 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61889"></a>

## RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202::__anon81a866420302::__anon81a866420402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 82 · function

```
RewindDebugger::FAnimCurvesTrack::UpdateInternal::__anon81a866420202::__anon81a866420302::__anon81a866420402(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&UniqueTrackIds]
83 Вызывает UniqueTrackIds.AddUnique(InCurve.Id)
```

<a id="sym-61890"></a>

## RewindDebugger::FAnimCurveTrack::FAnimCurveTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 117 · function

```
RewindDebugger::FAnimCurveTrack::FAnimCurveTrack(uint64 InObjectId,uint32 InCurveId)
```

AST · строки 117–122

```
117 Инициализирует — : CurveId(InCurveId), ObjectId(InObjectId)
121 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
```

<a id="sym-61891"></a>

## RewindDebugger::FAnimCurveTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 124 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FAnimCurveTrack::GetCurveData() const
```

AST · строки 124–134

```
126 Если (!CurveData.IsValid())
128   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
131 Операция — CurvesUpdateRequested++
133 Возвращает CurveData
```

<a id="sym-61892"></a>

## RewindDebugger::FAnimCurveTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 136 · function

```
bool RewindDebugger::FAnimCurveTrack::UpdateInternal()
```

AST · строки 136–157

```
138 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
139 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
140 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
142 Если (CurvesUpdateRequested > 10 && AnimationProvider)
144   Записывает в CurvesUpdateRequested значение 0
145   Вызывает UpdateCurvePointsInternal()
148 Объявляет — bool bChanged = false;
149 Если (CurveName.IsEmpty() && AnimationProvider)
151   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
152   Записывает в CurveName значение FText::FromString(AnimationProvider->GetName(CurveId))
153   Записывает в bChanged значение true
156 Возвращает bChanged
```

<a id="sym-61893"></a>

## RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 159 · function

```
void RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal()
```

AST · строки 159–199

```
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimCurveTrack::UpdateCurvePointsInternal)
163 Объявляет — auto& CurvePoints = CurveData->Points;
164 Вызывает CurvePoints.SetNum(0, EAllowShrinking::No)
166 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
167 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
168 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
169 Если (AnimationProvider == nullptr)
171   Завершает вызов без значения
175 Объявляет — const TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
176 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
177 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
179 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
180 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, AnimationProvider, StartTime, EndTime, AnalysisSession, &CurvePoints](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { double Time = InMessage.RecordingTime; AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } }); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-61894"></a>

## RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 181 · function

```
RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 181–198

```
180 Захват лямбды — [this, AnimationProvider, StartTime, EndTime, AnalysisSession, &CurvePoints]
183 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { double Time = InMessage.RecordingTime; AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61895"></a>

## RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502::__anon81a866420602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 184 · function

```
RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502::__anon81a866420602(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 184–197

```
183 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints]
185 Если (InEndTime > StartTime && InStartTime < EndTime)
187   Объявляет — double Time = InMessage.RecordingTime;
188   Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } })
196 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61896"></a>

## RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502::__anon81a866420602::__anon81a866420702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 189 · function

```
RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal::__anon81a866420502::__anon81a866420602::__anon81a866420702(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 189–194

```
188 Захват лямбды — [this, Time, &CurvePoints]
190 Если (InCurve.Id == CurveId)
192   Вызывает CurvePoints.Add({Time,InCurve.Value})
```

<a id="sym-61897"></a>

## RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 201 · function

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal()
```

AST · строки 201–208

```
203 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
204 Объявляет — TSharedPtr<SAnimationCurvesView> AnimationCurvesView = SNew(SAnimationCurvesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
206 Вызывает AnimationCurvesView->SetCurveFilter(CurveId)
207 Возвращает AnimationCurvesView
```

<a id="sym-61898"></a>

## RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal::__anon81a866420802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 205 · function

```
RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal::__anon81a866420802
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [RewindDebugger]
205 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-61899"></a>

## RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 210 · function

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal()
```

AST · строки 210–220

```
212 Объявляет — FLinearColor CurveColor(0.5,0.5,0.5);
214 Возвращает SNew(SCurveTimelineView) .TrackName(GetDisplayNameInternal()) .CurveColor(CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(false) .CurveData_Raw(this, &FAnimCurveTrack::GetCurveData)
```

<a id="sym-61900"></a>

## RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal::__anon81a866420902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 217 · function

```
RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal::__anon81a866420902()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-61901"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 224 · function

```
FName RewindDebugger::FAnimationCurvesTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 224–227

```
226 Возвращает USkeletalMeshComponent::StaticClass()->GetFName()
```

<a id="sym-61902"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 229 · function

```
FName RewindDebugger::FAnimationCurvesTrackCreator::GetNameInternal() const
```

AST · строки 229–232

```
231 Возвращает AnimationCurvesName
```

<a id="sym-61903"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 234 · function

```
void RewindDebugger::FAnimationCurvesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 234–237

```
236 Вызывает Types.Add({AnimationCurvesName, LOCTEXT("Curves", "Curves")})
```

<a id="sym-61904"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 239 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FAnimationCurvesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 239–242

```
241 Возвращает MakeShared<RewindDebugger::FAnimCurvesTrack>(InObjectId.GetMainId())
```

<a id="sym-61905"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 244 · function

```
bool RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 244–258

```
246 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
248 Объявляет — bool bHasData = false;
249 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
251   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
252   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { bHasData = bInHasCurves; })
257 Возвращает bHasData
```

<a id="sym-61906"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal::__anon81a866420a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.cpp, строка 253 · function

```
RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal::__anon81a866420a02(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&bHasData]
254 Записывает в bHasData значение bInHasCurves
```

<a id="sym-61907"></a>

## RewindDebugger::FAnimCurveTrack::FAnimCurveTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 20 · prototype

```
RewindDebugger::FAnimCurveTrack::FAnimCurveTrack(uint64 InObjectId,uint32 InCurveId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61890)

<a id="sym-61908"></a>

## RewindDebugger::FAnimCurveTrack::GetCurveId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 22 · function

```
uint32 RewindDebugger::FAnimCurveTrack::GetCurveId()
```

AST · строки 22–22

```
22 Возвращает CurveId
```

<a id="sym-61909"></a>

## RewindDebugger::FAnimCurveTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 25 · prototype

```
bool RewindDebugger::FAnimCurveTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61892)

<a id="sym-61910"></a>

## RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 26 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurveTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61897)

<a id="sym-61911"></a>

## RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 27 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurveTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61899)

<a id="sym-61912"></a>

## RewindDebugger::FAnimCurveTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 28 · function

```
FSlateIcon RewindDebugger::FAnimCurveTrack::GetIconInternal()
```

AST · строки 28–28

```
28 Возвращает Icon
```

<a id="sym-61913"></a>

## RewindDebugger::FAnimCurveTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 29 · function

```
FName RewindDebugger::FAnimCurveTrack::GetNameInternal() const
```

AST · строки 29–29

```
29 Возвращает "AnimationCurve"
```

<a id="sym-61914"></a>

## RewindDebugger::FAnimCurveTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 30 · function

```
FText RewindDebugger::FAnimCurveTrack::GetDisplayNameInternal() const
```

AST · строки 30–30

```
30 Возвращает CurveName
```

<a id="sym-61915"></a>

## RewindDebugger::FAnimCurveTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 31 · function

```
uint64 RewindDebugger::FAnimCurveTrack::GetObjectIdInternal() const
```

AST · строки 31–31

```
31 Возвращает ObjectId
```

<a id="sym-61916"></a>

## RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 32 · prototype

```
void RewindDebugger::FAnimCurveTrack::UpdateCurvePointsInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61893)

<a id="sym-61917"></a>

## RewindDebugger::FAnimCurveTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 34 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FAnimCurveTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61891)

<a id="sym-61918"></a>

## RewindDebugger::FAnimCurvesTrack::FAnimCurvesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 50 · prototype

```
RewindDebugger::FAnimCurvesTrack::FAnimCurvesTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0062.md#sym-61882)

<a id="sym-61919"></a>

## RewindDebugger::FAnimCurvesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 54 · prototype

```
bool RewindDebugger::FAnimCurvesTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61886)

<a id="sym-61920"></a>

## RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 55 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FAnimCurvesTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0062.md#sym-61883)

<a id="sym-61921"></a>

## RewindDebugger::FAnimCurvesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 57 · function

```
FSlateIcon RewindDebugger::FAnimCurvesTrack::GetIconInternal()
```

AST · строки 57–57

```
57 Возвращает Icon
```

<a id="sym-61922"></a>

## RewindDebugger::FAnimCurvesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 58 · function

```
FName RewindDebugger::FAnimCurvesTrack::GetNameInternal() const
```

AST · строки 58–58

```
58 Возвращает "AnimationCurves"
```

<a id="sym-61923"></a>

## RewindDebugger::FAnimCurvesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 59 · function

```
FText RewindDebugger::FAnimCurvesTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "AnimationCurvesTrackName", "Animation Curves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает NSLOCTEXT("RewindDebugger", "AnimationCurvesTrackName", "Animation Curves")
```

<a id="sym-61924"></a>

## RewindDebugger::FAnimCurvesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 60 · function

```
uint64 RewindDebugger::FAnimCurvesTrack::GetObjectIdInternal() const
```

AST · строки 60–60

```
60 Возвращает ObjectId
```

<a id="sym-61925"></a>

## RewindDebugger::FAnimCurvesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 61 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FAnimCurvesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61885)

<a id="sym-61926"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 74 · prototype

```
FName RewindDebugger::FAnimationCurvesTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61901)

<a id="sym-61927"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 75 · prototype

```
FName RewindDebugger::FAnimationCurvesTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0062.md#sym-61902)

<a id="sym-61928"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 76 · prototype

```
void RewindDebugger::FAnimationCurvesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61903)

<a id="sym-61929"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 77 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FAnimationCurvesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-61930"></a>

## RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimCurvesTrack.h, строка 78 · prototype

```
bool RewindDebugger::FAnimationCurvesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61905)

<a id="sym-61931"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 43 · function

```
INSIGHTS_IMPLEMENT_RTTI(FAnimNodesTrack)
```

Границы Ctags · строки 43–75

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
56   Если (GameplayProvider)
58     Объявляет — const FObjectInfo* AnimInstanceInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId());
59     Если (AnimInstanceInfo)
61       Объявляет — const FClassInfo* AnimInstanceClassInfo = GameplayProvider->FindClassInfo(AnimInstanceInfo->ClassId);
62       Если (AnimInstanceClassInfo)
64         Записывает в InstanceClass значение FSoftObjectPath(AnimInstanceClassInfo->PathName)
70 Ветка препроцессора — #if WITH_ENGINE
71   Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddRaw(this, &FAnimNodesTrack::OnWorldCleanup)
72   Записывает в OnWorldBeginTearDownHandle значение FWorldDelegates::OnWorldBeginTearDown.AddRaw(this, &FAnimNodesTrack::RemoveWorld)
73   Записывает в OnPreWorldFinishDestroyHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddRaw(this, &FAnimNodesTrack::RemoveWorld)
```

<a id="sym-61932"></a>

## FAnimNodesTrack::~FAnimNodesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 77 · function

```
FAnimNodesTrack::~FAnimNodesTrack()
```

AST · строки 77–84

```
79 Ветка препроцессора — #if WITH_ENGINE
80   Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(OnPreWorldFinishDestroyHandle)
81   Вызывает FWorldDelegates::OnWorldBeginTearDown.Remove(OnWorldBeginTearDownHandle)
82   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
```

<a id="sym-61933"></a>

## GetPhaseName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 86 · function

```
const TCHAR * GetPhaseName(EAnimGraphPhase InPhase)
```

AST · строки 86–111

```
88 Ветка препроцессора — #if WITH_ENGINE && ANIM_TRACE_ENABLED
89   Операция — static_assert((__underlying_type(EAnimGraphPhase))EAnimGraphPhase::Initialize == (__underlying_type(FAnimTrace::EPhase))FAnimTrace::EPhase::Initialize, "EAnimGraphPhase and FAnimTrace::EPhase must be kept in sync");
90   Операция — static_assert((__underlying_type(EAnimGraphPhase))EAnimGraphPhase::PreUpdate == (__underlying_type(FAnimTrace::EPhase))FAnimTrace::EPhase::PreUpdate, "EAnimGraphPhase and FAnimTrace::EPhase must be kept in sync");
91   Операция — static_assert((__underlying_type(EAnimGraphPhase))EAnimGraphPhase::Update == (__underlying_type(FAnimTrace::EPhase))FAnimTrace::EPhase::Update, "EAnimGraphPhase and FAnimTrace::EPhase must be kept in sync");
92   Операция — static_assert((__underlying_type(EAnimGraphPhase))EAnimGraphPhase::CacheBones == (__underlying_type(FAnimTrace::EPhase))FAnimTrace::EPhase::CacheBones, "EAnimGraphPhase and FAnimTrace::EPhase must be kept in sync");
93   Операция — static_assert((__underlying_type(EAnimGraphPhase))EAnimGraphPhase::Evaluate == (__underlying_type(FAnimTrace::EPhase))FAnimTrace::EPhase::Evaluate, "EAnimGraphPhase and FAnimTrace::EPhase must be kept in sync");
96 Выбор ветви — switch(InPhase)
98   Ветка EAnimGraphPhase::Initialize
99     Возвращает TEXT("Initialize")
100   Ветка EAnimGraphPhase::PreUpdate
101     Возвращает TEXT("PreUpdate")
102   Ветка EAnimGraphPhase::Update
103     Возвращает TEXT("Update")
104   Ветка EAnimGraphPhase::CacheBones
105     Возвращает TEXT("CacheBones")
106   Ветка EAnimGraphPhase::Evaluate
107     Возвращает TEXT("Evaluate")
110 Возвращает TEXT("Unknown")
```

<a id="sym-61934"></a>

## FAnimNodesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 113 · function

```
void FAnimNodesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 113–130

```
115 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
117 Если (AnimationProvider)
119   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
121   Вызывает AnimationProvider->ReadAnimGraphTimeline(GetGameplayTrack().GetObjectId(), [&Context, &Builder](const FAnimationProvider::AnimGraphTimeline& InTimeline) { InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, GetPhaseName(InMessage.Phase)); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-61935"></a>

## FAnimNodesTrack::BuildDrawState::__anond130bf630102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 122 · function

```
FAnimNodesTrack::BuildDrawState::__anond130bf630102(const FAnimationProvider::AnimGraphTimeline& InTimeline)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [&Context, &Builder]
123 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, GetPhaseName(InMessage.Phase)); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61936"></a>

## FAnimNodesTrack::BuildDrawState::__anond130bf630102::__anond130bf630202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 124 · function

```
FAnimNodesTrack::BuildDrawState::__anond130bf630102::__anond130bf630202(double InStartTime, double InEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [&Builder]
125 Вызывает Builder.AddEvent(InStartTime, InEndTime, 0, GetPhaseName(InMessage.Phase))
126 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61937"></a>

## FAnimNodesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 132 · function

```
void FAnimNodesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 132–136

```
134 Вызывает DrawEvents(Context)
135 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
```

<a id="sym-61938"></a>

## FAnimNodesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 138 · function

```
void FAnimNodesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 138–154

```
140 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
142 Вызывает FindAnimGraphMessage(SearchParameters, [this, &Tooltip](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(FText::Format(LOCTEXT("GraphPhaseFormat", "{0} Anim Graph"), FText::FromString(GetPhaseName(InMessage.Phase))).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventDuration", "Duration").ToString(), UE::Insights::FormatTimeAuto(InFoundEndTime - InFoundStartTime)); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), UE::Insights::FormatTimeAuto(InFoundStartTime)); Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-61939"></a>

## FAnimNodesTrack::InitTooltip::__anond130bf630302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 143 · function

```
FAnimNodesTrack::InitTooltip::__anond130bf630302(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 143–153

```
142 Захват лямбды — [this, &Tooltip]
144 Вызывает Tooltip.ResetContent()
146 Вызывает Tooltip.AddTitle(FText::Format(LOCTEXT("GraphPhaseFormat", "{0} Anim Graph"), FText::FromString(GetPhaseName(InMessage.Phase))).ToString())
148 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventDuration", "Duration").ToString(), UE::Insights::FormatTimeAuto(InFoundEndTime - InFoundStartTime))
149 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), UE::Insights::FormatTimeAuto(InFoundStartTime))
150 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
152 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-61940"></a>

## FAnimNodesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 156 · function

```
const TSharedPtr<const ITimingEvent> FAnimNodesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 156–166

```
158 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
160 Вызывает FindAnimGraphMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
165 Возвращает FoundEvent
```

<a id="sym-61941"></a>

## FAnimNodesTrack::SearchEvent::__anond130bf630402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 161 · function

```
FAnimNodesTrack::SearchEvent::__anond130bf630402(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InFoundMessage)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this, &FoundEvent]
162 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-61942"></a>

## FAnimNodesTrack::FindAnimGraphMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 168 · function

```
void FAnimNodesTrack::FindAnimGraphMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimGraphMessage &)> InFoundPredicate) const
```

AST · строки 168–196

```
170 Вызывает TTimingEventSearch<FAnimGraphMessage>::Search( InParameters, [this](TTimingEventSearch<FAnimGraphMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadAnimGraphTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::AnimGraphTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-61943"></a>

## FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 174 · function

```
FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502(TTimingEventSearch<FAnimGraphMessage>::FContext& InContext)
```

Лямбда AST · строки 174–190

```
173 Захват лямбды — [this]
175 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
177 Если (AnimationProvider)
179   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
181   Вызывает AnimationProvider->ReadAnimGraphTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::AnimGraphTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-61944"></a>

## FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502::__anond130bf630602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 182 · function

```
FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502::__anond130bf630602(const FAnimationProvider::AnimGraphTimeline& InTimeline)
```

Лямбда AST · строки 182–188

```
181 Захват лямбды — [&InContext]
183 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61945"></a>

## FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502::__anond130bf630602::__anond130bf630702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 184 · function

```
FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630502::__anond130bf630602::__anond130bf630702(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 184–187

```
183 Захват лямбды — [&InContext]
185 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
186 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61946"></a>

## FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 193 · function

```
FAnimNodesTrack::FindAnimGraphMessage::__anond130bf630802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimGraphMessage& InEvent)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&InFoundPredicate]
194 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-61947"></a>

## FAnimNodesTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 198 · function

```
void FAnimNodesTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 198–307

```
200 Вызывает MenuBuilder.BeginSection(TEXT("DebugSection"), LOCTEXT("Debug", "Debug"))
202 Ветка препроцессора — #if WITH_EDITOR
203   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleDebug", "Debug this graph"), LOCTEXT("ToggleDebug_Tooltip", "Debug this graph in the animation blueprint editor, opens editor for asset if it exists"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if(InstanceClass.LoadSynchronous()) { if(UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass->ClassGeneratedBy)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint); const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if (GameplayProvider) { uint64 OuterUObjectId = 0; { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); if(const FObjectInfo* AnimInstanceObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId())) { OuterUObjectId = AnimInstanceObjectInfo->GetOuterUObjectId(); } } if (OuterUObjectId != 0) { // find a counterpart skeletal mesh pose track TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = SharedData.FindSkeletalMeshPoseTrack(OuterUObjectId); if(SkeletalMeshPoseTrack.IsValid()) { SkeletalMeshPoseTrack->MarkPotentiallyDebugged(); if(USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshPoseTrack->GetComponent(FGameplayTimingViewExtender::GetWorldToVisualize())) { UAnimInstance* Instance = LazyCreateAnimInstance(SkeletalMeshComponent); if(Instance) { AnimBlueprint->SetObjectBeingDebugged(Instance); } } } } } } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { if(InstanceClass.Get()) { if(UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy)) { const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if (GameplayProvider) { uint64 OuterUObjectId = 0; { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); if(const FObjectInfo* AnimInstanceObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetAssociatedObjectId())) { OuterUObjectId = AnimInstanceObjectInfo->GetOuterUObjectId(); } } if (OuterUObjectId != 0) { // find a counterpart skeletal mesh pose track TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = SharedData.FindSkeletalMeshPoseTrack(OuterUObjectId); if(SkeletalMeshPoseTrack.IsValid()) { if(USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshPoseTrack->GetComponent(FGameplayTimingViewExtender::GetWorldToVisualize())) { UAnimInstance* Instance = LazyCreateAnimInstance(SkeletalMeshComponent); if(Instance) { AnimBlueprint->IsObjectBeingDebugged(Instance); } } } } } } } return false; })), NAME_None, EUserInterfaceActionType::ToggleButton )
294 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenAnimGraph", "View this graph"), LOCTEXT("OpenAnimGraph_Tooltip", "Open this graph in the schematic anim graph viewer"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SharedData.OpenAnimGraphTab(GetGameplayTrack().GetObjectId()); }) ) )
306 Вызывает MenuBuilder.EndSection()
```

<a id="sym-61948"></a>

## FAnimNodesTrack::BuildContextMenu::__anond130bf630902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 209 · function

```
FAnimNodesTrack::BuildContextMenu::__anond130bf630902()
```

Лямбда AST · строки 209–249

```
208 Захват лямбды — [this]
210 Если (InstanceClass.LoadSynchronous())
212   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass->ClassGeneratedBy))
214     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
216     Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
217     Если (GameplayProvider)
219       Объявляет — uint64 OuterUObjectId = 0;
221       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
222       Если (const FObjectInfo* AnimInstanceObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId()))
224         Записывает в OuterUObjectId значение AnimInstanceObjectInfo->GetOuterUObjectId()
228       Если (OuterUObjectId != 0)
231         Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = SharedData.FindSkeletalMeshPoseTrack(OuterUObjectId);
232         Если (SkeletalMeshPoseTrack.IsValid())
234           Вызывает SkeletalMeshPoseTrack->MarkPotentiallyDebugged()
236           Если (USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshPoseTrack->GetComponent(FGameplayTimingViewExtender::GetWorldToVisualize()))
238             Объявляет — UAnimInstance* Instance = LazyCreateAnimInstance(SkeletalMeshComponent);
239             Если (Instance)
241               Вызывает AnimBlueprint->SetObjectBeingDebugged(Instance)
```

<a id="sym-61949"></a>

## FAnimNodesTrack::BuildContextMenu::__anond130bf630a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 252 · function

```
FAnimNodesTrack::BuildContextMenu::__anond130bf630a02()
```

Лямбда AST · строки 252–289

```
251 Захват лямбды — [this]
253 Если (InstanceClass.Get())
255   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
257     Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
258     Если (GameplayProvider)
260       Объявляет — uint64 OuterUObjectId = 0;
262       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
263       Если (const FObjectInfo* AnimInstanceObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetAssociatedObjectId()))
265         Записывает в OuterUObjectId значение AnimInstanceObjectInfo->GetOuterUObjectId()
269       Если (OuterUObjectId != 0)
272         Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = SharedData.FindSkeletalMeshPoseTrack(OuterUObjectId);
273         Если (SkeletalMeshPoseTrack.IsValid())
275           Если (USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshPoseTrack->GetComponent(FGameplayTimingViewExtender::GetWorldToVisualize()))
277             Объявляет — UAnimInstance* Instance = LazyCreateAnimInstance(SkeletalMeshComponent);
278             Если (Instance)
280               Вызывает AnimBlueprint->IsObjectBeingDebugged(Instance)
288 Возвращает false
```

<a id="sym-61950"></a>

## FAnimNodesTrack::BuildContextMenu::__anond130bf630b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 300 · function

```
FAnimNodesTrack::BuildContextMenu::__anond130bf630b02()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Вызывает SharedData.OpenAnimGraphTab(GetGameplayTrack().GetObjectId())
```

<a id="sym-61951"></a>

## FAnimNodesTrack::LazyCreateAnimInstance

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 311 · function

```
UAnimInstance * FAnimNodesTrack::LazyCreateAnimInstance(USkeletalMeshComponent * InComponent)
```

AST · строки 311–323

```
313 Если (InstanceClass.LoadSynchronous() != nullptr)
315   Если (AnimInstance == nullptr)
317     Записывает в AnimInstance значение NewObject<UAnimInstance>(InComponent, InstanceClass.Get())
319   Возвращает AnimInstance
322 Возвращает nullptr
```

<a id="sym-61952"></a>

## FAnimNodesTrack::UpdateDebugData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 325 · function

```
void FAnimNodesTrack::UpdateDebugData(const TraceServices::FFrame & InFrame)
```

AST · строки 325–451

```
327 Если (InstanceClass.LoadSynchronous())
329   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
331     Если (AnimInstance && AnimBlueprint->IsObjectBeingDebugged(AnimInstance))
333       Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
334       Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
336       Если (AnimationProvider && GameplayProvider)
338         Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
340         Объявляет — const int32 NodeCount = InstanceClass.Get()->GetAnimNodeProperties().Num();
342         Вызывает AnimationProvider->ReadAnimGraphTimeline(GetGameplayTrack().GetObjectId(), [this, AnimationProvider, GameplayProvider, InFrame, NodeCount](const FAnimationProvider::AnimGraphTimeline& InGraphTimeline) { FAnimBlueprintDebugData& DebugData = InstanceClass.Get()->GetAnimBlueprintDebugData(); DebugData.ResetNodeVisitSites(); InGraphTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, AnimationProvider, GameplayProvider, &DebugData, NodeCount](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { // Basic verification - check node count is the same // @TODO: could add some form of node hash/CRC to the class to improve this if(InMessage.NodeCount == NodeCount) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadStateMachinesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSequencePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimBlendSpacePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSyncTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Some traces come from both update and evaluate phases if(InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate) { AnimationProvider->ReadAnimAttributesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Anim node values can come from all phases AnimationProvider->ReadAnimNodeValuesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); return TraceServices::EEventEnumerate::Continue; }); }); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-61953"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 343 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02(const FAnimationProvider::AnimGraphTimeline& InGraphTimeline)
```

Лямбда AST · строки 343–446

```
342 Захват лямбды — [this, AnimationProvider, GameplayProvider, InFrame, NodeCount]
344 Объявляет — FAnimBlueprintDebugData& DebugData = InstanceClass.Get()->GetAnimBlueprintDebugData();
345 Вызывает DebugData.ResetNodeVisitSites()
347 Вызывает InGraphTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, AnimationProvider, GameplayProvider, &DebugData, NodeCount](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { // Basic verification - check node count is the same // @TODO: could add some form of node hash/CRC to the class to improve this if(InMessage.NodeCount == NodeCount) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadStateMachinesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSequencePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimBlendSpacePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSyncTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Some traces come from both update and evaluate phases if(InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate) { AnimationProvider->ReadAnimAttributesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Anim node values can come from all phases AnimationProvider->ReadAnimNodeValuesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); return TraceServices::EEventEnumerate::Continue; }); }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61954"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 348 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02(double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 348–445

```
347 Захват лямбды — [this, AnimationProvider, GameplayProvider, &DebugData, NodeCount]
351 Если (InMessage.NodeCount == NodeCount)
354   Если (InMessage.Phase == EAnimGraphPhase::Update)
356     Вызывает AnimationProvider->ReadAnimNodesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); })
365     Вызывает AnimationProvider->ReadStateMachinesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); })
374     Вызывает AnimationProvider->ReadAnimSequencePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, &DebugData](const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); })
383     Вызывает AnimationProvider->ReadAnimBlendSpacePlayersTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); })
400     Вызывает AnimationProvider->ReadAnimSyncTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); })
416   Если (InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate)
418     Вызывает AnimationProvider->ReadAnimAttributesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); })
434   Вызывает AnimationProvider->ReadAnimNodeValuesTimeline(GetGameplayTrack().GetObjectId(), [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); return TraceServices::EEventEnumerate::Continue; }); })
444 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61955"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf630e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 357 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf630e02(const FAnimationProvider::AnimNodesTimeline& InNodesTimeline)
```

Лямбда AST · строки 357–363

```
356 Захват лямбды — [InGraphStartTime, InGraphEndTime, &DebugData]
358 Вызывает InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61956"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf630e02::__anond130bf630f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 359 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf630e02::__anond130bf630f02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage)
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [&DebugData]
360 Вызывает DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight)
361 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61957"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 366 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631002(const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline)
```

Лямбда AST · строки 366–372

```
365 Захват лямбды — [InGraphStartTime, InGraphEndTime, &DebugData]
367 Вызывает InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61958"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631002::__anond130bf631102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 368 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631002::__anond130bf631102(double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage)
```

Лямбда AST · строки 368–371

```
367 Захват лямбды — [&DebugData]
369 Вызывает DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime)
370 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61959"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 375 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631202(const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline)
```

Лямбда AST · строки 375–381

```
374 Захват лямбды — [InGraphStartTime, InGraphEndTime, &DebugData]
376 Вызывает InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61960"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631202::__anond130bf631302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 377 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631202::__anond130bf631302(double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage)
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [&DebugData]
378 Вызывает DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter)
379 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61961"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 384 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631402(const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline)
```

Лямбда AST · строки 384–398

```
383 Захват лямбды — [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData]
385 Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
386 Вызывает InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61962"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631402::__anond130bf631502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 387 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631402::__anond130bf631502(double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage)
```

Лямбда AST · строки 387–397

```
386 Захват лямбды — [GameplayProvider, &DebugData]
388 Объявляет — UBlendSpace* BlendSpace = nullptr;
389 Объявляет — const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId);
390 Если (BlendSpaceInfo)
392   Записывает в BlendSpace значение TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous()
395 Вызывает DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ))
396 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61963"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 401 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631602(const FAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline)
```

Лямбда AST · строки 401–412

```
400 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
402 Вызывает InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61964"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631602::__anond130bf631702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 403 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631602::__anond130bf631702(double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage)
```

Лямбда AST · строки 403–411

```
402 Захват лямбды — [AnimationProvider, &DebugData]
404 Объявляет — const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId);
405 Если (GroupName)
407   Вызывает DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName))
410 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61965"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 419 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631802(const FAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline)
```

Лямбда AST · строки 419–430

```
418 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
420 Вызывает InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61966"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631802::__anond130bf631902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 421 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631802::__anond130bf631902(double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage)
```

Лямбда AST · строки 421–429

```
420 Захват лямбды — [AnimationProvider, &DebugData]
422 Объявляет — const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId);
423 Если (AttributeName)
425   Вызывает DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName))
428 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61967"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 435 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631a02(const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline)
```

Лямбда AST · строки 435–442

```
434 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
436 Вызывает InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61968"></a>

## FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631a02::__anond130bf631b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 437 · function

```
FAnimNodesTrack::UpdateDebugData::__anond130bf630c02::__anond130bf630d02::__anond130bf631a02::__anond130bf631b02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage)
```

Лямбда AST · строки 437–441

```
436 Захват лямбды — [AnimationProvider, &DebugData]
438 Объявляет — FText Text = AnimationProvider->FormatNodeKeyValue(InMessage);
439 Вызывает DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString())
440 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61969"></a>

## FAnimNodesTrack::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 453 · function

```
void FAnimNodesTrack::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

AST · строки 453–492

```
455 Если (InstanceClass.LoadSynchronous())
457   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
459     Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
460     Если (GameplayProvider)
462       Объявляет — uint64 OuterUObjectId = 0;
464       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
465       Если (const FObjectInfo* AnimInstanceObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId()))
467         Записывает в OuterUObjectId значение AnimInstanceObjectInfo->GetOuterUObjectId()
471       Если (OuterUObjectId != 0)
474         Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = SharedData.FindSkeletalMeshPoseTrack(OuterUObjectId);
475         Если (SkeletalMeshPoseTrack.IsValid())
477           Вызывает SkeletalMeshPoseTrack->MarkPotentiallyDebugged()
479           Если (USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshPoseTrack->GetComponent(FGameplayTimingViewExtender::GetWorldToVisualize()))
481             Объявляет — UAnimInstance* Instance = LazyCreateAnimInstance(SkeletalMeshComponent);
482             Если (Instance)
484               Вызывает OutDebugList.Emplace(Instance, FText::Format(LOCTEXT("PreviewObjectLabel", "Insights - {0}"), FText::FromString(GetName())).ToString())
```

<a id="sym-61970"></a>

## FAnimNodesTrack::AddReferencedObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 498 · function

```
void FAnimNodesTrack::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами AnimInstance. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает Collector.AddReferencedObject(AnimInstance)
```

<a id="sym-61971"></a>

## FAnimNodesTrack::OnWorldCleanup

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 503 · function

```
void FAnimNodesTrack::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление RemoveWorld с аргументами InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает RemoveWorld(InWorld)
```

<a id="sym-61972"></a>

## FAnimNodesTrack::RemoveWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.cpp, строка 508 · function

```
void FAnimNodesTrack::RemoveWorld(UWorld * InWorld)
```

AST · строки 508–514

```
510 Если (AnimInstance && AnimInstance->GetWorld() == InWorld)
512   Записывает в AnimInstance значение nullptr
```

<a id="sym-61973"></a>

## FAnimNodesTrack::FAnimNodesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 29 · prototype

```
FAnimNodesTrack::FAnimNodesTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-61974"></a>

## FAnimNodesTrack::~FAnimNodesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 30 · prototype

```
FAnimNodesTrack::~FAnimNodesTrack()
```

[Разбор связанной реализации](symbols-0062.md#sym-61932)

<a id="sym-61975"></a>

## FAnimNodesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 32 · prototype

```
void FAnimNodesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0062.md#sym-61934)

<a id="sym-61976"></a>

## FAnimNodesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 33 · prototype

```
void FAnimNodesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61937)

<a id="sym-61977"></a>

## FAnimNodesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 34 · prototype

```
void FAnimNodesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61938)

<a id="sym-61978"></a>

## FAnimNodesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 35 · prototype

```
const TSharedPtr<const ITimingEvent> FAnimNodesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61940)

<a id="sym-61979"></a>

## FAnimNodesTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 36 · prototype

```
void FAnimNodesTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0062.md#sym-61947)

<a id="sym-61980"></a>

## FAnimNodesTrack::UpdateDebugData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 40 · prototype

```
void FAnimNodesTrack::UpdateDebugData(const TraceServices::FFrame & InFrame)
```

[Разбор связанной реализации](symbols-0062.md#sym-61952)

Комментарий исходника

```
Update the debug data for any classes that are running on this track
```

<a id="sym-61981"></a>

## FAnimNodesTrack::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 43 · prototype

```
void FAnimNodesTrack::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

[Разбор связанной реализации](symbols-0062.md#sym-61969)

Комментарий исходника

```
Get custom debug objects for integration with anim blueprint debugging
```

<a id="sym-61982"></a>

## FAnimNodesTrack::AddReferencedObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 48 · prototype

```
void FAnimNodesTrack::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0062.md#sym-61970)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-61983"></a>

## FAnimNodesTrack::GetReferencerName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 49 · function

```
FString FAnimNodesTrack::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "InsightsAnimNodesTrack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("InsightsAnimNodesTrack")
```

<a id="sym-61984"></a>

## FAnimNodesTrack::OnWorldCleanup

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 52 · prototype

```
void FAnimNodesTrack::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0062.md#sym-61971)

Комментарий исходника

```
Handle worlds being torn down
```

<a id="sym-61985"></a>

## FAnimNodesTrack::RemoveWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 53 · prototype

```
void FAnimNodesTrack::RemoveWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0062.md#sym-61972)

<a id="sym-61986"></a>

## FAnimNodesTrack::FindAnimGraphMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 58 · prototype

```
void FAnimNodesTrack::FindAnimGraphMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimGraphMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61942)

Комментарий исходника

```
Helper function used to find an anim graph message
```

<a id="sym-61987"></a>

## FAnimNodesTrack::LazyCreateAnimInstance

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNodesTrack.h, строка 61 · prototype

```
UAnimInstance * FAnimNodesTrack::LazyCreateAnimInstance(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0062.md#sym-61951)

<a id="sym-61988"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 25 · function

```
INSIGHTS_IMPLEMENT_RTTI(FAnimNotifiesTrack)
```

Границы Ctags · строки 25–31

```
30 Пустое тело функции.
```

<a id="sym-61989"></a>

## FAnimNotifiesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 33 · function

```
void FAnimNotifiesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 33–75

```
35 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
37 Если (AnimationProvider)
39   Записывает в bHasNotifies значение false
41   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
42   Вызывает AnimationProvider->ReadNotifyTimeline(GetGameplayTrack().GetObjectId(), [this, &Context, &Builder](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [this, &Builder](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name); bHasNotifies = true; return TraceServices::EEventEnumerate::Continue; }); })
52   Объявляет — uint32 Depth = bHasNotifies ? 1 : 0;
53   Вызывает IdToDepthMap.Reset()
55   Вызывает AnimationProvider->EnumerateNotifyStateTimelines(GetGameplayTrack().GetObjectId(), [this, &Context, &Builder, &Depth](uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { uint32 DepthToUse = 0; if(uint32* FoundDepthPtr = IdToDepthMap.Find(InNotifyId)) { DepthToUse = *FoundDepthPtr; } else { IdToDepthMap.Add(InNotifyId, ++Depth); DepthToUse = Depth; } InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder, &DepthToUse](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, DepthToUse, InMessage.Name); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-61990"></a>

## FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 43 · function

```
FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0102(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 43–50

```
42 Захват лямбды — [this, &Context, &Builder]
44 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [this, &Builder](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name); bHasNotifies = true; return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61991"></a>

## FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0102::__anon84a5ee8b0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 45 · function

```
FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0102::__anon84a5ee8b0202(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [this, &Builder]
46 Вызывает Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name)
47 Записывает в bHasNotifies значение true
48 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61992"></a>

## FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 56 · function

```
FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0302(uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 56–73

```
55 Захват лямбды — [this, &Context, &Builder, &Depth]
57 Объявляет — uint32 DepthToUse = 0;
58 Если (uint32* FoundDepthPtr = IdToDepthMap.Find(InNotifyId))
60   Записывает в DepthToUse значение *FoundDepthPtr
62 Иначе
64   Вызывает IdToDepthMap.Add(InNotifyId, ++Depth)
65   Записывает в DepthToUse значение Depth
68 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder, &DepthToUse](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, DepthToUse, InMessage.Name); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-61993"></a>

## FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0302::__anon84a5ee8b0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 69 · function

```
FAnimNotifiesTrack::BuildDrawState::__anon84a5ee8b0302::__anon84a5ee8b0402(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [&Builder, &DepthToUse]
70 Вызывает Builder.AddEvent(InStartTime, InEndTime, DepthToUse, InMessage.Name)
71 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-61994"></a>

## FAnimNotifiesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 77 · function

```
void FAnimNotifiesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 77–81

```
79 Вызывает DrawEvents(Context)
80 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
```

<a id="sym-61995"></a>

## GetMessageType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 83 · function

```
const TCHAR * GetMessageType(EAnimNotifyMessageType InType,bool bInForEvent)
```

AST · строки 83–126

```
85 Выбор ветви — switch (InType)
87   Ветка EAnimNotifyMessageType::Begin
88   Ветка EAnimNotifyMessageType::End
89   Ветка EAnimNotifyMessageType::Tick
91     Объявляет — static FText StateType = LOCTEXT("AnimNotifyState", "Anim Notify State");
92     Объявляет — static FText BeginType = LOCTEXT("AnimNotifyStateBegin", "Anim Notify State (Begin)");
93     Объявляет — static FText EndType = LOCTEXT("AnimNotifyStateEnd", "Anim Notify State (End)");
94     Объявляет — static FText TickType = LOCTEXT("AnimNotifyStateTick", "Anim Notify State (Tick)");
95     Если (bInForEvent)
97       Выбор ветви — switch (InType)
99         Ветка EAnimNotifyMessageType::Begin
100           Возвращает *BeginType.ToString()
101         Ветка EAnimNotifyMessageType::End
102           Возвращает *EndType.ToString()
103         Ветка EAnimNotifyMessageType::Tick
104           Возвращает *TickType.ToString()
107     Иначе
109       Возвращает *StateType.ToString()
112   Ветка EAnimNotifyMessageType::Event
114     Объявляет — static FText Type = LOCTEXT("AnimNotify", "Anim Notify");
115     Возвращает *Type.ToString()
117   Ветка EAnimNotifyMessageType::SyncMarker
119     Объявляет — static FText Type = LOCTEXT("SyncMarker", "Sync Marker");
120     Возвращает *Type.ToString()
124 Объявляет — static FText UnknownType = LOCTEXT("UnknownType", "Unknown");
125 Возвращает *UnknownType.ToString()
```

<a id="sym-61996"></a>

## FAnimNotifiesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 128 · function

```
void FAnimNotifiesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 128–178

```
130 Объявляет — auto EventFilter = [&HoveredTimingEvent](double EventStartTime, double EventEndTime, uint32 EventDepth) { return HoveredTimingEvent.GetDepth() == EventDepth; };
135 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, EventFilter);
137 Вызывает FindAnimNotifyMessage(SearchParameters, [this, &Tooltip](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(GetName()); Tooltip.AddNameValueTextLine(LOCTEXT("NotifyType", "Type").ToString(), GetMessageType(InMessage.NotifyEventType, InFoundDepth == 0)); { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId); Tooltip.AddNameValueTextLine(LOCTEXT("NotifyName", "Name").ToString(), Name); } } Tooltip.AddNameValueTextLine(LOCTEXT("EventDuration", "Duration").ToString(), UE::Insights::FormatTimeAuto(InFoundEndTime - InFoundStartTime)); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), UE::Insights::FormatTimeAuto(InFoundStartTime)); if(InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker) { const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if(GameplayProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(InMessage.AssetId); Tooltip.AddNameValueTextLine(LOCTEXT("Asset", "Asset").ToString(), AssetInfo.PathName); const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId); const FClassInfo& NotifyClassInfo = GameplayProvider->GetClassInfo(NotifyInfo.ClassId); bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick; Tooltip.AddNameValueTextLine((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")).ToString(), NotifyClassInfo.PathName); } } Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-61997"></a>

## FAnimNotifiesTrack::InitTooltip::__anon84a5ee8b0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 131 · function

```
FAnimNotifiesTrack::InitTooltip::__anon84a5ee8b0502(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [&HoveredTimingEvent]
132 Возвращает HoveredTimingEvent.GetDepth() == EventDepth
```

<a id="sym-61998"></a>

## FAnimNotifiesTrack::InitTooltip::__anon84a5ee8b0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 138 · function

```
FAnimNotifiesTrack::InitTooltip::__anon84a5ee8b0602(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 138–177

```
137 Захват лямбды — [this, &Tooltip]
139 Вызывает Tooltip.ResetContent()
141 Вызывает Tooltip.AddTitle(GetName())
143 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("NotifyType", "Type").ToString(), GetMessageType(InMessage.NotifyEventType, InFoundDepth == 0))
146 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
147 Если (AnimationProvider)
149   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
150   Объявляет — const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId);
151   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("NotifyName", "Name").ToString(), Name)
155 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventDuration", "Duration").ToString(), UE::Insights::FormatTimeAuto(InFoundEndTime - InFoundStartTime))
156 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), UE::Insights::FormatTimeAuto(InFoundStartTime))
158 Если (InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker)
160   Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
161   Если (GameplayProvider)
163     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
164     Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(InMessage.AssetId);
165     Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("Asset", "Asset").ToString(), AssetInfo.PathName)
167     Объявляет — const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId);
168     Объявляет — const FClassInfo& NotifyClassInfo = GameplayProvider->GetClassInfo(NotifyInfo.ClassId);
169     Объявляет — bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick;
170     Вызывает Tooltip.AddNameValueTextLine((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")).ToString(), NotifyClassInfo.PathName)
174 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
176 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-61999"></a>

## FAnimNotifiesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 180 · function

```
const TSharedPtr<const ITimingEvent> FAnimNotifiesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 180–190

```
182 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
184 Вызывает FindAnimNotifyMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
189 Возвращает FoundEvent
```

<a id="sym-62000"></a>

## FAnimNotifiesTrack::SearchEvent::__anon84a5ee8b0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 185 · function

```
FAnimNotifiesTrack::SearchEvent::__anon84a5ee8b0702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InFoundMessage)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this, &FoundEvent]
186 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

