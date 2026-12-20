# Записи 216001–217000

[По модулям](README.md) · [Предыдущий том](symbols-0216.md) · [Следующий том](symbols-0218.md)

<a id="sym-216001"></a>

## SExportTrajectoriesWindow::Construct

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 666 · function

```
void SExportTrajectoriesWindow::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 666–958

```
668 Записывает в WidgetWindow значение InArgs._WidgetWindow
669 Вызывает Trajectories.Append(InArgs._Trajectories)
670 Вызывает TrajectoryOwnerNames.Append(InArgs._OwnerNames)
671 Записывает в PreviewData значение MakeShared<FPreviewData>()
673 Вызывает check(Trajectories.Num() == TrajectoryOwnerNames.Num())
675 Записывает в ImmutableState.SkeletalMeshInfos значение InArgs._SkelMeshInfos
676 Записывает в ImmutableState.DebugInfos значение InArgs._DebugInfos
678 Вызывает check(Trajectories.Num() == ImmutableState.DebugInfos.Num())
681 Объявляет — FName Name = FName("TrajectoryExportDetails");
682 Записывает в Name значение MakeUniqueObjectName(GetTransientPackage(), UTrajectoryExportDetails::StaticClass(), Name, EUniqueObjectNameOptions::GloballyUnique)
683 Записывает в ExportDetails значение NewObject<UTrajectoryExportDetails>( GetTransientPackage(), Name, RF_Public | RF_Standalone)
687 Объявляет — FDetailsViewArgs GridDetailsViewArgs;
688 Записывает в GridDetailsViewArgs.bAllowSearch значение false
689 Записывает в GridDetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
690 Записывает в GridDetailsViewArgs.bHideSelectionTip значение true
691 Записывает в GridDetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
692 Записывает в GridDetailsViewArgs.bShowOptions значение false
693 Записывает в GridDetailsViewArgs.bAllowMultipleTopLevelObjects значение false
695 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
696 Записывает в ExportDetailsView значение PropertyEditorModule.CreateDetailView(GridDetailsViewArgs)
697 Вызывает ExportDetailsView->SetObject(ExportDetails.Get())
698 Вызывает ExportDetailsView->OnFinishedChangingProperties().AddSP(this, &SExportTrajectoriesWindow::OnFinishedChangingExportSettingsSelectionProperties)
701 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Settings / Export SNew(SSplitter) .Orientation(Orient_Horizontal) /*.ResizeMode(ESplitterResizeMode::Fill)*/ // Viewport / Slider + SSplitter::Slot() .Value(0.6f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.6) [ SAssignNew(Viewport, SPreviewTrajectoryViewport) .PreviewData(PreviewData) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ViewportTimeline, STrajectoryTimeline) .PreviewData(PreviewData) .OnScrubPositionChanged_Lambda([this](double NewSliderTimer, bool bIsScrubbing) { if (bIsScrubbing) { Viewport->ResetPreviewSkeletalMesh(); } }) .OnContextMenuOpening_Lambda([InPreviewData = PreviewData, InExportWindow = this]() { // Early out if (!InPreviewData.IsValid() || !IsValid(InPreviewData->Details)) { return TSharedPtr<SWidget>(); } const int32 ScrubSampleIndex = GetSampleIndexFromTime(InPreviewData->Details->ExportSettings.FrameRate, InPreviewData->Timeline.ScrubTime, InPreviewData->OutputTrajectory.Samples.Num()); const double ScrubSampleTime = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; FMenuBuilder MenuBuilder(true, nullptr); // Set min range via timeline { const FText Label = FText::Format(LOCTEXT("SetExportRangeMinLabel", "Set export range min at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime); const FText ToolTip = LOCTEXT("SetExportRangeMinToolTip", "Sets the ExportRange's Min value using the current scrub frame's time."); FUIAction Action = FExecuteAction::CreateLambda([InPreviewData, InExportWindow]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; InPreviewData->Details->ExportSettings.Range.Min = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; // @todo: Should this just be done in PostEditChange()? InPreviewData->Details->PlayLength = InPreviewData->Details->ExportSettings.Range.Size(); InPreviewData->Details->NumberOfKeyFrames = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); // Update asset info (since we care about which trace range we use) InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh); } }); MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action); } // Set max range via timeline { const FText Label = FText::Format(LOCTEXT("SetExportRangeMaxLabel", "Set export range max at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime); const FText ToolTip = LOCTEXT("SetExportRangeMaxToolTip", "Sets the ExportRange's Max value using the current scrub frame's time."); FUIAction Action = FExecuteAction::CreateLambda([InPreviewData, InExportWindow]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; InPreviewData->Details->ExportSettings.Range.Max = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; // @todo: Should this just be done in PostEditChange()? InPreviewData->Details->PlayLength = InPreviewData->Details->ExportSettings.Range.Size(); InPreviewData->Details->NumberOfKeyFrames = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); // Update asset info (since we care about which trace range we use) InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh); } }); MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action); } // Set origin via timeline { const FText Label = FText::Format(LOCTEXT("SetThisFrameAsTheOriginLabel", "Set origin at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime); const FText ToolTip = LOCTEXT("SetExportOriginToolTip", "Sets the current scrub frame at the origin in baked out asset."); FUIAction Action = FExecuteAction::CreateLambda([InPreviewData]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; const double ScrubSampleTime = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; InPreviewData->Details->ExportSettings.bShouldForceOrigin = true; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(ScrubSampleTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); } }); MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action); } return MenuBuilder.MakeWidget().ToSharedPtr(); }) ] ] + SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) .Value(0.4f) [ SNew(SVerticalBox) // Trajectory Picker Row + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SHorizontalBox) // Trajectory to export label + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(6.0f, 3.0f) .AutoWidth() [ SNew(SRichTextBlock) .Text(LOCTEXT("TrajectoryPickerLabel", "Source")) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .ToolTipText(LOCTEXT("TrajectoryPickerTooltip", "Traced Skeletal Mesh Component to use as the export source for a sequence or trajectory.")) ] // Trajectory picker widget + SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() [ SAssignNew(TrajectoryPickerComboButton, SComboButton) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent) .OnMenuOpenChanged(this, &SExportTrajectoriesWindow::OnTrajectoryPickerMenuOpened) .ButtonContent() [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([this](){ return SelectedTrajectoryIndex == INDEX_NONE ? FText::FromName(NAME_None): FText::FromName(TrajectoryOwnerNames[SelectedTrajectoryIndex]); }) ] ] ] ] ] // Settings + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(0.6f) [ SNew(SBorder) .Padding(0) [ ExportDetailsView.ToSharedRef() ] ] // Warning +SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SWarningOrErrorBox) .Visibility_Lambda([this]{ return GetExportValidation() != EExportValidation::Valid ? EVisibility::Visible : EVisibility::Collapsed; }) .MessageStyle(EMessageStyle::Warning) .Message_Lambda([this] { return GetWarningMessage(); }) ] // Export + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .FillHeight(0.2f) .AutoHeight() [ SNew(SBorder) .Padding(6.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ExportButton, SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle(FAppStyle::Get(), "DialogButtonText") .ToolTipText(LOCTEXT("BakeTrajectoryButtonToolTip", "Bake out trajectory to the target asset")) .HAlign(HAlign_Center) .IsEnabled_Lambda([this]() { return GetExportValidation() == EExportValidation::Valid; }) .OnClicked_Lambda([this]() { // Export trajectories to assets. UTrajectoryExportOperation::ExportTrajectory(&Trajectories[SelectedTrajectoryIndex], ExportDetails->ExportSettings, ExportDetails->ExportAssetInfo, TrajectoryOwnerNames[SelectedTrajectoryIndex].ToString()); return FReply::Handled(); }) .Text(LOCTEXT("ExportLabel", "Export")) ] ] ] ] ]
939 Если (!Trajectories.IsEmpty())
942   Цикл — for (int i = 0; i < Trajectories.Num(); ++i)
944     Объявляет — const bool bHasAnyData = !Trajectories[i].Samples.IsEmpty() && !Trajectories[i].Poses.IsEmpty();
946     Если (bHasAnyData)
948       Записывает в SelectedTrajectoryIndex значение i
949       Выходит из ближайшего цикла или switch — break;
953   Если (SelectedTrajectoryIndex != INDEX_NONE)
955     Вызывает UpdateViewportAfterTrajectorySelection()
```

<a id="sym-216002"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270902

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 734 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270902(double NewSliderTimer, bool bIsScrubbing)
```

Лямбда AST · строки 734–739

```
733 Захват лямбды — [this]
735 Если (bIsScrubbing)
737   Вызывает Viewport->ResetPreviewSkeletalMesh()
```

<a id="sym-216003"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270a02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 741 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270a02()
```

Лямбда AST · строки 741–821

```
740 Захват лямбды — [InPreviewData = PreviewData, InExportWindow = this]
743 Если (!InPreviewData.IsValid() || !IsValid(InPreviewData->Details))
745   Возвращает TSharedPtr<SWidget>()
748 Объявляет — const int32 ScrubSampleIndex = GetSampleIndexFromTime(InPreviewData->Details->ExportSettings.FrameRate, InPreviewData->Timeline.ScrubTime, InPreviewData->OutputTrajectory.Samples.Num());
749 Объявляет — const double ScrubSampleTime = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time;
751 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
755 Объявляет — const FText Label = FText::Format(LOCTEXT("SetExportRangeMinLabel", "Set export range min at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime);
756 Объявляет — const FText ToolTip = LOCTEXT("SetExportRangeMinToolTip", "Sets the ExportRange's Min value using the current scrub frame's time.");
757 Объявляет — FUIAction Action = FExecuteAction::CreateLambda([InPreviewData, InExportWindow]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; InPreviewData->Details->ExportSettings.Range.Min = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; // @todo: Should this just be done in PostEditChange()? InPreviewData->Details->PlayLength = InPreviewData->Details->ExportSettings.Range.Size(); InPreviewData->Details->NumberOfKeyFrames = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); // Update asset info (since we care about which trace range we use) InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh); } });
774 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action)
779 Объявляет — const FText Label = FText::Format(LOCTEXT("SetExportRangeMaxLabel", "Set export range max at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime);
780 Объявляет — const FText ToolTip = LOCTEXT("SetExportRangeMaxToolTip", "Sets the ExportRange's Max value using the current scrub frame's time.");
781 Объявляет — FUIAction Action = FExecuteAction::CreateLambda([InPreviewData, InExportWindow]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; InPreviewData->Details->ExportSettings.Range.Max = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; // @todo: Should this just be done in PostEditChange()? InPreviewData->Details->PlayLength = InPreviewData->Details->ExportSettings.Range.Size(); InPreviewData->Details->NumberOfKeyFrames = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); // Update asset info (since we care about which trace range we use) InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh); } });
798 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action)
803 Объявляет — const FText Label = FText::Format(LOCTEXT("SetThisFrameAsTheOriginLabel", "Set origin at frame {0}* ({1}s)"), ScrubSampleIndex, ScrubSampleTime);
804 Объявляет — const FText ToolTip = LOCTEXT("SetExportOriginToolTip", "Sets the current scrub frame at the origin in baked out asset.");
805 Объявляет — FUIAction Action = FExecuteAction::CreateLambda([InPreviewData]() { if (IsValid(InPreviewData->Details)) { const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value; const double ScrubSampleTime = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time; InPreviewData->Details->ExportSettings.bShouldForceOrigin = true; InPreviewData->Details->ExportSettings.OriginTime = FMath::Clamp(ScrubSampleTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max); } });
817 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), Action)
820 Возвращает MenuBuilder.MakeWidget().ToSharedPtr()
```

<a id="sym-216004"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270b02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 758 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270b02()
```

Лямбда AST · строки 758–772

```
757 Захват лямбды — [InPreviewData, InExportWindow]
759 Если (IsValid(InPreviewData->Details))
761   Объявляет — const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value;
762   Записывает в InPreviewData->Details->ExportSettings.Range.Min значение InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time
765   Записывает в InPreviewData->Details->PlayLength значение InPreviewData->Details->ExportSettings.Range.Size()
766   Записывает в InPreviewData->Details->NumberOfKeyFrames значение InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value
767   Записывает в InPreviewData->Details->ExportSettings.OriginTime значение FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max)
770   Вызывает InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh)
```

<a id="sym-216005"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270c02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 782 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270c02()
```

Лямбда AST · строки 782–796

```
781 Захват лямбды — [InPreviewData, InExportWindow]
783 Если (IsValid(InPreviewData->Details))
785   Объявляет — const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value;
786   Записывает в InPreviewData->Details->ExportSettings.Range.Max значение InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time
789   Записывает в InPreviewData->Details->PlayLength значение InPreviewData->Details->ExportSettings.Range.Size()
790   Записывает в InPreviewData->Details->NumberOfKeyFrames значение InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Details->PlayLength).CeilToFrame().Value
791   Записывает в InPreviewData->Details->ExportSettings.OriginTime значение FMath::Clamp(InPreviewData->Details->ExportSettings.OriginTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max)
794   Вызывает InExportWindow->UpdateAssetInfo(InPreviewData->Details->ExportAssetInfo.Skeleton, InPreviewData->Details->ExportAssetInfo.SkeletalMesh)
```

<a id="sym-216006"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270d02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 806 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270a02::__anona7c6fb270d02()
```

Лямбда AST · строки 806–815

```
805 Захват лямбды — [InPreviewData]
807 Если (IsValid(InPreviewData->Details))
809   Объявляет — const int32 ScrubSampleIndex = InPreviewData->Details->ExportSettings.FrameRate.AsFrameTime(InPreviewData->Timeline.ScrubTime).FloorToFrame().Value;
810   Объявляет — const double ScrubSampleTime = InPreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time;
812   Записывает в InPreviewData->Details->ExportSettings.bShouldForceOrigin значение true
813   Записывает в InPreviewData->Details->ExportSettings.OriginTime значение FMath::Clamp(ScrubSampleTime, InPreviewData->Details->ExportSettings.Range.Min, InPreviewData->Details->ExportSettings.Range.Max)
```

<a id="sym-216007"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270e02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 873 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270e02()
```

Лямбда AST · строки 873–873

```
873 Захват лямбды — [this]
873 Возвращает SelectedTrajectoryIndex == INDEX_NONE ? FText::FromName(NAME_None): FText::FromName(TrajectoryOwnerNames[SelectedTrajectoryIndex])
```

<a id="sym-216008"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb270f02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 899 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb270f02
```

Лямбда AST · строки 899–899

```
899 Захват лямбды — [this]
899 Возвращает GetExportValidation() != EExportValidation::Valid ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-216009"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb271002

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 901 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb271002
```

Лямбда AST · строки 901–901

```
901 Захват лямбды — [this]
901 Возвращает GetWarningMessage()
```

<a id="sym-216010"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb271102

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 920 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb271102()
```

Лямбда AST · строки 920–922

```
919 Захват лямбды — [this]
921 Возвращает GetExportValidation() == EExportValidation::Valid
```

<a id="sym-216011"></a>

## SExportTrajectoriesWindow::Construct::__anona7c6fb271202

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 924 · function

```
SExportTrajectoriesWindow::Construct::__anona7c6fb271202()
```

Лямбда AST · строки 924–929

```
923 Захват лямбды — [this]
926 Вызывает UTrajectoryExportOperation::ExportTrajectory(&Trajectories[SelectedTrajectoryIndex], ExportDetails->ExportSettings, ExportDetails->ExportAssetInfo, TrajectoryOwnerNames[SelectedTrajectoryIndex].ToString())
928 Возвращает FReply::Handled()
```

<a id="sym-216012"></a>

## SExportTrajectoriesWindow::AddReferencedObjects

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 960 · function

```
void SExportTrajectoriesWindow::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ExportDetails. Сам вызов записан как отдельная инструкция.

AST · строки 960–963

```
962 Вызывает Collector.AddReferencedObject(ExportDetails)
```

<a id="sym-216013"></a>

## SExportTrajectoriesWindow::UpdateViewportAfterTrajectorySelection

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 965 · function

```
void SExportTrajectoriesWindow::UpdateViewportAfterTrajectorySelection()
```

AST · строки 965–1003

```
968 Вызывает ExportDetails->Reset()
969 Записывает в PreviewData->Details значение ExportDetails
972 Записывает в PreviewData->SourceIndex значение SelectedTrajectoryIndex
973 Записывает в PreviewData->Viewport.SourceSkeletalMeshInfo значение ImmutableState.SkeletalMeshInfos[SelectedTrajectoryIndex]
974 Записывает в PreviewData->Viewport.SourceSkeletalMeshComponentId значение ImmutableState.DebugInfos[SelectedTrajectoryIndex].OwnerId
977 Записывает в PreviewData->SourceTrajectories значение MakeConstArrayView(Trajectories)
980 Вызывает PreviewData->OutputTrajectory.Samples.Reset()
981 Вызывает PreviewData->OutputTrajectory.Poses.Reset()
982 Вызывает PreviewData->OutputTrajectory.TraceInfo.Reset()
983 Вызывает FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate(Trajectories[SelectedTrajectoryIndex], ExportDetails->ExportSettings.FrameRate, PreviewData->OutputTrajectory)
986 Если (!PreviewData->OutputTrajectory.Samples.IsEmpty())
988   Записывает в ExportDetails->ExportSettings.Range.Min значение PreviewData->OutputTrajectory.Samples[0].Time
989   Записывает в ExportDetails->ExportSettings.Range.Max значение PreviewData->OutputTrajectory.Samples.Last().Time
991   Записывает в ExportDetails->NumberOfKeyFrames значение PreviewData->OutputTrajectory.Samples.Num()
992   Записывает в ExportDetails->PlayLength значение ExportDetails->ExportSettings.Range.Size()
996 Вызывает UpdateAssetInfo(ExportDetails->ExportAssetInfo.Skeleton, ExportDetails->ExportAssetInfo.SkeletalMesh)
999 Вызывает PreviewViewportFocusOnTrajectory(PreviewData, Viewport->GetViewportClient())
1002 Вызывает Viewport->ResetPreviewSkeletalMesh()
```

<a id="sym-216014"></a>

## SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1005 · function

```
TSharedRef<SWidget> SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent()
```

AST · строки 1005–1042

```
1007 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1008 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
1010 Вызывает MenuBuilder.BeginSection(NAME_None, FText::GetEmpty())
1012 Цикл — for (int i = 0; i < TrajectoryOwnerNames.Num(); ++i)
1014   Объявляет — const bool bIsValidTrajectory = Trajectories[i].IsValid();
1015   Объявляет — const FText ToolTip = bIsValidTrajectory ? FText::FromName(TrajectoryOwnerNames[i]) : LOCTEXT("InvalidTrajectoryTooltip", "Invalid. Trajectory data is empty or there is a mismatch between poses and samples.");
1017   Объявляет — FUIAction UIAction;
1019   Записывает в UIAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([i, this]() { const bool bHasAnyData = !Trajectories[i].Samples.IsEmpty() && !Trajectories[i].Poses.IsEmpty(); return Trajectories[i].IsValid() && bHasAnyData; })
1025   Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateLambda([i, this]() { const int PrevSelectedTrajectoryIndex = SelectedTrajectoryIndex; SelectedTrajectoryIndex = i; if (PrevSelectedTrajectoryIndex != SelectedTrajectoryIndex && SelectedTrajectoryIndex != INDEX_NONE) { UpdateViewportAfterTrajectorySelection(); } })
1036   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(TrajectoryOwnerNames[i]), ToolTip, FSlateIcon(), UIAction)
1039 Вызывает MenuBuilder.EndSection()
1041 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-216015"></a>

## SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent::__anona7c6fb271302

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1020 · function

```
SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent::__anona7c6fb271302()
```

Лямбда AST · строки 1020–1023

```
1019 Захват лямбды — [i, this]
1021 Объявляет — const bool bHasAnyData = !Trajectories[i].Samples.IsEmpty() && !Trajectories[i].Poses.IsEmpty();
1022 Возвращает Trajectories[i].IsValid() && bHasAnyData
```

<a id="sym-216016"></a>

## SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent::__anona7c6fb271402

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1026 · function

```
SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent::__anona7c6fb271402()
```

Лямбда AST · строки 1026–1034

```
1025 Захват лямбды — [i, this]
1027 Объявляет — const int PrevSelectedTrajectoryIndex = SelectedTrajectoryIndex;
1028 Записывает в SelectedTrajectoryIndex значение i
1030 Если (PrevSelectedTrajectoryIndex != SelectedTrajectoryIndex && SelectedTrajectoryIndex != INDEX_NONE)
1032   Вызывает UpdateViewportAfterTrajectorySelection()
```

<a id="sym-216017"></a>

## SExportTrajectoriesWindow::OnTrajectoryPickerMenuOpened

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1044 · function

```
void SExportTrajectoriesWindow::OnTrajectoryPickerMenuOpened(bool bIsOpen)
```

AST · строки 1044–1050

```
1046 Если (!bIsOpen)
1048   Вызывает TrajectoryPickerComboButton->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-216018"></a>

## SExportTrajectoriesWindow::OnFinishedChangingExportSettingsSelectionProperties

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1052 · function

```
void SExportTrajectoriesWindow::OnFinishedChangingExportSettingsSelectionProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1052–1083

```
1054 Если (!PropertyChangedEvent.Property || PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
1056   Завершает вызов без значения
1059 Объявляет — const bool ChangedTargetFrameRate = PropertyChangedEvent.Property->GetName() == "FrameRate";
1060 Если (ChangedTargetFrameRate)
1063   Вызывает PreviewData->OutputTrajectory.Samples.Reset()
1064   Вызывает PreviewData->OutputTrajectory.Poses.Reset()
1067   Вызывает FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate(Trajectories[SelectedTrajectoryIndex], ExportDetails->ExportSettings.FrameRate, PreviewData->OutputTrajectory)
1070 Объявляет — const bool ChangedExportRange = PropertyChangedEvent.Property->GetName() == "Min" || PropertyChangedEvent.Property->GetName() == "Max";
1071 Если (ChangedExportRange && IsValid(PreviewData->Details))
1074   Записывает в PreviewData->Details->ExportSettings.Range.Min значение FMath::Clamp(PreviewData->Details->ExportSettings.Range.Min, 0, PreviewData->OutputTrajectory.Samples.Last().Time)
1075   Записывает в PreviewData->Details->ExportSettings.Range.Max значение FMath::Clamp(PreviewData->Details->ExportSettings.Range.Max, 0, PreviewData->OutputTrajectory.Samples.Last().Time)
1078   Записывает в PreviewData->Details->ExportSettings.OriginTime значение FMath::Clamp(PreviewData->Details->ExportSettings.OriginTime, PreviewData->Details->ExportSettings.Range.Min, PreviewData->Details->ExportSettings.Range.Max)
1081   Вызывает UpdateAssetInfo(ExportDetails->ExportAssetInfo.Skeleton, ExportDetails->ExportAssetInfo.SkeletalMesh)
```

<a id="sym-216019"></a>

## SExportTrajectoriesWindow::GetWarningMessage

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1085 · function

```
FText SExportTrajectoriesWindow::GetWarningMessage() const
```

AST · строки 1085–1100

```
1087 Объявляет — const EExportValidation ExportValidationState = GetExportValidation();
1089 Выбор ветви — switch (ExportValidationState)
1091   Ветка EExportValidation::MultipleTraceRanges
1091     Возвращает LOCTEXT("MultipleTraceRangeLabel", "Multiple trace ranges")
1092   Ветка EExportValidation::NoTrajectorySelected
1092     Возвращает LOCTEXT("NoTrajectorySelectedLabel", "No trajectory selected")
1093   Ветка EExportValidation::MissingAssetInfo
1093     Возвращает LOCTEXT("MissingAssetInfoLabel", "Missing asset information")
1094   Ветка EExportValidation::ExportPathIsInvalid
1094     Возвращает LOCTEXT("ExportPathIsInvalidLabel", "Invalid directory")
1095   Ветка EExportValidation::AssetAlreadyExists
1095     Возвращает LOCTEXT("AssetAlreadyExistsLabel", "Asset already exists")
1096   Ветка EExportValidation::Valid
1097   Ветка default
1098     Возвращает FText::GetEmpty()
```

<a id="sym-216020"></a>

## SExportTrajectoriesWindow::GetExportValidation

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1102 · function

```
SExportTrajectoriesWindow::EExportValidation SExportTrajectoriesWindow::GetExportValidation() const
```

AST · строки 1102–1140

```
1105 Если (PreviewData->OutputTrajectory.TraceInfo.Num() > 1)
1107   Объявляет — int MinIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Min, PreviewData->OutputTrajectory.Samples.Num());
1108   Объявляет — int MaxIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Max, PreviewData->OutputTrajectory.Samples.Num());
1110   Объявляет — FTrajectoryToolsLibrary::FRangeOverlapTestResult TestResult{};
1111   Вызывает FTrajectoryToolsLibrary::GetRangeOverlaps(PreviewData->OutputTrajectory, TRange<int32>{MinIndex, MaxIndex}, TestResult)
1113   Если (TestResult.bOverlaps && TestResult.Ranges.Num() > 1)
1115     Возвращает EExportValidation::MultipleTraceRanges
1119 Если (SelectedTrajectoryIndex == INDEX_NONE)
1121   Возвращает EExportValidation::NoTrajectorySelected
1124 Если (ExportDetails == nullptr || !ExportDetails->ExportAssetInfo.IsValid())
1126   Возвращает EExportValidation::MissingAssetInfo
1129 Если (!ExportDetails->ExportAssetInfo.IsExportPathValid())
1131   Возвращает EExportValidation::ExportPathIsInvalid
1134 Если (!ExportDetails->ExportSettings.bShouldOverwriteExistingFiles && ExportDetails->ExportAssetInfo.DoesAssetExistAtPath())
1136   Возвращает EExportValidation::AssetAlreadyExists
1139 Возвращает EExportValidation::Valid
```

<a id="sym-216021"></a>

## SExportTrajectoriesWindow::UpdateAssetInfo

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 1142 · function

```
void SExportTrajectoriesWindow::UpdateAssetInfo(FSoftObjectPath & OutSkeletonPath,FSoftObjectPath & OutSkeletalMeshPath) const
```

AST · строки 1142–1207

```
1144 Если (!ImmutableState.SkeletalMeshInfos.IsValidIndex(SelectedTrajectoryIndex) || !IRewindDebugger::Instance() || !IRewindDebugger::Instance()->GetAnalysisSession())
1146   Вызывает OutSkeletonPath.Reset()
1147   Вызывает OutSkeletalMeshPath.Reset()
1148   Завершает вызов без значения
1152 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
1153 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
1154 Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
1155 Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
1157 Если (GameplayProvider && AnimationProvider)
1160   Если (PreviewData->OutputTrajectory.TraceInfo.Num() > 1)
1162     Объявляет — int MinIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Min, PreviewData->OutputTrajectory.Samples.Num());
1163     Объявляет — int MaxIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Max, PreviewData->OutputTrajectory.Samples.Num());
1165     Объявляет — FTrajectoryToolsLibrary::FRangeOverlapTestResult TestResult{};
1166     Вызывает FTrajectoryToolsLibrary::GetRangeOverlaps(PreviewData->OutputTrajectory, TRange<int32>{MinIndex, MaxIndex}, TestResult)
1168     Если (TestResult.bOverlaps && TestResult.Ranges.Num() == 1)
1170       Объявляет — FSkeletalMeshInfo SkeletalMeshInfo = PreviewData->OutputTrajectory.TraceInfo.SkeletalMeshInfos[TestResult.Ranges.Last()];
1173       Если (SkeletalMeshInfo.SkeletonId != 0)
1175         Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
1176         Объявляет — const FObjectInfo& SkeletonObjectInfo = GameplayProvider->GetObjectInfo(SkeletalMeshInfo.SkeletonId);
1177         Записывает в OutSkeletonPath значение FSoftObjectPath(SkeletonObjectInfo.PathName)
1179         Завершает вызов без значения
1185   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
1186   Если (const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(ImmutableState.SkeletalMeshInfos[SelectedTrajectoryIndex].Id))
1188     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
1189     Если (const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(ImmutableState.SkeletalMeshInfos[SelectedTrajectoryIndex].Id))
1191       Записывает в OutSkeletalMeshPath значение FSoftObjectPath(SkeletalMeshObjectInfo->PathName)
1194       Если (SkeletalMeshInfo->SkeletonId != 0)
1196         Объявляет — const FObjectInfo& SkeletonObjectInfo = GameplayProvider->GetObjectInfo(SkeletalMeshInfo->SkeletonId);
1197         Записывает в OutSkeletonPath значение FSoftObjectPath(SkeletonObjectInfo.PathName)
1199         Завершает вызов без значения
1205 Вызывает OutSkeletonPath.Reset()
1206 Вызывает OutSkeletalMeshPath.Reset()
```

<a id="sym-216022"></a>

## FTrajectoryExportSettings::FTrajectoryExportSettings

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 25 · function

```
FTrajectoryExportSettings::FTrajectoryExportSettings()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Reset()
```

<a id="sym-216023"></a>

## FTrajectoryExportSettings::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 30 · function

```
bool FTrajectoryExportSettings::IsValid() const
```

AST · строки 30–37

```
32 Объявляет — const bool bValidFrameRate = FrameRate.IsValid();
33 Объявляет — const bool bValidRange = Range.IsValid() && Range.Size() != 0;
34 Объявляет — const bool bValidOriginTime = bShouldForceOrigin ? Range.Contains(OriginTime) : true;
36 Возвращает bValidFrameRate && bValidRange && bValidOriginTime
```

<a id="sym-216024"></a>

## FTrajectoryExportSettings::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 39 · function

```
void FTrajectoryExportSettings::Reset()
```

AST · строки 39–47

```
41 Записывает в FrameRate значение FFrameRate(30, 1)
42 Записывает в Range значение {0, 0}
43 Записывает в bShouldForceOrigin значение false
44 Записывает в OriginTime значение 0
45 Записывает в bShouldOverwriteExistingFiles значение false
46 Записывает в bShouldExportOnlyAnimatedBones значение true
```

<a id="sym-216025"></a>

## FTrajectoryExportAssetInfo::IsExportPathValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 49 · function

```
bool FTrajectoryExportAssetInfo::IsExportPathValid() const
```

AST · строки 49–77

```
51 Объявляет — FString ObjectPath = FolderPath.Path / AssetName;
53 Объявляет — static const FString GameDir = TEXT("/Game/");
54 Объявляет — static const FString EngineDir = TEXT("/Engine/");
55 Объявляет — static const FString PluginsDir = TEXT("/Plugins/");
57 Объявляет — bool bDirectoryExists = true;
59 Если (ObjectPath.StartsWith(GameDir))
61   Объявляет — FString ProjectDir = FPaths::ProjectDir();
62   Объявляет — const FString RelativeAssetFilename = FPaths::Combine(FPaths::ProjectContentDir(), ObjectPath.Replace(*GameDir, TEXT("")));
63   Объявляет — const FString RelativeAssetPath = FPaths::GetPath(RelativeAssetFilename);
65   Записывает в bDirectoryExists значение FPaths::DirectoryExists(FPaths::ConvertRelativePathToFull(RelativeAssetPath))
67 Иначе
67   Если (ObjectPath.StartsWith(EngineDir))
69     Объявляет — FString ProjectDir = FPaths::ProjectDir();
70     Объявляет — const FString RelativeAssetFilename = FPaths::Combine(FPaths::EngineContentDir(), ObjectPath.Replace(*EngineDir, TEXT("")));
71     Объявляет — const FString RelativeAssetPath = FPaths::GetPath(RelativeAssetFilename);
73     Записывает в bDirectoryExists значение FPaths::DirectoryExists(FPaths::ConvertRelativePathToFull(RelativeAssetPath))
76 Возвращает bDirectoryExists
```

<a id="sym-216026"></a>

## FTrajectoryExportAssetInfo::DoesAssetExistAtPath

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 79 · function

```
bool FTrajectoryExportAssetInfo::DoesAssetExistAtPath() const
```

AST · строки 79–88

```
81 Объявляет — FString ObjectPath = FolderPath.Path / AssetName;
83 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
84 Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
85 Объявляет — const bool bAssetExists = AssetData.IsValid();
87 Возвращает bAssetExists
```

<a id="sym-216027"></a>

## FTrajectoryExportAssetInfo::CanCreateAsset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 90 · function

```
bool FTrajectoryExportAssetInfo::CanCreateAsset() const
```

AST · строки 90–93

```
92 Возвращает IsExportPathValid() && !DoesAssetExistAtPath()
```

<a id="sym-216028"></a>

## FTrajectoryExportAssetInfo::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 95 · function

```
void FTrajectoryExportAssetInfo::Reset()
```

AST · строки 95–101

```
97 Записывает в AssetName значение ""
98 Записывает в FolderPath.Path значение TEXT("")
99 Вызывает Skeleton.Reset()
100 Вызывает SkeletalMesh.Reset()
```

<a id="sym-216029"></a>

## FTrajectoryExportAssetInfo::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 103 · function

```
bool FTrajectoryExportAssetInfo::IsValid() const
```

AST · строки 103–106

```
105 Возвращает Skeleton.IsAsset() && SkeletalMesh.IsAsset() && !AssetName.IsEmpty() && !FolderPath.Path.IsEmpty()
```

<a id="sym-216030"></a>

## FTrajectoryExportContext::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 108 · function

```
void FTrajectoryExportContext::Reset()
```

AST · строки 108–114

```
110 Вызывает Settings.Reset()
111 Вызывает AssetInfo.Reset()
112 Вызывает SourceObjectName.Reset()
113 Записывает в Data значение nullptr
```

<a id="sym-216031"></a>

## FTrajectoryExportContext::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 116 · function

```
bool FTrajectoryExportContext::IsValid() const
```

AST · строки 116–119

```
118 Возвращает Settings.IsValid() && AssetInfo.IsValid() && Data != nullptr
```

<a id="sym-216032"></a>

## UTrajectoryExportOperation::ExportTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 121 · function

```
void UTrajectoryExportOperation::ExportTrajectory(FGameplayTrajectory * InTrajectory,const FTrajectoryExportSettings & InSettings,const FTrajectoryExportAssetInfo & InAssetInfo,const FString & InSourceObjectName)
```

AST · строки 121–132

```
123 Объявляет — FTrajectoryExportContext Context;
124 Записывает в Context.Data значение InTrajectory
125 Записывает в Context.Settings значение InSettings
126 Записывает в Context.AssetInfo значение InAssetInfo
127 Записывает в Context.SourceObjectName значение InSourceObjectName
130 Объявляет — const TStrongObjectPtr BatchOperation(NewObject<UTrajectoryExportOperation>());
131 Вызывает BatchOperation->Run(Context)
```

<a id="sym-216033"></a>

## UTrajectoryExportOperation::Run

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 134 · function

```
void UTrajectoryExportOperation::Run(const FTrajectoryExportContext & Context)
```

AST · строки 134–159

```
136 Вызывает Reset()
141 Объявляет — constexpr int32 NumProgressSteps = 6;
142 Объявляет — FScopedSlowTask Progress(NumProgressSteps, LOCTEXT("ExportingOperationProgress", "Exporting assets..."));
145 Объявляет — constexpr bool bShowCancelButton = true;
146 Вызывает Progress.MakeDialog(bShowCancelButton)
149 Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("TrajectoryExportOperation"), LOCTEXT("TrajectoryExportOperationTransaction", "Exporting trajectories"), nullptr)
152 Вызывает GenerateAssets(Context, Progress)
153 Вызывает ExportDataToAssets(Context, Progress)
154 Вызывает NotifyUserOfResults(Context, Progress)
155 Вызывает CleanupIfCancelled(Progress)
158 Вызывает ActiveTransaction.Reset()
```

<a id="sym-216034"></a>

## UTrajectoryExportOperation::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 161 · function

```
void UTrajectoryExportOperation::Reset()
```

AST · строки 161–166

```
163 Записывает в AssetToProcess значение nullptr
164 Записывает в GeneratedAsset значение nullptr
165 Вызывает ActiveTransaction.Reset()
```

<a id="sym-216035"></a>

## UTrajectoryExportOperation::GenerateAssets

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 168 · function

```
void UTrajectoryExportOperation::GenerateAssets(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress)
```

AST с фрагментами · строки 168–237

```
170 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("ExportOperationProgress_GenerateAssets", "Generating asset(s)..."))
172 Объявляет — FString FinalPackageName;
173 Объявляет — FString FinalAssetName;
175 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
179 Объявляет — FString PackagePath = Context.AssetInfo.FolderPath.Path.IsEmpty() ? TEXT("/Game") : Context.AssetInfo.FolderPath.Path;
180 Объявляет — FString BasePackagePath = Context.AssetInfo.FolderPath.Path + "/";
182 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackagePath, Context.AssetInfo.AssetName, FinalPackageName,FinalAssetName)
186 Если (Context.Settings.bShouldOverwriteExistingFiles)
188   Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *FinalPackageName);
189   Объявляет — UAnimSequence* ExistingObject = Cast<UAnimSequence>(StaticFindObject(UAnimSequence::StaticClass(), ExistingPackage, *FinalAssetName));
191   Если (ExistingObject)
194     Записывает в AssetToProcess значение ExistingObject
195     Завершает вызов без значения
199 Если (FinalPackageName.EndsWith(FinalAssetName))
201   Записывает в FinalPackageName значение FinalPackageName.LeftChop(FinalAssetName.Len() + 1)
205 Объявляет — USkeleton* Skeleton = TSoftObjectPtr<USkeleton>(Context.AssetInfo.Skeleton).LoadSynchronous();
206 Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(Context.AssetInfo.SkeletalMesh).LoadSynchronous();
208 Объявляет — const bool bIsSkeletalMeshValid = IsValid(SkeletalMesh);
209 Объявляет — const bool bIsSkeletonValid = IsValid(SkeletalMesh);
211 Если (!bIsSkeletonValid && bIsSkeletalMeshValid)
213   Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
215 Иначе
215   Если (!bIsSkeletalMeshValid && bIsSkeletonValid)
217     Записывает в SkeletalMesh значение Skeleton->GetPreviewMesh()
219   Иначе
219     Если (!bIsSkeletalMeshValid && !bIsSkeletonValid)
221       Вызывает checkNoEntry()
225 Объявляет — UAnimSequenceFactory* Factory = NewObject<UAnimSequenceFactory>();
226 Записывает в Factory->TargetSkeleton значение Skeleton
227 Записывает в Factory->PreviewSkeletalMesh значение SkeletalMesh
228 Объявляет — UAnimSequence* NewAsset = Cast<UAnimSequence>(AssetToolsModule.Get().CreateAsset(*FinalAssetName, *FinalPackageName/* FPackageName::GetLongPackagePath(FinalPackageName)*/, UAnimSequence::StaticClass(), Factory));
230 Объявляет — check(IsValid(NewAsset))
232 Записывает в GeneratedAsset значение NewAsset
233 Записывает в AssetToProcess значение GeneratedAsset
236 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
```

<a id="sym-216036"></a>

## UTrajectoryExportOperation::ExportDataToAssets

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 239 · function

```
void UTrajectoryExportOperation::ExportDataToAssets(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress) const
```

AST · строки 239–462

```
242 Если (!AssetToProcess.IsValid() || !IsValid(AssetToProcess.Get()))
244   Завершает вызов без значения
248 Объявляет — USkeleton* Skeleton = TSoftObjectPtr<USkeleton>(Context.AssetInfo.Skeleton).LoadSynchronous();
249 Если (!IsValid(Skeleton) || Skeleton->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
251   Завершает вызов без значения
255 Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(Context.AssetInfo.SkeletalMesh).LoadSynchronous();
256 Если (!IsValid(SkeletalMesh) || SkeletalMesh->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
258   Завершает вызов без значения
262 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
263 Если (RefSkeleton.GetRawBoneNum() == 0)
265   Завершает вызов без значения
269 Объявляет — const FGameplayTrajectory& RawTrajectory = *Context.Data;
270 Если (RawTrajectory.Samples.Num() != RawTrajectory.Poses.Num())
272   Завершает вызов без значения
276 Если (RawTrajectory.Samples.IsEmpty())
278   Завершает вызов без значения
282 Объявляет — FGameplayTrajectory FinalTrajectory = {};
284 Если (Progress.ShouldCancel())
286   Завершает вызов без значения
289 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("ExportOperationProgress_RawTrajectory", "Transforming raw trajectory to match specified export settings..."))
290 Вызывает FTrajectoryToolsLibrary::TransformTrajectoryToMatchExportSettings(RawTrajectory, Context.Settings, FinalTrajectory)
295 Если (Progress.ShouldCancel())
297   Завершает вызов без значения
300 Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ExportOperationProgress_PreparingAsset", "Preparing asset: {0}"), FText::FromString(*AssetToProcess->GetName())))
303 Вызывает AssetToProcess->Modify(true)
307 Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_ModifyAnimSequence", "Applying Skeleton to Animation Sequence(s)"));
309 Вызывает AssetToProcess->SetSkeleton(Skeleton)
310 Вызывает AssetToProcess->SetPreviewMesh(Skeleton->GetPreviewMesh())
311 Записывает в AssetToProcess->bEnableRootMotion значение true
314 Объявляет — const bool bShouldTransact = GeneratedAsset == nullptr;
315 Объявляет — IAnimationDataController& Controller = AssetToProcess->GetController();
316 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("ExportTrajectoryConfigureAsset_Bracket", "Configure new animation sequence"), bShouldTransact);
319 Вызывает Controller.InitializeModel()
320 Вызывает AssetToProcess->ResetAnimation()
323 Вызывает Controller.SetFrameRate(Context.Settings.FrameRate)
324 Вызывает Controller.SetNumberOfFrames(FinalTrajectory.Samples.Num() - 1)
327 Записывает в AssetToProcess->ImportFileFramerate значение static_cast<float>(Context.Settings.FrameRate.AsDecimal())
328 Записывает в AssetToProcess->ImportResampleFramerate значение static_cast<int32>(Context.Settings.FrameRate.AsInterval())
331 Объявляет — const int32 NumBones = RefSkeleton.GetRefBonePose().Num();
332 Объявляет — const TArray<FTransform>& RefBonePose = RefSkeleton.GetRefBonePose();
333 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
335   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
336   Вызывает Controller.AddBoneCurve(BoneName)
337   Вызывает Controller.SetBoneTrackKeys(BoneName, { FVector3f(RefBonePose[BoneIndex].GetTranslation()), FVector3f(RefBonePose[BoneIndex].GetTranslation()) }, { FQuat4f(RefBonePose[BoneIndex].GetRotation()), FQuat4f(RefBonePose[BoneIndex].GetRotation()) }, { FVector3f(RefBonePose[BoneIndex].GetScale3D()), FVector3f(RefBonePose[BoneIndex].GetScale3D()) })
340 Вызывает Controller.NotifyPopulated()
344 Объявляет — const TArray<TArray<FTransform>> & ComponentSpacePoses = FinalTrajectory.Poses;
345 Объявляет — TArray<TArray<FTransform>> LocalSpacePoses = ComponentSpacePoses;
349 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("ExportOperationProgress_ConvertingToLocalSpace", "Converting trajectory data to local space..."))
351 Объявляет — const bool bShouldTransact = GeneratedAsset == nullptr;
352 Объявляет — IAnimationDataController& Controller = AssetToProcess->GetController();
353 Вызывает Controller.OpenBracket(LOCTEXT("ExportTrajectoryConvertPosesToLocalSpace_Bracket", "Convert recorded poses to local space"), bShouldTransact)
356 Цикл — for (int32 PoseIndex = 0; PoseIndex < ComponentSpacePoses.Num(); ++PoseIndex)
358   Если (Progress.ShouldCancel())
360     Вызывает Controller.CloseBracket(bShouldTransact)
361     Завершает вызов без значения
364   Объявляет — const int32 NumBones = ComponentSpacePoses[PoseIndex].Num();
367   Цикл — for (int32 BoneIndex = NumBones - 1; BoneIndex > 0; --BoneIndex)
370     Если (BoneIndex >= RefSkeleton.GetRefBonePose().Num())
372       Переходит к следующей итерации — continue;
375     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
376     Если (ParentIndex != INDEX_NONE)
378       Записывает в LocalSpacePoses[PoseIndex][BoneIndex] значение LocalSpacePoses[PoseIndex][BoneIndex].GetRelativeTransform(LocalSpacePoses[PoseIndex][ParentIndex])
383 Вызывает Controller.CloseBracket(bShouldTransact)
388 Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ExportOperationProgress_OutputtingDataToAsset ", "Outputting trajectory data to asset: {0}"), FText::FromString(*AssetToProcess->GetName())))
390 Объявляет — const bool bShouldTransact = GeneratedAsset == nullptr;
391 Объявляет — IAnimationDataController& Controller = AssetToProcess->GetController();
392 Вызывает Controller.OpenBracket(LOCTEXT("ExportTrajectoryToAnimSequence_Bracket", "Export data to anim sequence"), bShouldTransact)
395 Объявляет — const FName RootBoneName = RefSkeleton.GetBoneName(0);
397 Объявляет — const int32 NumOfKeys = FinalTrajectory.Samples.Num();
400 Объявляет — TArray<FName> BoneTrackNames;
401 Вызывает Controller.GetModel()->GetBoneTrackNames(BoneTrackNames)
403 Цикл — for (int32 BoneTrackIndex = 0; BoneTrackIndex < BoneTrackNames.Num(); ++BoneTrackIndex)
405   Если (Progress.ShouldCancel())
407     Вызывает Controller.CloseBracket(bShouldTransact)
408     Завершает вызов без значения
411   Объявляет — const FName & TrackName = BoneTrackNames[BoneTrackIndex];
412   Объявляет — const bool bIsRootBone = RootBoneName == TrackName;
415   Объявляет — FRawAnimSequenceTrack RawTrack;
416   Вызывает RawTrack.PosKeys.SetNum(NumOfKeys)
417   Вызывает RawTrack.RotKeys.SetNum(NumOfKeys)
418   Вызывает RawTrack.ScaleKeys.SetNum(NumOfKeys)
420   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumOfKeys; KeyIndex++)
422     Если (bIsRootBone)
424       Объявляет — const FQuat& DoubleQuat = FinalTrajectory.Samples[KeyIndex].Orientation;
425       Объявляет — const FVector& DoubleVec = FinalTrajectory.Samples[KeyIndex].Position;
427       Записывает в RawTrack.PosKeys[KeyIndex] значение FVector3f(DoubleVec.X, DoubleVec.Y, DoubleVec.Z)
428       Записывает в RawTrack.RotKeys[KeyIndex] значение FQuat4f(DoubleQuat.X, DoubleQuat.Y, DoubleQuat.Z, DoubleQuat.W)
429       Записывает в RawTrack.ScaleKeys[KeyIndex] значение FVector3f(1.0f, 1.0f, 1.0f)
431     Иначе
433       Объявляет — const int32 TrackNameToBoneIndex = RefSkeleton.FindBoneIndex(TrackName);
435       Если (TrackNameToBoneIndex != INDEX_NONE && LocalSpacePoses[KeyIndex].IsValidIndex(TrackNameToBoneIndex))
437         Записывает в RawTrack.PosKeys[KeyIndex].X значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetTranslation().X
438         Записывает в RawTrack.PosKeys[KeyIndex].Y значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetTranslation().Y
439         Записывает в RawTrack.PosKeys[KeyIndex].Z значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetTranslation().Z
441         Записывает в RawTrack.RotKeys[KeyIndex].W значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetRotation().W
442         Записывает в RawTrack.RotKeys[KeyIndex].X значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetRotation().X
443         Записывает в RawTrack.RotKeys[KeyIndex].Y значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetRotation().Y
444         Записывает в RawTrack.RotKeys[KeyIndex].Z значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetRotation().Z
446         Записывает в RawTrack.ScaleKeys[KeyIndex].X значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetScale3D().X
447         Записывает в RawTrack.ScaleKeys[KeyIndex].Y значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetScale3D().Y
448         Записывает в RawTrack.ScaleKeys[KeyIndex].Z значение LocalSpacePoses[KeyIndex][TrackNameToBoneIndex].GetScale3D().Z
454   Вызывает Controller.SetBoneTrackKeys(TrackName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys, bShouldTransact)
458 Вызывает Controller.NotifyPopulated()
460 Вызывает Controller.CloseBracket(bShouldTransact)
```

<a id="sym-216037"></a>

## UTrajectoryExportOperation::NotifyUserOfResults

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 465 · function

```
void UTrajectoryExportOperation::NotifyUserOfResults(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress) const
```

AST · строки 465–521

```
467 Если (!AssetToProcess.IsValid() || !IsValid(AssetToProcess.Get()))
469   Завершает вызов без значения
473 Объявляет — constexpr float NotificationDuration = 5.0f;
474 Если (Progress.ShouldCancel())
476   Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("ExportOperationProgress_Cancelled", "Cancelled.")))
479   Объявляет — FNotificationInfo Notification(FText::GetEmpty());
480   Записывает в Notification.ExpireDuration значение NotificationDuration
481   Записывает в Notification.Text значение FText(LOCTEXT("CancelledExportOperation_NotificationTitle", "Export trajectory cancelled."))
483   Объявляет — TSharedPtr<SNotificationItem> NotificationWidget = FSlateNotificationManager::Get().AddNotification(Notification);
484   Вызывает NotificationWidget->SetCompletionState(SNotificationItem::CS_Fail)
486 Иначе
488   Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("ExportOperationProgress_Completed", "Export trajectory complete!")))
491   Если (GeneratedAsset.IsValid())
493     Вызывает UE_LOGF(LogTemp, Display, "Export trajectory - New Asset Created: %ls", *GeneratedAsset->GetName())
495   Иначе
497     Вызывает UE_LOGF(LogTemp, Display, "Export trajectory - Asset Modified: %ls", *AssetToProcess->GetName())
501   Объявляет — FNotificationInfo Notification(FText::GetEmpty());
502   Записывает в Notification.ExpireDuration значение NotificationDuration
503   Записывает в Notification.ExpireDuration значение 10.f
504   Записывает в Notification.Hyperlink значение FSimpleDelegate::CreateLambda([Asset = GeneratedAsset]() { // Select all new assets and show them in the content browser. const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); TArray<FAssetData> NewAssetsData = { Asset.Get() }; ContentBrowserModule.Get().SyncBrowserToAssets(NewAssetsData); })
512   Записывает в Notification.HyperlinkText значение LOCTEXT("OpenGeneratedAssetFromTrajectory", "Browse to asset")
513   Записывает в Notification.Text значение FText::Format( LOCTEXT("CompletedExportingTrajectoryNotification", "{0}'s trajectory data was exported to {1} animation sequence."), FText::FromString(Context.SourceObjectName), FText::FromString(*AssetToProcess->GetName()))
518   Объявляет — TSharedPtr<SNotificationItem> NotificationWidget = FSlateNotificationManager::Get().AddNotification(Notification);
519   Вызывает NotificationWidget->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-216038"></a>

## UTrajectoryExportOperation::NotifyUserOfResults::__anon4306f7a50102

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 505 · function

```
UTrajectoryExportOperation::NotifyUserOfResults::__anon4306f7a50102()
```

Лямбда AST · строки 505–510

```
504 Захват лямбды — [Asset = GeneratedAsset]
507 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
508 Объявляет — TArray<FAssetData> NewAssetsData = { Asset.Get() };
509 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(NewAssetsData)
```

<a id="sym-216039"></a>

## UTrajectoryExportOperation::CleanupIfCancelled

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryExportOperation.cpp, строка 523 · function

```
void UTrajectoryExportOperation::CleanupIfCancelled(const FScopedSlowTask & Progress) const
```

AST · строки 523–550

```
525 Если (!Progress.ShouldCancel())
527   Завершает вызов без значения
531 Если (ActiveTransaction.IsValid())
534   Вызывает GUndo->Apply()
535   Вызывает ActiveTransaction->Cancel()
539 Если (GeneratedAsset.IsValid())
542   Вызывает FAssetRegistryModule::AssetDeleted(GeneratedAsset.Get())
545   Вызывает GeneratedAsset->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
547   Вызывает GeneratedAsset->MarkAsGarbage()
548   Вызывает ObjectTools::DeleteAssets({ GeneratedAsset.Get() }, false)
```

<a id="sym-216040"></a>

## FTrajectoryToolsLibrary::GetRangeOverlaps

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 16 · function

```
void FTrajectoryToolsLibrary::GetRangeOverlaps(const FGameplayTrajectory & InTrajectory,const TRange<int32> & InSampleRange,FRangeOverlapTestResult & InOutOverlapResult)
```

AST · строки 16–34

```
18 Объявляет — int OverlapCount = 0;
20 Если (!InTrajectory.TraceInfo.IsEmpty() && !InTrajectory.Samples.IsEmpty() && !InSampleRange.IsEmpty() && !InSampleRange.IsDegenerate())
22   Цикл — for (int i = 0; i < InTrajectory.TraceInfo.Num(); ++i)
24     Если (bool bOverlaps = InTrajectory.TraceInfo.Ranges[i].Overlaps(InSampleRange))
26       Записывает в InOutOverlapResult.bOverlaps значение bOverlaps
27       Вызывает InOutOverlapResult.Ranges.Push(i)
28       Операция — ++OverlapCount
33 Вызывает ensureMsgf(OverlapCount <= 2, TEXT("This function should only be called where we know only two range are possibly overlapping"))
```

<a id="sym-216041"></a>

## FTrajectoryToolsLibrary::GetSampleIndicesForMatchedSampleTime

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 36 · function

```
void FTrajectoryToolsLibrary::GetSampleIndicesForMatchedSampleTime(const FGameplayTrajectory & InTrajectory,double InRequestedSampleTime,TPair<int32,int32> & OutMatchedSampleIndicesRange)
```

AST с фрагментами · строки 36–54

```
38 Если (!InTrajectory.Samples.IsEmpty())
40   Записывает в InRequestedSampleTime значение FMath::Clamp(InRequestedSampleTime, 0, InTrajectory.Samples.Last().Time)
42   Объявляет — const int32 EndSampleIndex = Algo::LowerBoundBy(InTrajectory.Samples, InRequestedSampleTime, &FGameplayTrajectory::FSample::Time);
43   Вызывает check(EndSampleIndex < InTrajectory.Samples.Num())
44   Объявляет — const int32 StartSampleIndex = FMath::Clamp(EndSampleIndex - 1, 0, InTrajectory.Samples.Num() - 1);
46   Записывает в OutMatchedSampleIndicesRange.Get<0>() значение StartSampleIndex
47   Записывает в OutMatchedSampleIndicesRange.Get<1>() значение EndSampleIndex
49 Иначе
51   Записывает в OutMatchedSampleIndicesRange.Get<0>() значение INDEX_NONE
52   Записывает в OutMatchedSampleIndicesRange.Get<1>() значение INDEX_NONE
```

<a id="sym-216042"></a>

## FTrajectoryToolsLibrary::GetTransformAtTimeInTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 56 · function

```
bool FTrajectoryToolsLibrary::GetTransformAtTimeInTrajectory(const FGameplayTrajectory & InTrajectory,double InRequestedTime,FTransform & OuTransform)
```

AST · строки 56–87

```
59 Объявляет — TPair<int32, int32> IndicesRangeThatMatchRequestedTime = { INDEX_NONE, INDEX_NONE };
60 Вызывает GetSampleIndicesForMatchedSampleTime(InTrajectory, InRequestedTime, IndicesRangeThatMatchRequestedTime)
63 Если (IndicesRangeThatMatchRequestedTime.Get<0>() == INDEX_NONE || IndicesRangeThatMatchRequestedTime.Get<1>() == INDEX_NONE)
65   Возвращает false
69 Если (IndicesRangeThatMatchRequestedTime.Get<0>() == IndicesRangeThatMatchRequestedTime.Get<1>())
71   Объявляет — const FGameplayTrajectory::FSample& Sample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<0>()];
73   Записывает в OuTransform значение FTransform(Sample.Orientation, Sample.Position)
76 Иначе
78   Объявляет — const FGameplayTrajectory::FSample& StartSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<0>()];
79   Объявляет — const FGameplayTrajectory::FSample& EndSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<1>()];
81   Объявляет — const double Alpha = (InRequestedTime - StartSample.Time) / (EndSample.Time - StartSample.Time);
83   Записывает в OuTransform значение FTransform(FQuat::Slerp(StartSample.Orientation, EndSample.Orientation, Alpha), FMath::Lerp(StartSample.Position, EndSample.Position, Alpha))
86 Возвращает true
```

<a id="sym-216043"></a>

## FTrajectoryToolsLibrary::GetPoseAtTimeInTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 89 · function

```
bool FTrajectoryToolsLibrary::GetPoseAtTimeInTrajectory(const FGameplayTrajectory & InTrajectory,double InRequestedTime,TArray<FTransform> & OutCSPose)
```

AST · строки 89–157

```
92 Объявляет — TPair<int32, int32> IndicesRangeThatMatchRequestedTime = { INDEX_NONE, INDEX_NONE };
93 Вызывает GetSampleIndicesForMatchedSampleTime(InTrajectory, InRequestedTime, IndicesRangeThatMatchRequestedTime)
96 Если (IndicesRangeThatMatchRequestedTime.Get<0>() == INDEX_NONE || IndicesRangeThatMatchRequestedTime.Get<1>() == INDEX_NONE)
98   Возвращает false
102 Вызывает OutCSPose.SetNumZeroed(InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<0>()].Num())
105 Если (IndicesRangeThatMatchRequestedTime.Get<0>() == IndicesRangeThatMatchRequestedTime.Get<1>())
107   Объявляет — const TArray<FTransform>& Pose = InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<0>()];
109   Цикл — for (int i = 0; i < Pose.Num(); ++i)
111     Записывает в OutCSPose[i] значение Pose[i]
115 Иначе
117   Объявляет — FRangeOverlapTestResult TestResult{};
118   Вызывает GetRangeOverlaps(InTrajectory, TRange<int32>(IndicesRangeThatMatchRequestedTime.Key, IndicesRangeThatMatchRequestedTime.Value), TestResult)
120   Если (TestResult.bOverlaps && TestResult.Ranges.Num() == 2)
122     Объявляет — const FGameplayTrajectory::FSample& StartSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<0>()];
123     Объявляет — const FGameplayTrajectory::FSample& EndSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<1>()];
125     Объявляет — const TArray<FTransform>& StartPose = InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<0>()];
126     Объявляет — const TArray<FTransform>& EndPose = InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<1>()];
128     Если (FMath::Abs(StartSample.Time - InRequestedTime) < FMath::Abs(EndSample.Time - InRequestedTime))
130       Записывает в OutCSPose значение StartPose
132     Иначе
134       Записывает в OutCSPose значение EndPose
137     Возвращает true
140   Объявляет — const TArray<FTransform>& StartPose = InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<0>()];
141   Объявляет — const TArray<FTransform>& EndPose = InTrajectory.Poses[IndicesRangeThatMatchRequestedTime.Get<1>()];
145   Объявляет — const FGameplayTrajectory::FSample& StartSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<0>()];
146   Объявляет — const FGameplayTrajectory::FSample& EndSample = InTrajectory.Samples[IndicesRangeThatMatchRequestedTime.Get<1>()];
148   Объявляет — const double Alpha = (InRequestedTime - StartSample.Time) / (EndSample.Time - StartSample.Time);
150   Цикл — for (int i = 0; i < StartPose.Num(); ++i)
152     Вызывает OutCSPose[i].Blend(StartPose[i], EndPose[i], Alpha)
156 Возвращает true
```

<a id="sym-216044"></a>

## FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 159 · function

```
void FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate(const FGameplayTrajectory & InTrajectory,FFrameRate InFrameRate,FGameplayTrajectory & OutFrameMatchedTrajectory)
```

AST с фрагментами · строки 159–226

```
161 Вызывает check(InTrajectory.Samples.Num() == InTrajectory.Poses.Num())
163 Если (!InTrajectory.Samples.IsEmpty())
165   Если (InTrajectory.Samples.Num() == 1)
168     Записывает в OutFrameMatchedTrajectory.Samples значение InTrajectory.Samples
169     Записывает в OutFrameMatchedTrajectory.Poses значение InTrajectory.Poses
170     Записывает в OutFrameMatchedTrajectory.TraceInfo значение InTrajectory.TraceInfo
172   Иначе
174     Объявляет — const double TrajectoryPlayLength = InTrajectory.Samples.Num() == 1 ? InTrajectory.Samples[0].Time : InTrajectory.Samples.Last().Time - InTrajectory.Samples[0].Time;
175     Объявляет — const double TrajectorySampleRate = InFrameRate.AsInterval();
176     Объявляет — const int32 TotalSamples = InFrameRate.AsFrameTime(TrajectoryPlayLength).CeilToFrame().Value;
178     Вызывает checkf(TotalSamples > 0, TEXT("Total output of samples is zero or less."))
181     Вызывает OutFrameMatchedTrajectory.Samples.Reset(TotalSamples)
182     Вызывает OutFrameMatchedTrajectory.Poses.Reset(TotalSamples)
183     Вызывает OutFrameMatchedTrajectory.TraceInfo.Reset(InTrajectory.TraceInfo.Num())
186     Цикл — for (int32 i = 0; i < InTrajectory.TraceInfo.Num(); ++i)
188       Объявляет — const int LowerBound = InTrajectory.TraceInfo.Ranges[i].GetLowerBoundValue();
189       Объявляет — const int UpperBound = InTrajectory.TraceInfo.Ranges[i].GetUpperBoundValue();
191       Объявляет — const double LowerBoundSampleTime = InTrajectory.Samples[LowerBound].Time;
192       Объявляет — const double UpperBoundSampleTime = InTrajectory.Samples[UpperBound].Time;
194       Объявляет — const int FrameMatchedLowerBoundIndex = FMath::Clamp(InFrameRate.AsFrameTime(LowerBoundSampleTime).FloorToFrame().Value, 0, TotalSamples - 1);
195       Объявляет — const int FrameMatchedUpperBoundIndex = FMath::Clamp(InFrameRate.AsFrameTime(UpperBoundSampleTime).FloorToFrame().Value, 0, TotalSamples - 1);
197       Вызывает OutFrameMatchedTrajectory.TraceInfo.Ranges.Emplace(TRangeBound<int32>::Inclusive(FrameMatchedLowerBoundIndex), TRangeBound<int32>::Inclusive(FrameMatchedUpperBoundIndex))
198       Вызывает OutFrameMatchedTrajectory.TraceInfo.SkeletalMeshInfos.Push(InTrajectory.TraceInfo.SkeletalMeshInfos[i])
201     Цикл — for (int32 OutSampleIndex = 0; OutSampleIndex < TotalSamples; ++OutSampleIndex)
203       Объявляет — const double RequestedSampleTime = FMath::Clamp(static_cast<double>(OutSampleIndex) * TrajectorySampleRate, 0.0f, TrajectoryPlayLength);
205       Объявляет — FTransform SampleTransform;
206       Объявляет — check(GetTransformAtTimeInTrajectory(InTrajectory, RequestedSampleTime, SampleTransform))
208       Вызывает OutFrameMatchedTrajectory.Samples.AddDefaulted()
209       Объявляет — FGameplayTrajectory::FSample& TimeMatchedSample = OutFrameMatchedTrajectory.Samples.Last();
211       Записывает в TimeMatchedSample.Position значение SampleTransform.GetLocation()
212       Записывает в TimeMatchedSample.Orientation значение SampleTransform.GetRotation()
213       Записывает в TimeMatchedSample.Time значение RequestedSampleTime
215       Вызывает OutFrameMatchedTrajectory.Poses.AddDefaulted()
216       Объявляет — TArray<FTransform>& TimeMatchedPose = OutFrameMatchedTrajectory.Poses.Last();
218       Вызывает check(GetPoseAtTimeInTrajectory(InTrajectory, RequestedSampleTime, TimeMatchedPose))
222 Иначе
```

<a id="sym-216045"></a>

## FTrajectoryToolsLibrary::TransformTrajectoryToMatchExportSettings

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryLibrary.cpp, строка 228 · function

```
void FTrajectoryToolsLibrary::TransformTrajectoryToMatchExportSettings(const FGameplayTrajectory & InTrajectory,const FTrajectoryExportSettings & InExportSettings,FGameplayTrajectory & OutTransformedTrajectory)
```

AST · строки 228–314

```
230 Если (InTrajectory.Samples.IsEmpty())
233   Завершает вызов без значения
236 Если (!InExportSettings.IsValid())
239   Завершает вызов без значения
243 Вызывает TransformTrajectoryToMatchFrameRate(InTrajectory, InExportSettings.FrameRate, OutTransformedTrajectory)
246 Если (InExportSettings.bShouldForceOrigin)
248   Объявляет — const int SampleIndexAtOriginTime = InExportSettings.FrameRate.AsFrameTime(InExportSettings.OriginTime).FrameNumber.Value;
249   Объявляет — const FVector OffsetToOrigin = -OutTransformedTrajectory.Samples[SampleIndexAtOriginTime].Position;
251   Перебор — for (FGameplayTrajectory::FSample& Sample : OutTransformedTrajectory.Samples)
253     Обновляет Sample.Position операцией += с OffsetToOrigin
259 Объявляет — int StartRangeSampleIndex = INDEX_NONE;
260 Объявляет — int EndRangeSampleIndex = INDEX_NONE;
263 Цикл — for (int SampleIndex = 0; SampleIndex < OutTransformedTrajectory.Samples.Num(); ++SampleIndex)
265   Объявляет — FGameplayTrajectory::FSample& Sample = OutTransformedTrajectory.Samples[SampleIndex];
268   Если (StartRangeSampleIndex == INDEX_NONE)
270     Объявляет — const bool bPassesLowerBoundCheck = FMath::IsNearlyEqual(Sample.Time, InExportSettings.Range.Min) || Sample.Time > InExportSettings.Range.Min;
272     Если (bPassesLowerBoundCheck)
274       Записывает в StartRangeSampleIndex значение SampleIndex
279   Если (EndRangeSampleIndex == INDEX_NONE)
281     Объявляет — const bool bPassesUpperBoundCheck = FMath::IsNearlyEqual(Sample.Time, InExportSettings.Range.Max) || Sample.Time > InExportSettings.Range.Max;
283     Если (bPassesUpperBoundCheck)
285       Записывает в EndRangeSampleIndex значение SampleIndex
291 Если (StartRangeSampleIndex != INDEX_NONE && EndRangeSampleIndex == INDEX_NONE)
293   Записывает в EndRangeSampleIndex значение OutTransformedTrajectory.Samples.Num() - 1
297 Перебор — for (FGameplayTrajectory::FSample& Sample : OutTransformedTrajectory.Samples)
299   Обновляет Sample.Time операцией -= с InExportSettings.Range.Min
305 Объявляет — const int TotalSamplesAfterPrune = EndRangeSampleIndex - StartRangeSampleIndex + 1;
306 Объявляет — const TArray<FGameplayTrajectory::FSample> PrunedTrajectory = TArray<FGameplayTrajectory::FSample>(MakeArrayView(OutTransformedTrajectory.Samples.GetData() + StartRangeSampleIndex, TotalSamplesAfterPrune));
307 Объявляет — const TArray<TArray<FTransform>> PrunedPoses = TArray<TArray<FTransform>>(MakeArrayView(OutTransformedTrajectory.Poses.GetData() + StartRangeSampleIndex, TotalSamplesAfterPrune));
309 Вызывает OutTransformedTrajectory.Samples.Reset()
310 Вызывает OutTransformedTrajectory.Samples.Append(PrunedTrajectory)
311 Вызывает OutTransformedTrajectory.Poses.Reset()
312 Вызывает OutTransformedTrajectory.Poses.Append(PrunedPoses)
```

<a id="sym-216046"></a>

## FRewindDebuggerTrajectory::~FRewindDebuggerTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 29 · function

```
FRewindDebuggerTrajectory::~FRewindDebuggerTrajectory()
```

AST · строки 29–46

```
31 Если (UToolMenus* Menus = UToolMenus::Get())
33   Если (const IRewindDebuggerModule* RewindDebuggerModule = FModuleManager::GetModulePtr<IRewindDebuggerModule>("RewindDebugger"))
35     Если (UToolMenu* Menu = Menus->FindMenu(RewindDebuggerModule->GetMainToolbarName()))
37       Вызывает Menu->RemoveSection("TrajectoryWorkflows")
40     Если (UToolMenu* PreviewMenu = Menus->FindMenu(RewindDebuggerModule->GetPreviewMenuName()))
42       Вызывает PreviewMenu->RemoveSection("PreviewTrajectories")
```

<a id="sym-216047"></a>

## FRewindDebuggerTrajectory::FRewindDebuggerTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 48 · function

```
FRewindDebuggerTrajectory::FRewindDebuggerTrajectory()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-216048"></a>

## FRewindDebuggerTrajectory::Initialize

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 52 · function

```
void FRewindDebuggerTrajectory::Initialize()
```

AST · строки 52–62

```
55 Вызывает GenerateMenu()
58 Вызывает DebugDrawColors.Push(FColor::Cyan)
59 Вызывает DebugDrawColors.Push(FColor::Emerald)
60 Вызывает DebugDrawColors.Push(FColor::Magenta)
61 Вызывает DebugDrawColors.Push(FColor::Yellow)
```

<a id="sym-216049"></a>

## FRewindDebuggerTrajectory::Shutdown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 64 · function

```
void FRewindDebuggerTrajectory::Shutdown()
```

AST · строки 64–72

```
67 Если (BakeOutWindow.IsValid())
69   Вызывает FSlateApplication::Get().DestroyWindowImmediately(BakeOutWindow.ToSharedRef())
70   Записывает в BakeOutWindow значение nullptr
```

<a id="sym-216050"></a>

## FRewindDebuggerTrajectory::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 74 · function

```
void FRewindDebuggerTrajectory::Reset()
```

AST · строки 74–95

```
77 Если (BakeOutWindow.IsValid())
79   Вызывает FSlateApplication::Get().DestroyWindowImmediately(BakeOutWindow.ToSharedRef())
80   Записывает в BakeOutWindow значение nullptr
84 Записывает в WorldToVisualize значение nullptr
87 Если (DebugDrawDelegateHandle.IsValid())
89   Вызывает UDebugDrawService::Unregister(DebugDrawDelegateHandle)
90   Вызывает DebugDrawDelegateHandle.Reset()
94 Вызывает State.Reset()
```

<a id="sym-216051"></a>

## FRewindDebuggerTrajectory::Update

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 97 · function

```
void FRewindDebuggerTrajectory::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 97–119

```
99 Вызывает check(RewindDebugger)
102 Если (RewindDebugger->IsPIESimulating() || RewindDebugger->GetRecordingDuration() == 0)
104   Вызывает Reset()
106   Завершает вызов без значения
113 Записывает в WorldToVisualize значение RewindDebugger->GetWorldToVisualize()
116 Вызывает EnsureDebugDrawDelegateExists()
118 Вызывает check(State.Trajectories.Num() == State.ObjectInfos.Num())
```

<a id="sym-216052"></a>

## FRewindDebuggerTrajectory::AnalysisSessionOpened

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 121 · function

```
void FRewindDebuggerTrajectory::AnalysisSessionOpened(IRewindDebugger * RewindDebugger)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–125

```
124 Вызывает Reset()
```

<a id="sym-216053"></a>

## FRewindDebuggerTrajectory::AnalysisSessionClosed

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 127 · function

```
void FRewindDebuggerTrajectory::AnalysisSessionClosed(IRewindDebugger * RewindDebugger)
```

AST · строки 127–130

```
128 Пустое тело функции.
```

<a id="sym-216054"></a>

## FRewindDebuggerTrajectory::Clear

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 132 · function

```
void FRewindDebuggerTrajectory::Clear(IRewindDebugger * RewindDebugger)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–136

```
135 Вызывает Reset()
```

<a id="sym-216055"></a>

## FRewindDebuggerTrajectory::UpdateState

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 138 · function

```
void FRewindDebuggerTrajectory::UpdateState(IRewindDebugger * RewindDebugger)
```

AST · строки 138–185

```
141 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
142 Если (Session)
144   Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
145   Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
147   Если (GameplayProvider && AnimationProvider)
149     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
152     Если (const IGameplayProvider::RecordingInfoTimeline* Recording = GameplayProvider->GetRecordingInfo(0))
154       Объявляет — const uint64 EventCount = Recording->GetEventCount();
156       Если (EventCount > 0)
158         Объявляет — const FRecordingInfoMessage& LastEvent = Recording->GetEvent(EventCount - 1);
160         Записывает в State.Extract.TraceStarTime значение 0
161         Записывает в State.Extract.TraceEndTime значение LastEvent.ProfileTime
163       Иначе
166         Вызывает Reset()
167         Завершает вызов без значения
171     Вызывает BuildTrajectoryOwnersList(RewindDebugger, GameplayProvider, State.Extract.TraceStarTime, State.Extract.TraceEndTime, State.ObjectInfos)
173     Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
174     Вызывает BuildTrajectorySkeletalMeshInfoList(GameplayProvider, AnimationProvider, State.Extract.TraceStarTime, State.Extract.TraceEndTime, State.ObjectInfos, State.SkelMeshInfos)
175     Вызывает BuildTrajectories(GameplayProvider, AnimationProvider, State.Extract.TraceStarTime, State.Extract.TraceEndTime, State.ObjectInfos, State.Trajectories)
177     Вызывает UpdateDebugInfos(GameplayProvider, State.ObjectInfos, State.DebugInfos)
180 Иначе
183   Вызывает Reset()
```

<a id="sym-216056"></a>

## FRewindDebuggerTrajectory::GenerateMenu

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 187 · function

```
void FRewindDebuggerTrajectory::GenerateMenu()
```

AST · строки 187–259

```
189 Объявляет — const IRewindDebuggerModule* RewindDebuggerModule = FModuleManager::GetModulePtr<IRewindDebuggerModule>("RewindDebugger");
190 Если (!ensure(RewindDebuggerModule))
192   Завершает вызов без значения
196 Если (UToolMenu* Menu = UToolMenus::Get()->FindMenu(RewindDebuggerModule->GetMainToolbarName()))
198   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("TrajectoryWorkflows", LOCTEXT("Trajectory Tools", "Trajectory Tools"));
199   Вызывает Section.AddSeparator("TrajectoryWorkflows")
201   Объявляет — static const FName ExportButtonName = "ExportToolbarMenu";
202   Объявляет — static const FText ExportLabel = LOCTEXT("ExportTrajectoriesLabel", "Export");
203   Объявляет — static const FText ExportTooltip = LOCTEXT("ExportTrajectoriesTooltip", "Export recording/trajectory into a standalone asset");
205   Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
207   Объявляет — TSharedRef<SWidget> CustomButton = SNew(SButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ToolTipText(ExportTooltip) .IsEnabled_Lambda([]() { IRewindDebugger* RewindDebugger = IRewindDebugger::Instance(); return RewindDebugger ? !RewindDebugger->IsPIESimulating() || !RewindDebugger->IsRecording() : false; }) .OnClicked_Lambda([this]() { ShowBakeOutTrajectoryWindow(); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Toolbar.Export")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ExportLabel) .TextStyle(&ToolBarStyle.LabelStyle) ] ];
242   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(ExportButtonName, CustomButton, ExportLabel, false, true, false, ExportTooltip))
247 Объявляет — UToolMenu* PreviewMenu = UToolMenus::Get()->ExtendMenu(RewindDebuggerModule->GetPreviewMenuName());
248 Объявляет — FToolMenuSection& Section = PreviewMenu->FindOrAddSection("PreviewTrajectories", LOCTEXT("OverlaysSectionLabel", "Overlays"));
249 Вызывает Section.AddSubMenu( "Trajectories", LOCTEXT("ToggleDebugDrawTrajectoriesLabel", "Trajectories"), LOCTEXT("ToggleDebugDrawTrajectoriesTooltip", "Toggle recorded trajectories to display in viewport"), FNewToolMenuDelegate::CreateRaw(this, &FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu), false, FSlateIcon(), false )
```

<a id="sym-216057"></a>

## FRewindDebuggerTrajectory::GenerateMenu::__anon7dcbcfbd0102

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 211 · function

```
FRewindDebuggerTrajectory::GenerateMenu::__anon7dcbcfbd0102()
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — []
212 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
213 Возвращает RewindDebugger ? !RewindDebugger->IsPIESimulating() || !RewindDebugger->IsRecording() : false
```

<a id="sym-216058"></a>

## FRewindDebuggerTrajectory::GenerateMenu::__anon7dcbcfbd0202

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 216 · function

```
FRewindDebuggerTrajectory::GenerateMenu::__anon7dcbcfbd0202()
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this]
217 Вызывает ShowBakeOutTrajectoryWindow()
218 Возвращает FReply::Handled()
```

<a id="sym-216059"></a>

## FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 261 · function

```
void FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu(UToolMenu * InMenu)
```

AST · строки 261–289

```
264 Если (IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
266   Вызывает UpdateState(RewindDebugger)
269 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ToggleDebugDrawOptions");
271 Цикл — for (int i = 0; i < State.Trajectories.Num(); ++i)
273   Объявляет — FExtensionState::FDebugInfo& DebugInfoEntry = State.DebugInfos[i];
275   Объявляет — FUIAction UIAction;
278   Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateLambda([&DebugInfoEntry](){ DebugInfoEntry.bShouldDraw = !DebugInfoEntry.bShouldDraw; })
279   Записывает в UIAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([&DebugInfoEntry] { return DebugInfoEntry.bShouldDraw ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
280   Записывает в UIAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([this, i]() { const bool bHasAnyData = !State.Trajectories[i].Samples.IsEmpty() && !State.Trajectories[i].Poses.IsEmpty(); return bHasAnyData; })
287   Вызывает Section.AddMenuEntry(DebugInfoEntry.Name, FText::FromName(DebugInfoEntry.Name), FText::FromName(DebugInfoEntry.Name), FSlateIconFinder::FindIconForClass(USkeletalMeshComponent::StaticClass(), TEXT("SCS.Component")), UIAction, EUserInterfaceActionType::Check)
```

<a id="sym-216060"></a>

## FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0302

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 278 · function

```
FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0302()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [&DebugInfoEntry]
278 Записывает в DebugInfoEntry.bShouldDraw значение !DebugInfoEntry.bShouldDraw
```

<a id="sym-216061"></a>

## FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0402

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 279 · function

```
FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0402
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [&DebugInfoEntry]
279 Возвращает DebugInfoEntry.bShouldDraw ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-216062"></a>

## FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0502

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 281 · function

```
FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu::__anon7dcbcfbd0502()
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [this, i]
282 Объявляет — const bool bHasAnyData = !State.Trajectories[i].Samples.IsEmpty() && !State.Trajectories[i].Poses.IsEmpty();
283 Возвращает bHasAnyData
```

<a id="sym-216063"></a>

## FRewindDebuggerTrajectory::EnsureDebugDrawDelegateExists

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 291 · function

```
void FRewindDebuggerTrajectory::EnsureDebugDrawDelegateExists()
```

AST · строки 291–297

```
293 Если (!DebugDrawDelegateHandle.IsValid())
295   Записывает в DebugDrawDelegateHandle значение UDebugDrawService::Register(TEXT("GameplayDebug"), FDebugDrawDelegate::CreateRaw(this, &FRewindDebuggerTrajectory::DebugDraw))
```

<a id="sym-216064"></a>

## FRewindDebuggerTrajectory::DebugDraw

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 299 · function

```
void FRewindDebuggerTrajectory::DebugDraw(UCanvas * InCanvas,APlayerController * InController)
```

AST · строки 299–332

```
302 Если (WorldToVisualize.IsValid() && !State.Trajectories.IsEmpty())
304   Цикл — for (int TrajectoryIndex = 0; TrajectoryIndex < State.Trajectories.Num(); ++TrajectoryIndex)
306     Если (State.DebugInfos[TrajectoryIndex].bShouldDraw)
308       Объявляет — const FGameplayTrajectory& DebugTrajectoryPair = State.Trajectories[TrajectoryIndex];
309       Объявляет — const FColor& DebugDrawColorForTrajectory = DebugDrawColors[TrajectoryIndex % DebugDrawColors.Num()];
311       Цикл — for (int SampleIndex = 0; SampleIndex < DebugTrajectoryPair.Samples.Num(); ++SampleIndex)
313         Объявляет — const FGameplayTrajectory::FSample& Sample = DebugTrajectoryPair.Samples[SampleIndex];
316         Если (SampleIndex + 1 < DebugTrajectoryPair.Samples.Num())
318           Объявляет — const FGameplayTrajectory::FSample& FutureSample = DebugTrajectoryPair.Samples[SampleIndex + 1];
320           Вызывает DrawDebugLine(WorldToVisualize.Get(), Sample.Position, FutureSample.Position, DebugDrawColorForTrajectory)
324         Если (SampleIndex % 20 == 0)
326           Вызывает DrawDebugPoint(WorldToVisualize.Get(), Sample.Position, 5, DebugDrawColorForTrajectory)
```

<a id="sym-216065"></a>

## FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 334 · function

```
void FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow()
```

AST · строки 334–392

```
336 Если (BakeOutWindow.IsValid())
338   Вызывает FSlateApplication::Get().DestroyWindowImmediately(BakeOutWindow.ToSharedRef())
342 Если (IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
344   Вызывает UpdateState(RewindDebugger)
348 Вызывает SAssignNew(BakeOutWindow, SWindow) .Title(LOCTEXT("BakeOutTrajectoryWindowTitle", "Export Recording / Trajectories")) .SizingRule(ESizingRule::UserSized) .SupportsMaximize(true) .SupportsMinimize(true) .MinWidth(850) .MinHeight(500) .CreateTitleBar(true) .HasCloseButton(true) .ClientSize(FVector2f{1280, 720})
360 Объявляет — TArray<FName> OwnerNames;
361 Перебор — for (const FExtensionState::FDebugInfo& DebugInfo : State.DebugInfos)
363   Вызывает OwnerNames.Add(DebugInfo.Name)
367 Объявляет — TSharedPtr<SExportTrajectoriesWindow> ExportWindow;
368 Вызывает BakeOutWindow->SetContent ( SAssignNew(ExportWindow, SExportTrajectoriesWindow) .Trajectories(State.Trajectories) .WidgetWindow(BakeOutWindow) .OwnerNames(OwnerNames) .DebugInfos(State.DebugInfos) .SkelMeshInfos(State.SkelMeshInfos) )
377 Вызывает BakeOutWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([this](const TSharedRef<SWindow>&){ BakeOutWindow = nullptr; }))
391 Вызывает FSlateApplication::Get().AddWindow(BakeOutWindow.ToSharedRef())
```

<a id="sym-216066"></a>

## FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow::__anon7dcbcfbd0602

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 377 · function

```
FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow::__anon7dcbcfbd0602(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — [this]
377 Записывает в BakeOutWindow значение nullptr
```

<a id="sym-216067"></a>

## FRewindDebuggerTrajectory::BuildTrajectoryOwnersList

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 394 · function

```
void FRewindDebuggerTrajectory::BuildTrajectoryOwnersList(const IRewindDebugger * InRewindDebugger,const IGameplayProvider * InGameplayProvider,double InTraceStartTime,double InTraceEndTime,TArray<FObjectInfo> & OutObjectInfos)
```

AST · строки 394–440

```
397 Вызывает OutObjectInfos.Reset()
400 Объявляет — const FClassInfo* SkelMeshCmpClassInfo = InGameplayProvider->FindClassInfo(*USkeletalMeshComponent::StaticClass()->GetPathName());
403 Если (SkelMeshCmpClassInfo == nullptr)
405   Завершает вызов без значения
409 Вызывает InGameplayProvider->EnumerateObjects(InTraceStartTime, InTraceEndTime, [&OutObjectInfos,InGameplayProvider, SkelMeshCmpClassInfo, InRewindDebugger](const FObjectInfo& InObjectInfo) { // For all root objects find their skeletal mesh component's id, if any. if (!InObjectInfo.GetOuterId().IsSet()) { InGameplayProvider->EnumerateSubobjects(InObjectInfo.GetId(), [&OutObjectInfos, InGameplayProvider, SkelMeshCmpClassInfo](const RewindDebugger::FObjectId& InSubObjectId) { const bool bIsSubObjectValid = InSubObjectId.IsSet(); const FObjectInfo& SubObjectInfo = InGameplayProvider->GetObjectInfo(InSubObjectId); const bool bIsSubObjectASkelMesh = SubObjectInfo.ClassId == SkelMeshCmpClassInfo->Id || InGameplayProvider->IsSubClassOf(SubObjectInfo.ClassId, SkelMeshCmpClassInfo->Id); if (bIsSubObjectValid && bIsSubObjectASkelMesh) { OutObjectInfos.Push(SubObjectInfo); } }); } else { const bool bIsObjectValid = InObjectInfo.GetId().IsSet(); const bool bIsObjectASkelMesh = InObjectInfo.ClassId == SkelMeshCmpClassInfo->Id || InGameplayProvider->IsSubClassOf(InObjectInfo.ClassId, SkelMeshCmpClassInfo->Id); if (bIsObjectValid && bIsObjectASkelMesh) { const bool bHasOwningActor = InRewindDebugger->FindTypedOuterInfo<AActor>(InGameplayProvider, InObjectInfo.GetUObjectId()) != nullptr; if (bHasOwningActor) { OutObjectInfos.Push(InObjectInfo); } } } })
```

<a id="sym-216068"></a>

## FRewindDebuggerTrajectory::BuildTrajectoryOwnersList::__anon7dcbcfbd0702

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 410 · function

```
FRewindDebuggerTrajectory::BuildTrajectoryOwnersList::__anon7dcbcfbd0702(const FObjectInfo& InObjectInfo)
```

Лямбда AST · строки 410–439

```
409 Захват лямбды — [&OutObjectInfos,InGameplayProvider, SkelMeshCmpClassInfo, InRewindDebugger]
412 Если (!InObjectInfo.GetOuterId().IsSet())
414   Вызывает InGameplayProvider->EnumerateSubobjects(InObjectInfo.GetId(), [&OutObjectInfos, InGameplayProvider, SkelMeshCmpClassInfo](const RewindDebugger::FObjectId& InSubObjectId) { const bool bIsSubObjectValid = InSubObjectId.IsSet(); const FObjectInfo& SubObjectInfo = InGameplayProvider->GetObjectInfo(InSubObjectId); const bool bIsSubObjectASkelMesh = SubObjectInfo.ClassId == SkelMeshCmpClassInfo->Id || InGameplayProvider->IsSubClassOf(SubObjectInfo.ClassId, SkelMeshCmpClassInfo->Id); if (bIsSubObjectValid && bIsSubObjectASkelMesh) { OutObjectInfos.Push(SubObjectInfo); } })
426 Иначе
428   Объявляет — const bool bIsObjectValid = InObjectInfo.GetId().IsSet();
429   Объявляет — const bool bIsObjectASkelMesh = InObjectInfo.ClassId == SkelMeshCmpClassInfo->Id || InGameplayProvider->IsSubClassOf(InObjectInfo.ClassId, SkelMeshCmpClassInfo->Id);
430   Если (bIsObjectValid && bIsObjectASkelMesh)
432     Объявляет — const bool bHasOwningActor = InRewindDebugger->FindTypedOuterInfo<AActor>(InGameplayProvider, InObjectInfo.GetUObjectId()) != nullptr;
433     Если (bHasOwningActor)
435       Вызывает OutObjectInfos.Push(InObjectInfo)
```

<a id="sym-216069"></a>

## FRewindDebuggerTrajectory::BuildTrajectoryOwnersList::__anon7dcbcfbd0702::__anon7dcbcfbd0802

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 415 · function

```
FRewindDebuggerTrajectory::BuildTrajectoryOwnersList::__anon7dcbcfbd0702::__anon7dcbcfbd0802(const RewindDebugger::FObjectId& InSubObjectId)
```

Лямбда AST · строки 415–424

```
414 Захват лямбды — [&OutObjectInfos, InGameplayProvider, SkelMeshCmpClassInfo]
416 Объявляет — const bool bIsSubObjectValid = InSubObjectId.IsSet();
417 Объявляет — const FObjectInfo& SubObjectInfo = InGameplayProvider->GetObjectInfo(InSubObjectId);
419 Объявляет — const bool bIsSubObjectASkelMesh = SubObjectInfo.ClassId == SkelMeshCmpClassInfo->Id || InGameplayProvider->IsSubClassOf(SubObjectInfo.ClassId, SkelMeshCmpClassInfo->Id);
420 Если (bIsSubObjectValid && bIsSubObjectASkelMesh)
422   Вызывает OutObjectInfos.Push(SubObjectInfo)
```

<a id="sym-216070"></a>

## FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 442 · function

```
void FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList(const IGameplayProvider * InGameplayProvider,const IAnimationProvider * InAnimationProvider,double InTraceStartTime,double InTraceEndTime,const TArray<FObjectInfo> & InSkeletalMeshComponentObjectInfos,TArray<FSkeletalMeshInfo> & OutSkeletalMeshInfos)
```

AST · строки 442–502

```
445 Вызывает OutSkeletalMeshInfos.Reset()
447 Цикл — for (int SkelMeshCmpIndex = 0; SkelMeshCmpIndex < InSkeletalMeshComponentObjectInfos.Num(); ++SkelMeshCmpIndex)
449   Объявляет — const FObjectInfo& SkeletalMeshComponentInfo = InSkeletalMeshComponentObjectInfos[SkelMeshCmpIndex];
451   Вызывает InAnimationProvider->ReadSkeletalMeshPoseTimeline(SkeletalMeshComponentInfo.GetUObjectId(), [InAnimationProvider, InGameplayProvider, InTraceStartTime, InTraceEndTime, SkelMeshCmpIndex, &SkeletalMeshComponentInfo, &OutSkeletalMeshInfos](const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves) { TimelineData.EnumerateEvents(InTraceStartTime, InTraceEndTime, [InAnimationProvider, InGameplayProvider, SkelMeshCmpIndex, &SkeletalMeshComponentInfo, &OutSkeletalMeshInfos](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) -> TraceServices::EEventEnumerate { const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId); // @todo: Check if this search can be remove and just use the already available id. // Query skeletal mesh information. if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { OutSkeletalMeshInfos.Reset(); UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *SkeletalMeshComponentInfo.Name); return TraceServices::EEventEnumerate::Stop; } if (!OutSkeletalMeshInfos.IsValidIndex(SkelMeshCmpIndex)) { OutSkeletalMeshInfos.Push(*SkeletalMeshInfo); // UE_LOGFMT(LogTemp, Warning, "[{0}] - Skel Mesh Info START - \nStarting:{1}", SkelMeshCmpIndex, SkeletalMeshObjectInfo->PathName); const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId); // UE_LOGFMT(LogTemp, Warning, "[{0}] - Skeleton Info START - \nStarting:{1}", SkelMeshCmpIndex, SkeletonObjectInfo != nullptr? SkeletonObjectInfo->PathName : static_cast<const TCHAR*>(TEXT(""))); } else { // Keep track of any data change. FSkeletalMeshInfo& PrevMeshInfo = OutSkeletalMeshInfos[SkelMeshCmpIndex]; bool bSameMesh = SkeletalMeshInfo->Id == PrevMeshInfo.Id; bool bSameSkeleton = SkeletalMeshInfo->SkeletonId == PrevMeshInfo.SkeletonId; if (!bSameMesh) { UE_LOGFMT(LogTemp, Warning, "[{0}] - Skel Mesh Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.Id, SkeletalMeshInfo->Id, SkeletalMeshObjectInfo->PathName); OutSkeletalMeshInfos[SkelMeshCmpIndex] = *SkeletalMeshInfo; // If mesh changes is fine but not if the skeleton changes! // UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", SkeletalMeshObjectInfo->Name); } if (!bSameSkeleton) { const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId); UE_LOGFMT(LogTemp, Warning, "[{0}] - Skeleton Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.SkeletonId, SkeletalMeshInfo->SkeletonId, SkeletonObjectInfo != nullptr ? SkeletonObjectInfo->PathName : static_cast<const TCHAR*>(TEXT(""))); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-216071"></a>

## FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList::__anon7dcbcfbd0902

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 452 · function

```
FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList::__anon7dcbcfbd0902(const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves)
```

Лямбда AST · строки 452–500

```
451 Захват лямбды — [InAnimationProvider, InGameplayProvider, InTraceStartTime, InTraceEndTime, SkelMeshCmpIndex, &SkeletalMeshComponentInfo, &OutSkeletalMeshInfos]
453 Вызывает TimelineData.EnumerateEvents(InTraceStartTime, InTraceEndTime, [InAnimationProvider, InGameplayProvider, SkelMeshCmpIndex, &SkeletalMeshComponentInfo, &OutSkeletalMeshInfos](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) -> TraceServices::EEventEnumerate { const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId); // @todo: Check if this search can be remove and just use the already available id. // Query skeletal mesh information. if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { OutSkeletalMeshInfos.Reset(); UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *SkeletalMeshComponentInfo.Name); return TraceServices::EEventEnumerate::Stop; } if (!OutSkeletalMeshInfos.IsValidIndex(SkelMeshCmpIndex)) { OutSkeletalMeshInfos.Push(*SkeletalMeshInfo); // UE_LOGFMT(LogTemp, Warning, "[{0}] - Skel Mesh Info START - \nStarting:{1}", SkelMeshCmpIndex, SkeletalMeshObjectInfo->PathName); const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId); // UE_LOGFMT(LogTemp, Warning, "[{0}] - Skeleton Info START - \nStarting:{1}", SkelMeshCmpIndex, SkeletonObjectInfo != nullptr? SkeletonObjectInfo->PathName : static_cast<const TCHAR*>(TEXT(""))); } else { // Keep track of any data change. FSkeletalMeshInfo& PrevMeshInfo = OutSkeletalMeshInfos[SkelMeshCmpIndex]; bool bSameMesh = SkeletalMeshInfo->Id == PrevMeshInfo.Id; bool bSameSkeleton = SkeletalMeshInfo->SkeletonId == PrevMeshInfo.SkeletonId; if (!bSameMesh) { UE_LOGFMT(LogTemp, Warning, "[{0}] - Skel Mesh Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.Id, SkeletalMeshInfo->Id, SkeletalMeshObjectInfo->PathName); OutSkeletalMeshInfos[SkelMeshCmpIndex] = *SkeletalMeshInfo; // If mesh changes is fine but not if the skeleton changes! // UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", SkeletalMeshObjectInfo->Name); } if (!bSameSkeleton) { const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId); UE_LOGFMT(LogTemp, Warning, "[{0}] - Skeleton Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.SkeletonId, SkeletalMeshInfo->SkeletonId, SkeletonObjectInfo != nullptr ? SkeletonObjectInfo->PathName : static_cast<const TCHAR*>(TEXT(""))); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-216072"></a>

## FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList::__anon7dcbcfbd0902::__anon7dcbcfbd0a02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 454 · function

```
TraceServices::EEventEnumerate FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList::__anon7dcbcfbd0902::__anon7dcbcfbd0a02(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage)
```

Лямбда AST · строки 454–499

```
453 Захват лямбды — [InAnimationProvider, InGameplayProvider, SkelMeshCmpIndex, &SkeletalMeshComponentInfo, &OutSkeletalMeshInfos]
455 Объявляет — const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId);
456 Объявляет — const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId);
459 Если (!SkeletalMeshInfo || !SkeletalMeshObjectInfo)
461   Вызывает OutSkeletalMeshInfos.Reset()
462   Вызывает UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *SkeletalMeshComponentInfo.Name)
463   Возвращает TraceServices::EEventEnumerate::Stop
466 Если (!OutSkeletalMeshInfos.IsValidIndex(SkelMeshCmpIndex))
468   Вызывает OutSkeletalMeshInfos.Push(*SkeletalMeshInfo)
471   Объявляет — const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId);
474 Иначе
477   Объявляет — FSkeletalMeshInfo& PrevMeshInfo = OutSkeletalMeshInfos[SkelMeshCmpIndex];
479   Объявляет — bool bSameMesh = SkeletalMeshInfo->Id == PrevMeshInfo.Id;
480   Объявляет — bool bSameSkeleton = SkeletalMeshInfo->SkeletonId == PrevMeshInfo.SkeletonId;
482   Если (!bSameMesh)
484     Вызывает UE_LOGFMT(LogTemp, Warning, "[{0}] - Skel Mesh Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.Id, SkeletalMeshInfo->Id, SkeletalMeshObjectInfo->PathName)
485     Записывает в OutSkeletalMeshInfos[SkelMeshCmpIndex] значение *SkeletalMeshInfo
491   Если (!bSameSkeleton)
493     Объявляет — const FObjectInfo* SkeletonObjectInfo = InGameplayProvider->FindObjectInfo(SkeletalMeshInfo->SkeletonId);
494     Вызывает UE_LOGFMT(LogTemp, Warning, "[{0}] - Skeleton Info Changed - \nPrev:{1}\nNew:{2}\nName:{3}", SkelMeshCmpIndex, PrevMeshInfo.SkeletonId, SkeletalMeshInfo->SkeletonId, SkeletonObjectInfo != nullptr ? SkeletonObjectInfo->PathName : static_cast<const TCHAR*>(TEXT("")))
498 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-216073"></a>

## FRewindDebuggerTrajectory::BuildTrajectories

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 504 · function

```
void FRewindDebuggerTrajectory::BuildTrajectories(const IGameplayProvider * InGameplayProvider,const IAnimationProvider * InAnimationProvider,double InTraceStartTime,double InTraceEndTime,const TArray<FObjectInfo> & InObjectInfos,TArray<FGameplayTrajectory> & OutTrajectories)
```

AST · строки 504–610

```
507 Вызывает OutTrajectories.Reset()
510 Объявляет — const FClassInfo* SkelMeshCmpClassInfo = InGameplayProvider->FindClassInfo(*USkeletalMeshComponent::StaticClass()->GetPathName());
513 Если (SkelMeshCmpClassInfo == nullptr)
515   Завершает вызов без значения
519 Перебор — for (const FObjectInfo& ObjectInfo : InObjectInfos)
521   Вызывает OutTrajectories.Push({})
525   Объявляет — TRange<int32> IndexRange(TRangeBound<int32>::Inclusive(0), TRangeBound<int32>::Open());
527   Вызывает OutTrajectories.Last().TraceInfo.Ranges.Push(IndexRange)
531   Объявляет — int64 PrevSampleBoneCount = INDEX_NONE;
533   Вызывает InAnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectInfo.GetUObjectId(), [InGameplayProvider, InAnimationProvider, InTraceStartTime, InTraceEndTime, &OutTrajectories, &ObjectInfo, &PrevSampleBoneCount](const IAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { InTimeline.EnumerateEvents(InTraceStartTime, InTraceEndTime, [InGameplayProvider, InAnimationProvider, &OutTrajectories, &ObjectInfo, &PrevSampleBoneCount](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) { // Used to ensure trajectories always start at time being zero. const bool bIsFirstSample = OutTrajectories.Last().Samples.IsEmpty(); const double FirstSampleRecordingTime = bIsFirstSample ? InPoseMessage.RecordingTime : OutTrajectories.Last().Samples[0].Time; const FVector SamplePosition = InPoseMessage.ComponentToWorld.GetTranslation(); // Root transform's position (SkelMeshCmp World Position).
				const FQuat SampleOrientation = InPoseMessage.ComponentToWorld.GetRotation();		// Root transform's position (SkelMeshCmp World Rotation). const double SampleTime = InPoseMessage.RecordingTime - FirstSampleRecordingTime; // Sample timed, based of range beginning not trace beginning time. // Query skeletal mesh information. const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId); if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { OutTrajectories.Last().Reset(); UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *ObjectInfo.Name); return TraceServices::EEventEnumerate::Stop; } if (InPoseMessage.NumTransforms != SkeletalMeshInfo->BoneCount) { OutTrajectories.Last().Reset(); UE_LOGFMT(LogTemp, Warning, "BoneCount doesn't match. Traced bone transforms do not match the respective traced mesh asset's bones. For object: {name}", *ObjectInfo.Name); return TraceServices::EEventEnumerate::Stop; } // Keep track of instances when bone counts don't match.
				if (PrevSampleBoneCount != SkeletalMeshInfo->BoneCount)
				{
					int32 BoneCountSplitSample = OutTrajectories.Last().Samples.Num();

					// Split range by the new bone count, unless we're initializing. if (PrevSampleBoneCount != INDEX_NONE) { TRange<int32> LastRange = OutTrajectories.Last().TraceInfo.Ranges.Last(); OutTrajectories.Last().TraceInfo.Ranges.Pop(); OutTrajectories.Last().TraceInfo.Ranges.Append(LastRange.Split(BoneCountSplitSample)); } // Assign the skeletal mesh info to the new range OutTrajectories.Last().TraceInfo.SkeletalMeshInfos.Add(*SkeletalMeshInfo); } PrevSampleBoneCount = SkeletalMeshInfo->BoneCount; // Extract and append animation pose for the current sample. { FTransform OutComponentToWorld; OutTrajectories.Last().Poses.AddDefaulted(); InAnimationProvider->GetSkeletalMeshComponentSpacePose(InPoseMessage, *SkeletalMeshInfo, OutComponentToWorld, OutTrajectories.Last().Poses.Last()); } // Add current sample information. OutTrajectories.Last().Samples.Push({SampleTime, SamplePosition, SampleOrientation}); return TraceServices::EEventEnumerate::Continue; }); })
599   Если (!OutTrajectories.Last().Samples.IsEmpty())
601     Вызывает OutTrajectories.Last().TraceInfo.Ranges.Last().SetUpperBound(TRangeBound<int32>(OutTrajectories.Last().Samples.Num() - 1))
603   Иначе
605     Вызывает OutTrajectories.Last().TraceInfo.Reset()
```

<a id="sym-216074"></a>

## FRewindDebuggerTrajectory::BuildTrajectories::__anon7dcbcfbd0b02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 534 · function

```
FRewindDebuggerTrajectory::BuildTrajectories::__anon7dcbcfbd0b02(const IAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 534–596

```
533 Захват лямбды — [InGameplayProvider, InAnimationProvider, InTraceStartTime, InTraceEndTime, &OutTrajectories, &ObjectInfo, &PrevSampleBoneCount]
535 Вызывает InTimeline.EnumerateEvents(InTraceStartTime, InTraceEndTime, [InGameplayProvider, InAnimationProvider, &OutTrajectories, &ObjectInfo, &PrevSampleBoneCount](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) { // Used to ensure trajectories always start at time being zero. const bool bIsFirstSample = OutTrajectories.Last().Samples.IsEmpty(); const double FirstSampleRecordingTime = bIsFirstSample ? InPoseMessage.RecordingTime : OutTrajectories.Last().Samples[0].Time; const FVector SamplePosition = InPoseMessage.ComponentToWorld.GetTranslation(); // Root transform's position (SkelMeshCmp World Position).
				const FQuat SampleOrientation = InPoseMessage.ComponentToWorld.GetRotation();		// Root transform's position (SkelMeshCmp World Rotation). const double SampleTime = InPoseMessage.RecordingTime - FirstSampleRecordingTime; // Sample timed, based of range beginning not trace beginning time. // Query skeletal mesh information. const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId); if (!SkeletalMeshInfo || !SkeletalMeshObjectInfo) { OutTrajectories.Last().Reset(); UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *ObjectInfo.Name); return TraceServices::EEventEnumerate::Stop; } if (InPoseMessage.NumTransforms != SkeletalMeshInfo->BoneCount) { OutTrajectories.Last().Reset(); UE_LOGFMT(LogTemp, Warning, "BoneCount doesn't match. Traced bone transforms do not match the respective traced mesh asset's bones. For object: {name}", *ObjectInfo.Name); return TraceServices::EEventEnumerate::Stop; } // Keep track of instances when bone counts don't match.
				if (PrevSampleBoneCount != SkeletalMeshInfo->BoneCount)
				{
					int32 BoneCountSplitSample = OutTrajectories.Last().Samples.Num();

					// Split range by the new bone count, unless we're initializing. if (PrevSampleBoneCount != INDEX_NONE) { TRange<int32> LastRange = OutTrajectories.Last().TraceInfo.Ranges.Last(); OutTrajectories.Last().TraceInfo.Ranges.Pop(); OutTrajectories.Last().TraceInfo.Ranges.Append(LastRange.Split(BoneCountSplitSample)); } // Assign the skeletal mesh info to the new range OutTrajectories.Last().TraceInfo.SkeletalMeshInfos.Add(*SkeletalMeshInfo); } PrevSampleBoneCount = SkeletalMeshInfo->BoneCount; // Extract and append animation pose for the current sample. { FTransform OutComponentToWorld; OutTrajectories.Last().Poses.AddDefaulted(); InAnimationProvider->GetSkeletalMeshComponentSpacePose(InPoseMessage, *SkeletalMeshInfo, OutComponentToWorld, OutTrajectories.Last().Poses.Last()); } // Add current sample information. OutTrajectories.Last().Samples.Push({SampleTime, SamplePosition, SampleOrientation}); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-216075"></a>

## FRewindDebuggerTrajectory::BuildTrajectories::__anon7dcbcfbd0b02::__anon7dcbcfbd0c02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 536 · function

```
FRewindDebuggerTrajectory::BuildTrajectories::__anon7dcbcfbd0b02::__anon7dcbcfbd0c02(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage)
```

Лямбда AST · строки 536–595

```
535 Захват лямбды — [InGameplayProvider, InAnimationProvider, &OutTrajectories, &ObjectInfo, &PrevSampleBoneCount]
538 Объявляет — const bool bIsFirstSample = OutTrajectories.Last().Samples.IsEmpty();
539 Объявляет — const double FirstSampleRecordingTime = bIsFirstSample ? InPoseMessage.RecordingTime : OutTrajectories.Last().Samples[0].Time;
541 Объявляет — const FVector SamplePosition = InPoseMessage.ComponentToWorld.GetTranslation();
542 Объявляет — const FQuat SampleOrientation = InPoseMessage.ComponentToWorld.GetRotation();
543 Объявляет — const double SampleTime = InPoseMessage.RecordingTime - FirstSampleRecordingTime;
546 Объявляет — const FSkeletalMeshInfo* SkeletalMeshInfo = InAnimationProvider->FindSkeletalMeshInfo(InPoseMessage.MeshId);
547 Объявляет — const FObjectInfo* SkeletalMeshObjectInfo = InGameplayProvider->FindObjectInfo(InPoseMessage.MeshId);
549 Если (!SkeletalMeshInfo || !SkeletalMeshObjectInfo)
551   Вызывает OutTrajectories.Last().Reset()
553   Вызывает UE_LOGFMT(LogTemp, Warning, "No SkelMeshInfo or SkelMeshObjectInfo provided. For object: {name}", *ObjectInfo.Name)
554   Возвращает TraceServices::EEventEnumerate::Stop
557 Если (InPoseMessage.NumTransforms != SkeletalMeshInfo->BoneCount)
559   Вызывает OutTrajectories.Last().Reset()
561   Вызывает UE_LOGFMT(LogTemp, Warning, "BoneCount doesn't match. Traced bone transforms do not match the respective traced mesh asset's bones. For object: {name}", *ObjectInfo.Name)
562   Возвращает TraceServices::EEventEnumerate::Stop
566 Если (PrevSampleBoneCount != SkeletalMeshInfo->BoneCount)
568   Объявляет — int32 BoneCountSplitSample = OutTrajectories.Last().Samples.Num();
571   Если (PrevSampleBoneCount != INDEX_NONE)
573     Объявляет — TRange<int32> LastRange = OutTrajectories.Last().TraceInfo.Ranges.Last();
574     Вызывает OutTrajectories.Last().TraceInfo.Ranges.Pop()
576     Вызывает OutTrajectories.Last().TraceInfo.Ranges.Append(LastRange.Split(BoneCountSplitSample))
580   Вызывает OutTrajectories.Last().TraceInfo.SkeletalMeshInfos.Add(*SkeletalMeshInfo)
582 Записывает в PrevSampleBoneCount значение SkeletalMeshInfo->BoneCount
586 Объявляет — FTransform OutComponentToWorld;
587 Вызывает OutTrajectories.Last().Poses.AddDefaulted()
588 Вызывает InAnimationProvider->GetSkeletalMeshComponentSpacePose(InPoseMessage, *SkeletalMeshInfo, OutComponentToWorld, OutTrajectories.Last().Poses.Last())
592 Вызывает OutTrajectories.Last().Samples.Push({SampleTime, SamplePosition, SampleOrientation})
594 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-216076"></a>

## FRewindDebuggerTrajectory::UpdateDebugInfos

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 612 · function

```
void FRewindDebuggerTrajectory::UpdateDebugInfos(const IGameplayProvider * InGameplayProvider,const TArray<FObjectInfo> & InObjectInfos,TArray<FExtensionState::FDebugInfo> & InOutDebugInfos)
```

AST · строки 612–635

```
615 Объявляет — TArray<FExtensionState::FDebugInfo> PrevDebugInfos = InOutDebugInfos;
616 Вызывает InOutDebugInfos.Reset()
618 Перебор — for (const FObjectInfo& ObjectInfo : InObjectInfos)
620   Объявляет — const FExtensionState::FDebugInfo* MatchedDebugInfo = PrevDebugInfos.FindByPredicate([&ObjectInfo](const FExtensionState::FDebugInfo& Item) { return Item.OwnerId == ObjectInfo.GetUObjectId(); });
626   Если (MatchedDebugInfo)
628     Вызывает InOutDebugInfos.Push(*MatchedDebugInfo)
630   Иначе
632     Вызывает InOutDebugInfos.Push({ObjectInfo.GetUObjectId(), GetFullNameForDebugInfoOwner(InGameplayProvider, ObjectInfo.GetUObjectId()), false})
```

<a id="sym-216077"></a>

## FRewindDebuggerTrajectory::UpdateDebugInfos::__anon7dcbcfbd0d02

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 621 · function

```
FRewindDebuggerTrajectory::UpdateDebugInfos::__anon7dcbcfbd0d02(const FExtensionState::FDebugInfo& Item)
```

Лямбда AST · строки 621–623

```
620 Захват лямбды — [&ObjectInfo]
622 Возвращает Item.OwnerId == ObjectInfo.GetUObjectId()
```

<a id="sym-216078"></a>

## FRewindDebuggerTrajectory::GetFullNameForDebugInfoOwner

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 637 · function

```
FName FRewindDebuggerTrajectory::GetFullNameForDebugInfoOwner(const IGameplayProvider * InGameplayProvider,uint64 InOwnerObjectId)
```

AST · строки 637–702

```
639 Объявляет — const FClassInfo* ActorClassInfo = InGameplayProvider->FindClassInfo(*AActor::StaticClass()->GetPathName());
641 Объявляет — uint64 ObjectId = InOwnerObjectId;
643 Объявляет — TStringBuilder<128> Result;
645 Цикл с условием — while(true)
647   Объявляет — const FObjectInfo& ObjectInfo = InGameplayProvider->GetObjectInfo(ObjectId);
650   Если (InGameplayProvider->IsSubClassOf(ObjectInfo.ClassId, ActorClassInfo->Id))
652     Вызывает Result.Prepend(TEXTVIEW(" - "))
653     Вызывает Result.Prepend(ObjectInfo.Name)
656     Вызывает Result.Append(TEXTVIEW(" ("))
657     Объявляет — const FWorldInfo* WorldInfo = InGameplayProvider->FindWorldInfoFromObject(ObjectId);
658     Если (WorldInfo)
660       Вызывает Result.Append(GetDebugInfoOwnerWorldPostFix(*WorldInfo).ToString())
662     Иначе
664       Вызывает Result.Append(TEXTVIEW("Unknown"))
666     Вызывает Result.Append(TEXTVIEW(")"))
668     Возвращает FName(Result.ToView())
671   Иначе
673     Если (ObjectInfo.GetOuterId().IsSet())
675       Если (ObjectId != InOwnerObjectId)
677         Вызывает Result.Prepend(TEXTVIEW(" - "))
679       Вызывает Result.Prepend(ObjectInfo.Name)
681       Записывает в ObjectId значение ObjectInfo.GetOuterUObjectId()
683     Иначе
686       Вызывает Result.Append(TEXTVIEW(" ("))
687       Объявляет — const FWorldInfo* WorldInfo = InGameplayProvider->FindWorldInfoFromObject(ObjectId);
688       Если (WorldInfo)
690         Вызывает Result.Append(GetDebugInfoOwnerWorldPostFix(*WorldInfo).ToString())
692       Иначе
694         Вызывает Result.Append(TEXTVIEW("Unknown"))
696       Вызывает Result.Append(TEXTVIEW(")"))
698       Возвращает FName(Result.ToView())
```

<a id="sym-216079"></a>

## FRewindDebuggerTrajectory::GetDebugInfoOwnerWorldPostFix

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryRewindDebuggerExtension.cpp, строка 705 · function

```
FText FRewindDebuggerTrajectory::GetDebugInfoOwnerWorldPostFix(const FWorldInfo & InWorldInfo)
```

AST · строки 705–748

```
707 Выбор ветви — switch (InWorldInfo.Type)
709   Ветка default
710     Возвращает LOCTEXT("Unknown", "Unknown")
712   Ветка FWorldInfo::EType::None
713     Возвращает LOCTEXT("None", "None")
715   Ветка FWorldInfo::EType::PIE
717     Выбор ветви — switch (InWorldInfo.NetMode)
719       Ветка FWorldInfo::ENetMode::Client
720         Возвращает FText::Format(LOCTEXT("ClientIndexFormat", "Client {0}"), InWorldInfo.PIEInstanceId - 1)
722       Ветка FWorldInfo::ENetMode::DedicatedServer
723         Возвращает LOCTEXT("ServerPostfix", "Server")
725       Ветка FWorldInfo::ENetMode::ListenServer
726         Возвращает LOCTEXT("ListenServerPostfix", "Listen Server")
728       Ветка FWorldInfo::ENetMode::Standalone
729         Возвращает InWorldInfo.bIsSimulating ? LOCTEXT("SimulateInEditorPostfix", "Simulate") : LOCTEXT("PlayInEditorPostfix", "PIE")
731       Ветка default
732         Возвращает LOCTEXT("UnknownNetModePIEPostFix", "PIE")
736   Ветка FWorldInfo::EType::Editor
737   Ветка FWorldInfo::EType::EditorPreview
738     Возвращает LOCTEXT("EditorPostfix", "Editor")
740   Ветка FWorldInfo::EType::Game
741   Ветка FWorldInfo::EType::GamePreview
742   Ветка FWorldInfo::EType::GameRPC
743     Возвращает LOCTEXT("GamePostfix", "Game")
745   Ветка FWorldInfo::EType::Inactive
746     Возвращает LOCTEXT("InactivePostfix", "Inactive")
```

<a id="sym-216080"></a>

## FTrajectoryToolsModule::StartupModule

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryToolsModule.cpp, строка 14 · prototype

```
void FTrajectoryToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216082)

<a id="sym-216081"></a>

## FTrajectoryToolsModule::ShutdownModule

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryToolsModule.cpp, строка 15 · prototype

```
void FTrajectoryToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216083)

<a id="sym-216082"></a>

## FTrajectoryToolsModule::StartupModule

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryToolsModule.cpp, строка 20 · function

```
void FTrajectoryToolsModule::StartupModule()
```

AST · строки 20–27

```
22 Если (GIsEditor && !IsRunningCommandlet())
24   Вызывает RewindDebuggerTrajectoryExtension.Initialize()
25   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerTrajectoryExtension)
```

<a id="sym-216083"></a>

## FTrajectoryToolsModule::ShutdownModule

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/TrajectoryToolsModule.cpp, строка 29 · function

```
void FTrajectoryToolsModule::ShutdownModule()
```

AST · строки 29–33

```
31 Вызывает RewindDebuggerTrajectoryExtension.Shutdown()
32 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerTrajectoryExtension)
```

<a id="sym-216084"></a>

## UTrajectoryExportDetails::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 55 · function

```
void UTrajectoryExportDetails::Reset()
```

AST с фрагментами · строки 55–66

```
57 Объявляет — const UTrajectoryExportDetails* DefaultExportDetails = GetDefault<UTrajectoryExportDetails>();
58 Вызывает check(DefaultExportDetails)
60 Вызывает ExportSettings.Reset()
61 Вызывает ExportAssetInfo.Reset()
64 Записывает в PlayLength значение DefaultExportDetails->PlayLength
65 Записывает в NumberOfKeyFrames значение DefaultExportDetails->NumberOfKeyFrames
```

<a id="sym-216085"></a>

## SPreviewTrajectoryViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 106 · function

```
SPreviewTrajectoryViewport::SLATE_BEGIN_ARGS(SPreviewTrajectoryViewport)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-216086"></a>

## SPreviewTrajectoryViewport::SLATE_ARGUMENT

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 107 · function

```
SPreviewTrajectoryViewport::SLATE_ARGUMENT(TSharedPtr<FPreviewData>,PreviewData)
```

Границы Ctags · строки 107–110

```
110 Пустое тело функции.
```

<a id="sym-216087"></a>

## SPreviewTrajectoryViewport::Construct

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 112 · prototype

```
void SPreviewTrajectoryViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0216.md#sym-215976)

<a id="sym-216088"></a>

## SPreviewTrajectoryViewport::OnKeyDown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 115 · prototype

```
FReply SPreviewTrajectoryViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215977)

Комментарий исходника

```
End SWidget
```

<a id="sym-216089"></a>

## SPreviewTrajectoryViewport::ResetPreviewSkeletalMesh

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 118 · prototype

```
void SPreviewTrajectoryViewport::ResetPreviewSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215978)

<a id="sym-216090"></a>

## SPreviewTrajectoryViewport::UpdatePreviewPoseFromScrubTime

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 119 · prototype

```
void SPreviewTrajectoryViewport::UpdatePreviewPoseFromScrubTime(double InTraceStartTime,double InTraceEndTime) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215979)

<a id="sym-216091"></a>

## SPreviewTrajectoryViewport::GetPreviewData

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 121 · function

```
TSharedPtr<FPreviewData> SPreviewTrajectoryViewport::GetPreviewData() const
```

AST · строки 121–121

```
121 Возвращает PreviewData
```

<a id="sym-216092"></a>

## SPreviewTrajectoryViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 125 · prototype

```
TSharedRef<FEditorViewportClient> SPreviewTrajectoryViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0216.md#sym-215980)

Комментарий исходника

```
Begin SEditorViewport interface
```

<a id="sym-216093"></a>

## FPreviewTrajectoryViewportClient::FPreviewTrajectoryViewportClient

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 146 · prototype

```
FPreviewTrajectoryViewportClient::FPreviewTrajectoryViewportClient(FPreviewScene & InPreviewScene,const TSharedRef<SPreviewTrajectoryViewport> & InPreviewTrajectoryViewport)
```

[Разбор связанной реализации](symbols-0216.md#sym-215981)

<a id="sym-216094"></a>

## FPreviewTrajectoryViewportClient::Tick

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 149 · prototype

```
void FPreviewTrajectoryViewportClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0216.md#sym-215982)

Комментарий исходника

```
Begin FEditorViewportClient interface
```

<a id="sym-216095"></a>

## FPreviewTrajectoryViewportClient::GetScene

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 150 · function

```
FSceneInterface * FPreviewTrajectoryViewportClient::GetScene() const
```

Возвращает результат PreviewScene->GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает PreviewScene->GetScene()
```

<a id="sym-216096"></a>

## FPreviewTrajectoryViewportClient::GetBackgroundColor

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 151 · function

```
FLinearColor FPreviewTrajectoryViewportClient::GetBackgroundColor() const
```

Возвращает результат FLinearColor с аргументами 0.36f, 0.36f, 0.36f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает FLinearColor(0.36f, 0.36f, 0.36f, 1)
```

<a id="sym-216097"></a>

## FPreviewTrajectoryViewportClient::SetViewMode

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 152 · function

```
void FPreviewTrajectoryViewportClient::SetViewMode(EViewModeIndex Index)
```

Передаёт управление FEditorViewportClient::SetViewMode с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает FEditorViewportClient::SetViewMode(Index)
```

<a id="sym-216098"></a>

## FPreviewTrajectoryViewportClient::Draw

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 153 · prototype

```
void FPreviewTrajectoryViewportClient::Draw(const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

[Разбор связанной реализации](symbols-0216.md#sym-215983)

<a id="sym-216099"></a>

## FPreviewTrajectoryViewportClient::DrawCanvas

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 154 · prototype

```
void FPreviewTrajectoryViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & InView,FCanvas & InCanvas)
```

[Разбор связанной реализации](symbols-0216.md#sym-215984)

<a id="sym-216100"></a>

## SExportTrajectoriesWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 163 · function

```
SExportTrajectoriesWindow::SLATE_BEGIN_ARGS(SExportTrajectoriesWindow)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-216101"></a>

## SExportTrajectoriesWindow::SLATE_ARGUMENT

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 164 · function

```
SExportTrajectoriesWindow::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Границы Ctags · строки 164–171

```
171 Пустое тело функции.
```

<a id="sym-216102"></a>

## SExportTrajectoriesWindow::Construct

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 174 · prototype

```
void SExportTrajectoriesWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0217.md#sym-216001)

Комментарий исходника

```
Usual Construct method of SWidgets. Constructs the slate UI and assigns the UI delegates.
```

<a id="sym-216103"></a>

## SExportTrajectoriesWindow::GetReferencerName

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 177 · function

```
FString SExportTrajectoriesWindow::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SExportTrajectoriesWindow". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает TEXT("SExportTrajectoriesWindow")
```

<a id="sym-216104"></a>

## SExportTrajectoriesWindow::AddReferencedObjects

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 178 · prototype

```
void SExportTrajectoriesWindow::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0217.md#sym-216012)

<a id="sym-216105"></a>

## SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 195 · prototype

```
TSharedRef<SWidget> SExportTrajectoriesWindow::OnGetTrajectoryPickerMenuContent()
```

[Разбор связанной реализации](symbols-0217.md#sym-216014)

<a id="sym-216106"></a>

## SExportTrajectoriesWindow::OnTrajectoryPickerMenuOpened

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 196 · prototype

```
void SExportTrajectoriesWindow::OnTrajectoryPickerMenuOpened(bool bIsOpen)
```

[Разбор связанной реализации](symbols-0217.md#sym-216017)

<a id="sym-216107"></a>

## SExportTrajectoriesWindow::OnFinishedChangingExportSettingsSelectionProperties

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 197 · prototype

```
void SExportTrajectoriesWindow::OnFinishedChangingExportSettingsSelectionProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0217.md#sym-216018)

<a id="sym-216108"></a>

## SExportTrajectoriesWindow::GetWarningMessage

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 201 · prototype

```
FText SExportTrajectoriesWindow::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216019)

<a id="sym-216109"></a>

## SExportTrajectoriesWindow::GetExportValidation

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 202 · prototype

```
EExportValidation SExportTrajectoriesWindow::GetExportValidation() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216020)

<a id="sym-216110"></a>

## SExportTrajectoriesWindow::UpdateAssetInfo

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 203 · prototype

```
void SExportTrajectoriesWindow::UpdateAssetInfo(FSoftObjectPath & OutSkeletonPath,FSoftObjectPath & OutSkeletalMeshPath) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216021)

<a id="sym-216111"></a>

## SExportTrajectoriesWindow::UpdateViewportAfterTrajectorySelection

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/SExportTrajectoriesWindow.h, строка 204 · prototype

```
void SExportTrajectoriesWindow::UpdateViewportAfterTrajectorySelection()
```

[Разбор связанной реализации](symbols-0217.md#sym-216013)

<a id="sym-216112"></a>

## FTrajectoryExportSettings::FTrajectoryExportSettings

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 21 · prototype

```
UE_API FTrajectoryExportSettings::FTrajectoryExportSettings()
```

[Разбор связанной реализации](symbols-0217.md#sym-216022)

<a id="sym-216113"></a>

## FTrajectoryExportSettings::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 51 · prototype

```
UE_API bool FTrajectoryExportSettings::IsValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216023)

Комментарий исходника

```
All export settings are valid and trajectory can be generated without issues from them
```

<a id="sym-216114"></a>

## FTrajectoryExportSettings::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 54 · prototype

```
UE_API void FTrajectoryExportSettings::Reset()
```

[Разбор связанной реализации](symbols-0217.md#sym-216024)

Комментарий исходника

```
Reset trajectory to default values
```

<a id="sym-216115"></a>

## FTrajectoryExportAssetInfo::IsExportPathValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 79 · prototype

```
UE_API bool FTrajectoryExportAssetInfo::IsExportPathValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216025)

<a id="sym-216116"></a>

## FTrajectoryExportAssetInfo::DoesAssetExistAtPath

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 80 · prototype

```
UE_API bool FTrajectoryExportAssetInfo::DoesAssetExistAtPath() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216026)

<a id="sym-216117"></a>

## FTrajectoryExportAssetInfo::CanCreateAsset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 81 · prototype

```
UE_API bool FTrajectoryExportAssetInfo::CanCreateAsset() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216027)

<a id="sym-216118"></a>

## FTrajectoryExportAssetInfo::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 83 · prototype

```
UE_API void FTrajectoryExportAssetInfo::Reset()
```

[Разбор связанной реализации](symbols-0217.md#sym-216028)

<a id="sym-216119"></a>

## FTrajectoryExportAssetInfo::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 85 · prototype

```
UE_API bool FTrajectoryExportAssetInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216029)

<a id="sym-216120"></a>

## FTrajectoryExportContext::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 103 · prototype

```
UE_API void FTrajectoryExportContext::Reset()
```

[Разбор связанной реализации](symbols-0217.md#sym-216030)

<a id="sym-216121"></a>

## FTrajectoryExportContext::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 105 · prototype

```
UE_API bool FTrajectoryExportContext::IsValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216031)

<a id="sym-216122"></a>

## UTrajectoryExportOperation::ExportTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 117 · prototype

```
UE_API void UTrajectoryExportOperation::ExportTrajectory(FGameplayTrajectory * InTrajectory,const FTrajectoryExportSettings & InSettings,const FTrajectoryExportAssetInfo & InAssetInfo,const FString & InSourceObjectName)
```

[Разбор связанной реализации](symbols-0217.md#sym-216032)

Комментарий исходника

```
@todo: After having a general trajectory type, expose this to blueprint to allow for editor scripts, bp, etc to use this.
```

<a id="sym-216123"></a>

## UTrajectoryExportOperation::Run

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 120 · prototype

```
UE_API void UTrajectoryExportOperation::Run(const FTrajectoryExportContext & Context)
```

[Разбор связанной реализации](symbols-0217.md#sym-216033)

Комментарий исходника

```
Actually run the process to export the trajectory for the given context.
```

<a id="sym-216124"></a>

## UTrajectoryExportOperation::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 125 · prototype

```
UE_API void UTrajectoryExportOperation::Reset()
```

[Разбор связанной реализации](symbols-0217.md#sym-216034)

Комментарий исходника

```
Clear any generated/saved info.
```

<a id="sym-216125"></a>

## UTrajectoryExportOperation::GenerateAssets

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 128 · prototype

```
UE_API void UTrajectoryExportOperation::GenerateAssets(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress)
```

[Разбор связанной реализации](symbols-0217.md#sym-216035)

Комментарий исходника

```
Create assets to export the trajectory data to.
```

<a id="sym-216126"></a>

## UTrajectoryExportOperation::ExportDataToAssets

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 131 · prototype

```
UE_API void UTrajectoryExportOperation::ExportDataToAssets(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216036)

Комментарий исходника

```
Output trajectory data to their respective assets.
```

<a id="sym-216127"></a>

## UTrajectoryExportOperation::NotifyUserOfResults

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 134 · prototype

```
UE_API void UTrajectoryExportOperation::NotifyUserOfResults(const FTrajectoryExportContext & Context,FScopedSlowTask & Progress) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216037)

Комментарий исходника

```
Output notifications of results.
```

<a id="sym-216128"></a>

## UTrajectoryExportOperation::CleanupIfCancelled

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryExportOperation.h, строка 137 · prototype

```
UE_API void UTrajectoryExportOperation::CleanupIfCancelled(const FScopedSlowTask & Progress) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216039)

Комментарий исходника

```
If user cancelled half way, cleanup all created asset(s).
```

<a id="sym-216129"></a>

## FGameplayTrajectory::FTraceRangedBuffers::Num

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 37 · function

```
int FGameplayTrajectory::FTraceRangedBuffers::Num() const
```

AST · строки 37–41

```
39 Вызывает ensure(Ranges.Num() == SkeletalMeshInfos.Num())
40 Возвращает Ranges.Num()
```

<a id="sym-216130"></a>

## FGameplayTrajectory::FTraceRangedBuffers::IsEmpty

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 43 · function

```
bool FGameplayTrajectory::FTraceRangedBuffers::IsEmpty() const
```

AST · строки 43–46

```
45 Возвращает ensure(Ranges.IsEmpty() == SkeletalMeshInfos.IsEmpty()) && Ranges.IsEmpty()
```

<a id="sym-216131"></a>

## FGameplayTrajectory::FTraceRangedBuffers::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 48 · function

```
void FGameplayTrajectory::FTraceRangedBuffers::Reset(int NewSize=0)
```

AST · строки 48–52

```
50 Вызывает Ranges.Reset(NewSize)
51 Вызывает SkeletalMeshInfos.Reset(NewSize)
```

<a id="sym-216132"></a>

## FGameplayTrajectory::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 56 · function

```
void FGameplayTrajectory::Reset()
```

AST · строки 56–62

```
58 Вызывает Samples.Reset()
59 Вызывает Poses.Reset()
60 Вызывает TraceInfo.Ranges.Reset()
61 Вызывает TraceInfo.SkeletalMeshInfos.Reset()
```

<a id="sym-216133"></a>

## FGameplayTrajectory::IsValid

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 64 · function

```
bool FGameplayTrajectory::IsValid() const
```

AST · строки 64–67

```
66 Возвращает Samples.Num() == Poses.Num()
```

<a id="sym-216134"></a>

## FTrajectoryToolsLibrary::GetRangeOverlaps

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 78 · prototype

```
UE_API void FTrajectoryToolsLibrary::GetRangeOverlaps(const FGameplayTrajectory & InTrajectory,const TRange<int32> & InSampleRange,FRangeOverlapTestResult & InOutOverlapResult)
```

[Разбор связанной реализации](symbols-0217.md#sym-216040)

<a id="sym-216135"></a>

## FTrajectoryToolsLibrary::GetSampleIndicesForMatchedSampleTime

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 80 · prototype

```
UE_API void FTrajectoryToolsLibrary::GetSampleIndicesForMatchedSampleTime(const FGameplayTrajectory & InTrajectory,double InRequestedSampleTime,TPair<int32,int32> & OutMatchedSampleIndicesRange)
```

[Разбор связанной реализации](symbols-0217.md#sym-216041)

<a id="sym-216136"></a>

## FTrajectoryToolsLibrary::GetTransformAtTimeInTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 82 · prototype

```
UE_API bool FTrajectoryToolsLibrary::GetTransformAtTimeInTrajectory(const FGameplayTrajectory & InTrajectory,double InRequestedTime,FTransform & OuTransform)
```

[Разбор связанной реализации](symbols-0217.md#sym-216042)

<a id="sym-216137"></a>

## FTrajectoryToolsLibrary::GetPoseAtTimeInTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 84 · prototype

```
UE_API bool FTrajectoryToolsLibrary::GetPoseAtTimeInTrajectory(const FGameplayTrajectory & InTrajectory,double InRequestedTime,TArray<FTransform> & OutCSPose)
```

[Разбор связанной реализации](symbols-0217.md#sym-216043)

<a id="sym-216138"></a>

## FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 86 · prototype

```
UE_API void FTrajectoryToolsLibrary::TransformTrajectoryToMatchFrameRate(const FGameplayTrajectory & InTrajectory,FFrameRate InFrameRate,FGameplayTrajectory & OutFrameMatchedTrajectory)
```

[Разбор связанной реализации](symbols-0217.md#sym-216044)

<a id="sym-216139"></a>

## FTrajectoryToolsLibrary::TransformTrajectoryToMatchExportSettings

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryLibrary.h, строка 88 · prototype

```
UE_API void FTrajectoryToolsLibrary::TransformTrajectoryToMatchExportSettings(const FGameplayTrajectory & InTrajectory,const FTrajectoryExportSettings & InExportSettings,FGameplayTrajectory & OutTransformedTrajectory)
```

[Разбор связанной реализации](symbols-0217.md#sym-216045)

<a id="sym-216140"></a>

## FRewindDebuggerTrajectory::FRewindDebuggerTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 25 · prototype

```
FRewindDebuggerTrajectory::FRewindDebuggerTrajectory()
```

[Разбор связанной реализации](symbols-0217.md#sym-216047)

<a id="sym-216141"></a>

## FRewindDebuggerTrajectory::~FRewindDebuggerTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 26 · prototype

```
FRewindDebuggerTrajectory::~FRewindDebuggerTrajectory()
```

[Разбор связанной реализации](symbols-0217.md#sym-216046)

<a id="sym-216142"></a>

## FRewindDebuggerTrajectory::Initialize

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 28 · prototype

```
void FRewindDebuggerTrajectory::Initialize()
```

[Разбор связанной реализации](symbols-0217.md#sym-216048)

<a id="sym-216143"></a>

## FRewindDebuggerTrajectory::Shutdown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 29 · prototype

```
void FRewindDebuggerTrajectory::Shutdown()
```

[Разбор связанной реализации](symbols-0217.md#sym-216049)

<a id="sym-216144"></a>

## FRewindDebuggerTrajectory::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 30 · prototype

```
void FRewindDebuggerTrajectory::Reset()
```

[Разбор связанной реализации](symbols-0217.md#sym-216050)

<a id="sym-216145"></a>

## FRewindDebuggerTrajectory::Update

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 33 · prototype

```
void FRewindDebuggerTrajectory::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0217.md#sym-216051)

Комментарий исходника

```
Begin IRewindDebuggerExtension implementation
```

<a id="sym-216146"></a>

## FRewindDebuggerTrajectory::AnalysisSessionOpened

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 34 · prototype

```
void FRewindDebuggerTrajectory::AnalysisSessionOpened(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0217.md#sym-216052)

<a id="sym-216147"></a>

## FRewindDebuggerTrajectory::AnalysisSessionClosed

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 35 · prototype

```
void FRewindDebuggerTrajectory::AnalysisSessionClosed(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0217.md#sym-216053)

<a id="sym-216148"></a>

## FRewindDebuggerTrajectory::Clear

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 36 · prototype

```
void FRewindDebuggerTrajectory::Clear(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0217.md#sym-216054)

<a id="sym-216149"></a>

## FRewindDebuggerTrajectory::GetName

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 37 · function

```
FString FRewindDebuggerTrajectory::GetName()
```

Возвращает результат TEXT с аргументами "RewindDebuggerTrajectory". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("RewindDebuggerTrajectory")
```

<a id="sym-216150"></a>

## FRewindDebuggerTrajectory::UpdateState

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 42 · prototype

```
void FRewindDebuggerTrajectory::UpdateState(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0217.md#sym-216055)

<a id="sym-216151"></a>

## FRewindDebuggerTrajectory::GenerateMenu

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 46 · prototype

```
void FRewindDebuggerTrajectory::GenerateMenu()
```

[Разбор связанной реализации](symbols-0217.md#sym-216056)

<a id="sym-216152"></a>

## FRewindDebuggerTrajectory::MakeTrajectoriesMenu

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 47 · prototype

```
void FRewindDebuggerTrajectory::MakeTrajectoriesMenu(FToolMenuSection & InSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-216153"></a>

## FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 48 · prototype

```
void FRewindDebuggerTrajectory::MakeToggleDebugDrawMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0217.md#sym-216059)

<a id="sym-216154"></a>

## FRewindDebuggerTrajectory::EnsureDebugDrawDelegateExists

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 52 · prototype

```
void FRewindDebuggerTrajectory::EnsureDebugDrawDelegateExists()
```

[Разбор связанной реализации](symbols-0217.md#sym-216063)

<a id="sym-216155"></a>

## FRewindDebuggerTrajectory::DebugDraw

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 53 · prototype

```
void FRewindDebuggerTrajectory::DebugDraw(UCanvas * InCanvas,APlayerController * InController)
```

[Разбор связанной реализации](symbols-0217.md#sym-216064)

<a id="sym-216156"></a>

## FRewindDebuggerTrajectory::FExtensionState::Reset

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 79 · function

```
void FRewindDebuggerTrajectory::FExtensionState::Reset()
```

AST · строки 79–88

```
81 Записывает в Extract.TraceEndTime значение 0
82 Записывает в Extract.TraceStarTime значение 0
84 Вызывает Trajectories.Reset()
85 Вызывает ObjectInfos.Reset()
86 Вызывает SkelMeshInfos.Reset()
87 Вызывает DebugInfos.Reset()
```

<a id="sym-216157"></a>

## FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 96 · prototype

```
void FRewindDebuggerTrajectory::ShowBakeOutTrajectoryWindow()
```

[Разбор связанной реализации](symbols-0217.md#sym-216065)

<a id="sym-216158"></a>

## FRewindDebuggerTrajectory::BuildTrajectoryOwnersList

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 98 · prototype

```
void FRewindDebuggerTrajectory::BuildTrajectoryOwnersList(const IRewindDebugger * InRewindDebugger,const IGameplayProvider * InGameplayProvider,double InTraceStartTime,double InTraceEndTime,TArray<FObjectInfo> & OutObjectInfos)
```

[Разбор связанной реализации](symbols-0217.md#sym-216067)

<a id="sym-216159"></a>

## FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 99 · prototype

```
void FRewindDebuggerTrajectory::BuildTrajectorySkeletalMeshInfoList(const IGameplayProvider * InGameplayProvider,const IAnimationProvider * InAnimationProvider,double InTraceStartTime,double InTraceEndTime,const TArray<FObjectInfo> & InSkeletalMeshComponentObjectInfos,TArray<FSkeletalMeshInfo> & OutSkeletalMeshInfos)
```

[Разбор связанной реализации](symbols-0217.md#sym-216070)

<a id="sym-216160"></a>

## FRewindDebuggerTrajectory::BuildTrajectories

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 100 · prototype

```
void FRewindDebuggerTrajectory::BuildTrajectories(const IGameplayProvider * InGameplayProvider,const IAnimationProvider * InAnimationProvider,double InTraceStartTime,double InTraceEndTime,const TArray<FObjectInfo> & InObjectInfos,TArray<FGameplayTrajectory> & OutTrajectories)
```

[Разбор связанной реализации](symbols-0217.md#sym-216073)

<a id="sym-216161"></a>

## FRewindDebuggerTrajectory::UpdateDebugInfos

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 101 · prototype

```
void FRewindDebuggerTrajectory::UpdateDebugInfos(const IGameplayProvider * InGameplayProvider,const TArray<FObjectInfo> & InObjectInfos,TArray<FExtensionState::FDebugInfo> & InOutDebugInfos)
```

[Разбор связанной реализации](symbols-0217.md#sym-216076)

<a id="sym-216162"></a>

## FRewindDebuggerTrajectory::GetFullNameForDebugInfoOwner

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 102 · prototype

```
FName FRewindDebuggerTrajectory::GetFullNameForDebugInfoOwner(const IGameplayProvider * InGameplayProvider,uint64 InOwnerObjectId)
```

[Разбор связанной реализации](symbols-0217.md#sym-216078)

<a id="sym-216163"></a>

## FRewindDebuggerTrajectory::GetDebugInfoOwnerWorldPostFix

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Public/TrajectoryRewindDebuggerExtension.h, строка 103 · prototype

```
FText FRewindDebuggerTrajectory::GetDebugInfoOwnerWorldPostFix(const FWorldInfo & InWorldInfo)
```

[Разбор связанной реализации](symbols-0217.md#sym-216079)

<a id="sym-216164"></a>

## UAsyncAction_ListenForAsyncMessage::StartListeningForAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 13 · function

```
UAsyncAction_ListenForAsyncMessage * UAsyncAction_ListenForAsyncMessage::StartListeningForAsyncMessage(UObject * WorldContextObject,const FAsyncMessageId MessageId,TScriptInterface<IAsyncMessageBindingEndpointInterface> DesiredEndpoint,const TEnumAsByte<ETickingGroup> TickGroup)
```

AST · строки 13–39

```
19 Вызывает check(GEngine)
23 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
24 Если (!World)
26   Возвращает nullptr
30 Объявляет — UAsyncAction_ListenForAsyncMessage* Action = NewObject<UAsyncAction_ListenForAsyncMessage>();
31 Записывает в Action->WeakWorldPtr значение World
32 Записывает в Action->DesiredEndpoint значение DesiredEndpoint ? DesiredEndpoint->GetEndpoint() : nullptr
33 Записывает в Action->MessageToListenFor значение MessageId
34 Вызывает Action->BindingOptions.SetTickGroup(TickGroup)
36 Вызывает Action->RegisterWithGameInstance(World)
38 Возвращает Action
```

<a id="sym-216165"></a>

## UAsyncAction_ListenForAsyncMessage::StopListeningForAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 41 · function

```
void UAsyncAction_ListenForAsyncMessage::StopListeningForAsyncMessage()
```

Передаёт управление SetReadyToDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает SetReadyToDestroy()
```

<a id="sym-216166"></a>

## UAsyncAction_ListenForAsyncMessage::Activate

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 47 · function

```
void UAsyncAction_ListenForAsyncMessage::Activate()
```

AST · строки 47–52

```
49 Вызывает Super::Activate()
51 Вызывает StartListeningForMessage()
```

<a id="sym-216167"></a>

## UAsyncAction_ListenForAsyncMessage::SetReadyToDestroy

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 54 · function

```
void UAsyncAction_ListenForAsyncMessage::SetReadyToDestroy()
```

AST · строки 54–59

```
56 Вызывает Super::SetReadyToDestroy()
58 Вызывает UnbindListener()
```

<a id="sym-216168"></a>

## UAsyncAction_ListenForAsyncMessage::StartListeningForMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 61 · function

```
void UAsyncAction_ListenForAsyncMessage::StartListeningForMessage()
```

AST · строки 61–110

```
63 Вызывает check (!BoundListenerHandle.IsValid())
65 Если (!MessageToListenFor.IsValid())
67   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Invalid MessageToListenFor '%ls' on action %ls", __func__, *MessageToListenFor.ToString(), *GetNameSafe(this))
68   Завершает вызов без значения
71 Объявляет — TSharedPtr<FAsyncGameplayMessageSystem> Sys = GetAssociatedMessageSystem();
72 Если (!Sys.IsValid())
74   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to find the associated message system for async action %ls", __func__, *GetNameSafe(this))
75   Завершает вызов без значения
79 Записывает в BoundListenerHandle значение Sys->BindListener( MessageToListenFor, TWeakObjectPtr<UAsyncAction_ListenForAsyncMessage>{ this }, &UAsyncAction_ListenForAsyncMessage::HandleMessageReceived, BindingOptions, DesiredEndpoint)
87 Если (!BoundListenerHandle.IsValid())
89   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to bind listener for async action %ls", __func__, *GetNameSafe(this))
91   Вызывает SetReadyToDestroy()
92   Завершает вызов без значения
96 Объявляет — UAsyncMessageWorldSubsystem* WorldSubsystem = GetAssociatedSubsystem();
97 Если (!WorldSubsystem)
99   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to find async message world subsystem %ls", __func__, *GetNameSafe(this))
100   Вызывает SetReadyToDestroy()
101   Завершает вызов без значения
104 Вызывает check(!OnMessageSystemShutdownDelegateHandle.IsValid())
105 Записывает в OnMessageSystemShutdownDelegateHandle значение WorldSubsystem->OnShutdownMessageSystem.AddWeakLambda(this, [this]() { // Mark ourselves as being ready for destruction when the associated message subsystem goes out of scope SetReadyToDestroy(); })
```

<a id="sym-216169"></a>

## UAsyncAction_ListenForAsyncMessage::StartListeningForMessage::__anon897c71d20102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 106 · function

```
UAsyncAction_ListenForAsyncMessage::StartListeningForMessage::__anon897c71d20102()
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [this]
108 Вызывает SetReadyToDestroy()
```

<a id="sym-216170"></a>

## UAsyncAction_ListenForAsyncMessage::UnbindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 112 · function

```
void UAsyncAction_ListenForAsyncMessage::UnbindListener()
```

AST · строки 112–137

```
115 Если (OnMessageSystemShutdownDelegateHandle.IsValid())
117   Если (TObjectPtr<UAsyncMessageWorldSubsystem> WorldSubsys = GetAssociatedSubsystem())
119     Вызывает WorldSubsys->OnShutdownMessageSystem.Remove(OnMessageSystemShutdownDelegateHandle)
124 Если (!BoundListenerHandle.IsValid())
126   Завершает вызов без значения
129 Объявляет — TSharedPtr<FAsyncGameplayMessageSystem> Sys = GetAssociatedMessageSystem();
130 Если (!Sys.IsValid())
132   Завершает вызов без значения
136 Вызывает Sys->UnbindListener(BoundListenerHandle)
```

<a id="sym-216171"></a>

## UAsyncAction_ListenForAsyncMessage::HandleMessageReceived

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 139 · function

```
void UAsyncAction_ListenForAsyncMessage::HandleMessageReceived(const FAsyncMessage & Message)
```

AST · строки 139–144

```
141 Вызывает ensure(BoundListenerHandle.IsValid())
143 Вызывает OnMessageReceived.Broadcast(Message)
```

<a id="sym-216172"></a>

## UAsyncAction_ListenForAsyncMessage::GetAssociatedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 146 · function

```
TSharedPtr<FAsyncGameplayMessageSystem> UAsyncAction_ListenForAsyncMessage::GetAssociatedMessageSystem() const
```

AST · строки 146–155

```
148 Объявляет — TStrongObjectPtr<UWorld> World = WeakWorldPtr.Pin();
149 Если (!World.IsValid())
151   Возвращает nullptr
154 Возвращает UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(World.Get())
```

<a id="sym-216173"></a>

## UAsyncAction_ListenForAsyncMessage::GetAssociatedSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.cpp, строка 157 · function

```
TObjectPtr<UAsyncMessageWorldSubsystem> UAsyncAction_ListenForAsyncMessage::GetAssociatedSubsystem() const
```

AST · строки 157–166

```
159 Объявляет — TStrongObjectPtr<UWorld> World = WeakWorldPtr.Pin();
160 Если (!World.IsValid())
162   Возвращает nullptr
165 Возвращает World->GetSubsystem<UAsyncMessageWorldSubsystem>()
```

<a id="sym-216174"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAsyncMessageReceivedDelegate,const FAsyncMessage &,Message)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncMessageReceivedDelegate,const FAsyncMessage &,Message). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-216175"></a>

## UAsyncAction_ListenForAsyncMessage::StartListeningForAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 46 · prototype

```
UAsyncAction_ListenForAsyncMessage * UAsyncAction_ListenForAsyncMessage::StartListeningForAsyncMessage(UObject * WorldContextObject,const FAsyncMessageId MessageId,TScriptInterface<IAsyncMessageBindingEndpointInterface> DesiredEndpoint,const TEnumAsByte<ETickingGroup> TickGroup=TG_PostUpdateWork)
```

[Разбор связанной реализации](symbols-0217.md#sym-216164)

Комментарий исходника

```
Starts listening for an Async Message with the given ID during the given tick group. 

@param MessageId The ID of the Async Message which you would like to listen to
@param DesiredEndpoint The endpoint which this listener should bind to. If nothing is provided, the default world endpoint will be used.
@param TickGroup The tick group which you would like to receive the message in. Default is TG_PostUpdateWork.
```

<a id="sym-216176"></a>

## UAsyncAction_ListenForAsyncMessage::StopListeningForAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 56 · prototype

```
void UAsyncAction_ListenForAsyncMessage::StopListeningForAsyncMessage()
```

[Разбор связанной реализации](symbols-0217.md#sym-216165)

Комментарий исходника

```
Stops the given message handle from receiving any more messages.
```

<a id="sym-216177"></a>

## UAsyncAction_ListenForAsyncMessage::Activate

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 67 · prototype

```
void UAsyncAction_ListenForAsyncMessage::Activate()
```

[Разбор связанной реализации](symbols-0217.md#sym-216166)

Комментарий исходника

```
~ Begin UBlueprintAsyncActionBase interface
```

<a id="sym-216178"></a>

## UAsyncAction_ListenForAsyncMessage::SetReadyToDestroy

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 68 · prototype

```
void UAsyncAction_ListenForAsyncMessage::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-0217.md#sym-216167)

<a id="sym-216179"></a>

## UAsyncAction_ListenForAsyncMessage::StartListeningForMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 74 · prototype

```
void UAsyncAction_ListenForAsyncMessage::StartListeningForMessage()
```

[Разбор связанной реализации](symbols-0217.md#sym-216168)

Комментарий исходника

```
Binds a listener to for the MessageToListenFor message id to the HandleMessageReceived function
```

<a id="sym-216180"></a>

## UAsyncAction_ListenForAsyncMessage::UnbindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 79 · prototype

```
void UAsyncAction_ListenForAsyncMessage::UnbindListener()
```

[Разбор связанной реализации](symbols-0217.md#sym-216170)

Комментарий исходника

```
Unbinds the listener handle for this async action so no more messages will be processed by it.
```

<a id="sym-216181"></a>

## UAsyncAction_ListenForAsyncMessage::HandleMessageReceived

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 85 · prototype

```
void UAsyncAction_ListenForAsyncMessage::HandleMessageReceived(const FAsyncMessage & Message)
```

[Разбор связанной реализации](symbols-0217.md#sym-216171)

Комментарий исходника

```
The callback function which will call the OnMessageReceived delegate and give blueprints
the oppurtunity to process the message.
```

<a id="sym-216182"></a>

## UAsyncAction_ListenForAsyncMessage::GetAssociatedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 90 · prototype

```
TSharedPtr<FAsyncGameplayMessageSystem> UAsyncAction_ListenForAsyncMessage::GetAssociatedMessageSystem() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216172)

Комментарий исходника

```
@return The gameplay message system associated with the outer world of this async action.
```

<a id="sym-216183"></a>

## UAsyncAction_ListenForAsyncMessage::GetAssociatedSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncAction_ListenForMessage.h, строка 95 · prototype

```
TObjectPtr<UAsyncMessageWorldSubsystem> UAsyncAction_ListenForAsyncMessage::GetAssociatedSubsystem() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216173)

Комментарий исходника

```
@return The async message world subsystem associated with the outer world of this async action.
```

<a id="sym-216184"></a>

## UE::Private::LexToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 14 · function

```
FString UE::Private::LexToString(const ETickingGroup Group)
```

AST · строки 14–20

```
16 Объявляет — static FString Invalid = TEXT("Invalid");
17 Объявляет — static UEnum* TGEnum = StaticEnum<ETickingGroup>();
19 Возвращает TGEnum ? TGEnum->GetDisplayNameTextByValue(Group).ToString() : Invalid
```

<a id="sym-216185"></a>

## FMessageSystemTickFunction::FMessageSystemTickFunction

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 48 · function

```
FMessageSystemTickFunction::FMessageSystemTickFunction(const ETickingGroup InGroup,TWeakPtr<FAsyncGameplayMessageSystem> InWeakMessageSystem)
```

AST · строки 48–63

```
49 Инициализирует — : FTickFunction() , WeakMessageSys(InWeakMessageSystem)
52 Записывает в bCanEverTick значение true
53 Записывает в bStartWithTickEnabled значение !UE::Private::bUseTaskSyncManager
54 Записывает в bAllowTickBatching значение true
58 Записывает в bRunOnAnyThread значение false
61 Записывает в TickGroup значение InGroup
62 Записывает в EndTickGroup значение TickGroup
```

<a id="sym-216186"></a>

## FMessageSystemTickFunction::ExecuteTick

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 66 · function

```
void FMessageSystemTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 66–73

```
69 Если (TSharedPtr<FAsyncGameplayMessageSystem> MessageSys = WeakMessageSys.Pin())
71   Вызывает MessageSys->ProcessMessagesForTickGroup(TickGroup)
```

<a id="sym-216187"></a>

## FMessageSystemTickFunction::DiagnosticMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 75 · function

```
FString FMessageSystemTickFunction::DiagnosticMessage()
```

AST · строки 75–78

```
77 Возвращает TEXT("FMessageSystemTickFunction::") + UE::Private::LexToString(TickGroup)
```

<a id="sym-216188"></a>

## FAsyncGameplayMessageSystem::FAsyncGameplayMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 86 · function

```
FAsyncGameplayMessageSystem::FAsyncGameplayMessageSystem(UWorld * OwningWorld)
```

AST · строки 86–90

```
87 Инициализирует — : OuterWorld(MakeWeakObjectPtr<UWorld>(OwningWorld))
88 Пустое тело функции.
```

<a id="sym-216189"></a>

## FAsyncGameplayMessageSystem::Startup_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 92 · function

```
void FAsyncGameplayMessageSystem::Startup_Impl()
```

AST · строки 92–98

```
94 Вызывает check(OuterWorld.IsValid())
97 Вызывает CreateTickFunctions()
```

<a id="sym-216190"></a>

## FAsyncGameplayMessageSystem::Shutdown_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 100 · function

```
void FAsyncGameplayMessageSystem::Shutdown_Impl()
```

Передаёт управление DestroyTickFunctions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–104

```
103 Вызывает DestroyTickFunctions()
```

<a id="sym-216191"></a>

## FAsyncGameplayMessageSystem::PostQueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 106 · function

```
void FAsyncGameplayMessageSystem::PostQueueMessage(const FAsyncMessageId MessageId,const TArray<FAsyncMessageBindingOptions> & OptionsBoundTo)
```

AST · строки 106–125

```
108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMessageSystem::PostQueueMessage)
112 Перебор — for (const FAsyncMessageBindingOptions& BindingOpts : OptionsBoundTo)
114   Выбор ветви — switch (BindingOpts.GetType())
116     Ветка FAsyncMessageBindingOptions::EBindingType::UseTickGroup
117       Вызывает EnableExecutionForTickGroupBinding(BindingOpts)
118       Выходит из ближайшего цикла или switch — break;
119     Ветка FAsyncMessageBindingOptions::EBindingType::UseNamedThreads
120     Ветка FAsyncMessageBindingOptions::EBindingType::UseTaskPriorities
121       Вызывает StartAsyncProcessForBinding(BindingOpts)
122       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-216192"></a>

## FAsyncGameplayMessageSystem::CreateTickFunctions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 127 · function

```
void FAsyncGameplayMessageSystem::CreateTickFunctions()
```

AST · строки 127–192

```
129 Вызывает check(TickFunctions.IsEmpty())
131 Если (!ensureMsgf(OuterWorld.IsValid(), TEXT("Failed to create message system tick functions, the outer world is invalid!")))
133   Завершает вызов без значения
136 Объявляет — FScopeLock WorkHandleLock(&WorkHandleCreationCS);
139 Объявляет — ULevel* TickLevel = OuterWorld->PersistentLevel;
141 Объявляет — TWeakPtr<FAsyncGameplayMessageSystem> WeakThisPtr = StaticCastWeakPtr<FAsyncGameplayMessageSystem>(this->AsWeak());
144 Объявляет — TSharedPtr<FTickFunction> PreviousTickFunction = nullptr;
146 Объявляет — const int StartingGroup = static_cast<int>(EarliestSupportedTickGroup);
147 Объявляет — const int LastGroup = static_cast<int>(LatestSupportedTickGroup);
149 Объявляет — using namespace UE::Tick;
150 Объявляет — FTaskSyncManager* SyncMan = UE::Private::bUseTaskSyncManager ? FTaskSyncManager::Get() : nullptr;
153 Цикл — for (int i = StartingGroup; i <= LastGroup; ++i)
155   Объявляет — const ETickingGroup Group = static_cast<ETickingGroup>(i);
157   Объявляет — TSharedPtr<FTickFunction> Func = MakeShared<FMessageSystemTickFunction>(Group, WeakThisPtr);
159   Если (!SyncMan)
163     Вызывает Func->RegisterTickFunction(TickLevel)
166     Если (PreviousTickFunction.IsValid())
168       Вызывает Func->AddPrerequisite(TickLevel, *PreviousTickFunction)
171   Иначе
173     Объявляет — const FName* GroupSyncPointName = UE::Private::SyncPointTickGroupNames.Find(Group);
174     Вызывает check(GroupSyncPointName)
176     Объявляет — FSyncPointDescription Desc = {};
177     Записывает в Desc.FirstPossibleTickGroup значение Group
178     Записывает в Desc.LastPossibleTickGroup значение Group
179     Записывает в Desc.EventType значение ESyncPointEventType::GameThreadTask
180     Записывает в Desc.ActivationRules значение ESyncPointActivationRules::WaitForAllWork
181     Записывает в Desc.SourceName значение UE::Private::AsyncMessageSyncPointDesc
182     Записывает в Desc.RegisteredName значение *GroupSyncPointName
184     Вызывает SyncMan->RegisterNewSyncPoint(Desc)
187   Записывает в PreviousTickFunction значение Func
190   Вызывает TickFunctions.Add(Group, MoveTemp(Func))
```

<a id="sym-216193"></a>

## FAsyncGameplayMessageSystem::DestroyTickFunctions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 194 · function

```
void FAsyncGameplayMessageSystem::DestroyTickFunctions()
```

AST · строки 194–222

```
196 Объявляет — using namespace UE::Tick;
198 Объявляет — FScopeLock WorkHandleLock(&WorkHandleCreationCS);
200 Объявляет — FTaskSyncManager* SyncMan = UE::Private::bUseTaskSyncManager ? FTaskSyncManager::Get() : nullptr;
202 Перебор — for (TPair<ETickingGroup, TSharedPtr<FTickFunction>>& Pair : TickFunctions)
204   Если (Pair.Value.IsValid())
206     Вызывает Pair.Value->UnRegisterTickFunction()
209   Если (SyncMan)
211     Объявляет — const FName* GroupSyncPointName = UE::Private::SyncPointTickGroupNames.Find(Pair.Key);
212     Вызывает check(GroupSyncPointName)
214     Вызывает SyncMan->UnregisterSyncPoint(*GroupSyncPointName, UE::Private::AsyncMessageSyncPointDesc)
218 Вызывает TickFunctions.Empty()
221 Вызывает WorkHandles.Empty()
```

<a id="sym-216194"></a>

## FAsyncGameplayMessageSystem::StartAsyncProcessForBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 224 · function

```
void FAsyncGameplayMessageSystem::StartAsyncProcessForBinding(const FAsyncMessageBindingOptions & Options)
```

AST с фрагментами · строки 224–256

```
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMessageSystem::StartAsyncProcessForBinding)
229 Вызывает check( Options.GetType() == FAsyncMessageBindingOptions::EBindingType::UseNamedThreads || Options.GetType() == FAsyncMessageBindingOptions::EBindingType::UseTaskPriorities)
235 Объявляет — TWeakPtr<FAsyncGameplayMessageSystem> WeakThisPtr = StaticCastWeakPtr<FAsyncGameplayMessageSystem>(this->AsWeak());
237 Объявляет — UE::Tasks::ETaskPriority TaskPri = Options.GetTaskPriority();
238 Объявляет — UE::Tasks::EExtendedTaskPriority ExtendedTaskPri = Options.GetExtendedTaskPriority();
241 Если (Options.GetType() == FAsyncMessageBindingOptions::EBindingType::UseNamedThreads)
243   Объявляет — const ENamedThreads::Type ThreadToProcessOn = Options.GetNamedThreads();
244   Фрагмент с неоднозначным синтаксисом — UE::Tasks::Private::TranslatePriority(ThreadToProcessOn, OUT TaskPri, OUT ExtendedTaskPri)
244   Операция — ;
247 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [WeakThisPtr, Options]() { if (TSharedPtr<FAsyncGameplayMessageSystem> This = WeakThisPtr.Pin()) { This->ProcessMessageQueueForBinding(Options); } }, TaskPri, ExtendedTaskPri)
```

<a id="sym-216195"></a>

## FAsyncGameplayMessageSystem::StartAsyncProcessForBinding::__anonf9ddb8f40102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 248 · function

```
FAsyncGameplayMessageSystem::StartAsyncProcessForBinding::__anonf9ddb8f40102()
```

Лямбда AST · строки 248–253

```
247 Захват лямбды — [WeakThisPtr, Options]
249 Если (TSharedPtr<FAsyncGameplayMessageSystem> This = WeakThisPtr.Pin())
251   Вызывает This->ProcessMessageQueueForBinding(Options)
```

<a id="sym-216196"></a>

## FAsyncGameplayMessageSystem::EnableExecutionForTickGroupBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 258 · function

```
void FAsyncGameplayMessageSystem::EnableExecutionForTickGroupBinding(const FAsyncMessageBindingOptions & Options)
```

AST · строки 258–291

```
260 Вызывает check(Options.GetType() == FAsyncMessageBindingOptions::EBindingType::UseTickGroup)
262 Если (!UE::Private::bUseTaskSyncManager)
264   Завершает вызов без значения
267 Объявляет — FScopeLock WorkHandleLock(&WorkHandleCreationCS);
269 Объявляет — const ETickingGroup Group = Options.GetTickGroup();
271 Объявляет — UE::Tick::FActiveSyncWorkHandle* WorkHandle = GetOrCreateWorkHandleForTickGroup(Group);
272 Если (!WorkHandle)
274   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Failed to get a work handle for group '%ls'. Messages will not be processed.", *UE::Private::LexToString(Options.GetTickGroup()))
276   Завершает вызов без значения
279 Объявляет — TSharedPtr<FTickFunction>* TickFunc = TickFunctions.Find(Group);
280 Если (!ensure(TickFunc))
282   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Failed to get a tick function '%ls'. Messages will not be processed.", *UE::Private::LexToString(Options.GetTickGroup()))
284   Завершает вызов без значения
287 Объявляет — const bool bSuccess = WorkHandle->RequestWork(TickFunc->Get(), UE::Tick::ESyncWorkRepetition::Once);
289 Вызывает UE_CLOGF(!bSuccess, LogAsyncMessageSystem, Error, "Failed to request work for group '%ls'. Messages will not be processed.", *UE::Private::LexToString(Options.GetTickGroup()))
```

<a id="sym-216197"></a>

## FAsyncGameplayMessageSystem::GetOrCreateWorkHandleForTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 293 · function

```
UE::Tick::FActiveSyncWorkHandle * FAsyncGameplayMessageSystem::GetOrCreateWorkHandleForTickGroup(const ETickingGroup Group)
```

AST · строки 293–342

```
295 Если (!ensure(UE::Private::bUseTaskSyncManager))
297   Возвращает nullptr
303 Если (UE::Tick::FActiveSyncWorkHandle* ExistingHandle = WorkHandles.Find(Group))
305   Возвращает ExistingHandle
308 Объявляет — UWorld* World = OuterWorld.Get();
309 Если (!World)
311   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Invalid world, cannot create work handles.")
312   Возвращает nullptr
315 Объявляет — using namespace UE::Tick;
316 Объявляет — FTaskSyncManager* SyncMan = FTaskSyncManager::Get();
317 Если (!SyncMan)
319   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Unable to get a valid FTaskSyncManager. Messages may not be processed.")
320   Возвращает nullptr
322 Объявляет — const FName* GroupSyncPointName = UE::Private::SyncPointTickGroupNames.Find(Group);
323 Вызывает check(GroupSyncPointName)
325 Объявляет — FSyncPointId SyncPoint = SyncMan->FindSyncPoint(World, *GroupSyncPointName);
326 Если (!SyncPoint.IsValid())
328   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Failed to get a sync point for group '%ls'. Messages will not be processed.", *UE::Private::LexToString(Group))
330   Возвращает nullptr
333 Объявляет — FActiveSyncWorkHandle WorkHandle;
334 Объявляет — FTaskSyncResult Res = SyncMan->RegisterWorkHandle(SyncPoint, WorkHandle);
335 Если (!ensure(Res.WasSuccessful()))
337   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Failed to register work handle for group '%ls'. Messages will not be processed.", *UE::Private::LexToString(Group))
341 Возвращает &WorkHandles.Add(Group, MoveTemp(WorkHandle))
```

<a id="sym-216198"></a>

## FAsyncGameplayMessageSystem::ProcessMessagesForTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncGameplayMessageSystem.cpp, строка 344 · function

```
void FAsyncGameplayMessageSystem::ProcessMessagesForTickGroup(const ETickingGroup TickGroup)
```

AST · строки 344–366

```
346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMessageSystem::ProcessMessagesForTickGroup)
348 Если (!OuterWorld.IsValid())
350   Вызывает UE_LOGF(LogAsyncMessageSystem, Warning, "[%s] OuterWorld weak pointer is no longer valid for message system. Messages will not be processed, and this system will be shut down.", __func__)
351   Вызывает Shutdown()
352   Завершает вызов без значения
355 Записывает в CurrentTickGroup значение TickGroup
357 Вызывает ensure(CurrentTickGroup >= EarliestSupportedTickGroup || CurrentTickGroup <= LatestSupportedTickGroup)
360 Объявляет — FAsyncMessageBindingOptions Options = {};
361 Вызывает Options.SetTickGroup(CurrentTickGroup)
363 Вызывает ProcessMessageQueueForBinding(Options)
365 Записывает в LastTickedGroup значение TickGroup
```

<a id="sym-216199"></a>

## FAsyncMessage::FAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 12 · function

```
FAsyncMessage::FAsyncMessage(const FAsyncMessageId & InMessageId,const FAsyncMessageId & InMessageSourceId,const double MessageTimestamp,const uint64 CurrentFrame,const uint32 InThreadQueuedFrom,const uint32 InMessageSequenceCount,FConstStructView InPayloadData,TWeakPtr<FAsyncMessageBindingEndpoint> InBindingEndpoint)
```

AST · строки 12–36

```
21 Инициализирует — : MessageId(InMessageId) , MessageSourceId(InMessageSourceId) , QueueTime(MessageTimestamp) , QueueFrame(CurrentFrame) , ThreadQueuedFrom(InThreadQueuedFrom) , SequenceId(InMessageSequenceCount) , PayloadCopy(InPayloadData) // <-- This is making a copy of the payload data!!! $$$ // It calls the explicit FInstancedStruct(const FConstStructView InOther) constructor // which is going to copy the UScriptStruct. // This is the same as : // PayloadCopy.InitializeAs(InPayloadData.GetScriptStruct(), InPayloadData.GetMemory()); // TODO: Use some custom linear allocator here on the message system to make the copying cheaper , BindingEndpoint(InBindingEndpoint)
34 Пустое тело функции.
```

<a id="sym-216200"></a>

## FAsyncMessage::GetQueueTimestamp

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 38 · function

```
double FAsyncMessage::GetQueueTimestamp() const
```

AST · строки 38–41

```
40 Возвращает QueueTime
```

<a id="sym-216201"></a>

## FAsyncMessage::GetQueueFrame

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 43 · function

```
uint64 FAsyncMessage::GetQueueFrame() const
```

AST · строки 43–46

```
45 Возвращает QueueFrame
```

<a id="sym-216202"></a>

## FAsyncMessage::GetThreadQueuedFromThreadId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 48 · function

```
uint32 FAsyncMessage::GetThreadQueuedFromThreadId() const
```

AST · строки 48–51

```
50 Возвращает ThreadQueuedFrom
```

<a id="sym-216203"></a>

## FAsyncMessage::GetSequenceId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 53 · function

```
uint32 FAsyncMessage::GetSequenceId() const
```

AST · строки 53–56

```
55 Возвращает SequenceId
```

<a id="sym-216204"></a>

## FAsyncMessage::GetMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 58 · function

```
FAsyncMessageId FAsyncMessage::GetMessageId() const
```

AST · строки 58–61

```
60 Возвращает MessageId
```

<a id="sym-216205"></a>

## FAsyncMessage::SetMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 63 · function

```
void FAsyncMessage::SetMessageId(const FAsyncMessageId & NewMessageId)
```

Выполняет присваивание MessageId из NewMessageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в MessageId значение NewMessageId
```

<a id="sym-216206"></a>

## FAsyncMessage::GetMessageSourceId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 68 · function

```
FAsyncMessageId FAsyncMessage::GetMessageSourceId() const
```

AST · строки 68–71

```
70 Возвращает MessageSourceId
```

<a id="sym-216207"></a>

## FAsyncMessage::GetPayloadView

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 73 · function

```
FStructView FAsyncMessage::GetPayloadView()
```

Возвращает результат FStructView с аргументами PayloadCopy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FStructView(PayloadCopy)
```

<a id="sym-216208"></a>

## FAsyncMessage::GetPayloadView

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 78 · function

```
FConstStructView FAsyncMessage::GetPayloadView() const
```

Возвращает результат FConstStructView с аргументами PayloadCopy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FConstStructView(PayloadCopy)
```

<a id="sym-216209"></a>

## FAsyncMessage::GetBindingEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 83 · function

```
TSharedPtr<FAsyncMessageBindingEndpoint> FAsyncMessage::GetBindingEndpoint() const
```

Возвращает результат BindingEndpoint.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает BindingEndpoint.Pin()
```

<a id="sym-216210"></a>

## FAsyncMessage::FMessageDebugData::GetOrCreateNativeCallstackAsString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 90 · function

```
const FString & FAsyncMessage::FMessageDebugData::GetOrCreateNativeCallstackAsString() const
```

Границы Ctags · строки 90–119

```
92 Если (NativeCallstackAsString.Len() > 0)
94   Возвращает NativeCallstackAsString
98 Цикл — for (int32 i = 0; i < NativeCallstack.Num(); i++)
100   Объявляет — FProgramCounterSymbolInfo LineInfo;
101   Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(NativeCallstack[i], LineInfo)
103   Объявляет — const ANSICHAR* FilenameWithoutPath = nullptr;
104   Если ((FilenameWithoutPath = FCStringAnsi::Strrchr(LineInfo.Filename, '/')) == nullptr)
106     Если ((FilenameWithoutPath = FCStringAnsi::Strrchr(LineInfo.Filename, '\\')) == nullptr)
108       Записывает в FilenameWithoutPath значение LineInfo.Filename
112   Объявляет — ANSICHAR LineString[MAX_SPRINTF];
113   Вызывает FCStringAnsi::Sprintf(LineString, "%-64s (%s:%i)\n", LineInfo.FunctionName, FilenameWithoutPath+1, LineInfo.LineNumber)
115   Вызывает NativeCallstackAsString.Append(LineString)
118 Возвращает NativeCallstackAsString
```

<a id="sym-216211"></a>

## FAsyncMessage::GetNativeCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 121 · function

```
const FString & FAsyncMessage::GetNativeCallstack() const
```

Границы Ctags · строки 121–125

```
123 Объявляет — static const FString Unknown = TEXT("Unknown");
124 Возвращает DebugData ? DebugData->GetOrCreateNativeCallstackAsString() : Unknown
```

<a id="sym-216212"></a>

## FAsyncMessage::GetBlueprintScriptCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 127 · function

```
const FString & FAsyncMessage::GetBlueprintScriptCallstack() const
```

Границы Ctags · строки 127–131

```
129 Объявляет — static const FString Unknown = TEXT("Unknown");
130 Возвращает DebugData ? DebugData->BlueprintScriptCallstack : Unknown
```

<a id="sym-216213"></a>

## FAsyncMessage::GetDebugMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 133 · function

```
const uint32 FAsyncMessage::GetDebugMessageId() const
```

Выбирает возвращаемое выражение по условию DebugData. При истинном условии вычисляется DebugData->MessageId, при ложном — 0u.

AST · строки 133–136

```
135 Возвращает DebugData ? DebugData->MessageId : 0u
```

<a id="sym-216214"></a>

## FAsyncMessage::SetDebugData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessage.cpp, строка 138 · function

```
void FAsyncMessage::SetDebugData(FMessageDebugData * InData)
```

Выполняет присваивание DebugData из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в DebugData значение InData
```

<a id="sym-216215"></a>

## UAsyncMessageBindingComponent::InitializeComponent

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingComponent.cpp, строка 8 · function

```
void UAsyncMessageBindingComponent::InitializeComponent()
```

AST · строки 8–13

```
10 Вызывает Super::InitializeComponent()
12 Вызывает CreateEndpoint()
```

<a id="sym-216216"></a>

## UAsyncMessageBindingComponent::UninitializeComponent

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingComponent.cpp, строка 15 · function

```
void UAsyncMessageBindingComponent::UninitializeComponent()
```

AST · строки 15–20

```
17 Вызывает Super::UninitializeComponent()
19 Вызывает CleanupEndpoint()
```

<a id="sym-216217"></a>

## UAsyncMessageBindingComponent::GetEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingComponent.cpp, строка 22 · function

```
TSharedPtr<FAsyncMessageBindingEndpoint> UAsyncMessageBindingComponent::GetEndpoint() const
```

AST · строки 22–25

```
24 Возвращает Endpoint
```

<a id="sym-216218"></a>

## UAsyncMessageBindingComponent::CreateEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingComponent.cpp, строка 27 · function

```
void UAsyncMessageBindingComponent::CreateEndpoint()
```

AST · строки 27–36

```
30 Если (Endpoint.IsValid())
32   Завершает вызов без значения
35 Записывает в Endpoint значение MakeShared<FAsyncMessageBindingEndpoint>()
```

<a id="sym-216219"></a>

## UAsyncMessageBindingComponent::CleanupEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingComponent.cpp, строка 38 · function

```
void UAsyncMessageBindingComponent::CleanupEndpoint()
```

Передаёт управление Endpoint.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Endpoint.Reset()
```

<a id="sym-216220"></a>

## FAsyncMessageBindingEndpoint::GetBoundDataForMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingEndpoint.cpp, строка 5 · function

```
FAsyncMessageBindingEndpoint::FAsyncMessageBoundData * FAsyncMessageBindingEndpoint::GetBoundDataForMessage(const FAsyncMessageId & MessageId)
```

Возвращает результат BoundMessageListenerMap.Find с аргументами MessageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает BoundMessageListenerMap.Find(MessageId)
```

<a id="sym-216221"></a>

## FAsyncMessageBindingEndpoint::FindOrAddMessageData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingEndpoint.cpp, строка 10 · function

```
FAsyncMessageBindingEndpoint::FAsyncMessageBoundData & FAsyncMessageBindingEndpoint::FindOrAddMessageData(const FAsyncMessageId & MessageId)
```

Возвращает результат BoundMessageListenerMap.FindOrAdd с аргументами MessageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10–13

```
12 Возвращает BoundMessageListenerMap.FindOrAdd(MessageId)
```

<a id="sym-216222"></a>

## FAsyncMessageBindingEndpoint::GetNumberOfBoundListeners

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingEndpoint.cpp, строка 15 · function

```
uint32 FAsyncMessageBindingEndpoint::GetNumberOfBoundListeners() const
```

AST · строки 15–29

```
17 Объявляет — uint32 Res = 0;
19 Перебор — for (const TPair<FAsyncMessageId, FAsyncMessageBindingEndpoint::FAsyncMessageBoundData>& MessagePair : BoundMessageListenerMap)
21   Объявляет — const FAsyncMessageBindingEndpoint::FAsyncMessageBoundData& BoundData = MessagePair.Value;
22   Перебор — for (const TPair<FAsyncMessageBindingOptions, TArray<FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>>>& ListenerPair : BoundData.ListenerMap)
24     Обновляет Res операцией += с ListenerPair.Value.Num()
28 Возвращает Res
```

<a id="sym-216223"></a>

## FAsyncMessageBindingEndpoint::IsHandleBound

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingEndpoint.cpp, строка 31 · function

```
bool FAsyncMessageBindingEndpoint::IsHandleBound(const FAsyncMessageHandle & Handle) const
```

AST · строки 31–50

```
33 Если (const FAsyncMessageBoundData* FoundBindingData = BoundMessageListenerMap.Find(Handle.GetBoundMessageId()))
35   Перебор — for (const TPair<FAsyncMessageBindingOptions, TArray<FAsyncMessageIndividualListener<FMessageCallbackFunc>>>& ListenerPair : FoundBindingData->ListenerMap)
37     Объявляет — const bool bHasHandle = ListenerPair.Value.ContainsByPredicate([Handle](const FAsyncMessageIndividualListener<FMessageCallbackFunc>& Listener) { return Listener.Handle == Handle; });
42     Если (bHasHandle)
44       Возвращает true
49 Возвращает false
```

<a id="sym-216224"></a>

## FAsyncMessageBindingEndpoint::IsHandleBound::__anonadc7fb5b0102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingEndpoint.cpp, строка 38 · function

```
FAsyncMessageBindingEndpoint::IsHandleBound::__anonadc7fb5b0102(const FAsyncMessageIndividualListener<FMessageCallbackFunc>& Listener)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [Handle]
39 Возвращает Listener.Handle == Handle
```

<a id="sym-216225"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 5 · function

```
FAsyncMessageBindingOptions::FAsyncMessageBindingOptions()
```

Передаёт управление SetTickGroup с аргументами TG_PostUpdateWork. Сам вызов записан как отдельная инструкция.

AST · строки 5–9

```
8 Вызывает SetTickGroup(TG_PostUpdateWork)
```

<a id="sym-216226"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 11 · function

```
FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const ETickingGroup DesiredTickGroup)
```

Передаёт управление SetTickGroup с аргументами DesiredTickGroup. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает SetTickGroup(DesiredTickGroup)
```

<a id="sym-216227"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 16 · function

```
FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const ENamedThreads::Type NamedThreads)
```

Передаёт управление SetNamedThreads с аргументами NamedThreads. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SetNamedThreads(NamedThreads)
```

<a id="sym-216228"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 21 · function

```
FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const UE::Tasks::ETaskPriority InTaskPriority,const UE::Tasks::EExtendedTaskPriority InExtendedTaskPriority)
```

Передаёт управление SetTaskPriorities с аргументами InTaskPriority, InExtendedTaskPriority. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SetTaskPriorities(InTaskPriority, InExtendedTaskPriority)
```

<a id="sym-216229"></a>

## FAsyncMessageBindingOptions::SetTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 26 · function

```
void FAsyncMessageBindingOptions::SetTickGroup(const ETickingGroup DesiredTickGroup)
```

AST · строки 26–30

```
28 Записывает в Type значение EBindingType::UseTickGroup
29 Записывает в ThreadOrGroup значение static_cast<int32>(DesiredTickGroup)
```

<a id="sym-216230"></a>

## FAsyncMessageBindingOptions::GetTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 32 · function

```
ETickingGroup FAsyncMessageBindingOptions::GetTickGroup() const
```

AST · строки 32–35

```
34 Возвращает (Type == EBindingType::UseTickGroup) ? static_cast<ETickingGroup>(ThreadOrGroup) : ETickingGroup::TG_MAX
```

<a id="sym-216231"></a>

## FAsyncMessageBindingOptions::SetNamedThreads

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 37 · function

```
void FAsyncMessageBindingOptions::SetNamedThreads(const ENamedThreads::Type NamedThreads)
```

AST · строки 37–41

```
39 Записывает в Type значение EBindingType::UseNamedThreads
40 Записывает в ThreadOrGroup значение static_cast<int32>(NamedThreads)
```

<a id="sym-216232"></a>

## FAsyncMessageBindingOptions::GetNamedThreads

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 43 · function

```
ENamedThreads::Type FAsyncMessageBindingOptions::GetNamedThreads() const
```

AST · строки 43–46

```
45 Возвращает (Type == EBindingType::UseNamedThreads) ? static_cast<ENamedThreads::Type>(ThreadOrGroup) : ENamedThreads::UnusedAnchor
```

<a id="sym-216233"></a>

## FAsyncMessageBindingOptions::SetTaskPriorities

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 48 · function

```
void FAsyncMessageBindingOptions::SetTaskPriorities(const UE::Tasks::ETaskPriority InTaskPriority,const UE::Tasks::EExtendedTaskPriority InExtendedTaskPriority)
```

AST · строки 48–53

```
50 Записывает в Type значение EBindingType::UseTaskPriorities
51 Записывает в TaskPriority значение InTaskPriority
52 Записывает в ExtendedTaskPriority значение InExtendedTaskPriority
```

<a id="sym-216234"></a>

## FAsyncMessageBindingOptions::GetTaskPriority

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 55 · function

```
UE::Tasks::ETaskPriority FAsyncMessageBindingOptions::GetTaskPriority() const
```

AST · строки 55–58

```
57 Возвращает (Type == EBindingType::UseTaskPriorities) ? TaskPriority : UE::Tasks::ETaskPriority::Default
```

<a id="sym-216235"></a>

## FAsyncMessageBindingOptions::GetExtendedTaskPriority

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBindingOptions.cpp, строка 60 · function

```
UE::Tasks::EExtendedTaskPriority FAsyncMessageBindingOptions::GetExtendedTaskPriority() const
```

AST · строки 60–63

```
62 Возвращает (Type == EBindingType::UseTaskPriorities) ? ExtendedTaskPriority : UE::Tasks::EExtendedTaskPriority::None
```

<a id="sym-216236"></a>

## UAsyncMessageSystemBlueprintLibrary::QueueAsyncMessageForBroadcast

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.cpp, строка 12 · function

```
bool UAsyncMessageSystemBlueprintLibrary::QueueAsyncMessageForBroadcast(UObject * WorldContextObject,const FAsyncMessageId & MessageId,const FInstancedStruct & Payload,TScriptInterface<IAsyncMessageBindingEndpointInterface> DesiredEndpoint)
```

AST · строки 12–40

```
18 Вызывает check(GEngine)
19 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
20 Если (!World)
22   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to queue message '%ls' for broadcasting: Unable to find a world.", __func__, *MessageId.ToString())
25   Возвращает false
28 Объявляет — TSharedPtr<FAsyncMessageSystemBase> Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem(World);
29 Если (!Sys.IsValid())
31   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to queue message '%ls' for broadcasting: Unable to find a message system for world '%ls'.", __func__, *MessageId.ToString(), *GetNameSafe(World))
34   Возвращает false
37 Объявляет — TWeakPtr<FAsyncMessageBindingEndpoint> WeakEndpoint = DesiredEndpoint ? DesiredEndpoint->GetEndpoint() : nullptr;
39 Возвращает Sys->QueueMessageForBroadcast(MessageId, Payload, WeakEndpoint)
```

<a id="sym-216237"></a>

## UAsyncMessageSystemBlueprintLibrary::Conv_AsyncMessageIdToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.cpp, строка 42 · function

```
FString UAsyncMessageSystemBlueprintLibrary::Conv_AsyncMessageIdToString(const FAsyncMessageId & MessageId)
```

Возвращает результат MessageId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает MessageId.ToString()
```

<a id="sym-216238"></a>

## UAsyncMessageSystemBlueprintLibrary::GetMessageNativeQueueCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.cpp, строка 47 · function

```
FString UAsyncMessageSystemBlueprintLibrary::GetMessageNativeQueueCallstack(const FAsyncMessage & Message)
```

AST · строки 47–54

```
49 Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
50   Возвращает Message.GetNativeCallstack()
51   Ветка препроцессора — #else
52     Возвращает TEXT("Unknown: ENABLE_ASYNC_MESSAGES_DEBUG is disabled in this build configuration")
```

<a id="sym-216239"></a>

## UAsyncMessageSystemBlueprintLibrary::GetMessageBlueprintScriptCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.cpp, строка 56 · function

```
FString UAsyncMessageSystemBlueprintLibrary::GetMessageBlueprintScriptCallstack(const FAsyncMessage & Message)
```

AST · строки 56–63

```
58 Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
59   Возвращает Message.GetBlueprintScriptCallstack()
60   Ветка препроцессора — #else
61     Возвращает TEXT("Unknown: ENABLE_ASYNC_MESSAGES_DEBUG is disabled in this build configuration")
```

<a id="sym-216240"></a>

## UAsyncMessageSystemBlueprintLibrary::QueueAsyncMessageForBroadcast

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.h, строка 33 · prototype

```
bool UAsyncMessageSystemBlueprintLibrary::QueueAsyncMessageForBroadcast(UObject * WorldContextObject,const FAsyncMessageId & MessageId,const FInstancedStruct & Payload,TScriptInterface<IAsyncMessageBindingEndpointInterface> DesiredEndpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216236)

Комментарий исходника

```
Queues the given async message for broadcast the next time that this
message system processes its message queue

@param MessageId		The message that you would like to queue for broadcasting
@param Payload		The payload data of this message. This payload data will be COPIED to the message queue to
					to make it safe for listeners on other threads.
@param DesiredEndpoint The endpoint which this listener should bind to. If nothing is provided, the default world endpoint will be used. 

@return True if this message had an listeners bound to it and it was successfully queued
```

<a id="sym-216241"></a>

## UAsyncMessageSystemBlueprintLibrary::Conv_AsyncMessageIdToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.h, строка 46 · prototype

```
FString UAsyncMessageSystemBlueprintLibrary::Conv_AsyncMessageIdToString(const FAsyncMessageId & MessageId)
```

[Разбор связанной реализации](symbols-0217.md#sym-216237)

Комментарий исходника

```
Get the string representation of the given Async Message Id.

@param MessageId The Message Id to get the string representation of
@return The String representation of the give async message Id
```

<a id="sym-216242"></a>

## UAsyncMessageSystemBlueprintLibrary::GetMessageNativeQueueCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.h, строка 57 · prototype

```
FString UAsyncMessageSystemBlueprintLibrary::GetMessageNativeQueueCallstack(const FAsyncMessage & Message)
```

[Разбор связанной реализации](symbols-0217.md#sym-216238)

Комментарий исходника

```
Gets the given message's callstack of when and where it was queued from native C++ code.

Note: bShouldRecordQueueCallstackOnMessages must be enabled in the project settings for this to have accurate data

@param Message The async message to get the callstack of to determine when and where it was queued.
@return The callstack of where the message was queued from
```

<a id="sym-216243"></a>

## UAsyncMessageSystemBlueprintLibrary::GetMessageBlueprintScriptCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageBlueprintLibrary.h, строка 68 · prototype

```
FString UAsyncMessageSystemBlueprintLibrary::GetMessageBlueprintScriptCallstack(const FAsyncMessage & Message)
```

[Разбор связанной реализации](symbols-0217.md#sym-216239)

Комментарий исходника

```
Gets the given message's callstack of when and where it was queued from in blueprints/script

Note: bShouldRecordQueueCallstackOnMessages must be enabled in the project settings for this to have accurate data

@param Message The async message to get the callstack of to determine when and where it was queued.
@return The script callstack of where the message was queued from
```

<a id="sym-216244"></a>

## UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 7 · function

```
bool UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystem() const
```

AST · строки 7–10

```
9 Возвращает bEnableWorldSubsystem
```

<a id="sym-216245"></a>

## UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystemInEditor

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 12 · function

```
bool UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystemInEditor() const
```

AST · строки 12–15

```
14 Возвращает bEnableWorldSubsystemInEditor
```

<a id="sym-216246"></a>

## UAsyncMessageDeveloperSettings::ShouldDebugMessageOnQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 17 · function

```
bool UAsyncMessageDeveloperSettings::ShouldDebugMessageOnQueue(const FAsyncMessageId & Message) const
```

AST · строки 17–30

```
19 Если (!bMessageQueueDebugEnabled)
21   Возвращает false
24 Если (bEnabledDebuggingForAllQueuedMessages)
26   Возвращает true
29 Возвращает EnabledDebugMessages.Contains(Message)
```

<a id="sym-216247"></a>

## UAsyncMessageDeveloperSettings::ShouldTriggerBreakPointOnMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 32 · function

```
bool UAsyncMessageDeveloperSettings::ShouldTriggerBreakPointOnMessageQueue() const
```

AST · строки 32–35

```
34 Возвращает bTriggerDebugBreakpointWhenMessageQueued
```

<a id="sym-216248"></a>

## UAsyncMessageDeveloperSettings::ShouldPrintScriptCallstackOnMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 37 · function

```
bool UAsyncMessageDeveloperSettings::ShouldPrintScriptCallstackOnMessageQueue() const
```

AST · строки 37–40

```
39 Возвращает bPrintScriptCallstackWhenMessageQueued
```

<a id="sym-216249"></a>

## UAsyncMessageDeveloperSettings::ShouldRecordQueueCallstackOnMessages

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.cpp, строка 42 · function

```
bool UAsyncMessageDeveloperSettings::ShouldRecordQueueCallstackOnMessages() const
```

AST · строки 42–45

```
44 Возвращает bShouldRecordQueueCallstackOnMessages
```

<a id="sym-216250"></a>

## UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 17 · prototype

```
bool UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystem() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216244)

<a id="sym-216251"></a>

## UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystemInEditor

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 18 · prototype

```
bool UAsyncMessageDeveloperSettings::GetShouldEnableWorldSubsystemInEditor() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216245)

<a id="sym-216252"></a>

## UAsyncMessageDeveloperSettings::ShouldDebugMessageOnQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 24 · prototype

```
bool UAsyncMessageDeveloperSettings::ShouldDebugMessageOnQueue(const FAsyncMessageId & Message) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216246)

Комментарий исходника

```
@param Message The message to check if it should have its stack trace dumped to the log 
@return True if this message should dump its current stack trace to the log
```

<a id="sym-216253"></a>

## UAsyncMessageDeveloperSettings::ShouldTriggerBreakPointOnMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 29 · prototype

```
bool UAsyncMessageDeveloperSettings::ShouldTriggerBreakPointOnMessageQueue() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216247)

Комментарий исходника

```
@return True if a breakpoint should be triggered when a message id with debugging enabled is queued for broadcast.
```

<a id="sym-216254"></a>

## UAsyncMessageDeveloperSettings::ShouldPrintScriptCallstackOnMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 34 · prototype

```
bool UAsyncMessageDeveloperSettings::ShouldPrintScriptCallstackOnMessageQueue() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216248)

Комментарий исходника

```
@return True if the Blueprint VM callstack should be printed when a message with debugging enabled is queued for broadcast.
```

<a id="sym-216255"></a>

## UAsyncMessageDeveloperSettings::ShouldRecordQueueCallstackOnMessages

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageDeveloperSettings.h, строка 41 · prototype

```
bool UAsyncMessageDeveloperSettings::ShouldRecordQueueCallstackOnMessages() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216249)

Комментарий исходника

```
@return True if the callstack should be recorded as a property on the Async Message itself. This
can make debugging where a message was queued from signifigantly easier if you are starting from the
listener.
```

<a id="sym-216256"></a>

## FAsyncMessageHandle::IsValid

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 10 · function

```
bool FAsyncMessageHandle::IsValid() const
```

Результат определяет оператор != для левого операнда InternalHandle и правого операнда FAsyncMessageHandle::InvalidHandleIndex.

AST · строки 10–13

```
12 Возвращает InternalHandle != FAsyncMessageHandle::InvalidHandleIndex
```

<a id="sym-216257"></a>

## FAsyncMessageHandle::GetId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 15 · function

```
uint32 FAsyncMessageHandle::GetId() const
```

AST · строки 15–18

```
17 Возвращает InternalHandle
```

<a id="sym-216258"></a>

## FAsyncMessageHandle::GetBoundMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 20 · function

```
FAsyncMessageId FAsyncMessageHandle::GetBoundMessageId() const
```

AST · строки 20–23

```
22 Возвращает BoundMessage
```

<a id="sym-216259"></a>

## FAsyncMessageHandle::ToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 25 · function

```
FString FAsyncMessageHandle::ToString() const
```

AST · строки 25–28

```
27 Возвращает FString::Printf(TEXT("%u"), InternalHandle)
```

<a id="sym-216260"></a>

## FAsyncMessageHandle::operator ==

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 30 · function

```
bool FAsyncMessageHandle::operator ==(const FAsyncMessageHandle & Other) const
```

AST · строки 30–33

```
32 Возвращает InternalHandle == Other.InternalHandle && BindingEndpoint == Other.BindingEndpoint
```

<a id="sym-216261"></a>

## FAsyncMessageHandle::operator !=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 35 · function

```
bool FAsyncMessageHandle::operator !=(const FAsyncMessageHandle & Other) const
```

AST · строки 35–38

```
37 Возвращает !(*this == Other)
```

<a id="sym-216262"></a>

## FAsyncMessageHandle::operator >=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 40 · function

```
bool FAsyncMessageHandle::operator >=(const FAsyncMessageHandle & Other) const
```

Результат определяет оператор >= для левого операнда InternalHandle и правого операнда Other.InternalHandle.

AST · строки 40–43

```
42 Возвращает InternalHandle >= Other.InternalHandle
```

<a id="sym-216263"></a>

## FAsyncMessageHandle::operator <

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 45 · function

```
bool FAsyncMessageHandle::operator <(const FAsyncMessageHandle & Other) const
```

Результат определяет оператор < для левого операнда InternalHandle и правого операнда Other.InternalHandle.

AST · строки 45–48

```
47 Возвращает InternalHandle < Other.InternalHandle
```

<a id="sym-216264"></a>

## FAsyncMessageHandle::GetBindingEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 50 · function

```
TSharedPtr<FAsyncMessageBindingEndpoint> FAsyncMessageHandle::GetBindingEndpoint() const
```

Возвращает результат BindingEndpoint.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает BindingEndpoint.Pin()
```

<a id="sym-216265"></a>

## GetTypeHash

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 55 · function

```
uint32 GetTypeHash(const FAsyncMessageHandle & InMapping)
```

Возвращает результат GetTypeHash с аргументами InMapping.InternalHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает GetTypeHash(InMapping.InternalHandle)
```

<a id="sym-216266"></a>

## FAsyncMessageHandle::FAsyncMessageHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageHandle.cpp, строка 62 · function

```
FAsyncMessageHandle::FAsyncMessageHandle(const uint32 InHandleValue,const FAsyncMessageId InBoundMessage,TWeakPtr<FAsyncMessageBindingEndpoint> InBindingEndpoint)
```

AST · строки 62–73

```
66 Инициализирует — : InternalHandle(InHandleValue) , BoundMessage(InBoundMessage) , BindingEndpoint(InBindingEndpoint)
70 Вызывает checkf(InHandleValue != InvalidHandleIndex, TEXT("'%ud' is an invalid value for FAsyncMessageHandle!"), InHandleValue)
71 Вызывает checkf(BoundMessage.IsValid(), TEXT("'%s' is an invalid FAsyncMessageId to create a handle for!"), *BoundMessage.ToString())
72 Вызывает checkf(BindingEndpoint.IsValid(), TEXT("Message handle for message '%s' does not have a valid handler!"), *BoundMessage.ToString())
```

<a id="sym-216267"></a>

## FAsyncMessageId::FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 12 · function

```
FAsyncMessageId::FAsyncMessageId(const FName MessageName)
```

AST · строки 12–15

```
13 Инициализирует — : InternalMessageTag(FGameplayTag::RequestGameplayTag(MessageName))
14 Пустое тело функции.
```

<a id="sym-216268"></a>

## FAsyncMessageId::FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 17 · function

```
FAsyncMessageId::FAsyncMessageId(const FGameplayTag & MessageTag)
```

AST · строки 17–20

```
18 Инициализирует — : InternalMessageTag(MessageTag)
19 Пустое тело функции.
```

<a id="sym-216269"></a>

## FAsyncMessageId::IsValid

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 22 · function

```
bool FAsyncMessageId::IsValid() const
```

Возвращает результат InternalMessageTag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает InternalMessageTag.IsValid()
```

<a id="sym-216270"></a>

## FAsyncMessageId::GetMessageName

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 27 · function

```
FName FAsyncMessageId::GetMessageName() const
```

Возвращает результат InternalMessageTag.GetTagName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает InternalMessageTag.GetTagName()
```

<a id="sym-216271"></a>

## FAsyncMessageId::ToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 32 · function

```
FString FAsyncMessageId::ToString() const
```

Возвращает результат InternalMessageTag.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает InternalMessageTag.ToString()
```

<a id="sym-216272"></a>

## FAsyncMessageId::GetParentMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 37 · function

```
FAsyncMessageId FAsyncMessageId::GetParentMessageId() const
```

AST · строки 37–40

```
39 Возвращает FAsyncMessageId(InternalMessageTag.RequestDirectParent())
```

<a id="sym-216273"></a>

## FAsyncMessageId::WalkMessageHierarchy

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageId.cpp, строка 42 · function

```
void FAsyncMessageId::WalkMessageHierarchy(const FAsyncMessageId StartingMessage,TFunctionRef<void (const FAsyncMessageId MessageId)> ForEachMessageFunc)
```

AST · строки 42–62

```
44 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageId::WalkMessageHierarchy)
46 Если (!ensure(StartingMessage.IsValid()))
48   Завершает вызов без значения
52 Вызывает ForEachMessageFunc(StartingMessage)
54 Объявляет — TArray<FGameplayTag> ParentTags;
55 Вызывает UGameplayTagsManager::Get().ExtractParentTags(StartingMessage.InternalMessageTag, ParentTags)
58 Перебор — for (const FGameplayTag& Parent : ParentTags)
60   Вызывает ForEachMessageFunc(FAsyncMessageId(Parent))
```

<a id="sym-216274"></a>

## FAsyncMessageStore::CreateDebugMessageData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 11 · function

```
uint32 FAsyncMessageStore::CreateDebugMessageData()
```

AST · строки 11–33

```
13 Объявляет — const uint32 DebugDataId = NextDebugMessageId++;
14 Объявляет — TTuple<uint32, FAsyncMessage::FMessageDebugData>& DebugData = MessageDebugCallstacks.Add(DebugDataId, TTuple<uint32, FAsyncMessage::FMessageDebugData>{ });
16 Записывает в DebugData.Value.MessageId значение DebugDataId
19 Объявляет — constexpr int32 StackTraceDepth = 32;
20 Объявляет — uint64 StackTrace[StackTraceDepth];
21 Объявляет — const uint32 StackDepth = FPlatformStackWalk::CaptureStackBackTrace(StackTrace, StackTraceDepth);
22 Объявляет — const uint32 NumStackItemsToSkip = 6;
24 Если (StackDepth > NumStackItemsToSkip)
26   Записывает в DebugData.Value.NativeCallstack значение TArray<uint64>(&StackTrace[NumStackItemsToSkip], StackDepth - NumStackItemsToSkip)
30 Записывает в DebugData.Value.BlueprintScriptCallstack значение FFrame::GetScriptCallstack()
32 Возвращает DebugDataId
```

<a id="sym-216275"></a>

## FAsyncMessageStore::EnqueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 36 · function

```
uint32 FAsyncMessageStore::EnqueueMessage(FAsyncMessage && MessageToQueue,OUT TArray<FAsyncMessageBindingOptions> & BindingTypesAddedTo)
```

AST · строки 36–87

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageStore::EnqueueMessage)
41 Вызывает BindingTypesAddedTo.Reset()
43 Объявляет — FScopeLock QueueLock(&MessageQueueCriticalSection);
45 Объявляет — uint32 NumQueuesAddedTo = 0u;
47 Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
48   Объявляет — const bool bRecordQueueCallstack = GetDefault<UAsyncMessageDeveloperSettings>()->ShouldRecordQueueCallstackOnMessages();
49   Объявляет — uint32 DebugDataId = 0u;
53 Вызывает FAsyncMessageId::WalkMessageHierarchy(MessageToQueue.GetMessageId(), [&](const FAsyncMessageId& CurrentMessageId) { // Queue this message to each of the bound options for (TPair<FAsyncMessageBindingOptions, FBindingOptionsMessageQueue>& Pair : MessageBindingQueues) { // Only add this message to a queue if we know that it has a listener for this particular message. if (Pair.Value.MessagesWithTheseBindings.Contains(CurrentMessageId) && !BindingTypesAddedTo.Contains(Pair.Key)) { const int32 AddedMessageIdx = Pair.Value.MessageQueue->Add(MessageToQueue); ++NumQueuesAddedTo; BindingTypesAddedTo.Emplace(Pair.Key); #if ENABLE_ASYNC_MESSAGES_DEBUG if (bRecordQueueCallstack) { // Find or create debug data here and set a pointer to it on each message if (DebugDataId == 0u) { DebugDataId = CreateDebugMessageData(); } TTuple<uint32, FAsyncMessage::FMessageDebugData>& DebugData = MessageDebugCallstacks[DebugDataId]; ++DebugData.Key; check(DebugData.Key == NumQueuesAddedTo); (*Pair.Value.MessageQueue)[AddedMessageIdx].SetDebugData(&DebugData.Value); } #endif // #if ENABLE_ASYNC_MESSAGES_DEBUG } } })
86 Возвращает NumQueuesAddedTo
```

<a id="sym-216276"></a>

## FAsyncMessageStore::EnqueueMessage::__anon0b5effcc0102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 54 · function

```
FAsyncMessageStore::EnqueueMessage::__anon0b5effcc0102(const FAsyncMessageId& CurrentMessageId)
```

Лямбда AST · строки 54–84

```
53 Захват лямбды — [&]
56 Перебор — for (TPair<FAsyncMessageBindingOptions, FBindingOptionsMessageQueue>& Pair : MessageBindingQueues)
59   Если (Pair.Value.MessagesWithTheseBindings.Contains(CurrentMessageId) && !BindingTypesAddedTo.Contains(Pair.Key))
61     Объявляет — const int32 AddedMessageIdx = Pair.Value.MessageQueue->Add(MessageToQueue);
62     Операция — ++NumQueuesAddedTo
64     Вызывает BindingTypesAddedTo.Emplace(Pair.Key)
66     Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
67       Если (bRecordQueueCallstack)
70         Если (DebugDataId == 0u)
72           Записывает в DebugDataId значение CreateDebugMessageData()
75         Объявляет — TTuple<uint32, FAsyncMessage::FMessageDebugData>& DebugData = MessageDebugCallstacks[DebugDataId];
76         Операция — ++DebugData.Key
77         Вызывает check(DebugData.Key == NumQueuesAddedTo)
79         Вызывает (*Pair.Value.MessageQueue)[AddedMessageIdx].SetDebugData(&DebugData.Value)
```

<a id="sym-216277"></a>

## FAsyncMessageStore::GetNextMessageForBindingOption

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 89 · function

```
TOptional<FAsyncMessage> FAsyncMessageStore::GetNextMessageForBindingOption(const FAsyncMessageBindingOptions & Binding)
```

AST · строки 89–125

```
92 Объявляет — FScopeLock QueueLock(&MessageQueueCriticalSection);
94 Если (FBindingOptionsMessageQueue* QueueContainer = MessageBindingQueues.Find(Binding))
97   Если (!QueueContainer->MessageQueue->IsEmpty())
99     Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
100       Объявляет — TOptional<FAsyncMessage> OutVal{ QueueContainer->MessageQueue->Pop(EAllowShrinking::No) };
104       Если (OutVal.IsSet())
106         Объявляет — const uint32 DebugMessageId = (*OutVal).GetDebugMessageId();
107         Если (TTuple<uint32, FAsyncMessage::FMessageDebugData>* Data = MessageDebugCallstacks.Find(DebugMessageId))
109           Операция — --Data->Key
110           Если (Data->Key == 0)
112             Вызывает MessageDebugCallstacks.Remove(DebugMessageId)
117       Возвращает OutVal
118       Ветка препроцессора — #else
119         Возвращает QueueContainer->MessageQueue->Pop(EAllowShrinking::No)
124 Возвращает TOptional<FAsyncMessage>{}
```

<a id="sym-216278"></a>

## FAsyncMessageStore::AddMessageToBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 127 · function

```
void FAsyncMessageStore::AddMessageToBinding(const FAsyncMessageId & MessageId,const FAsyncMessageBindingOptions & Binding)
```

AST · строки 127–136

```
129 Объявляет — FScopeLock QueueLock(&MessageQueueCriticalSection);
131 Объявляет — FBindingOptionsMessageQueue& QueueData = MessageBindingQueues.FindOrAdd(Binding);
134 Объявляет — uint32& Count = QueueData.MessagesWithTheseBindings.FindOrAdd(MessageId, /* default value */ 0u);
135 Операция — ++Count
```

<a id="sym-216279"></a>

## FAsyncMessageStore::RemoveMessageFromBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 138 · function

```
bool FAsyncMessageStore::RemoveMessageFromBinding(const FAsyncMessageId & MessageId,const FAsyncMessageBindingOptions & Binding)
```

AST · строки 138–164

```
140 Объявляет — FScopeLock QueueLock(&MessageQueueCriticalSection);
143 Объявляет — FBindingOptionsMessageQueue* QueueData = MessageBindingQueues.Find(Binding);
144 Если (!QueueData)
146   Возвращает false
150 Если (uint32* Count = QueueData->MessagesWithTheseBindings.Find(MessageId))
152   Операция — (*Count)--
155   Если ((*Count) == 0u)
158     Возвращает QueueData->MessagesWithTheseBindings.Remove(MessageId) > 0
163 Возвращает false
```

<a id="sym-216280"></a>

## FAsyncMessageStore::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageStore.cpp, строка 166 · function

```
void FAsyncMessageStore::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 166–180

```
168 Объявляет — FScopeLock QueueLock(&MessageQueueCriticalSection);
171 Перебор — for (TPair<FAsyncMessageBindingOptions, FBindingOptionsMessageQueue>& Pair : MessageBindingQueues)
173   Объявляет — FBindingOptionsMessageQueue& QueueData = Pair.Value;
175   Перебор — for (FAsyncMessage& Message : *(QueueData.MessageQueue.Get()))
177     Вызывает Message.AddReferencedObjects(Collector)
```

<a id="sym-216281"></a>

## FAsyncMessageSystemBase::~FAsyncMessageSystemBase

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 16 · function

```
FAsyncMessageSystemBase::~FAsyncMessageSystemBase()
```

AST · строки 16–20

```
19 Вызывает ensureMsgf(bIsShuttingDown == true, TEXT("A message system was destructed but did not have its shutdown function called"))
```

<a id="sym-216282"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 22 · function

```
FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,FMessageCallbackFunc && Callback,const FAsyncMessageBindingOptions & Options,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

AST · строки 22–37

```
28 Объявляет — const FAsyncMessageHandle OutHandle = GenerateNextValidMessageHandle(MessageId, BindingEndpoint);
30 Объявляет — const bool bWasSuccessfullyBound = BindListener_Impl( OutHandle, MessageId, MoveTemp(Callback), Options);
36 Возвращает bWasSuccessfullyBound ? OutHandle : FAsyncMessageHandle::Invalid
```

<a id="sym-216283"></a>

## FAsyncMessageSystemBase::UnbindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 39 · function

```
void FAsyncMessageSystemBase::UnbindListener(const FAsyncMessageHandle & HandleToUnbind)
```

Передаёт управление UnbindListener_Impl с аргументами HandleToUnbind. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает UnbindListener_Impl(HandleToUnbind)
```

<a id="sym-216284"></a>

## FAsyncMessageSystemBase::QueueMessageForBroadcast

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 44 · function

```
bool FAsyncMessageSystemBase::QueueMessageForBroadcast(const FAsyncMessageId MessageId,FConstStructView PayloadData,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

AST · строки 44–97

```
49 Ветка препроцессора — #if ENABLE_ASYNC_MESSAGES_DEBUG
50   Объявляет — const UAsyncMessageDeveloperSettings* Settings = GetDefault<UAsyncMessageDeveloperSettings>();
53   Если (Settings && Settings->ShouldDebugMessageOnQueue(MessageId))
55     Объявляет — const uint32 ThreadQueuedFrom = FPlatformTLS::GetCurrentThreadId();
56     Объявляет — const FString Heading = FString::Printf(TEXT("=== Message '%s' queued from thread %u ==="), *MessageId.ToString(), ThreadQueuedFrom);
58     Вызывает FDebug::DumpStackTraceToLog(*Heading, ELogVerbosity::Display)
61     Если (Settings->ShouldPrintScriptCallstackOnMessageQueue())
63       Вызывает PrintScriptCallstack()
76     Если (Settings->ShouldTriggerBreakPointOnMessageQueue())
78       Вызывает UE_DEBUG_BREAK()
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::QueueMessageForBroadcast)
87 Если (!DefaultBindingEndpoint.IsValid())
89   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Failed to queue message: There is no valid DefaultBindingEndpoint on this message system.", __func__)
90   Возвращает false
93 Возвращает QueueMessageForBroadcast_Impl( MessageId, MoveTemp(PayloadData), BindingEndpoint.IsValid() ? BindingEndpoint : DefaultBindingEndpoint)
```

<a id="sym-216285"></a>

## FAsyncMessageSystemBase::ProcessMessageQueueForBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 99 · function

```
void FAsyncMessageSystemBase::ProcessMessageQueueForBinding(const FAsyncMessageBindingOptions & Options)
```

AST · строки 99–109

```
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::ProcessMessageQueueForBinding)
105 Вызывает PreProcessMessagesQueue(Options)
108 Вызывает ProcessMessageQueueForBinding_Impl(Options)
```

<a id="sym-216286"></a>

## FAsyncMessageSystemBase::Startup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 111 · function

```
void FAsyncMessageSystemBase::Startup()
```

AST · строки 111–123

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::Startup)
115 Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "[%s] Message System Startup...", __func__)
117 Вызывает checkf(bIsShuttingDown == false && DefaultBindingEndpoint.IsValid() == false, TEXT("Attempting to restart a message system is not supported."))
120 Записывает в DefaultBindingEndpoint значение MakeShared<FAsyncMessageBindingEndpoint>()
122 Вызывает Startup_Impl()
```

<a id="sym-216287"></a>

## FAsyncMessageSystemBase::Shutdown

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 125 · function

```
void FAsyncMessageSystemBase::Shutdown()
```

AST · строки 125–138

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::Shutdown)
129 Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "[%s] Message System Shutdown...", __func__)
133 Записывает в bIsShuttingDown значение true
135 Вызывает DefaultBindingEndpoint.Reset()
137 Вызывает Shutdown_Impl()
```

<a id="sym-216288"></a>

## FAsyncMessageSystemBase::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 140 · function

```
void FAsyncMessageSystemBase::AddReferencedObjects(UObject * InReferencer,FReferenceCollector & Collector)
```

Передаёт управление MessageStore.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 140–149

```
143 Вызывает MessageStore.AddReferencedObjects(Collector)
```

<a id="sym-216289"></a>

## FAsyncMessageSystemBase::BindListener_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 154 · function

```
bool FAsyncMessageSystemBase::BindListener_Impl(const FAsyncMessageHandle & HandleToBindTo,const FAsyncMessageId MessageId,FMessageCallbackFunc && Callback,const FAsyncMessageBindingOptions & Options)
```

AST · строки 154–206

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::BindListener_Impl)
163 Если (bIsShuttingDown)
165   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to bind an message listener to message '%ls' during shutdown.", __func__, *MessageId.ToString())
168   Возвращает false
172 Если (!MessageId.IsValid())
174   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to bind an message listener to invalid message name '%ls'", __func__, *MessageId.ToString())
177   Возвращает false
180 Если (!HandleToBindTo.IsValid())
182   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to bind message '%ls' to invalid handle '%ls'", __func__, *MessageId.ToString(), *HandleToBindTo.ToString())
185   Возвращает false
189 Вызывает MessageStore.AddMessageToBinding(MessageId, Options)
192 Вызывает PendingBoundListenerQueue.Enqueue( FPendingBoundListener<FMessageCallbackFunc> { .MessageId = MessageId, .Data = FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc> { .Handle = HandleToBindTo, .Callback = MoveTempIfPossible(Callback) }, .Options = Options })
205 Возвращает true
```

<a id="sym-216290"></a>

## FAsyncMessageSystemBase::UnbindListener_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 208 · function

```
void FAsyncMessageSystemBase::UnbindListener_Impl(const FAsyncMessageHandle & HandleToUnbind)
```

AST · строки 208–214

```
210 Если (HandleToUnbind.IsValid())
212   Вызывает MessageHandlesPendingRemoval.Enqueue(HandleToUnbind)
```

<a id="sym-216291"></a>

## FAsyncMessageSystemBase::QueueMessageForBroadcast_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 216 · function

```
bool FAsyncMessageSystemBase::QueueMessageForBroadcast_Impl(const FAsyncMessageId MessageId,FConstStructView PayloadData,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

AST с фрагментами · строки 216–284

```
222 Если (bIsShuttingDown)
224   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to queue an message '%ls' during shutdown. The message will not be queued", __func__, *MessageId.ToString())
227   Возвращает false
231 Если (!MessageId.IsValid())
233   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to queue an invalid message id  '%ls', the message will not be queued", __func__, *MessageId.ToString())
236   Возвращает false
250 Объявляет — const double QueueTime = FApp::GetCurrentTime();
251 Объявляет — const uint64 QueuedFrame = GFrameCounter;
252 Объявляет — const uint32 ThreadQueuedFrom = FPlatformTLS::GetCurrentThreadId();
253 Объявляет — const uint32 MessageSequence = NextMessageSequence++;
255 Объявляет — uint32 NumQueuesAddedTo = 0u;
256 Объявляет — TArray<FAsyncMessageBindingOptions> BoundTypes;
259 Объявляет — FAsyncMessage NewMessage ( /* .MessageId= */ MessageId, /* .MessageSourceId= */ MessageId, /* .QueueTime= */ QueueTime, /* .QueueFrame= */ QueuedFrame, /* .ThreadQueuedFrom= */ ThreadQueuedFrom, /* .SequenceId= */ MessageSequence, /* Payload= */ MoveTemp(PayloadData), // <--- Note: The payload data is going to be copied for each message in the queue /* BindingEndpoint= */ BindingEndpoint );
272 Обновляет NumQueuesAddedTo операцией += с MessageStore.EnqueueMessage(MoveTemp(NewMessage), OUT BoundTypes)
274 Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "[%s] message '%ls' was added to %u binding queues", __func__, *MessageId.ToString(), NumQueuesAddedTo)
279 Вызывает PostQueueMessage(MessageId, BoundTypes)
283 Возвращает NumQueuesAddedTo > 0u
```

<a id="sym-216292"></a>

## FAsyncMessageSystemBase::PreProcessMessagesQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 286 · function

```
void FAsyncMessageSystemBase::PreProcessMessagesQueue(const FAsyncMessageBindingOptions & Options)
```

AST · строки 286–295

```
288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::PreProcessMessagesQueue)
291 Вызывает ProcessUnbindHandleRequests()
294 Вызывает ProcessListenersPendingBinding()
```

<a id="sym-216293"></a>

## FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 297 · function

```
void FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl(const FAsyncMessageBindingOptions & Options)
```

AST · строки 297–378

```
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl)
301 Если (bIsShuttingDown)
303   Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "[%s] Attempting to Process Message Queue during shutdown, exiting", __func__)
304   Завершает вызов без значения
308 Записывает в NextMessageSequence значение 0u
312 Объявляет — FScopeLock ListenerLock(&MessageListenerMapCS);
314 Объявляет — uint32 ProcessedMessages = 0u;
315 Объявляет — uint32 MessagesCalled = 0u;
318 Объявляет — TOptional<FAsyncMessage> OptionalNextMessage = MessageStore.GetNextMessageForBindingOption(Options);
319 Цикл с условием — while (OptionalNextMessage.IsSet())
321   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl::SingleMessage)
323   Объявляет — FAsyncMessage& Message = OptionalNextMessage.GetValue();
332   Объявляет — TSharedPtr<FAsyncMessageBindingEndpoint> MessageHandler = Message.GetBindingEndpoint();
337   Если (MessageHandler.IsValid())
340     Вызывает FAsyncMessageId::WalkMessageHierarchy(Message.GetMessageId(), [&](const FAsyncMessageId CurrentMessageId) { // Set this message ID to the current message id Message.SetMessageId(CurrentMessageId); // If we know of any bound listeners to this message, notify them. if (const FAsyncMessageBindingEndpoint::FAsyncMessageBoundData* BoundData = MessageHandler->GetBoundDataForMessage(Message.GetMessageId())) { // Look for any listeners associated with this binding option if (const TArray<FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>>* Listeners = BoundData->ListenerMap.Find(Options)) { for (const FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>& Listener : *Listeners) { // As long as the callback for this listener is valid, broadcast it if (Listener.Callback) { // Broadcast to the listener! Listener.Callback(Message); MessagesCalled++; } // Otherwise, this callback is no long valid (the lambda may have gone out of scope) // and we should unbind it so that we don't bother trying to call it again else { UnbindListener(Listener.Handle); } } } } })
373   Записывает в OptionalNextMessage значение MessageStore.GetNextMessageForBindingOption(Options)
376 Вызывает UE_CLOGF(ProcessedMessages > 0, LogAsyncMessageSystem, VeryVerbose, "[%s] Processed %u messages. Called %u message listeners.", __func__, ProcessedMessages, MessagesCalled)
```

<a id="sym-216294"></a>

## FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl::__anona28cafff0102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 341 · function

```
FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl::__anona28cafff0102(const FAsyncMessageId CurrentMessageId)
```

Лямбда AST · строки 341–370

```
340 Захват лямбды — [&]
343 Вызывает Message.SetMessageId(CurrentMessageId)
346 Если (const FAsyncMessageBindingEndpoint::FAsyncMessageBoundData* BoundData = MessageHandler->GetBoundDataForMessage(Message.GetMessageId()))
349   Если (const TArray<FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>>* Listeners = BoundData->ListenerMap.Find(Options))
351     Перебор — for (const FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>& Listener : *Listeners)
354       Если (Listener.Callback)
357         Вызывает Listener.Callback(Message)
359         Операция — MessagesCalled++
363       Иначе
365         Вызывает UnbindListener(Listener.Handle)
```

<a id="sym-216295"></a>

## FAsyncMessageSystemBase::ProcessUnbindHandleRequests

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 380 · function

```
void FAsyncMessageSystemBase::ProcessUnbindHandleRequests()
```

AST · строки 380–433

```
382 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::ProcessUnbindHandleRequests)
384 Если (MessageHandlesPendingRemoval.IsEmpty())
386   Завершает вызов без значения
389 Объявляет — FScopeLock MessageListenerMapLock(&MessageListenerMapCS);
391 Объявляет — TOptional<FAsyncMessageHandle> HandleToRemoveOpt = MessageHandlesPendingRemoval.Dequeue();
392 Цикл с условием — while (HandleToRemoveOpt.IsSet())
394   Объявляет — FAsyncMessageHandle& HandleToRemove = HandleToRemoveOpt.GetValue();
396   Если (TSharedPtr<FAsyncMessageBindingEndpoint> Endpoint = HandleToRemove.GetBindingEndpoint())
398     Если (FAsyncMessageBindingEndpoint::FAsyncMessageBoundData* FoundBindingData = Endpoint->GetBoundDataForMessage(HandleToRemove.GetBoundMessageId()))
401       Перебор — for (auto& BindingPair : FoundBindingData->ListenerMap)
403         Объявляет — TArray<FAsyncMessageBindingEndpoint::FAsyncMessageIndividualListener<FMessageCallbackFunc>>& Listeners = BindingPair.Value;
406         Цикл — for (int32 i = Listeners.Num() - 1; i >= 0; --i)
408           Если (Listeners[i].Handle == HandleToRemove)
410             Вызывает MessageStore.RemoveMessageFromBinding(Listeners[i].Handle.GetBoundMessageId(), BindingPair.Key)
411             Вызывает Listeners.RemoveAt(i)
416     Иначе
421       Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "Handle: %ls -- No binding data found. That means this listener has not been fully added yet. We will prevent it from being added instead of removing it.", *HandleToRemove.ToString())
422       Вызывает IncompleteBoundHandlesToRemove.Add(HandleToRemove)
425   Иначе
427     Вызывает UE_LOGF(LogAsyncMessageSystem, Error, "Attempting to unbind from an invalid endpoint. Failed to remove listeners for handle: %ls", *HandleToRemove.ToString())
431   Записывает в HandleToRemoveOpt значение MessageHandlesPendingRemoval.Dequeue()
```

<a id="sym-216296"></a>

## FAsyncMessageSystemBase::ProcessListenersPendingBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 435 · function

```
void FAsyncMessageSystemBase::ProcessListenersPendingBinding()
```

AST · строки 435–476

```
437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMessageSystemBase::ProcessListenersPendingBinding)
439 Если (PendingBoundListenerQueue.IsEmpty())
441   Завершает вызов без значения
446 Объявляет — FScopeLock ListenerLock(&MessageListenerMapCS);
449 Объявляет — TOptional<FPendingBoundListener<FMessageCallbackFunc>> ListenerToBind = PendingBoundListenerQueue.Dequeue();
450 Цикл с условием — while (ListenerToBind.IsSet())
452   Объявляет — TSharedPtr<FAsyncMessageBindingEndpoint> MessageHandler = ListenerToBind->Data.Handle.GetBindingEndpoint();
455   Если (!IncompleteBoundHandlesToRemove.Contains(ListenerToBind->Data.Handle))
458     Объявляет — FAsyncMessageBindingEndpoint::FAsyncMessageBoundData& MessageData = MessageHandler->FindOrAddMessageData(ListenerToBind->MessageId);
461     Вызывает MessageData.ListenerMap.FindOrAdd(ListenerToBind->Options).Add(MoveTemp(ListenerToBind->Data))
463   Иначе
465     Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "Skipping pending binding to handle %ls because it was already marked for unbinding.", *ListenerToBind->Data.Handle.ToString())
468   Записывает в ListenerToBind значение PendingBoundListenerQueue.Dequeue()
472 Вызывает IncompleteBoundHandlesToRemove.Empty()
475 Вызывает check(PendingBoundListenerQueue.IsEmpty())
```

<a id="sym-216297"></a>

## FAsyncMessageSystemBase::GenerateNextValidMessageHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 478 · function

```
FAsyncMessageHandle FAsyncMessageSystemBase::GenerateNextValidMessageHandle(const FAsyncMessageId ForMessageId,TWeakPtr<FAsyncMessageBindingEndpoint> Endpoint)
```

AST · строки 478–494

```
483 Объявляет — uint32 HandleValue = ++NextMessageHandleId;
484 Если (HandleValue == 0)
486   Записывает в HandleValue значение ++NextMessageHandleId
490   Вызывает UE_LOGF(LogAsyncMessageSystem, Warning, "The Async Message Handle index has been wrapped!")
493 Возвращает FAsyncMessageHandle(HandleValue, ForMessageId, Endpoint.IsValid() ? Endpoint : DefaultBindingEndpoint)
```

<a id="sym-216298"></a>

## FAsyncMessageSystemBase::GenerateHandleAtIndex

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemBase.cpp, строка 498 · function

```
FAsyncMessageHandle FAsyncMessageSystemBase::GenerateHandleAtIndex(const uint32 Index,const FAsyncMessageId & ForId,TWeakPtr<FAsyncMessageBindingEndpoint> Endpoint)
```

Возвращает результат FAsyncMessageHandle с аргументами Index, ForId, Endpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает FAsyncMessageHandle(Index, ForId, Endpoint)
```

<a id="sym-216299"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemLogs.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAsyncMessageSystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216300"></a>

## FAsyncMessageSystemModule::IsAvailable

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemModule.cpp, строка 6 · function

```
bool FAsyncMessageSystemModule::IsAvailable()
```

AST · строки 6–9

```
8 Возвращает FModuleManager::Get().IsModuleLoaded("AsyncMessageSystem")
```

<a id="sym-216301"></a>

## FAsyncMessageSystemModule::IsAvailable

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageSystemModule.h, строка 16 · prototype

```
bool FAsyncMessageSystemModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0217.md#sym-216300)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-216302"></a>

## UAsyncMessageWorldSubsystem::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 10 · function

```
void UAsyncMessageWorldSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 10–20

```
12 Вызывает Super::AddReferencedObjects(InThis, Collector)
14 Объявляет — UAsyncMessageWorldSubsystem* ThisPtr = CastChecked<UAsyncMessageWorldSubsystem>(InThis);
16 Если (ThisPtr->MessageSystem.IsValid())
18   Вызывает ThisPtr->MessageSystem->AddReferencedObjects(InThis, Collector)
```

<a id="sym-216303"></a>

## UE::Private::ShouldCreateWorldSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 24 · function

```
bool UE::Private::ShouldCreateWorldSubsystem(const UWorld * ForWorld)
```

AST · строки 24–39

```
26 Если (!ForWorld)
28   Возвращает false
30 Объявляет — const UAsyncMessageDeveloperSettings* Settings = GetDefault<UAsyncMessageDeveloperSettings>();
33 Если (ForWorld->WorldType == EWorldType::Editor)
35   Возвращает Settings->GetShouldEnableWorldSubsystemInEditor()
38 Возвращает Settings->GetShouldEnableWorldSubsystem()
```

<a id="sym-216304"></a>

## UAsyncMessageWorldSubsystem::ShouldCreateSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 42 · function

```
bool UAsyncMessageWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 42–51

```
44 Если (!UE::Private::ShouldCreateWorldSubsystem(Cast<UWorld>(Outer)))
46   Возвращает false
50 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-216305"></a>

## UAsyncMessageWorldSubsystem::Initialize

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 53 · function

```
void UAsyncMessageWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 53–58

```
55 Вызывает Super::Initialize(Collection)
57 Вызывает InitMessageSystem()
```

<a id="sym-216306"></a>

## UAsyncMessageWorldSubsystem::Deinitialize

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 60 · function

```
void UAsyncMessageWorldSubsystem::Deinitialize()
```

AST · строки 60–65

```
62 Вызывает Super::Deinitialize()
64 Вызывает ShutdownMessageSystem()
```

<a id="sym-216307"></a>

## UAsyncMessageWorldSubsystem::InitMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 67 · function

```
void UAsyncMessageWorldSubsystem::InitMessageSystem()
```

AST · строки 67–74

```
69 Вызывает check(!MessageSystem.IsValid())
71 Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "[%s] Init world message system for world '%ls'", __func__, *GetNameSafe(GetWorld()))
73 Записывает в MessageSystem значение FAsyncMessageSystemBase::CreateMessageSystem<FAsyncGameplayMessageSystem>(GetWorld())
```

<a id="sym-216308"></a>

## UAsyncMessageWorldSubsystem::ShutdownMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/AsyncMessageWorldSubsystem.cpp, строка 76 · function

```
void UAsyncMessageWorldSubsystem::ShutdownMessageSystem()
```

AST · строки 76–88

```
78 Если (ensure(MessageSystem.IsValid()))
80   Вызывает UE_LOGF(LogAsyncMessageSystem, Verbose, "[%s] Shutdown world message system for world '%ls'", __func__, *GetNameSafe(GetWorld()))
82   Вызывает MessageSystem->Shutdown()
84   Вызывает MessageSystem.Reset()
87 Вызывает OnShutdownMessageSystem.Broadcast()
```

<a id="sym-216309"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::Startup_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 31 · function

```
void UE::AsyncMessageSystem::FTestMessageSystem::Startup_Impl()
```

Выполняет присваивание bHasStarted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в bHasStarted значение true
```

<a id="sym-216310"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::Shutdown_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 36 · function

```
void UE::AsyncMessageSystem::FTestMessageSystem::Shutdown_Impl()
```

Выполняет присваивание bHasShutdown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в bHasShutdown значение true
```

<a id="sym-216311"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::PostQueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 41 · function

```
void UE::AsyncMessageSystem::FTestMessageSystem::PostQueueMessage(const FAsyncMessageId MessageId,const TArray<FAsyncMessageBindingOptions> & OptionsBoundTo)
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-216312"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::GenerateHandleAtIndex

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 49 · function

```
FAsyncMessageHandle UE::AsyncMessageSystem::FTestMessageSystem::GenerateHandleAtIndex(const uint32 Index,const FAsyncMessageId & ForId)
```

Возвращает результат FAsyncMessageSystemBase::GenerateHandleAtIndex с аргументами Index, ForId, DefaultBindingEndpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–54

```
53 Возвращает FAsyncMessageSystemBase::GenerateHandleAtIndex(Index, ForId, DefaultBindingEndpoint)
```

<a id="sym-216313"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::HasStarted

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 56 · function

```
const bool UE::AsyncMessageSystem::FTestMessageSystem::HasStarted() const
```

AST · строки 56–56

```
56 Возвращает bHasStarted
```

<a id="sym-216314"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::HasShutdown

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 57 · function

```
const bool UE::AsyncMessageSystem::FTestMessageSystem::HasShutdown() const
```

AST · строки 57–57

```
57 Возвращает bHasShutdown && bIsShuttingDown
```

<a id="sym-216315"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::IsHandleBound

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 62 · function

```
bool UE::AsyncMessageSystem::FTestMessageSystem::IsHandleBound(const FAsyncMessageHandle & Handle) const
```

AST · строки 62–67

```
64 Объявляет — FScopeLock ListenerLock(&MessageListenerMapCS);
66 Возвращает DefaultBindingEndpoint->IsHandleBound(Handle)
```

<a id="sym-216316"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::GetNumberOfListeners

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 69 · function

```
uint32 UE::AsyncMessageSystem::FTestMessageSystem::GetNumberOfListeners() const
```

AST · строки 69–74

```
71 Объявляет — FScopeLock ListenerLock(&MessageListenerMapCS);
73 Возвращает DefaultBindingEndpoint->GetNumberOfBoundListeners()
```

<a id="sym-216317"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::RunOnce

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 76 · function

```
void UE::AsyncMessageSystem::FTestMessageSystem::RunOnce(const TArray<FAsyncMessageBindingOptions> & OptsToProcess={ FAsyncMessageBindingOptions{} })
```

AST · строки 76–82

```
78 Перебор — for (const FAsyncMessageBindingOptions& Options : OptsToProcess)
80   Вызывает ProcessMessageQueueForBinding(Options)
```

<a id="sym-216318"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::Test_Shutdown

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 84 · function

```
void UE::AsyncMessageSystem::FTestMessageSystem::Test_Shutdown()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Shutdown()
```

<a id="sym-216319"></a>

## UE::AsyncMessageSystem::FTestMessageSystem::GenerateTestHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 89 · function

```
FAsyncMessageHandle UE::AsyncMessageSystem::FTestMessageSystem::GenerateTestHandle()
```

Возвращает результат GenerateNextValidMessageHandle с аргументами {InternalTestTag_Invalid}, DefaultBindingEndpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GenerateNextValidMessageHandle({InternalTestTag_Invalid}, DefaultBindingEndpoint)
```

<a id="sym-216320"></a>

## UE::AsyncMessageSystem::TMessageHandleDefaults::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 97 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageHandleDefaults,"AsyncMessagePassing.MessageHandles",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageHandleDefaults::RunTest(const FString & InParameters)
```

AST · строки 97–155

```
99 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
102 Объявляет — FAsyncMessageHandle DefaultHandle = {};
103 Вызывает TestFalse(TEXT("Default async message handle is invalid"), DefaultHandle.IsValid())
105 Объявляет — const FString DefaultHandleToString = DefaultHandle.ToString();
106 Объявляет — const FString ExpectedToString = TEXT("0");
107 Вызывает TestTrue(TEXT("Default handle has correct ToString"), DefaultHandleToString == ExpectedToString)
112 Объявляет — FAsyncMessageHandle TestHandle = TestSystem->GenerateHandleAtIndex(123, {InternalTestTag_Invalid});
113 Вызывает TestTrue(TEXT("Test handle starts as a valid handle"), TestHandle.IsValid())
118 Объявляет — constexpr uint32 TestHandleIdx = 456;
119 Объявляет — FAsyncMessageHandle Handle = TestSystem->GenerateHandleAtIndex(TestHandleIdx, {InternalTestTag_Invalid});
120 Вызывает TestTrue(TEXT("Handle Is Valid"), Handle.IsValid())
122 Вызывает TestTrue(TEXT("Handle Is the same as the given index"), TestHandleIdx == Handle.GetId())
127 Объявляет — constexpr uint32 TestHandleIdx = 456;
128 Объявляет — FAsyncMessageHandle Handle = TestSystem->GenerateHandleAtIndex(TestHandleIdx, {InternalTestTag_Invalid});
130 Объявляет — const FString DefaultHandleToString = Handle.ToString();
131 Объявляет — const FString ExpectedToString = TEXT("456");
132 Вызывает TestTrue(TEXT("Handle handle has correct ToString"), DefaultHandleToString == ExpectedToString)
137 Объявляет — FAsyncMessageHandle A = TestSystem->GenerateHandleAtIndex(789, {InternalTestTag_Invalid});
138 Объявляет — FAsyncMessageHandle B = TestSystem->GenerateHandleAtIndex(789, {InternalTestTag_Invalid});
139 Вызывает TestTrue(TEXT("Async Message Handle == operator works"), A == B)
144 Объявляет — FAsyncMessageHandle A = TestSystem->GenerateHandleAtIndex(123, {InternalTestTag_Invalid});
145 Объявляет — FAsyncMessageHandle B = TestSystem->GenerateHandleAtIndex(789, {InternalTestTag_Invalid});
146 Вызывает TestTrue(TEXT("Async Message Handle != operator works"), A != B)
149 Вызывает TestSystem->Shutdown()
150 Вызывает TestTrue(TEXT("MessageSystem shutdown has been called"), TestSystem->HasShutdown())
152 Вызывает TestSystem.Reset()
154 Возвращает true
```

<a id="sym-216321"></a>

## UE::AsyncMessageSystem::TMessageParentHandles::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 158 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageParentHandles,"AsyncMessagePassing.MessageParentHandle",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageParentHandles::RunTest(const FString & InParameters)
```

AST · строки 158–187

```
160 Объявляет — static const FName ExpectedChildMessageName = "AsyncMessages.Internal.test.child";
161 Объявляет — static const FName ExpectedParentMessageName = "AsyncMessages.Internal.test";
162 Объявляет — static const FName ExpectedGrandparentMessageName = "AsyncMessages.Internal";
163 Объявляет — static const FName ExpectedGreatGrandparentMessageName = "AsyncMessages";
164 Объявляет — static const FName ExpectedGreatGreatGrandparentMessageName = NAME_None;
167 Объявляет — static const FAsyncMessageId GrandChildMessage { InternalTestTag_Child };
168 Вызывает TestTrue(TEXT("Child name is correct"), ExpectedChildMessageName == GrandChildMessage.GetMessageName())
171 Объявляет — const FAsyncMessageId TestParentId = GrandChildMessage.GetParentMessageId();
172 Вызывает TestTrue(TEXT("Test Parent ID is correct"), ExpectedParentMessageName == TestParentId.GetMessageName())
175 Объявляет — const FAsyncMessageId TestGrandparentId = TestParentId.GetParentMessageId();
176 Вызывает TestTrue(TEXT("Test Grand Parent ID is correct"), ExpectedGrandparentMessageName == TestGrandparentId.GetMessageName())
179 Объявляет — const FAsyncMessageId TestGreatGrandparentId = TestGrandparentId.GetParentMessageId();
180 Вызывает TestTrue(TEXT("Test Great Grand Parent ID is correct"), ExpectedGreatGrandparentMessageName == TestGreatGrandparentId.GetMessageName())
183 Объявляет — const FAsyncMessageId TestGreatGreatGrandparentId = TestGreatGrandparentId.GetParentMessageId();
184 Вызывает TestTrue(TEXT("Test Great Grand Parent ID is correct"), ExpectedGreatGreatGrandparentMessageName == TestGreatGreatGrandparentId.GetMessageName())
186 Возвращает true
```

<a id="sym-216322"></a>

## UE::AsyncMessageSystem::FTestListener::Callback_Message_A

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 194 · function

```
void UE::AsyncMessageSystem::FTestListener::Callback_Message_A(const FAsyncMessage & Message)
```

AST · строки 194–202

```
196 Объявляет — FConstStructView DataView = Message.GetPayloadView();
197 Объявляет — const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>();
198 Если (Data)
200   Обновляет CallbackMutation операцией += с Data->IncrementAmount
```

<a id="sym-216323"></a>

## UE::AsyncMessageSystem::TMessageSystemShutdownTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 209 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemShutdownTest,"AsyncMessagePassing.StartupShutdown",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemShutdownTest::RunTest(const FString & InParameters)
```

AST · строки 209–222

```
212 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
213 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
215 Вызывает TestSystem->RunOnce()
217 Вызывает TestSystem->Shutdown()
218 Вызывает TestTrue(TEXT("MessageSystem shutdown has been called"), TestSystem->HasShutdown())
220 Вызывает TestSystem.Reset()
221 Возвращает true
```

<a id="sym-216324"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingSharedPtrTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 226 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemBindingSharedPtrTest,"AsyncMessagePassing.Binding.SharedPtr",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemBindingSharedPtrTest::RunTest(const FString & InParameters)
```

AST · строки 226–271

```
229 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
230 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
233 Объявляет — TSharedPtr<FTestListener> TestListener = MakeShared<FTestListener>();
234 Вызывает TestTrue(TEXT("Callback Object mutated successfully"), TestListener->CallbackMutation == 0)
236 Объявляет — const int32 TestStartValue = TestListener->CallbackMutation;
239 Объявляет — FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, TestListener.ToWeakPtr(), &FTestListener::Callback_Message_A);
242 Вызывает TestTrue(TEXT("A valid listener handle was provided to binding"), ListenerHandle.IsValid())
245 Объявляет — const int32 TestAmountToAdd = 1563875499;
247 Объявляет — FTest_Payload_A PayloadData = {};
248 Записывает в PayloadData.IncrementAmount значение TestAmountToAdd
249 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData);
252 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
256 Вызывает TestSystem->RunOnce()
259 Вызывает TestTrue(TEXT("Callback Object mutated successfully"), TestListener->CallbackMutation == (TestStartValue + TestAmountToAdd))
262 Вызывает TestSystem->UnbindListener(ListenerHandle)
264 Вызывает TestSystem->RunOnce()
265 Вызывает TestFalse(TEXT("Unregister the listener handle"), TestSystem->IsHandleBound(ListenerHandle))
268 Вызывает TestSystem->Shutdown()
269 Вызывает TestSystem.Reset()
270 Возвращает true
```

<a id="sym-216325"></a>

## UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 275 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemNestedBinding,"AsyncMessagePassing.Binding.NestedMessage",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest(const FString & InParameters)
```

AST · строки 275–326

```
277 Объявляет — static const FAsyncMessageId NestedMessageId = {InternalTestTag_B};
279 Операция — struct FTestNestedObject { void TestNestedBinding(const FAsyncMessage& Message) { // We should be able to add a test binding in response to if (const FNested_Payload* Data = Message.GetPayloadData<const FNested_Payload>()) { if (TSharedPtr<FAsyncMessageSystemBase> Sys = Data->MessageSystem.Pin()) { // Bind a nested listener here const FAsyncMessageHandle Handle = Sys->BindListener(TestMessageId_A, [](const FAsyncMessage& Message) { // we dont need to do anything here, just ensure that the actual BindListener function works }); } } } }
299 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
300 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
302 Объявляет — TSharedPtr<FTestNestedObject> TestObject = MakeShared<FTestNestedObject>();
304 Объявляет — const FAsyncMessageHandle Handle = TestSystem->BindListener(NestedMessageId, TestObject.ToWeakPtr(), &FTestNestedObject::TestNestedBinding);
306 Вызывает TestTrue(TEXT("System has a no listeners yet, they are in the pending queue"), TestSystem->GetNumberOfListeners() == 0)
308 Объявляет — FNested_Payload Payload = { .MessageSystem = TestSystem };
309 Объявляет — FInstancedStruct PayloadInstance = FInstancedStruct::Make<FNested_Payload>(Payload);
311 Вызывает TestSystem->QueueMessageForBroadcast(NestedMessageId, PayloadInstance)
314 Вызывает TestSystem->RunOnce()
316 Вызывает TestTrue(TEXT("System has a single listener"), TestSystem->GetNumberOfListeners() == 1)
319 Вызывает TestSystem->RunOnce()
321 Вызывает TestTrue(TEXT("System has two listeneres now, one is nested"), TestSystem->GetNumberOfListeners() == 2)
323 Вызывает TestSystem->Shutdown()
324 Вызывает TestSystem.Reset()
325 Возвращает true
```

<a id="sym-216326"></a>

## UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest::FTestNestedObject::TestNestedBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 281 · function

```
void UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest::FTestNestedObject::TestNestedBinding(const FAsyncMessage & Message)
```

AST · строки 281–295

```
284 Если (const FNested_Payload* Data = Message.GetPayloadData<const FNested_Payload>())
286   Если (TSharedPtr<FAsyncMessageSystemBase> Sys = Data->MessageSystem.Pin())
289     Объявляет — const FAsyncMessageHandle Handle = Sys->BindListener(TestMessageId_A, [](const FAsyncMessage& Message) { // we dont need to do anything here, just ensure that the actual BindListener function works });
```

<a id="sym-216327"></a>

## UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest::FTestNestedObject::TestNestedBinding::__anon887e41790102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 290 · function

```
UE::AsyncMessageSystem::TMessageSystemNestedBinding::RunTest::FTestNestedObject::TestNestedBinding::__anon887e41790102(const FAsyncMessage& Message)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — []
290 Пустое тело функции.
```

<a id="sym-216328"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingUObjectTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 330 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemBindingUObjectTest,"AsyncMessagePassing.Binding.UObject",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemBindingUObjectTest::RunTest(const FString & InParameters)
```

AST · строки 330–363

```
332 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
333 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
335 Объявляет — TObjectPtr<UTestAsyncObject> TestObject = NewObject<UTestAsyncObject>();
336 Вызывает TestTrue(TEXT("Created test object"), IsValid(TestObject))
337 Объявляет — const int32 TestStartValue = TestObject->TestValue;
340 Объявляет — FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, TWeakObjectPtr<UTestAsyncObject>(TestObject), &UTestAsyncObject::CallbackFunction);
341 Вызывает TestTrue(TEXT("A valid listener handle was provided to binding"), ListenerHandle.IsValid())
344 Объявляет — const int32 TestAmountToAdd = 7;
346 Объявляет — FTest_Payload_A PayloadData = {};
347 Записывает в PayloadData.IncrementAmount значение TestAmountToAdd
348 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData);
351 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
355 Вызывает TestSystem->RunOnce()
357 Вызывает TestTrue(TEXT("Callback UObject mutated successfully"), TestObject->TestValue == (TestStartValue + TestAmountToAdd))
359 Вызывает TestSystem->Shutdown()
360 Вызывает TestSystem.Reset()
362 Возвращает true
```

<a id="sym-216329"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingMultipleOptions::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 367 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemBindingMultipleOptions,"AsyncMessagePassing.Binding.MultipleOptions",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemBindingMultipleOptions::RunTest(const FString & InParameters)
```

AST · строки 367–412

```
369 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
370 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
372 Объявляет — auto TestLambda = [&](const FAsyncMessage& Message) { const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>(); TestNotNull(TEXT("Const Payload data is valid "), Data); FConstStructView DataView = Message.GetPayloadView(); TestTrue(TEXT("Const Payload view is valid"), DataView.IsValid()); };
382 Объявляет — const TArray<FAsyncMessageBindingOptions> BindingsToUse = { FAsyncMessageBindingOptions(ETickingGroup::TG_PrePhysics), FAsyncMessageBindingOptions(ETickingGroup::TG_DuringPhysics), FAsyncMessageBindingOptions(ETickingGroup::TG_PostPhysics), FAsyncMessageBindingOptions(ETickingGroup::TG_PostUpdateWork), FAsyncMessageBindingOptions(ENamedThreads::HighTaskPriority), FAsyncMessageBindingOptions(ENamedThreads::GameThread), FAsyncMessageBindingOptions(ENamedThreads::RHIThread), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::Default, UE::Tasks::EExtendedTaskPriority::Inline), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::ForegroundCount, UE::Tasks::EExtendedTaskPriority::TaskEvent), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::BackgroundNormal, UE::Tasks::EExtendedTaskPriority::GameThreadHiPri), };
396 Перебор — for (const FAsyncMessageBindingOptions& Opts : BindingsToUse)
399   Вызывает TestSystem->BindListener(TestMessageId_A, TestLambda, Opts)
403 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(FTest_Payload_A{});
404 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
407 Вызывает TestSystem->RunOnce(BindingsToUse)
409 Вызывает TestSystem->Shutdown()
410 Вызывает TestSystem.Reset()
411 Возвращает true
```

<a id="sym-216330"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingMultipleOptions::RunTest::__anon887e41790202

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 373 · function

```
UE::AsyncMessageSystem::TMessageSystemBindingMultipleOptions::RunTest::__anon887e41790202(const FAsyncMessage& Message)
```

Лямбда AST · строки 373–379

```
372 Захват лямбды — [&]
374 Объявляет — const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>();
375 Вызывает TestNotNull(TEXT("Const Payload data is valid "), Data)
377 Объявляет — FConstStructView DataView = Message.GetPayloadView();
378 Вызывает TestTrue(TEXT("Const Payload view is valid"), DataView.IsValid())
```

<a id="sym-216331"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingLambdaTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 416 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemBindingLambdaTest,"AsyncMessagePassing.Binding.Lambda",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemBindingLambdaTest::RunTest(const FString & InParameters)
```

AST · строки 416–453

```
418 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
419 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
422 Объявляет — const int32 TestAmountToAdd = 7;
424 Объявляет — FTest_Payload_A PayloadData = {};
425 Записывает в PayloadData.IncrementAmount значение TestAmountToAdd
426 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData);
430 Объявляет — int32 TestDataToMutate = 5;
431 Объявляет — const int32 TestStartValue = TestDataToMutate;
434 Объявляет — const FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [&TestDataToMutate](const FAsyncMessage& Message) { if (const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>()) { TestDataToMutate += Data->IncrementAmount; } });
443 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
447 Вызывает TestSystem->RunOnce()
449 Вызывает TestTrue(TEXT("Callback lambda mutated successfully"), TestDataToMutate == (TestStartValue + TestAmountToAdd))
450 Вызывает TestSystem->Shutdown()
451 Вызывает TestSystem.Reset()
452 Возвращает true
```

<a id="sym-216332"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingLambdaTest::RunTest::__anon887e41790302

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 435 · function

```
UE::AsyncMessageSystem::TMessageSystemBindingLambdaTest::RunTest::__anon887e41790302(const FAsyncMessage& Message)
```

Лямбда AST · строки 435–440

```
434 Захват лямбды — [&TestDataToMutate]
436 Если (const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>())
438   Обновляет TestDataToMutate операцией += с Data->IncrementAmount
```

<a id="sym-216333"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 457 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemBindingEndpointsTest,"AsyncMessagePassing.Binding.CustomEndpoints",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest(const FString & InParameters)
```

AST · строки 457–509

```
459 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
460 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
462 Объявляет — static const FAsyncMessageId TestMessageId { InternalTestTag_A };
464 Объявляет — FAsyncMessageBindingOptions BindOptions = {};
465 Объявляет — TArray<FAsyncMessageBindingOptions> BindingsToTick = { BindOptions };
468 Объявляет — uint32 DefaultEndpointValue = 0;
470 Вызывает TestSystem->BindListener(TestMessageId, [&DefaultEndpointValue](const FAsyncMessage& Message) { DefaultEndpointValue++; }, BindOptions)
478 Объявляет — TSharedPtr<FAsyncMessageBindingEndpoint> CustomEndpoint = MakeShared<FAsyncMessageBindingEndpoint>();
479 Объявляет — uint32 CustomEndpointValue = 0;
481 Вызывает TestSystem->BindListener(TestMessageId, [&CustomEndpointValue](const FAsyncMessage& Message) { CustomEndpointValue++; }, BindOptions, CustomEndpoint)
490 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId, /*payload*/nullptr)
493 Вызывает TestSystem->RunOnce(BindingsToTick)
495 Вызывает TestEqual(TEXT("Default endpoint got called correctly"), DefaultEndpointValue, 1)
496 Вызывает TestEqual(TEXT("CustomEndpoint did not get called, as expected"), CustomEndpointValue, 0)
499 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId, /*payload*/nullptr, CustomEndpoint)
500 Вызывает TestSystem->RunOnce(BindingsToTick)
502 Вызывает TestEqual(TEXT("Default endpoint did not get called, as expected"), DefaultEndpointValue, 1)
503 Вызывает TestEqual(TEXT("CustomEndpoint was called correctly"), CustomEndpointValue, 1)
505 Вызывает TestSystem->Shutdown()
506 Вызывает TestSystem.Reset()
508 Возвращает true
```

<a id="sym-216334"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest::__anon887e41790402

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 471 · function

```
UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest::__anon887e41790402(const FAsyncMessage& Message)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&DefaultEndpointValue]
472 Операция — DefaultEndpointValue++
```

<a id="sym-216335"></a>

## UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest::__anon887e41790502

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 482 · function

```
UE::AsyncMessageSystem::TMessageSystemBindingEndpointsTest::RunTest::__anon887e41790502(const FAsyncMessage& Message)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [&CustomEndpointValue]
483 Операция — CustomEndpointValue++
```

<a id="sym-216336"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingSingle::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 513 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemUnBindingSingle,"AsyncMessagePassing.UnBinding.Single",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemUnBindingSingle::RunTest(const FString & InParameters)
```

AST · строки 513–543

```
516 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
517 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
519 Объявляет — const FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [this](const FAsyncMessage& Message) { const uint64 Frame = Message.GetQueueFrame(); TestTrue(TEXT("Testing inside the lambda"), Frame > 0); });
526 Вызывает TestSystem->RunOnce()
527 Вызывает TestTrue(TEXT("A valid listener handle was provided to binding"), ListenerHandle.IsValid())
528 Вызывает TestTrue(TEXT("Listener Handle Is bound"), TestSystem->IsHandleBound(ListenerHandle))
531 Вызывает TestSystem->UnbindListener(ListenerHandle)
532 Вызывает TestSystem->RunOnce()
533 Вызывает TestFalse(TEXT("Unregister the listener handle"), TestSystem->IsHandleBound(ListenerHandle))
535 Вызывает TestSystem->RunOnce()
537 Вызывает TestFalse(TEXT("Listener handle is no longer valid  after running the system"), TestSystem->IsHandleBound(ListenerHandle))
540 Вызывает TestSystem->Shutdown()
541 Вызывает TestSystem.Reset()
542 Возвращает true
```

<a id="sym-216337"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingSingle::RunTest::__anon887e41790602

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 520 · function

```
UE::AsyncMessageSystem::TMessageSystemUnBindingSingle::RunTest::__anon887e41790602(const FAsyncMessage& Message)
```

Лямбда AST · строки 520–523

```
519 Захват лямбды — [this]
521 Объявляет — const uint64 Frame = Message.GetQueueFrame();
522 Вызывает TestTrue(TEXT("Testing inside the lambda"), Frame > 0)
```

<a id="sym-216338"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingBeforeBindingFinishes::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 551 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemUnBindingBeforeBindingFinishes,"AsyncMessagePassing.UnBinding.BeforeBindingFinishes",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemUnBindingBeforeBindingFinishes::RunTest(const FString & InParameters)
```

AST · строки 551–590

```
554 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
555 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
558 Объявляет — int32 TestData = 0;
559 Объявляет — const FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [&TestData, this](const FAsyncMessage& Message) { TestData++; TestTrue(TEXT("Test failed. This delegate should never get called."), false); });
568 Вызывает TestFalse(TEXT("The handle is in the expected pre-tick state of being unbound"), TestSystem->IsHandleBound(ListenerHandle))
571 Вызывает TestSystem->UnbindListener(ListenerHandle)
574 Вызывает TestSystem->RunOnce()
577 Вызывает TestFalse(TEXT("The handle was correctly not bound during tick."), TestSystem->IsHandleBound(ListenerHandle))
580 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A)
581 Вызывает TestSystem->RunOnce()
584 Вызывает TestTrue(TEXT("The handle is in the expected post-tick state and is unbound"), TestData == 0)
587 Вызывает TestSystem->Shutdown()
588 Вызывает TestSystem.Reset()
589 Возвращает true
```

<a id="sym-216339"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingBeforeBindingFinishes::RunTest::__anon887e41790702

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 560 · function

```
UE::AsyncMessageSystem::TMessageSystemUnBindingBeforeBindingFinishes::RunTest::__anon887e41790702(const FAsyncMessage& Message)
```

Лямбда AST · строки 560–563

```
559 Захват лямбды — [&TestData, this]
561 Операция — TestData++
562 Вызывает TestTrue(TEXT("Test failed. This delegate should never get called."), false)
```

<a id="sym-216340"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingMultiple::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 594 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemUnBindingMultiple,"AsyncMessagePassing.UnBinding.Multiple",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemUnBindingMultiple::RunTest(const FString & InParameters)
```

AST · строки 594–638

```
597 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
598 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
600 Объявляет — TArray<FAsyncMessageHandle> Handles;
602 Объявляет — constexpr int32 NumHandlesToBind = 50;
603 Объявляет — int32 TestNum = 0;
604 Цикл — for (int32 i = 0; i < NumHandlesToBind; i++)
606   Объявляет — const FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [&TestNum](const FAsyncMessage& Message) { TestNum++; });
610   Вызывает Handles.Emplace(ListenerHandle)
612   Вызывает TestTrue(TEXT("Listener Handle Is bound"), ListenerHandle.IsValid())
615 Вызывает TestSystem->QueueMessageForBroadcast(TestMessageId_A)
618 Вызывает TestSystem->RunOnce()
620 Вызывает TestTrue(TEXT("Modifyed value correctly"), TestNum == NumHandlesToBind)
622 Перебор — for (FAsyncMessageHandle& ListenerHandle : Handles)
624   Вызывает TestSystem->UnbindListener(ListenerHandle)
627 Вызывает TestSystem->RunOnce()
629 Перебор — for (FAsyncMessageHandle& ListenerHandle : Handles)
631   Вызывает TestFalse(TEXT("Unregister the listener handle"), TestSystem->IsHandleBound(ListenerHandle))
635 Вызывает TestSystem->Shutdown()
636 Вызывает TestSystem.Reset()
637 Возвращает true
```

<a id="sym-216341"></a>

## UE::AsyncMessageSystem::TMessageSystemUnBindingMultiple::RunTest::__anon887e41790802

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 607 · function

```
UE::AsyncMessageSystem::TMessageSystemUnBindingMultiple::RunTest::__anon887e41790802(const FAsyncMessage& Message)
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — [&TestNum]
608 Операция — TestNum++
```

<a id="sym-216342"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 647 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemMultiThreadedQueueMessagesTest,"AsyncMessagePassing.MultiThreaded.QueueMessages",StressTestFlags)bool UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest(const FString & InParameters)
```

AST · строки 647–703

```
649 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
650 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
652 Объявляет — FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [](const FAsyncMessage& Message) { FConstStructView DataView = Message.GetPayloadView(); const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>(); if (Data) { UE_LOGF(LogTemp, Log, "DataVal : %d", Data->IncrementAmount); } else { UE_LOGF(LogTemp, Error, "Failed to find the payload data, it has expired"); } });
666 Операция — struct FQueueMessageFunctor { TWeakPtr<FTestMessageSystem> MessageSys; int32 AmountToAdd = 0; void operator()() { TSharedPtr<FTestMessageSystem> StrongMessageSys = MessageSys.Pin(); check(StrongMessageSys.IsValid()); // It is expected that this instanced struct payload data here would go out of scope. FTest_Payload_A PayloadData = {}; PayloadData.IncrementAmount = AmountToAdd; FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData); StrongMessageSys->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance); } }
686 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
687 Объявляет — constexpr int32 NumTasksToSpawn = 5000;
688 Цикл — for (int32 i = 0; i < NumTasksToSpawn; ++i)
690   Объявляет — UE::Tasks::FTask T = UE::Tasks::Launch(UE_SOURCE_LOCATION, FQueueMessageFunctor { .MessageSys = TestSystem, .AmountToAdd = i });
691   Вызывает PendingTasks.Emplace(T)
695 Вызывает UE::Tasks::Wait(PendingTasks)
697 Вызывает TestSystem->RunOnce()
699 Вызывает TestSystem->Shutdown()
700 Вызывает TestSystem.Reset()
702 Возвращает true
```

<a id="sym-216343"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest::__anon887e41790902

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 653 · function

```
UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest::__anon887e41790902(const FAsyncMessage& Message)
```

Лямбда AST · строки 653–664

```
652 Захват лямбды — []
654 Объявляет — FConstStructView DataView = Message.GetPayloadView();
655 Объявляет — const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>();
656 Если (Data)
658   Вызывает UE_LOGF(LogTemp, Log, "DataVal : %d", Data->IncrementAmount)
660 Иначе
662   Вызывает UE_LOGF(LogTemp, Error, "Failed to find the payload data, it has expired")
```

<a id="sym-216344"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest::FQueueMessageFunctor::operator ()

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 672 · function

```
void UE::AsyncMessageSystem::TMessageSystemMultiThreadedQueueMessagesTest::RunTest::FQueueMessageFunctor::operator ()()
```

AST · строки 672–683

```
674 Объявляет — TSharedPtr<FTestMessageSystem> StrongMessageSys = MessageSys.Pin();
675 Вызывает check(StrongMessageSys.IsValid())
678 Объявляет — FTest_Payload_A PayloadData = {};
679 Записывает в PayloadData.IncrementAmount значение AmountToAdd
680 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData);
682 Вызывает StrongMessageSys->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
```

<a id="sym-216345"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedBindListeners::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 709 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemMultiThreadedBindListeners,"AsyncMessagePassing.MultiThreaded.BindListeners",StressTestFlags)bool UE::AsyncMessageSystem::TMessageSystemMultiThreadedBindListeners::RunTest(const FString & InParameters)
```

AST · строки 709–753

```
711 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
712 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
715 Операция — struct FAddListenerFunctor { TSharedPtr<FTestMessageSystem> MessageSys; TSharedPtr<FTestListener> ListenerObj; void operator()() { check(MessageSys.IsValid()); // Personally I am expecting this to fail until I lock up the listener map with a CS const FAsyncMessageHandle Handle = MessageSys->BindListener(TestMessageId_A, ListenerObj.ToWeakPtr(), &FTestListener::Callback_Message_A); check(Handle.IsValid()); } }
731 Объявляет — TArray<TSharedPtr<FTestListener>> Listeners;
733 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
734 Объявляет — constexpr int32 NumTasksToSpawn = 5000;
735 Цикл — for (int32 i = 0; i < NumTasksToSpawn; ++i)
737   Объявляет — TSharedPtr<FTestListener> Listener = MakeShared<FTestListener>();
738   Вызывает Listeners.Emplace(Listener)
740   Объявляет — UE::Tasks::FTask T = UE::Tasks::Launch(UE_SOURCE_LOCATION, FAddListenerFunctor { .MessageSys = TestSystem, .ListenerObj = Listener });
741   Вызывает PendingTasks.Emplace(T)
745 Вызывает UE::Tasks::Wait(PendingTasks)
747 Вызывает TestSystem->RunOnce()
749 Вызывает TestSystem->Shutdown()
750 Вызывает TestSystem.Reset()
752 Возвращает true
```

<a id="sym-216346"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedBindListeners::RunTest::FAddListenerFunctor::operator ()

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 721 · function

```
void UE::AsyncMessageSystem::TMessageSystemMultiThreadedBindListeners::RunTest::FAddListenerFunctor::operator ()()
```

AST · строки 721–728

```
723 Вызывает check(MessageSys.IsValid())
726 Объявляет — const FAsyncMessageHandle Handle = MessageSys->BindListener(TestMessageId_A, ListenerObj.ToWeakPtr(), &FTestListener::Callback_Message_A);
727 Вызывает check(Handle.IsValid())
```

<a id="sym-216347"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedHandleGeneration::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 760 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemMultiThreadedHandleGeneration,"AsyncMessagePassing.MultiThreaded.HandleGeneration",QuickTestFlags)bool UE::AsyncMessageSystem::TMessageSystemMultiThreadedHandleGeneration::RunTest(const FString & InParameters)
```

AST · строки 760–796

```
762 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
763 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
766 Операция — struct FGenerateHandleFunctor { TSharedPtr<FTestMessageSystem> MessageSys; void operator()() { check(MessageSys.IsValid()); // This should be valid because it is using atomics const FAsyncMessageHandle Handle = MessageSys->GenerateTestHandle(); } }
779 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
780 Объявляет — constexpr int32 NumTasksToSpawn = 5000;
781 Цикл — for (int32 i = 0; i < NumTasksToSpawn; ++i)
783   Объявляет — UE::Tasks::FTask T = UE::Tasks::Launch(UE_SOURCE_LOCATION, FGenerateHandleFunctor { .MessageSys = TestSystem });
784   Вызывает PendingTasks.Emplace(T)
788 Вызывает UE::Tasks::Wait(PendingTasks)
790 Вызывает TestSystem->RunOnce()
792 Вызывает TestSystem->Shutdown()
793 Вызывает TestSystem.Reset()
795 Возвращает true
```

<a id="sym-216348"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedHandleGeneration::RunTest::FGenerateHandleFunctor::operator ()

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 770 · function

```
void UE::AsyncMessageSystem::TMessageSystemMultiThreadedHandleGeneration::RunTest::FGenerateHandleFunctor::operator ()()
```

AST · строки 770–776

```
772 Вызывает check(MessageSys.IsValid())
775 Объявляет — const FAsyncMessageHandle Handle = MessageSys->GenerateTestHandle();
```

<a id="sym-216349"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 800 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMessageSystemMultiThreadedSequenceIdTest,"AsyncMessagePassing.MultiThreaded.UniqueSequenceId",StressTestFlags)bool UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest(const FString & InParameters)
```

AST · строки 800–859

```
802 Объявляет — TSharedPtr<FTestMessageSystem, ESPMode::ThreadSafe> TestSystem = FAsyncMessageSystemBase::CreateMessageSystem<FTestMessageSystem>();
803 Вызывает TestTrue(TEXT("MessageSystem startup has been called"), TestSystem->HasStarted())
805 Объявляет — TSet<uint32> UsedSequenceIds;
806 Объявляет — uint32 NumTimesCalledback = 0;
808 Объявляет — FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TestMessageId_A, [this, &NumTimesCalledback, &UsedSequenceIds](const FAsyncMessage& Message) { const uint32 SeqId = Message.GetSequenceId(); const bool bIsUnique = !UsedSequenceIds.Contains(SeqId); TestTrue(TEXT("Has unique sequence ID"), bIsUnique); UsedSequenceIds.Add(SeqId); ++NumTimesCalledback; });
818 Операция — struct FQueueMessageFunctor { TWeakPtr<FTestMessageSystem> MessageSys; int32 AmountToAdd = 0; void operator()() { TSharedPtr<FTestMessageSystem> StrongMessageSys = MessageSys.Pin(); check(StrongMessageSys.IsValid()); // It is expected that this instanced struct payload data here would go out of scope. FTest_Payload_A PayloadData = {}; PayloadData.IncrementAmount = AmountToAdd; FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData); StrongMessageSys->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance); } }
838 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
839 Объявляет — constexpr int32 NumTasksToSpawn = 3000;
840 Цикл — for (int32 i = 0; i < NumTasksToSpawn; ++i)
842   Объявляет — UE::Tasks::FTask T = UE::Tasks::Launch(UE_SOURCE_LOCATION, FQueueMessageFunctor { .MessageSys = TestSystem, .AmountToAdd = i });
843   Вызывает PendingTasks.Emplace(T)
847 Вызывает UE::Tasks::Wait(PendingTasks)
849 Вызывает TestSystem->RunOnce()
851 Вызывает TestTrue(TEXT("Has the expected number of sequence IDs"), NumTimesCalledback == NumTasksToSpawn && NumTasksToSpawn == UsedSequenceIds.Num())
855 Вызывает TestSystem->Shutdown()
856 Вызывает TestSystem.Reset()
858 Возвращает true
```

<a id="sym-216350"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest::__anon887e41790a02

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 809 · function

```
UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest::__anon887e41790a02(const FAsyncMessage& Message)
```

Лямбда AST · строки 809–816

```
808 Захват лямбды — [this, &NumTimesCalledback, &UsedSequenceIds]
810 Объявляет — const uint32 SeqId = Message.GetSequenceId();
811 Объявляет — const bool bIsUnique = !UsedSequenceIds.Contains(SeqId);
812 Вызывает TestTrue(TEXT("Has unique sequence ID"), bIsUnique)
814 Вызывает UsedSequenceIds.Add(SeqId)
815 Операция — ++NumTimesCalledback
```

<a id="sym-216351"></a>

## UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest::FQueueMessageFunctor::operator ()

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 824 · function

```
void UE::AsyncMessageSystem::TMessageSystemMultiThreadedSequenceIdTest::RunTest::FQueueMessageFunctor::operator ()()
```

AST · строки 824–835

```
826 Объявляет — TSharedPtr<FTestMessageSystem> StrongMessageSys = MessageSys.Pin();
827 Вызывает check(StrongMessageSys.IsValid())
830 Объявляет — FTest_Payload_A PayloadData = {};
831 Записывает в PayloadData.IncrementAmount значение AmountToAdd
832 Объявляет — FInstancedStruct PayloadDataInstance = FInstancedStruct::Make<FTest_Payload_A>(PayloadData);
834 Вызывает StrongMessageSys->QueueMessageForBroadcast(TestMessageId_A, PayloadDataInstance)
```

<a id="sym-216352"></a>

## UTestAsyncObject::CallbackFunction

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.cpp, строка 865 · function

```
void UTestAsyncObject::CallbackFunction(const FAsyncMessage & Message)
```

AST · строки 865–873

```
867 Объявляет — FConstStructView DataView = Message.GetPayloadView();
868 Объявляет — const FTest_Payload_A* Data = Message.GetPayloadData<const FTest_Payload_A>();
869 Если (Data)
871   Обновляет TestValue операцией += с Data->IncrementAmount
```

<a id="sym-216353"></a>

## UTestAsyncObject::CallbackFunction

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Private/Tests/AsyncMessageSystemTests.h, строка 58 · prototype

```
void UTestAsyncObject::CallbackFunction(const FAsyncMessage & Message)
```

[Разбор связанной реализации](symbols-0217.md#sym-216352)

<a id="sym-216354"></a>

## FAsyncGameplayMessageSystem::FAsyncGameplayMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 24 · prototype

```
UE_API FAsyncGameplayMessageSystem::FAsyncGameplayMessageSystem(UWorld * OwningWorld)
```

[Разбор связанной реализации](symbols-0217.md#sym-216188)

<a id="sym-216355"></a>

## FAsyncGameplayMessageSystem::Startup_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 28 · prototype

```
void FAsyncGameplayMessageSystem::Startup_Impl()
```

[Разбор связанной реализации](symbols-0217.md#sym-216189)

Комментарий исходника

```
~ Begin FAsyncMessageSystemBase interface
```

<a id="sym-216356"></a>

## FAsyncGameplayMessageSystem::Shutdown_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 29 · prototype

```
void FAsyncGameplayMessageSystem::Shutdown_Impl()
```

[Разбор связанной реализации](symbols-0217.md#sym-216190)

<a id="sym-216357"></a>

## FAsyncGameplayMessageSystem::PostQueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 30 · prototype

```
void FAsyncGameplayMessageSystem::PostQueueMessage(const FAsyncMessageId MessageId,const TArray<FAsyncMessageBindingOptions> & OptionsBoundTo)
```

[Разбор связанной реализации](symbols-0217.md#sym-216191)

<a id="sym-216358"></a>

## FAsyncGameplayMessageSystem::CreateTickFunctions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 36 · prototype

```
void FAsyncGameplayMessageSystem::CreateTickFunctions()
```

[Разбор связанной реализации](symbols-0217.md#sym-216192)

Комментарий исходника

```
Creates and registers tick functions for this message system to the outer world.
```

<a id="sym-216359"></a>

## FAsyncGameplayMessageSystem::DestroyTickFunctions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 41 · prototype

```
void FAsyncGameplayMessageSystem::DestroyTickFunctions()
```

[Разбор связанной реализации](symbols-0217.md#sym-216193)

Комментарий исходника

```
Destroy any registered tick functions on this message system
```

<a id="sym-216360"></a>

## FAsyncGameplayMessageSystem::StartAsyncProcessForBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 49 · prototype

```
void FAsyncGameplayMessageSystem::StartAsyncProcessForBinding(const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216194)

Комментарий исходника

```
Starts an async task to process the messages with listeners that have the given binding options.
This should ONLY be called for binding options which are not tick groups.

@param Options The options of which to start async processing for.
```

<a id="sym-216361"></a>

## FAsyncGameplayMessageSystem::EnableExecutionForTickGroupBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 58 · prototype

```
void FAsyncGameplayMessageSystem::EnableExecutionForTickGroupBinding(const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216196)

Комментарий исходника

```
Called when a message is queued with listeners who have bindings options set to use a Tick Group.

This will request a tick function to execute once via the TaskSyncManager to process the message queue for the given group.

@param Options The binding options that we want to enable the tick function for to process its listeners
```

<a id="sym-216362"></a>

## FAsyncGameplayMessageSystem::GetOrCreateWorkHandleForTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 66 · prototype

```
UE::Tick::FActiveSyncWorkHandle * FAsyncGameplayMessageSystem::GetOrCreateWorkHandleForTickGroup(const ETickingGroup Group)
```

[Разбор связанной реализации](symbols-0217.md#sym-216197)

Комментарий исходника

```
Get or create the work handle required to request work from the task sync manager.

@param Group The tick group to get the sync work handle for
@return Pointer to the work handle which can then be used to request work. Nullptr if the work handle cannot be created.
```

<a id="sym-216363"></a>

## FAsyncGameplayMessageSystem::ProcessMessagesForTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncGameplayMessageSystem.h, строка 73 · prototype

```
void FAsyncGameplayMessageSystem::ProcessMessagesForTickGroup(const ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0217.md#sym-216198)

Комментарий исходника

```
Processes all pending messages in the queue for the given tick group. This is meant to be called from a FTickFunction.

This will just create the necessary FAsyncMessageBindingOptions args to call the FAsyncMessageSystemBase::ProcessMessageQueueForBinding.
```

<a id="sym-216364"></a>

## FAsyncMessage::FAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 43 · prototype

```
FAsyncMessage::FAsyncMessage()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216365"></a>

## FAsyncMessage::FAsyncMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 45 · prototype

```
UE_API FAsyncMessage::FAsyncMessage(const FAsyncMessageId & MessageId,const FAsyncMessageId & MessageSourceId,const double MessageTimestamp,const uint64 CurrentFrame,const uint32 ThreadQueuedFrom,const uint32 MessageSequenceCounter,FConstStructView InPayloadData,TWeakPtr<FAsyncMessageBindingEndpoint> InBindingEndpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216199)

<a id="sym-216366"></a>

## FAsyncMessage::GetMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 58 · prototype

```
UE_API FAsyncMessageId FAsyncMessage::GetMessageId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216204)

Комментарий исходника

```
Returns this message's unique ID which listeners use to bind to it.
```

<a id="sym-216367"></a>

## FAsyncMessage::SetMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 65 · prototype

```
UE_API void FAsyncMessage::SetMessageId(const FAsyncMessageId & NewMessageId)
```

[Разбор связанной реализации](symbols-0217.md#sym-216205)

Комментарий исходника

```
Sets the current message id which this FAsyncMessage represents to another message

@param NewMessageId The new message Id to set
```

<a id="sym-216368"></a>

## FAsyncMessage::GetMessageSourceId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 70 · prototype

```
UE_API FAsyncMessageId FAsyncMessage::GetMessageSourceId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216206)

Комментарий исходника

```
Returns this the source message which caused this message to be queued
```

<a id="sym-216369"></a>

## FAsyncMessage::GetQueueTimestamp

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 75 · prototype

```
UE_API double FAsyncMessage::GetQueueTimestamp() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216200)

Комментарий исходника

```
Returns the timestamp which this message message was queued on.
```

<a id="sym-216370"></a>

## FAsyncMessage::GetQueueFrame

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 80 · prototype

```
UE_API uint64 FAsyncMessage::GetQueueFrame() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216201)

Комментарий исходника

```
Returns the frame (GFrameNumber) of which this message was queued for broadcast.
```

<a id="sym-216371"></a>

## FAsyncMessage::GetThreadQueuedFromThreadId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 85 · prototype

```
UE_API uint32 FAsyncMessage::GetThreadQueuedFromThreadId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216202)

Комментарий исходника

```
Returns the thread Id from which this message was queued from ( FPlatformTLS::GetCurrentThreadId() )
```

<a id="sym-216372"></a>

## FAsyncMessage::GetSequenceId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 92 · prototype

```
UE_API uint32 FAsyncMessage::GetSequenceId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216203)

Комментарий исходника

```
Returns the “sequence ID” of this message.
If there are multiple of the same message queued for broadcast on a single frame,
then this sequence ID can be used to order them and determine which was queued first if desired.
```

<a id="sym-216373"></a>

## FAsyncMessage::GetPayloadView

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 97 · prototype

```
UE_API FStructView FAsyncMessage::GetPayloadView()
```

[Разбор связанной реализации](symbols-0217.md#sym-216207)

Комментарий исходника

```
Get the mutable payload data associated with this async message.
```

<a id="sym-216374"></a>

## FAsyncMessage::GetPayloadView

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 102 · prototype

```
UE_API FConstStructView FAsyncMessage::GetPayloadView() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216208)

Комментарий исходника

```
Get the const payload data associated with this async message.
```

<a id="sym-216375"></a>

## FAsyncMessage::GetPayloadData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 108 · function

```
TDataType * FAsyncMessage::GetPayloadData() const
```

AST · строки 108–111

```
110 Возвращает PayloadCopy.GetPtr<TDataType>()
```

<a id="sym-216376"></a>

## FAsyncMessage::GetBindingEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 116 · prototype

```
UE_API TSharedPtr<FAsyncMessageBindingEndpoint> FAsyncMessage::GetBindingEndpoint() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216209)

Комментарий исходника

```
Returns the endpoint which this message should be broadcast on.
```

<a id="sym-216377"></a>

## FAsyncMessage::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 118 · function

```
void FAsyncMessage::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление PayloadCopy.AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает PayloadCopy.AddStructReferencedObjects(Collector)
```

<a id="sym-216378"></a>

## FAsyncMessage::FMessageDebugData::GetOrCreateNativeCallstackAsString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 231 · prototype

```
const FString & FAsyncMessage::FMessageDebugData::GetOrCreateNativeCallstackAsString() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216210)

Комментарий исходника

```
Generates and caches the FString version of the platform callstack
@return the Cachced string which represents the callstack.
```

<a id="sym-216379"></a>

## FAsyncMessage::GetNativeCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 234 · prototype

```
UE_API const FString & FAsyncMessage::GetNativeCallstack() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216211)

<a id="sym-216380"></a>

## FAsyncMessage::GetBlueprintScriptCallstack

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 236 · prototype

```
UE_API const FString & FAsyncMessage::GetBlueprintScriptCallstack() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216212)

<a id="sym-216381"></a>

## FAsyncMessage::GetDebugMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 238 · prototype

```
UE_API const uint32 FAsyncMessage::GetDebugMessageId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216213)

<a id="sym-216382"></a>

## FAsyncMessage::SetDebugData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessage.h, строка 240 · prototype

```
UE_API void FAsyncMessage::SetDebugData(FMessageDebugData * InData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216214)

<a id="sym-216383"></a>

## IAsyncMessageBindingEndpointInterface::GetEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 32 · function

```
TSharedPtr<FAsyncMessageBindingEndpoint> IAsyncMessageBindingEndpointInterface::GetEndpoint() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–35

```
34 Возвращает nullptr
```

<a id="sym-216384"></a>

## UAsyncMessageBindingComponent::InitializeComponent

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 55 · prototype

```
void UAsyncMessageBindingComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0217.md#sym-216215)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-216385"></a>

## UAsyncMessageBindingComponent::UninitializeComponent

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 56 · prototype

```
void UAsyncMessageBindingComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0217.md#sym-216216)

<a id="sym-216386"></a>

## UAsyncMessageBindingComponent::GetEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 60 · prototype

```
TSharedPtr<FAsyncMessageBindingEndpoint> UAsyncMessageBindingComponent::GetEndpoint() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216217)

Комментарий исходника

```
~ Begin IAsyncMessageBindingEndpointInterface
```

<a id="sym-216387"></a>

## UAsyncMessageBindingComponent::CreateEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 63 · prototype

```
void UAsyncMessageBindingComponent::CreateEndpoint()
```

[Разбор связанной реализации](symbols-0217.md#sym-216218)

<a id="sym-216388"></a>

## UAsyncMessageBindingComponent::CleanupEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingComponent.h, строка 64 · prototype

```
void UAsyncMessageBindingComponent::CleanupEndpoint()
```

[Разбор связанной реализации](symbols-0217.md#sym-216219)

<a id="sym-216389"></a>

## FAsyncMessageBindingEndpoint::FAsyncMessageBindingEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingEndpoint.h, строка 31 · prototype

```
FAsyncMessageBindingEndpoint::FAsyncMessageBindingEndpoint()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216390"></a>

## FAsyncMessageBindingEndpoint::GetBoundDataForMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingEndpoint.h, строка 73 · prototype

```
UE_API FAsyncMessageBoundData * FAsyncMessageBindingEndpoint::GetBoundDataForMessage(const FAsyncMessageId & MessageId)
```

[Разбор связанной реализации](symbols-0217.md#sym-216220)

Комментарий исходника

```
Returns data about listeners bound to the given async message id.

@param MessageId The message id to find bindings for.
@return A pointer to the bound message data. Nullptr if there are no listeners bound to this message.
```

<a id="sym-216391"></a>

## FAsyncMessageBindingEndpoint::FindOrAddMessageData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingEndpoint.h, строка 80 · prototype

```
UE_API FAsyncMessageBoundData & FAsyncMessageBindingEndpoint::FindOrAddMessageData(const FAsyncMessageId & MessageId)
```

[Разбор связанной реализации](symbols-0217.md#sym-216221)

Комментарий исходника

```
Finds or adds a binding to the given message id.
@param MessageId 
@return
```

<a id="sym-216392"></a>

## FAsyncMessageBindingEndpoint::GetNumberOfBoundListeners

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingEndpoint.h, строка 85 · prototype

```
UE_API uint32 FAsyncMessageBindingEndpoint::GetNumberOfBoundListeners() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216222)

Комментарий исходника

```
@return The total number of bound listeners to this endpoint
```

<a id="sym-216393"></a>

## FAsyncMessageBindingEndpoint::IsHandleBound

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingEndpoint.h, строка 91 · prototype

```
UE_API bool FAsyncMessageBindingEndpoint::IsHandleBound(const FAsyncMessageHandle & Handle) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216223)

Комментарий исходника

```
@param Handle The message handle to check if it is bound to this endpoint
@return True if the given handle is bound to this endpoint
```

<a id="sym-216394"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 27 · prototype

```
UE_API FAsyncMessageBindingOptions::FAsyncMessageBindingOptions()
```

[Разбор связанной реализации](symbols-0217.md#sym-216225)

<a id="sym-216395"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 28 · prototype

```
UE_API FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const ETickingGroup DesiredTickGroup)
```

[Разбор связанной реализации](symbols-0217.md#sym-216226)

<a id="sym-216396"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 29 · prototype

```
UE_API FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const ENamedThreads::Type NamedThreads)
```

[Разбор связанной реализации](symbols-0217.md#sym-216227)

<a id="sym-216397"></a>

## FAsyncMessageBindingOptions::FAsyncMessageBindingOptions

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 30 · prototype

```
UE_API FAsyncMessageBindingOptions::FAsyncMessageBindingOptions(const UE::Tasks::ETaskPriority InTaskPriority,const UE::Tasks::EExtendedTaskPriority InExtendedTaskPriority)
```

[Разбор связанной реализации](symbols-0217.md#sym-216228)

<a id="sym-216398"></a>

## FAsyncMessageBindingOptions::GetType

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 55 · function

```
EBindingType FAsyncMessageBindingOptions::GetType() const
```

AST · строки 55–58

```
57 Возвращает Type
```

<a id="sym-216399"></a>

## FAsyncMessageBindingOptions::SetTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 62 · prototype

```
UE_API void FAsyncMessageBindingOptions::SetTickGroup(const ETickingGroup DesiredTickGroup)
```

[Разбор связанной реализации](symbols-0217.md#sym-216229)

Комментарий исходника

```
Set this binding to receive a message on the main game thread during the specific tick group
```

<a id="sym-216400"></a>

## FAsyncMessageBindingOptions::GetTickGroup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 65 · prototype

```
UE_API ETickingGroup FAsyncMessageBindingOptions::GetTickGroup() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216230)

Комментарий исходника

```
If type is UseTickGroup, this binding will receive a message on the main game thread during the specific tick group
```

<a id="sym-216401"></a>

## FAsyncMessageBindingOptions::SetNamedThreads

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 69 · prototype

```
UE_API void FAsyncMessageBindingOptions::SetNamedThreads(const ENamedThreads::Type NamedThreads)
```

[Разбор связанной реализации](symbols-0217.md#sym-216231)

Комментарий исходника

```
Set this binding to receive a message on a set of named threads
```

<a id="sym-216402"></a>

## FAsyncMessageBindingOptions::GetNamedThreads

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 72 · prototype

```
UE_API ENamedThreads::Type FAsyncMessageBindingOptions::GetNamedThreads() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216232)

Комментарий исходника

```
If type is UseNamedThreads, this will be used to determine which set of named threads you would like to use
```

<a id="sym-216403"></a>

## FAsyncMessageBindingOptions::SetTaskPriorities

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 76 · prototype

```
UE_API void FAsyncMessageBindingOptions::SetTaskPriorities(const UE::Tasks::ETaskPriority InTaskPriority,const UE::Tasks::EExtendedTaskPriority InExtendedTaskPriority=UE::Tasks::EExtendedTaskPriority::None)
```

[Разбор связанной реализации](symbols-0217.md#sym-216233)

Комментарий исходника

```
Set this binding to receive a message on a thread with the matching task priority and extended priority
```

<a id="sym-216404"></a>

## FAsyncMessageBindingOptions::GetTaskPriority

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 79 · prototype

```
UE_API UE::Tasks::ETaskPriority FAsyncMessageBindingOptions::GetTaskPriority() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216234)

Комментарий исходника

```
If type is UseTaskPriorities, this will be used to determine the task priority you would like to use
```

<a id="sym-216405"></a>

## FAsyncMessageBindingOptions::GetExtendedTaskPriority

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 82 · prototype

```
UE_API UE::Tasks::EExtendedTaskPriority FAsyncMessageBindingOptions::GetExtendedTaskPriority() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216235)

Комментарий исходника

```
If type is UseTaskPriorities, this will be used to determine the extended task priority you would like to use
```

<a id="sym-216406"></a>

## FAsyncMessageBindingOptions::operator ==

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 116 · function

```
bool FAsyncMessageBindingOptions::operator ==(const FAsyncMessageBindingOptions & Other) const
```

AST · строки 116–121

```
118 Возвращает Type == Other.Type && ThreadOrGroup == Other.ThreadOrGroup
```

<a id="sym-216407"></a>

## FAsyncMessageBindingOptions::operator !=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 123 · function

```
bool FAsyncMessageBindingOptions::operator !=(const FAsyncMessageBindingOptions & Other) const
```

AST · строки 123–126

```
125 Возвращает !(*this == Other)
```

<a id="sym-216408"></a>

## GetTypeHash

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageBindingOptions.h, строка 128 · function

```
uint32 GetTypeHash(const FAsyncMessageBindingOptions & Opts)
```

AST · строки 128–132

```
131 Возвращает static_cast<uint32>(Opts.ThreadOrGroup) + static_cast<uint8>(Opts.Type)
```

<a id="sym-216409"></a>

## FAsyncMessageHandle::FAsyncMessageHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 33 · prototype

```
FAsyncMessageHandle::FAsyncMessageHandle()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216410"></a>

## FAsyncMessageHandle::IsValid

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 38 · prototype

```
UE_API bool FAsyncMessageHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216256)

Комментарий исходника

```
Returns true if this Message handle has a valid internal ID.
```

<a id="sym-216411"></a>

## FAsyncMessageHandle::GetId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 43 · prototype

```
UE_API uint32 FAsyncMessageHandle::GetId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216257)

Комментарий исходника

```
Returns the internal ID of this handle.
```

<a id="sym-216412"></a>

## FAsyncMessageHandle::GetBoundMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 48 · prototype

```
UE_API FAsyncMessageId FAsyncMessageHandle::GetBoundMessageId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216258)

Комментарий исходника

```
Returns the Message in which this handle is bound to.
```

<a id="sym-216413"></a>

## FAsyncMessageHandle::ToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 53 · prototype

```
UE_API FString FAsyncMessageHandle::ToString() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216259)

Комментарий исходника

```
Returns a formatted string which represents this handle's data.
```

<a id="sym-216414"></a>

## FAsyncMessageHandle::operator ==

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 55 · prototype

```
UE_API bool FAsyncMessageHandle::operator ==(const FAsyncMessageHandle & Other) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216260)

<a id="sym-216415"></a>

## FAsyncMessageHandle::operator !=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 56 · prototype

```
UE_API bool FAsyncMessageHandle::operator !=(const FAsyncMessageHandle & Other) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216261)

<a id="sym-216416"></a>

## FAsyncMessageHandle::operator >=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 57 · prototype

```
UE_API bool FAsyncMessageHandle::operator >=(const FAsyncMessageHandle & Other) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216262)

<a id="sym-216417"></a>

## FAsyncMessageHandle::operator <

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 58 · prototype

```
UE_API bool FAsyncMessageHandle::operator <(const FAsyncMessageHandle & Other) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216263)

<a id="sym-216418"></a>

## FAsyncMessageHandle::GetBindingEndpoint

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 64 · prototype

```
UE_API TSharedPtr<FAsyncMessageBindingEndpoint> FAsyncMessageHandle::GetBindingEndpoint() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216264)

Комментарий исходника

```
@return A pointer to the endpoint which this handle is bound to.
```

<a id="sym-216419"></a>

## FAsyncMessageHandle::FAsyncMessageHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageHandle.h, строка 77 · prototype

```
UE_API FAsyncMessageHandle::FAsyncMessageHandle(const uint32 InHandleValue,const FAsyncMessageId BoundMessageId,TWeakPtr<FAsyncMessageBindingEndpoint> InBindingEndpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216266)

Комментарий исходника

```
Private constructor for use by the message system
```

<a id="sym-216420"></a>

## FAsyncMessageId::FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 27 · prototype

```
FAsyncMessageId::FAsyncMessageId()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216421"></a>

## FAsyncMessageId::FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 36 · prototype

```
UE_API FAsyncMessageId::FAsyncMessageId(const FName MessageName)
```

[Разбор связанной реализации](symbols-0217.md#sym-216267)

Комментарий исходника

```
Constructs a MessageId from the given FName.

Note: This will internally be requesting a gameplay tag representation of this FName, and will ensure if it is not found.

@param MessageName The FName representation of this MessageId
```

<a id="sym-216422"></a>

## FAsyncMessageId::FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 43 · prototype

```
UE_API FAsyncMessageId::FAsyncMessageId(const FGameplayTag & MessageTag)
```

[Разбор связанной реализации](symbols-0217.md#sym-216268)

Комментарий исходника

```
Constructs a FAsyncMessageId from the FName associated with the given Gameplay Tag. 

@param MessageTag The gameplay tag to construct a Message Id from
```

<a id="sym-216423"></a>

## FAsyncMessageId::~FAsyncMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 44 · prototype

```
FAsyncMessageId::~FAsyncMessageId()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216424"></a>

## FAsyncMessageId::IsValid

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 49 · prototype

```
UE_API bool FAsyncMessageId::IsValid() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216269)

Комментарий исходника

```
@return True if this is a valid MessageId which can be used to bind and queue messages.
```

<a id="sym-216425"></a>

## FAsyncMessageId::GetMessageName

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 54 · prototype

```
UE_API FName FAsyncMessageId::GetMessageName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216270)

Комментарий исходника

```
@return The raw FName which represents this MessageId
```

<a id="sym-216426"></a>

## FAsyncMessageId::ToString

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 59 · prototype

```
UE_API FString FAsyncMessageId::ToString() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216271)

Комментарий исходника

```
@return FString representation of this MessageId
```

<a id="sym-216427"></a>

## FAsyncMessageId::GetParentMessageId

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 67 · prototype

```
UE_API FAsyncMessageId FAsyncMessageId::GetParentMessageId() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216272)

Комментарий исходника

```
Returns the parent of this async message. The parent is parsed out of the underlying FName which represents this message by '.' delimeters.

For example, the parent of "message.id.test" is "message.id" , and the parent of "message.id" is "message". If there are no '.' delimeters in the
message's name then it does not have a parent, and this will return FAsyncMessageId::Invalid
```

<a id="sym-216428"></a>

## FAsyncMessageId::operator ==

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 69 · function

```
bool FAsyncMessageId::operator ==(const FAsyncMessageId & Other) const
```

Результат определяет оператор == для левого операнда InternalMessageTag и правого операнда Other.InternalMessageTag.

AST · строки 69–72

```
71 Возвращает InternalMessageTag == Other.InternalMessageTag
```

<a id="sym-216429"></a>

## FAsyncMessageId::operator !=

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 74 · function

```
bool FAsyncMessageId::operator !=(const FAsyncMessageId & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-216430"></a>

## GetTypeHash

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 79 · function

```
uint32 GetTypeHash(const FAsyncMessageId & InMessageId)
```

Возвращает результат GetTypeHash с аргументами InMessageId.InternalMessageTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–83

```
82 Возвращает GetTypeHash(InMessageId.InternalMessageTag)
```

<a id="sym-216431"></a>

## FAsyncMessageId::WalkMessageHierarchy

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageId.h, строка 96 · prototype

```
UE_API void FAsyncMessageId::WalkMessageHierarchy(const FAsyncMessageId StartingMessage,TFunctionRef<void (const FAsyncMessageId MessageId)> ForEachMessageFunc)
```

[Разбор связанной реализации](symbols-0217.md#sym-216273)

Комментарий исходника

```
Walks up the parent heirarchy of the given Startingmessage. This will iterate up the parent message chain
and calling the given ForEachMessageFunc for it so long as it is valid.

This does include the given starting message!
```

<a id="sym-216432"></a>

## FAsyncMessageStore::FAsyncMessageStore

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 22 · prototype

```
FAsyncMessageStore::FAsyncMessageStore()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216433"></a>

## FAsyncMessageStore::~FAsyncMessageStore

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 23 · prototype

```
FAsyncMessageStore::~FAsyncMessageStore()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216434"></a>

## FAsyncMessageStore::UE_NONCOPYABLE

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 25 · prototype

```
FAsyncMessageStore::UE_NONCOPYABLE(FAsyncMessageStore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-216435"></a>

## FAsyncMessageStore::EnqueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 29 · prototype

```
uint32 FAsyncMessageStore::EnqueueMessage(FAsyncMessage && MessageToQueue,OUT TArray<FAsyncMessageBindingOptions> & BindingTypesAddedTo)
```

[Разбор связанной реализации](symbols-0217.md#sym-216275)

<a id="sym-216436"></a>

## FAsyncMessageStore::GetNextMessageForBindingOption

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 31 · prototype

```
TOptional<FAsyncMessage> FAsyncMessageStore::GetNextMessageForBindingOption(const FAsyncMessageBindingOptions & Binding)
```

[Разбор связанной реализации](symbols-0217.md#sym-216277)

<a id="sym-216437"></a>

## FAsyncMessageStore::AddMessageToBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 33 · prototype

```
void FAsyncMessageStore::AddMessageToBinding(const FAsyncMessageId & MessageId,const FAsyncMessageBindingOptions & Binding)
```

[Разбор связанной реализации](symbols-0217.md#sym-216278)

<a id="sym-216438"></a>

## FAsyncMessageStore::RemoveMessageFromBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 39 · prototype

```
bool FAsyncMessageStore::RemoveMessageFromBinding(const FAsyncMessageId & MessageId,const FAsyncMessageBindingOptions & Binding)
```

[Разбор связанной реализации](symbols-0217.md#sym-216279)

Комментарий исходника

```
Removes the given message ID from the specified message binding. This is called when an message handler is unbound
```

<a id="sym-216439"></a>

## FAsyncMessageStore::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 46 · prototype

```
void FAsyncMessageStore::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0217.md#sym-216280)

Комментарий исходника

```
Adds references to objects stored in the message queue to the GC collection
This will include the FInstancedStruct payload data on the message queue
to prevent objects from being destroyed if they are referenced in a message paylod.
```

<a id="sym-216440"></a>

## FAsyncMessageStore::FBindingOptionsMessageQueue::FBindingOptionsMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 59 · function

```
FAsyncMessageStore::FBindingOptionsMessageQueue::FBindingOptionsMessageQueue()
```

AST · строки 59–62

```
61 Записывает в MessageQueue значение MakeShared<TArray<FAsyncMessage>>()
```

<a id="sym-216441"></a>

## FAsyncMessageStore::FBindingOptionsMessageQueue::~FBindingOptionsMessageQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 64 · function

```
FAsyncMessageStore::FBindingOptionsMessageQueue::~FBindingOptionsMessageQueue()
```

Передаёт управление MessageQueue.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает MessageQueue.Reset()
```

<a id="sym-216442"></a>

## FAsyncMessageStore::CreateDebugMessageData

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageStore.h, строка 98 · prototype

```
uint32 FAsyncMessageStore::CreateDebugMessageData()
```

[Разбор связанной реализации](symbols-0217.md#sym-216274)

Комментарий исходника

```
Creates and adds a debug messsage to the MessageDebugCallstacks map.
Records the current native and BP/script callstacks 
@return Debug message Id which can be used to look it up in the MessageDebugCallstacks map.
```

<a id="sym-216443"></a>

## FAsyncMessageSystemBase::CreateMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 37 · prototype

```
TSharedPtr<TMessageSystemType,ESPMode::ThreadSafe> FAsyncMessageSystemBase::CreateMessageSystem(TArgs &&...Args)
```

[Разбор связанной реализации](symbols-0217.md#sym-216467)

Комментарий исходника

```
Creates a new shared pointer to a message system of type TMessageSystemType
and calls the "Startup" function on it.

Make sure to call the "Shutdown" function on the message system prior to its destruction.
```

<a id="sym-216444"></a>

## FAsyncMessageSystemBase::FAsyncMessageSystemBase

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 46 · prototype

```
FAsyncMessageSystemBase::FAsyncMessageSystemBase()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216445"></a>

## FAsyncMessageSystemBase::UE_NONCOPYABLE

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 50 · prototype

```
FAsyncMessageSystemBase::UE_NONCOPYABLE(FAsyncMessageSystemBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-216446"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 63 · prototype

```
UE_API FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,FMessageCallbackFunc && Callback,const FAsyncMessageBindingOptions & Options={},TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216282)

Комментарий исходника

```
Binds the given callback to this message so that when an message of type MessageId is broadcast, it will be executed.

@param MessageId		The async message to bind to
@param Callback		The callback which should be executed when 'MessageId' is broadcast.
@param Options		Options describing when the listener would like to receive this callback (what tick group or named async thread)

@return Async Message handle which can be used to unbind this listener. If the listener is not unbound, then a weak reference to it will be checked
and cleaned up when this message system is shut down. If the listener goes out of scope and the callback function is no longer valid, it will be unbound.
```

<a id="sym-216447"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 83 · prototype

```
FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,TWeakObjectPtr<TOwner> WeakOwnerObject,void (TOwner::* Callback)(const FAsyncMessage &),const FAsyncMessageBindingOptions & Options={},TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216468)

Комментарий исходника

```
Binds the given callback to this message so that when an message of type MessageId is broadcast, it will be executed.

@param MessageId			The async message to bind to
@param WeakOwnerObject	The object that owns the bound listener callback. If this object is not valid at the time this message is called, then nothing will happen
						(the Callback delegate will not be execute on it)
						
@param Callback			The callback which should be executed when 'MessageId' is broadcast.
@param Options		Options describing when the listener would like to receive this callback (what tick group or named async thread)

@return Async Message handle which can be used to unbind this listener. If the listener is not unbound, then a weak reference to it will be checked
and cleaned up when this message system is shut down. If the listener goes out of scope and the callback function is no longer valid, it will be unbound.
```

<a id="sym-216448"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 104 · prototype

```
FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,TWeakPtr<TOwner> WeakObject,void (TOwner::* Callback)(const FAsyncMessage &),const FAsyncMessageBindingOptions & Options={},TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216470)

Комментарий исходника

```
Binds the given callback to this message so that when an message of type MessageId is broadcast, it will be executed.

@param MessageId		The async message to bind to
@param WeakObject	The object that owns the bound listener callback. If this object is not valid at the time this message is called, then nothing will happen
					(the Callback delegate will not be execute on it)

@param Callback		The callback which should be executed when 'MessageId' is broadcast.
@param Options		Options describing when the listener would like to receive this callback (what tick group or named async thread)

@return Async message handle which can be used to unbind this listener. If the listener is not unbound, then a weak reference to it will be checked
and cleaned up when this message system is shut down. If the listener goes out of scope and the callback function is no longer valid, it will be unbound.
```

<a id="sym-216449"></a>

## FAsyncMessageSystemBase::UnbindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 118 · prototype

```
UE_API void FAsyncMessageSystemBase::UnbindListener(const FAsyncMessageHandle & HandleToUnbind)
```

[Разбор связанной реализации](symbols-0217.md#sym-216283)

Комментарий исходника

```
Unbinds the given listener from its message so that it will no longer receive callbacks
when that message is broadcast.

Listeners will be marked for unbinding and removed from the listener map the next time
that this system is processed.
```

<a id="sym-216450"></a>

## FAsyncMessageSystemBase::QueueMessageForBroadcast

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 130 · prototype

```
UE_API bool FAsyncMessageSystemBase::QueueMessageForBroadcast(const FAsyncMessageId MessageId,FConstStructView PayloadData=nullptr,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216284)

Комментарий исходника

```
Queues the given async message for broadcast the next time that this
message system processes its message queue

@param MessageId		The message that you would like to queue for broadcasting
@param PayloadData	Pointer to the payload data of this message. This payload data will be COPIED to the message queue to
					to make it safe for listeners on other threads. 

@return True if this message had an listeners bound to it and it was successfully queued
```

<a id="sym-216451"></a>

## FAsyncMessageSystemBase::ProcessMessageQueueForBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 140 · prototype

```
UE_API void FAsyncMessageSystemBase::ProcessMessageQueueForBinding(const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216285)

Комментарий исходника

```
Processes all async message on within the queue for the given binding options.

@param Options Which async message binding queue to process the messages from.
```

<a id="sym-216452"></a>

## FAsyncMessageSystemBase::Startup

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 148 · prototype

```
UE_API void FAsyncMessageSystemBase::Startup()
```

[Разбор связанной реализации](symbols-0217.md#sym-216286)

Комментарий исходника

```
Provides an opportunity for this message system to run any startup logic which it may need to.
Utilize this to start any tick groups or other async background tasks which may need to occur.
```

<a id="sym-216453"></a>

## FAsyncMessageSystemBase::Shutdown

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 157 · prototype

```
UE_API void FAsyncMessageSystemBase::Shutdown()
```

[Разбор связанной реализации](symbols-0217.md#sym-216287)

Комментарий исходника

```
Manual shutdown of this message system. Once this is called, no more listeners can be bound and no more
messages can be queued. Use this to clean up any background work which may need to be done that was created in
Startup.
```

<a id="sym-216454"></a>

## FAsyncMessageSystemBase::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 159 · prototype

```
UE_API void FAsyncMessageSystemBase::AddReferencedObjects(class UObject * InReferencer,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0217.md#sym-216288)

<a id="sym-216455"></a>

## FAsyncMessageSystemBase::Startup_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 167 · prototype

```
void FAsyncMessageSystemBase::Startup_Impl()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-216456"></a>

## FAsyncMessageSystemBase::Shutdown_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 172 · prototype

```
void FAsyncMessageSystemBase::Shutdown_Impl()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-216457"></a>

## FAsyncMessageSystemBase::BindListener_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 178 · prototype

```
UE_API bool FAsyncMessageSystemBase::BindListener_Impl(const FAsyncMessageHandle & HandleToBindTo,const FAsyncMessageId MessageId,FMessageCallbackFunc && Callback,const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216289)

Комментарий исходника

```
Handles binding the message callback to the given async message handle. This will return true if the binding was successful 
and false if it failed for some reason (the message system could be shutting down, the MessageId could be invalid, etc.
```

<a id="sym-216458"></a>

## FAsyncMessageSystemBase::UnbindListener_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 188 · prototype

```
UE_API void FAsyncMessageSystemBase::UnbindListener_Impl(const FAsyncMessageHandle & HandleToUnbind)
```

[Разбор связанной реализации](symbols-0217.md#sym-216290)

Комментарий исходника

```
Marks the given handle as ready to be unbound. Enqueues this handle to a queue which will be 
processed on the next call to ProcessUnbindHandleRequests.
```

<a id="sym-216459"></a>

## FAsyncMessageSystemBase::QueueMessageForBroadcast_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 195 · prototype

```
UE_API bool FAsyncMessageSystemBase::QueueMessageForBroadcast_Impl(const FAsyncMessageId MessageId,FConstStructView PayloadData,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216291)

Комментарий исходника

```
Actually queues the message for broadcasting.

Note: The payload data provided will be copied to make it safe for listeners on different threads.
```

<a id="sym-216460"></a>

## FAsyncMessageSystemBase::PostQueueMessage

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 207 · prototype

```
void FAsyncMessageSystemBase::PostQueueMessage(const FAsyncMessageId MessageId,const TArray<FAsyncMessageBindingOptions> & OptionsBoundTo)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-216461"></a>

## FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 215 · prototype

```
UE_API void FAsyncMessageSystemBase::ProcessMessageQueueForBinding_Impl(const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216293)

Комментарий исходника

```
Actual implementation of how we process the message queue. This will dequeue all messages out fo the message store
for the given binding type, and broadcast their callbacks for each message and it's heirarhcy. 

@param Options The binding options which we are currently interested in processing messages for
```

<a id="sym-216462"></a>

## FAsyncMessageSystemBase::PreProcessMessagesQueue

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 221 · prototype

```
UE_API void FAsyncMessageSystemBase::PreProcessMessagesQueue(const FAsyncMessageBindingOptions & Options)
```

[Разбор связанной реализации](symbols-0217.md#sym-216292)

Комментарий исходника

```
Allow an opportunity to pre-process any messages or bindings which may have occurred before 
the actual processing of the message queue
```

<a id="sym-216463"></a>

## FAsyncMessageSystemBase::ProcessUnbindHandleRequests

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 226 · prototype

```
UE_API void FAsyncMessageSystemBase::ProcessUnbindHandleRequests()
```

[Разбор связанной реализации](symbols-0217.md#sym-216295)

Комментарий исходника

```
Unbind any handles which have been flagged for removal in "UnbindListener"
```

<a id="sym-216464"></a>

## FAsyncMessageSystemBase::ProcessListenersPendingBinding

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 233 · prototype

```
UE_API void FAsyncMessageSystemBase::ProcessListenersPendingBinding()
```

[Разбор связанной реализации](symbols-0217.md#sym-216296)

Комментарий исходника

```
Iterate through the PendingBoundListenerQueue and bind the callback functions as necessary.
We need to defer the adding of listeners in order to support binding new listeners in response to
an message which is currently being processed (otherwise we would be modifying the listener array as we iterate it)
```

<a id="sym-216465"></a>

## FAsyncMessageSystemBase::GenerateNextValidMessageHandle

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 239 · prototype

```
UE_API FAsyncMessageHandle FAsyncMessageSystemBase::GenerateNextValidMessageHandle(const FAsyncMessageId ForMessageId,TWeakPtr<FAsyncMessageBindingEndpoint> Endpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216297)

Комментарий исходника

```
Generates a new async message handle by atomically incrementing the NextMessageHandleId.
If the new value of NextMessageHandleId is above the max allowed handle id, it will be wrapped.
```

<a id="sym-216466"></a>

## FAsyncMessageSystemBase::GenerateHandleAtIndex

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 330 · prototype

```
UE_API FAsyncMessageHandle FAsyncMessageSystemBase::GenerateHandleAtIndex(const uint32 Index,const FAsyncMessageId & ForId,TWeakPtr<FAsyncMessageBindingEndpoint> Endpoint)
```

[Разбор связанной реализации](symbols-0217.md#sym-216298)

Комментарий исходника

```
A test-only helper function to quickly create an message handle from an index.
```

<a id="sym-216467"></a>

## FAsyncMessageSystemBase::CreateMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 342 · function

```
TSharedPtr<TMessageSystemType,ESPMode::ThreadSafe> FAsyncMessageSystemBase::CreateMessageSystem(TArgs &&...Args)
```

AST · строки 342–352

```
345 Операция — static_assert(std::is_base_of<FAsyncMessageSystemBase, TMessageSystemType>::value, "TMessageSystemType not derived from FAsyncMessageSystemBase");
347 Объявляет — TSharedPtr<TMessageSystemType> MessageSystem = MakeShared<TMessageSystemType>(Forward<TArgs>(Args)...);
349 Вызывает MessageSystem->Startup()
351 Возвращает MessageSystem
```

<a id="sym-216468"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 355 · function

```
FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,TWeakObjectPtr<TOwner> WeakOwnerObject,void (TOwner::* Callback)(const FAsyncMessage &),const FAsyncMessageBindingOptions & Options,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

AST с фрагментами · строки 355–385

```
363 Операция — static_assert(std::is_base_of<UObject, TOwner>::value, "TOwner not derived from UObject");
365 Объявляет — const FAsyncMessageHandle NewListenerHandle = GenerateNextValidMessageHandle(MessageId, BindingEndpoint);
367 Объявляет — const bool bWasSuccessfullyBound = BindListener_Impl( NewListenerHandle, MessageId, [WeakOwnerObject, Callback, NewListenerHandle, WeakThisPtr = this->AsWeak()](const FAsyncMessage& Payload) { if (TStrongObjectPtr<TOwner> StrongObj = WeakOwnerObject.Pin()) { (StrongObj.Get()->*Callback)(Payload); } // Otherwise, if the owning object which we have bound has gone out of scope, unbind its handle else if (TSharedPtr<FAsyncMessageSystemBase> SharedPtr = WeakThisPtr.Pin()) { SharedPtr->UnbindListener(NewListenerHandle); } }, Options);
384 Возвращает bWasSuccessfullyBound ? NewListenerHandle : FAsyncMessageHandle::Invalid
```

<a id="sym-216469"></a>

## FAsyncMessageSystemBase::BindListener::__anon1f1657e80102

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 371 · function

```
FAsyncMessageSystemBase::BindListener::__anon1f1657e80102(const FAsyncMessage& Payload)
```

Лямбда AST с фрагментами · строки 371–381

```
370 Захват лямбды — [WeakOwnerObject, Callback, NewListenerHandle, WeakThisPtr = this->AsWeak()]
372 Если (TStrongObjectPtr<TOwner> StrongObj = WeakOwnerObject.Pin())
374   Вызывает (StrongObj.Get()->*Callback)(Payload)
377 Иначе
377   Если (TSharedPtr<FAsyncMessageSystemBase> SharedPtr = WeakThisPtr.Pin())
379     Вызывает SharedPtr->UnbindListener(NewListenerHandle)
```

<a id="sym-216470"></a>

## FAsyncMessageSystemBase::BindListener

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 388 · function

```
FAsyncMessageHandle FAsyncMessageSystemBase::BindListener(const FAsyncMessageId MessageId,TWeakPtr<TOwner> WeakObject,void (TOwner::* Callback)(const FAsyncMessage &),const FAsyncMessageBindingOptions & Options,TWeakPtr<FAsyncMessageBindingEndpoint> BindingEndpoint)
```

AST с фрагментами · строки 388–420

```
395 Объявляет — const FAsyncMessageHandle NewListenerHandle = GenerateNextValidMessageHandle(MessageId, BindingEndpoint);
397 Объявляет — const bool bWasSuccessfullyBound = BindListener_Impl( NewListenerHandle, MessageId, [WeakObject, Callback, NewListenerHandle, WeakThisPtr = this->AsWeak()](const FAsyncMessage& Payload) { if (TSharedPtr<TOwner> StrongObject = WeakObject.Pin()) { if (TOwner* Obj = StrongObject.Get()) { (Obj->*Callback)(Payload); return; // return early because we had a valid object } } // The owning object pointer is invalid. Unbind it so that we don't attempt to call it again if (TSharedPtr<FAsyncMessageSystemBase> SharedPtr = WeakThisPtr.Pin()) { SharedPtr->UnbindListener(NewListenerHandle); } }, Options);
419 Возвращает bWasSuccessfullyBound ? NewListenerHandle : FAsyncMessageHandle::Invalid
```

<a id="sym-216471"></a>

## FAsyncMessageSystemBase::BindListener::__anon1f1657e80202

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemBase.h, строка 401 · function

```
FAsyncMessageSystemBase::BindListener::__anon1f1657e80202(const FAsyncMessage& Payload)
```

Лямбда AST с фрагментами · строки 401–416

```
400 Захват лямбды — [WeakObject, Callback, NewListenerHandle, WeakThisPtr = this->AsWeak()]
402 Если (TSharedPtr<TOwner> StrongObject = WeakObject.Pin())
404   Если (TOwner* Obj = StrongObject.Get())
406     Вызывает (Obj->*Callback)(Payload)
407     Завершает вызов без значения
412 Если (TSharedPtr<FAsyncMessageSystemBase> SharedPtr = WeakThisPtr.Pin())
414   Вызывает SharedPtr->UnbindListener(NewListenerHandle)
```

<a id="sym-216472"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageSystemLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAsyncMessageSystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216473"></a>

## UAsyncMessageWorldSubsystem::GetSharedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 41 · prototype

```
TSharedPtr<TMessageSystemType> UAsyncMessageWorldSubsystem::GetSharedMessageSystem(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0217.md#sym-216481)

Комментарий исходника

```
Static helper function to get the message system for a world.

@tparam TMessageSystemType	The type of message system to create, must be a subclass of FAsyncMessageSystemBase
@param InWorld				The world to get the message system of
@return						Shared pointer to the given world's message system. Null if the given world is invalid.
```

<a id="sym-216474"></a>

## UAsyncMessageWorldSubsystem::GetSharedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 50 · prototype

```
TSharedPtr<TMessageSystemType> UAsyncMessageWorldSubsystem::GetSharedMessageSystem() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216482)

Комментарий исходника

```
Returns the message system for this world subsystem.

@tparam TMessageSystemType	The type of message system to create, must be a subclass of FAsyncMessageSystemBase
@return						Shared pointer to this world subsystem's current message system
```

<a id="sym-216475"></a>

## UAsyncMessageWorldSubsystem::AddReferencedObjects

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 58 · prototype

```
UE_API void UAsyncMessageWorldSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0217.md#sym-216302)

<a id="sym-216476"></a>

## UAsyncMessageWorldSubsystem::ShouldCreateSubsystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 62 · prototype

```
UE_API bool UAsyncMessageWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216304)

<a id="sym-216477"></a>

## UAsyncMessageWorldSubsystem::Initialize

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 63 · prototype

```
UE_API void UAsyncMessageWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0217.md#sym-216305)

<a id="sym-216478"></a>

## UAsyncMessageWorldSubsystem::Deinitialize

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 64 · prototype

```
UE_API void UAsyncMessageWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0217.md#sym-216306)

<a id="sym-216479"></a>

## UAsyncMessageWorldSubsystem::InitMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 69 · prototype

```
UE_API void UAsyncMessageWorldSubsystem::InitMessageSystem()
```

[Разбор связанной реализации](symbols-0217.md#sym-216307)

Комментарий исходника

```
Creates the MessageSystem for this world subsystem.
```

<a id="sym-216480"></a>

## UAsyncMessageWorldSubsystem::ShutdownMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 74 · prototype

```
UE_API void UAsyncMessageWorldSubsystem::ShutdownMessageSystem()
```

[Разбор связанной реализации](symbols-0217.md#sym-216308)

Комментарий исходника

```
Shutdown and cleans up this worlds message system.
```

<a id="sym-216481"></a>

## UAsyncMessageWorldSubsystem::GetSharedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 88 · function

```
TSharedPtr<TMessageSystemType> UAsyncMessageWorldSubsystem::GetSharedMessageSystem(const UWorld * InWorld)
```

AST · строки 88–101

```
90 Операция — static_assert(std::is_base_of<FAsyncMessageSystemBase, TMessageSystemType>::value, "TMessageSystemType not derived from FAsyncMessageSystemBase");
92 Если (InWorld)
94   Если (const UAsyncMessageWorldSubsystem* Sys = InWorld->GetSubsystem<UAsyncMessageWorldSubsystem>())
96     Возвращает Sys->GetSharedMessageSystem<TMessageSystemType>()
100 Возвращает nullptr
```

<a id="sym-216482"></a>

## UAsyncMessageWorldSubsystem::GetSharedMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/Public/AsyncMessageWorldSubsystem.h, строка 104 · function

```
TSharedPtr<TMessageSystemType> UAsyncMessageWorldSubsystem::GetSharedMessageSystem() const
```

AST · строки 104–109

```
106 Операция — static_assert(std::is_base_of<FAsyncMessageSystemBase, TMessageSystemType>::value, "TMessageSystemType not derived from FAsyncMessageSystemBase");
108 Возвращает StaticCastSharedPtr<TMessageSystemType>(MessageSystem)
```

<a id="sym-216483"></a>

## AASyncMessagePerfTest::SetupBindingToMessage

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 27 · function

```
void AASyncMessagePerfTest::SetupBindingToMessage(const FAsyncMessageId & MessageToBindTo,const FAsyncMessageBindingOptions & BindingOpts)
```

AST · строки 27–38

```
31 Объявляет — auto MessageSys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem(GetWorld());
32 Вызывает check(MessageSys.IsValid())
35 Объявляет — const FAsyncMessageHandle Handle = MessageSys->BindListener(MessageToBindTo, TWeakObjectPtr<AASyncMessagePerfTest> { this }, &AASyncMessagePerfTest::HandleTestCallback, BindingOpts);
36 Вызывает ensure(Handle.IsValid())
37 Вызывает BoundHandles.Emplace(Handle)
```

<a id="sym-216484"></a>

## AASyncMessagePerfTest::HandleTestCallback

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 40 · function

```
void AASyncMessagePerfTest::HandleTestCallback(const FAsyncMessage & Message)
```

AST · строки 40–54

```
42 Если (const FAsyncMessagePerfTestPayload* Data = Message.GetPayloadData<const FAsyncMessagePerfTestPayload>())
44   Если (Data->bDoLessWork)
46     Вызывает DoSimpleTestWork()
48   Иначе
51     Вызывает DoTestWork()
```

<a id="sym-216485"></a>

## AASyncMessagePerfTest::EndPlay

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 56 · function

```
void AASyncMessagePerfTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 56–69

```
58 Вызывает Super::EndPlay(EndPlayReason)
61 Объявляет — auto Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem(GetWorld());
62 Если (Sys.IsValid())
64   Перебор — for (const FAsyncMessageHandle& BoundHandle : BoundHandles)
66     Вызывает Sys->UnbindListener(BoundHandle)
```

<a id="sym-216486"></a>

## AASyncMessagePerfTest::DoTestWork

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 71 · function

```
void AASyncMessagePerfTest::DoTestWork()
```

AST · строки 71–82

```
74 Если (MathIncrement > 0.0f && MathLimit > 0.0f)
76   Записывает в MathCounter значение 0.0f
77   Цикл с условием — while (MathCounter < MathLimit)
79     Обновляет MathCounter операцией += с MathIncrement
```

<a id="sym-216487"></a>

## AASyncMessagePerfTest::DoSimpleTestWork

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 84 · function

```
void AASyncMessagePerfTest::DoSimpleTestWork()
```

AST · строки 84–98

```
86 Объявляет — float SimpleMathIncrement = 0.10f;
87 Объявляет — float SimpleMathLimit = 1.0f;
90 Если (SimpleMathIncrement > 0.0f && SimpleMathLimit > 0.0f)
92   Объявляет — float SimpleMathCounter = 0.0f;
93   Цикл с условием — while (SimpleMathCounter < SimpleMathLimit)
95     Обновляет SimpleMathCounter операцией += с SimpleMathIncrement
```

<a id="sym-216488"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::FAsyncMessageSystemTestBase

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 123 · function

```
UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::FAsyncMessageSystemTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 123–127

```
124 Инициализирует — : FEngineTickTestBase(InName, bInComplexTask)
125 Пустое тело функции.
```

<a id="sym-216489"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::RunAsyncMessageTestSetup

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 149 · function

```
bool UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::RunAsyncMessageTestSetup(const EAsyncMessagePerfTestFlags Flags=EAsyncMessagePerfTestFlags::Empty,const int32 ActorCountOverride=-1,const float InSimulatedDeltaTime=0.01f)
```

AST · строки 149–206

```
151 Объявляет — bool bSuccess = true;
152 Записывает в SimulatedDeltaTime значение InSimulatedDeltaTime
155 Если (!CreateTestWorld())
157   Вызывает ReportAnyErrors()
158   Возвращает false
162 Вызывает DestroyAllTestActors()
165 Записывает в ActorCount значение ActorCountOverride > 0 ? ActorCountOverride : CVarAsyncMessageSystemTestActorCount.GetValueOnAnyThread()
168 Обновляет bSuccess операцией &= с CreateTestActors(ActorCount, AASyncMessagePerfTest::StaticClass())
170 Если (Flags != EAsyncMessagePerfTestFlags::Empty)
173   Объявляет — const int32 RandomSeed = 0xABCD1234;
174   Объявляет — FRandomStream RandomSource(RandomSeed);
177   Цикл — for (int32 i = 0; i < ActorCount; i++)
179     Если (EnumHasAnyFlags(Flags, EAsyncMessagePerfTestFlags::SetupTickPrerequisiteOnTestActors) && i != (ActorCount-1))
182       Вызывает TestActors[i]->AddTickPrerequisiteActor(TestActors[RandomSource.RandRange(i+1, ActorCount-1)])
185     Если (EnumHasAnyFlags(Flags, EAsyncMessagePerfTestFlags::SetupTickIntervalOnTestActors))
188       Вызывает TestActors[i]->SetActorTickInterval(SimulatedDeltaTime / 2.f + (float)RandomSource.FRandRange(-SimulatedDeltaTime/10.f, SimulatedDeltaTime/10.f))
195 Обновляет bSuccess операцией &= с BeginPlayInTestWorld()
199 Если (true)
201   Вызывает TickTestWorld(SimulatedDeltaTime)
202   Операция — TickCount++
205 Возвращает bSuccess
```

<a id="sym-216490"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::AddBindingsToAllTestActors

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 208 · function

```
void UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::AddBindingsToAllTestActors(const TArray<FAsyncMessageId> & MessagesToListenFor,const bool bOverrideBindOptions=false,const TArray<FAsyncMessageBindingOptions> & OverrideBindOptions={})
```

AST · строки 208–279

```
210 Вызывает check(ActorCount >= 0)
213 Объявляет — auto GetTickGroupForIdx = [CurrentActorCount = ActorCount](const int32 Index) -> ETickingGroup { const float fActorCount = (float)CurrentActorCount; const float fIdx = (float)Index; const float Perc = 100.0f * (float)fIdx / (float)fActorCount; if (Perc <= 16.66f) { return TG_PrePhysics; } else if (Perc <= 33.33f) { return TG_StartPhysics; } else if (Perc <= 50.0f) { return TG_DuringPhysics; } else if (Perc <= 66.66f) { return TG_EndPhysics; } else if (Perc <= 83.33f) { return TG_PostPhysics; } else { return TG_PostUpdateWork; } };
247 Цикл — for (int32 i = 0; i < ActorCount; ++i)
249   Объявляет — AASyncMessagePerfTest* PerfTestActor = CastChecked<AASyncMessagePerfTest>(TestActors[i]);
251   Если (!PerfTestActor)
253     Переходит к следующей итерации — continue;
257   Если (bOverrideBindOptions)
259     Перебор — for (const FAsyncMessageBindingOptions& OverridenBindingOption : OverrideBindOptions)
261       Перебор — for (const FAsyncMessageId& MessageToBind : MessagesToListenFor)
263         Вызывает PerfTestActor->SetupBindingToMessage(MessageToBind, OverridenBindingOption)
268   Иначе
270     Объявляет — FAsyncMessageBindingOptions BindingOptions;
271     Вызывает BindingOptions.SetTickGroup(GetTickGroupForIdx(i))
273     Перебор — for (const FAsyncMessageId& MessageToBind : MessagesToListenFor)
275       Вызывает PerfTestActor->SetupBindingToMessage(MessageToBind, BindingOptions)
```

<a id="sym-216491"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::AddBindingsToAllTestActors::__anon45cabf0f0102

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 214 · function

```
ETickingGroup UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::AddBindingsToAllTestActors::__anon45cabf0f0102(const int32 Index)
```

Лямбда AST · строки 214–244

```
213 Захват лямбды — [CurrentActorCount = ActorCount]
215 Объявляет — const float fActorCount = (float)CurrentActorCount;
216 Объявляет — const float fIdx = (float)Index;
218 Объявляет — const float Perc = 100.0f * (float)fIdx / (float)fActorCount;
220 Если (Perc <= 16.66f)
222   Возвращает TG_PrePhysics
224 Иначе
224   Если (Perc <= 33.33f)
226     Возвращает TG_StartPhysics
228   Иначе
228     Если (Perc <= 50.0f)
230       Возвращает TG_DuringPhysics
232     Иначе
232       Если (Perc <= 66.66f)
234         Возвращает TG_EndPhysics
236       Иначе
236         Если (Perc <= 83.33f)
238           Возвращает TG_PostPhysics
240         Иначе
242           Возвращает TG_PostUpdateWork
```

<a id="sym-216492"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::ForEachTestActor

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 281 · function

```
void UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::ForEachTestActor(TFunction<void (AASyncMessagePerfTest *)> Callback)
```

AST · строки 281–290

```
283 Цикл — for (int32 i = 0; i < ActorCount; ++i)
285   Если (AASyncMessagePerfTest* PerfTestActor = CastChecked<AASyncMessagePerfTest>(TestActors[i]))
287     Вызывает Callback(PerfTestActor)
```

<a id="sym-216493"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::GetPseudoRandomTestActor

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 292 · function

```
AEngineTestTickActor * UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::GetPseudoRandomTestActor() const
```

AST · строки 292–301

```
294 Объявляет — constexpr int32 RandomSeed = 0xDCBA4321;
295 Объявляет — FRandomStream RandomSource(RandomSeed);
297 Объявляет — const int32 RandomIndex = RandomSource.RandRange(0, ActorCount - 1);
299 Вызывает ensure(TestActors.IsValidIndex(RandomIndex))
300 Возвращает TestActors[RandomIndex]
```

<a id="sym-216494"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::RunTestTicks

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 304 · function

```
void UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::RunTestTicks(const TCHAR * TickTestName,TFunction<void (TSharedPtr<FAsyncGameplayMessageSystem>,float,int32)> TickLambda,const int32 TickCountOverride=-1)
```

AST с фрагментами · строки 304–329

```
306 Записывает в TickCount значение TickCountOverride > 0 ? TickCountOverride : CVarAsyncMessageSystemTestTickCount.GetValueOnAnyThread()
309 Вызывает ResetTestActors()
314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TickTestName)
316 Объявляет — FScopeLogTime LogTimePtr(TickTestName, nullptr, FScopeLogTime::ScopeLog_Milliseconds);
318 Цикл — for (int32 i = 0; i < TickCount; i++)
320   Вызывает TickLambda(GetGameplayMessageSystem(), SimulatedDeltaTime, i)
323   Вызывает TickTestWorld(SimulatedDeltaTime)
328 Вызывает CheckTickCount(TickTestName, TickCount)
```

<a id="sym-216495"></a>

## UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::GetGameplayMessageSystem

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 334 · function

```
TSharedPtr<FAsyncGameplayMessageSystem> UE::AsyncMessageSystem::FAsyncMessageSystemTestBase::GetGameplayMessageSystem() const
```

AST · строки 334–337

```
336 Возвращает UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(GetTestWorld())
```

<a id="sym-216496"></a>

## TMessageSystemPerformance_BroadcastingMessages::RunTest

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 342 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (TMessageSystemPerformance_BroadcastingMessages,UE::AsyncMessageSystem::FAsyncMessageSystemTestBase,"AsyncMessagePassing.Performance.GameThread.BroadcastSingleMessage",PerformanceTestFlags)bool TMessageSystemPerformance_BroadcastingMessages::RunTest(const FString & Parameters)
```

AST · строки 342–368

```
344 Объявляет — using namespace UE::AsyncMessageSystem;
346 Объявляет — bool bSuccess = true;
348 Обновляет bSuccess операцией &= с RunAsyncMessageTestSetup()
351 Вызывает AddBindingsToAllTestActors({ RunVirtualTickMessageId, RunVirtualTickMessageId.GetParentMessageId() })
354 Объявляет — auto TickLambda = [](TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum) -> void { FAsyncMessagePerfTestPayload PayloadData; FConstStructView PayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(PayloadData); MessageSys->QueueMessageForBroadcast(RunVirtualTickMessageId, PayloadView); };
362 Вызывает RunTestTicks(TEXT("AsyncMessage_BroadcastSingleMessage"), TickLambda)
365 Обновляет bSuccess операцией &= с DestroyTestWorld()
367 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-216497"></a>

## TMessageSystemPerformance_BroadcastingMessages::RunTest::__anon45cabf0f0202

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 355 · function

```
void TMessageSystemPerformance_BroadcastingMessages::RunTest::__anon45cabf0f0202(TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum)
```

Лямбда AST · строки 355–360

```
354 Захват лямбды — []
356 Объявляет — FAsyncMessagePerfTestPayload PayloadData;
357 Объявляет — FConstStructView PayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(PayloadData);
359 Вызывает MessageSys->QueueMessageForBroadcast(RunVirtualTickMessageId, PayloadView)
```

<a id="sym-216498"></a>

## TMessageSystemPerformance_BroadcastSeveralMessages::RunTest

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 372 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (TMessageSystemPerformance_BroadcastSeveralMessages,UE::AsyncMessageSystem::FAsyncMessageSystemTestBase,"AsyncMessagePassing.Performance.GameThread.BroadcastSeveralMessages",PerformanceTestFlags)bool TMessageSystemPerformance_BroadcastSeveralMessages::RunTest(const FString & Parameters)
```

AST · строки 372–409

```
374 Объявляет — using namespace UE::AsyncMessageSystem;
376 Объявляет — bool bSuccess = true;
378 Обновляет bSuccess операцией &= с RunAsyncMessageTestSetup()
380 Объявляет — const TArray<FAsyncMessageId> MessagesToBindAndBroadcast = { RunVirtualTickMessageId, RunVirtualTickMessageId.GetParentMessageId(), DoSomeFakeWorkMessageId };
388 Вызывает AddBindingsToAllTestActors(MessagesToBindAndBroadcast)
390 Объявляет — FAsyncMessagePerfTestPayload PayloadData = { .TargetActor = nullptr, .bDoLessWork = true };
391 Объявляет — FConstStructView PayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(PayloadData);
393 Объявляет — auto TickLambda = [&MessagesToBindAndBroadcast, &PayloadView](TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum) -> void { for (const FAsyncMessageId& MessageId : MessagesToBindAndBroadcast) { // Note: We specifically do not want the cost of constructing the FInstancedStruct outside of the // message system in the profile. Here we can keep the cost related only to what the message system does MessageSys->QueueMessageForBroadcast(MessageId, PayloadView); } };
403 Вызывает RunTestTicks(TEXT("AsyncMessage_BroadcastSeveralMessages"), TickLambda)
406 Обновляет bSuccess операцией &= с DestroyTestWorld()
408 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-216499"></a>

## TMessageSystemPerformance_BroadcastSeveralMessages::RunTest::__anon45cabf0f0302

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 394 · function

```
void TMessageSystemPerformance_BroadcastSeveralMessages::RunTest::__anon45cabf0f0302(TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum)
```

Лямбда AST · строки 394–401

```
393 Захват лямбды — [&MessagesToBindAndBroadcast, &PayloadView]
395 Перебор — for (const FAsyncMessageId& MessageId : MessagesToBindAndBroadcast)
399   Вызывает MessageSys->QueueMessageForBroadcast(MessageId, PayloadView)
```

<a id="sym-216500"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 413 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (TMessageSystemPerformance_BroadcastSeveralMessagesMultithread,UE::AsyncMessageSystem::FAsyncMessageSystemTestBase,"AsyncMessagePassing.Performance.MultiThread.BroadcastSeveralMessages",PerformanceTestFlags)bool TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest(const FString & Parameters)
```

AST · строки 413–542

```
415 Объявляет — using namespace UE::AsyncMessageSystem;
417 Объявляет — bool bSuccess = true;
420 Обновляет bSuccess операцией &= с RunAsyncMessageTestSetup(EAsyncMessagePerfTestFlags::All)
423 Объявляет — const TArray<FAsyncMessageId> GameThreadMessages = { RunVirtualTickMessageId, RunVirtualTickMessageId.GetParentMessageId() };
430 Вызывает AddBindingsToAllTestActors(GameThreadMessages)
435 Объявляет — const TArray<FAsyncMessageBindingOptions> BindingsToUse = { FAsyncMessageBindingOptions(ENamedThreads::HighTaskPriority), FAsyncMessageBindingOptions(ENamedThreads::GameThread), FAsyncMessageBindingOptions(ENamedThreads::RHIThread), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::Default, UE::Tasks::EExtendedTaskPriority::Inline), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::ForegroundCount, UE::Tasks::EExtendedTaskPriority::TaskEvent), FAsyncMessageBindingOptions(UE::Tasks::ETaskPriority::BackgroundNormal, UE::Tasks::EExtendedTaskPriority::GameThreadHiPri), };
445 Вызывает ForEachTestActor([&BindingsToUse](AASyncMessagePerfTest* TestActor) { if (TSharedPtr<FAsyncGameplayMessageSystem> Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(TestActor->GetWorld())) { for (const FAsyncMessageBindingOptions& BindOptions : BindingsToUse) { // Add a lamda function which will do some simple floating point test work in response to "DoSomeFakeWorkMessageId" const FAsyncMessageHandle Handle = Sys->BindListener(DoSomeFakeWorkMessageId, [WeakActor = TWeakObjectPtr<AASyncMessagePerfTest>(TestActor)](const FAsyncMessage& Message) { if (WeakActor.IsValid()) { WeakActor->DoSimpleTestWork(); } }, BindOptions); TestActor->BoundHandles.Add(Handle); } } })
465 Объявляет — TArray<FAsyncMessageId> MessagesToBindAndBroadcast;
466 Вызывает MessagesToBindAndBroadcast.Append(GameThreadMessages)
468 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
470 Операция — struct FQueueMessageFromBackgroundThread { TSharedPtr<FAsyncGameplayMessageSystem> MessageSystem; FAsyncMessageId MessageToQueue; FConstStructView PayloadDataView; void operator()() { if (MessageSystem.IsValid() && MessageToQueue.IsValid()) { MessageSystem->QueueMessageForBroadcast(MessageToQueue, PayloadDataView); } } }
484 Объявляет — FAsyncMessagePerfTestPayload PayloadData = { .TargetActor = nullptr, .bDoLessWork = true };
485 Объявляет — FConstStructView PayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(PayloadData);
487 Объявляет — constexpr int32 RandomSeed = 0xDCBA4321;
488 Объявляет — FRandomStream TaskPriRandomSource(RandomSeed);
490 Объявляет — auto GetRandomTaskPri = [&TaskPriRandomSource]() -> TTuple<UE::Tasks::ETaskPriority, UE::Tasks::EExtendedTaskPriority> { static const TArray<TTuple<UE::Tasks::ETaskPriority, UE::Tasks::EExtendedTaskPriority>> PrioritiesToChoseFrom = { {UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::TaskEvent}, {UE::Tasks::ETaskPriority::BackgroundNormal, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::High, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::BackgroundHigh, UE::Tasks::EExtendedTaskPriority::None}, }; const int32 RandomIndex = TaskPriRandomSource.RandRange(0, PrioritiesToChoseFrom.Num() - 1); ensure(PrioritiesToChoseFrom.IsValidIndex(RandomIndex)); return PrioritiesToChoseFrom[RandomIndex]; };
507 Объявляет — auto TickLambda = [&](TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum) -> void { // Queue messages from the game thread for (const FAsyncMessageId& MessageId : GameThreadMessages) { // Note: We specifically do not want the cost of constructing the FInstancedStruct outside of the // message system in the profile. Here we can keep the cost related only to what the message system does MessageSys->QueueMessageForBroadcast(MessageId, PayloadView); } // Pick a semi-random task priority to queue messages from a different thread each tick // Queue a message from a background thread const TTuple<UE::Tasks::ETaskPriority, UE::Tasks::EExtendedTaskPriority>& TaskPris = GetRandomTaskPri(); FAsyncMessagePerfTestPayload AsyncPayloadData = { .TargetActor = nullptr, .bDoLessWork = true }; FConstStructView AsyncPayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(AsyncPayloadData); UE::Tasks::FTask T = UE::Tasks::Launch( UE_SOURCE_LOCATION, FQueueMessageFromBackgroundThread { .MessageSystem = MessageSys, .MessageToQueue = DoSomeFakeWorkMessageId, .PayloadDataView = AsyncPayloadView }, TaskPris.Key, TaskPris.Value); PendingTasks.Push(T); };
534 Вызывает RunTestTicks(TEXT("AsyncMessage_BroadcastSeveralMessages_Multi"), TickLambda)
536 Вызывает UE::Tasks::Wait(PendingTasks)
539 Обновляет bSuccess операцией &= с DestroyTestWorld()
541 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-216501"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0402

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 446 · function

```
TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0402(AASyncMessagePerfTest* TestActor)
```

Лямбда AST · строки 446–463

```
445 Захват лямбды — [&BindingsToUse]
447 Если (TSharedPtr<FAsyncGameplayMessageSystem> Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(TestActor->GetWorld()))
449   Перебор — for (const FAsyncMessageBindingOptions& BindOptions : BindingsToUse)
452     Объявляет — const FAsyncMessageHandle Handle = Sys->BindListener(DoSomeFakeWorkMessageId, [WeakActor = TWeakObjectPtr<AASyncMessagePerfTest>(TestActor)](const FAsyncMessage& Message) { if (WeakActor.IsValid()) { WeakActor->DoSimpleTestWork(); } }, BindOptions);
460     Вызывает TestActor->BoundHandles.Add(Handle)
```

<a id="sym-216502"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0402::__anon45cabf0f0502

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 453 · function

```
TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0402::__anon45cabf0f0502(const FAsyncMessage& Message)
```

Лямбда AST · строки 453–458

```
452 Захват лямбды — [WeakActor = TWeakObjectPtr<AASyncMessagePerfTest>(TestActor)]
454 Если (WeakActor.IsValid())
456   Вызывает WeakActor->DoSimpleTestWork()
```

<a id="sym-216503"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::FQueueMessageFromBackgroundThread::operator ()

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 475 · function

```
void TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::FQueueMessageFromBackgroundThread::operator ()()
```

AST · строки 475–481

```
477 Если (MessageSystem.IsValid() && MessageToQueue.IsValid())
479   Вызывает MessageSystem->QueueMessageForBroadcast(MessageToQueue, PayloadDataView)
```

<a id="sym-216504"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0602

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 491 · function

```
TTuple<UE::Tasks::ETaskPriority,UE::Tasks::EExtendedTaskPriority> TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0602()
```

Лямбда AST · строки 491–505

```
490 Захват лямбды — [&TaskPriRandomSource]
492 Объявляет — static const TArray<TTuple<UE::Tasks::ETaskPriority, UE::Tasks::EExtendedTaskPriority>> PrioritiesToChoseFrom = { {UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::TaskEvent}, {UE::Tasks::ETaskPriority::BackgroundNormal, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::High, UE::Tasks::EExtendedTaskPriority::None}, {UE::Tasks::ETaskPriority::BackgroundHigh, UE::Tasks::EExtendedTaskPriority::None}, };
501 Объявляет — const int32 RandomIndex = TaskPriRandomSource.RandRange(0, PrioritiesToChoseFrom.Num() - 1);
502 Вызывает ensure(PrioritiesToChoseFrom.IsValidIndex(RandomIndex))
504 Возвращает PrioritiesToChoseFrom[RandomIndex]
```

<a id="sym-216505"></a>

## TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0702

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 508 · function

```
void TMessageSystemPerformance_BroadcastSeveralMessagesMultithread::RunTest::__anon45cabf0f0702(TSharedPtr<FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum)
```

Лямбда AST · строки 508–532

```
507 Захват лямбды — [&]
510 Перебор — for (const FAsyncMessageId& MessageId : GameThreadMessages)
514   Вызывает MessageSys->QueueMessageForBroadcast(MessageId, PayloadView)
519 Объявляет — const TTuple<UE::Tasks::ETaskPriority, UE::Tasks::EExtendedTaskPriority>& TaskPris = GetRandomTaskPri();
521 Объявляет — FAsyncMessagePerfTestPayload AsyncPayloadData = { .TargetActor = nullptr, .bDoLessWork = true };
522 Объявляет — FConstStructView AsyncPayloadView = FConstStructView::Make<FAsyncMessagePerfTestPayload>(AsyncPayloadData);
524 Объявляет — UE::Tasks::FTask T = UE::Tasks::Launch( UE_SOURCE_LOCATION, FQueueMessageFromBackgroundThread { .MessageSystem = MessageSys, .MessageToQueue = DoSomeFakeWorkMessageId, .PayloadDataView = AsyncPayloadView }, TaskPris.Key, TaskPris.Value);
531 Вызывает PendingTasks.Push(T)
```

<a id="sym-216506"></a>

## TMessageSystem_PayloadReferenceTest::RunTest

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 550 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (TMessageSystem_PayloadReferenceTest,UE::AsyncMessageSystem::FAsyncMessageSystemTestBase,"AsyncMessagePassing.ReferenceCollection",PerformanceTestFlags)bool TMessageSystem_PayloadReferenceTest::RunTest(const FString & Parameters)
```

AST · строки 550–633

```
552 Объявляет — using namespace UE::AsyncMessageSystem;
554 Объявляет — bool bSuccess = true;
556 Обновляет bSuccess операцией &= с RunAsyncMessageTestSetup(EAsyncMessagePerfTestFlags::All, /*actor count override*/15)
559 Вызывает ForEachTestActor([&](AASyncMessagePerfTest* TestActor) { if (TSharedPtr<FAsyncGameplayMessageSystem> Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(TestActor->GetWorld())) { FAsyncMessageBindingOptions BindOptions = {}; // Add a lamda function which will do some simple floating point test work in response to "DoSomeFakeWorkMessageId" const FAsyncMessageHandle Handle = Sys->BindListener(MessageId_RefCollection, [&](const FAsyncMessage& Message) { if (const FTest_RefCollection_Payload* Data = Message.GetPayloadData<const FTest_RefCollection_Payload>()) { // Test to make sure that the payload object is valid and has not been GC'd TestTrue(TEXT("Test data object is a valid pointer"), Data->ObjPoint != nullptr); TestTrue(TEXT("Test data object is a Valid LowLevel"), Data->ObjPoint->IsValidLowLevel()); TestFalse(TEXT("Test data object is a reachable object!"), Data->ObjPoint->IsUnreachable()); if (Data->ObjPoint) { UE_LOGF(LogTemp, Log, "Test actor is valid!"); if (Data->ObjPoint->IsUnreachable()) { UE_LOGF(LogTemp, Error, "Test actor is unreachable! ruh roh"); } // We crash here prior to any work else if (UTestRefCollectionObject* AsyncObj = Cast<UTestRefCollectionObject>(Data->ObjPoint)) { UE_LOGF(LogTemp, Log, "Even the type info is there!"); } } else { UE_LOGF(LogTemp, Warning, "We have no test actor pointer"); } } }, BindOptions); TestActor->BoundHandles.Add(Handle); } })
601 Объявляет — auto TickLambda = [](TSharedPtr<::FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum) -> void { // On tick 1, create a UObject which would only be referenced by the message we queue to the system if (TickNum == 1) { { UTestRefCollectionObject* CreatedObject = NewObject<UTestRefCollectionObject>(GetTransientPackage(), TEXT("TestObject_0")); FTest_RefCollection_Payload RefCollectionPayload {}; RefCollectionPayload.ObjPoint = CreatedObject; FConstStructView PayloadView = FConstStructView::Make<FTest_RefCollection_Payload>(RefCollectionPayload); MessageSys->QueueMessageForBroadcast(MessageId_RefCollection, PayloadView); } // And then immediately run GC. The Object will be collected because it won't be tracked anywhere
			CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS);

			// The message system will then proceed to tick again, and we will see what happens in the lambda above. 
			// What will happen by default here is that the payload data object will not be referenced by anything, so
			// will be destroyed by GC. This isn't what we want. We want to keep track of that UPROPERTY TObjectPtr // property on the FInstancedStruct payload data, and while it is in the message system queue, keep the references // so it doesn't get collected } };
627 Вызывает RunTestTicks(TEXT("AsyncMessage_ReferenceCollection"), TickLambda, /* only tick 10 times to make this go faster */ 10)
630 Обновляет bSuccess операцией &= с DestroyTestWorld()
632 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-216507"></a>

## TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0802

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 560 · function

```
TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0802(AASyncMessagePerfTest* TestActor)
```

Лямбда AST · строки 560–598

```
559 Захват лямбды — [&]
561 Если (TSharedPtr<FAsyncGameplayMessageSystem> Sys = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(TestActor->GetWorld()))
563   Объявляет — FAsyncMessageBindingOptions BindOptions = {};
566   Объявляет — const FAsyncMessageHandle Handle = Sys->BindListener(MessageId_RefCollection, [&](const FAsyncMessage& Message) { if (const FTest_RefCollection_Payload* Data = Message.GetPayloadData<const FTest_RefCollection_Payload>()) { // Test to make sure that the payload object is valid and has not been GC'd TestTrue(TEXT("Test data object is a valid pointer"), Data->ObjPoint != nullptr); TestTrue(TEXT("Test data object is a Valid LowLevel"), Data->ObjPoint->IsValidLowLevel()); TestFalse(TEXT("Test data object is a reachable object!"), Data->ObjPoint->IsUnreachable()); if (Data->ObjPoint) { UE_LOGF(LogTemp, Log, "Test actor is valid!"); if (Data->ObjPoint->IsUnreachable()) { UE_LOGF(LogTemp, Error, "Test actor is unreachable! ruh roh"); } // We crash here prior to any work else if (UTestRefCollectionObject* AsyncObj = Cast<UTestRefCollectionObject>(Data->ObjPoint)) { UE_LOGF(LogTemp, Log, "Even the type info is there!"); } } else { UE_LOGF(LogTemp, Warning, "We have no test actor pointer"); } } }, BindOptions);
596   Вызывает TestActor->BoundHandles.Add(Handle)
```

<a id="sym-216508"></a>

## TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0802::__anon45cabf0f0902

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 567 · function

```
TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0802::__anon45cabf0f0902(const FAsyncMessage& Message)
```

Лямбда AST · строки 567–594

```
566 Захват лямбды — [&]
568 Если (const FTest_RefCollection_Payload* Data = Message.GetPayloadData<const FTest_RefCollection_Payload>())
571   Вызывает TestTrue(TEXT("Test data object is a valid pointer"), Data->ObjPoint != nullptr)
572   Вызывает TestTrue(TEXT("Test data object is a Valid LowLevel"), Data->ObjPoint->IsValidLowLevel())
573   Вызывает TestFalse(TEXT("Test data object is a reachable object!"), Data->ObjPoint->IsUnreachable())
575   Если (Data->ObjPoint)
577     Вызывает UE_LOGF(LogTemp, Log, "Test actor is valid!")
579     Если (Data->ObjPoint->IsUnreachable())
581       Вызывает UE_LOGF(LogTemp, Error, "Test actor is unreachable! ruh roh")
584     Иначе
584       Если (UTestRefCollectionObject* AsyncObj = Cast<UTestRefCollectionObject>(Data->ObjPoint))
586         Вызывает UE_LOGF(LogTemp, Log, "Even the type info is there!")
589   Иначе
591     Вызывает UE_LOGF(LogTemp, Warning, "We have no test actor pointer")
```

<a id="sym-216509"></a>

## TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0a02

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.cpp, строка 602 · function

```
void TMessageSystem_PayloadReferenceTest::RunTest::__anon45cabf0f0a02(TSharedPtr<::FAsyncGameplayMessageSystem> MessageSys, float DeltaTime, int32 TickNum)
```

Лямбда AST · строки 602–625

```
601 Захват лямбды — []
604 Если (TickNum == 1)
607   Объявляет — UTestRefCollectionObject* CreatedObject = NewObject<UTestRefCollectionObject>(GetTransientPackage(), TEXT("TestObject_0"));
609   Объявляет — FTest_RefCollection_Payload RefCollectionPayload {};
610   Записывает в RefCollectionPayload.ObjPoint значение CreatedObject
611   Объявляет — FConstStructView PayloadView = FConstStructView::Make<FTest_RefCollection_Payload>(RefCollectionPayload);
613   Вызывает MessageSys->QueueMessageForBroadcast(MessageId_RefCollection, PayloadView)
617   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-216510"></a>

## AASyncMessagePerfTest::SetupBindingToMessage

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.h, строка 39 · prototype

```
void AASyncMessagePerfTest::SetupBindingToMessage(const FAsyncMessageId & MessageToBindTo,const FAsyncMessageBindingOptions & BindingOpts)
```

[Разбор связанной реализации](symbols-0217.md#sym-216483)

<a id="sym-216511"></a>

## AASyncMessagePerfTest::HandleTestCallback

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.h, строка 40 · prototype

```
void AASyncMessagePerfTest::HandleTestCallback(const FAsyncMessage & Message)
```

[Разбор связанной реализации](symbols-0217.md#sym-216484)

<a id="sym-216512"></a>

## AASyncMessagePerfTest::EndPlay

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.h, строка 41 · prototype

```
void AASyncMessagePerfTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0217.md#sym-216485)

<a id="sym-216513"></a>

## AASyncMessagePerfTest::DoTestWork

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.h, строка 46 · prototype

```
void AASyncMessagePerfTest::DoTestWork()
```

[Разбор связанной реализации](symbols-0217.md#sym-216486)

Комментарий исходника

```
A function which simulates doing some CPU floating point work
```

<a id="sym-216514"></a>

## AASyncMessagePerfTest::DoSimpleTestWork

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemPerformanceTests.h, строка 52 · prototype

```
void AASyncMessagePerfTest::DoSimpleTestWork()
```

[Разбор связанной реализации](symbols-0217.md#sym-216487)

<a id="sym-216515"></a>

## FAsyncMessageSystemTestsModule::IsAvailable

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemTestsModule.cpp, строка 6 · function

```
bool FAsyncMessageSystemTestsModule::IsAvailable()
```

AST · строки 6–9

```
8 Возвращает FModuleManager::Get().IsModuleLoaded("AsyncMessageSystemTests")
```

<a id="sym-216516"></a>

## FAsyncMessageSystemTestsModule::IsAvailable

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/Private/AsyncMessageSystemTestsModule.h, строка 15 · prototype

```
bool FAsyncMessageSystemTestsModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0217.md#sym-216515)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-216517"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesLogs.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioProperties)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216518"></a>

## FAudioPropertiesModule::StartupModule

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesModule.cpp, строка 6 · function

```
void FAudioPropertiesModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-216519"></a>

## FAudioPropertiesModule::ShutdownModule

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesModule.cpp, строка 10 · function

```
void FAudioPropertiesModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-216520"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FAudioPropertiesModule,AudioProperties)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-216521"></a>

## AudioPropertiesParserPrivate::IsPropertyLocallyIgnored

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 23 · function

```
bool AudioPropertiesParserPrivate::IsPropertyLocallyIgnored(UObject & TargetObject,FProperty & TargetProperty)
```

AST · строки 23–34

```
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Объявляет — const IAudioPropertiesSheetAssetUserInterface* AsPropertySheetUser = Cast<IAudioPropertiesSheetAssetUserInterface>(&TargetObject);
28   Если (AsPropertySheetUser)
30     Возвращает !AsPropertySheetUser->ShouldParseProperty(TargetProperty)
33 Возвращает false
```

<a id="sym-216522"></a>

## AudioPropertiesParserPrivate::ClampByPropertyMetadata

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 37 · function

```
NumericType AudioPropertiesParserPrivate::ClampByPropertyMetadata(const FProperty & TargetProperty,NumericType InValueToClamp)
```

AST · строки 37–82

```
39 Операция — static_assert(TIsArithmetic<NumericType>::Value, "Property to clamp must have numeric type");
41 Объявляет — const FString& MetaClampMinString = TargetProperty.GetMetaData(ClampMinTagName);
42 Объявляет — const FString& MetaClampMaxString = TargetProperty.GetMetaData(ClampMaxTagName);
43 Объявляет — const FString& MetaUIMinString = TargetProperty.GetMetaData(UIMinTagName);
44 Объявляет — const FString& MetaUIMaxString = TargetProperty.GetMetaData(UIMaxTagName);
46 Объявляет — const bool bShouldClamp = !MetaClampMinString.IsEmpty() || !MetaClampMaxString.IsEmpty() || !MetaUIMinString.IsEmpty() || !MetaUIMaxString.IsEmpty();
48 Если (!bShouldClamp)
50   Возвращает MoveTemp(InValueToClamp)
53 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
54 Если (!MetaClampMinString.IsEmpty())
56   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *MetaClampMinString)
59 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
60 Если (!MetaClampMaxString.IsEmpty())
62   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *MetaClampMaxString)
65 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
66 Если (!MetaUIMinString.IsEmpty())
68   Вызывает TTypeFromString<NumericType>::FromString(UIMin, *MetaUIMinString)
71 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
72 Если (!MetaUIMaxString.IsEmpty())
74   Вызывает TTypeFromString<NumericType>::FromString(UIMax, *MetaUIMaxString)
77 Объявляет — const NumericType MinAllowedValue = FMath::Max(UIMin, ClampMin);
78 Объявляет — const NumericType MaxAllowedValue = FMath::Min(UIMax, ClampMax);
79 Объявляет — const NumericType ClampedValue = FMath::Clamp<NumericType>(InValueToClamp, MinAllowedValue, MaxAllowedValue);
81 Возвращает ClampedValue
```

<a id="sym-216523"></a>

## AudioPropertiesParserPrivate::ShouldApplyTargetPropertyMetadata

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 84 · function

```
bool AudioPropertiesParserPrivate::ShouldApplyTargetPropertyMetadata(const FProperty & TargetProperty,const FPropertyBagPropertyDesc & SourcePropertyDesc,const FInstancedPropertyBag & PropertiesToInject)
```

AST с фрагментами · строки 84–135

```
86 Объявляет — bool bShouldApplyMetadata = false;
88 Если (!SourcePropertyDesc.ContainerTypes.IsEmpty())
90   Возвращает bShouldApplyMetadata
93 Объявляет — const FName TargetPropertyName = SourcePropertyDesc.CachedProperty->GetFName();
95 Выбор ветви — switch (SourcePropertyDesc.ValueType)
97   Ветка EPropertyBagPropertyType::Float
99     Объявляет — const float SourceValue = PropertiesToInject.GetValueFloat(TargetPropertyName).GetValue();
100     Объявляет — const float ClampedFloatValue = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
101     Записывает в bShouldApplyMetadata значение SourceValue != ClampedFloatValue
103     Выходит из ближайшего цикла или switch — break;
104   Ветка EPropertyBagPropertyType::Double
106     Объявляет — const float SourceValue = PropertiesToInject.GetValueDouble(TargetPropertyName).GetValue();
107     Объявляет — const double ClampedDoubleValue = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
108     Записывает в bShouldApplyMetadata значение SourceValue != ClampedDoubleValue
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EPropertyBagPropertyType::Int32
113     Объявляет — const float SourceValue = PropertiesToInject.GetValueInt32(TargetPropertyName).GetValue();
114     Объявляет — const int32 ClampedInt32Value = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
115     Записывает в bShouldApplyMetadata значение SourceValue != ClampedInt32Value
117     Выходит из ближайшего цикла или switch — break;
118   Ветка EPropertyBagPropertyType::Int64
120     Объявляет — const float SourceValue = PropertiesToInject.GetValueInt64(TargetPropertyName).GetValue();
121     Объявляет — const int64 ClampedInt64Value = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, PropertiesToInject.GetValueInt64(TargetPropertyName).GetValue());
122     Записывает в bShouldApplyMetadata значение SourceValue != ClampedInt64Value
124     Выходит из ближайшего цикла или switch — break;
125   Ветка default
126     Выходит из ближайшего цикла или switch — break;
129 Если (bShouldApplyMetadata)
131   Вызывает UE_LOGF(LogAudioProperties, Log, "Sheet Property '%ls' needs to be clamped to be properly applied to Target Property '%ls'", *TargetPropertyName.ToString(), *TargetProperty.GetFName().ToString())
134 Возвращает bShouldApplyMetadata
```

<a id="sym-216524"></a>

## AudioPropertiesParserPrivate::ApplyTargetPropertyMetadata

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 137 · function

```
bool AudioPropertiesParserPrivate::ApplyTargetPropertyMetadata(const FProperty & TargetProperty,const FPropertyBagPropertyDesc & SourcePropertyDesc,FInstancedPropertyBag & PropertiesToInject)
```

AST · строки 137–187

```
139 Объявляет — bool bShouldApplyMetadata = false;
141 Если (!SourcePropertyDesc.ContainerTypes.IsEmpty())
143   Возвращает bShouldApplyMetadata
146 Объявляет — const FName TargetPropertyName = SourcePropertyDesc.CachedProperty->GetFName();
148 Выбор ветви — switch (SourcePropertyDesc.ValueType)
150   Ветка EPropertyBagPropertyType::Float
152     Объявляет — const float SourceValue = PropertiesToInject.GetValueFloat(TargetPropertyName).GetValue();
153     Объявляет — const float ClampedFloatValue = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
154     Записывает в bShouldApplyMetadata значение SourceValue != ClampedFloatValue
155     Вызывает PropertiesToInject.SetValueFloat(TargetPropertyName, ClampedFloatValue)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EPropertyBagPropertyType::Double
160     Объявляет — const float SourceValue = PropertiesToInject.GetValueDouble(TargetPropertyName).GetValue();
161     Объявляет — const double ClampedDoubleValue = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
162     Записывает в bShouldApplyMetadata значение SourceValue != ClampedDoubleValue
163     Вызывает PropertiesToInject.SetValueDouble(TargetPropertyName, ClampedDoubleValue)
165     Выходит из ближайшего цикла или switch — break;
166   Ветка EPropertyBagPropertyType::Int32
168     Объявляет — const float SourceValue = PropertiesToInject.GetValueInt32(TargetPropertyName).GetValue();
169     Объявляет — const int32 ClampedInt32Value = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, SourceValue);
170     Записывает в bShouldApplyMetadata значение SourceValue != ClampedInt32Value
171     Вызывает PropertiesToInject.SetValueInt32(TargetPropertyName, ClampedInt32Value)
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EPropertyBagPropertyType::Int64
176     Объявляет — const float SourceValue = PropertiesToInject.GetValueInt64(TargetPropertyName).GetValue();
177     Объявляет — const int64 ClampedInt64Value = AudioPropertiesParserPrivate::ClampByPropertyMetadata(TargetProperty, PropertiesToInject.GetValueInt64(TargetPropertyName).GetValue());
178     Записывает в bShouldApplyMetadata значение SourceValue != ClampedInt64Value
179     Вызывает PropertiesToInject.SetValueInt64(TargetPropertyName, ClampedInt64Value)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка default
183     Выходит из ближайшего цикла или switch — break;
186 Возвращает bShouldApplyMetadata
```

<a id="sym-216525"></a>

## AudioPropertiesParserPrivate::IsValidEnumForTargetMetadata

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 189 · function

```
const bool AudioPropertiesParserPrivate::IsValidEnumForTargetMetadata(const FProperty & TargetProperty,const FPropertyBagPropertyDesc & SourcePropertyDesc,const FInstancedPropertyBag & PropertyToInjectParentBag)
```

AST с фрагментами · строки 189–216

```
191 Если (SourcePropertyDesc.ValueType == EPropertyBagPropertyType::Enum && TargetProperty.HasMetaData(ValidEnumValuesTagName))
193   Операция — check(SourcePropertyDesc.CachedProperty) TArray<FName> ValidEnumValues
195   Объявляет — const FString EnumValueToInject = PropertyToInjectParentBag.GetValueSerializedString(SourcePropertyDesc.CachedProperty->GetFName()).GetValue();
196   Объявляет — TArray<FString> ValidEnumValuesAsString;
197   Объявляет — TArray<FString> InvalidEnumValuesAsString;
198   Вызывает TargetProperty.GetMetaData(ValidEnumValuesTagName).ParseIntoArray(ValidEnumValuesAsString, TEXT(","))
199   Вызывает TargetProperty.GetMetaData(InvalidEnumValuesTagName).ParseIntoArray(InvalidEnumValuesAsString, TEXT(","))
202   Перебор — for (FString& Value : ValidEnumValuesAsString)
204     Вызывает Value.TrimStartInline()
207   Перебор — for (FString& Value : InvalidEnumValuesAsString)
209     Вызывает Value.TrimStartInline()
212   Возвращает (ValidEnumValuesAsString.IsEmpty() || ValidEnumValuesAsString.Contains(EnumValueToInject)) && !InvalidEnumValuesAsString.Contains(EnumValueToInject)
215 Возвращает true
```

<a id="sym-216526"></a>

## AudioPropertiesParserPrivate::ShouldInjectProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 218 · function

```
const bool AudioPropertiesParserPrivate::ShouldInjectProperty(const FProperty & TargetProperty,const FPropertyBagPropertyDesc & SourcePropertyDesc,const FInstancedPropertyBag & PropertyToInjectParentBag)
```

AST с фрагментами · строки 218–228

```
220 Вызывает check(SourcePropertyDesc.CachedProperty)
221 Объявляет — bool bShouldInject = true;
223 Обновляет bShouldInject операцией &= с PropertyAccessUtil::ArePropertiesCompatible(&TargetProperty, SourcePropertyDesc.CachedProperty)
224 Обновляет bShouldInject операцией &= с IsValidEnumForTargetMetadata(TargetProperty, SourcePropertyDesc, PropertyToInjectParentBag)
225 Обновляет bShouldInject операцией &= с TargetProperty.HasAllPropertyFlags(CPF_Edit) && !TargetProperty.HasAnyPropertyFlags(CPF_EditConst)
227 Возвращает bShouldInject
```

<a id="sym-216527"></a>

## AudioPropertiesParserPrivate::VisitLeafMostPropertiesNonConst

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 231 · function

```
void AudioPropertiesParserPrivate::VisitLeafMostPropertiesNonConst(UAudioPropertiesSheetAsset & InSheetAsset,TFunction<void (FPropertyBagPropertyDesc &,UAudioPropertiesSheetAsset &)> OnPropertyVisited)
```

AST · строки 231–258

```
233 Объявляет — TObjectPtr<UAudioPropertiesSheetAsset> SourceSheet = &InSheetAsset;
234 Объявляет — const FAudioPropertiesSheet& LeafPropertiesSheet = InSheetAsset.PropertiesSheet;
236 Цикл с условием — while (SourceSheet != nullptr)
238   Объявляет — const FInstancedPropertyBag& SheetProperties = SourceSheet->PropertiesSheet.Properties;
240   Если (const UPropertyBag* BagStruct = SheetProperties.GetPropertyBagStruct())
242     Перебор — for (const FPropertyBagPropertyDesc& ConstPropertyDesc : BagStruct->GetPropertyDescs())
244       Объявляет — const bool bSkipOverridenProperty = SourceSheet != &InSheetAsset && LeafPropertiesSheet.IsPropertyOverridden(*ConstPropertyDesc.CachedProperty);
246       Если (!bSkipOverridenProperty)
248         Объявляет — FPropertyBagPropertyDesc& PropertyDesc = const_cast<FPropertyBagPropertyDesc&>(ConstPropertyDesc);
249         Вызывает OnPropertyVisited(PropertyDesc, *SourceSheet)
255   Объявляет — const UAudioPropertiesSheetAsset* ParentPtr = SourceSheet->PropertiesSheet.Parent;
256   Записывает в SourceSheet значение const_cast<UAudioPropertiesSheetAsset*>(ParentPtr)
```

<a id="sym-216528"></a>

## FAudioPropertiesParser::GenerateNameMatchedParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 263 · function

```
void FAudioPropertiesParser::GenerateNameMatchedParsingData(UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

AST · строки 263–304

```
265 Если (!ensureMsgf(ParsingData.TargetClass, TEXT("Trying to generate name matching parsing data with an empty class, returning")))
267   Завершает вызов без значения
270 Цикл — for (TFieldIterator<FProperty> PropertyIt(ParsingData.TargetClass); PropertyIt; ++PropertyIt)
272   Объявляет — FProperty* TargetProperty = *PropertyIt;
274   Если (TargetProperty)
276     Объявляет — const FAudioPropertiesSheet* SourceSheet = ParsingData.SourcePropertySheet;
277     Если (SourceSheet)
280       Объявляет — auto OnLeafPropertyVisited = [InParsingData = &ParsingData, TargetProperty](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { const FName& PropertyName = TargetProperty->GetFName(); if (PropertyDesc.Name == PropertyName) { const bool bShouldInjectProperty = AudioPropertiesParserPrivate::ShouldInjectProperty(*TargetProperty, PropertyDesc, OwningSheet.Properties); if (bShouldInjectProperty) { InParsingData->SourceToTargetPropertyBindings.Add(PropertyName, PropertyName); } } };
295       Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*SourceSheet, OnLeafPropertyVisited)
297     Иначе
299       Объявляет — const FName& PropertyName = TargetProperty->GetFName();
300       Вызывает ParsingData.SourceToTargetPropertyBindings.Add(PropertyName, PropertyName)
```

<a id="sym-216529"></a>

## FAudioPropertiesParser::GenerateNameMatchedParsingData::__anon1961fc160102

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 281 · function

```
FAudioPropertiesParser::GenerateNameMatchedParsingData::__anon1961fc160102(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 281–293

```
280 Захват лямбды — [InParsingData = &ParsingData, TargetProperty]
282 Объявляет — const FName& PropertyName = TargetProperty->GetFName();
284 Если (PropertyDesc.Name == PropertyName)
286   Объявляет — const bool bShouldInjectProperty = AudioPropertiesParserPrivate::ShouldInjectProperty(*TargetProperty, PropertyDesc, OwningSheet.Properties);
288   Если (bShouldInjectProperty)
290     Вызывает InParsingData->SourceToTargetPropertyBindings.Add(PropertyName, PropertyName)
```

<a id="sym-216530"></a>

## FAudioPropertiesParser::InjectPropertyValuesIntoObject

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 306 · function

```
void FAudioPropertiesParser::InjectPropertyValuesIntoObject(UObject & TargetObject,const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

AST с фрагментами · строки 306–531

```
308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioPropertiesParser::InjectPropertyValuesIntoObject)
311 Если (!ensureMsgf(TargetObject.GetClass(), TEXT("Expected a valid target object class")))
313   Завершает вызов без значения
316 Если (!ensureMsgf(ParsingData.TargetClass, TEXT("Expected a valid target class in parsing data")))
318   Завершает вызов без значения
321 Если (!ensureMsgf(ParsingData.SourcePropertySheet, TEXT("Expected a valid source sheet in parsing data")))
323   Завершает вызов без значения
326 Объявляет — const FName& TargetObjectName = TargetObject.GetFName();
328 Объявляет — const FAudioPropertiesSheet* LeafSheet = ParsingData.SourcePropertySheet;
329 Объявляет — const FAudioPropertiesSheet* SourceSheet = ParsingData.SourcePropertySheet;
331 Если (TargetObject.GetClass() != ParsingData.TargetClass)
333   Объявляет — const FName& TargetObjectClassName = TargetObject.GetClass()->GetFName();
334   Объявляет — const FName& ParsingDataClassName = ParsingData.TargetClass->GetFName();
336   Вызывает UE_LOGF(LogAudioProperties, Warning, "Trying to inject property values for object %ls of class %ls with parsing data targeting class %ls. Injection aborted", *TargetObjectName.ToString(), *TargetObjectClassName.ToString(), *ParsingDataClassName.ToString())
337   Завершает вызов без значения
340 Объявляет — bool bHasInjectedAnyProperty = false;
342 Цикл с условием — while (SourceSheet != nullptr)
344   Объявляет — FInstancedPropertyBag PropertiesToInject;
345   Вызывает PropertiesToInject.MigrateToNewBagInstance(SourceSheet->Properties)
347   Перебор — for (const TPair<FName, FName>& PropertyBinding : ParsingData.SourceToTargetPropertyBindings)
349     Объявляет — const FName& SourcePropertyName = PropertyBinding.Value;
350     Объявляет — const FName& TargetPropertyName = PropertyBinding.Key;
352     Объявляет — const FPropertyBagPropertyDesc* SourcePropertyDesc = PropertiesToInject.FindPropertyDescByName(SourcePropertyName);
353     Объявляет — FProperty* TargetProperty = TargetObject.GetClass()->FindPropertyByName(TargetPropertyName);
355     Если (SourcePropertyDesc && TargetProperty)
357       Если (AudioPropertiesParserPrivate::IsPropertyLocallyIgnored(TargetObject, *TargetProperty))
359         Переходит к следующей итерации — continue;
362       Если (AudioPropertiesParserPrivate::ShouldInjectProperty(*TargetProperty, *SourcePropertyDesc, PropertiesToInject))
364         Вызывает check(SourcePropertyDesc->CachedProperty)
365         Объявляет — const bool bSkipOverridenProperty = SourceSheet != LeafSheet && LeafSheet->IsPropertyOverridden(*SourcePropertyDesc->CachedProperty);
367         Если (!bSkipOverridenProperty)
369           Объявляет — FConstStructView SourcePropertyBagView = PropertiesToInject.GetValue();
370           Объявляет — const void* SourceAddr = SourcePropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(SourcePropertyBagView.GetMemory());
371           Объявляет — void* DestinationAddr = TargetProperty->ContainerPtrToValuePtr<void>(&TargetObject);
372           Объявляет — const FName& PropertyName = SourcePropertyDesc->CachedProperty->GetFName();
374           Объявляет — const bool bPropertiesHaveSameValue = PropertyAccessUtil::IsCompletePropertyIdentical(SourcePropertyDesc->CachedProperty, SourceAddr, TargetProperty, DestinationAddr);
376           Если (bPropertiesHaveSameValue)
378             Вызывает UE_LOGF(LogAudioProperties, Verbose, "Skipping copy property %ls to object %ls - value is identical", *PropertyName.ToString(), *TargetObjectName.ToString())
379             Переходит к следующей итерации — continue;
382           Ветка препроцессора — #if WITH_EDITOR
383             Вызывает AudioPropertiesParserPrivate::ApplyTargetPropertyMetadata(*TargetProperty, *SourcePropertyDesc, PropertiesToInject)
385           Объявляет — const bool bSuccessfulCopy = PropertyAccessUtil::CopyCompletePropertyValue(SourcePropertyDesc->CachedProperty, SourceAddr, TargetProperty, DestinationAddr);
386           Обновляет bHasInjectedAnyProperty операцией |= с bSuccessfulCopy
388           Если (!bSuccessfulCopy)
390             Вызывает UE_LOGF(LogAudioProperties, Verbose, "Failed to copy property %ls to object %ls.", *PropertyName.ToString(), *TargetObjectName.ToString())
392           Иначе
394             Вызывает UE_LOGF(LogAudioProperties, Verbose, "Successfully copied property %ls to object %ls, marking package dirty", *PropertyName.ToString(), *TargetObjectName.ToString())
402   Перебор — for(const UE::AudioGameplay::FAudioPropertiesParsingData& InstancedObjectParsingData : ParsingData.InstancedObjectsParsingData)
404     Объявляет — UClass* InstancedObjectClass = InstancedObjectParsingData.TargetClass;
406     Если (!InstancedObjectClass)
408       Завершает вызов без значения
411     Цикл — for (TFieldIterator<FProperty> PropIt(TargetObject.GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
413       Объявляет — FProperty* Property = *PropIt;
415       Если (AudioPropertiesParserPrivate::IsPropertyLocallyIgnored(TargetObject, *Property))
417         Переходит к следующей итерации — continue;
420       Объявляет — auto IsRelevantObjectProperty = [](FObjectProperty* ObjectProperty, UClass* TargetObjectClass)-> bool { check(ObjectProperty); check(TargetObjectClass); const bool bIsInstanced = (ObjectProperty->PropertyFlags & CPF_InstancedReference) != 0; // A property might be relevant both if it is a child or a parent of our target // We are interested in a children class when parsing properties that might be inherited // We are interested in a parent when creating a new instanced object, as that could be of a child class const bool bTargetPropertyIsChild = ObjectProperty->PropertyClass->IsChildOf(TargetObjectClass); const bool bTargetPropertyIsParent = TargetObjectClass->IsChildOf(ObjectProperty->PropertyClass); const bool bIsRelevantClass = bTargetPropertyIsChild || bTargetPropertyIsParent; return bIsInstanced && bIsRelevantClass; };
438       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
440         Если (IsRelevantObjectProperty(ObjectProperty, InstancedObjectClass))
442           Объявляет — void* PropertyValueAddress = ObjectProperty->ContainerPtrToValuePtr<void>(&TargetObject);
443           Объявляет — UObject* InstancedObject = ObjectProperty->GetObjectPropertyValue(PropertyValueAddress);
445           Если (InstancedObject && InstancedObject->IsA(InstancedObjectClass))
447             Вызывает UE_LOGF(LogAudioProperties, Verbose, "Injecting Properties to Instanced Object %ls (%ls)", *InstancedObject->GetName(), *Property->GetName())
448             Вызывает InjectPropertyValuesIntoObject(*InstancedObject, InstancedObjectParsingData)
451           Если (!InstancedObject && InstancedObjectParsingData.bCreateNewObjects && InstancedObjectClass->IsChildOf(ObjectProperty->PropertyClass))
453             Объявляет — FString NewObjectName = FString::Printf(TEXT("%s_Instanced"), *Property->GetName());
454             Объявляет — EObjectFlags FlagsToApply = TargetObject.GetMaskedFlags(RF_PropagateToSubObjects);
455             Объявляет — UObject* NewInstancedObject = NewObject<UObject>(&TargetObject, InstancedObjectClass, FName(NewObjectName), FlagsToApply);
457             Если (NewInstancedObject)
459               Вызывает InjectPropertyValuesIntoObject(*NewInstancedObject, InstancedObjectParsingData)
461               Вызывает ObjectProperty->SetObjectPropertyValue(PropertyValueAddress, NewInstancedObject)
462               Вызывает TargetObject.MarkPackageDirty()
464               Вызывает UE_LOGF(LogAudioProperties, Verbose, "Created new instanced object %ls (%ls)", *NewInstancedObject->GetName(), *Property->GetName())
471       Иначе
471         Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
473           Если (FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner))
475             Если (IsRelevantObjectProperty(InnerObjectProperty, InstancedObjectClass))
477               Объявляет — void* ArrayPtr = ArrayProperty->ContainerPtrToValuePtr<void>(&TargetObject);
478               Объявляет — FScriptArrayHelper Helper(ArrayProperty, ArrayPtr);
479               Объявляет — bool bHasInstancedObject = false;
481               Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
483                 Объявляет — UObject* InstancedObject = InnerObjectProperty->GetObjectPropertyValue(Helper.GetRawPtr(Index));
485                 Если (InstancedObject && InstancedObject->IsA(InstancedObjectClass))
487                   Вызывает UE_LOGF(LogAudioProperties, Verbose, "Injecting Properties to Instanced Object %ls (%ls[%d])", *InstancedObject->GetName(), *ArrayProperty->GetName(), Index)
488                   Вызывает InjectPropertyValuesIntoObject(*InstancedObject, InstancedObjectParsingData)
489                   Записывает в bHasInstancedObject значение true
493               Если (InstancedObjectParsingData.bCreateNewObjects && !bHasInstancedObject)
495                 Объявляет — FString NewObjectName = FString::Printf(TEXT("%s_%d"), *Property->GetName(), Helper.Num());
496                 Объявляет — EObjectFlags FlagsToApply = TargetObject.GetMaskedFlags(RF_PropagateToSubObjects);
497                 Объявляет — UObject* NewInstancedObject = NewObject<UObject>(&TargetObject, InstancedObjectClass, FName(NewObjectName), FlagsToApply);
499                 Если (NewInstancedObject)
501                   Вызывает InjectPropertyValuesIntoObject(*NewInstancedObject, InstancedObjectParsingData)
503                   Объявляет — const int32 NewIndex = Helper.AddValue();
504                   Объявляет — void* NewElementPtr = Helper.GetRawPtr(NewIndex);
505                   Вызывает InnerObjectProperty->SetObjectPropertyValue(NewElementPtr, NewInstancedObject)
506                   Вызывает TargetObject.MarkPackageDirty()
508                   Вызывает UE_LOGF(LogAudioProperties, Verbose, "Created new instanced object %ls (%ls[%d])", *NewInstancedObject->GetName(), *ArrayProperty->GetName(), NewIndex)
518   Записывает в SourceSheet значение SourceSheet->Parent ? &SourceSheet->Parent->PropertiesSheet : nullptr
521 Если (bHasInjectedAnyProperty)
523   Если (UPackage* ObjectPackage = TargetObject.GetPackage())
525     Если (!ObjectPackage->IsDirty())
527       Вызывает TargetObject.MarkPackageDirty()
```

<a id="sym-216531"></a>

## FAudioPropertiesParser::InjectPropertyValuesIntoObject::__anon1961fc160202

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 421 · function

```
bool FAudioPropertiesParser::InjectPropertyValuesIntoObject::__anon1961fc160202(FObjectProperty* ObjectProperty, UClass* TargetObjectClass)
```

Лямбда AST · строки 421–435

```
420 Захват лямбды — []
422 Вызывает check(ObjectProperty)
423 Вызывает check(TargetObjectClass)
425 Объявляет — const bool bIsInstanced = (ObjectProperty->PropertyFlags & CPF_InstancedReference) != 0;
430 Объявляет — const bool bTargetPropertyIsChild = ObjectProperty->PropertyClass->IsChildOf(TargetObjectClass);
431 Объявляет — const bool bTargetPropertyIsParent = TargetObjectClass->IsChildOf(ObjectProperty->PropertyClass);
432 Объявляет — const bool bIsRelevantClass = bTargetPropertyIsChild || bTargetPropertyIsParent;
434 Возвращает bIsInstanced && bIsRelevantClass
```

<a id="sym-216532"></a>

## FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 535 · function

```
bool FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties(const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

AST · строки 535–587

```
537 Если (!ensureMsgf(ParsingData.TargetClass, TEXT("Expected a valid target class in parsing data")))
539   Возвращает false
542 Если (!ensureMsgf(ParsingData.SourcePropertySheet, TEXT("Expected a valid source sheet in parsing data")))
544   Возвращает false
547 Объявляет — bool ReturnShouldApplyMetadata = false;
548 Объявляет — auto CheckTargetPropertyMetadata = [&ParsingData, &ReturnShouldApplyMetadata](const FPropertyBagPropertyDesc& SheetPropertyDesc, const FAudioPropertiesSheet& OwningSheet) { const FName* TargetPropertyName = ParsingData.SourceToTargetPropertyBindings.FindKey(SheetPropertyDesc.Name); if (!TargetPropertyName) { return; } FProperty* TargetProperty = ParsingData.TargetClass->FindPropertyByName(*TargetPropertyName); if (!TargetProperty) { return; } const FInstancedPropertyBag& SheetPropertyBag = OwningSheet.Properties; if (!PropertyAccessUtil::ArePropertiesCompatible(TargetProperty, SheetPropertyDesc.CachedProperty)) { return; } FConstStructView SourcePropertyBagView = SheetPropertyBag.GetValue(); const void* SourceAddr = SheetPropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(SourcePropertyBagView.GetMemory()); const bool bParseNewValue = false; const bool bShouldApplyMetadata = AudioPropertiesParserPrivate::ShouldApplyTargetPropertyMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag); const bool bIsValidEnumForMetadata = AudioPropertiesParserPrivate::IsValidEnumForTargetMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag); if (bShouldApplyMetadata || !bIsValidEnumForMetadata) { ReturnShouldApplyMetadata = true; } };
584 Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*ParsingData.SourcePropertySheet, CheckTargetPropertyMetadata)
586 Возвращает ReturnShouldApplyMetadata
```

<a id="sym-216533"></a>

## FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties::__anon1961fc160302

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 549 · function

```
FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties::__anon1961fc160302(const FPropertyBagPropertyDesc& SheetPropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 549–582

```
548 Захват лямбды — [&ParsingData, &ReturnShouldApplyMetadata]
550 Объявляет — const FName* TargetPropertyName = ParsingData.SourceToTargetPropertyBindings.FindKey(SheetPropertyDesc.Name);
552 Если (!TargetPropertyName)
554   Завершает вызов без значения
557 Объявляет — FProperty* TargetProperty = ParsingData.TargetClass->FindPropertyByName(*TargetPropertyName);
559 Если (!TargetProperty)
561   Завершает вызов без значения
564 Объявляет — const FInstancedPropertyBag& SheetPropertyBag = OwningSheet.Properties;
566 Если (!PropertyAccessUtil::ArePropertiesCompatible(TargetProperty, SheetPropertyDesc.CachedProperty))
568   Завершает вызов без значения
571 Объявляет — FConstStructView SourcePropertyBagView = SheetPropertyBag.GetValue();
572 Объявляет — const void* SourceAddr = SheetPropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(SourcePropertyBagView.GetMemory());
573 Объявляет — const bool bParseNewValue = false;
575 Объявляет — const bool bShouldApplyMetadata = AudioPropertiesParserPrivate::ShouldApplyTargetPropertyMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag);
576 Объявляет — const bool bIsValidEnumForMetadata = AudioPropertiesParserPrivate::IsValidEnumForTargetMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag);
578 Если (bShouldApplyMetadata || !bIsValidEnumForMetadata)
580   Записывает в ReturnShouldApplyMetadata значение true
```

<a id="sym-216534"></a>

## FAudioPropertiesParser::ApplyTargetMetadataToSheetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 589 · function

```
void FAudioPropertiesParser::ApplyTargetMetadataToSheetTree(UAudioPropertiesSheetAsset & InSheetAsset,const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

AST · строки 589–639

```
591 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioPropertiesParser::ApplyTargetMetadataToSheetTree)
594 Если (!ensureMsgf(ParsingData.TargetClass, TEXT("Expected a valid target class in parsing data")))
596   Завершает вызов без значения
599 Объявляет — auto ApplyTargetPropertyMetadata = [&ParsingData](FPropertyBagPropertyDesc& SheetPropertyDesc, UAudioPropertiesSheetAsset& OwningSheet) { const FName* TargetPropertyName = ParsingData.SourceToTargetPropertyBindings.FindKey(SheetPropertyDesc.Name); if (!TargetPropertyName) { return; } FProperty* TargetProperty = ParsingData.TargetClass->FindPropertyByName(*TargetPropertyName); if (!TargetProperty) { return; } FInstancedPropertyBag& SheetPropertyBag = OwningSheet.PropertiesSheet.Properties; if (!AudioPropertiesParserPrivate::ShouldInjectProperty(*TargetProperty, SheetPropertyDesc, SheetPropertyBag)) { return; } FConstStructView SourcePropertyBagView = SheetPropertyBag.GetValue(); const void* SourceAddr = SheetPropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(SourcePropertyBagView.GetMemory()); if (AudioPropertiesParserPrivate::ApplyTargetPropertyMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag)) { if (UPackage* ObjectPackage = OwningSheet.GetPackage()) { if (!ObjectPackage->IsDirty()) { OwningSheet.MarkPackageDirty(); } } } };
638 Вызывает AudioPropertiesParserPrivate::VisitLeafMostPropertiesNonConst(InSheetAsset, ApplyTargetPropertyMetadata)
```

<a id="sym-216535"></a>

## FAudioPropertiesParser::ApplyTargetMetadataToSheetTree::__anon1961fc160402

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.cpp, строка 600 · function

```
FAudioPropertiesParser::ApplyTargetMetadataToSheetTree::__anon1961fc160402(FPropertyBagPropertyDesc& SheetPropertyDesc, UAudioPropertiesSheetAsset& OwningSheet)
```

Лямбда AST · строки 600–636

```
599 Захват лямбды — [&ParsingData]
601 Объявляет — const FName* TargetPropertyName = ParsingData.SourceToTargetPropertyBindings.FindKey(SheetPropertyDesc.Name);
603 Если (!TargetPropertyName)
605   Завершает вызов без значения
608 Объявляет — FProperty* TargetProperty = ParsingData.TargetClass->FindPropertyByName(*TargetPropertyName);
610 Если (!TargetProperty)
612   Завершает вызов без значения
615 Объявляет — FInstancedPropertyBag& SheetPropertyBag = OwningSheet.PropertiesSheet.Properties;
618 Если (!AudioPropertiesParserPrivate::ShouldInjectProperty(*TargetProperty, SheetPropertyDesc, SheetPropertyBag))
620   Завершает вызов без значения
623 Объявляет — FConstStructView SourcePropertyBagView = SheetPropertyBag.GetValue();
624 Объявляет — const void* SourceAddr = SheetPropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(SourcePropertyBagView.GetMemory());
626 Если (AudioPropertiesParserPrivate::ApplyTargetPropertyMetadata(*TargetProperty, SheetPropertyDesc, SheetPropertyBag))
628   Если (UPackage* ObjectPackage = OwningSheet.GetPackage())
630     Если (!ObjectPackage->IsDirty())
632       Вызывает OwningSheet.MarkPackageDirty()
```

<a id="sym-216536"></a>

## FAudioPropertiesParser::GenerateNameMatchedParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.h, строка 20 · prototype

```
void FAudioPropertiesParser::GenerateNameMatchedParsingData(UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216528)

<a id="sym-216537"></a>

## FAudioPropertiesParser::InjectPropertyValuesIntoObject

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.h, строка 21 · prototype

```
void FAudioPropertiesParser::InjectPropertyValuesIntoObject(UObject & TargetObject,const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216530)

<a id="sym-216538"></a>

## FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.h, строка 24 · prototype

```
bool FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties(const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216532)

<a id="sym-216539"></a>

## FAudioPropertiesParser::ApplyTargetMetadataToSheetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParser.h, строка 25 · prototype

```
void FAudioPropertiesParser::ApplyTargetMetadataToSheetTree(UAudioPropertiesSheetAsset & InSheetAsset,const UE::AudioGameplay::FAudioPropertiesParsingData & ParsingData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216534)

<a id="sym-216540"></a>

## UAudioPropertiesParserBindings::GenerateParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserBindings.cpp, строка 11 · function

```
bool UAudioPropertiesParserBindings::GenerateParsingData(TObjectPtr<const UObject> TargetObject,const FAudioPropertiesSheet & SourceSheet,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

AST · строки 11–22

```
13 Если (!BindingsAsset || !TargetObject)
15   Возвращает false
18 Записывает в InOutData.SourcePropertySheet значение &SourceSheet
19 Записывает в InOutData.TargetClass значение TargetObject->GetClass()
20 Записывает в InOutData.SourceToTargetPropertyBindings значение BindingsAsset->ObjectPropertyToSheetPropertyMap
21 Возвращает true
```

<a id="sym-216541"></a>

## UAudioPropertiesParserBindings::ParseProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserBindings.cpp, строка 24 · function

```
bool UAudioPropertiesParserBindings::ParseProperties(TObjectPtr<UObject> TargetObject,const FAudioPropertiesSheet & PropertiesToParse) const
```

AST · строки 24–35

```
26 Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData ParsingData;
28 Если (!GenerateParsingData(TargetObject, PropertiesToParse, ParsingData))
30   Возвращает false
33 Вызывает FAudioPropertiesParser::InjectPropertyValuesIntoObject(*TargetObject, ParsingData)
34 Возвращает true
```

<a id="sym-216542"></a>

## UAudioPropertiesParserBindings::GenerateParsingDataFromTargetClass

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserBindings.cpp, строка 39 · function

```
bool UAudioPropertiesParserBindings::GenerateParsingDataFromTargetClass(UClass * TargetClass,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

AST · строки 39–49

```
41 Если (!BindingsAsset || !TargetClass)
43   Возвращает false
46 Записывает в InOutData.TargetClass значение TargetClass
47 Записывает в InOutData.SourceToTargetPropertyBindings значение BindingsAsset->ObjectPropertyToSheetPropertyMap
48 Возвращает true
```

<a id="sym-216543"></a>

## UAudioPropertiesParserNameMatch::GenerateParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserNameMatch.cpp, строка 11 · function

```
bool UAudioPropertiesParserNameMatch::GenerateParsingData(TObjectPtr<const UObject> TargetObject,const FAudioPropertiesSheet & SourceSheet,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

AST · строки 11–53

```
13 Если (!TargetObject)
15   Возвращает false
19 Перебор — for(const FInstancedObjectParsingInstructions& InstancedObjectParsingRules : InstancedObjectsRules)
21   Объявляет — UClass* TargetClass = InstancedObjectParsingRules.InstancedObjectClass.Get();
23   Если (!TargetClass)
25     Переходит к следующей итерации — continue;
28   Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData InstancedObjectParsingData;
29   Записывает в InstancedObjectParsingData.SourcePropertySheet значение &SourceSheet
30   Записывает в InstancedObjectParsingData.TargetClass значение TargetClass
31   Записывает в InstancedObjectParsingData.bCreateNewObjects значение InstancedObjectParsingRules.bCreateIfMissing
33   Если (!InstancedObjectParsingRules.bOverrideParsing)
35     Вызывает GenerateParsingDataFromTargetClass(TargetClass, InstancedObjectParsingData)
37   Иначе
39     Если (InstancedObjectParsingRules.PropertiesParser)
41       Объявляет — TObjectPtr<UObject> ParsingDataGenerationObject = NewObject<UObject>(GetOuter(), InstancedObjectParsingRules.InstancedObjectClass.Get());
42       Вызывает InstancedObjectParsingRules.PropertiesParser->GenerateParsingData(ParsingDataGenerationObject, SourceSheet, InstancedObjectParsingData)
46   Вызывает InOutData.InstancedObjectsParsingData.Add(MoveTemp(InstancedObjectParsingData))
49 Записывает в InOutData.SourcePropertySheet значение &SourceSheet
50 Объявляет — UClass* ObjectClass = TargetObject->GetClass();
52 Возвращает GenerateParsingDataFromTargetClass(ObjectClass, InOutData)
```

<a id="sym-216544"></a>

## UAudioPropertiesParserNameMatch::ParseProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserNameMatch.cpp, строка 55 · function

```
bool UAudioPropertiesParserNameMatch::ParseProperties(TObjectPtr<UObject> TargetObject,const FAudioPropertiesSheet & PropertiesToParse) const
```

AST · строки 55–66

```
57 Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData ParsingData;
59 Если (!GenerateParsingData(TargetObject, PropertiesToParse, ParsingData))
61   Возвращает false
64 Вызывает FAudioPropertiesParser::InjectPropertyValuesIntoObject(*TargetObject, ParsingData)
65 Возвращает true
```

<a id="sym-216545"></a>

## UAudioPropertiesParserNameMatch::FitPropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserNameMatch.cpp, строка 70 · function

```
void UAudioPropertiesParserNameMatch::FitPropertiesOnAssetTree(UAudioPropertiesSheetAsset & InSheetAsset) const
```

AST · строки 70–85

```
72 Если (!ValidationClass)
74   Завершает вызов без значения
77 Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData ParsingData;
79 Если (!GenerateParsingDataFromTargetClass(ValidationClass, ParsingData))
81   Завершает вызов без значения
84 Вызывает FAudioPropertiesParser::ApplyTargetMetadataToSheetTree(InSheetAsset, ParsingData)
```

<a id="sym-216546"></a>

## UAudioPropertiesParserNameMatch::ValidatePropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserNameMatch.cpp, строка 88 · function

```
bool UAudioPropertiesParserNameMatch::ValidatePropertiesOnAssetTree(const UAudioPropertiesSheetAsset & InSheetAsset) const
```

AST · строки 88–106

```
90 Если (!ValidationClass)
92   Возвращает true
95 Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData ParsingData;
96 Записывает в ParsingData.SourcePropertySheet значение &InSheetAsset.PropertiesSheet
98 Если (!GenerateParsingDataFromTargetClass(ValidationClass, ParsingData))
100   Возвращает false
103 Объявляет — const bool bPropertiesNeedMetadata = FAudioPropertiesParser::ShouldApplyTargetMetadataToProperties(ParsingData);
105 Возвращает !bPropertiesNeedMetadata
```

<a id="sym-216547"></a>

## UAudioPropertiesParserNameMatch::GenerateParsingDataFromTargetClass

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesParserNameMatch.cpp, строка 108 · function

```
bool UAudioPropertiesParserNameMatch::GenerateParsingDataFromTargetClass(UClass * TargetClass,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

AST · строки 108–119

```
110 Если (!TargetClass)
112   Возвращает false
115 Записывает в InOutData.TargetClass значение TargetClass
117 Вызывает FAudioPropertiesParser::GenerateNameMatchedParsingData(InOutData)
118 Возвращает true
```

<a id="sym-216548"></a>

## AudioPropertySheetPrivate::SameType

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 26 · function

```
bool AudioPropertySheetPrivate::SameType(const FPropertyBagPropertyDesc & Property1,const FPropertyBagPropertyDesc & Property2)
```

AST · строки 26–30

```
28 Объявляет — const bool bDifferentType = Property1.ValueType != Property2.ValueType || Property1.ValueTypeObject != Property2.ValueTypeObject;
29 Возвращает !bDifferentType
```

<a id="sym-216549"></a>

## AudioPropertySheetPrivate::IsRelevantInstancedObjectProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 32 · function

```
bool AudioPropertySheetPrivate::IsRelevantInstancedObjectProperty(const FProperty * TargetProperty,const UE::AudioGameplay::FAudioPropertiesParsingData & InstancedObjectParsingData)
```

AST с фрагментами · строки 32–55

```
34 Операция — check(TargetProperty) UClass* TargetObjectClass = InstancedObjectParsingData.TargetClass
38 Если (!TargetObjectClass)
40   Возвращает false
43 Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(TargetProperty);
44 Объявляет — const FObjectProperty* ObjectProperty = ArrayProperty != nullptr ? CastField<FObjectProperty>(ArrayProperty->Inner) : CastField<FObjectProperty>(TargetProperty);
46 Если (!ObjectProperty)
48   Возвращает false
51 Объявляет — const bool bIsInstanced = (ObjectProperty->PropertyFlags & CPF_InstancedReference) != 0;
52 Объявляет — const bool bIsRelevantClass = InstancedObjectParsingData.bCreateNewObjects ? TargetObjectClass->IsChildOf(ObjectProperty->PropertyClass) : ObjectProperty->PropertyClass->IsChildOf(TargetObjectClass);
54 Возвращает bIsInstanced && bIsRelevantClass
```

<a id="sym-216550"></a>

## FAudioPropertiesSheet::UpdatePropertyOverride

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 58 · function

```
bool FAudioPropertiesSheet::UpdatePropertyOverride(const FProperty & InProperty,bool bMarkAsOverridden)
```

AST · строки 58–101

```
60 Если (bMarkAsOverridden)
63   Если (IsPropertyOverridden(InProperty))
65     Возвращает true
68   Объявляет — AudioPropertiesSheet::PropertyDescParentPair PropertyDescParentPair = FindClosestParentWithProperty(InProperty);
70   Если (!PropertyDescParentPair.Key || !PropertyDescParentPair.Value)
72     Возвращает false
75   Объявляет — const FInstancedPropertyBag& ParentParams = PropertyDescParentPair.Value->PropertiesSheet.Properties;
76   Объявляет — const FPropertyBagPropertyDesc* PropertyDescToInherit = PropertyDescParentPair.Key;
79   Объявляет — const EPropertyBagContainerType ContainerType = PropertyDescToInherit->ContainerTypes.GetFirstContainerType();
80   Объявляет — FPropertyBagPropertyDesc NewPropertyDesc(InProperty.GetFName(), ContainerType, PropertyDescToInherit->ValueType, PropertyDescToInherit->ValueTypeObject.Get());
81   Вызывает Properties.AddProperties({ NewPropertyDesc })
84   Объявляет — const FPropertyBagPropertyDesc* OverridenPropertyDesc = Properties.FindPropertyDescByName(InProperty.GetFName());
85   Объявляет — const void* SourceAddr = PropertyDescToInherit->CachedProperty->ContainerPtrToValuePtr<void>(ParentParams.GetValue().GetMemory());
86   Объявляет — void* DestinationAddr = OverridenPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(Properties.GetMutableValue().GetMemory());
87   Вызывает OverridenPropertyDesc->CachedProperty->CopyCompleteValue(DestinationAddr, SourceAddr)
89   Вызывает OnAudioPropertyOverrideChange.Broadcast(InProperty, bMarkAsOverridden)
91   Возвращает true
93 Иначе
95   Вызывает Properties.RemovePropertyByName(InProperty.GetFName())
97   Вызывает OnAudioPropertyOverrideChange.Broadcast(InProperty, bMarkAsOverridden)
99   Возвращает true
```

<a id="sym-216551"></a>

## FAudioPropertiesSheet::IsPropertyOverridden

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 103 · function

```
bool FAudioPropertiesSheet::IsPropertyOverridden(const FProperty & InProperty) const
```

AST · строки 103–114

```
105 Объявляет — const FPropertyBagPropertyDesc* LocalPropertyDesc = Properties.FindPropertyDescByName(InProperty.GetFName());
106 Объявляет — const FPropertyBagPropertyDesc* ParentPropertyDesc = FindClosestParentWithProperty(InProperty).Key;
108 Если (LocalPropertyDesc && ParentPropertyDesc)
110   Возвращает AudioPropertySheetPrivate::SameType(*LocalPropertyDesc, *ParentPropertyDesc)
113 Возвращает false
```

<a id="sym-216552"></a>

## FAudioPropertiesSheet::FindClosestParentWithProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 116 · function

```
AudioPropertiesSheet::PropertyDescParentPair FAudioPropertiesSheet::FindClosestParentWithProperty(const FProperty & InProperty) const
```

AST · строки 116–136

```
118 Если (!Parent)
120   Возвращает AudioPropertiesSheet::PropertyDescParentPair(nullptr, nullptr)
123 Объявляет — TObjectPtr<const UAudioPropertiesSheetAsset> VisitedParent = Parent;
125 Цикл с условием — while (VisitedParent)
127   Если (const FPropertyBagPropertyDesc* ParentDesc = VisitedParent->PropertiesSheet.Properties.FindPropertyDescByName(InProperty.GetFName()))
129     Возвращает AudioPropertiesSheet::PropertyDescParentPair(ParentDesc, VisitedParent)
132   Записывает в VisitedParent значение VisitedParent->PropertiesSheet.Parent
135 Возвращает AudioPropertiesSheet::PropertyDescParentPair(nullptr, nullptr)
135 Операция — ;
```

<a id="sym-216553"></a>

## FAudioPropertiesSheet::ReconcileProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 139 · function

```
void FAudioPropertiesSheet::ReconcileProperties()
```

AST с фрагментами · строки 139–206

```
141 Если (!Properties.GetPropertyBagStruct())
143   Завершает вызов без значения
146 Объявляет — TSet<FGuid> MatchingOverrides;
147 Объявляет — TArray<FPropertyBagPropertyDesc> NewDescs;
148 Объявляет — TArray<TPair<const FPropertyBagPropertyDesc&, const FInstancedPropertyBag&>> PropertiesToCopyValueFrom;
151 Объявляет — FInstancedPropertyBag OldProperties;
153 Перебор — for (const FPropertyBagPropertyDesc& LocalPropertyDesc : Properties.GetPropertyBagStruct()->GetPropertyDescs())
155   Вызывает check(LocalPropertyDesc.CachedProperty)
158   Объявляет — AudioPropertiesSheet::PropertyDescParentPair PropertyDescParentPair = FindClosestParentWithProperty(*LocalPropertyDesc.CachedProperty);
160   Если (PropertyDescParentPair.Value)
162     Объявляет — const FPropertyBagPropertyDesc* ParentPropertyDesc = PropertyDescParentPair.Key;
164     Если (ParentPropertyDesc)
166       Если (!AudioPropertySheetPrivate::SameType(LocalPropertyDesc, *ParentPropertyDesc))
168         Вызывает UE_LOGF(LogAudioProperties, Warning, "Parent type changed for property %ls, property type will be changed and value might be lost", *LocalPropertyDesc.CachedProperty->GetFName().ToString())
169         Вызывает NewDescs.Emplace(LocalPropertyDesc.CachedProperty->GetFName(), ParentPropertyDesc->ContainerTypes.GetFirstContainerType(), ParentPropertyDesc->ValueType, ParentPropertyDesc->ValueTypeObject.Get())
171         Если (PropertyAccessUtil::ArePropertiesCompatible(LocalPropertyDesc.CachedProperty, ParentPropertyDesc->CachedProperty))
174           Вызывает PropertiesToCopyValueFrom.Emplace(LocalPropertyDesc, OldProperties)
176         Иначе
179           Вызывает PropertiesToCopyValueFrom.Emplace(*ParentPropertyDesc, PropertyDescParentPair.Value->PropertiesSheet.Properties)
181         Переходит к следующей итерации — continue;
187   Вызывает NewDescs.Add(LocalPropertyDesc)
190 Вызывает OldProperties.MigrateToNewBagInstance(Properties)
193 Объявляет — const UPropertyBag* NewBag = UPropertyBag::GetOrCreateFromDescs(NewDescs);
194 Вызывает Properties.MigrateToNewBagStruct(NewBag)
197 Перебор — for (TPair<const FPropertyBagPropertyDesc&, const FInstancedPropertyBag&> PropertyToCopy : PropertiesToCopyValueFrom)
199   Объявляет — const void* SourceAddr = PropertyToCopy.Key.CachedProperty->ContainerPtrToValuePtr<void>(PropertyToCopy.Value.GetValue().GetMemory());
201   Объявляет — const FPropertyBagPropertyDesc* TargetPropertyDesc = NewBag->FindPropertyDescByName(PropertyToCopy.Key.CachedProperty->GetFName());
202   Объявляет — void* TargetAddr = TargetPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(Properties.GetMutableValue().GetMemory());
204   Вызывает PropertyAccessUtil::CopyCompletePropertyValue(PropertyToCopy.Key.CachedProperty, SourceAddr, TargetPropertyDesc->CachedProperty, TargetAddr)
```

<a id="sym-216554"></a>

## FAudioPropertiesSheet::OnPreSave

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 208 · function

```
void FAudioPropertiesSheet::OnPreSave(const FObjectPreSaveContext & SaveContext)
```

AST · строки 208–223

```
210 Вызывает ReconcileProperties()
212 Если (!SaveContext.IsCooking())
214   Завершает вызов без значения
217 Если (!SaveContext.GetTargetPlatform()->HasEditorOnlyData())
219   Завершает вызов без значения
222 Вызывает FlattenSheet()
```

<a id="sym-216555"></a>

## FAudioPropertiesSheet::FlattenSheet

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 225 · function

```
void FAudioPropertiesSheet::FlattenSheet()
```

AST · строки 225–256

```
227 Если (!Properties.GetPropertyBagStruct())
229   Завершает вызов без значения
232 Вызывает ReconcileProperties()
234 Объявляет — auto ParseLeafMostNonLocalProperties = [this, &LocalPropertyBag = Properties](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { if (this == &OwningSheet) { return; } if (!PropertyDesc.CachedProperty) { return; } LocalPropertyBag.AddProperty(PropertyDesc.CachedProperty->GetFName(), PropertyDesc.CachedProperty); const void* SourcePropertyAddr = PropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory()); LocalPropertyBag.SetValue(PropertyDesc.CachedProperty->GetFName(), PropertyDesc.CachedProperty, SourcePropertyAddr); };
253 Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*this, ParseLeafMostNonLocalProperties)
255 Записывает в Parent значение nullptr
```

<a id="sym-216556"></a>

## FAudioPropertiesSheet::FlattenSheet::__anon306dfe620102

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 235 · function

```
FAudioPropertiesSheet::FlattenSheet::__anon306dfe620102(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 235–251

```
234 Захват лямбды — [this, &LocalPropertyBag = Properties]
236 Если (this == &OwningSheet)
238   Завершает вызов без значения
241 Если (!PropertyDesc.CachedProperty)
243   Завершает вызов без значения
246 Вызывает LocalPropertyBag.AddProperty(PropertyDesc.CachedProperty->GetFName(), PropertyDesc.CachedProperty)
248 Объявляет — const void* SourcePropertyAddr = PropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory());
249 Вызывает LocalPropertyBag.SetValue(PropertyDesc.CachedProperty->GetFName(), PropertyDesc.CachedProperty, SourcePropertyAddr)
```

<a id="sym-216557"></a>

## UAudioPropertiesSheetAsset::UAudioPropertiesSheetAsset

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 258 · function

```
UAudioPropertiesSheetAsset::UAudioPropertiesSheetAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 258–266

```
259 Инициализирует — : Super(ObjectInitializer)
262 Если (!PropertiesParser && !PropertiesSheet.Parent)
264   Записывает в PropertiesParser значение ObjectInitializer.CreateDefaultSubobject<UAudioPropertiesParserNameMatch>(this, TEXT("DefaultPropertiesParser"))
```

<a id="sym-216558"></a>

## UAudioPropertiesSheetAsset::PreSave

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 270 · function

```
void UAudioPropertiesSheetAsset::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 270–275

```
272 Вызывает Super::PreSave(SaveContext)
274 Вызывает PropertiesSheet.OnPreSave(SaveContext)
```

<a id="sym-216559"></a>

## UAudioPropertiesSheetAsset::IsDataValid

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 277 · function

```
EDataValidationResult UAudioPropertiesSheetAsset::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 277–298

```
279 Вызывает Super::IsDataValid(Context)
281 Объявляет — FString AssetName;
282 Вызывает GetName(AssetName)
284 Вызывает UE_LOGF(LogAudioProperties, Log, "Validating Property Sheet %ls", *AssetName)
286 Если (PropertiesParser && !PropertiesParser->ValidatePropertiesOnAssetTree(*this))
288   Вызывает Context.AddWarning(LOCTEXT("Parser Validation failed", "Parser validation failed, check output log"))
290   Вызывает UE_LOGF(LogAudioProperties, Log, "Validating Property Sheet %ls - Validation failed", *AssetName)
292   Возвращает EDataValidationResult::Invalid
295 Вызывает UE_LOGF(LogAudioProperties, Log, "Validating Property Sheet %ls - Validation successfull", *AssetName)
297 Возвращает EDataValidationResult::Valid
```

<a id="sym-216560"></a>

## UAudioPropertiesSheetAsset::FitPropertiesForValidation

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 300 · function

```
void UAudioPropertiesSheetAsset::FitPropertiesForValidation()
```

AST с фрагментами · строки 300–312

```
302 Объявляет — TObjectPtr<const UAudioPropertiesParserBase> ParserToUse = FindClosestParserInInheritanceTree().Key;
304 Если (!ParserToUse)
306   Вызывает UE_LOGF(LogAudioProperties, Log, "Trying to validate data with null parser")
310 Вызывает ParserToUse->FitPropertiesOnAssetTree(*this)
```

<a id="sym-216561"></a>

## UAudioPropertiesSheetAsset::CopyToObjectProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 314 · function

```
bool UAudioPropertiesSheetAsset::CopyToObjectProperties(UObject * TargetObject) const
```

AST с фрагментами · строки 314–330

```
316 Объявляет — TObjectPtr<const UAudioPropertiesParserBase> ParserToUse = FindClosestParserInInheritanceTree().Key;
318 Если (!ParserToUse)
321   Объявляет — FString AssetName;
322   Вызывает GetName(AssetName)
324   Вызывает UE_LOGF(LogAudioProperties, Log, "Failed to inject data from property sheet %ls - could not find a valid parser", *AssetName)
325   Возвращает false
328 Возвращает ParserToUse->ParseProperties(TargetObject, PropertiesSheet)
```

<a id="sym-216562"></a>

## UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 332 · function

```
FDelegateHandle UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges(UObject * TargetObject)
```

AST · строки 332–340

```
334 Объявляет — auto OnPropertySheetChanged = [this, TargetObject](AudioPropertiesSheet::PostEditChangeType ChangeType) { this->CopyToObjectProperties(TargetObject); };
339 Возвращает OnPostEditChange.AddWeakLambda(TargetObject, OnPropertySheetChanged)
```

<a id="sym-216563"></a>

## UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges::__anon306dfe620202

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 335 · function

```
UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges::__anon306dfe620202(AudioPropertiesSheet::PostEditChangeType ChangeType)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this, TargetObject]
336 Вызывает this->CopyToObjectProperties(TargetObject)
```

<a id="sym-216564"></a>

## UAudioPropertiesSheetAsset::UnbindCopyFromPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 342 · function

```
void UAudioPropertiesSheetAsset::UnbindCopyFromPropertySheetChanges(UObject * ObjectToUnbind)
```

Передаёт управление OnPostEditChange.RemoveAll с аргументами ObjectToUnbind. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает OnPostEditChange.RemoveAll(ObjectToUnbind)
```

<a id="sym-216565"></a>

## UAudioPropertiesSheetAsset::PreEditChange

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 347 · function

```
void UAudioPropertiesSheetAsset::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 347–367

```
349 Вызывает Super::PreEditChange(PropertyAboutToChange)
351 Если (!PropertyAboutToChange)
353   Завершает вызов без значения
356 Если (PropertyAboutToChange->GetName() == GET_MEMBER_NAME_CHECKED(FAudioPropertiesSheet, Parent))
358   Объявляет — TObjectPtr<const UAudioPropertiesSheetAsset> ParentValue = nullptr;
359   Вызывает PropertyAboutToChange->GetValue_InContainer(&PropertiesSheet, &ParentValue)
361   Если (ParentValue)
363     Объявляет — UAudioPropertiesSheetAsset* ParentPtr = const_cast<UAudioPropertiesSheetAsset*>(ParentValue.Get());
364     Вызывает ParentPtr->OnPostEditChange.RemoveAll(this)
```

<a id="sym-216566"></a>

## UAudioPropertiesSheetAsset::PostEditChangeProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 369 · function

```
void UAudioPropertiesSheetAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 369–409

```
371 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
373 Объявляет — AudioPropertiesSheet::PostEditChangeType BroadcastChangeType = AudioPropertiesSheet::PostEditChangeType::Other;
375 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAudioPropertiesSheet, Parent))
377   Объявляет — TObjectPtr<const UAudioPropertiesSheetAsset> ParentValue = nullptr;
378   Объявляет — TObjectPtr<const UAudioPropertiesSheetAsset> AssetBeingChecked = this;
379   Вызывает PropertyChangedEvent.Property->GetValue_InContainer(&PropertiesSheet, &ParentValue)
381   Если (ParentValue)
383     Объявляет — UAudioPropertiesSheetAsset* ParentPtr = const_cast<UAudioPropertiesSheetAsset*>(ParentValue.Get());
384     Вызывает ParentPtr->OnPostEditChange.AddWeakLambda(this, [this](AudioPropertiesSheet::PostEditChangeType ChangeType) {this->OnParentPostEditChange(ChangeType); })
387   Цикл с условием — while (ParentValue)
389     Вызывает checkf(ParentValue != this, TEXT("Found asset %s while walking its parent chain at %s"), *this->GetName(), *AssetBeingChecked->GetName())
390     Записывает в AssetBeingChecked значение ParentValue
391     Записывает в ParentValue значение ParentValue->PropertiesSheet.Parent
394   Вызывает PropertiesSheet.ReconcileProperties()
395   Записывает в BroadcastChangeType значение AudioPropertiesSheet::PostEditChangeType::ParentChange
397 Иначе
397   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAudioPropertiesSheet, Properties))
399     Вызывает PropertiesSheet.ReconcileProperties()
400     Записывает в BroadcastChangeType значение AudioPropertiesSheet::PostEditChangeType::PropertyBag
403   Иначе
403     Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UAudioPropertiesSheetAsset, PropertiesParser))
405       Записывает в BroadcastChangeType значение AudioPropertiesSheet::PostEditChangeType::PropertiesParser
408 Вызывает OnPostEditChange.Broadcast(BroadcastChangeType)
```

<a id="sym-216567"></a>

## UAudioPropertiesSheetAsset::PostEditChangeProperty::__anon306dfe620302

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 384 · function

```
UAudioPropertiesSheetAsset::PostEditChangeProperty::__anon306dfe620302(AudioPropertiesSheet::PostEditChangeType ChangeType)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — [this]
384 Вызывает this->OnParentPostEditChange(ChangeType)
```

<a id="sym-216568"></a>

## UAudioPropertiesSheetAsset::PostLoad

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 411 · function

```
void UAudioPropertiesSheetAsset::PostLoad()
```

AST · строки 411–426

```
413 Вызывает Super::PostLoad()
415 Вызывает PropertiesSheet.ReconcileProperties()
417 Если (PropertiesSheet.Parent)
419   Объявляет — UAudioPropertiesSheetAsset* ParentPtr = const_cast<UAudioPropertiesSheetAsset*>(PropertiesSheet.Parent.Get());
420   Вызывает ParentPtr->OnPostEditChange.AddWeakLambda(this, [this](AudioPropertiesSheet::PostEditChangeType ChangeType) { this->OnParentPostEditChange(ChangeType); } )
```

<a id="sym-216569"></a>

## UAudioPropertiesSheetAsset::PostLoad::__anon306dfe620402

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 421 · function

```
UAudioPropertiesSheetAsset::PostLoad::__anon306dfe620402(AudioPropertiesSheet::PostEditChangeType ChangeType)
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [this]
422 Вызывает this->OnParentPostEditChange(ChangeType)
```

<a id="sym-216570"></a>

## UAudioPropertiesSheetAsset::OnParentPostEditChange

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 430 · function

```
void UAudioPropertiesSheetAsset::OnParentPostEditChange(const AudioPropertiesSheet::PostEditChangeType & ChangeType)
```

AST · строки 430–446

```
432 Выбор ветви — switch (ChangeType)
434   Ветка AudioPropertiesSheet::PostEditChangeType::PropertyBag
435   Ветка AudioPropertiesSheet::PostEditChangeType::ParentChange
436     Вызывает PropertiesSheet.ReconcileProperties()
437     Вызывает MarkPackageDirty()
438     Выходит из ближайшего цикла или switch — break;
439   Ветка AudioPropertiesSheet::PostEditChangeType::Other
440     Выходит из ближайшего цикла или switch — break;
441   Ветка default
442     Выходит из ближайшего цикла или switch — break;
445 Вызывает OnPostEditChange.Broadcast(ChangeType)
```

<a id="sym-216571"></a>

## UAudioPropertiesSheetAsset::FindClosestParserInInheritanceTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 448 · function

```
AudioPropertiesSheet::ParserParentPair UAudioPropertiesSheetAsset::FindClosestParserInInheritanceTree() const
```

AST · строки 448–468

```
450 Если (PropertiesParser)
452   Возвращает AudioPropertiesSheet::ParserParentPair(PropertiesParser, this)
455 Объявляет — TObjectPtr<const UAudioPropertiesParserBase> ClosestParser = nullptr;
456 Объявляет — const UAudioPropertiesSheetAsset* ParentToVisit = PropertiesSheet.Parent;
457 Объявляет — const UAudioPropertiesSheetAsset* OutParent = PropertiesSheet.Parent;
460 Цикл с условием — while (ParentToVisit && ClosestParser == nullptr)
462   Записывает в OutParent значение ParentToVisit
463   Записывает в ClosestParser значение ParentToVisit->PropertiesParser
464   Записывает в ParentToVisit значение ParentToVisit->PropertiesSheet.Parent
467 Возвращает AudioPropertiesSheet::ParserParentPair(ClosestParser, ClosestParser ? OutParent : nullptr)
```

<a id="sym-216572"></a>

## UAudioPropertiesSheetAsset::GetTargetedPropertyNames

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 470 · function

```
void UAudioPropertiesSheetAsset::GetTargetedPropertyNames(TObjectPtr<const UObject> TargetObject,TArray<FName> & OutProperties) const
```

AST · строки 470–519

```
472 Объявляет — TObjectPtr<const UAudioPropertiesParserBase> Parser = FindClosestParserInInheritanceTree().Key;
474 Если (!Parser)
476   Завершает вызов без значения
479 Объявляет — UE::AudioGameplay::FAudioPropertiesParsingData ParsingData;
480 Вызывает Parser->GenerateParsingData(TargetObject, PropertiesSheet, ParsingData)
482 Объявляет — auto OnLeafPropertyVisited = [OutPropertyNames = &OutProperties, Bindings = &ParsingData.SourceToTargetPropertyBindings](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { if (const FName* TargetPropertyName = Bindings->Find(PropertyDesc.Name)) { OutPropertyNames->Add(*TargetPropertyName); } };
490 Вызывает AudioPropertiesUtils::VisitLeafMostProperties(PropertiesSheet, OnLeafPropertyVisited)
492 Перебор — for(const UE::AudioGameplay::FAudioPropertiesParsingData& InstancedObjectParsingData : ParsingData.InstancedObjectsParsingData)
494   Если (InstancedObjectParsingData.SourceToTargetPropertyBindings.Num() > 0 || InstancedObjectParsingData.bCreateNewObjects)
496     Объявляет — UClass* InstancedObjectClass = InstancedObjectParsingData.TargetClass;
498     Если (!InstancedObjectClass)
500       Переходит к следующей итерации — continue;
503     Цикл — for (TFieldIterator<FProperty> PropIt(TargetObject->GetClass()); PropIt; ++PropIt)
505       Объявляет — const FProperty* Property = *PropIt;
507       Если (!ensureAlwaysMsgf(Property, TEXT("Fsound a null property from a field iterator")))
509         Переходит к следующей итерации — continue;
512       Если (AudioPropertySheetPrivate::IsRelevantInstancedObjectProperty(Property, InstancedObjectParsingData))
514         Вызывает OutProperties.Add(Property->GetFName())
```

<a id="sym-216573"></a>

## UAudioPropertiesSheetAsset::GetTargetedPropertyNames::__anon306dfe620502

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesSheet.cpp, строка 483 · function

```
UAudioPropertiesSheetAsset::GetTargetedPropertyNames::__anon306dfe620502(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 483–488

```
482 Захват лямбды — [OutPropertyNames = &OutProperties, Bindings = &ParsingData.SourceToTargetPropertyBindings]
484 Если (const FName* TargetPropertyName = Bindings->Find(PropertyDesc.Name))
486   Вызывает OutPropertyNames->Add(*TargetPropertyName)
```

<a id="sym-216574"></a>

## AudioPropertiesUtils::IsSheetInInheritanceTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesUtils.cpp, строка 9 · function

```
bool AudioPropertiesUtils::IsSheetInInheritanceTree(const UAudioPropertiesSheetAsset & InLeafSheet,const TObjectPtr<const UAudioPropertiesSheetAsset> InSheetToFind)
```

AST с фрагментами · строки 9–26

```
11 Вызывает check(InSheetToFind)
13 Объявляет — TObjectPtr<const UAudioPropertiesSheetAsset> ParentValue = InLeafSheet.PropertiesSheet.Parent;
15 Цикл с условием — while (ParentValue)
17   Если (ParentValue == InSheetToFind)
19     Возвращает true
22   Записывает в ParentValue значение ParentValue->PropertiesSheet.Parent
25 Возвращает false
```

<a id="sym-216575"></a>

## AudioPropertiesUtils::GetAudioPropertiesSheetAssetReferencers

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesUtils.cpp, строка 28 · function

```
void AudioPropertiesUtils::GetAudioPropertiesSheetAssetReferencers(const UAudioPropertiesSheetAsset & InAsset,TArray<FAssetData> & OutReferencersData,const UClass * ClassFilter)
```

AST · строки 28–44

```
30 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
31 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
32 Объявляет — TArray<FAssetIdentifier> AssetDependencies;
33 Объявляет — FARFilter AssetRegistryFilter;
35 Если (ClassFilter)
37   Объявляет — FTopLevelAssetPath ClassPathName = ClassFilter->GetClassPathName();
38   Вызывает AssetRegistryFilter.ClassPaths.Add(ClassPathName)
42 Вызывает AssetRegistry.GetReferencers(InAsset.GetPackage()->GetFName(), AssetRegistryFilter.PackageNames)
43 Вызывает AssetRegistry.GetAssets(AssetRegistryFilter, OutReferencersData)
```

<a id="sym-216576"></a>

## AudioPropertiesUtils::VisitAudioPropertiesSheetAssetReferencers

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesUtils.cpp, строка 46 · function

```
void AudioPropertiesUtils::VisitAudioPropertiesSheetAssetReferencers(const UAudioPropertiesSheetAsset & InAsset,TFunctionRef<void (FAssetData &)> OnAssetVisited,const UClass * ClassFilter)
```

AST · строки 46–55

```
48 Объявляет — TArray<FAssetData> ReferencersData;
49 Вызывает GetAudioPropertiesSheetAssetReferencers(InAsset, ReferencersData, ClassFilter)
51 Перебор — for (FAssetData& AssetData : ReferencersData)
53   Вызывает OnAssetVisited(AssetData)
```

<a id="sym-216577"></a>

## AudioPropertiesUtils::VisitLeafMostProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesUtils.cpp, строка 57 · function

```
void AudioPropertiesUtils::VisitLeafMostProperties(const UAudioPropertiesSheetAsset & InSheetAsset,TFunction<void (const FPropertyBagPropertyDesc &,const FAudioPropertiesSheet &)> OnPropertyVisited)
```

Передаёт управление VisitLeafMostProperties с аргументами InSheetAsset.PropertiesSheet, OnPropertyVisited. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает VisitLeafMostProperties(InSheetAsset.PropertiesSheet, OnPropertyVisited)
```

<a id="sym-216578"></a>

## AudioPropertiesUtils::VisitLeafMostProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Private/AudioPropertiesUtils.cpp, строка 62 · function

```
void AudioPropertiesUtils::VisitLeafMostProperties(const FAudioPropertiesSheet & InSheetAsset,TFunction<void (const FPropertyBagPropertyDesc &,const FAudioPropertiesSheet &)> OnPropertyVisited)
```

AST · строки 62–87

```
64 Объявляет — const FAudioPropertiesSheet* LeafSheet = &InSheetAsset;
65 Объявляет — const FAudioPropertiesSheet* SourceSheet = &InSheetAsset;
67 Цикл с условием — while (SourceSheet != nullptr)
69   Объявляет — const FInstancedPropertyBag& SheetProperties = SourceSheet->Properties;
71   Если (const UPropertyBag* BagStruct = SheetProperties.GetPropertyBagStruct())
73     Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : BagStruct->GetPropertyDescs())
75       Объявляет — const bool bSkipOverridenProperty = SourceSheet != &InSheetAsset && LeafSheet->IsPropertyOverridden(*PropertyDesc.CachedProperty);
77       Если (!bSkipOverridenProperty)
79         Вызывает OnPropertyVisited(PropertyDesc, *SourceSheet)
85   Записывает в SourceSheet значение SourceSheet->Parent ? &SourceSheet->Parent->PropertiesSheet : nullptr
85   Операция — ;
```

<a id="sym-216579"></a>

## UAudioPropertiesBindings::UAudioPropertiesBindings

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesBindings.h, строка 14 · prototype

```
UAudioPropertiesBindings::UAudioPropertiesBindings()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216580"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioProperties,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216581"></a>

## FAudioPropertiesModule::StartupModule

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesModule.h, строка 10 · prototype

```
void FAudioPropertiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216518)

<a id="sym-216582"></a>

## FAudioPropertiesModule::ShutdownModule

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesModule.h, строка 11 · prototype

```
void FAudioPropertiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216519)

<a id="sym-216583"></a>

## UAudioPropertiesParserBase::GenerateParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBase.h, строка 50 · function

```
bool UAudioPropertiesParserBase::GenerateParsingData(TObjectPtr<const UObject> TargetObject,const FAudioPropertiesSheet & SourceSheet,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-216584"></a>

## UAudioPropertiesParserBase::ParseProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBase.h, строка 51 · function

```
bool UAudioPropertiesParserBase::ParseProperties(TObjectPtr<UObject> TargetObject,const FAudioPropertiesSheet & PropertiesToParse) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-216585"></a>

## UAudioPropertiesParserBase::ValidatePropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBase.h, строка 54 · function

```
bool UAudioPropertiesParserBase::ValidatePropertiesOnAssetTree(const UAudioPropertiesSheetAsset & InSheetAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-216586"></a>

## UAudioPropertiesParserBase::FitPropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBase.h, строка 55 · function

```
void UAudioPropertiesParserBase::FitPropertiesOnAssetTree(UAudioPropertiesSheetAsset & InSheetAsset) const
```

AST · строки 55–55

```
55 Завершает вызов без значения
```

<a id="sym-216587"></a>

## UAudioPropertiesParserBindings::GenerateParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBindings.h, строка 31 · prototype

```
bool UAudioPropertiesParserBindings::GenerateParsingData(TObjectPtr<const UObject> TargetObject,const FAudioPropertiesSheet & SourceSheet,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216540)

<a id="sym-216588"></a>

## UAudioPropertiesParserBindings::ParseProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBindings.h, строка 32 · prototype

```
bool UAudioPropertiesParserBindings::ParseProperties(TObjectPtr<UObject> TargetObject,const FAudioPropertiesSheet & PropertiesToParse) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216541)

<a id="sym-216589"></a>

## UAudioPropertiesParserBindings::GenerateParsingDataFromTargetClass

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserBindings.h, строка 37 · prototype

```
bool UAudioPropertiesParserBindings::GenerateParsingDataFromTargetClass(UClass * TargetClass,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216542)

<a id="sym-216590"></a>

## UAudioPropertiesParserNameMatch::GenerateParsingData

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserNameMatch.h, строка 23 · prototype

```
bool UAudioPropertiesParserNameMatch::GenerateParsingData(TObjectPtr<const UObject> TargetObject,const FAudioPropertiesSheet & SourceSheet,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216543)

<a id="sym-216591"></a>

## UAudioPropertiesParserNameMatch::ParseProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserNameMatch.h, строка 24 · prototype

```
bool UAudioPropertiesParserNameMatch::ParseProperties(TObjectPtr<UObject> TargetObject,const FAudioPropertiesSheet & PropertiesToParse) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216544)

<a id="sym-216592"></a>

## UAudioPropertiesParserNameMatch::ValidatePropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserNameMatch.h, строка 30 · prototype

```
bool UAudioPropertiesParserNameMatch::ValidatePropertiesOnAssetTree(const UAudioPropertiesSheetAsset & InSheetAsset) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216546)

<a id="sym-216593"></a>

## UAudioPropertiesParserNameMatch::FitPropertiesOnAssetTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserNameMatch.h, строка 31 · prototype

```
void UAudioPropertiesParserNameMatch::FitPropertiesOnAssetTree(UAudioPropertiesSheetAsset & InSheetAsset) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216545)

<a id="sym-216594"></a>

## UAudioPropertiesParserNameMatch::GenerateParsingDataFromTargetClass

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesParserNameMatch.h, строка 40 · prototype

```
bool UAudioPropertiesParserNameMatch::GenerateParsingDataFromTargetClass(UClass * TargetClass,UE::AudioGameplay::FAudioPropertiesParsingData & InOutData) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216547)

<a id="sym-216595"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioPropertySheetPostEditChange,AudioPropertiesSheet::PostEditChangeType)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPropertySheetPostEditChange,AudioPropertiesSheet::PostEditChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-216596"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioPropertyOverride,const FProperty &,bool)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioPropertyOverride,const FProperty &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-216597"></a>

## FAudioPropertiesSheet::UpdatePropertyOverride

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 49 · prototype

```
UE_API bool FAudioPropertiesSheet::UpdatePropertyOverride(const FProperty & InProperty,bool bMarkAsOverridden)
```

[Разбор связанной реализации](symbols-0217.md#sym-216550)

<a id="sym-216598"></a>

## FAudioPropertiesSheet::IsPropertyOverridden

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 51 · prototype

```
UE_API bool FAudioPropertiesSheet::IsPropertyOverridden(const FProperty & InProperty) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216551)

<a id="sym-216599"></a>

## FAudioPropertiesSheet::ReconcileProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 53 · prototype

```
UE_API void FAudioPropertiesSheet::ReconcileProperties()
```

[Разбор связанной реализации](symbols-0217.md#sym-216553)

<a id="sym-216600"></a>

## FAudioPropertiesSheet::OnPreSave

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 55 · prototype

```
UE_API void FAudioPropertiesSheet::OnPreSave(const FObjectPreSaveContext & SaveContext)
```

[Разбор связанной реализации](symbols-0217.md#sym-216554)

<a id="sym-216601"></a>

## FAudioPropertiesSheet::FindClosestParentWithProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 57 · prototype

```
UE_API AudioPropertiesSheet::PropertyDescParentPair FAudioPropertiesSheet::FindClosestParentWithProperty(const FProperty & InProperty) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216552)

<a id="sym-216602"></a>

## FAudioPropertiesSheet::FlattenSheet

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 63 · prototype

```
UE_API void FAudioPropertiesSheet::FlattenSheet()
```

[Разбор связанной реализации](symbols-0217.md#sym-216555)

<a id="sym-216603"></a>

## UAudioPropertiesSheetAsset::UAudioPropertiesSheetAsset

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 73 · prototype

```
UE_API UAudioPropertiesSheetAsset::UAudioPropertiesSheetAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0217.md#sym-216557)

<a id="sym-216604"></a>

## UAudioPropertiesSheetAsset::FitPropertiesForValidation

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 87 · prototype

```
UE_API void UAudioPropertiesSheetAsset::FitPropertiesForValidation()
```

[Разбор связанной реализации](symbols-0217.md#sym-216560)

Комментарий исходника

```
Calling this method will apply the parser validation rules to the sheet
NOTE will dirty this asset and all the parents where property changes are applied
```

<a id="sym-216605"></a>

## UAudioPropertiesSheetAsset::CopyToObjectProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 89 · prototype

```
UE_API bool UAudioPropertiesSheetAsset::CopyToObjectProperties(UObject * TargetObject) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216561)

<a id="sym-216606"></a>

## UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 91 · prototype

```
UE_API FDelegateHandle UAudioPropertiesSheetAsset::BindPropertiesCopyToSheetChanges(UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0217.md#sym-216562)

<a id="sym-216607"></a>

## UAudioPropertiesSheetAsset::UnbindCopyFromPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 92 · prototype

```
UE_API void UAudioPropertiesSheetAsset::UnbindCopyFromPropertySheetChanges(UObject * ObjectToUnbind)
```

[Разбор связанной реализации](symbols-0217.md#sym-216564)

<a id="sym-216608"></a>

## UAudioPropertiesSheetAsset::PreEditChange

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 94 · prototype

```
UE_API void UAudioPropertiesSheetAsset::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0217.md#sym-216565)

<a id="sym-216609"></a>

## UAudioPropertiesSheetAsset::PostEditChangeProperty

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 95 · prototype

```
UE_API void UAudioPropertiesSheetAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0217.md#sym-216566)

<a id="sym-216610"></a>

## UAudioPropertiesSheetAsset::PostLoad

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 98 · prototype

```
UE_API void UAudioPropertiesSheetAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0217.md#sym-216568)

<a id="sym-216611"></a>

## UAudioPropertiesSheetAsset::IsDataValid

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 100 · prototype

```
UE_API EDataValidationResult UAudioPropertiesSheetAsset::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216559)

<a id="sym-216612"></a>

## UAudioPropertiesSheetAsset::FindClosestParserInInheritanceTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 102 · prototype

```
UE_API AudioPropertiesSheet::ParserParentPair UAudioPropertiesSheetAsset::FindClosestParserInInheritanceTree() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216571)

<a id="sym-216613"></a>

## UAudioPropertiesSheetAsset::GetTargetedPropertyNames

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 104 · prototype

```
UE_API void UAudioPropertiesSheetAsset::GetTargetedPropertyNames(TObjectPtr<const UObject> TargetObject,TArray<FName> & OutProperties) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216572)

<a id="sym-216614"></a>

## UAudioPropertiesSheetAsset::OnParentPostEditChange

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 106 · prototype

```
UE_API void UAudioPropertiesSheetAsset::OnParentPostEditChange(const AudioPropertiesSheet::PostEditChangeType & ChangeType)
```

[Разбор связанной реализации](symbols-0217.md#sym-216570)

<a id="sym-216615"></a>

## UAudioPropertiesSheetAsset::PreSave

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesSheet.h, строка 109 · prototype

```
UE_API void UAudioPropertiesSheetAsset::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0217.md#sym-216558)

<a id="sym-216616"></a>

## AudioPropertiesUtils::IsSheetInInheritanceTree

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesUtils.h, строка 15 · prototype

```
bool AudioPropertiesUtils::IsSheetInInheritanceTree(const UAudioPropertiesSheetAsset & InLeafSheet,const TObjectPtr<const UAudioPropertiesSheetAsset> InSheetToFind)
```

[Разбор связанной реализации](symbols-0217.md#sym-216574)

<a id="sym-216617"></a>

## AudioPropertiesUtils::GetAudioPropertiesSheetAssetReferencers

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesUtils.h, строка 16 · prototype

```
void AudioPropertiesUtils::GetAudioPropertiesSheetAssetReferencers(const UAudioPropertiesSheetAsset & InAsset,TArray<FAssetData> & OutReferencersData,const UClass * ClassFilter=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216575)

<a id="sym-216618"></a>

## AudioPropertiesUtils::VisitAudioPropertiesSheetAssetReferencers

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesUtils.h, строка 17 · prototype

```
void AudioPropertiesUtils::VisitAudioPropertiesSheetAssetReferencers(const UAudioPropertiesSheetAsset & InAsset,TFunctionRef<void (FAssetData &)> OnAssetVisited,const UClass * ClassFilter=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216576)

<a id="sym-216619"></a>

## AudioPropertiesUtils::VisitLeafMostProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesUtils.h, строка 18 · prototype

```
void AudioPropertiesUtils::VisitLeafMostProperties(const UAudioPropertiesSheetAsset & InSheetAsset,TFunction<void (const FPropertyBagPropertyDesc &,const FAudioPropertiesSheet &)> OnPropertyVisited)
```

[Разбор связанной реализации](symbols-0217.md#sym-216577)

<a id="sym-216620"></a>

## AudioPropertiesUtils::VisitLeafMostProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/Public/AudioPropertiesUtils.h, строка 19 · prototype

```
void AudioPropertiesUtils::VisitLeafMostProperties(const FAudioPropertiesSheet & InSheetAsset,TFunction<void (const FPropertyBagPropertyDesc &,const FAudioPropertiesSheet &)> OnPropertyVisited)
```

[Разбор связанной реализации](symbols-0217.md#sym-216578)

<a id="sym-216621"></a>

## UAssetDefinition_AudioPropertiesBindings::GetAssetCategories

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesBindings.cpp, строка 7 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioPropertiesBindings::GetAssetCategories() const
```

AST · строки 7–16

```
9 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetAudioPropertiesBindingSubMenu", "Advanced"), FCategoryPath(LOCTEXT("AssetAudioPropertiesBindingSubMenuSection", "Properties"), ECategoryMenuType::Section)) };
15 Возвращает Categories
```

<a id="sym-216622"></a>

## UAssetDefinition_AudioPropertiesBindings::GetAssetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesBindings.h, строка 18 · function

```
FText UAssetDefinition_AudioPropertiesBindings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AudioPropertiesBindings", "Audio Properties Bindings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AudioPropertiesBindings", "Audio Properties Bindings")
```

<a id="sym-216623"></a>

## UAssetDefinition_AudioPropertiesBindings::GetAssetColor

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesBindings.h, строка 19 · function

```
FLinearColor UAssetDefinition_AudioPropertiesBindings::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами AudioPropertiesEditorModule::AssetColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FLinearColor(AudioPropertiesEditorModule::AssetColor)
```

<a id="sym-216624"></a>

## UAssetDefinition_AudioPropertiesBindings::GetAssetClass

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesBindings.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioPropertiesBindings::GetAssetClass() const
```

Возвращает результат UAudioPropertiesBindings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UAudioPropertiesBindings::StaticClass()
```

<a id="sym-216625"></a>

## UAssetDefinition_AudioPropertiesBindings::GetAssetCategories

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesBindings.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioPropertiesBindings::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216621)

<a id="sym-216626"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::GetAssetCategories

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesSheetAsset.cpp, строка 12 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioPropertiesSheetAsset::GetAssetCategories() const
```

AST · строки 12–21

```
14 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetAudioPropertiesSheetSubMenu", "Advanced"), FCategoryPath(LOCTEXT("AssetAudioPropertiesSheetSubMenuSection", "Properties"), ECategoryMenuType::Section)) };
20 Возвращает Categories
```

<a id="sym-216627"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::OpenAssets

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesSheetAsset.cpp, строка 23 · function

```
EAssetCommandResult UAssetDefinition_AudioPropertiesSheetAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 23–31

```
25 Перебор — for (UAudioPropertiesSheetAsset* PropertySheetAsset : OpenArgs.LoadObjects<UAudioPropertiesSheetAsset>())
27   Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, PropertySheetAsset)
30 Возвращает EAssetCommandResult::Handled
```

<a id="sym-216628"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::FindContextMenuSection

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesSheetAsset.cpp, строка 33 · function

```
FToolMenuSection * UAssetDefinition_AudioPropertiesSheetAsset::FindContextMenuSection(FName SectionName) const
```

AST · строки 33–46

```
35 Объявляет — TArray<FToolMenuSection*> Sections = RebuildContextMenuSections();
37 Перебор — for (FToolMenuSection* Section : Sections)
39   Если (Section->Name == SectionName)
41     Возвращает Section
45 Возвращает nullptr
```

<a id="sym-216629"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::RebuildContextMenuSections

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AssetDefinition_AudioPropertiesSheetAsset.cpp, строка 48 · function

```
TArray<FToolMenuSection * > UAssetDefinition_AudioPropertiesSheetAsset::RebuildContextMenuSections() const
```

AST · строки 48–61

```
50 Объявляет — TArray<FToolMenuSection*> Sections;
52 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(GetAssetClass());
53 Вызывает check(Menu)
55 Объявляет — FToolMenuSection& SoundSection = Menu->FindOrAddSection("Builder");
56 Записывает в SoundSection.Label значение LOCTEXT("AudioPropertiesSheetAssetActions_Label", "Builder")
58 Вызывает Sections.Add(&SoundSection)
60 Возвращает Sections
```

<a id="sym-216630"></a>

## UAudioPropertiesBindingsFactory::UAudioPropertiesBindingsFactory

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesBindingsFactory.cpp, строка 9 · function

```
UAudioPropertiesBindingsFactory::UAudioPropertiesBindingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–16

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UAudioPropertiesBindings::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditorImport значение false
15 Записывает в bEditAfterNew значение true
```

<a id="sym-216631"></a>

## UAudioPropertiesBindingsFactory::FactoryCreateNew

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesBindingsFactory.cpp, строка 19 · function

```
UObject * UAudioPropertiesBindingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–22

```
21 Возвращает NewObject<UAudioPropertiesBindings>(InParent, Name, Flags)
```

<a id="sym-216632"></a>

## FAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 18 · function

```
void FAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

AST · строки 18–29

```
20 Если (!PropertySheetPropertyHandle->IsValidHandle())
22   Завершает вызов без значения
25 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
26 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
28 Вызывает CreateOverriddenPropertiesWidgets(DetailBuilder, ObjectsBeingCustomized, PropertySheetPropertyHandle)
```

<a id="sym-216633"></a>

## FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 31 · function

```
void FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets(IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

AST с фрагментами · строки 31–134

```
33 Перебор — for (TWeakObjectPtr<UObject>& WeakObjectBeingCustomized : ObjectsBeingCustomized)
35   Объявляет — TObjectPtr<UObject> ObjectBeingCustomized = WeakObjectBeingCustomized.Get();
37   Если (!ObjectBeingCustomized || !ObjectBeingCustomized->IsValidLowLevel())
39     Переходит к следующей итерации — continue;
42   Объявляет — const UAudioPropertiesSheetAsset* SheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(AudioPropertiesDetailsInjectorUtils::GetUObjectFromPtrPropertyHandle(PropertySheetPropertyHandle, ObjectBeingCustomized));
44   Если (!SheetAssetPtr || !SheetAssetPtr->IsValidLowLevel())
46     Переходит к следующей итерации — continue;
49   Объявляет — TArray<FName> TargetedPropertyNames;
51   Вызывает SheetAssetPtr->GetTargetedPropertyNames(ObjectBeingCustomized, TargetedPropertyNames)
54   Перебор — for (const FName& TargetPropertyName : TargetedPropertyNames)
56     Объявляет — TSharedRef<IPropertyHandle> OverriddenPropertyHandle = DetailBuilder.GetProperty(TargetPropertyName);
58     Если (!OverriddenPropertyHandle->IsValidHandle())
61       Объявляет — UClass* ObjectClass = ObjectBeingCustomized->GetClass();
62       Цикл — for (UClass* Class = ObjectClass; Class != nullptr; Class = Class->GetSuperClass())
64         Записывает в OverriddenPropertyHandle значение DetailBuilder.GetProperty(TargetPropertyName, Class)
65         Если (OverriddenPropertyHandle->IsValidHandle())
67           Выходит из ближайшего цикла или switch — break;
71       Если (!OverriddenPropertyHandle->IsValidHandle())
73         Переходит к следующей итерации — continue;
77     Объявляет — IDetailPropertyRow* OverriddenPropertyRow = DetailBuilder.EditDefaultProperty(OverriddenPropertyHandle);
78     Вызывает check(OverriddenPropertyRow)
80     Если (OverriddenPropertyHandle->AsArray().IsValid())
82       Объявляет — const FName DetailCategory = OverriddenPropertyHandle->GetDefaultCategoryName();
83       Объявляет — TSharedRef<FAudioPropertiesDetailArrayBuilder> OverriddenArrayDetails = MakeShared<FAudioPropertiesDetailArrayBuilder>(OverriddenPropertyHandle, PropertySheetPropertyHandle, ObjectBeingCustomized);
84       Вызывает DetailBuilder.EditCategory(DetailCategory).AddCustomBuilder(OverriddenArrayDetails)
86     Иначе
86       Если (OverriddenPropertyHandle->AsSet().IsValid())
88         Объявляет — const FName DetailCategory = OverriddenPropertyHandle->GetDefaultCategoryName();
89         Объявляет — TSharedRef<FAudioPropertiesDetailSetBuilder> OverriddenSetDetails = MakeShared<FAudioPropertiesDetailSetBuilder>(OverriddenPropertyHandle, PropertySheetPropertyHandle, ObjectBeingCustomized);
90         Вызывает DetailBuilder.EditCategory(DetailCategory).AddCustomBuilder(OverriddenSetDetails)
92       Иначе
94         Объявляет — uint32 NumChildren = 0;
95         Вызывает OverriddenPropertyHandle->GetNumChildren(NumChildren)
97         Если (NumChildren > 0)
99           Объявляет — const FName DetailCategory = OverriddenPropertyHandle->GetDefaultCategoryName();
100           Объявляет — TSharedRef<FAudioPropertiesDetailNestedNodesBuilder> OverriddenDetails = MakeShared<FAudioPropertiesDetailNestedNodesBuilder>(OverriddenPropertyHandle, PropertySheetPropertyHandle, ObjectBeingCustomized);
101           Вызывает DetailBuilder.EditCategory(DetailCategory).AddCustomBuilder(OverriddenDetails)
103         Иначе
105           Объявляет — TSharedPtr<SWidget> NameWidget;
106           Объявляет — TSharedPtr<SWidget> ValueWidget;
107           Объявляет — FDetailWidgetRow PropertyRow;
108           Вызывает OverriddenPropertyRow->GetDefaultWidgets(NameWidget, ValueWidget, PropertyRow)
110           Операция — OverriddenPropertyRow->CustomWidget(true) .NameContent() [ AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget(OverriddenPropertyHandle, PropertySheetPropertyHandle, ObjectsBeingCustomized) ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([OverriddenPropertyHandle, ObjectBeingCustomized]() { return !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(ObjectBeingCustomized, OverriddenPropertyHandle); }) + SHorizontalBox::Slot() [ ValueWidget.ToSharedRef() ] ]
128           Объявляет — TAttribute<bool> ResetToDefaultEnabled = TAttribute<bool>::CreateLambda([OverriddenPropertyHandle, ObjectBeingCustomized](){ return !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(ObjectBeingCustomized, OverriddenPropertyHandle);;});
129           Вызывает OverriddenPropertyRow->OverrideResetToDefault(FResetToDefaultOverride::Create(ResetToDefaultEnabled))
```

<a id="sym-216634"></a>

## FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets::__anonc99f90540102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 119 · function

```
FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets::__anonc99f90540102()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [OverriddenPropertyHandle, ObjectBeingCustomized]
120 Возвращает !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(ObjectBeingCustomized, OverriddenPropertyHandle)
```

<a id="sym-216635"></a>

## FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets::__anonc99f90540202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 128 · function

```
FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets::__anonc99f90540202()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [OverriddenPropertyHandle, ObjectBeingCustomized]
128 Возвращает !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(ObjectBeingCustomized, OverriddenPropertyHandle)
128 Операция — ;
```

<a id="sym-216636"></a>

## FAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 136 · function

```
void FAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

AST · строки 136–151

```
138 Если (!PropertySheetPropertyHandle->IsValidHandle())
140   Завершает вызов без значения
143 Объявляет — TSharedRef<IPropertyUtilities> PropertyUtils = DetailBuilder.GetPropertyUtilities();
145 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
146 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
148 Вызывает BindDetailsRefreshToPropertySheetSwaps(DetailBuilder, ObjectsBeingCustomized, PropertySheetPropertyHandle)
149 Вызывает BindDetailsRefreshToPropertySheetChanges(DetailBuilder, ObjectsBeingCustomized, PropertySheetPropertyHandle)
```

<a id="sym-216637"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 153 · function

```
void FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps(const IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

AST · строки 153–178

```
155 Объявляет — TSharedRef<IPropertyUtilities> PropertyUtils = DetailBuilder.GetPropertyUtilities();
157 Объявляет — auto OnMatrixPropertySheetChanged = [PropertyUtils, PropertySheetPropertyHandle, ObjectsBeingCustomized](UObject* ObjectBeingModified, FPropertyChangedEvent& PropertyChangedEvent) { if(!PropertyChangedEvent.Property) { return; } if (!ObjectsBeingCustomized.Contains(ObjectBeingModified)) { return; } if (PropertyChangedEvent.Property == PropertySheetPropertyHandle->GetProperty()) { PropertyUtils->ForceRefresh(); } };
176 Объявляет — FDelegateHandle Handle = FCoreUObjectDelegates::OnObjectPropertyChanged.AddLambda(OnMatrixPropertySheetChanged);
177 Вызывает OnTargetObjectPropertyChangeDelegateHandles.Add(Handle)
```

<a id="sym-216638"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps::__anonc99f90540302

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 157 · function

```
FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps::__anonc99f90540302(UObject* ObjectBeingModified, FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 157–173

```
157 Захват лямбды — [PropertyUtils, PropertySheetPropertyHandle, ObjectsBeingCustomized]
159 Если (!PropertyChangedEvent.Property)
161   Завершает вызов без значения
164 Если (!ObjectsBeingCustomized.Contains(ObjectBeingModified))
166   Завершает вызов без значения
169 Если (PropertyChangedEvent.Property == PropertySheetPropertyHandle->GetProperty())
171   Вызывает PropertyUtils->ForceRefresh()
```

<a id="sym-216639"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 180 · function

```
void FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges(IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

AST · строки 180–226

```
182 Перебор — for (TWeakObjectPtr<UObject>& WeakObjectBeingCustomized : ObjectsBeingCustomized)
184   Объявляет — TObjectPtr<UObject> ObjectBeingCustomized = WeakObjectBeingCustomized.Get();
186   Если (!ObjectBeingCustomized || !ObjectBeingCustomized->IsValidLowLevel())
188     Переходит к следующей итерации — continue;
191   Объявляет — const UAudioPropertiesSheetAsset* SheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(AudioPropertiesDetailsInjectorUtils::GetUObjectFromPtrPropertyHandle(PropertySheetPropertyHandle, ObjectBeingCustomized));
193   Если (!SheetAssetPtr || !SheetAssetPtr->IsValidLowLevel())
195     Переходит к следующей итерации — continue;
198   Объявляет — UAudioPropertiesSheetAsset* NonConstPtrForBinding = const_cast<UAudioPropertiesSheetAsset*>(SheetAssetPtr);
200   Объявляет — auto OnPropertiesSheetPostEditChange = [DetailsView = DetailBuilder.GetDetailsViewSharedPtr().ToWeakPtr()](AudioPropertiesSheet::PostEditChangeType InChangeType) { switch (InChangeType) { case AudioPropertiesSheet::PostEditChangeType::PropertyBag: case AudioPropertiesSheet::PostEditChangeType::ParentChange: case AudioPropertiesSheet::PostEditChangeType::PropertiesParser: if (TSharedPtr<IDetailsView> DetailsViewPinned = DetailsView.Pin()) { if (DetailsViewPinned->IsParentValid()) { DetailsViewPinned->ForceRefresh(); } } break; case AudioPropertiesSheet::PostEditChangeType::Other: break; default: break; } };
222   Объявляет — FDelegateHandle PostEditDelegateBinding = NonConstPtrForBinding->OnPostEditChange.AddLambda(OnPropertiesSheetPostEditChange);
224   Вызывает InjectedPropertiesBindings.Add(NonConstPtrForBinding, PostEditDelegateBinding)
```

<a id="sym-216640"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges::__anonc99f90540402

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 201 · function

```
FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges::__anonc99f90540402(AudioPropertiesSheet::PostEditChangeType InChangeType)
```

Лямбда AST · строки 201–220

```
200 Захват лямбды — [DetailsView = DetailBuilder.GetDetailsViewSharedPtr().ToWeakPtr()]
202 Выбор ветви — switch (InChangeType)
204   Ветка AudioPropertiesSheet::PostEditChangeType::PropertyBag
205   Ветка AudioPropertiesSheet::PostEditChangeType::ParentChange
206   Ветка AudioPropertiesSheet::PostEditChangeType::PropertiesParser
207     Если (TSharedPtr<IDetailsView> DetailsViewPinned = DetailsView.Pin())
209       Если (DetailsViewPinned->IsParentValid())
211         Вызывает DetailsViewPinned->ForceRefresh()
214     Выходит из ближайшего цикла или switch — break;
215   Ветка AudioPropertiesSheet::PostEditChangeType::Other
216     Выходит из ближайшего цикла или switch — break;
217   Ветка default
218     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-216641"></a>

## FAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjector.cpp, строка 228 · function

```
void FAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges()
```

AST · строки 228–247

```
230 Перебор — for(const FDelegateHandle& Handle : OnTargetObjectPropertyChangeDelegateHandles)
232   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(Handle)
235 Вызывает OnTargetObjectPropertyChangeDelegateHandles.Empty()
237 Перебор — for (TPair<FObjectKey, FDelegateHandle>& PropertyBinding : InjectedPropertiesBindings)
239   Если (UObject* BoundObj = PropertyBinding.Key.ResolveObjectPtr())
241     Если (UAudioPropertiesSheetAsset* SheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(BoundObj))
243       Вызывает SheetAssetPtr->OnPostEditChange.Remove(PropertyBinding.Value)
```

<a id="sym-216642"></a>

## AudioPropertiesDetailsInjectorUtils::GetUObjectFromPtrPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 20 · function

```
const UObject * AudioPropertiesDetailsInjectorUtils::GetUObjectFromPtrPropertyHandle(const TSharedPtr<IPropertyHandle> InPropertyHandle,const UObject * PropertyOwner)
```

AST с фрагментами · строки 20–44

```
22 Вызывает check(InPropertyHandle)
23 Фрагмент с неоднозначным синтаксисом — check(PropertyOwner) const
25 Объявляет — FProperty* TargetProperty = InPropertyHandle->GetProperty();
27 Если (!ensure(TargetProperty))
29   Возвращает nullptr
32 Объявляет — const FName& PropertyName = TargetProperty->GetFName();
33 Объявляет — FProperty* PropertyPtr = PropertyOwner->GetClass()->FindPropertyByName(PropertyName);
35 Если (PropertyPtr)
37   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyPtr))
39     Возвращает ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(PropertyOwner))
43 Возвращает nullptr
```

<a id="sym-216643"></a>

## AudioPropertiesDetailsInjectorUtils::ShouldParseProperty

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 46 · function

```
bool AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(const UObject * PropertyOwner,const TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 46–68

```
48 Если (!ensureMsgf(PropertyOwner, TEXT("Object should not be null")))
50   Возвращает false
53 Объявляет — const FProperty* TargetProperty = InPropertyHandle->GetProperty();
55 Если (!TargetProperty)
57   Возвращает false
60 Объявляет — const IAudioPropertiesSheetAssetUserInterface* PropertySheetAssetUser = Cast<IAudioPropertiesSheetAssetUserInterface>(PropertyOwner);
62 Если (!ensureMsgf(PropertySheetAssetUser, TEXT("Implement IAudioPropertiesSheetAssetUserInterface on objects using PropertySheets to support local overrides")))
64   Возвращает false
67 Возвращает PropertySheetAssetUser->ShouldParseProperty(*TargetProperty)
```

<a id="sym-216644"></a>

## AudioPropertiesDetailsInjectorUtils::HandleLocalPropertyOverrideChange

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 70 · function

```
void AudioPropertiesDetailsInjectorUtils::HandleLocalPropertyOverrideChange(UObject * PropertyOwner,const bool bIsPropertyOverriden,const TSharedPtr<IPropertyHandle> TargetPropertyHandle,const TSharedPtr<IPropertyHandle> PropertySheetHandle)
```

AST · строки 70–111

```
72 Если (!ensureMsgf(PropertyOwner, TEXT("Object should not be null")))
74   Завершает вызов без значения
77 Объявляет — const FProperty* TargetProperty = TargetPropertyHandle->GetProperty();
79 Если (!TargetProperty)
81   Завершает вызов без значения
84 Объявляет — IAudioPropertiesSheetAssetUserInterface* PropertySheetAssetUser = Cast<IAudioPropertiesSheetAssetUserInterface>(PropertyOwner);
86 Если (!ensureMsgf(PropertySheetAssetUser, TEXT("Implement IAudioPropertiesSheetAssetUserInterface on objects using PropertySheets to support local overrides")))
88   Завершает вызов без значения
91 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("OnCheckStateChanged", "Changed Local Override for property {0}"), FText::FromName(TargetProperty->GetFName())));
92 Вызывает PropertyOwner->Modify()
94 Если (bIsPropertyOverriden)
96   Вызывает PropertySheetAssetUser->IgnorePropertyParsing(*TargetProperty)
98 Иначе
100   Вызывает PropertySheetAssetUser->AllowPropertyParsing(*TargetProperty)
102   Объявляет — const UAudioPropertiesSheetAsset* SheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(GetUObjectFromPtrPropertyHandle(PropertySheetHandle, PropertyOwner));
104   Если (!SheetAssetPtr || !SheetAssetPtr->IsValidLowLevel())
106     Завершает вызов без значения
109   Вызывает SheetAssetPtr->CopyToObjectProperties(PropertyOwner)
```

<a id="sym-216645"></a>

## AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 113 · function

```
TSharedRef<SWidget> AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget(TSharedPtr<IPropertyHandle> PropertyHandle,const TSharedPtr<IPropertyHandle> PropertySheetHandle,const TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized)
```

AST с фрагментами · строки 113–171

```
115 Вызывает checkf(ObjectsBeingCustomized.Num() == 1, TEXT("GetMultiEditPropertyNameWidget should be used when editing multiple objects"))
117 Объявляет — const UAudioPropertiesSheetAsset* SheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(AudioPropertiesDetailsInjectorUtils::GetUObjectFromPtrPropertyHandle(PropertySheetHandle, ObjectsBeingCustomized[0].Get()));
118 Объявляет — FText PropertiesSheetName;
120 Если (SheetAssetPtr)
122   Записывает в PropertiesSheetName значение FText::FromName(SheetAssetPtr->GetFName())
125 Объявляет — FText TooltipFText = FText::Format(LOCTEXT("OverriddenAudioPropertyTooltip", "Property Overridden by {0}"), PropertiesSheetName);
127 Объявляет — TSharedRef<SToolTip> NameWidgetTooltip = SNew(SToolTip) [ SNew(STextBlock) .Text(TooltipFText) ];
134 Объявляет — TSharedRef<SWidget> PropertyNameWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]() { return AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([PropertyHandle, PropertySheetHandle, OwnerObject = ObjectsBeingCustomized[0]](ECheckBoxState NewState) { const bool bIsOverridden = NewState == ECheckBoxState::Checked; HandleLocalPropertyOverrideChange(OwnerObject.Get(), bIsOverridden, PropertyHandle, PropertySheetHandle); }) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]() { if (AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle)) { return FText::Format(LOCTEXT("OverriddenAudioPropertyDisplayName", "[AudioProperty Override] {0}"), PropertyHandle->GetPropertyDisplayName()); } return FText::Format(LOCTEXT("OverriddenAudioLocalPropertyDisplayName", "[Local] {0}"), PropertyHandle->GetPropertyDisplayName()); }) .ToolTip(NameWidgetTooltip) .IsEnabled_Lambda([PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]() { return !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle); }) ];
170 Возвращает PropertyNameWidget
```

<a id="sym-216646"></a>

## AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 140 · function

```
AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0102()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]
141 Возвращает AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-216647"></a>

## AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 144 · function

```
AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0202(ECheckBoxState NewState)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [PropertyHandle, PropertySheetHandle, OwnerObject = ObjectsBeingCustomized[0]]
145 Объявляет — const bool bIsOverridden = NewState == ECheckBoxState::Checked;
146 Вызывает HandleLocalPropertyOverrideChange(OwnerObject.Get(), bIsOverridden, PropertyHandle, PropertySheetHandle)
```

<a id="sym-216648"></a>

## AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0302

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 154 · function

```
AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0302()
```

Лямбда AST · строки 154–161

```
153 Захват лямбды — [PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]
155 Если (AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle))
157   Возвращает FText::Format(LOCTEXT("OverriddenAudioPropertyDisplayName", "[AudioProperty Override] {0}"), PropertyHandle->GetPropertyDisplayName())
160 Возвращает FText::Format(LOCTEXT("OverriddenAudioLocalPropertyDisplayName", "[Local] {0}"), PropertyHandle->GetPropertyDisplayName())
```

<a id="sym-216649"></a>

## AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0402

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 164 · function

```
AudioPropertiesDetailsInjectorUtils::GetSingleEditPropertyNameWidget::__anon89aba66a0402()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [PropertyHandle, OwnerObject = ObjectsBeingCustomized[0]]
165 Возвращает !AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(OwnerObject.Get(), PropertyHandle)
```

<a id="sym-216650"></a>

## AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 173 · function

```
TSharedRef<SWidget> AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget(TSharedPtr<IPropertyHandle> PropertyHandle,const TSharedPtr<IPropertyHandle> PropertySheetHandle,const TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized)
```

AST с фрагментами · строки 173–244

```
175 Вызывает checkf(ObjectsBeingCustomized.Num() > 0, TEXT("GetSingleEditPropertyNameWidget should be used when editing a single object"))
177 Объявляет — FText TooltipFText = LOCTEXT("OverriddenAudioPropertyByOneOrMoreTooltip", "Property Overridden by one or more properties sheet. Use drop down to select local overrides");
180 Объявляет — TSharedRef<SWidget> PropertyNameWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f) [ SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda([PropertyHandle, PropertySheetHandle, ObjectsBeingCustomized]() { // Create a vertical box to hold the check-boxes TSharedPtr<SVerticalBox> VerticalBox; SAssignNew(VerticalBox, SVerticalBox); // Iterate over the objects and create a checkbox for each for (TWeakObjectPtr<UObject> WeakObject : ObjectsBeingCustomized) { if (WeakObject.IsValid()) { // Add an entry to the vertical box for each object VerticalBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([PropertyHandle, WeakObject]() { return AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(WeakObject.Get(), PropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([PropertyHandle, PropertySheetHandle, WeakObject](ECheckBoxState NewState) { const bool bIsOverridden = NewState == ECheckBoxState::Checked; HandleLocalPropertyOverrideChange(WeakObject.Get(), bIsOverridden, PropertyHandle, PropertySheetHandle); }) ] + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(WeakObject->GetName())) ] ]; } } return SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) [ VerticalBox.ToSharedRef() ]; })) .ButtonContent() [ SNew(STextBlock) .Text(PropertyHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ];
243 Возвращает PropertyNameWidget
```

<a id="sym-216651"></a>

## AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 187 · function

```
AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502()
```

Лямбда AST · строки 187–234

```
186 Захват лямбды — [PropertyHandle, PropertySheetHandle, ObjectsBeingCustomized]
189 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
191 Вызывает SAssignNew(VerticalBox, SVerticalBox)
194 Перебор — for (TWeakObjectPtr<UObject> WeakObject : ObjectsBeingCustomized)
196   Если (WeakObject.IsValid())
199     Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([PropertyHandle, WeakObject]() { return AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(WeakObject.Get(), PropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([PropertyHandle, PropertySheetHandle, WeakObject](ECheckBoxState NewState) { const bool bIsOverridden = NewState == ECheckBoxState::Checked; HandleLocalPropertyOverrideChange(WeakObject.Get(), bIsOverridden, PropertyHandle, PropertySheetHandle); }) ] + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(WeakObject->GetName())) ] ]
229 Возвращает SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) [ VerticalBox.ToSharedRef() ]
```

<a id="sym-216652"></a>

## AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502::__anon89aba66a0602

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 209 · function

```
AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502::__anon89aba66a0602()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [PropertyHandle, WeakObject]
210 Возвращает AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(WeakObject.Get(), PropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-216653"></a>

## AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502::__anon89aba66a0702

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 213 · function

```
AudioPropertiesDetailsInjectorUtils::GetMultiEditPropertyNameWidget::__anon89aba66a0502::__anon89aba66a0702(ECheckBoxState NewState)
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [PropertyHandle, PropertySheetHandle, WeakObject]
214 Объявляет — const bool bIsOverridden = NewState == ECheckBoxState::Checked;
215 Вызывает HandleLocalPropertyOverrideChange(WeakObject.Get(), bIsOverridden, PropertyHandle, PropertySheetHandle)
```

<a id="sym-216654"></a>

## AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesDetailsInjectorUtils.h, строка 247 · function

```
TSharedRef<SWidget> AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget(TSharedPtr<IPropertyHandle> PropertyHandle,const TSharedPtr<IPropertyHandle> PropertySheetHandle,const TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized)
```

AST с фрагментами · строки 247–260

```
249 Вызывает check(ObjectsBeingCustomized.Num() > 0)
250 Объявляет — const bool bMultiEdit = ObjectsBeingCustomized.Num() > 1;
252 Если (!bMultiEdit)
254   Возвращает GetSingleEditPropertyNameWidget(PropertyHandle, PropertySheetHandle, ObjectsBeingCustomized)
256 Иначе
258   Возвращает GetMultiEditPropertyNameWidget(PropertyHandle, PropertySheetHandle, ObjectsBeingCustomized)
```

<a id="sym-216655"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesEditorLogCategory.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioPropertiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216656"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesEditorLogCategory.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioPropertiesEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216657"></a>

## FAudioPropertiesEditorModule::StartupModule

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesEditorModule.cpp, строка 19 · function

```
void FAudioPropertiesEditorModule::StartupModule()
```

AST · строки 19–36

```
21 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(AudioPropertiesEditorModule::AssetToolsModuleName).Get();
23 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("AudioPropertiesSheet", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAudioPropertiesSheetDetails::MakeInstance))
25 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
27 Вызывает PropertyModule.RegisterCustomClassLayout("AudioPropertiesSheetAsset", FOnGetDetailCustomizationInstance::CreateStatic(&FAudioPropertiesSheetAssetDetails::MakeInstance))
29 Записывает в DetailsInjectorBuilder значение MakeShared<FAudioPropertiesDetailsInjectorBuilder>()
31 Вызывает IModularFeatures::Get().RegisterModularFeature(AudioPropertiesDetailsInjector::BuilderModularFeatureName, DetailsInjectorBuilder.Get())
34 Записывает в PropertiesSheetBuilder значение MakeShared<FAudioPropertiesSheetBuilderInstantiator>()
35 Вызывает PropertiesSheetBuilder->ExtendContentBrowserSelectionMenu()
```

<a id="sym-216658"></a>

## FAudioPropertiesEditorModule::ShutdownModule

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesEditorModule.cpp, строка 38 · function

```
void FAudioPropertiesEditorModule::ShutdownModule()
```

AST · строки 38–46

```
40 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
41 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AudioPropertiesSheet")
42 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
44 Вызывает IModularFeatures::Get().UnregisterModularFeature(AudioPropertiesDetailsInjector::BuilderModularFeatureName, DetailsInjectorBuilder.Get())
45 Вызывает DetailsInjectorBuilder.Reset()
```

<a id="sym-216659"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesEditorModule.cpp, строка 48 · prototype

```
IMPLEMENT_MODULE(FAudioPropertiesEditorModule,AudioPropertiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-216660"></a>

## FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetBuilder.cpp, строка 15 · function

```
void FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray(const UObject * SourceObject,const UAudioPropertiesSheetAsset * ParentSheet,TArrayView<AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr> InPropertyData,AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType ParsingType)
```

AST с фрагментами · строки 15–137

```
17 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
19 Объявляет — FString BasePackageName = SourceObject ? SourceObject->GetPackage()->GetPathName().Append(TEXT("_GeneratedPropertySheet")) : TEXT("/Game/GeneratedPropertySheet");
20 Объявляет — FString OutNewPackageName;
21 Объявляет — FString OutNewAssetName;
22 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), OutNewPackageName, OutNewAssetName)
24 Объявляет — const TSharedRef<SDlgPickAssetPath> NewAssetDialog = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateAudioPropertiesSheet", "Create Audio Properties Sheet")) .DefaultAssetPath(FText::FromString(OutNewPackageName));
29 Если (NewAssetDialog->ShowModal() == EAppReturnType::Cancel)
31   Завершает вызов без значения
34 Объявляет — const FString PackageName = NewAssetDialog->GetFullAssetPath().ToString();
35 Объявляет — const FName AssetName = FName(*NewAssetDialog->GetAssetName().ToString());
37 Объявляет — UPackage* const Package = CreatePackage(*PackageName);
40 Объявляет — UObject* NewPropertySheetObject = nullptr;
42 Если (UAudioPropertiesSheetAssetFactory* const SheetFactory = Cast<UAudioPropertiesSheetAssetFactory>(NewObject<UFactory>(GetTransientPackage(), UAudioPropertiesSheetAssetFactory::StaticClass())))
44   Записывает в NewPropertySheetObject значение SheetFactory->FactoryCreateNew(SheetFactory->GetSupportedClass(), Package, AssetName, RF_Public | RF_Standalone, nullptr, GWarn)
47 Если (!NewPropertySheetObject)
49   Завершает вызов без значения
53 Объявляет — UAudioPropertiesSheetAsset* const NewPropertySheetAsset = CastChecked<UAudioPropertiesSheetAsset>(NewPropertySheetObject);
55 Если (!NewPropertySheetAsset)
57   Завершает вызов без значения
60 Записывает в NewPropertySheetAsset->PropertiesSheet.Parent значение ParentSheet
62 Объявляет — FInstancedPropertyBag& SheetPropertyBag = NewPropertySheetAsset->PropertiesSheet.Properties;
64 Перебор — for (const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& PropertyRequest : InPropertyData)
66   Если (!PropertyRequest->bInheritProperty)
68     Переходит к следующей итерации — continue;
71   Объявляет — const FProperty* PropertyToInherit = PropertyRequest->CachedProperty;
73   Если (!PropertyToInherit)
75     Переходит к следующей итерации — continue;
78   Объявляет — const FName& PropertyName = PropertyToInherit->GetFName();
81   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, PropertyToInherit);
82   Вызывает PropertyDesc.MetaData.Empty()
83   Вызывает SheetPropertyBag.AddProperties({PropertyDesc})
85   Объявляет — const FPropertyBagPropertyDesc* CreatedPropertyDesc = SheetPropertyBag.FindPropertyDescByName(PropertyName);
87   Если (!CreatedPropertyDesc)
89     Вызывает UE_LOGF(LogInit, Warning, "Failed to create property %ls from request", *PropertyName.ToString())
90     Переходит к следующей итерации — continue;
93   Если (!PropertyRequest->bInheritValue)
95     Переходит к следующей итерации — continue;
98   Объявляет — FStructView SheetPropertyBagView = SheetPropertyBag.GetMutableValue();
99   Объявляет — void* TargetPropertyAddress = CreatedPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(SheetPropertyBagView.GetMemory());
101   Если (ParsingType == AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType::UObject)
103     Объявляет — const void* SourcePropertyAddress = PropertyToInherit->ContainerPtrToValuePtr<void>(SourceObject);
104     Объявляет — const bool bSuccessfulCopy = PropertyAccessUtil::CopyCompletePropertyValue(PropertyToInherit, SourcePropertyAddress, CreatedPropertyDesc->CachedProperty, TargetPropertyAddress);
106   Иначе
106     Если (ParsingType == AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType::PropertySheet)
108       Объявляет — const UAudioPropertiesSheetAsset* SourceAsPropertySheet = Cast<UAudioPropertiesSheetAsset>(SourceObject);
110       Если (!ensureAlwaysMsgf(SourceAsPropertySheet, TEXT("Trying to copy properties in property sheet mode from a non property sheet asset. Property copy will be skipped")))
112         Переходит к следующей итерации — continue;
115       Объявляет — auto OnLeafPropertyVisited = [&CreatedPropertyDesc, &TargetPropertyAddress, PropertyName](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { if (PropertyDesc.Name == PropertyName) { const void* SourcePropertyCointainerAddress = CreatedPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory()); const bool bSuccessfulCopy = PropertyAccessUtil::CopyCompletePropertyValue(PropertyDesc.CachedProperty, SourcePropertyCointainerAddress, CreatedPropertyDesc->CachedProperty, TargetPropertyAddress); } };
124       Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*SourceAsPropertySheet, OnLeafPropertyVisited)
126     Иначе
128       Вызывает checkNoEntry()
132 Вызывает NewPropertySheetAsset->PropertiesSheet.ReconcileProperties()
134 Вызывает FAssetRegistryModule::AssetCreated(NewPropertySheetObject)
136 Вызывает Package->GetOutermost()->MarkPackageDirty()
```

<a id="sym-216661"></a>

## FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray::__anondc2767900102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetBuilder.cpp, строка 116 · function

```
FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray::__anondc2767900102(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 116–122

```
115 Захват лямбды — [&CreatedPropertyDesc, &TargetPropertyAddress, PropertyName]
117 Если (PropertyDesc.Name == PropertyName)
119   Объявляет — const void* SourcePropertyCointainerAddress = CreatedPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory());
120   Объявляет — const bool bSuccessfulCopy = PropertyAccessUtil::CopyCompletePropertyValue(PropertyDesc.CachedProperty, SourcePropertyCointainerAddress, CreatedPropertyDesc->CachedProperty, TargetPropertyAddress);
```

<a id="sym-216662"></a>

## AudioPropertiesSheetAssetBuilder::FPropertyRequest::FPropertyRequest

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetBuilder.h, строка 19 · function

```
AudioPropertiesSheetAssetBuilder::FPropertyRequest::FPropertyRequest(const FProperty * InCachedProperty,bool bInInheritProperty=false,bool bInInheritValue=false)
```

AST · строки 19–25

```
22 Инициализирует — : CachedProperty(InCachedProperty) , bInheritProperty(bInInheritProperty) , bInheritValue(bInInheritValue)
25 Пустое тело функции.
```

<a id="sym-216663"></a>

## FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetBuilder.h, строка 40 · prototype

```
void FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray(const UObject * SourceObject,const UAudioPropertiesSheetAsset * ParentSheet,TArrayView<AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr> InPropertyData,AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType ParsingType=AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType::UObject)
```

[Разбор связанной реализации](symbols-0217.md#sym-216660)

<a id="sym-216664"></a>

## AudioPropertiesSheetAssetDetailsPrivate::CreatePathTooltip

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.cpp, строка 19 · function

```
TSharedRef<SToolTip> AudioPropertiesSheetAssetDetailsPrivate::CreatePathTooltip(const UObject * TargetObject)
```

AST · строки 19–37

```
21 Объявляет — FText OwnerTooltip = LOCTEXT("AudioPropertiesSheetAssetDetailsPathTooltip", "None");
23 Если (TargetObject)
25   Если (TargetObject->GetPackage())
27     Записывает в OwnerTooltip значение FText::FromString(TargetObject->GetPackage()->GetPathName())
32 Возвращает SNew(SToolTip) [ SNew(STextBlock) .Text(OwnerTooltip) ]
```

<a id="sym-216665"></a>

## FAudioPropertiesSheetAssetDetails::MakeInstance

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.cpp, строка 40 · function

```
TSharedRef<IDetailCustomization> FAudioPropertiesSheetAssetDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAudioPropertiesSheetAssetDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable(new FAudioPropertiesSheetAssetDetails)
```

<a id="sym-216666"></a>

## FAudioPropertiesSheetAssetDetails::CustomizeDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.cpp, строка 45 · function

```
void FAudioPropertiesSheetAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Передаёт управление BuildPropertiesParserRow с аргументами DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает BuildPropertiesParserRow(DetailBuilder)
```

<a id="sym-216667"></a>

## FAudioPropertiesSheetAssetDetails::BuildPropertiesParserRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.cpp, строка 50 · function

```
void FAudioPropertiesSheetAssetDetails::BuildPropertiesParserRow(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 50–121

```
52 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
53 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
56 Если (!ensureMsgf((Objects.Num() == 1 && Objects[0].IsValid()), TEXT("Expected one valid object in the details view")))
58   Завершает вызов без значения
61 Объявляет — UAudioPropertiesSheetAsset* SheetAsset = CastChecked<UAudioPropertiesSheetAsset>(Objects[0].Get());
63 Если (!SheetAsset)
65   Завершает вызов без значения
70 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory("Default");
71 Вызывает DefaultCategory.SetSortOrder(0)
72 Объявляет — IDetailCategoryBuilder& ParserCategory = DetailBuilder.EditCategory("Parser");
73 Вызывает ParserCategory.SetSortOrder(1)
76 Объявляет — TSharedRef<IPropertyHandle> LocalParserPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAudioPropertiesSheetAsset, PropertiesParser));
77 Вызывает DetailBuilder.HideProperty(LocalParserPropertyHandle)
78 Вызывает ParserCategory.AddProperty(LocalParserPropertyHandle)
81 Если (SheetAsset->PropertiesParser)
83   Завершает вызов без значения
86 Объявляет — AudioPropertiesSheet::ParserParentPair ClosestParser = SheetAsset->FindClosestParserInInheritanceTree();
87 Объявляет — TObjectPtr<const UAudioPropertiesParserBase> InheritedParser = ClosestParser.Key;
88 Объявляет — const UAudioPropertiesSheetAsset* InheritedParserOwner = ClosestParser.Value;
90 Если (!(InheritedParser && InheritedParserOwner))
92   Завершает вызов без значения
95 Объявляет — IDetailPropertyRow* InheritedParserPropertyRow = ParserCategory.AddExternalObjectProperty({ const_cast<UAudioPropertiesSheetAsset*>(InheritedParserOwner) }, GET_MEMBER_NAME_CHECKED(UAudioPropertiesSheetAsset, PropertiesParser));
97 Объявляет — TSharedPtr<SWidget> InheritedParserDefaultNameWidget;
98 Объявляет — TSharedPtr<SWidget> InheritedParserDefaultValueWidget;
99 Вызывает InheritedParserPropertyRow->GetDefaultWidgets(InheritedParserDefaultNameWidget, InheritedParserDefaultValueWidget)
101 Объявляет — FString ParserOwnerName;
102 Вызывает InheritedParserOwner->GetName(ParserOwnerName)
103 Объявляет — const FString ParentAssetPropertyString = FString::Printf(TEXT("[%s] Inherited Parser"), *ParserOwnerName);
104 Объявляет — FText InheritedParserNameText = FText::FromString(ParentAssetPropertyString);
106 Объявляет — TSharedRef<SWidget> InheritedParserNameWidget = SNew(STextBlock) .Text(InheritedParserNameText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTip(AudioPropertiesSheetAssetDetailsPrivate::CreatePathTooltip(InheritedParserOwner));
111 Операция — InheritedParserPropertyRow->CustomWidget(true) .NameContent()[ InheritedParserNameWidget ] .ValueContent()[ InheritedParserDefaultValueWidget.ToSharedRef() ]
120 Вызывает InheritedParserPropertyRow->IsEnabled(false)
```

<a id="sym-216668"></a>

## FAudioPropertiesSheetAssetDetails::MakeInstance

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FAudioPropertiesSheetAssetDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0217.md#sym-216665)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-216669"></a>

## FAudioPropertiesSheetAssetDetails::CustomizeDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.h, строка 16 · prototype

```
void FAudioPropertiesSheetAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216666)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-216670"></a>

## FAudioPropertiesSheetAssetDetails::BuildPropertiesParserRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetDetails.h, строка 19 · prototype

```
void FAudioPropertiesSheetAssetDetails::BuildPropertiesParserRow(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216667)

Комментарий исходника

```
Allows to select the local parser and shows the inherited one in case local is null
```

<a id="sym-216671"></a>

## UAudioPropertiesSheetAssetFactory::UAudioPropertiesSheetAssetFactory

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetFactory.cpp, строка 9 · function

```
UAudioPropertiesSheetAssetFactory::UAudioPropertiesSheetAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–16

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UAudioPropertiesSheetAsset::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditorImport значение false
15 Записывает в bEditAfterNew значение true
```

<a id="sym-216672"></a>

## UAudioPropertiesSheetAssetFactory::FactoryCreateNew

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetAssetFactory.cpp, строка 19 · function

```
UObject * UAudioPropertiesSheetAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–22

```
21 Возвращает NewObject<UAudioPropertiesSheetAsset>(InParent, Name, Flags)
```

<a id="sym-216673"></a>

## AudioPropertiesBuilderPrivate::__anon2b14cff00102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 25 · function

```
AudioPropertiesBuilderPrivate::__anon2b14cff00102(const FAssetData& AssetData)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает AssetData.IsInstanceOf<UAudioPropertiesSheetAssetBase>()
```

<a id="sym-216674"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 28 · function

```
void FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu()
```

AST · строки 28–82

```
30 Если (!UToolMenus::IsToolMenuUIEnabled())
32   Завершает вызов без значения
35 Объявляет — const UAssetDefinitionRegistry* DefRegistry = UAssetDefinitionRegistry::Get();
36 Вызывает check(DefRegistry)
38 Объявляет — TArray<TObjectPtr<UAssetDefinition>> AssetDefinitions = DefRegistry->GetAllAssetDefinitions();
39 Перебор — for (TObjectPtr<UAssetDefinition> AssetDef : AssetDefinitions)
41   Если (UAssetDefinition_SoundBase* SoundAssetDef = Cast<UAssetDefinition_SoundBase>(AssetDef.Get()))
43     Объявляет — FToolMenuSection* Section = SoundAssetDef->FindSoundContextMenuSection("Sound");
44     Вызывает check(Section)
46     Вызывает Section->AddDynamicEntry("AudioPropertiesSheet_CreatePropertiesSheetBuilder", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { const TAttribute<FText> Label = LOCTEXT("AudioPropertiesSheetBuilderMenu_Label", "Open Property Sheet Builder"); const TAttribute<FText> ToolTip = LOCTEXT("AudioPropertiesSheetBuilderMenu_Tooltip", "Opens a utility for creating property sheets with properties from the selected objects."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget); InSection.AddMenuEntry("AudioPropertiesSheetBuilderMenu_Label", Label, ToolTip, Icon, UIAction); } }))
60   Иначе
60     Если (UAssetDefinition_AudioPropertiesSheetAsset* AudioPropertySheetAssetDef = Cast<UAssetDefinition_AudioPropertiesSheetAsset>(AssetDef.Get()))
62       Объявляет — FToolMenuSection* Section = AudioPropertySheetAssetDef->FindContextMenuSection("Builder");
63       Вызывает check(Section)
65       Вызывает Section->AddDynamicEntry("AudioPropertiesSheet_CreateChildPropertySheet", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { if (Algo::AnyOf(Context->SelectedAssets, AudioPropertiesBuilderPrivate::IsPropertySheet)) { const TAttribute<FText> Label = LOCTEXT("AudioPropertiesSheetChildBuilderMenu_Label", "Open Property Sheet Child Builder"); const TAttribute<FText> ToolTip = LOCTEXT("AudioPropertiesSheetChildBuilderMenu_Tooltip", "Opens a utility for creating a child of this property sheet"); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget); InSection.AddMenuEntry("AudioPropertiesSheetBuilderMenu_Label", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-216675"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu::__anon2b14cff00202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 47 · function

```
FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu::__anon2b14cff00202(FToolMenuSection& InSection)
```

Лямбда AST · строки 47–58

```
46 Захват лямбды — [this]
48 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
50   Объявляет — const TAttribute<FText> Label = LOCTEXT("AudioPropertiesSheetBuilderMenu_Label", "Open Property Sheet Builder");
51   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AudioPropertiesSheetBuilderMenu_Tooltip", "Opens a utility for creating property sheets with properties from the selected objects.");
52   Объявляет — const FSlateIcon Icon = FSlateIcon();
53   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget);
55   Вызывает InSection.AddMenuEntry("AudioPropertiesSheetBuilderMenu_Label", Label, ToolTip, Icon, UIAction)
```

<a id="sym-216676"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu::__anon2b14cff00302

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 66 · function

```
FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu::__anon2b14cff00302(FToolMenuSection& InSection)
```

Лямбда AST · строки 66–79

```
65 Захват лямбды — [this]
67 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
69   Если (Algo::AnyOf(Context->SelectedAssets, AudioPropertiesBuilderPrivate::IsPropertySheet))
71     Объявляет — const TAttribute<FText> Label = LOCTEXT("AudioPropertiesSheetChildBuilderMenu_Label", "Open Property Sheet Child Builder");
72     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AudioPropertiesSheetChildBuilderMenu_Tooltip", "Opens a utility for creating a child of this property sheet");
73     Объявляет — const FSlateIcon Icon = FSlateIcon();
74     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget);
76     Вызывает InSection.AddMenuEntry("AudioPropertiesSheetBuilderMenu_Label", Label, ToolTip, Icon, UIAction)
```

<a id="sym-216677"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 84 · function

```
void FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget(const FToolMenuContext & MenuContext)
```

AST · строки 84–91

```
86 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
88   Объявляет — TArray<TSoftObjectPtr<UObject>> SelectedObjects = Context->GetSelectedAssetSoftObjects<UObject>();
89   Вызывает CreateBuilderWidget(SelectedObjects)
```

<a id="sym-216678"></a>

## FAudioPropertiesSheetBuilderInstantiator::CreateBuilderWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 93 · function

```
void FAudioPropertiesSheetBuilderInstantiator::CreateBuilderWidget(TArrayView<TSoftObjectPtr<UObject>> SourceObjects)
```

AST с фрагментами · строки 93–101

```
95 Перебор — for (TSoftObjectPtr<UObject> SourceObject : SourceObjects)
97   Вызывает UE_LOGF(LogAudioPropertiesEditor, Log, "Loading Object %ls to open property sheet builder", *SourceObject->GetPathName())
98   Объявляет — FStreamableDelegate LibDelegate = FStreamableDelegate::CreateSP(this, &FAudioPropertiesSheetBuilderInstantiator::SourceObjectAsyncLoadComplete, SourceObject);
99   Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad(SourceObject.ToSoftObjectPath(), MoveTemp(LibDelegate))
```

<a id="sym-216679"></a>

## FAudioPropertiesSheetBuilderInstantiator::SourceObjectAsyncLoadComplete

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.cpp, строка 103 · function

```
void FAudioPropertiesSheetBuilderInstantiator::SourceObjectAsyncLoadComplete(TSoftObjectPtr<UObject> LoadedObject)
```

AST с фрагментами · строки 103–128

```
105 Если (!LoadedObject.IsValid())
107   Завершает вызов без значения
110 Вызывает UE_LOGF(LogAudioPropertiesEditor, Log, "Opening property sheet builder with source %ls", *LoadedObject->GetPathName())
112 Объявляет — TObjectPtr<UObject> LoadedSource = LoadedObject.Get();
113 Объявляет — const UClass* SourceClass = LoadedSource.GetClass();
115 Объявляет — TSharedRef<SWindow> PropertiesWindow = SNew(SWindow) .Title(FText::FromString("Audio Properties Sheet Builder")) .ClientSize(FVector2D(800, 600)) .SupportsMinimize(false) .SupportsMaximize(false);
121 Вызывает PropertiesWindow->SetContent( SNew(SAudioPropertiesSheetBuilderWidget) .SourceObject(LoadedSource.Get()) .bSourceIsParent(SourceClass && SourceClass->IsChildOf(UAudioPropertiesSheetAsset::StaticClass())) )
127 Вызывает FSlateApplication::Get().AddWindow(PropertiesWindow)
```

<a id="sym-216680"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.h, строка 14 · prototype

```
void FAudioPropertiesSheetBuilderInstantiator::ExtendContentBrowserSelectionMenu()
```

[Разбор связанной реализации](symbols-0217.md#sym-216674)

<a id="sym-216681"></a>

## FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.h, строка 17 · prototype

```
void FAudioPropertiesSheetBuilderInstantiator::ExecuteCreateBuilderWidget(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0217.md#sym-216677)

<a id="sym-216682"></a>

## FAudioPropertiesSheetBuilderInstantiator::CreateBuilderWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.h, строка 18 · prototype

```
void FAudioPropertiesSheetBuilderInstantiator::CreateBuilderWidget(TArrayView<TSoftObjectPtr<UObject>> SourceObjects)
```

[Разбор связанной реализации](symbols-0217.md#sym-216678)

<a id="sym-216683"></a>

## FAudioPropertiesSheetBuilderInstantiator::SourceObjectAsyncLoadComplete

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetBuilderInstantiator.h, строка 19 · prototype

```
void FAudioPropertiesSheetBuilderInstantiator::SourceObjectAsyncLoadComplete(TSoftObjectPtr<UObject> LoadedObject)
```

[Разбор связанной реализации](symbols-0217.md#sym-216679)

<a id="sym-216684"></a>

## AudioPropertiesSheetDetailsPrivate::GetUObjectFromParentPtrPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 29 · function

```
const UObject * AudioPropertiesSheetDetailsPrivate::GetUObjectFromParentPtrPropertyHandle(const TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST с фрагментами · строки 29–49

```
31 Вызывает check(InPropertyHandle)
33 Если (FProperty* PropertyPtr = InPropertyHandle->GetProperty())
35   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyPtr))
37     Объявляет — void* ObjPropertyPtr = nullptr;
38     Вызывает InPropertyHandle->GetValueData(ObjPropertyPtr)
39     Если (ObjPropertyPtr)
41       Объявляет — TObjectPtr<const UObject>* ObjPtr = (TObjectPtr<const UObject>*)ObjPropertyPtr;
42       Возвращает ObjPtr->Get()
47 Возвращает nullptr
```

<a id="sym-216685"></a>

## FAudioPropertiesSheetDetails::MakeInstance

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 55 · function

```
TSharedRef<IPropertyTypeCustomization> FAudioPropertiesSheetDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAudioPropertiesSheetDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает MakeShareable(new FAudioPropertiesSheetDetails)
```

<a id="sym-216686"></a>

## FAudioPropertiesSheetDetails::CustomizeHeader

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 60 · function

```
void FAudioPropertiesSheetDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-216687"></a>

## FAudioPropertiesSheetDetails::CustomizeChildren

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 64 · function

```
void FAudioPropertiesSheetDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST с фрагментами · строки 64–83

```
66 Объявляет — FAudioPropertiesSheet* PropertiesSheetStruct = nullptr;
67 Объявляет — TArray<UObject*> OuterObjects;
68 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
69 Вызывает check(OuterObjects.Num() > 0 && OuterObjects[0])
71 Объявляет — UAudioPropertiesSheetAsset* Owner = Cast<UAudioPropertiesSheetAsset>(OuterObjects[0]);
72 Если (Owner)
74   Записывает в PropertiesSheetStruct значение &Owner->PropertiesSheet
76   Объявляет — const TSharedRef<FAudioPropertiesSheetBagNodeBuilder> BagNodeBuilder = MakeShareable(new FAudioPropertiesSheetBagNodeBuilder(InPropertyHandle, InCustomizationUtils.GetPropertyUtilities(), PropertiesSheetStruct));
77   Вызывает InChildrenBuilder.AddCustomBuilder(BagNodeBuilder)
79   Объявляет — const bool bIsLeaf = true;
80   Объявляет — const TSharedRef<FAudioPropertiesSheetAssetTreeNodeBuilder> AssetTreeNodeBuilder = MakeShareable(new FAudioPropertiesSheetAssetTreeNodeBuilder(InPropertyHandle, InPropertyHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::ParentPropertyName), PropertiesSheetStruct, bIsLeaf));
81   Вызывает InChildrenBuilder.AddCustomBuilder(AssetTreeNodeBuilder)
```

<a id="sym-216688"></a>

## FAudioPropertiesSheetBagNodeBuilder::FAudioPropertiesSheetBagNodeBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 85 · function

```
FAudioPropertiesSheetBagNodeBuilder::FAudioPropertiesSheetBagNodeBuilder(TSharedPtr<IPropertyHandle> InPropertySheetStructHandle,TSharedPtr<IPropertyUtilities> InPropertyUtils,FAudioPropertiesSheet * InLeafMostSheet)
```

AST · строки 85–94

```
86 Инициализирует — : CachedSheetStructHandle(InPropertySheetStructHandle) , CachedPropertyUtils(InPropertyUtils) , LeafMostSheet(InLeafMostSheet)
90 Если (CachedSheetStructHandle)
92   Записывает в ParentPropertyHandle значение CachedSheetStructHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::ParentPropertyName)
```

<a id="sym-216689"></a>

## FAudioPropertiesSheetBagNodeBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 96 · function

```
void FAudioPropertiesSheetBagNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 96–101

```
98 Вызывает NodeRow.NameContent()[BuildHeaderRowName()] .ValueContent()[BuildHeaderRowValue()] .ShouldAutoExpand(true)
```

<a id="sym-216690"></a>

## FAudioPropertiesSheetBagNodeBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 103 · function

```
FName FAudioPropertiesSheetBagNodeBuilder::GetName() const
```

AST · строки 103–107

```
105 Объявляет — static const FName AudioPropertiesSheetBagNodeName("AudioPropertiesSheetBagNode");
106 Возвращает AudioPropertiesSheetBagNodeName
```

<a id="sym-216691"></a>

## FAudioPropertiesSheetBagNodeBuilder::OnParentAssetPropertyOverrideChange

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 109 · function

```
void FAudioPropertiesSheetBagNodeBuilder::OnParentAssetPropertyOverrideChange(const FProperty & TargetProperty,bool bIsOverridden)
```

AST · строки 109–115

```
111 Если (CachedPropertyUtils)
113   Вызывает CachedPropertyUtils->ForceRefresh()
```

<a id="sym-216692"></a>

## FAudioPropertiesSheetBagNodeBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 117 · function

```
void FAudioPropertiesSheetBagNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 117–128

```
119 Если (TSharedPtr<IPropertyHandle> LocalPropertyBagHandle = CachedSheetStructHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::PropertyBagPropertyName))
121   Объявляет — const bool bIsLeafBag = true;
123   Объявляет — const TSharedRef<FInstancedAudioPropertyBagDetails> LocalBagDetails = MakeShareable(new FInstancedAudioPropertyBagDetails(LocalPropertyBagHandle, CachedPropertyUtils, nullptr, LeafMostSheet, bIsLeafBag));
124   Вызывает ChildrenBuilder.AddCustomBuilder(LocalBagDetails)
127 Вызывает AddParentTreePropertyBags(ChildrenBuilder)
```

<a id="sym-216693"></a>

## FAudioPropertiesSheetBagNodeBuilder::AddParentTreePropertyBags

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 130 · function

```
void FAudioPropertiesSheetBagNodeBuilder::AddParentTreePropertyBags(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 130–166

```
132 Объявляет — const UObject* ParentAsset = AudioPropertiesSheetDetailsPrivate::GetUObjectFromParentPtrPropertyHandle(ParentPropertyHandle);
134 Цикл с условием — while (ParentAsset)
136   Объявляет — TArray<UObject*> ParentObjects;
137   Вызывает ParentObjects.Add(const_cast<UObject*>(ParentAsset))
139   Объявляет — UAudioPropertiesSheetAsset* ParentAsSheet = Cast<UAudioPropertiesSheetAsset>(ParentObjects[0]);
141   Если (ParentAsSheet)
143     Объявляет — auto ParentObjectsRow = ChildrenBuilder.AddExternalObjectProperty(ParentObjects, TEXT("PropertiesSheet"));
144     Объявляет — auto ParentRowPropertyHandle = ParentObjectsRow->GetPropertyHandle();
145     Вызывает ParentObjectsRow->Visibility(EVisibility::Hidden)
147     Если (TSharedPtr<IPropertyHandle> PropertyBagHandle = ParentRowPropertyHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::PropertyBagPropertyName))
149       Объявляет — const bool bIsLeafBag = false;
151       Объявляет — TSharedRef<FInstancedAudioPropertyBagDetails> InheritedBagDetails = MakeShareable(new FInstancedAudioPropertyBagDetails(PropertyBagHandle, CachedPropertyUtils, ParentAsSheet, LeafMostSheet, bIsLeafBag));
152       Вызывает ChildrenBuilder.AddCustomBuilder(InheritedBagDetails)
154       Вызывает ParentAsSheet->PropertiesSheet.OnAudioPropertyOverrideChange.AddSP( this, &FAudioPropertiesSheetBagNodeBuilder::OnParentAssetPropertyOverrideChange )
158     Записывает в ParentAsset значение ParentAsSheet->PropertiesSheet.Parent
161   Иначе
163     Записывает в ParentAsset значение nullptr
```

<a id="sym-216694"></a>

## FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 168 · function

```
TSharedRef<SWidget> FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowName() const
```

AST · строки 168–175

```
170 Объявляет — FText HeaderValueText = LOCTEXT("AudioPropertiesSheetBagNodeHeaderName", "Properties");
172 Возвращает SNew(STextBlock) .Text(HeaderValueText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-216695"></a>

## FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 177 · function

```
TSharedRef<SWidget> FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowValue()
```

AST · строки 177–185

```
179 Если (TSharedPtr<IPropertyHandle> LocalPropertyBagHandle = CachedSheetStructHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::PropertyBagPropertyName))
181   Возвращает FPropertyBagDetails::MakeAddPropertyWidget(LocalPropertyBagHandle, CachedPropertyUtils).ToSharedRef()
184 Возвращает SNew(STextBlock)
```

<a id="sym-216696"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::FAudioPropertiesSheetAssetTreeNodeBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 187 · function

```
FAudioPropertiesSheetAssetTreeNodeBuilder::FAudioPropertiesSheetAssetTreeNodeBuilder(TSharedPtr<IPropertyHandle> InPropertySheetStructHandle,TSharedPtr<IPropertyHandle> InChildPtrToThisContainer,FAudioPropertiesSheet * InLeafMostSheet,bool InIsLeaf)
```

AST · строки 187–198

```
188 Инициализирует — : CachedSheetStructHandle(InPropertySheetStructHandle) , ChildPtrToThisContainer(InChildPtrToThisContainer) , LeafMostSheet(InLeafMostSheet) , bIsLeaf(InIsLeaf)
193 Если (CachedSheetStructHandle)
195   Вызывает CachedSheetStructHandle->GetOuterObjects(PropertyOwners)
196   Записывает в ParentPropertyHandle значение CachedSheetStructHandle->GetChildHandle(AudioPropertiesSheetDetailsPrivate::ParentPropertyName)
```

<a id="sym-216697"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 200 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 200–207

```
202 Объявляет — const UObject* ParentAsset = AudioPropertiesSheetDetailsPrivate::GetUObjectFromParentPtrPropertyHandle(ParentPropertyHandle);
204 Вызывает NodeRow.NameContent()[BuildHeaderRowName()] .ValueContent()[BuildHeaderRowValue(ParentAsset, bIsLeaf)] .ShouldAutoExpand(true)
```

<a id="sym-216698"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 209 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Передаёт управление AddParentNode с аргументами ChildrenBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает AddParentNode(ChildrenBuilder)
```

<a id="sym-216699"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::AddParentNode

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 214 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::AddParentNode(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 214–229

```
216 Если (const UObject* ParentAsset = AudioPropertiesSheetDetailsPrivate::GetUObjectFromParentPtrPropertyHandle(ParentPropertyHandle))
218   Объявляет — TArray<UObject*> ParentObjects;
219   Вызывает ParentObjects.Add(const_cast<UObject*>(ParentAsset))
221   Объявляет — auto ParentObjectsRow = ChildrenBuilder.AddExternalObjectProperty(ParentObjects, TEXT("PropertiesSheet"));
222   Объявляет — auto ParentRowPropertyHandle = ParentObjectsRow->GetPropertyHandle();
223   Вызывает ParentObjectsRow->Visibility(EVisibility::Hidden)
225   Объявляет — constexpr bool bIsParentLeaf = false;
226   Объявляет — const TSharedRef<FAudioPropertiesSheetAssetTreeNodeBuilder> ParentDetails = MakeShareable(new FAudioPropertiesSheetAssetTreeNodeBuilder(ParentRowPropertyHandle, ParentPropertyHandle, LeafMostSheet, bIsParentLeaf));
227   Вызывает ChildrenBuilder.AddCustomBuilder(ParentDetails)
```

<a id="sym-216700"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 231 · function

```
FName FAudioPropertiesSheetAssetTreeNodeBuilder::GetName() const
```

AST · строки 231–235

```
233 Объявляет — static const FName AudioPropertiesSheetAssetTreeNodeName("AudioPropertiesSheetAssetTreeNode");
234 Возвращает AudioPropertiesSheetAssetTreeNodeName
```

<a id="sym-216701"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 237 · function

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget()
```

AST · строки 237–254

```
239 Объявляет — FOnGetAllowedClasses AssetPickerAllowedClasses = FOnGetAllowedClasses::CreateLambda([](TArray<const UClass*>& OutClasses) {OutClasses.Add(UAudioPropertiesSheetAsset::StaticClass()); });
240 Объявляет — FOnAssetSelected AssetPickerAssetSelected = FOnAssetSelected::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentAssetSelected);
241 Объявляет — FOnShouldFilterAsset AssetPickerFilter = FOnShouldFilterAsset::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::FilterParentAssetForPicking);
242 Объявляет — FSimpleDelegate AssetPickerClose = FSimpleDelegate::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnAssetPickerClosed);
244 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), true, true, { UAudioPropertiesSheetAsset::StaticClass() }, TArray<UFactory*>(), AssetPickerFilter, AssetPickerAssetSelected, AssetPickerClose, ParentPropertyHandle)
```

<a id="sym-216702"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget::__anonb662dc0f0102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 239 · function

```
FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget::__anonb662dc0f0102(TArray<const UClass*>& OutClasses)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Вызывает OutClasses.Add(UAudioPropertiesSheetAsset::StaticClass())
```

<a id="sym-216703"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 256 · function

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName() const
```

AST · строки 256–290

```
258 Объявляет — FText HeaderValueText;
261 Объявляет — auto GenerateOwningSheetText = [this]() { if (bIsLeaf || !PropertyOwners[0]) { return FText(); } FString OwningAssetName; PropertyOwners[0]->GetName(OwningAssetName); const FString ParentAssetPropertyString = FString::Printf(TEXT("[%s] "), *OwningAssetName); return FText::FromString(ParentAssetPropertyString); };
275 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda(GenerateOwningSheetText) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AudioPropertiesSheetParentRowName", "Parent")) ]
```

<a id="sym-216704"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName::__anonb662dc0f0202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 262 · function

```
FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName::__anonb662dc0f0202()
```

Лямбда AST · строки 262–273

```
261 Захват лямбды — [this]
263 Если (bIsLeaf || !PropertyOwners[0])
265   Возвращает FText()
268 Объявляет — FString OwningAssetName;
269 Вызывает PropertyOwners[0]->GetName(OwningAssetName)
270 Объявляет — const FString ParentAssetPropertyString = FString::Printf(TEXT("[%s] "), *OwningAssetName);
272 Возвращает FText::FromString(ParentAssetPropertyString)
```

<a id="sym-216705"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 292 · function

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowValue(const UObject * PropertyOwner,const bool InBuildAssetPicker)
```

AST с фрагментами · строки 292–378

```
294 Вызывает check(CachedSheetStructHandle)
296 Объявляет — TSharedPtr<SWidget> AssetRowValue = nullptr;
297 Объявляет — FText OwnerNameText = PropertyOwner ? FText::FromString(PropertyOwner->GetName()) : LOCTEXT("AudioPropertiesSheetNodeDetailsHeaderValue", "None");
300 Объявляет — TSharedRef<SWidget> ValueTextWidget = SNew(STextBlock).Text(OwnerNameText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .ToolTip(CreatePathTooltip(PropertyOwner));
305 Если (InBuildAssetPicker)
307   Объявляет — TSharedRef<SWidget> ComboBoxContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(5, 0) [ ValueTextWidget ];
316   Записывает в AssetRowValue значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget) .ButtonContent() [ ComboBoxContent ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnUseSelected)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo, const_cast<UObject*>(PropertyOwner))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentCleared)) ]
353 Иначе
355   Объявляет — TSharedRef<SHorizontalBox> AssetRowBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ ValueTextWidget ];
363   Если (PropertyOwner)
365     Операция — AssetRowBox->AddSlot().VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo, const_cast<UObject*>(PropertyOwner))) ]
373   Записывает в AssetRowValue значение AssetRowBox
377 Возвращает AssetRowValue.ToSharedRef()
```

<a id="sym-216706"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::CreatePathTooltip

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 380 · function

```
TSharedRef<SToolTip> FAudioPropertiesSheetAssetTreeNodeBuilder::CreatePathTooltip(const UObject * TargetObject)
```

AST · строки 380–398

```
382 Объявляет — FText OwnerTooltip = LOCTEXT("AudioPropertiesSheetNodeDetailsHeaderTooltip", "None");
384 Если (TargetObject)
386   Если (TargetObject->GetPackage())
388     Записывает в OwnerTooltip значение FText::FromString(TargetObject->GetPackage()->GetPathName())
393 Возвращает SNew(SToolTip) [ SNew(STextBlock) .Text(OwnerTooltip) ]
```

<a id="sym-216707"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnUseSelected

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 400 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnUseSelected()
```

AST с фрагментами · строки 400–417

```
402 Объявляет — TArray<FAssetData> SelectedAssets;
403 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
405 Если (SelectedAssets.Num() > 0)
407   Если (!FilterParentAssetForPicking(SelectedAssets[0]))
409     Вызывает OnParentAssetSelected(SelectedAssets[0])
411   Иначе
413     Вызывает UE_LOGF(LogAudioPropertiesEditor, Log, "Trying to select invalid Audio Properties Sheet parent from content browser")
```

<a id="sym-216708"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 419 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo(UObject * AssetToBrowseTo)
```

AST · строки 419–424

```
421 Объявляет — TArray<UObject*> AssetsToBrowseTo;
422 Вызывает AssetsToBrowseTo.Add(AssetToBrowseTo)
423 Вызывает GEditor->SyncBrowserToObjects(AssetsToBrowseTo)
```

<a id="sym-216709"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::FilterParentAssetForPicking

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 426 · function

```
bool FAudioPropertiesSheetAssetTreeNodeBuilder::FilterParentAssetForPicking(const FAssetData & InAssetData)
```

AST · строки 426–464

```
428 Если (InAssetData.GetClass() == UAudioPropertiesSheetAsset::StaticClass())
430   Объявляет — TArray<UPackage*> OuterPackages;
431   Вызывает ChildPtrToThisContainer->GetOuterPackages(OuterPackages)
433   Перебор — for (const UPackage* Package : OuterPackages)
435     Если (Package->GetOutermost() == InAssetData.GetPackage())
438       Возвращает true
442   Если (const UAudioPropertiesSheetAsset* PropertiesSheetAssetPtr = Cast<UAudioPropertiesSheetAsset>(InAssetData.GetAsset()))
444     Объявляет — TArray<UObject*> ContainerObjects;
445     Вызывает ChildPtrToThisContainer->GetOuterObjects(ContainerObjects)
447     Перебор — for (const UObject* Object : ContainerObjects)
449       Если (const UAudioPropertiesSheetAsset* PropertyOwner = Cast<UAudioPropertiesSheetAsset>(Object))
451         Если (AudioPropertiesUtils::IsSheetInInheritanceTree(*PropertiesSheetAssetPtr, PropertyOwner))
453           Возвращает true
460   Возвращает false
463 Возвращает true
```

<a id="sym-216710"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentAssetSelected

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 466 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentAssetSelected(const FAssetData & AssetData)
```

AST · строки 466–472

```
468 Вызывает ChildPtrToThisContainer->SetValueFromFormattedString(AssetData.IsValid() ? AssetData.GetAsset()->GetPathName() : TEXT("None"))
469 Вызывает ChildPtrToThisContainer->NotifyPostChange(EPropertyChangeType::ValueSet)
470 Вызывает ChildPtrToThisContainer->RequestRebuildChildren()
471 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-216711"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentCleared

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 474 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentCleared()
```

AST · строки 474–480

```
476 Вызывает ChildPtrToThisContainer->SetValueFromFormattedString(TEXT("None"))
477 Вызывает ChildPtrToThisContainer->NotifyPostChange(EPropertyChangeType::ValueSet)
478 Вызывает ChildPtrToThisContainer->RequestRebuildChildren()
479 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-216712"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnAssetPickerClosed

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.cpp, строка 482 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnAssetPickerClosed()
```

AST · строки 482–485

```
484 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-216713"></a>

## FAudioPropertiesSheetDetails::MakeInstance

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAudioPropertiesSheetDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0217.md#sym-216685)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-216714"></a>

## FAudioPropertiesSheetDetails::CustomizeHeader

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 20 · prototype

```
void FAudioPropertiesSheetDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0217.md#sym-216686)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-216715"></a>

## FAudioPropertiesSheetDetails::CustomizeChildren

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 21 · prototype

```
void FAudioPropertiesSheetDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0217.md#sym-216687)

<a id="sym-216716"></a>

## FAudioPropertiesSheetBagNodeBuilder::FAudioPropertiesSheetBagNodeBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 29 · prototype

```
FAudioPropertiesSheetBagNodeBuilder::FAudioPropertiesSheetBagNodeBuilder(TSharedPtr<IPropertyHandle> InPropertySheetStructHandle,TSharedPtr<IPropertyUtilities> InPropertyUtils,FAudioPropertiesSheet * InLeafMostSheet=nullptr)
```

[Разбор связанной реализации](symbols-0217.md#sym-216688)

<a id="sym-216717"></a>

## FAudioPropertiesSheetBagNodeBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 35 · prototype

```
void FAudioPropertiesSheetBagNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216692)

<a id="sym-216718"></a>

## FAudioPropertiesSheetBagNodeBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 36 · prototype

```
void FAudioPropertiesSheetBagNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216689)

<a id="sym-216719"></a>

## FAudioPropertiesSheetBagNodeBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 38 · prototype

```
FName FAudioPropertiesSheetBagNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216690)

<a id="sym-216720"></a>

## FAudioPropertiesSheetBagNodeBuilder::OnParentAssetPropertyOverrideChange

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 40 · prototype

```
void FAudioPropertiesSheetBagNodeBuilder::OnParentAssetPropertyOverrideChange(const FProperty & TargetProperty,bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0217.md#sym-216691)

<a id="sym-216721"></a>

## FAudioPropertiesSheetBagNodeBuilder::AddParentTreePropertyBags

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 44 · prototype

```
void FAudioPropertiesSheetBagNodeBuilder::AddParentTreePropertyBags(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216693)

<a id="sym-216722"></a>

## FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 46 · prototype

```
TSharedRef<SWidget> FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216694)

<a id="sym-216723"></a>

## FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 47 · prototype

```
TSharedRef<SWidget> FAudioPropertiesSheetBagNodeBuilder::BuildHeaderRowValue()
```

[Разбор связанной реализации](symbols-0217.md#sym-216695)

<a id="sym-216724"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::FAudioPropertiesSheetAssetTreeNodeBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 63 · prototype

```
FAudioPropertiesSheetAssetTreeNodeBuilder::FAudioPropertiesSheetAssetTreeNodeBuilder(TSharedPtr<IPropertyHandle> InPropertySheetStructHandle,TSharedPtr<IPropertyHandle> InChildPtrToThisContainer,FAudioPropertiesSheet * InLeafMostSheet=nullptr,bool InIsLeaf=false)
```

[Разбор связанной реализации](symbols-0217.md#sym-216696)

<a id="sym-216725"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 69 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216697)

<a id="sym-216726"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 70 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216698)

<a id="sym-216727"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::SetOnRebuildChildren

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 72 · function

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-216728"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 74 · prototype

```
FName FAudioPropertiesSheetAssetTreeNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216700)

<a id="sym-216729"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 79 · prototype

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildParentPickerWidget()
```

[Разбор связанной реализации](symbols-0217.md#sym-216701)

<a id="sym-216730"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 80 · prototype

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216703)

<a id="sym-216731"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 81 · prototype

```
TSharedRef<SWidget> FAudioPropertiesSheetAssetTreeNodeBuilder::BuildHeaderRowValue(const UObject * PropertyOwner,const bool InBuildAssetPicker)
```

[Разбор связанной реализации](symbols-0217.md#sym-216705)

<a id="sym-216732"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::CreatePathTooltip

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 82 · prototype

```
TSharedRef<SToolTip> FAudioPropertiesSheetAssetTreeNodeBuilder::CreatePathTooltip(const UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0217.md#sym-216706)

<a id="sym-216733"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::AddParentNode

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 84 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::AddParentNode(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216699)

<a id="sym-216734"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::FilterParentAssetForPicking

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 93 · prototype

```
bool FAudioPropertiesSheetAssetTreeNodeBuilder::FilterParentAssetForPicking(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216709)

Комментарий исходника

```
asset browsing/picking delegates
```

<a id="sym-216735"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentAssetSelected

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 94 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216710)

<a id="sym-216736"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentCleared

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 95 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnParentCleared()
```

[Разбор связанной реализации](symbols-0217.md#sym-216711)

<a id="sym-216737"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnAssetPickerClosed

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 96 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnAssetPickerClosed()
```

[Разбор связанной реализации](symbols-0217.md#sym-216712)

<a id="sym-216738"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnUseSelected

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 97 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnUseSelected()
```

[Разбор связанной реализации](symbols-0217.md#sym-216707)

<a id="sym-216739"></a>

## FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/AudioPropertiesSheetDetails.h, строка 98 · prototype

```
void FAudioPropertiesSheetAssetTreeNodeBuilder::OnBrowseTo(UObject * AssetToBrowseTo)
```

[Разбор связанной реализации](symbols-0217.md#sym-216708)

<a id="sym-216740"></a>

## FAudioPropertiesDetailArrayBuilder::FAudioPropertiesDetailArrayBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 8 · function

```
FAudioPropertiesDetailArrayBuilder::FAudioPropertiesDetailArrayBuilder(const TSharedRef<IPropertyHandle> & InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader,bool InDisplayResetToDefault,bool InDisplayElementNum)
```

AST · строки 8–12

```
9 Инициализирует — : FDetailArrayBuilder(InBaseProperty, InGenerateHeader, InDisplayResetToDefault, InDisplayElementNum) , PropertySheetPropertyHandle(InPropertySheetHandle) , PropertyOwnerObject(InPropertyOwner)
12 Пустое тело функции.
```

<a id="sym-216741"></a>

## FAudioPropertiesDetailArrayBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 14 · function

```
void FAudioPropertiesDetailArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 14–56

```
16 Вызывает FDetailArrayBuilder::GenerateHeaderRowContent(NodeRow)
18 Объявляет — TSharedPtr<IPropertyHandle> ArrayPropertyHandle = GetPropertyHandle();
19 Объявляет — TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
21 Объявляет — const TAttribute<bool> ShouldValueContentBeEnabled = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailArrayBuilder::IsEnabled);
23 Операция — NodeRow .NameContent() [ AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget(ArrayPropertyHandle, PropertySheetPropertyHandle, {PropertyOwner}) ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ ArrayPropertyHandle->CreatePropertyValueWidget() ] ]
38 Вызывает SetUpEditCondition(NodeRow)
40 Если (GetShouldDisplayResetToDefault())
42   Объявляет — TSharedPtr<SResetToDefaultMenu> ResetToDefaultMenu;
44   Операция — NodeRow.ResetToDefaultContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ SAssignNew(ResetToDefaultMenu, SResetToDefaultMenu) ] ]
54   Вызывает ResetToDefaultMenu->AddProperty(GetPropertyHandle().ToSharedRef())
```

<a id="sym-216742"></a>

## FAudioPropertiesDetailArrayBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 58 · function

```
void FAudioPropertiesDetailArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 58–74

```
60 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayPropertyHandle = GetPropertyHandle()->AsArray();
61 Вызывает check(ArrayPropertyHandle)
63 Объявляет — TAttribute<bool> ShouldArrayChildrenBeEnabled = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailArrayBuilder::IsEnabled);
64 Объявляет — uint32 NumChildren = 0;
65 Вызывает ArrayPropertyHandle->GetNumElements( NumChildren )
67 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
69   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayPropertyHandle->GetElement( ChildIndex );
71   Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ElementHandle);
72   Вызывает Row.IsEnabled(ShouldArrayChildrenBeEnabled)
```

<a id="sym-216743"></a>

## FAudioPropertiesDetailArrayBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 76 · function

```
bool FAudioPropertiesDetailArrayBuilder::IsEnabled() const
```

AST · строки 76–85

```
78 Объявляет — const TSharedPtr<IPropertyHandle> ArrayPropertyHandle = GetPropertyHandle();
79 Объявляет — const TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
80 Объявляет — const bool bEditableProperty = ArrayPropertyHandle->IsEditable();
81 Объявляет — const bool bHeaderRowEditConditionValue = GetHeaderRowEditConditionValue();
82 Объявляет — const bool bShouldParseProperty = AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(PropertyOwner, ArrayPropertyHandle);
84 Возвращает bEditableProperty && bHeaderRowEditConditionValue && !bShouldParseProperty
```

<a id="sym-216744"></a>

## FAudioPropertiesDetailArrayBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 87 · function

```
bool FAudioPropertiesDetailArrayBuilder::GetHeaderRowEditConditionValue() const
```

AST · строки 87–101

```
89 Объявляет — bool bIsPropertyNegated = false;
90 Объявляет — const FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
92 Если (!EditCondition)
94   Возвращает true
97 Объявляет — const TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
98 Объявляет — bool EditConditionValue = PropertyOwner ? EditCondition->GetPropertyValue_InContainer(PropertyOwner) : true;
99 Возвращает bIsPropertyNegated ? !EditConditionValue : EditConditionValue
```

<a id="sym-216745"></a>

## FAudioPropertiesDetailArrayBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 103 · function

```
void FAudioPropertiesDetailArrayBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

AST · строки 103–113

```
105 Объявляет — bool bIsPropertyNegated = false;
106 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
108 Если (EditCondition)
110   Объявляет — const bool ValueToSet = bIsPropertyNegated ? !bValue : bValue;
111   Вызывает EditCondition->SetPropertyValue_InContainer(PropertyOwnerObject.Get(), ValueToSet)
```

<a id="sym-216746"></a>

## FAudioPropertiesDetailArrayBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.cpp, строка 115 · function

```
void FAudioPropertiesDetailArrayBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

AST · строки 115–144

```
117 Объявляет — const TSharedPtr<IPropertyHandle> ArrayPropertyHandle = GetPropertyHandle();
119 Объявляет — const FString EditCondStr = ArrayPropertyHandle->GetMetaData(AudioPropertiesDetailsInjectorUtils::EditConditionPropertyMetadata);
121 Если (EditCondStr.IsEmpty())
123   Завершает вызов без значения
126 Объявляет — bool bIsPropertyNegated = false;
127 Объявляет — const FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
129 Если (!EditCondition)
131   Завершает вызов без значения
134 Если (!EditCondition->HasMetaData(AudioPropertiesDetailsInjectorUtils::InlineEditConditionTogglePropertyMetadata))
136   Завершает вызов без значения
139 Объявляет — const TAttribute<bool> NodeRowEditCondition = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailArrayBuilder::GetHeaderRowEditConditionValue);
140 Объявляет — const FOnBooleanValueChanged OnEditConditionValueChanged = FOnBooleanValueChanged::CreateSP(this , &FAudioPropertiesDetailArrayBuilder::OnHeaderRowEditConditionValueChanged);
142 Вызывает NodeRow.EditCondition(NodeRowEditCondition, OnEditConditionValueChanged)
```

<a id="sym-216747"></a>

## FAudioPropertiesDetailArrayBuilder::FAudioPropertiesDetailArrayBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 10 · prototype

```
FAudioPropertiesDetailArrayBuilder::FAudioPropertiesDetailArrayBuilder(const TSharedRef<IPropertyHandle> & InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader=true,bool InDisplayResetToDefault=true,bool InDisplayElementNum=true)
```

[Разбор связанной реализации](symbols-0217.md#sym-216740)

<a id="sym-216748"></a>

## FAudioPropertiesDetailArrayBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 12 · prototype

```
void FAudioPropertiesDetailArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216741)

<a id="sym-216749"></a>

## FAudioPropertiesDetailArrayBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 15 · prototype

```
void FAudioPropertiesDetailArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216742)

<a id="sym-216750"></a>

## FAudioPropertiesDetailArrayBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 17 · prototype

```
bool FAudioPropertiesDetailArrayBuilder::IsEnabled() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216743)

<a id="sym-216751"></a>

## FAudioPropertiesDetailArrayBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 18 · prototype

```
bool FAudioPropertiesDetailArrayBuilder::GetHeaderRowEditConditionValue() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216744)

<a id="sym-216752"></a>

## FAudioPropertiesDetailArrayBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 19 · prototype

```
void FAudioPropertiesDetailArrayBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216745)

<a id="sym-216753"></a>

## FAudioPropertiesDetailArrayBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailArrayBuilder.h, строка 20 · prototype

```
void FAudioPropertiesDetailArrayBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216746)

<a id="sym-216754"></a>

## FAudioPropertiesDetailNestedNodesBuilder::FAudioPropertiesDetailNestedNodesBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 11 · function

```
FAudioPropertiesDetailNestedNodesBuilder::FAudioPropertiesDetailNestedNodesBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader,bool InDisplayResetToDefault)
```

AST · строки 11–23

```
12 Инициализирует — : BasePropertyHandle( InBaseProperty ) , PropertySheetPropertyHandle(InPropertySheetHandle) , PropertyOwnerObject(InPropertyOwner) , bGenerateHeader( InGenerateHeader) , bDisplayResetToDefault(InDisplayResetToDefault)
18 Объявляет — uint32 NumChildren = 0;
19 Вызывает BasePropertyHandle->GetNumChildren(NumChildren)
20 Вызывает ensureAlwaysMsgf(NumChildren > 0, TEXT("Customizing property handle with no children"))
22 Вызывает BasePropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-216755"></a>

## FAudioPropertiesDetailNestedNodesBuilder::SetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 25 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в DisplayName значение InDisplayName
```

<a id="sym-216756"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 30 · function

```
FName FAudioPropertiesDetailNestedNodesBuilder::GetName() const
```

AST · строки 30–33

```
32 Возвращает BasePropertyHandle->GetProperty()->GetFName()
```

<a id="sym-216757"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 35 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 35–83

```
37 Если (bGenerateHeader)
39   Объявляет — const TAttribute<bool> ShouldValueContentBeEnabled = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailNestedNodesBuilder::IsEnabled);
41   Объявляет — FUIAction CopyAction;
42   Объявляет — FUIAction PasteAction;
43   Вызывает BasePropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
44   Объявляет — TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
46   Вызывает NodeRow .FilterString(!DisplayName.IsEmpty() ? DisplayName : BasePropertyHandle->GetPropertyDisplayName()) .NameContent() [ AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget(BasePropertyHandle, PropertySheetPropertyHandle, {PropertyOwner}) ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ BasePropertyHandle->CreatePropertyValueWidget() ] ] .CopyAction(CopyAction) .PasteAction(PasteAction)
64   Если (bDisplayResetToDefault)
66     Объявляет — TSharedPtr<SResetToDefaultMenu> ResetToDefaultMenu;
68     Операция — NodeRow.ResetToDefaultContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ SAssignNew(ResetToDefaultMenu, SResetToDefaultMenu) ] ]
78     Вызывает ResetToDefaultMenu->AddProperty(BasePropertyHandle)
81   Вызывает SetUpEditCondition(NodeRow)
```

<a id="sym-216758"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 85 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 85–102

```
87 Объявляет — uint32 NumChildren = 0;
88 Вызывает BasePropertyHandle->GetNumChildren( NumChildren )
90 Объявляет — TAttribute<bool> ShouldSetChildrenBeEnabled = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailNestedNodesBuilder::IsEnabled);
92 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
94   Объявляет — TSharedPtr<IPropertyHandle> ElementHandle = BasePropertyHandle->GetChildHandle(ChildIndex);
96   Если (ElementHandle.IsValid())
98     Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ElementHandle.ToSharedRef());
99     Вызывает Row.IsEnabled(ShouldSetChildrenBeEnabled)
```

<a id="sym-216759"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 104 · function

```
TSharedPtr<IPropertyHandle> FAudioPropertiesDetailNestedNodesBuilder::GetPropertyHandle() const
```

AST · строки 104–107

```
106 Возвращает BasePropertyHandle
```

<a id="sym-216760"></a>

## FAudioPropertiesDetailNestedNodesBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 109 · function

```
bool FAudioPropertiesDetailNestedNodesBuilder::IsEnabled() const
```

AST · строки 109–117

```
111 Объявляет — TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
112 Объявляет — const bool bEditableProperty = BasePropertyHandle->IsEditable();
113 Объявляет — const bool bHeaderRowEditConditionValue = GetHeaderRowEditConditionValue();
114 Объявляет — const bool bShouldParseProperty = AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(PropertyOwner, BasePropertyHandle);
116 Возвращает bEditableProperty && bHeaderRowEditConditionValue && !bShouldParseProperty
```

<a id="sym-216761"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 119 · function

```
bool FAudioPropertiesDetailNestedNodesBuilder::GetHeaderRowEditConditionValue() const
```

AST · строки 119–132

```
121 Объявляет — bool bIsPropertyNegated = false;
122 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
124 Если (!EditCondition)
126   Возвращает true
129 Объявляет — bool EditConditionValue = PropertyOwnerObject.Get() ? EditCondition->GetPropertyValue_InContainer(PropertyOwnerObject.Get()) : true;
130 Возвращает bIsPropertyNegated ? !EditConditionValue : EditConditionValue
```

<a id="sym-216762"></a>

## FAudioPropertiesDetailNestedNodesBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 134 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

AST · строки 134–144

```
136 Объявляет — bool bIsPropertyNegated = false;
137 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
139 Если (EditCondition)
141   Объявляет — const bool ValueToSet = bIsPropertyNegated ? !bValue : bValue;
142   Вызывает EditCondition->SetPropertyValue_InContainer(PropertyOwnerObject.Get(), ValueToSet)
```

<a id="sym-216763"></a>

## FAudioPropertiesDetailNestedNodesBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.cpp, строка 146 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

AST · строки 146–174

```
148 Объявляет — TSharedPtr<IPropertyHandle> ArrayPropertyHandle = GetPropertyHandle();
150 Объявляет — const FString EditCondStr = ArrayPropertyHandle->GetMetaData(AudioPropertiesDetailsInjectorUtils::EditConditionPropertyMetadata);
152 Если (EditCondStr.IsEmpty())
154   Завершает вызов без значения
157 Объявляет — bool bIsPropertyNegated = false;
158 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
160 Если (!EditCondition)
162   Завершает вызов без значения
165 Если (!EditCondition->HasMetaData(AudioPropertiesDetailsInjectorUtils::InlineEditConditionTogglePropertyMetadata))
167   Завершает вызов без значения
170 Объявляет — const TAttribute<bool> NodeRowEditCondition = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailNestedNodesBuilder::GetHeaderRowEditConditionValue);
171 Объявляет — const FOnBooleanValueChanged OnEditConditionValueChanged = FOnBooleanValueChanged::CreateSP(this , &FAudioPropertiesDetailNestedNodesBuilder::OnHeaderRowEditConditionValueChanged);
173 Вызывает NodeRow.EditCondition(NodeRowEditCondition, OnEditConditionValueChanged)
```

<a id="sym-216764"></a>

## FAudioPropertiesDetailNestedNodesBuilder::FAudioPropertiesDetailNestedNodesBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 11 · prototype

```
FAudioPropertiesDetailNestedNodesBuilder::FAudioPropertiesDetailNestedNodesBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader=true,bool InDisplayResetToDefault=true)
```

[Разбор связанной реализации](symbols-0217.md#sym-216754)

<a id="sym-216765"></a>

## FAudioPropertiesDetailNestedNodesBuilder::RequiresTick

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 13 · function

```
bool FAudioPropertiesDetailNestedNodesBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–13

```
13 Возвращает false
```

<a id="sym-216766"></a>

## FAudioPropertiesDetailNestedNodesBuilder::Tick

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 14 · function

```
void FAudioPropertiesDetailNestedNodesBuilder::Tick(float DeltaTime)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-216767"></a>

## FAudioPropertiesDetailNestedNodesBuilder::SetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 16 · prototype

```
void FAudioPropertiesDetailNestedNodesBuilder::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0217.md#sym-216755)

<a id="sym-216768"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 17 · prototype

```
FName FAudioPropertiesDetailNestedNodesBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216756)

<a id="sym-216769"></a>

## FAudioPropertiesDetailNestedNodesBuilder::InitiallyCollapsed

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 19 · function

```
bool FAudioPropertiesDetailNestedNodesBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-216770"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 21 · prototype

```
void FAudioPropertiesDetailNestedNodesBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216757)

<a id="sym-216771"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 22 · prototype

```
void FAudioPropertiesDetailNestedNodesBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216758)

<a id="sym-216772"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 24 · prototype

```
TSharedPtr<IPropertyHandle> FAudioPropertiesDetailNestedNodesBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216759)

<a id="sym-216773"></a>

## FAudioPropertiesDetailNestedNodesBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 27 · prototype

```
bool FAudioPropertiesDetailNestedNodesBuilder::IsEnabled() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216760)

<a id="sym-216774"></a>

## FAudioPropertiesDetailNestedNodesBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 28 · prototype

```
bool FAudioPropertiesDetailNestedNodesBuilder::GetHeaderRowEditConditionValue() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216761)

<a id="sym-216775"></a>

## FAudioPropertiesDetailNestedNodesBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 29 · prototype

```
void FAudioPropertiesDetailNestedNodesBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216762)

<a id="sym-216776"></a>

## FAudioPropertiesDetailNestedNodesBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailNestedNodesBuilder.h, строка 30 · prototype

```
void FAudioPropertiesDetailNestedNodesBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216763)

<a id="sym-216777"></a>

## FAudioPropertiesDetailSetBuilder::FAudioPropertiesDetailSetBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 10 · function

```
FAudioPropertiesDetailSetBuilder::FAudioPropertiesDetailSetBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader,bool InDisplayResetToDefault,bool InDisplayElementNum)
```

AST · строки 10–25

```
11 Инициализирует — : SetPropertyHandle( InBaseProperty->AsSet() ) , BasePropertyHandle( InBaseProperty ) , PropertySheetPropertyHandle(InPropertySheetHandle) , PropertyOwnerObject(InPropertyOwner) , bGenerateHeader( InGenerateHeader) , bDisplayResetToDefault(InDisplayResetToDefault) , bDisplayElementNum(InDisplayElementNum)
19 Вызывает check( SetPropertyHandle.IsValid() )
21 Объявляет — FSimpleDelegate OnNumChildrenChanged = FSimpleDelegate::CreateRaw( this, &FAudioPropertiesDetailSetBuilder::OnNumChildrenChanged );
22 Записывает в OnNumElementsChangedHandle значение SetPropertyHandle->SetOnNumElementsChanged( OnNumChildrenChanged )
24 Вызывает BasePropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-216778"></a>

## FAudioPropertiesDetailSetBuilder::~FAudioPropertiesDetailSetBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 27 · function

```
FAudioPropertiesDetailSetBuilder::~FAudioPropertiesDetailSetBuilder()
```

Передаёт управление SetPropertyHandle->UnregisterOnNumElementsChanged с аргументами OnNumElementsChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetPropertyHandle->UnregisterOnNumElementsChanged(OnNumElementsChangedHandle)
```

<a id="sym-216779"></a>

## FAudioPropertiesDetailSetBuilder::SetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 32 · function

```
void FAudioPropertiesDetailSetBuilder::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в DisplayName значение InDisplayName
```

<a id="sym-216780"></a>

## FAudioPropertiesDetailSetBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 37 · function

```
FName FAudioPropertiesDetailSetBuilder::GetName() const
```

AST · строки 37–40

```
39 Возвращает BasePropertyHandle->GetProperty()->GetFName()
```

<a id="sym-216781"></a>

## FAudioPropertiesDetailSetBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 42 · function

```
void FAudioPropertiesDetailSetBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 42–100

```
44 Если (bGenerateHeader)
46   Объявляет — const TAttribute<bool> ShouldValueContentBeEnabled = TAttribute<bool>::CreateSP<>(this, &FAudioPropertiesDetailSetBuilder::IsEnabled);
48   Объявляет — TSharedPtr<SHorizontalBox> ContentHorizontalBox;
49   Вызывает SAssignNew(ContentHorizontalBox, SHorizontalBox)
50   Если (bDisplayElementNum)
52     Операция — ContentHorizontalBox->AddSlot() [ BasePropertyHandle->CreatePropertyValueWidget() ]
58   Объявляет — FUIAction CopyAction;
59   Объявляет — FUIAction PasteAction;
60   Вызывает BasePropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
61   Объявляет — TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
63   Вызывает NodeRow .FilterString(!DisplayName.IsEmpty() ? DisplayName : BasePropertyHandle->GetPropertyDisplayName()) .NameContent() [ AudioPropertiesDetailsInjectorUtils::CreateOverriddenPropertyNameWidget(BasePropertyHandle, PropertySheetPropertyHandle, {PropertyOwner}) ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ BasePropertyHandle->CreatePropertyValueWidget() ] ] .CopyAction(CopyAction) .PasteAction(PasteAction)
81   Если (bDisplayResetToDefault)
83     Объявляет — TSharedPtr<SResetToDefaultMenu> ResetToDefaultMenu;
85     Операция — NodeRow.ResetToDefaultContent() [ SNew(SHorizontalBox) .IsEnabled(ShouldValueContentBeEnabled) + SHorizontalBox::Slot() [ SAssignNew(ResetToDefaultMenu, SResetToDefaultMenu) ] ]
95     Вызывает ResetToDefaultMenu->AddProperty(BasePropertyHandle)
98   Вызывает SetUpEditCondition(NodeRow)
```

<a id="sym-216782"></a>

## FAudioPropertiesDetailSetBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 102 · function

```
void FAudioPropertiesDetailSetBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 102–115

```
104 Объявляет — uint32 NumChildren = 0;
105 Вызывает SetPropertyHandle->GetNumElements( NumChildren )
107 Объявляет — TAttribute<bool> ShouldSetChildrenBeEnabled = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailSetBuilder::IsEnabled);
109 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
111   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = SetPropertyHandle->GetElement( ChildIndex );
112   Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ElementHandle);
113   Вызывает Row.IsEnabled(ShouldSetChildrenBeEnabled)
```

<a id="sym-216783"></a>

## FAudioPropertiesDetailSetBuilder::GetPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 117 · function

```
TSharedPtr<IPropertyHandle> FAudioPropertiesDetailSetBuilder::GetPropertyHandle() const
```

AST · строки 117–120

```
119 Возвращает BasePropertyHandle
```

<a id="sym-216784"></a>

## FAudioPropertiesDetailSetBuilder::OnNumChildrenChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 122 · function

```
void FAudioPropertiesDetailSetBuilder::OnNumChildrenChanged() const
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-216785"></a>

## FAudioPropertiesDetailSetBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 127 · function

```
bool FAudioPropertiesDetailSetBuilder::IsEnabled() const
```

AST · строки 127–135

```
129 Объявляет — TObjectPtr<UObject> PropertyOwner = PropertyOwnerObject.Get();
130 Объявляет — const bool bEditableProperty = BasePropertyHandle->IsEditable();
131 Объявляет — const bool bHeaderRowEditConditionValue = GetHeaderRowEditConditionValue();
132 Объявляет — const bool bShouldParseProperty = AudioPropertiesDetailsInjectorUtils::ShouldParseProperty(PropertyOwner, BasePropertyHandle);
134 Возвращает bEditableProperty && bHeaderRowEditConditionValue && !bShouldParseProperty
```

<a id="sym-216786"></a>

## FAudioPropertiesDetailSetBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 137 · function

```
bool FAudioPropertiesDetailSetBuilder::GetHeaderRowEditConditionValue() const
```

AST · строки 137–150

```
139 Объявляет — bool bIsPropertyNegated = false;
140 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
142 Если (!EditCondition)
144   Возвращает true
147 Объявляет — bool EditConditionValue = PropertyOwnerObject.Get() ? EditCondition->GetPropertyValue_InContainer(PropertyOwnerObject.Get()) : true;
148 Возвращает bIsPropertyNegated ? !EditConditionValue : EditConditionValue
```

<a id="sym-216787"></a>

## FAudioPropertiesDetailSetBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 152 · function

```
void FAudioPropertiesDetailSetBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

AST · строки 152–162

```
154 Объявляет — bool bIsPropertyNegated = false;
155 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
157 Если (EditCondition)
159   Объявляет — const bool ValueToSet = bIsPropertyNegated ? !bValue : bValue;
160   Вызывает EditCondition->SetPropertyValue_InContainer(PropertyOwnerObject.Get(), ValueToSet)
```

<a id="sym-216788"></a>

## FAudioPropertiesDetailSetBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.cpp, строка 164 · function

```
void FAudioPropertiesDetailSetBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

AST · строки 164–192

```
166 Объявляет — TSharedPtr<IPropertyHandle> ArrayPropertyHandle = GetPropertyHandle();
168 Объявляет — const FString EditCondStr = ArrayPropertyHandle->GetMetaData(AudioPropertiesDetailsInjectorUtils::EditConditionPropertyMetadata);
170 Если (EditCondStr.IsEmpty())
172   Завершает вызов без значения
175 Объявляет — bool bIsPropertyNegated = false;
176 Объявляет — FBoolProperty* EditCondition = PropertyCustomizationHelpers::GetEditConditionProperty(GetPropertyHandle()->GetProperty(), bIsPropertyNegated);
178 Если (!EditCondition)
180   Завершает вызов без значения
183 Если (!EditCondition->HasMetaData(AudioPropertiesDetailsInjectorUtils::InlineEditConditionTogglePropertyMetadata))
185   Завершает вызов без значения
188 Объявляет — const TAttribute<bool> NodeRowEditCondition = TAttribute<bool>::CreateSP(this, &FAudioPropertiesDetailSetBuilder::GetHeaderRowEditConditionValue);
189 Объявляет — const FOnBooleanValueChanged OnEditConditionValueChanged = FOnBooleanValueChanged::CreateSP(this , &FAudioPropertiesDetailSetBuilder::OnHeaderRowEditConditionValueChanged);
191 Вызывает NodeRow.EditCondition(NodeRowEditCondition, OnEditConditionValueChanged)
```

<a id="sym-216789"></a>

## FAudioPropertiesDetailSetBuilder::FAudioPropertiesDetailSetBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 11 · prototype

```
FAudioPropertiesDetailSetBuilder::FAudioPropertiesDetailSetBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TSharedRef<IPropertyHandle> & InPropertySheetHandle,TWeakObjectPtr<UObject> InPropertyOwner,bool InGenerateHeader=true,bool InDisplayResetToDefault=true,bool InDisplayElementNum=true)
```

[Разбор связанной реализации](symbols-0217.md#sym-216777)

<a id="sym-216790"></a>

## FAudioPropertiesDetailSetBuilder::~FAudioPropertiesDetailSetBuilder

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 12 · prototype

```
FAudioPropertiesDetailSetBuilder::~FAudioPropertiesDetailSetBuilder()
```

[Разбор связанной реализации](symbols-0217.md#sym-216778)

<a id="sym-216791"></a>

## FAudioPropertiesDetailSetBuilder::RequiresTick

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 14 · function

```
bool FAudioPropertiesDetailSetBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–14

```
14 Возвращает false
```

<a id="sym-216792"></a>

## FAudioPropertiesDetailSetBuilder::Tick

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 15 · function

```
void FAudioPropertiesDetailSetBuilder::Tick(float DeltaTime)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-216793"></a>

## FAudioPropertiesDetailSetBuilder::SetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 17 · prototype

```
void FAudioPropertiesDetailSetBuilder::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0217.md#sym-216779)

<a id="sym-216794"></a>

## FAudioPropertiesDetailSetBuilder::GetName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 18 · prototype

```
FName FAudioPropertiesDetailSetBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216780)

<a id="sym-216795"></a>

## FAudioPropertiesDetailSetBuilder::InitiallyCollapsed

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 20 · function

```
bool FAudioPropertiesDetailSetBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-216796"></a>

## FAudioPropertiesDetailSetBuilder::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 22 · prototype

```
void FAudioPropertiesDetailSetBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216781)

<a id="sym-216797"></a>

## FAudioPropertiesDetailSetBuilder::GenerateChildContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 23 · prototype

```
void FAudioPropertiesDetailSetBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0217.md#sym-216782)

<a id="sym-216798"></a>

## FAudioPropertiesDetailSetBuilder::GetPropertyHandle

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 25 · prototype

```
TSharedPtr<IPropertyHandle> FAudioPropertiesDetailSetBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216783)

<a id="sym-216799"></a>

## FAudioPropertiesDetailSetBuilder::SetOnRebuildChildren

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 28 · function

```
void FAudioPropertiesDetailSetBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-216800"></a>

## FAudioPropertiesDetailSetBuilder::OnNumChildrenChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 29 · prototype

```
void FAudioPropertiesDetailSetBuilder::OnNumChildrenChanged() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216784)

<a id="sym-216801"></a>

## FAudioPropertiesDetailSetBuilder::IsEnabled

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 32 · prototype

```
bool FAudioPropertiesDetailSetBuilder::IsEnabled() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216785)

<a id="sym-216802"></a>

## FAudioPropertiesDetailSetBuilder::GetHeaderRowEditConditionValue

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 33 · prototype

```
bool FAudioPropertiesDetailSetBuilder::GetHeaderRowEditConditionValue() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216786)

<a id="sym-216803"></a>

## FAudioPropertiesDetailSetBuilder::OnHeaderRowEditConditionValueChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 34 · prototype

```
void FAudioPropertiesDetailSetBuilder::OnHeaderRowEditConditionValueChanged(bool bValue) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216787)

<a id="sym-216804"></a>

## FAudioPropertiesDetailSetBuilder::SetUpEditCondition

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/CustomNodeBuilders/AudioPropertiesDetailSetBuilder.h, строка 35 · prototype

```
void FAudioPropertiesDetailSetBuilder::SetUpEditCondition(FDetailWidgetRow & NodeRow) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216788)

<a id="sym-216805"></a>

## InstancedAudioPropertyBagDetailsPrivate::GetPropertyID

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 28 · function

```
FGuid InstancedAudioPropertyBagDetailsPrivate::GetPropertyID(const FAudioPropertiesSheet & InLeafMostPropertySheet,TSharedPtr<IPropertyHandle> InProperty)
```

AST · строки 28–54

```
30 Если (!InProperty)
32   Возвращает FGuid()
35 Объявляет — auto FindPropertyID = [](const FAudioPropertiesSheet& PropertySheet, const FName& PropertyName) -> FGuid { if (const FPropertyBagPropertyDesc* PropertyDesc = PropertySheet.Properties.FindPropertyDescByName(PropertyName)) { return PropertyDesc->ID; } return FGuid(); };
44 Объявляет — const FName PropertyName = InProperty->GetProperty()->GetFName();
47 Если (TObjectPtr<const UAudioPropertiesSheetAsset> OwningSheet = InLeafMostPropertySheet.FindClosestParentWithProperty(*InProperty->GetProperty()).Value)
49   Возвращает InLeafMostPropertySheet.IsPropertyOverridden(*InProperty->GetProperty()) ? FindPropertyID(InLeafMostPropertySheet, PropertyName) : FindPropertyID(OwningSheet->PropertiesSheet, PropertyName)
53 Возвращает FindPropertyID(InLeafMostPropertySheet, PropertyName)
```

<a id="sym-216806"></a>

## InstancedAudioPropertyBagDetailsPrivate::GetPropertyID::__anonc6973ef10102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 36 · function

```
FGuid InstancedAudioPropertyBagDetailsPrivate::GetPropertyID::__anonc6973ef10102(const FAudioPropertiesSheet& PropertySheet, const FName& PropertyName)
```

Лямбда AST · строки 36–42

```
35 Захват лямбды — []
37 Если (const FPropertyBagPropertyDesc* PropertyDesc = PropertySheet.Properties.FindPropertyDescByName(PropertyName))
39   Возвращает PropertyDesc->ID
41 Возвращает FGuid()
```

<a id="sym-216807"></a>

## FInstancedAudioPropertyBagDetails::FInstancedAudioPropertyBagDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 57 · function

```
FInstancedAudioPropertyBagDetails::FInstancedAudioPropertyBagDetails(TSharedPtr<IPropertyHandle> InInstancedPropertyBagHandle,const TSharedPtr<IPropertyUtilities> & InPropUtils,const UAudioPropertiesSheetAsset * InOwningAudioPropertiesSheetAsset,FAudioPropertiesSheet * InLeafMostPropertySheet,bool bInIsLeafBag)
```

AST с фрагментами · строки 57–67

```
58 Инициализирует — : FPropertyBagInstanceDataDetails(InInstancedPropertyBagHandle, InPropUtils, /*bInFixedLayout*/ !bInIsLeafBag, /*bInAllowArrays*/ true) , InstancedPropertyBagHandle(InInstancedPropertyBagHandle) , OwningAudioPropertiesSheetAsset(InOwningAudioPropertiesSheetAsset) , LeafMostPropertySheet(InLeafMostPropertySheet) , CachedPropUtils(InPropUtils) , bIsLeafBag(bInIsLeafBag)
65 Вызывает check(InstancedPropertyBagHandle.IsValid())
66 Вызывает check(LeafMostPropertySheet)
```

<a id="sym-216808"></a>

## FInstancedAudioPropertyBagDetails::OnChildRowAdded

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 69 · function

```
void FInstancedAudioPropertyBagDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 69–78

```
71 Если (bIsLeafBag)
73   Вызывает DrawLeafBagChildRow(ChildRow)
74   Завершает вызов без значения
77 Вызывает DrawInheritedBagChildRow(ChildRow)
```

<a id="sym-216809"></a>

## FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 80 · function

```
void FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow(IDetailPropertyRow & ChildRow)
```

AST с фрагментами · строки 80–119

```
82 Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildRow.GetPropertyHandle();
83 Вызывает check(ChildPropertyHandle->GetProperty())
85 Вызывает FPropertyBagInstanceDataDetails::OnChildRowAdded(ChildRow)
87 Объявляет — TSharedRef<SWidget> PropertyBagNameWidget = ChildRow.CustomNameWidget()->Widget;
88 Объявляет — TSharedRef<SWidget> PropertyBagValueWidget = ChildRow.CustomValueWidget()->Widget;
90 Операция — ChildRow.CustomWidget(true) .NameContent() [ PropertyBagNameWidget ] .ValueContent() [ PropertyBagValueWidget ] .ExtensionContent() [ SNew(STextBlock).Text_Lambda([this, ChildPropertyHandle]() { return FText::FromString(InstancedAudioPropertyBagDetailsPrivate::GetPropertyID(*LeafMostPropertySheet, ChildPropertyHandle).ToString()); }) .Visibility(InstancedAudioPropertyBagDetailsCVars::ShowIDsOnAudioPropertyBagDetailsCVar ? EVisibility::Visible : EVisibility::Hidden) ]
108 Объявляет — TAttribute<bool> bIsInheritedProperty = LeafMostPropertySheet->IsPropertyOverridden(*ChildPropertyHandle->GetProperty());
110 Если (bIsInheritedProperty.Get() == true)
112   Объявляет — FOnBooleanValueChanged OnOverrideChanged = FOnBooleanValueChanged::CreateLambda([this, ChildPropertyHandle](const bool bOverrideValue) { HandlePropertyOverrideChanged(ChildPropertyHandle, bOverrideValue); });
117   Вызывает ChildRow.EditCondition(bIsInheritedProperty, OnOverrideChanged)
```

<a id="sym-216810"></a>

## FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow::__anonc6973ef10202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 102 · function

```
FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow::__anonc6973ef10202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this, ChildPropertyHandle]
103 Возвращает FText::FromString(InstancedAudioPropertyBagDetailsPrivate::GetPropertyID(*LeafMostPropertySheet, ChildPropertyHandle).ToString())
```

<a id="sym-216811"></a>

## FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow::__anonc6973ef10302

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 113 · function

```
FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow::__anonc6973ef10302(const bool bOverrideValue)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this, ChildPropertyHandle]
114 Вызывает HandlePropertyOverrideChanged(ChildPropertyHandle, bOverrideValue)
```

<a id="sym-216812"></a>

## FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 121 · function

```
void FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow(IDetailPropertyRow & ChildRow)
```

AST с фрагментами · строки 121–205

```
123 Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildRow.GetPropertyHandle();
125 Вызывает check(ChildPropertyHandle->GetProperty())
126 Вызывает check(InstancedPropertyBagHandle.IsValid())
127 Вызывает check(OwningAudioPropertiesSheetAsset)
128 Вызывает check(LeafMostPropertySheet)
130 Объявляет — TSharedPtr<SWidget> NameWidget;
131 Объявляет — TSharedPtr<SWidget> ValueWidget;
132 Объявляет — FDetailWidgetRow Row;
134 Вызывает ChildRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
136 Объявляет — const bool bIsPropertyOverridenByLeafMost = LeafMostPropertySheet->IsPropertyOverridden(*ChildPropertyHandle->GetProperty());
137 Объявляет — const bool bIsPropertyOverriddenByChild = LeafMostPropertySheet->FindClosestParentWithProperty(*ChildPropertyHandle->GetProperty()).Value != OwningAudioPropertiesSheetAsset;
139 Объявляет — auto GenerateOwningSheetText = [this]() { if (!OwningAudioPropertiesSheetAsset) { return FText(); } FString OwningAssetName; OwningAudioPropertiesSheetAsset->GetName(OwningAssetName); const FString OwningAssetString = FString::Printf(TEXT("[%s] "), *OwningAssetName); return FText::FromString(OwningAssetString); };
153 Операция — ChildRow .CustomWidget(/*bShowChildren*/true) .NameContent() [ SNew(SHorizontalBox) // Name + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text_Lambda(GenerateOwningSheetText) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(ChildPropertyHandle->GetProperty()->GetFName())) ] ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ValueWidget.ToSharedRef() ] ] .ExtensionContent() [ SNew(STextBlock).Text_Lambda([this, ChildPropertyHandle]() { return FText::FromString(InstancedAudioPropertyBagDetailsPrivate::GetPropertyID(*LeafMostPropertySheet, ChildPropertyHandle).ToString()); }) .Visibility(InstancedAudioPropertyBagDetailsCVars::ShowIDsOnAudioPropertyBagDetailsCVar ? EVisibility::Visible : EVisibility::Hidden) ]
196 Объявляет — TAttribute<bool> bIsPropertyOverridden = bIsPropertyOverridenByLeafMost || bIsPropertyOverriddenByChild;
197 Вызывает ChildRow.Visibility(bIsPropertyOverridden.Get() ? EVisibility::Hidden : EVisibility::Visible)
199 Объявляет — FOnBooleanValueChanged OnOverrideChanged = FOnBooleanValueChanged::CreateLambda([this, ChildPropertyHandle](const bool bOverrideValue) { HandlePropertyOverrideChanged(ChildPropertyHandle, bOverrideValue); });
204 Вызывает ChildRow.EditCondition(bIsPropertyOverridden, OnOverrideChanged)
```

<a id="sym-216813"></a>

## FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10402

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 140 · function

```
FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10402()
```

Лямбда AST · строки 140–151

```
139 Захват лямбды — [this]
141 Если (!OwningAudioPropertiesSheetAsset)
143   Возвращает FText()
146 Объявляет — FString OwningAssetName;
147 Вызывает OwningAudioPropertiesSheetAsset->GetName(OwningAssetName)
148 Объявляет — const FString OwningAssetString = FString::Printf(TEXT("[%s] "), *OwningAssetName);
150 Возвращает FText::FromString(OwningAssetString)
```

<a id="sym-216814"></a>

## FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10502

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 190 · function

```
FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10502()
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this, ChildPropertyHandle]
191 Возвращает FText::FromString(InstancedAudioPropertyBagDetailsPrivate::GetPropertyID(*LeafMostPropertySheet, ChildPropertyHandle).ToString())
```

<a id="sym-216815"></a>

## FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10602

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 200 · function

```
FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow::__anonc6973ef10602(const bool bOverrideValue)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this, ChildPropertyHandle]
201 Вызывает HandlePropertyOverrideChanged(ChildPropertyHandle, bOverrideValue)
```

<a id="sym-216816"></a>

## FInstancedAudioPropertyBagDetails::HandlePropertyOverrideChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/InstancedAudioPropertyBagDetails.cpp, строка 207 · function

```
void FInstancedAudioPropertyBagDetails::HandlePropertyOverrideChanged(TSharedPtr<IPropertyHandle> PropertyThatChanged,const bool bOverrideState)
```

AST · строки 207–225

```
209 Объявляет — FText TransactionText = FText::Format(LOCTEXT("OnCheckStateChanged", "Changed Inheritance for property {0} to {1}"), FText::FromName(PropertyThatChanged->GetProperty()->GetFName()), bOverrideState ? FText::FromString(TEXT("Overridden")) : FText::FromString(TEXT("Inherited")));
213 Объявляет — FScopedTransaction Transaction(TransactionText);
215 Вызывает InstancedPropertyBagHandle->NotifyPreChange()
216 Вызывает LeafMostPropertySheet->UpdatePropertyOverride(*PropertyThatChanged->GetProperty(), bOverrideState)
217 Вызывает InstancedPropertyBagHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
218 Вызывает InstancedPropertyBagHandle->NotifyFinishedChangingProperties()
219 Вызывает InstancedPropertyBagHandle->RequestRebuildChildren()
221 Если (CachedPropUtils)
223   Вызывает CachedPropUtils->ForceRefresh()
```

<a id="sym-216817"></a>

## AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 43 · function

```
TSharedRef<SWidget> AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget(const FAssetPickerParams & InAssetPickerParams)
```

AST · строки 43–53

```
45 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( InAssetPickerParams.InitialObject, InAssetPickerParams.bAllowClear, InAssetPickerParams.AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(InAssetPickerParams.AllowedClasses), FOnShouldFilterAsset(), InAssetPickerParams.OnAssetSelected, FSimpleDelegate())
```

<a id="sym-216818"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::SLATE_BEGIN_ARGS

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 58 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::SLATE_BEGIN_ARGS(SPropertyRow)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-216819"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::SLATE_END_ARGS

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 59 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::SLATE_END_ARGS()
```

Границы Ctags · строки 59–66

```
63 Записывает в Item значение InEntryItem
64 Записывает в SourceObjectPtr значение InSourceObjectPtr
65 Вызывает SMultiColumnTableRow<AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-216820"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 68 · function

```
TSharedRef<SWidget> AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 68–186

```
70 Если (ColumnName == AddPropertyColumnName)
72   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ColumnItemBoxPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return Item->bInheritProperty ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { Item->bInheritProperty = NewState == ECheckBoxState::Checked; if (!Item->bInheritProperty) { //if we are not inheriting the property we should not inherit the value Item->bInheritValue = false; } }) ]
94 Иначе
94   Если (ColumnName == CopyPropertyValueColumnName)
96     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ColumnItemBoxPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return Item->bInheritValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { Item->bInheritValue = NewState == ECheckBoxState::Checked; if (Item->bInheritValue) { //if we are inheriting the value we also want to inherit the property Item->bInheritProperty = true; } }) ]
117   Иначе
117     Если (ColumnName == PropertyNameColumnName)
119       Объявляет — const FText PropertyName = Item->CachedProperty ? Item->CachedProperty->GetDisplayNameText() : FText();
121       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, ColumnItemBoxPadding) [ SNew(STextBlock) .AutoWrapText(true) .Text(PropertyName) ]
131     Иначе
131       Если (ColumnName == PropertyValueColumnName)
133         Объявляет — FString PropertyValue;
135         Если (SourceObjectPtr && SourceObjectPtr->IsValidLowLevelFast())
137           Если (const FProperty* CachedProperty = Item->CachedProperty)
139             Объявляет — const UAudioPropertiesSheetAsset* SourceAsPropertySheet = Cast<UAudioPropertiesSheetAsset>(SourceObjectPtr);
140             Объявляет — const void* PropertyValuePtr = nullptr;
142             Если (SourceAsPropertySheet)
144               Объявляет — auto OnLeafPropertyVisited = [&CachedProperty, &PropertyValuePtr](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { if (PropertyDesc.Name == CachedProperty->GetName()) { PropertyValuePtr = CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory()); } };
152               Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*SourceAsPropertySheet, OnLeafPropertyVisited)
155             Иначе
157               Записывает в PropertyValuePtr значение CachedProperty->ContainerPtrToValuePtr<void>(SourceObjectPtr)
160             Если (PropertyValuePtr)
162               Вызывает CachedProperty->ExportTextItem_Direct( PropertyValue, PropertyValuePtr, nullptr, nullptr, PPF_None )
173         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, ColumnItemBoxPadding) [ SNew(STextBlock) .AutoWrapText(true) .Text(FText::FromString(PropertyValue)) .ToolTipText(FText::FromString(PropertyValue)) ]
185 Возвращает SNullWidget::NullWidget
```

<a id="sym-216821"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270102

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 79 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270102()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает Item->bInheritProperty ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-216822"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270202

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 83 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270202(ECheckBoxState NewState)
```

Лямбда AST · строки 83–90

```
82 Захват лямбды — [this]
84 Записывает в Item->bInheritProperty значение NewState == ECheckBoxState::Checked
85 Если (!Item->bInheritProperty)
88   Записывает в Item->bInheritValue значение false
```

<a id="sym-216823"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270302

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 103 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270302()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает Item->bInheritValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-216824"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270402

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 107 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270402(ECheckBoxState NewState)
```

Лямбда AST · строки 107–114

```
106 Захват лямбды — [this]
108 Записывает в Item->bInheritValue значение NewState == ECheckBoxState::Checked
109 Если (Item->bInheritValue)
112   Записывает в Item->bInheritProperty значение true
```

<a id="sym-216825"></a>

## AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270502

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 145 · function

```
AudioPropertiesSheetBuilderWidget::SPropertyRow::GenerateWidgetForColumn::__anonf2f888270502(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 145–150

```
144 Захват лямбды — [&CachedProperty, &PropertyValuePtr]
146 Если (PropertyDesc.Name == CachedProperty->GetName())
148   Записывает в PropertyValuePtr значение CachedProperty->ContainerPtrToValuePtr<void>(OwningSheet.Properties.GetValue().GetMemory())
```

<a id="sym-216826"></a>

## SAudioPropertiesSheetBuilderWidget::Construct

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 194 · function

```
void SAudioPropertiesSheetBuilderWidget::Construct(const FArguments & InArgs)
```

AST · строки 194–233

```
196 Вызывает SetSourceObject(InArgs._SourceObject)
198 Если (InArgs._bSourceIsParent && SourceObject)
200   Если (ensureAlwaysMsgf(bSourceIsPropertySheet, TEXT("Source should be property sheet to be parent")))
202     Вызывает SetParentAsset(GetSourceAssetData())
206 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GenerateSourceObjectWidget() ] + SVerticalBox::Slot() .AutoHeight() [ GenerateParentPickerWidget() ] + SVerticalBox::Slot() [ GeneratePropertyListWidget() ] + SVerticalBox::Slot() .Padding(10.0f) .AutoHeight() [ SNew(SButton) .Text(FText::FromString("Make Property Sheet")) .HAlign(EHorizontalAlignment::HAlign_Center) .OnClicked(this, &SAudioPropertiesSheetBuilderWidget::OnMakePropertySheetClicked) ] ]
```

<a id="sym-216827"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 235 · function

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget()
```

AST · строки 235–307

```
237 Объявляет — TSharedRef<SWidget> ComboBoxContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(5, 0) [ SAssignNew(SourcePickerComboText, STextBlock) .Text(FText::FromString(SourceObject.GetName())) ];
247 Объявляет — AudioPropertiesSheetBuilderWidget::FAssetPickerParams AssetPickerParams;
248 Записывает в AssetPickerParams.InitialObject значение GeneratedSheetParent
249 Записывает в AssetPickerParams.AllowedClasses значение {UAudioPropertiesSheetAsset::StaticClass(), USoundBase::StaticClass()}
250 Записывает в AssetPickerParams.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::SetSourceAsset)
252 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(AudioPropertiesSheetBuilderWidget::HeaderItemPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Source Object")) .Font(FCoreStyle::Get().GetFontStyle("BoldFont")) .ToolTipText(FText::FromString("The object we are inheriting properties from")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(AudioPropertiesSheetBuilderWidget::ComboBoxPadding) .AutoWidth() [ SAssignNew(SourcePickerComboButton, SComboButton) .OnGetMenuContent_Lambda([AssetPickerParams](){return AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget(AssetPickerParams);}) .ButtonContent() [ ComboBoxContent ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnSourceUseSelectedButtonClicked) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnSourceBrowseToButtonClicked) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeEditButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnSourceEditButtonClicked) ) ] ]
```

<a id="sym-216828"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget::__anonf2f888270602

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 273 · function

```
SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget::__anonf2f888270602()
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [AssetPickerParams]
273 Возвращает AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget(AssetPickerParams)
```

<a id="sym-216829"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 309 · function

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget()
```

AST · строки 309–381

```
311 Объявляет — TSharedRef<SWidget> ComboBoxContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(5, 0) [ SAssignNew(ParentPickerComboText, STextBlock) .Text(FText::FromString(GeneratedSheetParent.IsValid() ? GeneratedSheetParent.AssetName.ToString() : "None")) ];
321 Объявляет — AudioPropertiesSheetBuilderWidget::FAssetPickerParams AssetPickerParams;
322 Записывает в AssetPickerParams.InitialObject значение GeneratedSheetParent
323 Записывает в AssetPickerParams.bAllowClear значение true
324 Записывает в AssetPickerParams.AllowedClasses значение {UAudioPropertiesSheetAsset::StaticClass()}
325 Записывает в AssetPickerParams.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::SetParentAsset)
327 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(AudioPropertiesSheetBuilderWidget::HeaderItemPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Generated Sheet Parent")) .ToolTipText(FText::FromString("The parent that will be assigned to the generated property sheet")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(AudioPropertiesSheetBuilderWidget::ComboBoxPadding) [ SAssignNew(ParentPickerComboButton, SComboButton) .OnGetMenuContent_Lambda([AssetPickerParams](){return AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget(AssetPickerParams);}) .ButtonContent() [ ComboBoxContent ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnParentUseSelectedButtonClicked) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnParentBrowseToButtonClicked) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeEditButton( FSimpleDelegate::CreateSP(this, &SAudioPropertiesSheetBuilderWidget::OnParentEditButtonClicked) ) ] ]
```

<a id="sym-216830"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget::__anonf2f888270702

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 347 · function

```
SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget::__anonf2f888270702()
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [AssetPickerParams]
347 Возвращает AudioPropertiesSheetBuilderWidget::BuildAssetPickerWidget(AssetPickerParams)
```

<a id="sym-216831"></a>

## SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 383 · function

```
void SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests()
```

AST · строки 383–428

```
385 Вызывает PropertyRequests.Empty()
387 Объявляет — UClass* SourceClass = SourceObject->GetClass();
389 Если (SourceClass && !bSourceIsPropertySheet)
391   Цикл — for (TFieldIterator<FProperty> PropIt(SourceClass); PropIt; ++PropIt)
393     Объявляет — FProperty* Property = *PropIt;
395     Если (!Property)
397       Переходит к следующей итерации — continue;
400     Если (Property->HasAllPropertyFlags(CPF_Edit) && !Property->HasAnyPropertyFlags(CPF_EditConst))
402       Вызывает PropertyRequests.Add(MakeShared<AudioPropertiesSheetAssetBuilder::FPropertyRequest>(Property))
406 Иначе
406   Если (SourceObject && bSourceIsPropertySheet)
408     Объявляет — const UAudioPropertiesSheetAsset* SourcePropertySheet = Cast<UAudioPropertiesSheetAsset>(SourceObject.Get());
410     Если (SourcePropertySheet)
412       Объявляет — auto OnLeafPropertyVisited = [this](const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet) { PropertyRequests.Add(MakeShared<AudioPropertiesSheetAssetBuilder::FPropertyRequest>(PropertyDesc.CachedProperty)); };
417       Вызывает AudioPropertiesUtils::VisitLeafMostProperties(*SourcePropertySheet, OnLeafPropertyVisited)
422 Записывает в FilteredPropertyRequests значение PropertyRequests
424 Если (PropertyRequestsView.IsValid())
426   Вызывает PropertyRequestsView->RequestListRefresh()
```

<a id="sym-216832"></a>

## SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests::__anonf2f888270802

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 413 · function

```
SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests::__anonf2f888270802(const FPropertyBagPropertyDesc& PropertyDesc, const FAudioPropertiesSheet& OwningSheet)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this]
414 Вызывает PropertyRequests.Add(MakeShared<AudioPropertiesSheetAssetBuilder::FPropertyRequest>(PropertyDesc.CachedProperty))
```

<a id="sym-216833"></a>

## SAudioPropertiesSheetBuilderWidget::GeneratePropertyListWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 430 · function

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GeneratePropertyListWidget()
```

AST · строки 430–477

```
432 Записывает в PropertyRequestsView значение SNew(SListView<AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr>) .ListItemsSource(&FilteredPropertyRequests) .OnGenerateRow(this, &SAudioPropertiesSheetBuilderWidget::OnGenerateRowForList) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(AudioPropertiesSheetBuilderWidget::AddPropertyColumnName) .DefaultLabel(LOCTEXT("AddPropertyColumnHeaderName", "Add Property")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .ManualWidth(100) .SortMode(this, &SAudioPropertiesSheetBuilderWidget::GetColumnSortMode, AudioPropertiesSheetBuilderWidget::AddPropertyColumnName) .OnSort(this, &SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged) .InitialSortMode(EColumnSortMode::Type::Ascending) + SHeaderRow::Column(AudioPropertiesSheetBuilderWidget::CopyPropertyValueColumnName) .DefaultLabel(LOCTEXT("CopyPropertyValueColumnHeaderName", "Copy Property Value")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .ManualWidth(200) .SortMode(this, &SAudioPropertiesSheetBuilderWidget::GetColumnSortMode, AudioPropertiesSheetBuilderWidget::CopyPropertyValueColumnName) .OnSort(this, &SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged) + SHeaderRow::Column(AudioPropertiesSheetBuilderWidget::PropertyNameColumnName) .DefaultLabel(LOCTEXT("PropertyNameColumnHeaderName", "Property Name")) .SortMode(this, &SAudioPropertiesSheetBuilderWidget::GetColumnSortMode, AudioPropertiesSheetBuilderWidget::PropertyNameColumnName) .OnSort(this, &SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged) + SHeaderRow::Column(AudioPropertiesSheetBuilderWidget::PropertyValueColumnName) .DefaultLabel(LOCTEXT("PropertyValueColumnHeaderName", "Property Value")) )
461 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(AudioPropertiesSheetBuilderWidget::HeaderItemPadding) [ SNew(SEditableTextBox) .OnTextChanged(this, &SAudioPropertiesSheetBuilderWidget::OnSearchTextChanged) .HintText(FText::FromString("Filter Properties")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(AudioPropertiesSheetBuilderWidget::HeaderItemPadding) + SVerticalBox::Slot() [ PropertyRequestsView.ToSharedRef() ]
```

<a id="sym-216834"></a>

## SAudioPropertiesSheetBuilderWidget::UpdateParentPickerComboText

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 479 · function

```
void SAudioPropertiesSheetBuilderWidget::UpdateParentPickerComboText() const
```

AST · строки 479–485

```
481 Если (ParentPickerComboText)
483   Вызывает ParentPickerComboText->SetText(FText::FromString(GeneratedSheetParent.IsValid() ? GeneratedSheetParent.AssetName.ToString() : "None" ))
```

<a id="sym-216835"></a>

## SAudioPropertiesSheetBuilderWidget::UpdateSourcePickerComboText

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 487 · function

```
void SAudioPropertiesSheetBuilderWidget::UpdateSourcePickerComboText() const
```

AST · строки 487–493

```
489 Если (SourcePickerComboText)
491   Вызывает SourcePickerComboText->SetText(FText::FromString(SourceObject ? SourceObject.GetName() : "None" ))
```

<a id="sym-216836"></a>

## SAudioPropertiesSheetBuilderWidget::SetSourceObject

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 495 · function

```
void SAudioPropertiesSheetBuilderWidget::SetSourceObject(TObjectPtr<const UObject> NewSourceObject)
```

AST · строки 495–540

```
497 Если (NewSourceObject == SourceObject)
499   Завершает вызов без значения
502 Объявляет — UClass* OldSourceClass = SourceObject ? SourceObject->GetClass() : nullptr;
503 Объявляет — UClass* NewSourceClass = NewSourceObject->GetClass();
505 Записывает в bSourceIsPropertySheet значение NewSourceClass ? NewSourceClass->IsChildOf<UAudioPropertiesSheetAsset>() : false
507 Если (!bSourceIsPropertySheet && OldSourceClass == NewSourceClass)
509   Записывает в SourceObject значение NewSourceObject
510   Вызывает UpdateSourcePickerComboText()
511   Если (PropertyRequestsView.IsValid())
513     Вызывает PropertyRequestsView->RebuildList()
517   Вызывает FSlateApplication::Get().GetRenderer()->FlushCommands()
519   Завершает вызов без значения
522 Объявляет — const bool bShowDialog = OldSourceClass != nullptr;
524 Если (bShowDialog)
526   Объявляет — FText Title = FText::FromString("Changing Source Object Class");
527   Объявляет — FText Message = FText::FromString("Changing Source Object Class will clear your property selection. Continue?");
529   Объявляет — EAppReturnType::Type DialogResponse = FMessageDialog::Open(EAppMsgType::YesNo, Message, Title);
531   Если (DialogResponse == EAppReturnType::No)
533     Завершает вызов без значения
537 Записывает в SourceObject значение NewSourceObject
538 Вызывает UpdateSourcePickerComboText()
539 Вызывает UpdatePropertyRequests()
```

<a id="sym-216837"></a>

## SAudioPropertiesSheetBuilderWidget::SetSourceAsset

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 542 · function

```
void SAudioPropertiesSheetBuilderWidget::SetSourceAsset(const FAssetData & InSelectedSource)
```

AST · строки 542–551

```
544 Объявляет — UObject* NewSourceObject = InSelectedSource.GetAsset();
545 Вызывает SetSourceObject(NewSourceObject)
547 Если (SourcePickerComboButton)
549   Вызывает SourcePickerComboButton->SetIsOpen(false)
```

<a id="sym-216838"></a>

## SAudioPropertiesSheetBuilderWidget::SetParentAsset

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 553 · function

```
void SAudioPropertiesSheetBuilderWidget::SetParentAsset(const FAssetData & InSelectedParent)
```

AST · строки 553–569

```
555 Объявляет — UClass* AssetClass = InSelectedParent.GetClass();
557 Если (!ensureAlwaysMsgf(AssetClass && AssetClass->IsChildOf(UAudioPropertiesSheetAsset::StaticClass()), TEXT("Asset class needs to be a child of UAudioPropertiesSheetAsset to be set as parent")))
559   Завершает вызов без значения
562 Записывает в GeneratedSheetParent значение InSelectedParent
563 Вызывает UpdateParentPickerComboText()
565 Если (ParentPickerComboButton)
567   Вызывает ParentPickerComboButton->SetIsOpen(false)
```

<a id="sym-216839"></a>

## SAudioPropertiesSheetBuilderWidget::OnGenerateRowForList

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 571 · function

```
TSharedRef<ITableRow> SAudioPropertiesSheetBuilderWidget::OnGenerateRowForList(AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 571–576

```
575 Возвращает SNew(AudioPropertiesSheetBuilderWidget::SPropertyRow, OwnerTable, InItem, SourceObject.Get())
```

<a id="sym-216840"></a>

## SAudioPropertiesSheetBuilderWidget::OnMakePropertySheetClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 578 · function

```
FReply SAudioPropertiesSheetBuilderWidget::OnMakePropertySheetClicked()
```

AST · строки 578–592

```
580 Объявляет — TObjectPtr<UAudioPropertiesSheetAsset> ParentPtr = nullptr;
582 Если (GeneratedSheetParent.IsValid())
584   Записывает в ParentPtr значение Cast<UAudioPropertiesSheetAsset>(GeneratedSheetParent.GetAsset())
587 Объявляет — AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType ParsingType = bSourceIsPropertySheet ? AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType::PropertySheet : AudioPropertiesSheetAssetBuilder::ESourceObjectParsingType::UObject;
589 Вызывает FAudioPropertiesSheetAssetBuilder::BuildPropertySheetFromPropertyDataArray(SourceObject, ParentPtr, PropertyRequests, ParsingType)
591 Возвращает FReply::Handled()
```

<a id="sym-216841"></a>

## SAudioPropertiesSheetBuilderWidget::OnSearchTextChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 594 · function

```
void SAudioPropertiesSheetBuilderWidget::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 594–615

```
596 Объявляет — const FString SearchString = SearchText.ToString();
597 Вызывает FilteredPropertyRequests.Empty()
599 Перебор — for (const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& PropertyRequest : PropertyRequests)
601   Объявляет — const FProperty* Property = PropertyRequest->CachedProperty;
603   Если (!Property)
605     Переходит к следующей итерации — continue;
608   Если (Property->GetFName().ToString().Contains(SearchString) || Property->GetDisplayNameText().ToString().Contains(SearchString))
610     Вызывает FilteredPropertyRequests.Add(PropertyRequest)
614 Вызывает SortProperties()
```

<a id="sym-216842"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceBrowseToButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 617 · function

```
void SAudioPropertiesSheetBuilderWidget::OnSourceBrowseToButtonClicked() const
```

AST · строки 617–628

```
619 Объявляет — FSoftObjectPath AssetPath = SourceObject.GetPath();
621 Если (AssetPath.IsValid())
624   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
625   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(AssetPath);
626   Вызывает GEditor->SyncBrowserToObject(AssetData)
```

<a id="sym-216843"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceEditButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 630 · function

```
void SAudioPropertiesSheetBuilderWidget::OnSourceEditButtonClicked() const
```

AST · строки 630–633

```
632 Вызывает GEditor->EditObject(const_cast<UObject*>(SourceObject.Get()))
```

<a id="sym-216844"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceUseSelectedButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 635 · function

```
void SAudioPropertiesSheetBuilderWidget::OnSourceUseSelectedButtonClicked()
```

AST · строки 635–646

```
637 Объявляет — TArray<FAssetData> SelectedAssets;
638 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
640 Если (SelectedAssets.IsEmpty())
642   Завершает вызов без значения
645 Вызывает SetSourceAsset(SelectedAssets[0])
```

<a id="sym-216845"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentBrowseToButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 648 · function

```
void SAudioPropertiesSheetBuilderWidget::OnParentBrowseToButtonClicked() const
```

Передаёт управление GEditor->SyncBrowserToObject с аргументами GeneratedSheetParent. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает GEditor->SyncBrowserToObject(GeneratedSheetParent)
```

<a id="sym-216846"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentEditButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 653 · function

```
void SAudioPropertiesSheetBuilderWidget::OnParentEditButtonClicked() const
```

AST · строки 653–656

```
655 Вызывает GEditor->EditObject(GeneratedSheetParent.GetAsset())
```

<a id="sym-216847"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentUseSelectedButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 658 · function

```
void SAudioPropertiesSheetBuilderWidget::OnParentUseSelectedButtonClicked()
```

AST · строки 658–669

```
660 Объявляет — TArray<FAssetData> SelectedAssets;
661 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
663 Если (SelectedAssets.IsEmpty())
665   Завершает вызов без значения
668 Вызывает SetSourceAsset(SelectedAssets[0])
```

<a id="sym-216848"></a>

## SAudioPropertiesSheetBuilderWidget::GetColumnSortMode

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 671 · function

```
EColumnSortMode::Type SAudioPropertiesSheetBuilderWidget::GetColumnSortMode(const FName InColumnName) const
```

AST · строки 671–679

```
673 Если ( SortedColumn == InColumnName )
675   Возвращает SortMode
678 Возвращает EColumnSortMode::None
```

<a id="sym-216849"></a>

## SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 681 · function

```
void SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnName,const EColumnSortMode::Type InSortMode)
```

AST · строки 681–686

```
683 Записывает в SortedColumn значение ColumnName
684 Записывает в SortMode значение InSortMode
685 Вызывает SortProperties()
```

<a id="sym-216850"></a>

## SAudioPropertiesSheetBuilderWidget::SortProperties

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 688 · function

```
void SAudioPropertiesSheetBuilderWidget::SortProperties()
```

AST · строки 688–732

```
690 Если ( SortMode != EColumnSortMode::None )
692   Объявляет — const bool bAscending = EColumnSortMode::Ascending == SortMode;
693   Если ( SortedColumn == AudioPropertiesSheetBuilderWidget::PropertyNameColumnName )
695     Вызывает FilteredPropertyRequests.StableSort( [bAscending](const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second) { if(First->CachedProperty && Second->CachedProperty) { return First->CachedProperty->GetName() < Second->CachedProperty->GetName() == bAscending; } return false; } )
705   Иначе
705     Если (SortedColumn == AudioPropertiesSheetBuilderWidget::AddPropertyColumnName )
707       Вызывает FilteredPropertyRequests.StableSort( [bAscending](const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second) { return ((First->bInheritValue + First->bInheritProperty) > (Second->bInheritValue + Second->bInheritProperty)) == bAscending; } )
713     Иначе
713       Если (SortedColumn == AudioPropertiesSheetBuilderWidget::CopyPropertyValueColumnName )
715         Вызывает FilteredPropertyRequests.StableSort( [bAscending](const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second) { return ((First->bInheritValue + First->bInheritProperty) > (Second->bInheritValue + Second->bInheritProperty)) == bAscending; } )
721       Иначе
723         Вызывает ensureAlwaysMsgf(false, TEXT("Trying to sort an unsupported column"))
727 Если (PropertyRequestsView.IsValid())
729   Вызывает PropertyRequestsView->RequestListRefresh()
```

<a id="sym-216851"></a>

## SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270902

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 696 · function

```
SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270902(const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second)
```

Лямбда AST · строки 696–702

```
695 Захват лямбды — [bAscending]
697 Если (First->CachedProperty && Second->CachedProperty)
699   Возвращает First->CachedProperty->GetName() < Second->CachedProperty->GetName() == bAscending
701 Возвращает false
```

<a id="sym-216852"></a>

## SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270a02

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 708 · function

```
SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270a02(const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [bAscending]
709 Возвращает ((First->bInheritValue + First->bInheritProperty) > (Second->bInheritValue + Second->bInheritProperty)) == bAscending
```

<a id="sym-216853"></a>

## SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270b02

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 716 · function

```
SAudioPropertiesSheetBuilderWidget::SortProperties::__anonf2f888270b02(const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& First, const AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr& Second)
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — [bAscending]
717 Возвращает ((First->bInheritValue + First->bInheritProperty) > (Second->bInheritValue + Second->bInheritProperty)) == bAscending
```

<a id="sym-216854"></a>

## SAudioPropertiesSheetBuilderWidget::GetSourceAssetData

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.cpp, строка 734 · function

```
FAssetData SAudioPropertiesSheetBuilderWidget::GetSourceAssetData()
```

AST · строки 734–744

```
736 Если (ensure(SourceObject))
738   Объявляет — const FString ObjectPath = SourceObject->GetPathName();
739   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
740   Возвращает AssetRegistryModule.Get().GetAssetByObjectPath(ObjectPath)
743 Возвращает FAssetData()
```

<a id="sym-216855"></a>

## SAudioPropertiesSheetBuilderWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 21 · function

```
SAudioPropertiesSheetBuilderWidget::SLATE_BEGIN_ARGS(SAudioPropertiesSheetBuilderWidget)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-216856"></a>

## SAudioPropertiesSheetBuilderWidget::SLATE_ARGUMENT

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 24 · prototype

```
SAudioPropertiesSheetBuilderWidget::SLATE_ARGUMENT(TObjectPtr<const UObject>,SourceObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The object to inherit properties from
```

<a id="sym-216857"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 33 · prototype

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GenerateSourceObjectWidget()
```

[Разбор связанной реализации](symbols-0217.md#sym-216827)

<a id="sym-216858"></a>

## SAudioPropertiesSheetBuilderWidget::GeneratePropertyListWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 34 · prototype

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GeneratePropertyListWidget()
```

[Разбор связанной реализации](symbols-0217.md#sym-216833)

<a id="sym-216859"></a>

## SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 35 · prototype

```
TSharedRef<SWidget> SAudioPropertiesSheetBuilderWidget::GenerateParentPickerWidget()
```

[Разбор связанной реализации](symbols-0217.md#sym-216829)

<a id="sym-216860"></a>

## SAudioPropertiesSheetBuilderWidget::UpdateSourcePickerComboText

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 36 · prototype

```
void SAudioPropertiesSheetBuilderWidget::UpdateSourcePickerComboText() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216835)

<a id="sym-216861"></a>

## SAudioPropertiesSheetBuilderWidget::UpdateParentPickerComboText

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 37 · prototype

```
void SAudioPropertiesSheetBuilderWidget::UpdateParentPickerComboText() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216834)

<a id="sym-216862"></a>

## SAudioPropertiesSheetBuilderWidget::SetSourceObject

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 39 · prototype

```
void SAudioPropertiesSheetBuilderWidget::SetSourceObject(TObjectPtr<const UObject> NewSourceObject)
```

[Разбор связанной реализации](symbols-0217.md#sym-216836)

<a id="sym-216863"></a>

## SAudioPropertiesSheetBuilderWidget::SetSourceAsset

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 40 · prototype

```
void SAudioPropertiesSheetBuilderWidget::SetSourceAsset(const FAssetData & InSelectedSource)
```

[Разбор связанной реализации](symbols-0217.md#sym-216837)

<a id="sym-216864"></a>

## SAudioPropertiesSheetBuilderWidget::SetParentAsset

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 41 · prototype

```
void SAudioPropertiesSheetBuilderWidget::SetParentAsset(const FAssetData & InSelectedParent)
```

[Разбор связанной реализации](symbols-0217.md#sym-216838)

<a id="sym-216865"></a>

## SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 42 · prototype

```
void SAudioPropertiesSheetBuilderWidget::UpdatePropertyRequests()
```

[Разбор связанной реализации](symbols-0217.md#sym-216831)

<a id="sym-216866"></a>

## SAudioPropertiesSheetBuilderWidget::GetSourceAssetData

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 44 · prototype

```
FAssetData SAudioPropertiesSheetBuilderWidget::GetSourceAssetData()
```

[Разбор связанной реализации](symbols-0217.md#sym-216854)

<a id="sym-216867"></a>

## SAudioPropertiesSheetBuilderWidget::OnGenerateRowForList

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 47 · prototype

```
TSharedRef<ITableRow> SAudioPropertiesSheetBuilderWidget::OnGenerateRowForList(AudioPropertiesSheetAssetBuilder::FPropertyRequestPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0217.md#sym-216839)

Комментарий исходника

```
Widgets callbacks
```

<a id="sym-216868"></a>

## SAudioPropertiesSheetBuilderWidget::OnMakePropertySheetClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 48 · prototype

```
FReply SAudioPropertiesSheetBuilderWidget::OnMakePropertySheetClicked()
```

[Разбор связанной реализации](symbols-0217.md#sym-216840)

<a id="sym-216869"></a>

## SAudioPropertiesSheetBuilderWidget::OnSearchTextChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 49 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0217.md#sym-216841)

<a id="sym-216870"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceBrowseToButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 52 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnSourceBrowseToButtonClicked() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216842)

Комментарий исходника

```
Asset browsing delegates - source
```

<a id="sym-216871"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceEditButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 53 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnSourceEditButtonClicked() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216843)

<a id="sym-216872"></a>

## SAudioPropertiesSheetBuilderWidget::OnSourceUseSelectedButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 54 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnSourceUseSelectedButtonClicked()
```

[Разбор связанной реализации](symbols-0217.md#sym-216844)

<a id="sym-216873"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentBrowseToButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 57 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnParentBrowseToButtonClicked() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216845)

Комментарий исходника

```
Asset browsing delegates - parent
```

<a id="sym-216874"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentEditButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 58 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnParentEditButtonClicked() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216846)

<a id="sym-216875"></a>

## SAudioPropertiesSheetBuilderWidget::OnParentUseSelectedButtonClicked

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 59 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnParentUseSelectedButtonClicked()
```

[Разбор связанной реализации](symbols-0217.md#sym-216847)

<a id="sym-216876"></a>

## SAudioPropertiesSheetBuilderWidget::GetColumnSortMode

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 62 · prototype

```
EColumnSortMode::Type SAudioPropertiesSheetBuilderWidget::GetColumnSortMode(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216848)

Комментарий исходника

```
Sorting methods
```

<a id="sym-216877"></a>

## SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 63 · prototype

```
void SAudioPropertiesSheetBuilderWidget::OnColumnSortModeChanged(EColumnSortPriority::Type SortPriority,const FName & ColumnName,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0217.md#sym-216849)

<a id="sym-216878"></a>

## SAudioPropertiesSheetBuilderWidget::SortProperties

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Private/SAudioPropertiesSheetBuilderWidget.h, строка 64 · prototype

```
void SAudioPropertiesSheetBuilderWidget::SortProperties()
```

[Разбор связанной реализации](symbols-0217.md#sym-216850)

<a id="sym-216879"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::GetAssetDisplayName

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 20 · function

```
FText UAssetDefinition_AudioPropertiesSheetAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AudioPropertiesSheetAsset", "Audio Properties Sheet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AudioPropertiesSheetAsset", "Audio Properties Sheet")
```

<a id="sym-216880"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::GetAssetColor

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 21 · function

```
FLinearColor UAssetDefinition_AudioPropertiesSheetAsset::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами AudioPropertiesEditorModule::AssetColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FLinearColor(AudioPropertiesEditorModule::AssetColor)
```

<a id="sym-216881"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::GetAssetClass

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioPropertiesSheetAsset::GetAssetClass() const
```

Возвращает результат UAudioPropertiesSheetAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UAudioPropertiesSheetAsset::StaticClass()
```

<a id="sym-216882"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::GetAssetCategories

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioPropertiesSheetAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216626)

<a id="sym-216883"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::OpenAssets

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_AudioPropertiesSheetAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216627)

<a id="sym-216884"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::FindContextMenuSection

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 27 · prototype

```
FToolMenuSection * UAssetDefinition_AudioPropertiesSheetAsset::FindContextMenuSection(FName SectionName) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216628)

<a id="sym-216885"></a>

## UAssetDefinition_AudioPropertiesSheetAsset::RebuildContextMenuSections

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AssetDefinition_AudioPropertiesSheetAsset.h, строка 30 · prototype

```
TArray<FToolMenuSection * > UAssetDefinition_AudioPropertiesSheetAsset::RebuildContextMenuSections() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216629)

<a id="sym-216886"></a>

## UAudioPropertiesBindingsFactory::FactoryCreateNew

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesBindingsFactory.h, строка 15 · prototype

```
UObject * UAudioPropertiesBindingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0217.md#sym-216631)

<a id="sym-216887"></a>

## FAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 24 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::CustomizeInjectedPropertiesDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

[Разбор связанной реализации](symbols-0217.md#sym-216632)

Комментарий исходника

```
To be called from IDetailCustomization::CustomizeDetails to customize widgets of injected properties 
@param DetailBuilder					DetailBuilder from CustomizeDetails.
@param PropertySheetPropertyHandle		Property Handle of the property sheet injecting properties on the target UObject.
```

<a id="sym-216888"></a>

## FAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 30 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::BindDetailCustomizationToPropertySheetChanges(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

[Разбор связанной реализации](symbols-0217.md#sym-216636)

Комментарий исходника

```
To be called from IDetailCustomization::CustomizeDetails to bind the detail view to changes on the property sheet
@param DetailBuilder					DetailBuilder from CustomizeDetails.
@param PropertySheetPropertyHandle		Property Handle of the property sheet injecting properties on the target UObject.
```

<a id="sym-216889"></a>

## FAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 33 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::UnbindFromPropertySheetChanges()
```

[Разбор связанной реализации](symbols-0217.md#sym-216641)

Комментарий исходника

```
Call this on destruction/pending delete of the details customization to unbind the detail view to changes on the property sheet
```

<a id="sym-216890"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 36 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetSwaps(const IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

[Разбор связанной реализации](symbols-0217.md#sym-216637)

<a id="sym-216891"></a>

## FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 37 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::BindDetailsRefreshToPropertySheetChanges(IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> & ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

[Разбор связанной реализации](symbols-0217.md#sym-216639)

<a id="sym-216892"></a>

## FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 39 · prototype

```
UE_API void FAudioPropertiesDetailsInjector::CreateOverriddenPropertiesWidgets(IDetailLayoutBuilder & DetailBuilder,TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized,TSharedRef<IPropertyHandle> PropertySheetPropertyHandle)
```

[Разбор связанной реализации](symbols-0217.md#sym-216633)

<a id="sym-216893"></a>

## FAudioPropertiesDetailsInjectorBuilder::CreateAudioPropertiesDetailsInjector

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesDetailsInjector.h, строка 51 · function

```
IAudioPropertiesDetailsInjector * FAudioPropertiesDetailsInjectorBuilder::CreateAudioPropertiesDetailsInjector()
```

AST · строки 51–51

```
51 Возвращает new FAudioPropertiesDetailsInjector
```

<a id="sym-216894"></a>

## FAudioPropertiesEditorModule::StartupModule

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesEditorModule.h, строка 21 · prototype

```
void FAudioPropertiesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216657)

<a id="sym-216895"></a>

## FAudioPropertiesEditorModule::ShutdownModule

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesEditorModule.h, строка 22 · prototype

```
void FAudioPropertiesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216658)

<a id="sym-216896"></a>

## UAudioPropertiesSheetAssetFactory::FactoryCreateNew

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/AudioPropertiesSheetAssetFactory.h, строка 15 · prototype

```
UObject * UAudioPropertiesSheetAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0217.md#sym-216672)

<a id="sym-216897"></a>

## FInstancedAudioPropertyBagDetails::FInstancedAudioPropertyBagDetails

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 17 · prototype

```
FInstancedAudioPropertyBagDetails::FInstancedAudioPropertyBagDetails(TSharedPtr<IPropertyHandle> InInstancedPropertyBagHandle,const TSharedPtr<IPropertyUtilities> & InPropUtils,const UAudioPropertiesSheetAsset * InOwningAudioPropertiesSheetAsset,FAudioPropertiesSheet * InLeafMostPropertySheet,bool bInIsLeafBag=false)
```

[Разбор связанной реализации](symbols-0217.md#sym-216807)

<a id="sym-216898"></a>

## FInstancedAudioPropertyBagDetails::OnChildRowAdded

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 24 · prototype

```
void FInstancedAudioPropertyBagDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216808)

<a id="sym-216899"></a>

## FInstancedAudioPropertyBagDetails::GenerateHeaderRowContent

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 26 · function

```
void FInstancedAudioPropertyBagDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-216900"></a>

## FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 29 · prototype

```
void FInstancedAudioPropertyBagDetails::DrawLeafBagChildRow(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216809)

<a id="sym-216901"></a>

## FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 30 · prototype

```
void FInstancedAudioPropertyBagDetails::DrawInheritedBagChildRow(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0217.md#sym-216812)

<a id="sym-216902"></a>

## FInstancedAudioPropertyBagDetails::HandlePropertyOverrideChanged

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/Public/InstancedAudioPropertyBagDetails.h, строка 32 · prototype

```
void FInstancedAudioPropertyBagDetails::HandlePropertyOverrideChanged(TSharedPtr<IPropertyHandle> PropertyThatChanged,const bool bOverrideState)
```

[Разбор связанной реализации](symbols-0217.md#sym-216816)

<a id="sym-216903"></a>

## FAutomationUtilsGameplayViewExtension::FAutomationUtilsGameplayViewExtension

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 30 · function

```
FAutomationUtilsGameplayViewExtension::FAutomationUtilsGameplayViewExtension(const FAutoRegister & AutoRegister)
```

AST · строки 30–33

```
31 Инициализирует — : FSceneViewExtensionBase(AutoRegister)
32 Пустое тело функции.
```

<a id="sym-216904"></a>

## FAutomationUtilsGameplayViewExtension::SetupViewFamily

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 35 · function

```
void FAutomationUtilsGameplayViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 35–48

```
38 Объявляет — FEngineShowFlags& ShowFlags = InViewFamily.EngineShowFlags;
39 Вызывает ShowFlags.DisableAdvancedFeatures()
40 Вызывает ShowFlags.SetAntiAliasing(0)
41 Вызывает ShowFlags.SetMotionBlur(0)
42 Вызывает ShowFlags.SetScreenSpaceAO(0)
43 Вызывает ShowFlags.SetContactShadows(0)
44 Вызывает ShowFlags.SetBloom(0)
47 Записывает в InViewFamily.Time значение FGameTime()
```

<a id="sym-216905"></a>

## FAutomationUtilsGameplayViewExtension::IsActiveThisFrame_Internal

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 50 · function

```
bool FAutomationUtilsGameplayViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-216906"></a>

## FAutomationUtilsGameplayViewExtension::GetPriority

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 56 · function

```
int32 FAutomationUtilsGameplayViewExtension::GetPriority() const
```

AST · строки 56–56

```
56 Возвращает MIN_int32
```

<a id="sym-216907"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 64 · prototype

```
FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance(FString InScreenshotName,float MaxGlobalError,float MaxLocalError,FString MapNameOverride=TEXT (""))
```

[Разбор связанной реализации](symbols-0217.md#sym-216914)

<a id="sym-216908"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::~FAutomationUtilsGameplayAutomationScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 65 · prototype

```
FAutomationUtilsGameplayAutomationScreenshotInstance::~FAutomationUtilsGameplayAutomationScreenshotInstance()
```

[Разбор связанной реализации](symbols-0217.md#sym-216916)

<a id="sym-216909"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::HandleScreenshotData

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 68 · prototype

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::HandleScreenshotData(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

[Разбор связанной реализации](symbols-0217.md#sym-216917)

<a id="sym-216910"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::WorldDestroyed

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 69 · prototype

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::WorldDestroyed(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0217.md#sym-216918)

<a id="sym-216911"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::Unbind

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 72 · prototype

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::Unbind()
```

[Разбор связанной реализации](symbols-0217.md#sym-216919)

<a id="sym-216912"></a>

## FAutomationUtilsGameplayAutomationScreenshotFactory::CreateScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 88 · prototype

```
bool FAutomationUtilsGameplayAutomationScreenshotFactory::CreateScreenshotInstance(const FString ScreenshotName,float MaxGlobalError,float MaxLocalError,FString MapNameOverride)
```

[Разбор связанной реализации](symbols-0217.md#sym-216920)

<a id="sym-216913"></a>

## FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 89 · prototype

```
bool FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(const FString ScreenshotName)
```

[Разбор связанной реализации](symbols-0217.md#sym-216921)

<a id="sym-216914"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 97 · function

```
FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance(FString InScreenshotName,float MaxGlobalError,float MaxLocalError,FString MapNameOverride)
```

AST · строки 97–235

```
98 Инициализирует — : ScreenshotName(*InScreenshotName) , MetadataJsonString(TEXT("{}")) , DeterminedPath(TEXT("")) , MapName(MapNameOverride.IsEmpty() ? GWorld->GetName() : MapNameOverride) , World(GWorld.GetReference())
104 Если (GEngine && GEngine->GameViewport)
107   Вызывает FlushRenderingCommands()
109   Вызывает GEngine->GameViewport->OnScreenshotCaptured().AddRaw(this, &FAutomationUtilsGameplayAutomationScreenshotInstance::HandleScreenshotData)
111   Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FAutomationUtilsGameplayAutomationScreenshotInstance::WorldDestroyed)
114   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
116   Вызывает JsonObject->SetStringField(TEXT("screenShotName"), FPaths::MakeValidFileName(ScreenshotName, TEXT('_')))
117   Вызывает JsonObject->SetStringField(TEXT("context"), MapName)
118   Вызывает JsonObject->SetStringField(TEXT("id"), FGuid::NewGuid().ToString())
119   Вызывает JsonObject->SetStringField(TEXT("Commit"), FEngineVersion::Current().HasChangelist() ? FString::FromInt(FEngineVersion::Current().GetChangelist()) : FString(TEXT("")))
120   Объявляет — FVector2D ViewportSize;
121   Вызывает GEngine->GameViewport->GetViewportSize(ViewportSize)
122   Вызывает JsonObject->SetNumberField(TEXT("width"), ViewportSize.X)
123   Вызывает JsonObject->SetNumberField(TEXT("height"), ViewportSize.Y)
125   Вызывает JsonObject->SetStringField(TEXT("platform"), FPlatformProperties::IniPlatformName())
126   Вызывает JsonObject->SetStringField(TEXT("rhi"), FHardwareInfo::GetHardwareInfo(NAME_RHI))
127   Объявляет — FString FeatureLevel;
128   Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevel)
129   Вызывает JsonObject->SetStringField(TEXT("featureLevel"), FeatureLevel)
130   Вызывает JsonObject->SetBoolField(TEXT("bIsStereo"), GEngine->StereoRenderingDevice.IsValid() ? GEngine->StereoRenderingDevice->IsStereoEnabled() : false)
132   Вызывает JsonObject->SetStringField(TEXT("vendor"), RHIVendorIdToString())
133   Вызывает JsonObject->SetStringField(TEXT("adapterName"), GRHIAdapterName)
134   Вызывает JsonObject->SetStringField(TEXT("adapterInternalDriverVersion"), GRHIAdapterInternalDriverVersion)
135   Вызывает JsonObject->SetStringField(TEXT("adapterUserDriverVersion"), GRHIAdapterUserDriverVersion)
136   Вызывает JsonObject->SetStringField(TEXT("uniqueDeviceId"), FPlatformMisc::GetDeviceId())
138   Объявляет — Scalability::FQualityLevels QualityLevels = Scalability::GetQualityLevels();
139   Вызывает JsonObject->SetNumberField(TEXT("resolutionQuality"), QualityLevels.ResolutionQuality)
140   Вызывает JsonObject->SetNumberField(TEXT("viewDistanceQuality"), QualityLevels.ViewDistanceQuality)
141   Вызывает JsonObject->SetNumberField(TEXT("antiAliasingQuality"), QualityLevels.AntiAliasingQuality)
142   Вызывает JsonObject->SetNumberField(TEXT("shadowQuality"), QualityLevels.ShadowQuality)
143   Вызывает JsonObject->SetNumberField(TEXT("globalIlluminationQuality"), QualityLevels.GlobalIlluminationQuality)
144   Вызывает JsonObject->SetNumberField(TEXT("reflectionQuality"), QualityLevels.ReflectionQuality)
145   Вызывает JsonObject->SetNumberField(TEXT("postProcessQuality"), QualityLevels.PostProcessQuality)
146   Вызывает JsonObject->SetNumberField(TEXT("textureQuality"), QualityLevels.TextureQuality)
147   Вызывает JsonObject->SetNumberField(TEXT("effectsQuality"), QualityLevels.EffectsQuality)
148   Вызывает JsonObject->SetNumberField(TEXT("foliageQuality"), QualityLevels.FoliageQuality)
149   Вызывает JsonObject->SetNumberField(TEXT("shadingQuality"), QualityLevels.ShadingQuality)
151   Вызывает JsonObject->SetBoolField(TEXT("bHasComparisonRules"), true)
152   Вызывает JsonObject->SetNumberField(TEXT("toleranceRed"), 8)
153   Вызывает JsonObject->SetNumberField(TEXT("toleranceGreen"), 8)
154   Вызывает JsonObject->SetNumberField(TEXT("toleranceBlue"), 8)
155   Вызывает JsonObject->SetNumberField(TEXT("toleranceAlpha"), 8)
156   Вызывает JsonObject->SetNumberField(TEXT("toleranceMinBrightness"), 0)
157   Вызывает JsonObject->SetNumberField(TEXT("toleranceMaxBrightness"), 255)
158   Вызывает JsonObject->SetNumberField(TEXT("maximumLocalError"), MaxLocalError)
159   Вызывает JsonObject->SetNumberField(TEXT("maximumGlobalError"), MaxGlobalError)
160   Вызывает JsonObject->SetBoolField(TEXT("bIgnoreAntiAliasing"), true)
161   Вызывает JsonObject->SetBoolField(TEXT("bIgnoreColors"), false)
166   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&MetadataJsonString);
167   Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
168   Вызывает GLog->Log(FString::Printf(TEXT("Gameplay Automation Screenshot Metadata Serialized to %d characters"), MetadataJsonString.Len()))
173   Записывает в DeterminedPath значение FPaths::AutomationDir() / TEXT("Incoming") / MapName / ScreenshotName / FPlatformProperties::IniPlatformName()
176   Объявляет — FString HardwareDetailsString;
177   Объявляет — FString HardwareDetails = FHardwareInfo::GetHardwareDetailsString();
179   Объявляет — FString RHIString;
180   Объявляет — FString RHILookup = NAME_RHI.ToString() + TEXT("=");
181   Если (FParse::Value(*HardwareDetails, *RHILookup, RHIString))
183     Записывает в HardwareDetailsString значение (HardwareDetailsString + TEXT("_")) + RHIString
186   Объявляет — FString TextureFormatString;
187   Объявляет — FString TextureFormatLookup = NAME_TextureFormat.ToString() + TEXT("=");
188   Если (FParse::Value(*HardwareDetails, *TextureFormatLookup, TextureFormatString))
190     Записывает в HardwareDetailsString значение (HardwareDetailsString + TEXT("_")) + TextureFormatString
193   Объявляет — FString DeviceTypeString;
194   Объявляет — FString DeviceTypeLookup = NAME_DeviceType.ToString() + TEXT("=");
195   Если (FParse::Value(*HardwareDetails, *DeviceTypeLookup, DeviceTypeString))
197     Записывает в HardwareDetailsString значение (HardwareDetailsString + TEXT("_")) + TextureFormatString
201   Записывает в HardwareDetailsString значение (HardwareDetailsString + TEXT("_")) + FeatureLevel
203   Если (HardwareDetailsString.Len() > 0)
206     Вызывает HardwareDetailsString.RightChopInline(1, EAllowShrinking::No)
211   Объявляет — FString DeviceIdString = FPlatformMisc::GetDeviceId();
212   Если (DeviceIdString.IsEmpty())
214     Записывает в DeviceIdString значение FGuid::NewGuid().ToString(EGuidFormats::Short).ToLower()
218   Записывает в DeterminedPath значение DeterminedPath / HardwareDetailsString
219   Записывает в DeterminedPath значение DeterminedPath / DeviceIdString + TEXT(".png")
222   Записывает в AutomationViewExtension значение FSceneViewExtensions::NewExtension<FAutomationUtilsGameplayViewExtension>()
224   Вызывает GLog->Log(FString::Printf(TEXT("Determined Path for screenshot \"%s\" to be %s"), *ScreenshotName, *DeterminedPath))
226 Иначе
228   Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("FAutomationUtilsGameplayScreenshotInstanceAutoCleanup"), 0.1f, [this](float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FAutomationUtilsGameplayScreenshotInstanceAutoCleanup); FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(ScreenshotName); return false; })
```

<a id="sym-216915"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance::__anon1a09156c0102

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 229 · function

```
FAutomationUtilsGameplayAutomationScreenshotInstance::FAutomationUtilsGameplayAutomationScreenshotInstance::__anon1a09156c0102(float)
```

Лямбда AST · строки 229–233

```
228 Захват лямбды — [this]
230 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAutomationUtilsGameplayScreenshotInstanceAutoCleanup)
231 Вызывает FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(ScreenshotName)
232 Возвращает false
```

<a id="sym-216916"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::~FAutomationUtilsGameplayAutomationScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 237 · function

```
FAutomationUtilsGameplayAutomationScreenshotInstance::~FAutomationUtilsGameplayAutomationScreenshotInstance()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает Unbind()
```

<a id="sym-216917"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::HandleScreenshotData

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 242 · function

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::HandleScreenshotData(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST с фрагментами · строки 242–268

```
244 Вызывает check(IsInGameThread())
247 Вызывает GLog->Log(FString::Printf(TEXT("Gameplay Automation Screenshot \"%s\" taken with size: %d x %d"), *ScreenshotName, InSizeX, InSizeY))
250 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(DeterminedPath), true)
253 Объявляет — TArray64<uint8> CompressedBitmap;
254 Вызывает FImageUtils::PNGCompressImageArray(InSizeX, InSizeY, TArrayView64<const FColor>(InImageData.GetData(), InImageData.Num()), CompressedBitmap)
255 Вызывает FFileHelper::SaveArrayToFile(CompressedBitmap, *DeterminedPath)
256 Вызывает GLog->Log(FString::Printf(TEXT("Saved %" INT64_FMT " bytes of screenshot image to %s"), CompressedBitmap.Num(), *DeterminedPath))
259 Объявляет — FString MetadataPath = FPaths::ChangeExtension(DeterminedPath, TEXT("json"));
260 Вызывает FFileHelper::SaveStringToFile(MetadataJsonString, *MetadataPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
261 Вызывает GLog->Log(FString::Printf(TEXT("Saved %d bytes of metadata json to %s"), MetadataJsonString.Len(), *MetadataPath))
264 Вызывает AutomationViewExtension.Reset()
267 Вызывает FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(ScreenshotName)
```

<a id="sym-216918"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::WorldDestroyed

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 270 · function

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::WorldDestroyed(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 270–278

```
272 Если (InLevel == nullptr && InWorld == World.Get())
274   Вызывает GLog->Log(FString::Printf(TEXT("Screenshot \"%s\" skipped - level was removed from world before we got our screenshot"), *ScreenshotName))
276   Вызывает FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(ScreenshotName)
```

<a id="sym-216919"></a>

## FAutomationUtilsGameplayAutomationScreenshotInstance::Unbind

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 280 · function

```
void FAutomationUtilsGameplayAutomationScreenshotInstance::Unbind()
```

AST · строки 280–287

```
282 Если (GEngine && GEngine->GameViewport)
284   Вызывает GEngine->GameViewport->OnScreenshotCaptured().RemoveAll(this)
286 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
```

<a id="sym-216920"></a>

## FAutomationUtilsGameplayAutomationScreenshotFactory::CreateScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 291 · function

```
bool FAutomationUtilsGameplayAutomationScreenshotFactory::CreateScreenshotInstance(const FString ScreenshotName,float MaxGlobalError,float MaxLocalError,FString MapNameOverride)
```

AST · строки 291–310

```
293 Если (ManagedScreenshotInstances.Contains(ScreenshotName))
295   Вызывает GLog->Log(FString::Printf(TEXT("Cannot create GameplayScreenshotInstance - One with the name \"%s\" already exists!"), *ScreenshotName))
296   Возвращает false
298 Иначе
298   Если (!(GEngine && GEngine->GameViewport))
301     Вызывает GLog->Log(TEXT("Cannot create GameplayScreenshotInstance - either GEngine or GameViewport is null!"))
302     Возвращает false
304   Иначе
306     Вызывает ManagedScreenshotInstances.Add(ScreenshotName, new FAutomationUtilsGameplayAutomationScreenshotInstance(ScreenshotName, MaxGlobalError, MaxLocalError, MapNameOverride))
307     Вызывает GLog->Log(FString::Printf(TEXT("Created GameplayScreenshotInstance \"%s\""), *ScreenshotName))
308     Возвращает true
```

<a id="sym-216921"></a>

## FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 312 · function

```
bool FAutomationUtilsGameplayAutomationScreenshotFactory::RequestDeleteScreenshotInstance(const FString ScreenshotName)
```

AST · строки 312–326

```
314 Если (!ManagedScreenshotInstances.Contains(ScreenshotName))
316   Вызывает GLog->Log(ELogVerbosity::Error, FString::Printf(TEXT("Tried to remove GameplayScreenshotInstance \"%s\", but it did not exist!"), *ScreenshotName))
317   Возвращает false
319 Иначе
321   Операция — delete ManagedScreenshotInstances[ScreenshotName]
322   Вызывает ManagedScreenshotInstances.Remove(ScreenshotName)
323   Вызывает GLog->Log(FString::Printf(TEXT("Removed GameplayScreenshotInstance \"%s\""), *ScreenshotName))
324   Возвращает true
```

<a id="sym-216922"></a>

## UAutomationUtilsBlueprintLibrary::UAutomationUtilsBlueprintLibrary

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 335 · function

```
UAutomationUtilsBlueprintLibrary::UAutomationUtilsBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 335–338

```
336 Инициализирует — : Super(ObjectInitializer)
337 Пустое тело функции.
```

<a id="sym-216923"></a>

## UAutomationUtilsBlueprintLibrary::TakeGameplayAutomationScreenshot

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 340 · function

```
void UAutomationUtilsBlueprintLibrary::TakeGameplayAutomationScreenshot(const FString ScreenshotName,float MaxGlobalError,float MaxLocalError,FString MapNameOverride)
```

AST · строки 340–377

```
342 Вызывает FlushAsyncLoading()
344 Объявляет — UWorld* CurrentWorld{ nullptr };
346 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
348   Если (UWorld* GameWorld = GameEngine->GetGameWorld())
350     Записывает в CurrentWorld значение GameWorld
351     Вызывает GameWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
356 Если (!FPlatformProperties::RequiresCookedData())
358   Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(CurrentWorld)
360   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
364 Вызывает IStreamingManager::Get().StreamAllResources(0.0f)
367 Вызывает UTexture::ForceUpdateTextureStreaming()
370 Если (!FAutomationUtilsGameplayAutomationScreenshotFactory::CreateScreenshotInstance(ScreenshotName, MaxGlobalError, MaxLocalError, MapNameOverride))
372   Вызывает GLog->Log(ELogVerbosity::Error, FString::Printf(TEXT("Failed to create GameplayAutomationScreenshot Instance for \"%s\"!"), *ScreenshotName))
376 Вызывает FScreenshotRequest::RequestScreenshot(ScreenshotName, false, true)
```

<a id="sym-216924"></a>

## UAutomationUtilsBlueprintLibrary::AddAutomationMountPoint

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 379 · function

```
void UAutomationUtilsBlueprintLibrary::AddAutomationMountPoint(const FString & RootPath)
```

AST · строки 379–382

```
381 Вызывает FPackageName::RegisterMountPoint(RootPath, FPaths::AutomationTransientDir())
```

<a id="sym-216925"></a>

## UAutomationUtilsBlueprintLibrary::RemoveAutomationMountPoint

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 384 · function

```
void UAutomationUtilsBlueprintLibrary::RemoveAutomationMountPoint(const FString & RootPath)
```

AST · строки 384–387

```
386 Вызывает FPackageName::UnRegisterMountPoint(RootPath, FPaths::AutomationTransientDir())
```

<a id="sym-216926"></a>

## UAutomationUtilsBlueprintLibrary::FinishAllAssetCompilation

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Private/AutomationUtilsBlueprintLibrary.cpp, строка 389 · function

```
void UAutomationUtilsBlueprintLibrary::FinishAllAssetCompilation()
```

AST · строки 389–396

```
394 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
395 Вызывает FlushRenderingCommands()
```

<a id="sym-216927"></a>

## UAutomationUtilsBlueprintLibrary::TakeGameplayAutomationScreenshot

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Public/AutomationUtilsBlueprintLibrary.h, строка 18 · prototype

```
UE_API void UAutomationUtilsBlueprintLibrary::TakeGameplayAutomationScreenshot(const FString ScreenshotName,float MaxGlobalError=.02,float MaxLocalError=.12,FString MapNameOverride=TEXT (""))
```

[Разбор связанной реализации](symbols-0217.md#sym-216923)

<a id="sym-216928"></a>

## UAutomationUtilsBlueprintLibrary::AddAutomationMountPoint

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Public/AutomationUtilsBlueprintLibrary.h, строка 26 · prototype

```
UE_API void UAutomationUtilsBlueprintLibrary::AddAutomationMountPoint(const FString & RootPath=TEXT ("/Automation/"))
```

[Разбор связанной реализации](symbols-0217.md#sym-216924)

Комментарий исходника

```
Registers a virtual mount point rooted at FPaths::AutomationTransientDir().
Call RemoveAutomationMountPoint to unregister when done.
@param RootPath  Virtual root path.
```

<a id="sym-216929"></a>

## UAutomationUtilsBlueprintLibrary::RemoveAutomationMountPoint

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Public/AutomationUtilsBlueprintLibrary.h, строка 33 · prototype

```
UE_API void UAutomationUtilsBlueprintLibrary::RemoveAutomationMountPoint(const FString & RootPath=TEXT ("/Automation/"))
```

[Разбор связанной реализации](symbols-0217.md#sym-216925)

Комментарий исходника

```
Unregisters a mount point previously registered with AddAutomationMountPoint.
@param RootPath  Virtual root path.
```

<a id="sym-216930"></a>

## UAutomationUtilsBlueprintLibrary::FinishAllAssetCompilation

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/Public/AutomationUtilsBlueprintLibrary.h, строка 43 · prototype

```
UE_API void UAutomationUtilsBlueprintLibrary::FinishAllAssetCompilation()
```

[Разбор связанной реализации](symbols-0217.md#sym-216926)

Комментарий исходника

```
Blocks the game thread until all in-flight asset compilation finishes and
the render thread has drained the followup commands the compile workers
posted. Use this in test teardown before deleting assets whose shader
compilation might still be in flight; otherwise GC can destroy an FMaterial
mid-compile and hit ~FMaterial's RenderingThreadCompilingShaderMapId == 0 assert.
```

<a id="sym-216931"></a>

## FAutomationUtilsEditorModule::StartupModule

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/AutomationUtilsEditor.cpp, строка 11 · function

```
void FAutomationUtilsEditorModule::StartupModule()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-216932"></a>

## FAutomationUtilsEditorModule::ShutdownModule

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/AutomationUtilsEditor.cpp, строка 16 · function

```
void FAutomationUtilsEditorModule::ShutdownModule()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-216933"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/AutomationUtilsEditor.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FAutomationUtilsEditorModule,AutomationUtilsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-216934"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/ScreenshotComparisonCommandlet.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenshotComparison)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216935"></a>

## UScreenshotComparisonCommandlet::UScreenshotComparisonCommandlet

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/ScreenshotComparisonCommandlet.cpp, строка 16 · function

```
UScreenshotComparisonCommandlet::UScreenshotComparisonCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-216936"></a>

## UScreenshotComparisonCommandlet::Main

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Private/ScreenshotComparisonCommandlet.cpp, строка 21 · function

```
int32 UScreenshotComparisonCommandlet::Main(const FString & CmdLineParameters)
```

AST · строки 21–135

```
23 Объявляет — FString IncomingPath = FPaths::AutomationDir() / TEXT("Incoming/");
24 Объявляет — FString GroundTruthPath = FPaths::ProjectDir() / TEXT("Test") / TEXT("Screenshots/");
26 Объявляет — TArray<FString> MapList;
27 Объявляет — FString MapListStr;
28 Если (FParse::Value(*CmdLineParameters, TEXT("Maps="), MapListStr))
30   Вызывает MapListStr.ParseIntoArray(MapList, TEXT("+"), true)
33 Вызывает UE_LOGF(LogScreenshotComparison, Log, "Incoming Path: %ls", *IncomingPath)
34 Вызывает UE_LOGF(LogScreenshotComparison, Log, "Ground Truth Path: %ls", *GroundTruthPath)
37 Объявляет — TArray<FString> FilesToCompare;
38 Если (FPaths::DirectoryExists(IncomingPath))
40   Объявляет — FString AbsoluteIncomingPath = IncomingPath;
41   Вызывает FPaths::MakePathRelativeTo(AbsoluteIncomingPath, *FPaths::RootDir())
42   Записывает в AbsoluteIncomingPath значение FPaths::RootDir() / AbsoluteIncomingPath
45   Если (MapList.Num())
47     Перебор — for (FString LevelName : MapList)
49       Объявляет — TArray<FString> LevelFiles;
50       Вызывает IFileManager::Get().FindFilesRecursive(LevelFiles, *(AbsoluteIncomingPath / LevelName), TEXT("*.png"), true, false)
51       Вызывает FilesToCompare.Append(LevelFiles)
54   Иначе
57     Вызывает IFileManager::Get().FindFilesRecursive(FilesToCompare, *AbsoluteIncomingPath, TEXT("*.png"), true, false)
61 Если (FilesToCompare.Num())
63   Вызывает UE_LOGF(LogScreenshotComparison, Log, "Comparing %d screenshots", FilesToCompare.Num())
65 Иначе
67   Вызывает UE_LOGF(LogScreenshotComparison, Warning, "Found no screenshots (*.png) in IncomingPath %ls", *IncomingPath)
73 Объявляет — IScreenShotToolsModule& ScreenShotModule = FModuleManager::LoadModuleChecked<IScreenShotToolsModule>("ScreenShotComparisonTools");
74 Объявляет — IScreenShotManagerPtr ScreenshotManager = ScreenShotModule.GetScreenShotManager();
75 Объявляет — int32 New = 0;
76 Объявляет — int32 Fails = 0;
77 Объявляет — int32 Passes = 0;
78 Перебор — for (FString ScreenshotName : FilesToCompare)
81   Объявляет — FString ApprovedMetadataFile = FPaths::ChangeExtension(ScreenshotName, ".json");
83   Объявляет — FString Json;
84   Если (FFileHelper::LoadFileToString(Json, *ApprovedMetadataFile))
86     Объявляет — FAutomationScreenshotMetadata Metadata;
87     Если (FJsonObjectConverter::JsonObjectStringToUStruct(Json, &Metadata, 0, 0))
91       Объявляет — FImageComparisonResult Result = ScreenshotManager->CompareScreenshotAsync(ScreenshotName, Metadata, EScreenShotCompareOptions::KeepImage).Get();
92       Если (Result.IsNew())
94         Вызывает UE_LOGF(LogScreenshotComparison, Warning, "Incoming file %ls is new", *Result.IncomingFilePath)
95         Операция — New++
97       Иначе
97         Если (Result.AreSimilar())
99           Вызывает UE_LOGF(LogScreenshotComparison, Log, "Incoming file %ls is similar!  (Global %f, Local %f)", *Result.IncomingFilePath, Result.GlobalDifference, Result.MaxLocalDifference)
101           Операция — Passes++
103         Иначе
105           Вызывает UE_LOGF(LogScreenshotComparison, Error, "Incoming file %ls is different! (Global %f, Local %f) : %ls", *Result.IncomingFilePath, Result.GlobalDifference, Result.MaxLocalDifference, *Result.ErrorMessage.ToString())
107           Операция — Fails++
110     Иначе
112       Вызывает UE_LOGF(LogScreenshotComparison, Error, "Failed to parse JSON for %ls into screenshot meta data", *ScreenshotName)
116   Иначе
118     Вызывает UE_LOGF(LogScreenshotComparison, Error, "Failed to load JSON for %ls", *ScreenshotName)
122 Объявляет — int32 Total = New + Passes + Fails;
123 Если (Total)
125   Вызывает UE_LOGF(LogScreenshotComparison, Log, "Comparison Complete!  (New: %d (%.2f%%), Fail: %d (%.2f%%), Pass: %d (%.2f%%)", New, (float)New / Total * 100, Fails, (float)Fails / Total * 100, Passes, (float)Passes / Total * 100)
128 Иначе
130   Вызывает UE_LOGF(LogScreenshotComparison, Log, "Comparison Complete!")
134 Возвращает 0
```

<a id="sym-216937"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Public/ScreenshotComparisonCommandlet.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenshotComparison,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216938"></a>

## UScreenshotComparisonCommandlet::Main

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/Public/ScreenshotComparisonCommandlet.h, строка 17 · prototype

```
int32 UScreenshotComparisonCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-0217.md#sym-216936)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-216939"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaDisplayCluster,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216940"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaDisplayCluster)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216941"></a>

## FAvaDisplayClusterModule::StartupModule

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterModule.cpp, строка 12 · function

```
void FAvaDisplayClusterModule::StartupModule()
```

AST · строки 12–16

```
14 Записывает в SyncEventsFeature значение MakeUnique<FAvaDisplayClusterSynchronizedEventsFeature>()
15 Вызывает IModularFeatures::Get().RegisterModularFeature(IAvaMediaSynchronizedEventsFeature::GetModularFeatureName(), SyncEventsFeature.Get())
```

<a id="sym-216942"></a>

## FAvaDisplayClusterModule::ShutdownModule

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterModule.cpp, строка 18 · function

```
void FAvaDisplayClusterModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAvaMediaSynchronizedEventsFeature::GetModularFeatureName(), SyncEventsFeature.Get())
21 Вызывает SyncEventsFeature.Reset()
```

<a id="sym-216943"></a>

## FAvaDisplayClusterModule::StartupModule

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterModule.h, строка 15 · prototype

```
void FAvaDisplayClusterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216941)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-216944"></a>

## FAvaDisplayClusterModule::ShutdownModule

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/AvaDisplayClusterModule.h, строка 16 · prototype

```
void FAvaDisplayClusterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0217.md#sym-216942)

<a id="sym-216945"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSyncEventsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaDisplayClusterSyncEvents,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-216946"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::FAvaDisplayClusterSynchronizedEventDispatcher

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 37 · function

```
FAvaDisplayClusterSynchronizedEventDispatcher::FAvaDisplayClusterSynchronizedEventDispatcher(const FString & InSignature)
```

AST · строки 37–45

```
38 Инициализирует — : Signature(InSignature)
40 Если (const IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
42   Записывает в NodeId значение ClusterManager->GetNodeId()
43   Вызывает ClusterManager->GetNodeIds(AllNodeIds)
```

<a id="sym-216947"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::GetFrameInfo

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 47 · function

```
FString FAvaDisplayClusterSynchronizedEventDispatcher::GetFrameInfo() const
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%s (disp:%s)"), *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *Signature)
```

<a id="sym-216948"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::OnClusterEventReceived

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 52 · function

```
void FAvaDisplayClusterSynchronizedEventDispatcher::OnClusterEventReceived(const FAvaDisplayClusterClusterEventPayload & InPayload)
```

AST · строки 52–141

```
54 Объявляет — using namespace UE::AvaDisplayCluster::Private;
56 Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Received cluster event \"%ls\" (count:%d) from \"%ls\".", *GetFrameInfo(), *InPayload.Signature, InPayload.EmitCount, *InPayload.NodeId)
68 Если (ReadyEvents.Contains(InPayload.Signature))
70   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Event \"%ls\" is already ready on \"%ls\".", *GetFrameInfo(), *InPayload.Signature, *NodeId)
73   Если (PendingEvents.Contains(InPayload.Signature))
75     Вызывает PendingEvents.Remove(InPayload.Signature)
76     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Event \"%ls\" was pending on \"%ls\". Removing...", *GetFrameInfo(), *InPayload.Signature, *NodeId)
80   Если (TrackedEvents.Contains(InPayload.Signature))
82     Вызывает TrackedEvents.Remove(InPayload.Signature)
83     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Event \"%ls\" was tracked on \"%ls\". Removing...", *GetFrameInfo(), *InPayload.Signature, *NodeId)
86   Завершает вызов без значения
89 Если (TUniquePtr<FAvaDisplayClusterSynchronizedEvent>* FoundEvent = PendingEvents.Find(InPayload.Signature))
91   Вызывает (*FoundEvent)->NodeInfo.Mark(InPayload.NodeId)
93   Если ((*FoundEvent)->NodeInfo.IsAllMarked(AllNodeIds))
95     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Event \"%ls\" is ready on \"%ls\".", *GetFrameInfo(), *InPayload.Signature, *NodeId)
97     Если (CVarSyncEarlyDispatch.GetValueOnAnyThread())
99       Вызывает DispatchEvent((*FoundEvent).Get(), FAvaDisplayClusterTimeStamp::Now())
101     Иначе
103       Вызывает ReadyEvents.Add(InPayload.Signature, MoveTemp(*FoundEvent))
106     Вызывает PendingEvents.Remove(InPayload.Signature)
109 Иначе
114   Если (NodeId == InPayload.NodeId)
116     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Error, "%ls Tracking Event \"%ls\" on \"%ls\" (same node).", *GetFrameInfo(), *InPayload.Signature, *NodeId)
122   Если (const TUniquePtr<FAvaDisplayClusterTrackedClusterEvent>* FoundTrackedEvent = TrackedEvents.Find(InPayload.Signature))
124     Вызывает (*FoundTrackedEvent)->NodeInfo.Mark(InPayload.NodeId)
125     Записывает в (*FoundTrackedEvent)->ReceivedTimeStamp значение FAvaDisplayClusterTimeStamp::Now()
127     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Tracked Event \"%ls\" touched (on \"%ls\"): Marking \"%ls\".", *GetFrameInfo(), *InPayload.Signature, *NodeId, *InPayload.NodeId)
130   Иначе
132     Объявляет — TUniquePtr<FAvaDisplayClusterTrackedClusterEvent> TrackedEvent = MakeUnique<FAvaDisplayClusterTrackedClusterEvent>();
133     Вызывает TrackedEvent->NodeInfo.Mark(InPayload.NodeId)
134     Записывает в TrackedEvent->ReceivedTimeStamp значение FAvaDisplayClusterTimeStamp::Now()
135     Вызывает TrackedEvents.Add(InPayload.Signature, MoveTemp(TrackedEvent))
137     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Tracked Event \"%ls\" created (on \"%ls\"): Marking for \"%ls\".", *GetFrameInfo(), *InPayload.Signature, *NodeId, *InPayload.NodeId)
```

<a id="sym-216949"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::EmitClusterEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 143 · function

```
void FAvaDisplayClusterSynchronizedEventDispatcher::EmitClusterEvent(FAvaDisplayClusterSynchronizedEvent & InEvent,const FAvaDisplayClusterTimeStamp & InNow,IDisplayClusterClusterManager * InClusterManager)
```

AST · строки 143–166

```
145 Объявляет — using namespace UE::AvaDisplayCluster::Private;
146 Если (InClusterManager)
148   Операция — ++InEvent.EmitCount
150   Объявляет — FArrayWriter ArrayWriter;
151   Вызывает FAvaDisplayClusterClusterEventPayload::Serialize(ArrayWriter, Signature, InEvent.Signature, NodeId, InEvent.EmitCount)
153   Объявляет — FDisplayClusterClusterEventBinary ClusterEvent;
154   Записывает в ClusterEvent.bIsSystemEvent значение true
155   Записывает в ClusterEvent.bShouldDiscardOnRepeat значение false
156   Записывает в ClusterEvent.EventId значение SynchronizedEventsClusterEventId
157   Записывает в ClusterEvent.EventData значение MoveTemp(ArrayWriter)
158   Объявляет — constexpr bool bEmitFromPrimaryOnly = false;
159   Вызывает InClusterManager->EmitClusterEventBinary(ClusterEvent, bEmitFromPrimaryOnly)
161   Записывает в InEvent.LastEmitTimeStamp значение InNow
163   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Emitting cluster event \"%ls\" (count:%d) from \"%ls\".", *GetFrameInfo(), *InEvent.Signature, InEvent.EmitCount, *NodeId)
```

<a id="sym-216950"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 168 · function

```
void FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvent(const FAvaDisplayClusterSynchronizedEvent * InEvent,const FAvaDisplayClusterTimeStamp & InNow) const
```

AST · строки 168–188

```
170 Вызывает check(IsInGameThread())
171 Объявляет — using namespace UE::AvaDisplayCluster::Private;
172 Если (!InEvent)
174   Завершает вызов без значения
177 Если (InEvent->Function)
179   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Invoking Event \"%ls\" on \"%ls\", wait time: %.2f ms (%d frames).", *GetFrameInfo(), *InEvent->Signature, *NodeId, InEvent->PushTimeStamp.GetWaitTimeInMs(InNow), InEvent->PushTimeStamp.GetWaitTimeInFrames(InNow))
182   Вызывает InEvent->Function()
184 Иначе
186   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Error, "%ls Unbound Event \"%ls\" on \"%ls\".", *GetFrameInfo(), *InEvent->Signature, *NodeId)
```

<a id="sym-216951"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::PushEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 190 · function

```
bool FAvaDisplayClusterSynchronizedEventDispatcher::PushEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 190–235

```
192 Вызывает check(IsInGameThread())
193 Объявляет — using namespace UE::AvaDisplayCluster::Private;
195 Объявляет — TUniquePtr<FAvaDisplayClusterSynchronizedEvent> Event = MakeUnique<FAvaDisplayClusterSynchronizedEvent>(MoveTemp(InEventSignature), MoveTemp(InFunction));
198 Записывает в Event->PushTimeStamp значение FAvaDisplayClusterTimeStamp::Now()
200 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
201 Если (ClusterManager && IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
203   Если (PendingEvents.Contains(Event->Signature))
205     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Event \"%ls\" is already pushed on \"%ls\".", *GetFrameInfo(), *Event->Signature, *NodeId)
206     Возвращает false
210   Если (const TUniquePtr<FAvaDisplayClusterTrackedClusterEvent>* FoundEvent = TrackedEvents.Find(Event->Signature))
212     Записывает в Event->NodeInfo.NodeIds значение MoveTemp((*FoundEvent)->NodeInfo.NodeIds)
213     Вызывает TrackedEvents.Remove(Event->Signature)
216   Объявляет — const TUniquePtr<FAvaDisplayClusterSynchronizedEvent>& AddedEvent = PendingEvents.Add(Event->Signature, MoveTemp(Event));
217   Вызывает EmitClusterEvent(*AddedEvent, AddedEvent->PushTimeStamp, ClusterManager)
219 Иначе
221   Если (CVarSyncEarlyDispatch.GetValueOnAnyThread())
223     Вызывает DispatchEvent(Event.Get(), Event->PushTimeStamp)
225   Иначе
227     Если (ReadyEvents.Contains(Event->Signature))
229       Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Event \"%ls\" is already \"ready\" on \"%ls\". Previous event will be discarded.", *GetFrameInfo(), *Event->Signature, *NodeId)
231     Вызывает ReadyEvents.Add(Event->Signature, MoveTemp(Event))
234 Возвращает true
```

<a id="sym-216952"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::GetEventState

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 237 · function

```
EAvaMediaSynchronizedEventState FAvaDisplayClusterSynchronizedEventDispatcher::GetEventState(const FString & InEventSignature) const
```

AST · строки 237–252

```
239 Если (PendingEvents.Contains(InEventSignature))
241   Возвращает EAvaMediaSynchronizedEventState::Pending
243 Если (ReadyEvents.Contains(InEventSignature))
245   Возвращает EAvaMediaSynchronizedEventState::Ready
247 Если (TrackedEvents.Contains(InEventSignature))
249   Возвращает EAvaMediaSynchronizedEventState::Tracked
251 Возвращает EAvaMediaSynchronizedEventState::NotFound
```

<a id="sym-216953"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvents

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.cpp, строка 254 · function

```
void FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvents()
```

AST · строки 254–326

```
256 Вызывает check(IsInGameThread())
257 Объявляет — using namespace UE::AvaDisplayCluster::Private;
258 Объявляет — const FAvaDisplayClusterTimeStamp Now = FAvaDisplayClusterTimeStamp::Now();
260 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
264 Если (ClusterManager)
266   Вызывает ClusterManager->GetNodeIds(AllNodeIds)
269 Объявляет — const double RepeatTimeoutInMs = CVarSyncRepeatTimeout.GetValueOnAnyThread();
270 Объявляет — const double DispatchTimeoutInMs = CVarSyncDispatchTimeout.GetValueOnAnyThread();
272 Цикл — for (TMap<FString, TUniquePtr<FAvaDisplayClusterSynchronizedEvent>>::TIterator EventIt(PendingEvents); EventIt; ++EventIt)
274   Если (EventIt->Value->NodeInfo.IsAllMarked(AllNodeIds))
276     Вызывает DispatchEvent(EventIt->Value.Get(), Now)
277     Вызывает EventIt.RemoveCurrent()
278     Переходит к следующей итерации — continue;
282   Если (EventIt->Value->PushTimeStamp.GetWaitTimeInMs(Now) > DispatchTimeoutInMs)
284     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Pending Event \"%ls\" has timed out on \"%ls\". Wait time: %.2f ms", *GetFrameInfo(), *EventIt->Value->Signature, *NodeId, EventIt->Value->PushTimeStamp.GetWaitTimeInMs(Now))
287     Вызывает DispatchEvent(EventIt->Value.Get(), Now)
288     Вызывает EventIt.RemoveCurrent()
293     Переходит к следующей итерации — continue;
298   Если (EventIt->Value->LastEmitTimeStamp.GetWaitTimeInMs(Now) > RepeatTimeoutInMs)
300     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Re-emitting event \"%ls\" on \"%ls\".", *GetFrameInfo(), *EventIt->Value->Signature, *NodeId)
303     Вызывает EmitClusterEvent(*EventIt->Value, Now, ClusterManager)
308 Объявляет — const double TrackingTimeoutInMs = CVarSyncTrackingTimeout.GetValueOnAnyThread();
310 Цикл — for (TMap<FString, TUniquePtr<FAvaDisplayClusterTrackedClusterEvent>>::TIterator TrackedEventIt(TrackedEvents); TrackedEventIt; ++TrackedEventIt)
312   Если (TrackedEventIt->Value->ReceivedTimeStamp.GetWaitTimeInMs(Now) > TrackingTimeoutInMs)
314     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "%ls Tracked Event \"%ls\" has timed out on \"%ls\". Wait time: %.2f ms", *GetFrameInfo(), *TrackedEventIt->Key, *NodeId, TrackedEventIt->Value->ReceivedTimeStamp.GetWaitTimeInMs(Now))
317     Вызывает TrackedEventIt.RemoveCurrent()
321 Перебор — for (const TPair<FString, TUniquePtr<FAvaDisplayClusterSynchronizedEvent>>& Event : ReadyEvents)
323   Вызывает DispatchEvent(Event.Value.Get(), Now)
325 Вызывает ReadyEvents.Reset()
```

<a id="sym-216954"></a>

## FAvaDisplayClusterClusterEventPayload::Serialize

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 22 · function

```
void FAvaDisplayClusterClusterEventPayload::Serialize(FArchive & InArchive,FString & InOutDispatcher,FString & InOutSignature,FString & InOutNodeId,int32 & InOutEmitCount)
```

AST · строки 22–28

```
24 Операция — InArchive << InOutDispatcher
25 Операция — InArchive << InOutSignature
26 Операция — InArchive << InOutNodeId
27 Операция — InArchive << InOutEmitCount
```

<a id="sym-216955"></a>

## FAvaDisplayClusterClusterEventPayload::Serialize

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 30 · function

```
void FAvaDisplayClusterClusterEventPayload::Serialize(FArchive & InArchive)
```

Передаёт управление Serialize с аргументами InArchive, Dispatcher, Signature, NodeId, EmitCount. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Serialize(InArchive, Dispatcher, Signature, NodeId, EmitCount)
```

<a id="sym-216956"></a>

## FAvaDisplayClusterNodeInfo::Mark

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 38 · function

```
void FAvaDisplayClusterNodeInfo::Mark(const FString & InNodeId)
```

Передаёт управление NodeIds.Add с аргументами InNodeId. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает NodeIds.Add(InNodeId)
```

<a id="sym-216957"></a>

## FAvaDisplayClusterNodeInfo::IsAllMarked

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 43 · function

```
bool FAvaDisplayClusterNodeInfo::IsAllMarked(const TArray<FString> & InNodeIds) const
```

AST · строки 43–46

```
45 Возвращает NodeIds.Num() == InNodeIds.Num()
```

<a id="sym-216958"></a>

## FAvaDisplayClusterSynchronizedEvent::FAvaDisplayClusterSynchronizedEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 59 · function

```
FAvaDisplayClusterSynchronizedEvent::FAvaDisplayClusterSynchronizedEvent(const FString & InSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 59–62

```
60 Инициализирует — : FAvaMediaSynchronizedEvent(InSignature, MoveTemp(InFunction))
61 Пустое тело функции.
```

<a id="sym-216959"></a>

## FAvaDisplayClusterSynchronizedEvent::FAvaDisplayClusterSynchronizedEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 64 · function

```
FAvaDisplayClusterSynchronizedEvent::FAvaDisplayClusterSynchronizedEvent(FString && InSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 64–67

```
65 Инициализирует — : FAvaMediaSynchronizedEvent(MoveTemp(InSignature), MoveTemp(InFunction))
66 Пустое тело функции.
```

<a id="sym-216960"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::FAvaDisplayClusterSynchronizedEventDispatcher

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 85 · prototype

```
FAvaDisplayClusterSynchronizedEventDispatcher::FAvaDisplayClusterSynchronizedEventDispatcher(const FString & InSignature)
```

[Разбор связанной реализации](symbols-0217.md#sym-216946)

<a id="sym-216961"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::~FAvaDisplayClusterSynchronizedEventDispatcher

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 87 · prototype

```
FAvaDisplayClusterSynchronizedEventDispatcher::~FAvaDisplayClusterSynchronizedEventDispatcher()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-216962"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::GetFrameInfo

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 90 · prototype

```
FString FAvaDisplayClusterSynchronizedEventDispatcher::GetFrameInfo() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216947)

Комментарий исходника

```
Formatted frame info: time stamp and dispatcher's signature.
```

<a id="sym-216963"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::OnClusterEventReceived

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 92 · prototype

```
void FAvaDisplayClusterSynchronizedEventDispatcher::OnClusterEventReceived(const FAvaDisplayClusterClusterEventPayload & InPayload)
```

[Разбор связанной реализации](symbols-0217.md#sym-216948)

<a id="sym-216964"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::EmitClusterEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 94 · prototype

```
void FAvaDisplayClusterSynchronizedEventDispatcher::EmitClusterEvent(FAvaDisplayClusterSynchronizedEvent & InEvent,const FAvaDisplayClusterTimeStamp & InNow,IDisplayClusterClusterManager * InClusterManager)
```

[Разбор связанной реализации](symbols-0217.md#sym-216949)

<a id="sym-216965"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 96 · prototype

```
void FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvent(const FAvaDisplayClusterSynchronizedEvent * InEvent,const FAvaDisplayClusterTimeStamp & InNow) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216950)

<a id="sym-216966"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::PushEvent

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 99 · prototype

```
bool FAvaDisplayClusterSynchronizedEventDispatcher::PushEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0217.md#sym-216951)

Комментарий исходника

```
~ Begin IAvaMediaSynchronizedEventDispatcher
```

<a id="sym-216967"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::GetEventState

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 100 · prototype

```
EAvaMediaSynchronizedEventState FAvaDisplayClusterSynchronizedEventDispatcher::GetEventState(const FString & InEventSignature) const
```

[Разбор связанной реализации](symbols-0217.md#sym-216952)

<a id="sym-216968"></a>

## FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvents

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsDispatcher.h, строка 101 · prototype

```
void FAvaDisplayClusterSynchronizedEventDispatcher::DispatchEvents()
```

[Разбор связанной реализации](symbols-0217.md#sym-216953)

<a id="sym-216969"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaDisplayClusterSyncEvents)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-216970"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::FAvaDisplayClusterSynchronizedEventsFeature

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 19 · function

```
FAvaDisplayClusterSynchronizedEventsFeature::FAvaDisplayClusterSynchronizedEventsFeature()
```

AST · строки 19–26

```
21 Если (IDisplayCluster* DisplayCluster = FModuleManager::LoadModulePtr<IDisplayCluster>(IDisplayCluster::ModuleName))
23   Вызывает DisplayCluster->GetCallbacks().OnDisplayClusterStartSession().AddRaw(this, &FAvaDisplayClusterSynchronizedEventsFeature::OnDisplayClusterStartSession)
25 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FAvaDisplayClusterSynchronizedEventsFeature::OnEndFrame)
```

<a id="sym-216971"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::~FAvaDisplayClusterSynchronizedEventsFeature

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 28 · function

```
FAvaDisplayClusterSynchronizedEventsFeature::~FAvaDisplayClusterSynchronizedEventsFeature()
```

AST · строки 28–44

```
30 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
32 Если (IDisplayCluster::IsAvailable())
34   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().RemoveAll(this)
36   Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
38     Если (BinaryListener.IsBound())
40       Вызывает ClusterManager->RemoveClusterEventBinaryListener(BinaryListener)
```

<a id="sym-216972"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetName

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 46 · function

```
FName FAvaDisplayClusterSynchronizedEventsFeature::GetName() const
```

AST · строки 46–50

```
48 Объявляет — static const FName ImplementationName(TEXT("DisplayClusterSync"));
49 Возвращает ImplementationName
```

<a id="sym-216973"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayName

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 52 · function

```
FText FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayName() const
```

AST · строки 52–56

```
54 Объявляет — static const FText DisplayName = LOCTEXT("AvaDisplayClusterSyncDisplayName", "nDisplay Sync");
55 Возвращает DisplayName
```

<a id="sym-216974"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayDescription

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 58 · function

```
FText FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayDescription() const
```

AST · строки 58–63

```
60 Объявляет — static const FText DisplayDescription = LOCTEXT("AvaDisplayClusterSyncDescription", "Synchronize events over nDisplay using Cluster Events.");
62 Возвращает DisplayDescription
```

<a id="sym-216975"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetPriority

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 65 · function

```
int32 FAvaDisplayClusterSynchronizedEventsFeature::GetPriority() const
```

AST · строки 65–69

```
68 Возвращает GetDefaultPriority() + 10
```

<a id="sym-216976"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::CreateDispatcher

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 71 · function

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> FAvaDisplayClusterSynchronizedEventsFeature::CreateDispatcher(const FString & InSignature)
```

AST · строки 71–99

```
73 Объявляет — TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher> Dispatcher = MakeShared<FAvaDisplayClusterSynchronizedEventDispatcher>(InSignature);
76 Объявляет — const TWeakPtr<FAvaDisplayClusterSynchronizedEventDispatcher>* FoundDispatcherWeak = DispatchersWeak.Find(InSignature);
77 Если (FoundDispatcherWeak && FoundDispatcherWeak->IsValid())
79   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Error, "Dispatcher \"%ls\" already exist. Previous dispatcher will no longuer received events.", *InSignature)
83 Вызывает DispatchersWeak.Add(InSignature, Dispatcher.ToWeakPtr())
91 Объявляет — const TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher>* FoundTrackingDispatcher = TrackingDispatchers.Find(InSignature);
92 Если (FoundTrackingDispatcher && FoundTrackingDispatcher->IsValid())
94   Записывает в Dispatcher->TrackedEvents значение MoveTemp((*FoundTrackingDispatcher)->TrackedEvents)
96 Вызывает TrackingDispatchers.Remove(InSignature)
98 Возвращает Dispatcher
```

<a id="sym-216977"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnDisplayClusterStartSession

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 101 · function

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnDisplayClusterStartSession()
```

AST · строки 101–112

```
103 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
104 Если (!ClusterManager)
106   Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Error, "Display Cluster Manager is not available. Synchronized events will be disabled.")
107   Завершает вызов без значения
110 Записывает в BinaryListener значение FOnClusterEventBinaryListener::CreateRaw(this, &FAvaDisplayClusterSynchronizedEventsFeature::OnBinaryClusterEventReceived)
111 Вызывает ClusterManager->AddClusterEventBinaryListener(BinaryListener)
```

<a id="sym-216978"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnEndFrame

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 114 · function

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnEndFrame()
```

AST · строки 114–121

```
117 Перебор — for (const TPair<FString, TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher>>& TrackingDispatcher : TrackingDispatchers)
119   Вызывает TrackingDispatcher.Value->DispatchEvents()
```

<a id="sym-216979"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnBinaryClusterEventReceived

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.cpp, строка 123 · function

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnBinaryClusterEventReceived(const FDisplayClusterClusterEventBinary & InClusterEvent)
```

AST · строки 123–170

```
125 Если (InClusterEvent.EventId != FAvaDisplayClusterSynchronizedEventDispatcher::SynchronizedEventsClusterEventId)
127   Завершает вызов без значения
130 Объявляет — FMemoryReader Reader(InClusterEvent.EventData);
131 Объявляет — FAvaDisplayClusterClusterEventPayload Payload;
132 Вызывает Payload.Serialize(Reader)
134 Если (const TWeakPtr<FAvaDisplayClusterSynchronizedEventDispatcher>* FoundDispatcherWeak = DispatchersWeak.Find(Payload.Dispatcher))
136   Если (const TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher> FoundDispatcher = FoundDispatcherWeak->Pin())
138     Вызывает FoundDispatcher->OnClusterEventReceived(Payload)
139     Завершает вызов без значения
141   Иначе
143     Вызывает DispatchersWeak.Remove(Payload.Dispatcher)
149 Если (const TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher>* FoundTrackingDispatcher = TrackingDispatchers.Find(Payload.Dispatcher))
151   Если (*FoundTrackingDispatcher)
153     Вызывает (*FoundTrackingDispatcher)->OnClusterEventReceived(Payload)
154     Завершает вызов без значения
156   Иначе
158     Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Warning, "Stale Tracking Dispatcher Found.")
159     Вызывает TrackingDispatchers.Remove(Payload.Dispatcher)
163 Объявляет — const TSharedPtr<FAvaDisplayClusterSynchronizedEventDispatcher> TrackingDispatcher = MakeShared<FAvaDisplayClusterSynchronizedEventDispatcher>(Payload.Signature);
164 Вызывает TrackingDispatchers.Add(Payload.Signature, TrackingDispatcher)
166 Вызывает UE_LOGF(LogAvaDisplayClusterSyncEvents, Verbose, "%ls Tracking Dispatcher \"%ls\" created on \"%ls\".", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *TrackingDispatcher->Signature, *TrackingDispatcher->NodeId)
169 Вызывает TrackingDispatcher->OnClusterEventReceived(Payload)
```

<a id="sym-216980"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::FAvaDisplayClusterSynchronizedEventsFeature

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 14 · prototype

```
FAvaDisplayClusterSynchronizedEventsFeature::FAvaDisplayClusterSynchronizedEventsFeature()
```

[Разбор связанной реализации](symbols-0217.md#sym-216970)

<a id="sym-216981"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetName

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 18 · prototype

```
FName FAvaDisplayClusterSynchronizedEventsFeature::GetName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216972)

Комментарий исходника

```
~ Begin IAvaMediaSynchronizedEventsFeature
```

<a id="sym-216982"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayName

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 19 · prototype

```
FText FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216973)

<a id="sym-216983"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayDescription

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 20 · prototype

```
FText FAvaDisplayClusterSynchronizedEventsFeature::GetDisplayDescription() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216974)

<a id="sym-216984"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::GetPriority

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 21 · prototype

```
int32 FAvaDisplayClusterSynchronizedEventsFeature::GetPriority() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216975)

<a id="sym-216985"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::CreateDispatcher

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 22 · prototype

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> FAvaDisplayClusterSynchronizedEventsFeature::CreateDispatcher(const FString & InSignature)
```

[Разбор связанной реализации](symbols-0217.md#sym-216976)

<a id="sym-216986"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnDisplayClusterStartSession

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 27 · prototype

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnDisplayClusterStartSession()
```

[Разбор связанной реализации](symbols-0217.md#sym-216977)

Комментарий исходника

```
Event Handlers
```

<a id="sym-216987"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnEndFrame

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 28 · prototype

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnEndFrame()
```

[Разбор связанной реализации](symbols-0217.md#sym-216978)

<a id="sym-216988"></a>

## FAvaDisplayClusterSynchronizedEventsFeature::OnBinaryClusterEventReceived

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/SynchronizedEvents/AvaDisplayClusterSynchronizedEventsFeature.h, строка 29 · prototype

```
void FAvaDisplayClusterSynchronizedEventsFeature::OnBinaryClusterEventReceived(const FDisplayClusterClusterEventBinary & InClusterEvent)
```

[Разбор связанной реализации](symbols-0217.md#sym-216979)

<a id="sym-216989"></a>

## FAvaDisplayClusterTimeStamp::Now

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/Utils/AvaDisplayClusterTimeStamp.cpp, строка 7 · function

```
FAvaDisplayClusterTimeStamp FAvaDisplayClusterTimeStamp::Now()
```

AST · строки 7–10

```
9 Возвращает { FDateTime::Now(), GFrameNumber}
```

<a id="sym-216990"></a>

## FAvaDisplayClusterTimeStamp::Now

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/Utils/AvaDisplayClusterTimeStamp.h, строка 12 · prototype

```
FAvaDisplayClusterTimeStamp FAvaDisplayClusterTimeStamp::Now()
```

[Разбор связанной реализации](symbols-0217.md#sym-216989)

<a id="sym-216991"></a>

## FAvaDisplayClusterTimeStamp::GetWaitTimeInMs

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/Utils/AvaDisplayClusterTimeStamp.h, строка 14 · function

```
double FAvaDisplayClusterTimeStamp::GetWaitTimeInMs(const FAvaDisplayClusterTimeStamp & InNow) const
```

AST · строки 14–18

```
16 Объявляет — const FTimespan wait = InNow.Time - Time;
17 Возвращает wait.GetTotalMilliseconds()
```

<a id="sym-216992"></a>

## FAvaDisplayClusterTimeStamp::GetWaitTimeInFrames

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/Private/Utils/AvaDisplayClusterTimeStamp.h, строка 20 · function

```
uint32 FAvaDisplayClusterTimeStamp::GetWaitTimeInFrames(const FAvaDisplayClusterTimeStamp & InNow) const
```

AST · строки 20–23

```
22 Возвращает InNow.FrameNumber - FrameNumber
```

<a id="sym-216993"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::FAvaNavigationToolProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 63 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::FAvaNavigationToolProvider(const TSharedRef<IAvaSequencer> & InAvaSequencer)
```

AST · строки 63–67

```
64 Инициализирует — : WeakAvaSequencer(InAvaSequencer) , ToolCommands(MakeShared<FUICommandList>())
66 Пустое тело функции.
```

<a id="sym-216994"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetIdentifier

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 69 · function

```
FName UE::AvaSequencer::FAvaNavigationToolProvider::GetIdentifier() const
```

AST · строки 69–72

```
71 Возвращает Identifier
```

<a id="sym-216995"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 74 · function

```
TSet<TSubclassOf<UMovieSceneSequence>> UE::AvaSequencer::FAvaNavigationToolProvider::GetSupportedSequenceClasses() const
```

AST · строки 74–77

```
76 Возвращает { UAvaSequence::StaticClass() }
```

<a id="sym-216996"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 79 · function

```
FText UE::AvaSequencer::FAvaNavigationToolProvider::GetDefaultColumnView() const
```

AST · строки 79–82

```
81 Возвращает MotionDesignColumnViewName
```

<a id="sym-216997"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSaveState

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 84 · function

```
FNavigationToolSaveState * UE::AvaSequencer::FAvaNavigationToolProvider::GetSaveState(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 84–93

```
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (IAvaSceneInterface* const AvaScene = GetSceneInterface(InTool))
89     Возвращает &AvaScene->GetNavigationToolSaveState()
92 Возвращает nullptr
```

<a id="sym-216998"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::SetSaveState

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 95 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::SetSaveState(const UE::SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

AST · строки 95–103

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Если (IAvaSceneInterface* const AvaScene = GetSceneInterface(InTool))
100     Записывает в AvaScene->GetNavigationToolSaveState() значение InSaveState
```

<a id="sym-216999"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::BindCommands

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 105 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 105–153

```
107 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
108 Если (!AvaSequencer.IsValid())
110   Завершает вызов без значения
113 Вызывает InCommandList->Append(ToolCommands)
115 Объявляет — const FAvaSequenceNavigatorCommands& AvaSequenceNavigatorCommands = FAvaSequenceNavigatorCommands::Get();
116 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
118 Вызывает ToolCommands->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::DuplicateSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanDuplicateSelection))
122 Вызывает ToolCommands->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::DeleteSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanDeleteSelection))
126 Вызывает ToolCommands->MapAction(GenericCommands.Rename , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::RelabelSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanRelabelSelection))
130 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.AddNew , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::AddSequenceToSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanAddSequenceToSelection))
134 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.PlaySelected , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::PlaySelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanPlaySelection))
138 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.ContinueSelected , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::ContinueSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanContinueSelection))
142 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.StopSelected , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::StopSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanStopSelection))
146 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.ExportSequence , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::ExportSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanExportSelection))
150 Вызывает ToolCommands->MapAction(AvaSequenceNavigatorCommands.SpawnSequencePlayer , FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::SpawnPlayersForSelection) , FCanExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::CanSpawnPlayersForSelection))
```

<a id="sym-217000"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnActivate

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 155 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnActivate()
```

AST · строки 155–162

```
157 Вызывает ExtendToolToolBar()
158 Вызывает ExtendToolItemContextMenu()
160 Записывает в DragDropInitializedDelegate значение UE::SequenceNavigator::FNavigationToolExtender::OnItemDragDropOpInitialized() .AddSP(this, &FAvaNavigationToolProvider::ExtendToolItemDragDropOp)
```

