# Записи 852001–853000

[По модулям](README.md) · [Предыдущий том](symbols-0852.md) · [Следующий том](symbols-0854.md)

<a id="sym-852001"></a>

## SLensDataAddPointDialog::MakeDataCategoryMenuWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 616 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeDataCategoryMenuWidget()
```

AST · строки 616–653

```
618 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
619 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
621 Вызывает MenuBuilder.BeginSection("LensDataCategories", LOCTEXT("LensDataCategories", "Lens data categories"))
623 Объявляет — const auto AddMenuEntryFn = [&MenuBuilder, this](const FString& Label, ELensDataCategory Category) { MenuBuilder.AddMenuEntry ( FText::FromString(Label) , FText::FromString(Label) , FSlateIcon() , FUIAction ( FExecuteAction::CreateLambda([this, Category] { SetDataCategory(Category); }) , FCanExecuteAction() , FIsActionChecked::CreateLambda([this, Category] { return SelectedCategory == Category; }) ) , NAME_None , EUserInterfaceActionType::RadioButton ); };
642 Вызывает AddMenuEntryFn(TEXT("Focus"), ELensDataCategory::Focus)
643 Вызывает AddMenuEntryFn(TEXT("Iris"), ELensDataCategory::Iris)
644 Вызывает AddMenuEntryFn(TEXT("Focal Length"), ELensDataCategory::Zoom)
645 Вызывает AddMenuEntryFn(TEXT("Distortion Parameters"), ELensDataCategory::Distortion)
646 Вызывает AddMenuEntryFn(TEXT("Image Center"), ELensDataCategory::ImageCenter)
647 Вызывает AddMenuEntryFn(TEXT("Nodal Offset"), ELensDataCategory::NodalOffset)
648 Вызывает AddMenuEntryFn(TEXT("STMap"), ELensDataCategory::STMap)
650 Вызывает MenuBuilder.EndSection()
652 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-852002"></a>

## SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 624 · function

```
SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702(const FString& Label, ELensDataCategory Category)
```

Лямбда AST · строки 624–639

```
623 Захват лямбды — [&MenuBuilder, this]
625 Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(Label) , FText::FromString(Label) , FSlateIcon() , FUIAction ( FExecuteAction::CreateLambda([this, Category] { SetDataCategory(Category); }) , FCanExecuteAction() , FIsActionChecked::CreateLambda([this, Category] { return SelectedCategory == Category; }) ) , NAME_None , EUserInterfaceActionType::RadioButton )
```

<a id="sym-852003"></a>

## SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702::__anon01dede2d0802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 632 · function

```
SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702::__anon01dede2d0802
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [this, Category]
632 Вызывает SetDataCategory(Category)
```

<a id="sym-852004"></a>

## SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702::__anon01dede2d0902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 634 · function

```
SLensDataAddPointDialog::MakeDataCategoryMenuWidget::__anon01dede2d0702::__anon01dede2d0902
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — [this, Category]
634 Возвращает SelectedCategory == Category
```

<a id="sym-852005"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 655 · function

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeEncoderMappingWidget()
```

AST · строки 655–701

```
657 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1) [ SNew(STextBlock) .Text(LOCTEXT("EncoderMappingValueLabel", "Encoder mapping :")) .ToolTipText_Lambda([this]() { if(SelectedCategory == ELensDataCategory::Focus) { return LOCTEXT("FocusEncoderTooltip", "Focus in cm"); } else if(SelectedCategory == ELensDataCategory::Iris) { return LOCTEXT("IrisEncoderTooltip", "Aperture in FStop"); } else { return LOCTEXT("InvalidEncoderType", "Invalid Encoder Type"); } }) ] ] + SSplitter::Slot() [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .Value_Lambda([this]() { return EncoderMappingValue; }) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([this](float NewValue) { EncoderMappingValue = NewValue; })) .OnValueCommitted(SNumericEntryBox<float>::FOnValueCommitted::CreateLambda([this](float NewValue, ETextCommit::Type CommitType) { EncoderMappingValue = NewValue; })) ] ]
```

<a id="sym-852006"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 676 · function

```
SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0a02()
```

Лямбда AST · строки 676–689

```
675 Захват лямбды — [this]
677 Если (SelectedCategory == ELensDataCategory::Focus)
679   Возвращает LOCTEXT("FocusEncoderTooltip", "Focus in cm")
681 Иначе
681   Если (SelectedCategory == ELensDataCategory::Iris)
683     Возвращает LOCTEXT("IrisEncoderTooltip", "Aperture in FStop")
685   Иначе
687     Возвращает LOCTEXT("InvalidEncoderType", "Invalid Encoder Type")
```

<a id="sym-852007"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 696 · function

```
SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0b02()
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — [this]
696 Возвращает EncoderMappingValue
```

<a id="sym-852008"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 697 · function

```
SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0c02(float NewValue)
```

Лямбда AST · строки 697–697

```
697 Захват лямбды — [this]
697 Записывает в EncoderMappingValue значение NewValue
```

<a id="sym-852009"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 698 · function

```
SLensDataAddPointDialog::MakeEncoderMappingWidget::__anon01dede2d0d02(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 698–698

```
698 Захват лямбды — [this]
698 Записывает в EncoderMappingValue значение NewValue
```

<a id="sym-852010"></a>

## SLensDataAddPointDialog::SetDataCategory

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 703 · function

```
void SLensDataAddPointDialog::SetDataCategory(ELensDataCategory NewCategory)
```

AST · строки 703–714

```
705 Если (NewCategory != SelectedCategory)
707   Записывает в SelectedCategory значение NewCategory
708   Записывает в EncoderMappingValue значение 0.0f
712 Вызывает TrackingDataContainer->SetContent(MakeTrackingDataWidget())
713 Вызывает LensDataContainer->SetContent(MakeLensDataWidget())
```

<a id="sym-852011"></a>

## SLensDataAddPointDialog::CloseDialog

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 716 · function

```
void SLensDataAddPointDialog::CloseDialog()
```

Передаёт управление FCameraCalibrationToolkit::DestroyPopupWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 716–719

```
718 Вызывает FCameraCalibrationToolkit::DestroyPopupWindow()
```

<a id="sym-852012"></a>

## SLensDataAddPointDialog::IsTrackingDataOverrided

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 721 · function

```
bool SLensDataAddPointDialog::IsTrackingDataOverrided(int32 Index) const
```

AST · строки 721–729

```
723 Если (ensure(Index >= 0 && Index <= 1))
725   Возвращает TrackingInputData[Index].bIsOverrided
728 Возвращает false
```

<a id="sym-852013"></a>

## SLensDataAddPointDialog::OnOverrideTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 730 · function

```
void SLensDataAddPointDialog::OnOverrideTrackingData(ECheckBoxState NewState,int32 Index)
```

AST · строки 730–736

```
732 Если (ensure(Index >= 0 && Index <= 1))
734   Записывает в TrackingInputData[Index].bIsOverrided значение NewState == ECheckBoxState::Checked
```

<a id="sym-852014"></a>

## SLensDataAddPointDialog::GetTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 738 · function

```
float SLensDataAddPointDialog::GetTrackingData(int32 Index) const
```

AST · строки 738–746

```
740 Если (ensure(Index >= 0 && Index <= 1))
742   Возвращает TrackingInputData[Index].Value
745 Возвращает 0.0f
```

<a id="sym-852015"></a>

## SLensDataAddPointDialog::SetTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 748 · function

```
void SLensDataAddPointDialog::SetTrackingData(float Value,int32 Index)
```

AST · строки 748–754

```
750 Если (ensure(Index >= 0 && Index <= 1))
752   Записывает в TrackingInputData[Index].Value значение Value
```

<a id="sym-852016"></a>

## SLensDataAddPointDialog::RefreshEvaluationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 756 · function

```
void SLensDataAddPointDialog::RefreshEvaluationData()
```

AST · строки 756–799

```
759 Объявляет — const FCachedFIZData& CachedData = CachedFIZ.Get();
760 Объявляет — const float Focus = CachedData.RawFocus.IsSet() ? CachedData.RawFocus.GetValue() : CachedData.EvaluatedFocus.IsSet() ? CachedData.EvaluatedFocus.GetValue() : 0.0f;
761 Объявляет — const float Iris = CachedData.RawIris.IsSet() ? CachedData.RawIris.GetValue() : CachedData.EvaluatedIris.IsSet() ? CachedData.EvaluatedIris.GetValue() : 0.0f;
762 Объявляет — const float Zoom = CachedData.RawZoom.IsSet() ? CachedData.RawZoom.GetValue() : CachedData.EvaluatedZoom.IsSet() ? CachedData.EvaluatedZoom.GetValue() : 0.0f;
764 Выбор ветви — switch (SelectedCategory)
766   Ветка ELensDataCategory::Focus
768     Если (IsTrackingDataOverrided(0) == false)
770       Записывает в TrackingInputData[0].Value значение Focus
772     Выходит из ближайшего цикла или switch — break;
774   Ветка ELensDataCategory::Iris
776     Если (IsTrackingDataOverrided(0) == false)
778       Записывает в TrackingInputData[0].Value значение Iris
780     Выходит из ближайшего цикла или switch — break;
782   Ветка ELensDataCategory::Distortion
783   Ветка ELensDataCategory::ImageCenter
784   Ветка ELensDataCategory::NodalOffset
785   Ветка ELensDataCategory::STMap
786   Ветка default
788     Если (IsTrackingDataOverrided(0) == false)
790       Записывает в TrackingInputData[0].Value значение Focus
792     Если (IsTrackingDataOverrided(1) == false)
794       Записывает в TrackingInputData[1].Value значение Zoom
796     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-852017"></a>

## SLensDataAddPointDialog::NormalizeValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 801 · function

```
void SLensDataAddPointDialog::NormalizeValue(FVector2D & InOutValue) const
```

AST · строки 801–832

```
803 Объявляет — const ELensDisplayUnit DisplayUnit = GetDefault<UCameraCalibrationEditorSettings>()->DefaultDisplayUnit;
805 Выбор ветви — switch (DisplayUnit)
807   Ветка ELensDisplayUnit::Millimeters
809     Объявляет — FVector2D SensorDimensions = LensFile->LensInfo.SensorDimensions;
810     Если (SensorDimensions[0] > 0.0 && SensorDimensions[1] > 0.0)
812       Записывает в InOutValue[0] значение InOutValue[0] / SensorDimensions[0]
813       Записывает в InOutValue[1] значение InOutValue[1] / SensorDimensions[1]
815     Выходит из ближайшего цикла или switch — break;
817   Ветка ELensDisplayUnit::Pixels
819     Объявляет — FVector2D ImageDimensions = LensFile->LensInfo.ImageDimensions;
820     Если (ImageDimensions[0] > 0.0 && ImageDimensions[1] > 0.0)
822       Записывает в InOutValue[0] значение InOutValue[0] / ImageDimensions[0]
823       Записывает в InOutValue[1] значение InOutValue[1] / ImageDimensions[1]
825     Выходит из ближайшего цикла или switch — break;
827   Ветка ELensDisplayUnit::Normalized
828   Ветка default
830     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-852018"></a>

## SLensDataAddPointDialog::AddDataToLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.cpp, строка 834 · function

```
void SLensDataAddPointDialog::AddDataToLensFile() const
```

AST · строки 834–886

```
836 Выбор ветви — switch (SelectedCategory)
838   Ветка ELensDataCategory::Focus
840     Вызывает LensFile->EncodersTable.Focus.AddKey(TrackingInputData[0].Value, EncoderMappingValue)
841     Выходит из ближайшего цикла или switch — break;
843   Ветка ELensDataCategory::Iris
845     Вызывает LensFile->EncodersTable.Iris.AddKey(TrackingInputData[0].Value, EncoderMappingValue)
846     Выходит из ближайшего цикла или switch — break;
848   Ветка ELensDataCategory::Zoom
850     Объявляет — FFocalLengthInfo FocalLengthValue = *FocalLengthData->Get();
851     Вызывает NormalizeValue(FocalLengthValue.FxFy)
852     Вызывает LensFile->AddFocalLengthPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, FocalLengthValue)
853     Выходит из ближайшего цикла или switch — break;
855   Ветка ELensDataCategory::Distortion
857     Объявляет — FFocalLengthInfo FocalLengthValue = *FocalLengthData->Get();
858     Вызывает NormalizeValue(FocalLengthValue.FxFy)
859     Вызывает LensFile->AddDistortionPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, DistortionInfoData->Get()->DistortionInfo, FocalLengthValue)
860     Выходит из ближайшего цикла или switch — break;
862   Ветка ELensDataCategory::ImageCenter
864     Объявляет — FImageCenterInfo ImageCenterValue = *ImageCenterData->Get();
865     Вызывает NormalizeValue(ImageCenterValue.PrincipalPoint)
866     Вызывает LensFile->AddImageCenterPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, ImageCenterValue)
867     Выходит из ближайшего цикла или switch — break;
869   Ветка ELensDataCategory::NodalOffset
871     Вызывает LensFile->AddNodalOffsetPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, *NodalOffsetData->Get())
872     Выходит из ближайшего цикла или switch — break;
874   Ветка ELensDataCategory::STMap
876     Вызывает LensFile->AddSTMapPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, *STMapData->Get())
878     Объявляет — FFocalLengthInfo FocalLengthValue = *FocalLengthData->Get();
879     Вызывает NormalizeValue(FocalLengthValue.FxFy)
880     Вызывает LensFile->AddFocalLengthPoint(TrackingInputData[0].Value, TrackingInputData[1].Value, FocalLengthValue)
881     Выходит из ближайшего цикла или switch — break;
883   Ветка default
884     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-852019"></a>

## SLensDataAddPointDialog::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 22 · function

```
SLensDataAddPointDialog::SLATE_BEGIN_ARGS(SLensDataAddPointDialog)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-852020"></a>

## SLensDataAddPointDialog::SLATE_ATTRIBUTE

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 26 · prototype

```
SLensDataAddPointDialog::SLATE_ATTRIBUTE(FCachedFIZData,CachedFIZData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
FIZ data
```

<a id="sym-852021"></a>

## SLensDataAddPointDialog::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 35 · prototype

```
void SLensDataAddPointDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0852.md#sym-851986)

<a id="sym-852022"></a>

## SLensDataAddPointDialog::OpenDialog

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 38 · prototype

```
void SLensDataAddPointDialog::OpenDialog(ULensFile * InLensFile,ELensDataCategory InitialDataCategory,TAttribute<FCachedFIZData> InCachedFIZData,const FSimpleDelegate & InOnDataPointAdded)
```

[Разбор связанной реализации](symbols-0852.md#sym-851987)

Комментарий исходника

```
Finds currently opened dialog window or spawns a new one
```

<a id="sym-852023"></a>

## SLensDataAddPointDialog::OnAddDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 43 · prototype

```
FReply SLensDataAddPointDialog::OnAddDataPointClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851988)

Комментарий исходника

```
Called when AddPoint button is clicked
```

<a id="sym-852024"></a>

## SLensDataAddPointDialog::OnCancelDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 46 · prototype

```
FReply SLensDataAddPointDialog::OnCancelDataPointClicked()
```

[Разбор связанной реализации](symbols-0852.md#sym-851989)

Комментарий исходника

```
Called when Cancel button is clicked
```

<a id="sym-852025"></a>

## SLensDataAddPointDialog::MakeTrackingDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 49 · prototype

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeTrackingDataWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851990)

Комментарий исходника

```
Makes the different widgets used in this dialog
```

<a id="sym-852026"></a>

## SLensDataAddPointDialog::MakeLensDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 50 · prototype

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeLensDataWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-851998)

<a id="sym-852027"></a>

## SLensDataAddPointDialog::MakeButtonsWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 51 · prototype

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeButtonsWidget()
```

[Разбор связанной реализации](symbols-0852.md#sym-852000)

<a id="sym-852028"></a>

## SLensDataAddPointDialog::MakeDataCategoryMenuWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 52 · prototype

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeDataCategoryMenuWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852001)

<a id="sym-852029"></a>

## SLensDataAddPointDialog::MakeEncoderMappingWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 53 · prototype

```
TSharedRef<SWidget> SLensDataAddPointDialog::MakeEncoderMappingWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852005)

<a id="sym-852030"></a>

## SLensDataAddPointDialog::SetDataCategory

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 56 · prototype

```
void SLensDataAddPointDialog::SetDataCategory(ELensDataCategory NewCategory)
```

[Разбор связанной реализации](symbols-0853.md#sym-852010)

Комментарий исходника

```
Updates the desired data category
```

<a id="sym-852031"></a>

## SLensDataAddPointDialog::CloseDialog

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 59 · prototype

```
void SLensDataAddPointDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0853.md#sym-852011)

Комментарий исходника

```
Closes this dialog
```

<a id="sym-852032"></a>

## SLensDataAddPointDialog::IsTrackingDataOverrided

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 62 · prototype

```
bool SLensDataAddPointDialog::IsTrackingDataOverrided(int32 Index) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852012)

Комментарий исходника

```
Whether tracking data is overrided or not
```

<a id="sym-852033"></a>

## SLensDataAddPointDialog::OnOverrideTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 65 · prototype

```
void SLensDataAddPointDialog::OnOverrideTrackingData(ECheckBoxState NewState,int32 Index)
```

[Разбор связанной реализации](symbols-0853.md#sym-852013)

Комментарий исходника

```
Triggered when override TrackingData state changes
```

<a id="sym-852034"></a>

## SLensDataAddPointDialog::GetTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 68 · prototype

```
float SLensDataAddPointDialog::GetTrackingData(int32 Index) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852014)

Комментарий исходника

```
Gets tracking data for Index
```

<a id="sym-852035"></a>

## SLensDataAddPointDialog::SetTrackingData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 71 · prototype

```
void SLensDataAddPointDialog::SetTrackingData(float Value,int32 Index)
```

[Разбор связанной реализации](symbols-0853.md#sym-852015)

Комментарий исходника

```
Updates tracking data for desired Index
```

<a id="sym-852036"></a>

## SLensDataAddPointDialog::RefreshEvaluationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 74 · prototype

```
void SLensDataAddPointDialog::RefreshEvaluationData()
```

[Разбор связанной реализации](symbols-0853.md#sym-852016)

Комментарий исходника

```
Updates the current inputs values
```

<a id="sym-852037"></a>

## SLensDataAddPointDialog::AddDataToLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 77 · prototype

```
void SLensDataAddPointDialog::AddDataToLensFile() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852018)

Комментарий исходника

```
Called when ready to add data to LensFile
```

<a id="sym-852038"></a>

## SLensDataAddPointDialog::OnUnitsChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 80 · prototype

```
void SLensDataAddPointDialog::OnUnitsChanged()
```

[Разбор связанной реализации](symbols-0852.md#sym-851995)

Комментарий исходника

```
Called when the display units are changed
```

<a id="sym-852039"></a>

## SLensDataAddPointDialog::GetDefaultFocalLengthValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 83 · prototype

```
FVector2D SLensDataAddPointDialog::GetDefaultFocalLengthValue() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851996)

Комментарий исходника

```
Returns the default value to display for focal length based on the display units of the LensFile
```

<a id="sym-852040"></a>

## SLensDataAddPointDialog::GetDefaultImageCenterValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 86 · prototype

```
FVector2D SLensDataAddPointDialog::GetDefaultImageCenterValue() const
```

[Разбор связанной реализации](symbols-0852.md#sym-851997)

Комментарий исходника

```
Returns the default value to display for image center based on the display units of the LensFile
```

<a id="sym-852041"></a>

## SLensDataAddPointDialog::NormalizeValue

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataAddPointDialog.h, строка 89 · prototype

```
void SLensDataAddPointDialog::NormalizeValue(FVector2D & InputValue) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852017)

Комментарий исходника

```
Normalize the input value based on the display units of the LensFile
```

<a id="sym-852042"></a>

## FLensDataCategoryItem::FLensDataCategoryItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.cpp, строка 14 · function

```
FLensDataCategoryItem::FLensDataCategoryItem(ULensFile * InLensFile,TWeakPtr<FLensDataCategoryItem> InParent,ELensDataCategory InCategory,int32 InParameterIndex,FName InLabel)
```

AST · строки 14–21

```
15 Инициализирует — : Category(InCategory) , ParameterIndex(InParameterIndex) , Label(InLabel) , Parent(InParent) , LensFile(InLensFile)
20 Пустое тело функции.
```

<a id="sym-852043"></a>

## FLensDataCategoryItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.cpp, строка 23 · function

```
TSharedRef<ITableRow> FLensDataCategoryItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 23–26

```
25 Возвращает SNew(SLensDataCategoryItem, InOwnerTable, AsShared())
```

<a id="sym-852044"></a>

## SLensDataCategoryItem::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.cpp, строка 28 · function

```
void SLensDataCategoryItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FLensDataCategoryItem> InItemData)
```

AST · строки 28–39

```
30 Записывает в WeakItem значение InItemData
32 Вызывает STableRow<TSharedPtr<FLensDataCategoryItem>>::Construct( STableRow<TSharedPtr<FLensDataCategoryItem>>::FArguments() .Content() [ SNew(STextBlock) .Text(this, &SLensDataCategoryItem::GetLabelText) ], OwnerTable)
```

<a id="sym-852045"></a>

## SLensDataCategoryItem::GetLabelText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.cpp, строка 41 · function

```
FText SLensDataCategoryItem::GetLabelText() const
```

AST · строки 41–44

```
43 Возвращает (FText::FromName(WeakItem.Pin()->Label))
```

<a id="sym-852046"></a>

## FLensDataCategoryItem::FLensDataCategoryItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 24 · prototype

```
FLensDataCategoryItem::FLensDataCategoryItem(ULensFile * InLensFile,TWeakPtr<FLensDataCategoryItem> Parent,ELensDataCategory InCategory,int32 InParameterIndex,FName InLabel)
```

[Разбор связанной реализации](symbols-0853.md#sym-852042)

<a id="sym-852047"></a>

## FLensDataCategoryItem::~FLensDataCategoryItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 25 · prototype

```
FLensDataCategoryItem::~FLensDataCategoryItem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-852048"></a>

## FLensDataCategoryItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 28 · prototype

```
TSharedRef<ITableRow> FLensDataCategoryItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852043)

Комментарий исходника

```
Makes the widget for its associated row
```

<a id="sym-852049"></a>

## SLensDataCategoryItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 56 · function

```
SLensDataCategoryItem::SLATE_BEGIN_ARGS(SLensDataCategoryItem)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-852050"></a>

## SLensDataCategoryItem::SLATE_END_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 57 · prototype

```
SLensDataCategoryItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-852051"></a>

## SLensDataCategoryItem::GetLabelText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataCategoryListItem.h, строка 64 · prototype

```
FText SLensDataCategoryItem::GetLabelText() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852045)

Комментарий исходника

```
Returns the label of this row
```

<a id="sym-852052"></a>

## SLensDataEditPointDialog::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 41 · function

```
SLensDataEditPointDialog::DECLARE_DELEGATE_ThreeParams(FOnSave,TSharedPtr<TStructOnScope<TStructType>>,TOptional<float>,TOptional<float>)
```

Границы Ctags · строки 41–44

```
44 Пустое тело функции.
```

<a id="sym-852053"></a>

## SLensDataEditPointDialog::SLATE_EVENT

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 45 · function

```
SLensDataEditPointDialog::SLATE_EVENT(FOnSave,OnSave)
```

Границы Ctags · строки 45–146

```
50 Записывает в StructToEdit значение InStructToEdit
51 Записывает в LensFile значение TStrongObjectPtr<ULensFile>(InLensFile)
52 Записывает в Category значение InCategory
53 Записывает в Focus.InitialValue значение Focus.CurrentValue = InFocus
54 Записывает в Zoom.InitialValue значение Zoom.CurrentValue = InZoom
55 Записывает в OnSaveDelegate значение InArgs._OnSave
57 Объявляет — const TSharedPtr<SWidget> LensDataWidget = [this]() { TSharedPtr<SWidget> WidgetToReturn; // In case the struct does not have valid pointer or the data is invalid if (!StructToEdit.IsValid() || !StructToEdit->IsValid()) { WidgetToReturn = SNew(STextBlock).Text(LOCTEXT("ErrorEditStruct", "Point can't be edited")); } else { const FStructureDetailsViewArgs StructureViewArgs; FDetailsViewArgs DetailArgs; DetailArgs.bAllowSearch = false; DetailArgs.bShowScrollBar = true; FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor")); TSharedPtr<IStructureDetailsView> StructureDetailView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructToEdit); WidgetToReturn = StructureDetailView->GetWidget(); } return WidgetToReturn; }();
82 Объявляет — const TSharedPtr<SWidget> ButtonsWidget = [this]() { return SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataEditPointDialog::OnSaveDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("SaveDataPoint", "Save")) ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataEditPointDialog::OnCancelDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelEditDataPoint", "Cancel")) ]; }();
103 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ MakeTrackingDataWidget() ] ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .FillHeight(1.f) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ LensDataWidget.ToSharedRef() ] ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ ButtonsWidget.ToSharedRef() ] ] ]
```

<a id="sym-852054"></a>

## SLensDataEditPointDialog::SLATE_EVENT::__anon1b2d120f0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 58 · function

```
SLensDataEditPointDialog::SLATE_EVENT::__anon1b2d120f0102()
```

Лямбда AST · строки 58–80

```
57 Захват лямбды — [this]
59 Объявляет — TSharedPtr<SWidget> WidgetToReturn;
62 Если (!StructToEdit.IsValid() || !StructToEdit->IsValid())
64   Записывает в WidgetToReturn значение SNew(STextBlock).Text(LOCTEXT("ErrorEditStruct", "Point can't be edited"))
66 Иначе
68   Объявляет — const FStructureDetailsViewArgs StructureViewArgs;
69   Объявляет — FDetailsViewArgs DetailArgs;
70   Записывает в DetailArgs.bAllowSearch значение false
71   Записывает в DetailArgs.bShowScrollBar значение true
73   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
74   Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructToEdit);
76   Записывает в WidgetToReturn значение StructureDetailView->GetWidget()
79 Возвращает WidgetToReturn
```

<a id="sym-852055"></a>

## SLensDataEditPointDialog::SLATE_EVENT::__anon1b2d120f0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 83 · function

```
SLensDataEditPointDialog::SLATE_EVENT::__anon1b2d120f0202()
```

Лямбда AST · строки 83–101

```
82 Захват лямбды — [this]
84 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataEditPointDialog::OnSaveDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("SaveDataPoint", "Save")) ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLensDataEditPointDialog::OnCancelDataPointClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelEditDataPoint", "Cancel")) ]
```

<a id="sym-852056"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 149 · function

```
TSharedRef<SWidget> SLensDataEditPointDialog::MakeTrackingDataWidget()
```

AST · строки 149–218

```
151 Объявляет — TSharedPtr<SWidget> TrackingWidget = SNullWidget::NullWidget;
153 Объявляет — const auto MakeRowWidget = [this](const FString& Label, FTrackingInputData& Data) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 8.f, 0.f, 8.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([&Data]() { return Data.bIsOverridden ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([&Data](ECheckBoxState NewState) { Data.bIsOverridden = NewState == ECheckBoxState::Checked; })) .ToolTipText(LOCTEXT("TrackingDataCheckboxTooltip", "Check to override incoming tracking data for this point")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled_Lambda([&Data](){ return Data.bIsOverridden; }) .Value_Lambda([&Data]() { return TOptional<float>(Data.CurrentValue); }) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([&Data](float NewValue) { Data.CurrentValue = NewValue; })) ]; };
184 Выбор ветви — switch (Category)
186   Ветка ELensDataCategory::Focus
188     Записывает в TrackingWidget значение MakeRowWidget(TEXT("Input Focus"), Focus)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка ELensDataCategory::Iris
193     Записывает в TrackingWidget значение MakeRowWidget(TEXT("Input Iris"), Focus)
194     Выходит из ближайшего цикла или switch — break;
196   Ветка ELensDataCategory::Zoom
197   Ветка ELensDataCategory::Distortion
198   Ветка ELensDataCategory::ImageCenter
199   Ветка ELensDataCategory::NodalOffset
200   Ветка ELensDataCategory::STMap
201   Ветка default
203     Записывает в TrackingWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() [ MakeRowWidget(TEXT("Input Focus"), Focus) ] + SVerticalBox::Slot() [ MakeRowWidget(TEXT("Input Zoom"), Zoom) ]
213     Выходит из ближайшего цикла или switch — break;
217 Возвращает TrackingWidget.ToSharedRef()
```

<a id="sym-852057"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 154 · function

```
TSharedRef<SWidget> SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302(const FString& Label, FTrackingInputData& Data)
```

Лямбда AST · строки 154–181

```
153 Захват лямбды — [this]
155 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 8.f, 0.f, 8.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([&Data]() { return Data.bIsOverridden ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([&Data](ECheckBoxState NewState) { Data.bIsOverridden = NewState == ECheckBoxState::Checked; })) .ToolTipText(LOCTEXT("TrackingDataCheckboxTooltip", "Check to override incoming tracking data for this point")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled_Lambda([&Data](){ return Data.bIsOverridden; }) .Value_Lambda([&Data]() { return TOptional<float>(Data.CurrentValue); }) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([&Data](float NewValue) { Data.CurrentValue = NewValue; })) ]
```

<a id="sym-852058"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 162 · function

```
SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0402()
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [&Data]
162 Возвращает Data.bIsOverridden ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852059"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 163 · function

```
SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0502(ECheckBoxState NewState)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [&Data]
163 Записывает в Data.bIsOverridden значение NewState == ECheckBoxState::Checked
```

<a id="sym-852060"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 177 · function

```
SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0602()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [&Data]
177 Возвращает Data.bIsOverridden
```

<a id="sym-852061"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 178 · function

```
SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0702()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [&Data]
178 Возвращает TOptional<float>(Data.CurrentValue)
```

<a id="sym-852062"></a>

## SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 179 · function

```
SLensDataEditPointDialog::MakeTrackingDataWidget::__anon1b2d120f0302::__anon1b2d120f0802(float NewValue)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&Data]
179 Записывает в Data.CurrentValue значение NewValue
```

<a id="sym-852063"></a>

## SLensDataEditPointDialog::OnSaveDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 221 · function

```
FReply SLensDataEditPointDialog::OnSaveDataPointClicked() const
```

AST · строки 221–248

```
223 Если (!StructToEdit.IsValid())
225   Возвращает FReply::Unhandled()
228 Объявляет — const FScopedTransaction MapPointEdited(LOCTEXT("MapPointEdited", "Map Point Edited"));
229 Вызывает LensFile->Modify()
231 Объявляет — TOptional<float> NewFocus = TOptional<float>();
232 Если (Focus.bIsOverridden && Focus.CurrentValue != Focus.InitialValue)
234   Записывает в NewFocus значение Focus.CurrentValue
237 Объявляет — TOptional<float> NewZoom = TOptional<float>();
238 Если (Zoom.bIsOverridden && Zoom.CurrentValue != Zoom.InitialValue)
240   Записывает в NewZoom значение Zoom.CurrentValue
243 Вызывает OnSaveDelegate.ExecuteIfBound(StructToEdit, NewFocus, NewZoom)
245 Вызывает FCameraCalibrationToolkit::DestroyPopupWindow()
247 Возвращает FReply::Handled()
```

<a id="sym-852064"></a>

## SLensDataEditPointDialog::OnCancelDataPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 251 · function

```
FReply SLensDataEditPointDialog::OnCancelDataPointClicked() const
```

AST · строки 251–256

```
253 Вызывает FCameraCalibrationToolkit::DestroyPopupWindow()
255 Возвращает FReply::Handled()
```

<a id="sym-852065"></a>

## LensDataEditPointDialog::GetStructToEdit

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 282 · function

```
TSharedPtr<TStructOnScope<TStructType>> LensDataEditPointDialog::GetStructToEdit(const float InFocus,const float InZoom,const TableType & InTable)
```

AST · строки 282–295

```
284 Объявляет — TSharedPtr<TStructOnScope<TStructType>> ReturnStruct = nullptr;
286 Объявляет — TStructType PointCopy;
287 Если (InTable.GetPoint(InFocus, InZoom, PointCopy))
289   Объявляет — const FStructOnScope StructOnScopeCopy(TStructType::StaticStruct(),reinterpret_cast<uint8*>(&PointCopy));
290   Записывает в ReturnStruct значение MakeShared<TStructOnScope<TStructType>>()
291   Вызывает ReturnStruct->InitializeFrom(StructOnScopeCopy)
294 Возвращает ReturnStruct
```

<a id="sym-852066"></a>

## LensDataEditPointDialog::OpenDialog

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 299 · function

```
void LensDataEditPointDialog::OpenDialog(ULensFile * InLensFile,ELensDataCategory InCategory,const float InFocus,const float InZoom,TableType & InTable,const FSimpleDelegate & OnPointSaved)
```

AST · строки 299–347

```
301 Операция — using FOnSaveType = typename SLensDataEditPointDialog<TStructType>::FOnSave;
302 Операция — using FStructType = TSharedPtr<TStructOnScope<TStructType>>;
305 Объявляет — FOnSaveType OnSaveDelegate = FOnSaveType::CreateLambda([InFocus, InZoom, &InTable, OnPointSaved](FStructType InStructOnScope, TOptional<float> NewFocus, TOptional<float> NewZoom) { InTable.SetPoint(InFocus, InZoom, *InStructOnScope->Get()); // Set new zoom first so that any zoom replace conflicts are dealt with before attempting to change/merge the focus if (NewZoom.IsSet()) { if (InTable.HasZoomPoint(InFocus, NewZoom.GetValue())) { if (FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning()) { InTable.ChangeZoomPoint(InFocus, InZoom, NewZoom.GetValue()); } } else { InTable.ChangeZoomPoint(InFocus, InZoom, NewZoom.GetValue()); } } if (NewFocus.IsSet()) { if (InTable.HasFocusPoint(NewFocus.GetValue())) { bool bReplaceExisting = false; if (FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning(bReplaceExisting)) { InTable.MergeFocusPoint(InFocus, NewFocus.GetValue(), bReplaceExisting); } } else { InTable.ChangeFocusPoint(InFocus, NewFocus.GetValue()); } } OnPointSaved.ExecuteIfBound(); });
344 Объявляет — FStructType InStructToEdit = GetStructToEdit<TStructType>(InFocus, InZoom, InTable);
345 Объявляет — TSharedPtr<SWindow> PopupWindow = FCameraCalibrationToolkit::OpenPopupWindow(LOCTEXT("LensEditorEditPointDialog", "Edit Lens Data Point"));
346 Вызывает PopupWindow->SetContent(SNew(SLensDataEditPointDialog<TStructType>, InLensFile, InCategory, InStructToEdit, InFocus, InZoom).OnSave(OnSaveDelegate))
```

<a id="sym-852067"></a>

## LensDataEditPointDialog::OpenDialog::__anon1b2d120f0902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataEditPointDialog.h, строка 306 · function

```
LensDataEditPointDialog::OpenDialog::__anon1b2d120f0902(FStructType InStructOnScope, TOptional<float> NewFocus, TOptional<float> NewZoom)
```

Лямбда AST · строки 306–342

```
305 Захват лямбды — [InFocus, InZoom, &InTable, OnPointSaved]
307 Вызывает InTable.SetPoint(InFocus, InZoom, *InStructOnScope->Get())
310 Если (NewZoom.IsSet())
312   Если (InTable.HasZoomPoint(InFocus, NewZoom.GetValue()))
314     Если (FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning())
316       Вызывает InTable.ChangeZoomPoint(InFocus, InZoom, NewZoom.GetValue())
319   Иначе
321     Вызывает InTable.ChangeZoomPoint(InFocus, InZoom, NewZoom.GetValue())
325 Если (NewFocus.IsSet())
327   Если (InTable.HasFocusPoint(NewFocus.GetValue()))
329     Объявляет — bool bReplaceExisting = false;
330     Если (FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning(bReplaceExisting))
332       Вызывает InTable.MergeFocusPoint(InFocus, NewFocus.GetValue(), bReplaceExisting)
335   Иначе
337     Вызывает InTable.ChangeFocusPoint(InFocus, NewFocus.GetValue())
341 Вызывает OnPointSaved.ExecuteIfBound()
```

<a id="sym-852068"></a>

## FLensDataListItem::FLensDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 20 · function

```
FLensDataListItem::FLensDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,FOnDataChanged InOnDataChangedCallback)
```

AST · строки 20–26

```
21 Инициализирует — : Category(InCategory) , SubCategoryIndex(InSubCategoryIndex) , WeakLensFile(InLensFile) , OnDataChangedCallback(InOnDataChangedCallback)
25 Пустое тело функции.
```

<a id="sym-852069"></a>

## FEncoderDataListItem::FEncoderDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 28 · function

```
FEncoderDataListItem::FEncoderDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,float InInputValue,int32 InIndex,FOnDataChanged InOnDataChangedCallback)
```

AST · строки 28–33

```
29 Инициализирует — : FLensDataListItem(InLensFile, InCategory, INDEX_NONE, InOnDataChangedCallback) , InputValue(InInputValue) , EntryIndex()
32 Пустое тело функции.
```

<a id="sym-852070"></a>

## FEncoderDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 35 · function

```
void FEncoderDataListItem::OnRemoveRequested() const
```

AST · строки 35–46

```
37 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
39   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveEncoderPointTransaction", "Remove encoder point"));
40   Вызывает LensFilePtr->Modify()
43   Вызывает LensFilePtr->RemoveFocusPoint(Category, InputValue)
44   Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataRemoved, InputValue, TOptional<float>())
```

<a id="sym-852071"></a>

## FEncoderDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 48 · function

```
TSharedRef<ITableRow> FEncoderDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 48–54

```
50 Возвращает SNew(SLensDataItem, InOwnerTable, AsShared()) .EntryLabel(LOCTEXT("EncoderLabel", "Input:")) .EntryValue(InputValue) .AllowRemoval(true)
```

<a id="sym-852072"></a>

## FFocusDataListItem::FFocusDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 56 · function

```
FFocusDataListItem::FFocusDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,float InFocus,FOnDataChanged InOnDataChangedCallback)
```

AST · строки 56–60

```
57 Инициализирует — : FLensDataListItem(InLensFile, InCategory, InSubCategoryIndex, InOnDataChangedCallback) , Focus(InFocus)
59 Пустое тело функции.
```

<a id="sym-852073"></a>

## FFocusDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 62 · function

```
TSharedRef<ITableRow> FFocusDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 62–70

```
64 Возвращает SNew(SLensDataItem, InOwnerTable, AsShared()) .EntryLabel(LOCTEXT("FocusLabel", "Focus: ")) .EntryValue(Focus) .AllowEditEntryValue(true) .OnEntryValueChanged(this, &FFocusDataListItem::OnFocusValueChanged) .AllowRemoval(SubCategoryIndex == INDEX_NONE)
```

<a id="sym-852074"></a>

## FFocusDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 72 · function

```
void FFocusDataListItem::OnRemoveRequested() const
```

AST · строки 72–98

```
74 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
76   Объявляет — const FBaseLensTable* const LinkDataTable = LensFilePtr->GetDataTable(Category);
77   Если (!ensure(LinkDataTable))
79     Завершает вызов без значения
82   Если (LinkDataTable->HasLinkedFocusValues(Focus))
84     Если (RemoveLinkedFocusValues())
86       Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataRemoved, Focus, TOptional<float>())
89   Иначе
91     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveFocusPointsTransaction", "Remove Focus Points"));
92     Вызывает LensFilePtr->Modify()
94     Вызывает LensFilePtr->RemoveFocusPoint(Category, Focus)
95     Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataRemoved, Focus, TOptional<float>())
```

<a id="sym-852075"></a>

## FFocusDataListItem::OnFocusValueChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 100 · function

```
bool FFocusDataListItem::OnFocusValueChanged(float NewFocusValue)
```

AST · строки 100–156

```
102 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
104   Объявляет — const FBaseLensTable* const DataTable = LensFilePtr->GetDataTable(Category);
105   Если (!ensure(DataTable))
107     Возвращает false
110   Если (DataTable->HasLinkedFocusValues(Focus))
113     Если (ChangeLinkedFocusValues(NewFocusValue))
115       Записывает в Focus значение NewFocusValue
116       Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, Focus, TOptional<float>())
117       Возвращает true
120     Возвращает false
123   Если (LensFilePtr->HasFocusPoint(Category, NewFocusValue))
127     Объявляет — bool bReplaceExistingZoomPoints = false;
128     Объявляет — const bool bMergeFocusPoints = FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning(bReplaceExistingZoomPoints);
129     Если (bMergeFocusPoints)
131       Объявляет — FScopedTransaction Transaction(LOCTEXT("MergeFocusPointTransaction", "Merge Focus Point"));
132       Вызывает LensFilePtr->Modify()
134       Вызывает LensFilePtr->MergeFocusPoint(Category, Focus, NewFocusValue, bReplaceExistingZoomPoints)
136       Записывает в Focus значение NewFocusValue
137       Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, Focus, TOptional<float>())
139       Возвращает true
142   Иначе
145     Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeFocusPointTransaction", "Change Focus Point"));
146     Вызывает LensFilePtr->Modify()
148     Вызывает LensFilePtr->ChangeFocusPoint(Category, Focus, NewFocusValue)
149     Записывает в Focus значение NewFocusValue
151     Возвращает true
155 Возвращает false
```

<a id="sym-852076"></a>

## FFocusDataListItem::ChangeLinkedFocusValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 158 · function

```
bool FFocusDataListItem::ChangeLinkedFocusValues(float NewFocusValue) const
```

AST · строки 158–210

```
160 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
162   Объявляет — bool bFocusValuesChanged = false;
163   Объявляет — bool bReplaceExisting = false;
165   Объявляет — TSharedRef<SWidget> DialogContent = SNew(SCheckBox) .ToolTipText(LOCTEXT("ReplaceExistingZoomPointsInFocusToolTip", "When checked, any existing zoom points in the destination focus will be replaced with those in the source focus")) .IsChecked_Lambda([&bReplaceExisting]() { return bReplaceExisting ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bReplaceExisting](ECheckBoxState CheckBoxState) { bReplaceExisting = CheckBoxState == ECheckBoxState::Checked; }) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock).Text(LOCTEXT("ReplaceExistingZoomPointsLabel", "Replace existing zoom points?")) ];
174   Объявляет — auto OnApplyChange = [LensFilePtr, NewFocusValue, &bReplaceExisting, &bFocusValuesChanged](const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems) { FScopedTransaction Transaction(LOCTEXT("ChangeLinkedFocusPointsTransaction", "Change Linked Focus Points")); LensFilePtr->Modify(); for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems) { if (LensFilePtr->HasFocusPoint(LinkedItem.Category, NewFocusValue)) { LensFilePtr->MergeFocusPoint(LinkedItem.Category, LinkedItem.Focus, NewFocusValue, bReplaceExisting); } else { LensFilePtr->ChangeFocusPoint(LinkedItem.Category, LinkedItem.Focus, NewFocusValue); } } bFocusValuesChanged = true; };
194   Объявляет — const SCameraCalibrationLinkedPointsDialog::FLinkedItem Item(Category, Focus);
195   Объявляет — TSharedRef<SCameraCalibrationLinkedPointsDialog> DialogBox = SNew(SCameraCalibrationLinkedPointsDialog, LensFilePtr, Item) .LinkedItemMode(SCameraCalibrationLinkedPointsDialog::ELinkedItemMode::Focus) .DialogText(LOCTEXT("ChangeLinkedFocusDialogText", "The calibration data you wish to change may be inherently linked to additional data.\nChoose any and all linked data you wish to change.")) .AcceptButtonText(LOCTEXT("ChangeLinkedFocusAcceptButton", "Change Focus")) .OnApplyLinkedAction_Lambda(OnApplyChange) [ DialogContent ];
204   Вызывает SCameraCalibrationLinkedPointsDialog::OpenWindow(LOCTEXT("ChangeFocusValueWindowLabel", "Change Focus Value"), DialogBox)
206   Возвращает bFocusValuesChanged
209 Возвращает false
```

<a id="sym-852077"></a>

## FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 167 · function

```
FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50102()
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [&bReplaceExisting]
167 Возвращает bReplaceExisting ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852078"></a>

## FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 168 · function

```
FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50202(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [&bReplaceExisting]
168 Записывает в bReplaceExisting значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-852079"></a>

## FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 175 · function

```
FFocusDataListItem::ChangeLinkedFocusValues::__anon5470ded50302(const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems)
```

Лямбда AST · строки 175–192

```
174 Захват лямбды — [LensFilePtr, NewFocusValue, &bReplaceExisting, &bFocusValuesChanged]
176 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeLinkedFocusPointsTransaction", "Change Linked Focus Points"));
177 Вызывает LensFilePtr->Modify()
179 Перебор — for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems)
181   Если (LensFilePtr->HasFocusPoint(LinkedItem.Category, NewFocusValue))
183     Вызывает LensFilePtr->MergeFocusPoint(LinkedItem.Category, LinkedItem.Focus, NewFocusValue, bReplaceExisting)
185   Иначе
187     Вызывает LensFilePtr->ChangeFocusPoint(LinkedItem.Category, LinkedItem.Focus, NewFocusValue)
191 Записывает в bFocusValuesChanged значение true
```

<a id="sym-852080"></a>

## FFocusDataListItem::RemoveLinkedFocusValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 212 · function

```
bool FFocusDataListItem::RemoveLinkedFocusValues() const
```

AST · строки 212–251

```
214 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
216   Объявляет — bool bFocusValuesRemoved = false;
218   Объявляет — auto OnApplyChange = [LensFilePtr, &bFocusValuesRemoved](const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems) { FScopedTransaction Transaction(LOCTEXT("RemoveLinkedFocusPointsTransaction", "Remove Points")); LensFilePtr->Modify(); for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems) { if (LinkedItem.Zoom.IsSet()) { LensFilePtr->RemoveZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue()); } else { LensFilePtr->RemoveFocusPoint(LinkedItem.Category, LinkedItem.Focus); } } bFocusValuesRemoved = true; };
238   Объявляет — const SCameraCalibrationLinkedPointsDialog::FLinkedItem Item(Category, Focus);
239   Объявляет — TSharedRef<SCameraCalibrationLinkedPointsDialog> DialogBox = SNew(SCameraCalibrationLinkedPointsDialog, LensFilePtr, Item) .LinkedItemMode(SCameraCalibrationLinkedPointsDialog::ELinkedItemMode::Both) .DialogText(LOCTEXT("RemoveLinkedFocusDialogText", "The calibration data you wish to delete may be inherently linked to additional data.\nChoose any and all linked data you wish to delete.")) .AcceptButtonText(LOCTEXT("RemoveLinkedFocusAcceptButton", "Remove Selected")) .OnApplyLinkedAction_Lambda(OnApplyChange);
245   Вызывает SCameraCalibrationLinkedPointsDialog::OpenWindow(LOCTEXT("RemoveFocusWindowLabel", "Remove Points"), DialogBox)
247   Возвращает bFocusValuesRemoved
250 Возвращает false
```

<a id="sym-852081"></a>

## FFocusDataListItem::RemoveLinkedFocusValues::__anon5470ded50402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 219 · function

```
FFocusDataListItem::RemoveLinkedFocusValues::__anon5470ded50402(const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems)
```

Лямбда AST · строки 219–236

```
218 Захват лямбды — [LensFilePtr, &bFocusValuesRemoved]
220 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveLinkedFocusPointsTransaction", "Remove Points"));
221 Вызывает LensFilePtr->Modify()
223 Перебор — for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems)
225   Если (LinkedItem.Zoom.IsSet())
227     Вызывает LensFilePtr->RemoveZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue())
229   Иначе
231     Вызывает LensFilePtr->RemoveFocusPoint(LinkedItem.Category, LinkedItem.Focus)
235 Записывает в bFocusValuesRemoved значение true
```

<a id="sym-852082"></a>

## FZoomDataListItem::FZoomDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 253 · function

```
FZoomDataListItem::FZoomDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,const TSharedRef<FFocusDataListItem> InParent,float InZoom,FOnDataChanged InOnDataChangedCallback)
```

AST · строки 253–258

```
254 Инициализирует — : FLensDataListItem(InLensFile, InCategory, InSubCategoryIndex, InOnDataChangedCallback) , Zoom(InZoom) , WeakParent(InParent)
257 Пустое тело функции.
```

<a id="sym-852083"></a>

## FZoomDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 260 · function

```
TSharedRef<ITableRow> FZoomDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 260–270

```
262 Возвращает SNew(SLensDataItem, InOwnerTable, SharedThis(this)) .EntryLabel(LOCTEXT("ZoomLabel", "Zoom: ")) .EntryValue(Zoom) .AllowEditEntryValue(true) .OnEntryValueChanged(this, &FZoomDataListItem::OnZoomValueChanged) .AllowRemoval(SubCategoryIndex == INDEX_NONE ) .EditPointVisibility(EVisibility::Visible) .AllowEditPoint(MakeAttributeLambda([this]() { return SubCategoryIndex == INDEX_NONE; }))
```

<a id="sym-852084"></a>

## FZoomDataListItem::MakeTreeRowWidget::__anon5470ded50502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 269 · function

```
FZoomDataListItem::MakeTreeRowWidget::__anon5470ded50502()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает SubCategoryIndex == INDEX_NONE
```

<a id="sym-852085"></a>

## FZoomDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 272 · function

```
void FZoomDataListItem::OnRemoveRequested() const
```

AST · строки 272–300

```
274 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
276   Если (TSharedPtr<FFocusDataListItem> ParentItem = WeakParent.Pin())
278     Объявляет — const FBaseLensTable* const LinkDataTable = LensFilePtr->GetDataTable(Category);
279     Если (!ensure(LinkDataTable))
281       Завершает вызов без значения
284     Если (LinkDataTable->HasLinkedZoomValues(ParentItem->Focus, Zoom))
286       Если (RemoveLinkedZoomValues())
288         Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataRemoved, ParentItem->Focus, Zoom)
291     Иначе
293       Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveZoomPointTransaction", "Remove Zoom Point"));
294       Вызывает LensFilePtr->Modify()
295       Вызывает LensFilePtr->RemoveZoomPoint(Category, ParentItem->Focus, Zoom)
296       Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataRemoved, ParentItem->Focus, Zoom)
```

<a id="sym-852086"></a>

## FZoomDataListItem::GetFocus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 302 · function

```
TOptional<float> FZoomDataListItem::GetFocus() const
```

AST · строки 302–310

```
304 Если (TSharedPtr<FFocusDataListItem> ParentItem = WeakParent.Pin())
306   Возвращает ParentItem->GetFocus()
309 Возвращает TOptional<float>()
```

<a id="sym-852087"></a>

## FZoomDataListItem::EditItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 312 · function

```
void FZoomDataListItem::EditItem()
```

AST · строки 312–358

```
314 Объявляет — ULensFile* LensFilePtr = WeakLensFile.Get();
315 Если (!ensure(LensFilePtr))
317   Завершает вызов без значения
320 Если (!ensure(GetFocus().IsSet()))
322   Завершает вызов без значения
325 Объявляет — FSimpleDelegate OnPointSaved = FSimpleDelegate::CreateLambda([this]() { OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, GetFocus().GetValue(), Zoom); });
330 Выбор ветви — switch (Category)
332   Ветка ELensDataCategory::Zoom
334     Вызывает LensDataEditPointDialog::OpenDialog<FFocalLengthInfo>(LensFilePtr, Category, GetFocus().GetValue(), Zoom, LensFilePtr->FocalLengthTable, OnPointSaved)
335     Выходит из ближайшего цикла или switch — break;
337   Ветка ELensDataCategory::ImageCenter
339     Вызывает LensDataEditPointDialog::OpenDialog<FImageCenterInfo>(LensFilePtr, Category, GetFocus().GetValue(), Zoom, LensFilePtr->ImageCenterTable, OnPointSaved)
340     Выходит из ближайшего цикла или switch — break;
342   Ветка ELensDataCategory::Distortion
344     Вызывает LensDataEditPointDialog::OpenDialog<FDistortionInfo>(LensFilePtr, Category, GetFocus().GetValue(), Zoom, LensFilePtr->DistortionTable, OnPointSaved)
345     Выходит из ближайшего цикла или switch — break;
347   Ветка ELensDataCategory::NodalOffset
349     Вызывает LensDataEditPointDialog::OpenDialog<FNodalPointOffset>(LensFilePtr, Category, GetFocus().GetValue(), Zoom, LensFilePtr->NodalOffsetTable, OnPointSaved)
350     Выходит из ближайшего цикла или switch — break;
352   Ветка ELensDataCategory::STMap
354     Вызывает LensDataEditPointDialog::OpenDialog<FSTMapInfo>(LensFilePtr, Category, GetFocus().GetValue(), Zoom, LensFilePtr->STMapTable, OnPointSaved)
355     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-852088"></a>

## FZoomDataListItem::EditItem::__anon5470ded50602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 326 · function

```
FZoomDataListItem::EditItem::__anon5470ded50602()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, GetFocus().GetValue(), Zoom)
```

<a id="sym-852089"></a>

## FZoomDataListItem::OnZoomValueChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 360 · function

```
bool FZoomDataListItem::OnZoomValueChanged(float NewZoomValue)
```

AST · строки 360–416

```
362 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
364   Если (TSharedPtr<FFocusDataListItem> ParentItem = WeakParent.Pin())
366     Объявляет — const FBaseLensTable* const DataTable = LensFilePtr->GetDataTable(Category);
367     Если (!ensure(DataTable))
369       Возвращает false
372     Если (DataTable->HasLinkedZoomValues(ParentItem->Focus, Zoom))
375       Если (ChangeLinkedZoomValues(NewZoomValue))
377         Записывает в Zoom значение NewZoomValue
378         Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, ParentItem->Focus, Zoom)
379         Возвращает true
382       Возвращает false
385     Если (LensFilePtr->HasZoomPoint(Category, ParentItem->Focus, NewZoomValue))
387       Если (FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning())
389         Объявляет — FScopedTransaction Transaction(LOCTEXT("ReplaceZoomPointTransaction", "Replace Zoom Point"));
391         Вызывает LensFilePtr->Modify()
392         Вызывает LensFilePtr->ChangeZoomPoint(Category, ParentItem->Focus, Zoom, NewZoomValue)
394         Записывает в Zoom значение NewZoomValue
395         Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, ParentItem->Focus, Zoom)
397         Возвращает true
400     Иначе
402       Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeZoomPointTransaction", "Change Zoom Point"));
404       Вызывает LensFilePtr->Modify()
405       Вызывает LensFilePtr->ChangeZoomPoint(Category, ParentItem->Focus, Zoom, NewZoomValue)
407       Записывает в Zoom значение NewZoomValue
408       Вызывает OnDataChangedCallback.ExecuteIfBound(ELensDataChangedReason::DataChanged, ParentItem->Focus, Zoom)
410       Возвращает true
415 Возвращает false
```

<a id="sym-852090"></a>

## FZoomDataListItem::ChangeLinkedZoomValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 418 · function

```
bool FZoomDataListItem::ChangeLinkedZoomValues(float NewZoomValue) const
```

AST · строки 418–470

```
420 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
422   Если (TSharedPtr<FFocusDataListItem> ParentItem = WeakParent.Pin())
424     Объявляет — const float Focus = ParentItem->Focus;
425     Объявляет — bool bZoomValuesChanged = false;
426     Объявляет — bool bReplaceExisting = false;
428     Объявляет — TSharedRef<SWidget> DialogContent = SNew(SCheckBox) .ToolTipText(LOCTEXT("ReplaceExistingZoomPointsToolTip", "When checked, any existing zoom points will be replaced with the zoom point being changed")) .IsChecked_Lambda([&bReplaceExisting]() { return bReplaceExisting ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bReplaceExisting](ECheckBoxState CheckBoxState) { bReplaceExisting = CheckBoxState == ECheckBoxState::Checked; }) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock).Text(LOCTEXT("ReplaceExistingZoomPointsLabel", "Replace existing zoom points?")) ];
437     Объявляет — auto OnApplyChange = [LensFilePtr, Focus, NewZoomValue, &bReplaceExisting, &bZoomValuesChanged](const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems) { FScopedTransaction Transaction(LOCTEXT("ChangeLinkedZoomPointsTransaction", "Change Linked Zoom Points")); LensFilePtr->Modify(); for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems) { if (!LensFilePtr->HasZoomPoint(LinkedItem.Category, Focus, NewZoomValue) || bReplaceExisting) { LensFilePtr->ChangeZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue(), NewZoomValue); } } bZoomValuesChanged = true; };
453     Объявляет — const SCameraCalibrationLinkedPointsDialog::FLinkedItem Item(Category, ParentItem->Focus, Zoom);
454     Объявляет — TSharedRef<SCameraCalibrationLinkedPointsDialog> DialogBox = SNew(SCameraCalibrationLinkedPointsDialog, LensFilePtr, Item) .LinkedItemMode(SCameraCalibrationLinkedPointsDialog::ELinkedItemMode::Zoom) .DialogText(LOCTEXT("ChangeLinkedZoomDialogText", "The calibration data you wish to change may be inherently linked to additional data.\nChoose any and all linked data you wish to change.")) .AcceptButtonText(LOCTEXT("ChangeLinkedZoomAcceptButton", "Change Zoom")) .OnApplyLinkedAction_Lambda(OnApplyChange) [ DialogContent ];
463     Вызывает SCameraCalibrationLinkedPointsDialog::OpenWindow(LOCTEXT("ChangeLinkedZoomValuesWindowLabel", "Change Zoom Value"), DialogBox)
465     Возвращает bZoomValuesChanged
469 Возвращает false
```

<a id="sym-852091"></a>

## FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 430 · function

```
FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50702()
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [&bReplaceExisting]
430 Возвращает bReplaceExisting ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852092"></a>

## FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 431 · function

```
FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50802(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [&bReplaceExisting]
431 Записывает в bReplaceExisting значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-852093"></a>

## FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 438 · function

```
FZoomDataListItem::ChangeLinkedZoomValues::__anon5470ded50902(const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems)
```

Лямбда AST · строки 438–451

```
437 Захват лямбды — [LensFilePtr, Focus, NewZoomValue, &bReplaceExisting, &bZoomValuesChanged]
439 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeLinkedZoomPointsTransaction", "Change Linked Zoom Points"));
440 Вызывает LensFilePtr->Modify()
442 Перебор — for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems)
444   Если (!LensFilePtr->HasZoomPoint(LinkedItem.Category, Focus, NewZoomValue) || bReplaceExisting)
446     Вызывает LensFilePtr->ChangeZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue(), NewZoomValue)
450 Записывает в bZoomValuesChanged значение true
```

<a id="sym-852094"></a>

## FZoomDataListItem::RemoveLinkedZoomValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 472 · function

```
bool FZoomDataListItem::RemoveLinkedZoomValues() const
```

AST · строки 472–510

```
474 Если (ULensFile* LensFilePtr = WeakLensFile.Get())
476   Если (TSharedPtr<FFocusDataListItem> ParentItem = WeakParent.Pin())
478     Объявляет — bool bZoomValuesRemoved = false;
480     Объявляет — auto OnApplyChange = [LensFilePtr, &bZoomValuesRemoved](const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems) { FScopedTransaction Transaction(LOCTEXT("RemoveLinkedZoomPointsTransaction", "Remove Points")); LensFilePtr->Modify(); for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems) { if (LinkedItem.Zoom.IsSet()) { LensFilePtr->RemoveZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue()); } } bZoomValuesRemoved = true; };
496     Объявляет — const SCameraCalibrationLinkedPointsDialog::FLinkedItem Item(Category, ParentItem->Focus, Zoom);
497     Объявляет — TSharedRef<SCameraCalibrationLinkedPointsDialog> DialogBox = SNew(SCameraCalibrationLinkedPointsDialog, LensFilePtr, Item) .LinkedItemMode(SCameraCalibrationLinkedPointsDialog::ELinkedItemMode::Zoom) .DialogText(LOCTEXT("RemoveLinkedZoomDialogText", "The calibration data you wish to delete may be inherently linked to additional data.\nChoose any and all linked data you wish to delete.")) .AcceptButtonText(LOCTEXT("RemoveLinkedZoomAcceptButton", "Remove Selected")) .OnApplyLinkedAction_Lambda(OnApplyChange);
503     Вызывает SCameraCalibrationLinkedPointsDialog::OpenWindow(LOCTEXT("RemoveZoomWindowLabel", "Remove Points"), DialogBox)
505     Возвращает bZoomValuesRemoved
509 Возвращает false
```

<a id="sym-852095"></a>

## FZoomDataListItem::RemoveLinkedZoomValues::__anon5470ded50a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 481 · function

```
FZoomDataListItem::RemoveLinkedZoomValues::__anon5470ded50a02(const TArray<SCameraCalibrationLinkedPointsDialog::FLinkedItem>& LinkedItems)
```

Лямбда AST · строки 481–494

```
480 Захват лямбды — [LensFilePtr, &bZoomValuesRemoved]
482 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveLinkedZoomPointsTransaction", "Remove Points"));
483 Вызывает LensFilePtr->Modify()
485 Перебор — for (const SCameraCalibrationLinkedPointsDialog::FLinkedItem& LinkedItem : LinkedItems)
487   Если (LinkedItem.Zoom.IsSet())
489     Вызывает LensFilePtr->RemoveZoomPoint(LinkedItem.Category, LinkedItem.Focus, LinkedItem.Zoom.GetValue())
493 Записывает в bZoomValuesRemoved значение true
```

<a id="sym-852096"></a>

## SLensDataItem::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 512 · function

```
void SLensDataItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FLensDataListItem> InItemData)
```

AST · строки 512–581

```
514 Записывает в WeakItem значение InItemData
515 Записывает в OnEntryValueChanged значение InArgs._OnEntryValueChanged
516 Записывает в EntryValue значение InArgs._EntryValue
518 Объявляет — const TAttribute<bool> AllowEditEntryValue = InArgs._AllowEditEntryValue;
520 Вызывает STableRow<TSharedPtr<FLensDataListItem>>::Construct( STableRow<TSharedPtr<FLensDataListItem>>::FArguments() .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .AutoWidth() [ SNew(STextBlock) .Text(InArgs._EntryLabel) ] + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(1.0f) .HAlign(HAlign_Left) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([AllowEditEntryValue]() { return AllowEditEntryValue.Get(false) ? 1 : 0; }) +SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(FText::AsNumber(EntryValue)) ] +SWidgetSwitcher::Slot() [ SNew(SNumericEntryBox<float>) .Value_Lambda([this]() { return EntryValue; }) .OnValueCommitted(this, &SLensDataItem::OnEntryValueCommitted) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &SLensDataItem::OnEditPointClicked) .IsEnabled(InArgs._AllowEditPoint) .Visibility(InArgs._EditPointVisibility) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText(LOCTEXT("EditLensDataPoint", "Edit the value at this point")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(InArgs._AllowRemoval) .OnClicked(this, &SLensDataItem::OnRemovePointClicked) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText(LOCTEXT("RemoveLensDataPoint", "Remove this point")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ], OwnerTable)
```

<a id="sym-852097"></a>

## SLensDataItem::Construct::__anon5470ded50b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 538 · function

```
SLensDataItem::Construct::__anon5470ded50b02()
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [AllowEditEntryValue]
538 Возвращает AllowEditEntryValue.Get(false) ? 1 : 0
```

<a id="sym-852098"></a>

## SLensDataItem::Construct::__anon5470ded50c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 549 · function

```
SLensDataItem::Construct::__anon5470ded50c02()
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [this]
549 Возвращает EntryValue
```

<a id="sym-852099"></a>

## SLensDataItem::OnRemovePointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 583 · function

```
FReply SLensDataItem::OnRemovePointClicked() const
```

AST · строки 583–591

```
585 Если (TSharedPtr<FLensDataListItem> Item = WeakItem.Pin())
587   Вызывает Item->OnRemoveRequested()
590 Возвращает FReply::Handled()
```

<a id="sym-852100"></a>

## SLensDataItem::OnEntryValueCommitted

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 593 · function

```
void SLensDataItem::OnEntryValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 593–611

```
597 Если (bIsCommittingValue)
599   Завершает вызов без значения
602 Записывает в bIsCommittingValue значение true
603 Если (EntryValue != NewValue)
605   Если (OnEntryValueChanged.IsBound() && OnEntryValueChanged.Execute(NewValue))
607     Записывает в EntryValue значение NewValue
610 Записывает в bIsCommittingValue значение false
```

<a id="sym-852101"></a>

## SLensDataItem::OnEditPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.cpp, строка 613 · function

```
FReply SLensDataItem::OnEditPointClicked() const
```

AST · строки 613–621

```
615 Если (TSharedPtr<FLensDataListItem> Item = WeakItem.Pin())
617   Вызывает Item->EditItem()
620 Возвращает FReply::Handled()
```

<a id="sym-852102"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 18 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnDataChanged,ELensDataChangedReason,float,TOptional<float>)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataChanged,ELensDataChangedReason,float,TOptional<float>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-852103"></a>

## FLensDataListItem::FLensDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 26 · prototype

```
FLensDataListItem::FLensDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,FOnDataChanged InOnDataChangedCallback)
```

[Разбор связанной реализации](symbols-0853.md#sym-852068)

<a id="sym-852104"></a>

## FLensDataListItem::~FLensDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 28 · prototype

```
FLensDataListItem::~FLensDataListItem()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-852105"></a>

## FLensDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 30 · prototype

```
void FLensDataListItem::OnRemoveRequested() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-852106"></a>

## FLensDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 31 · prototype

```
TSharedRef<ITableRow> FLensDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-852107"></a>

## FLensDataListItem::GetFocus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 32 · function

```
TOptional<float> FLensDataListItem::GetFocus() const
```

AST · строки 32–32

```
32 Возвращает TOptional<float>()
```

<a id="sym-852108"></a>

## FLensDataListItem::GetZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 33 · function

```
TOptional<float> FLensDataListItem::GetZoom() const
```

AST · строки 33–33

```
33 Возвращает TOptional<float>()
```

<a id="sym-852109"></a>

## FLensDataListItem::GetIndex

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 34 · function

```
int32 FLensDataListItem::GetIndex() const
```

AST · строки 34–34

```
34 Возвращает INDEX_NONE
```

<a id="sym-852110"></a>

## FLensDataListItem::EditItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 35 · function

```
void FLensDataListItem::EditItem()
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-852111"></a>

## FEncoderDataListItem::FEncoderDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 59 · prototype

```
FEncoderDataListItem::FEncoderDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,float InInput,int32 InIndex,FOnDataChanged InOnDataChangedCallback)
```

[Разбор связанной реализации](symbols-0853.md#sym-852069)

<a id="sym-852112"></a>

## FEncoderDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 61 · prototype

```
void FEncoderDataListItem::OnRemoveRequested() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852070)

<a id="sym-852113"></a>

## FEncoderDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 62 · prototype

```
TSharedRef<ITableRow> FEncoderDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852071)

<a id="sym-852114"></a>

## FFocusDataListItem::FFocusDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 77 · prototype

```
FFocusDataListItem::FFocusDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,float InFocus,FOnDataChanged InOnDataChangedCallback)
```

[Разбор связанной реализации](symbols-0853.md#sym-852072)

<a id="sym-852115"></a>

## FFocusDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 79 · prototype

```
TSharedRef<ITableRow> FFocusDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852073)

<a id="sym-852116"></a>

## FFocusDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 80 · prototype

```
void FFocusDataListItem::OnRemoveRequested() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852074)

<a id="sym-852117"></a>

## FFocusDataListItem::GetFocus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 81 · function

```
TOptional<float> FFocusDataListItem::GetFocus() const
```

AST · строки 81–81

```
81 Возвращает Focus
```

<a id="sym-852118"></a>

## FFocusDataListItem::OnFocusValueChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 84 · prototype

```
bool FFocusDataListItem::OnFocusValueChanged(float NewFocusValue)
```

[Разбор связанной реализации](symbols-0853.md#sym-852075)

Комментарий исходника

```
Raised when the focus value is changed on this focus item
```

<a id="sym-852119"></a>

## FFocusDataListItem::ChangeLinkedFocusValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 88 · prototype

```
bool FFocusDataListItem::ChangeLinkedFocusValues(float NewFocusValue) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852076)

Комментарий исходника

```
Creates a dialog box that allows users to change linked focus values when this focus item is changed
@returns true if the user presses the accept button on the dialog, false otherwise
```

<a id="sym-852120"></a>

## FFocusDataListItem::RemoveLinkedFocusValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 92 · prototype

```
bool FFocusDataListItem::RemoveLinkedFocusValues() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852080)

Комментарий исходника

```
Creates a dialog box that allows users to remove linked focus and zoom values when this focus item is removed
@returns true if the user presses the accept button on the dialog, false otherwise
```

<a id="sym-852121"></a>

## FZoomDataListItem::FZoomDataListItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 104 · prototype

```
FZoomDataListItem::FZoomDataListItem(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,const TSharedRef<FFocusDataListItem> InParent,float InZoom,FOnDataChanged InOnDataChangedCallback)
```

[Разбор связанной реализации](symbols-0853.md#sym-852082)

<a id="sym-852122"></a>

## FZoomDataListItem::MakeTreeRowWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 107 · prototype

```
TSharedRef<ITableRow> FZoomDataListItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852083)

Комментарий исходника

```
~ Begin FLensDataListItem interface
```

<a id="sym-852123"></a>

## FZoomDataListItem::OnRemoveRequested

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 108 · prototype

```
void FZoomDataListItem::OnRemoveRequested() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852085)

<a id="sym-852124"></a>

## FZoomDataListItem::GetFocus

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 109 · prototype

```
TOptional<float> FZoomDataListItem::GetFocus() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852086)

<a id="sym-852125"></a>

## FZoomDataListItem::GetZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 110 · function

```
TOptional<float> FZoomDataListItem::GetZoom() const
```

AST · строки 110–110

```
110 Возвращает Zoom
```

<a id="sym-852126"></a>

## FZoomDataListItem::EditItem

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 111 · prototype

```
void FZoomDataListItem::EditItem()
```

[Разбор связанной реализации](symbols-0853.md#sym-852087)

<a id="sym-852127"></a>

## FZoomDataListItem::OnZoomValueChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 115 · prototype

```
bool FZoomDataListItem::OnZoomValueChanged(float NewZoomValue)
```

[Разбор связанной реализации](symbols-0853.md#sym-852089)

Комментарий исходника

```
Raised when the zoom value is changed on this zoom item
```

<a id="sym-852128"></a>

## FZoomDataListItem::ChangeLinkedZoomValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 119 · prototype

```
bool FZoomDataListItem::ChangeLinkedZoomValues(float NewZoomValue) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852090)

Комментарий исходника

```
Creates a dialog box that allows users to change linked zoom values when this zoom item is changed
@returns true if the user presses the accept button on the dialog, false otherwise
```

<a id="sym-852129"></a>

## FZoomDataListItem::RemoveLinkedZoomValues

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 123 · prototype

```
bool FZoomDataListItem::RemoveLinkedZoomValues() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852094)

Комментарий исходника

```
Creates a dialog box that allows users to remove linked zoom values when this zoom item is removed
@returns true if the user presses the accept button on the dialog, false otherwise
```

<a id="sym-852130"></a>

## SLensDataItem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 139 · prototype

```
SLensDataItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnEntryValueChanged,float)
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnEntryValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-852131"></a>

## SLensDataItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 141 · function

```
SLensDataItem::SLATE_BEGIN_ARGS(SLensDataItem)
```

AST · строки 141–147

```
142 Инициализирует — : _EntryLabel(FText::GetEmpty()) , _EntryValue(0.f) , _AllowRemoval(false) , _EditPointVisibility(EVisibility::Collapsed) , _AllowEditPoint(false)
147 Пустое тело функции.
```

<a id="sym-852132"></a>

## SLensDataItem::SLATE_ARGUMENT

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 149 · prototype

```
SLensDataItem::SLATE_ARGUMENT(FText,EntryLabel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-852133"></a>

## SLensDataItem::OnEditPointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 170 · prototype

```
FReply SLensDataItem::OnEditPointClicked() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852101)

Комментарий исходника

```
Edit Button Handler
```

<a id="sym-852134"></a>

## SLensDataItem::OnRemovePointClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 173 · prototype

```
FReply SLensDataItem::OnRemovePointClicked() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852099)

Комментарий исходника

```
Remove Button Handler
```

<a id="sym-852135"></a>

## SLensDataItem::OnEntryValueCommitted

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataListItem.h, строка 175 · prototype

```
void SLensDataItem::OnEntryValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0853.md#sym-852100)

<a id="sym-852136"></a>

## LensDataUtils::MakeFocusEntries

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 56 · function

```
void LensDataUtils::MakeFocusEntries(ULensFile * InLensFile,ELensDataCategory InCategory,int32 InSubCategoryIndex,TConstArrayView<TFocusPoint> FocusPoints,TArray<TSharedPtr<FLensDataListItem>> & OutDataItems,FOnDataChanged InDataChangedCallback)
```

AST · строки 56–72

```
58 Вызывает OutDataItems.Reserve(FocusPoints.Num())
59 Перебор — for (const TFocusPoint& Point : FocusPoints)
62   Объявляет — TSharedPtr<FFocusDataListItem> CurrentFocus = MakeShared<FFocusDataListItem>(InLensFile, InCategory, InSubCategoryIndex, Point.Focus, InDataChangedCallback);
63   Вызывает OutDataItems.Add(CurrentFocus)
65   Цикл — for(int32 Index = 0; Index < Point.GetNumPoints(); ++Index)
68     Объявляет — TSharedPtr<FZoomDataListItem> ZoomItem = MakeShared<FZoomDataListItem>(InLensFile, InCategory, InSubCategoryIndex, CurrentFocus.ToSharedRef(),Point.GetZoom(Index), InDataChangedCallback);
69     Вызывает CurrentFocus->Children.Add(ZoomItem)
```

<a id="sym-852137"></a>

## FCameraCalibrationCurveEditorBounds::FCameraCalibrationCurveEditorBounds

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 81 · function

```
FCameraCalibrationCurveEditorBounds::FCameraCalibrationCurveEditorBounds(TSharedPtr<ITimeSliderController> InExternalTimeSliderController)
```

AST · строки 81–83

```
82 Инициализирует — : TimeSliderControllerWeakPtr(InExternalTimeSliderController)
83 Пустое тело функции.
```

<a id="sym-852138"></a>

## FCameraCalibrationCurveEditorBounds::GetInputBounds

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 85 · function

```
void FCameraCalibrationCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 85–93

```
87 Если (const TSharedPtr<ITimeSliderController> ExternalTimeSliderController = TimeSliderControllerWeakPtr.Pin())
89   Объявляет — const FAnimatedRange ViewRange = ExternalTimeSliderController->GetViewRange();
90   Записывает в OutMin значение ViewRange.GetLowerBoundValue()
91   Записывает в OutMax значение ViewRange.GetUpperBoundValue()
```

<a id="sym-852139"></a>

## FCameraCalibrationCurveEditorBounds::SetInputBounds

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 95 · function

```
void FCameraCalibrationCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 95–101

```
97 Если (const TSharedPtr<ITimeSliderController> ExternalTimeSliderController = TimeSliderControllerWeakPtr.Pin())
99   Вызывает ExternalTimeSliderController->SetViewRange(InMin, InMax, EViewRangeInterpolation::Immediate)
```

<a id="sym-852140"></a>

## SLensDataViewer::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 106 · function

```
void SLensDataViewer::Construct(const FArguments & InArgs,ULensFile * InLensFile,const TSharedRef<FCameraCalibrationStepsController> & InCalibrationStepsController)
```

AST · строки 106–198

```
108 Объявляет — const UCameraCalibrationEditorSettings* EditorSettings = GetDefault<UCameraCalibrationEditorSettings>();
110 Записывает в LensFile значение TStrongObjectPtr<ULensFile>(InLensFile)
113 Записывает в CurveEditor значение MakeShared<FCameraCalibrationCurveEditor>()
114 Объявляет — const FCurveEditorInitParams InitParams;
115 Вызывает CurveEditor->InitCurveEditor(InitParams)
116 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
118 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds;
121 Объявляет — TSharedPtr<FCameraCalibrationTimeSliderController> TimeSliderController;
122 Если (EditorSettings->bEnableTimeSlider)
124   Записывает в TimeSliderController значение MakeShared<FCameraCalibrationTimeSliderController>(InCalibrationStepsController, InLensFile)
125   Записывает в TimeSliderControllerWeakPtr значение TimeSliderController
126   Записывает в EditorBounds значение MakeUnique<FCameraCalibrationCurveEditorBounds>(TimeSliderController)
128 Иначе
130   Записывает в EditorBounds значение MakeUnique<FStaticCurveEditorBounds>()
131   Вызывает EditorBounds->SetInputBounds(0.05, 1.05)
133 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
136 Вызывает check(CurveEditor->GetSettings())
137 Вызывает CurveEditor->GetSettings()->SetZoomPosition(ECurveEditorZoomPosition::MousePosition)
140 Вызывает CurveEditor->OnAddDataPointDelegate.BindSP(this, &SLensDataViewer::OnAddDataPointHandler)
143 Объявляет — FCurveEditorAxisSnap SnapYAxisOnly = CurveEditor->GetAxisSnap();
144 Записывает в SnapYAxisOnly.RestrictedAxisList значение ECurveEditorSnapAxis::CESA_Y
145 Вызывает CurveEditor->SetAxisSnap(SnapYAxisOnly)
147 Записывает в CurvePanel значение SNew(SCameraCalibrationCurveEditorPanel, CurveEditor.ToSharedRef(), TimeSliderController)
148 Вызывает CurveEditor->ZoomToFit()
150 Записывает в CachedFIZ значение InArgs._CachedFIZData
152 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeToolbarWidget(CurvePanel.ToSharedRef()) ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.4f) [ MakeLensDataWidget() ] + SHorizontalBox::Slot() .FillWidth(0.6f) [ SNew(SOverlay) +SOverlay::Slot() [ CurvePanel.ToSharedRef() ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SSpacer) ] +SVerticalBox::Slot() .AutoHeight() [ MakeCurveEditorToolbarWidget() ] ] ] ] ]
197 Вызывает Refresh()
```

<a id="sym-852141"></a>

## SLensDataViewer::GetDataCategorySelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 200 · function

```
TSharedPtr<FLensDataCategoryItem> SLensDataViewer::GetDataCategorySelection() const
```

AST · строки 200–209

```
202 Объявляет — TArray<TSharedPtr<FLensDataCategoryItem>> SelectedNodes;
203 Вызывает TreeView->GetSelectedItems(SelectedNodes)
204 Если (SelectedNodes.Num())
206   Возвращает SelectedNodes[0]
208 Возвращает nullptr
```

<a id="sym-852142"></a>

## SLensDataViewer::OnGenerateDataCategoryRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 211 · function

```
TSharedRef<ITableRow> SLensDataViewer::OnGenerateDataCategoryRow(TSharedPtr<FLensDataCategoryItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат Item->MakeTreeRowWidget с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Item->MakeTreeRowWidget(OwnerTable)
```

<a id="sym-852143"></a>

## SLensDataViewer::OnGetDataCategoryItemChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 216 · function

```
void SLensDataViewer::OnGetDataCategoryItemChildren(TSharedPtr<FLensDataCategoryItem> Item,TArray<TSharedPtr<FLensDataCategoryItem>> & OutChildren)
```

AST · строки 216–222

```
218 Если (Item.IsValid())
220   Записывает в OutChildren значение Item->Children
```

<a id="sym-852144"></a>

## SLensDataViewer::OnDataCategorySelectionChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 224 · function

```
void SLensDataViewer::OnDataCategorySelectionChanged(TSharedPtr<FLensDataCategoryItem> Item,ESelectInfo::Type SelectInfo)
```

Передаёт управление RefreshDataEntriesTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–228

```
227 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852145"></a>

## SLensDataViewer::GetSelectedDataEntry

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 230 · function

```
TSharedPtr<FLensDataListItem> SLensDataViewer::GetSelectedDataEntry() const
```

AST · строки 230–239

```
232 Объявляет — TArray<TSharedPtr<FLensDataListItem>> SelectedNodes;
233 Вызывает DataEntriesTree->GetSelectedItems(SelectedNodes)
234 Если (SelectedNodes.Num())
236   Возвращает SelectedNodes[0]
238 Возвращает nullptr
```

<a id="sym-852146"></a>

## SLensDataViewer::OnGenerateDataEntryRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 241 · function

```
TSharedRef<ITableRow> SLensDataViewer::OnGenerateDataEntryRow(TSharedPtr<FLensDataListItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат Item->MakeTreeRowWidget с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Item->MakeTreeRowWidget(OwnerTable)
```

<a id="sym-852147"></a>

## SLensDataViewer::OnGetDataEntryChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 246 · function

```
void SLensDataViewer::OnGetDataEntryChildren(TSharedPtr<FLensDataListItem> Item,TArray<TSharedPtr<FLensDataListItem>> & OutItems)
```

AST · строки 246–252

```
248 Если (Item.IsValid())
250   Записывает в OutItems значение Item->Children
```

<a id="sym-852148"></a>

## SLensDataViewer::OnDataEntrySelectionChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 254 · function

```
void SLensDataViewer::OnDataEntrySelectionChanged(TSharedPtr<FLensDataListItem> Node,ESelectInfo::Type SelectInfo)
```

AST · строки 254–259

```
256 Вызывает RefreshCurve()
258 Вызывает RefreshTimeSlider()
```

<a id="sym-852149"></a>

## SLensDataViewer::PostUndo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 261 · function

```
void SLensDataViewer::PostUndo(bool bSuccess)
```

Передаёт управление RefreshDataEntriesTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–265

```
264 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852150"></a>

## SLensDataViewer::PostRedo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 267 · function

```
void SLensDataViewer::PostRedo(bool bSuccess)
```

Передаёт управление RefreshDataEntriesTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–271

```
270 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852151"></a>

## SLensDataViewer::MakeLensDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 273 · function

```
TSharedRef<SWidget> SLensDataViewer::MakeLensDataWidget()
```

AST · строки 273–354

```
275 Объявляет — const FSinglePropertyParams InitParams;
276 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
277 Объявляет — const TSharedPtr<ISinglePropertyView> DataModeWidget = PropertyEditorModule.CreateSingleProperty( LensFile.Get() , GET_MEMBER_NAME_CHECKED(ULensFile, DataMode) , InitParams);
282 Объявляет — FSimpleDelegate OnDataModeChangedDelegate = FSimpleDelegate::CreateSP(this, &SLensDataViewer::OnDataModeChanged);
283 Вызывает DataModeWidget->SetOnPropertyValueChanged(OnDataModeChangedDelegate)
285 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ DataModeWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .FillHeight(.5f) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SAssignNew(TreeView, STreeView<TSharedPtr<FLensDataCategoryItem>>) .TreeItemsSource(&DataCategories) .OnGenerateRow(this, &SLensDataViewer::OnGenerateDataCategoryRow) .OnGetChildren(this, &SLensDataViewer::OnGetDataCategoryItemChildren) .OnSelectionChanged(this, &SLensDataViewer::OnDataCategorySelectionChanged) .ClearSelectionOnClick(false) ] ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .FillHeight(.5f) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text_Lambda([this]() { if(const TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection()) { return FText::FromName(CategoryItem->Label); } else { return LOCTEXT("NoCategorySelected", "Select a category"); } }) ] + SVerticalBox::Slot() [ SAssignNew(DataEntriesTree, STreeView<TSharedPtr<FLensDataListItem>>) .TreeItemsSource(&DataEntries) .OnGenerateRow(this, &SLensDataViewer::OnGenerateDataEntryRow) .OnGetChildren(this, &SLensDataViewer::OnGetDataEntryChildren) .OnSelectionChanged(this, &SLensDataViewer::OnDataEntrySelectionChanged) .ClearSelectionOnClick(false) ] ] ]
```

<a id="sym-852152"></a>

## SLensDataViewer::MakeLensDataWidget::__anon876f01bc0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 332 · function

```
SLensDataViewer::MakeLensDataWidget::__anon876f01bc0102()
```

Лямбда AST · строки 332–341

```
331 Захват лямбды — [this]
333 Если (const TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection())
335   Возвращает FText::FromName(CategoryItem->Label)
337 Иначе
339   Возвращает LOCTEXT("NoCategorySelected", "Select a category")
```

<a id="sym-852153"></a>

## SLensDataViewer::MakeToolbarWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 356 · function

```
TSharedRef<SWidget> SLensDataViewer::MakeToolbarWidget(TSharedRef<SCameraCalibrationCurveEditorPanel> InEditorPanel)
```

AST · строки 356–403

```
359 Объявляет — FToolBarBuilder ToolBarBuilder(CurvePanel->GetCommands(), FMultiBoxCustomization::None, CurvePanel->GetToolbarExtender(), true);
360 Вызывает ToolBarBuilder.BeginSection("Asset")
361 Вызывает ToolBarBuilder.BeginStyleOverride("AssetEditorToolbar")
363 Объявляет — TSharedRef<SWidget> AddPointButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("AddLensDataPoint", "Add a lens data point")) .OnClicked_Lambda([this]() { OnAddDataPointHandler(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ];
379 Объявляет — TSharedRef<SWidget> ClearAllButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("DeleteLensData", "Delete all calibrated lens data")) .OnClicked(this, &SLensDataViewer::OnClearLensFileClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ];
390 Вызывает ToolBarBuilder.AddSeparator()
391 Вызывает ToolBarBuilder.AddWidget(AddPointButton)
392 Вызывает ToolBarBuilder.AddSeparator()
393 Вызывает ToolBarBuilder.AddWidget(ClearAllButton)
394 Вызывает ToolBarBuilder.AddSeparator()
396 Вызывает ToolBarBuilder.EndSection()
398 Возвращает SNew(SBox) .Padding(FMargin(2.f, 0.f)) [ ToolBarBuilder.MakeWidget() ]
```

<a id="sym-852154"></a>

## SLensDataViewer::MakeToolbarWidget::__anon876f01bc0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 370 · function

```
SLensDataViewer::MakeToolbarWidget::__anon876f01bc0202()
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this]
371 Вызывает OnAddDataPointHandler()
372 Возвращает FReply::Handled()
```

<a id="sym-852155"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 405 · function

```
TSharedRef<SWidget> SLensDataViewer::MakeCurveEditorToolbarWidget()
```

AST · строки 405–454

```
407 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Visibility(this, &SLensDataViewer::GetCurveAxisButtonVisibility) [ SNew(SStackBox) .Orientation(Orient_Horizontal) +SStackBox::Slot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckBox") .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { CurveAxisType = ELensCurveAxis::Zoom; RefreshCurve(); }) .IsChecked_Lambda([this]() { return CurveAxisType == ELensCurveAxis::Zoom ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("ZoomAxisLabel", "Zoom")) ] ] +SStackBox::Slot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckBox") .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { CurveAxisType = ELensCurveAxis::Focus; RefreshCurve(); }) .IsChecked_Lambda([this]() { return CurveAxisType == ELensCurveAxis::Focus ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("FocusAxisLabel", "Focus")) ] ] ] ]
```

<a id="sym-852156"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 426 · function

```
SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0302(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 426–429

```
425 Захват лямбды — [this]
427 Записывает в CurveAxisType значение ELensCurveAxis::Zoom
428 Вызывает RefreshCurve()
```

<a id="sym-852157"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 430 · function

```
SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0402()
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [this]
430 Возвращает CurveAxisType == ELensCurveAxis::Zoom ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852158"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 442 · function

```
SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0502(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 442–445

```
441 Захват лямбды — [this]
443 Записывает в CurveAxisType значение ELensCurveAxis::Focus
444 Вызывает RefreshCurve()
```

<a id="sym-852159"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 446 · function

```
SLensDataViewer::MakeCurveEditorToolbarWidget::__anon876f01bc0602()
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Возвращает CurveAxisType == ELensCurveAxis::Focus ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852160"></a>

## SLensDataViewer::OnAddDataPointHandler

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 456 · function

```
void SLensDataViewer::OnAddDataPointHandler()
```

AST · строки 456–467

```
458 Объявляет — const FSimpleDelegate OnDataPointAdded = FSimpleDelegate::CreateSP(this, &SLensDataViewer::OnLensDataPointAdded);
460 Объявляет — ELensDataCategory InitialCategory = ELensDataCategory::Distortion;
461 Если (TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection())
463   Записывает в InitialCategory значение CategoryItem->Category
466 Вызывает SLensDataAddPointDialog::OpenDialog(LensFile.Get(), InitialCategory, CachedFIZ, OnDataPointAdded)
```

<a id="sym-852161"></a>

## SLensDataViewer::OnClearLensFileClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 469 · function

```
FReply SLensDataViewer::OnClearLensFileClicked()
```

AST · строки 469–486

```
471 Объявляет — FScopedTransaction Transaction(LOCTEXT("LensFileClearAll", "Cleared LensFile"));
472 Вызывает LensFile->Modify()
475 Объявляет — const FText Message = LOCTEXT("ClearAllWarning", "This will erase all data contained in this LensFile. Do you wish to continue?");
476 Если (FMessageDialog::Open(EAppMsgType::OkCancel, Message) != EAppReturnType::Ok)
478   Вызывает Transaction.Cancel()
479   Возвращает FReply::Handled()
482 Вызывает LensFile->ClearAll()
483 Вызывает RefreshDataEntriesTree()
485 Возвращает FReply::Handled()
```

<a id="sym-852162"></a>

## SLensDataViewer::OnDataModeChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 488 · function

```
void SLensDataViewer::OnDataModeChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает Refresh()
```

<a id="sym-852163"></a>

## SLensDataViewer::Refresh

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 493 · function

```
void SLensDataViewer::Refresh()
```

AST · строки 493–497

```
495 Вызывает RefreshDataCategoriesTree()
496 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852164"></a>

## SLensDataViewer::RefreshDataCategoriesTree

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 499 · function

```
void SLensDataViewer::RefreshDataCategoriesTree()
```

AST · строки 499–563

```
503 Вызывает DataCategories.Reset()
505 Вызывает DataCategories.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), nullptr, ELensDataCategory::Focus, INDEX_NONE, LensDataUtils::EncoderFocusLabel))
506 Вызывает DataCategories.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), nullptr, ELensDataCategory::Iris, INDEX_NONE, LensDataUtils::EncoderIrisLabel))
508 Объявляет — TSharedPtr<FLensDataCategoryItem> FocalLengthCategory = MakeShared<FLensDataCategoryItem>( LensFile.Get(), nullptr, ELensDataCategory::Zoom, FFocalLengthTable::FParameters::Aggregate, LensDataUtils::EncoderZoomLabel);
512 Вызывает FocalLengthCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), FocalLengthCategory, ELensDataCategory::Zoom, FFocalLengthTable::FParameters::Fx, LensDataUtils::FxLabel))
513 Вызывает FocalLengthCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), FocalLengthCategory, ELensDataCategory::Zoom, FFocalLengthTable::FParameters::Fy, LensDataUtils::FyLabel))
514 Вызывает DataCategories.Add(FocalLengthCategory)
517 Если (LensFile->DataMode == ELensDataMode::Parameters)
519   Объявляет — TSharedPtr<FLensDataCategoryItem> DistortionEntry = MakeShared<FLensDataCategoryItem>( LensFile.Get(), nullptr, ELensDataCategory::Distortion, FDistortionTable::FParameters::Aggregate, LensDataUtils::DistortionCategoryLabel);
523   Вызывает DataCategories.Add(DistortionEntry)
525   Объявляет — TArray<FText> Parameters;
526   Если (LensFile->LensInfo.LensModel)
528     Записывает в Parameters значение LensFile->LensInfo.LensModel.GetDefaultObject()->GetParameterDisplayNames()
531   Цикл — for (int32 Index = 0; Index< Parameters.Num(); ++Index)
533     Объявляет — const FText& Parameter = Parameters[Index];
534     Вызывает DistortionEntry->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), DistortionEntry, ELensDataCategory::Distortion, Index, *Parameter.ToString()))
537 Иначе
539   Вызывает DataCategories.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), nullptr, ELensDataCategory::STMap, INDEX_NONE, LensDataUtils::MapsCategoryLabel))
542 Объявляет — TSharedPtr<FLensDataCategoryItem> ImageCenterEntry = MakeShared<FLensDataCategoryItem>(LensFile.Get(), nullptr, ELensDataCategory::ImageCenter, INDEX_NONE, LensDataUtils::ImageCenterCategory);
543 Вызывает DataCategories.Add(ImageCenterEntry)
544 Вызывает ImageCenterEntry->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), ImageCenterEntry, ELensDataCategory::ImageCenter, FImageCenterTable::FParameters::Cx, LensDataUtils::CxLabel))
545 Вызывает ImageCenterEntry->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), ImageCenterEntry, ELensDataCategory::ImageCenter, FImageCenterTable::FParameters::Cy, LensDataUtils::CyLabel))
547 Объявляет — TSharedPtr<FLensDataCategoryItem> NodalOffsetCategory = MakeShared<FLensDataCategoryItem>(LensFile.Get(), nullptr, ELensDataCategory::NodalOffset, INDEX_NONE, LensDataUtils::NodalOffsetCategoryLabel);
548 Вызывает DataCategories.Add(NodalOffsetCategory)
551 Операция — using FParameters = FNodalOffsetTable::FParameters;
552 Объявляет — const ELensDataCategory Category = ELensDataCategory::NodalOffset;
554 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Location, EAxis::X), LensDataUtils::LocationXLabel))
555 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Location, EAxis::Y), LensDataUtils::LocationYLabel))
556 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Location, EAxis::Z), LensDataUtils::LocationZLabel))
557 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Rotation, EAxis::X), LensDataUtils::RotationXLabel))
558 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Rotation, EAxis::Y), LensDataUtils::RotationYLabel))
559 Вызывает NodalOffsetCategory->Children.Add(MakeShared<FLensDataCategoryItem>(LensFile.Get(), NodalOffsetCategory, Category, FParameters::Compose(FParameters::Rotation, EAxis::Z), LensDataUtils::RotationZLabel))
562 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-852165"></a>

## SLensDataViewer::RefreshDataEntriesTree

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 565 · function

```
void SLensDataViewer::RefreshDataEntriesTree()
```

AST · строки 565–655

```
567 Объявляет — TSharedPtr<FLensDataListItem> CurrentSelection = GetSelectedDataEntry();
570 Объявляет — TSet<TSharedPtr<FLensDataListItem>> ExpandedItems;
571 Вызывает DataEntriesTree->GetExpandedItems(ExpandedItems)
573 Объявляет — TArray<float> FocusesToExpand;
574 Перебор — for (const TSharedPtr<FLensDataListItem>& Item : ExpandedItems)
576   Объявляет — TOptional<float> ItemFocus = Item->GetFocus();
577   Если (ItemFocus.IsSet())
579     Вызывает FocusesToExpand.Add(ItemFocus.GetValue())
583 Вызывает DataEntries.Reset()
585 Если (TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection())
587   Объявляет — FOnDataChanged DataChangedCallback = FOnDataChanged::CreateSP(this, &SLensDataViewer::OnDataPointChanged);
589   Выбор ветви — switch (CategoryItem->Category)
591     Ветка ELensDataCategory::Focus
593       Цикл — for (int32 Index = 0; Index <LensFile->EncodersTable.GetNumFocusPoints(); ++Index)
595         Вызывает DataEntries.Add(MakeShared<FEncoderDataListItem>(LensFile.Get(), CategoryItem->Category, LensFile->EncodersTable.GetFocusInput(Index), Index, DataChangedCallback))
597       Выходит из ближайшего цикла или switch — break;
599     Ветка ELensDataCategory::Iris
601       Цикл — for (int32 Index = 0; Index <LensFile->EncodersTable.GetNumIrisPoints(); ++Index)
603         Вызывает DataEntries.Add(MakeShared<FEncoderDataListItem>(LensFile.Get(), CategoryItem->Category, LensFile->EncodersTable.GetIrisInput(Index), Index, DataChangedCallback))
605       Выходит из ближайшего цикла или switch — break;
607     Ветка ELensDataCategory::Zoom
609       Объявляет — const TConstArrayView<FFocalLengthFocusPoint> FocusPoints = LensFile->FocalLengthTable.GetFocusPoints();
610       Вызывает LensDataUtils::MakeFocusEntries(LensFile.Get(), CategoryItem->Category, CategoryItem->ParameterIndex, FocusPoints, DataEntries, DataChangedCallback)
611       Выходит из ближайшего цикла или switch — break;
613     Ветка ELensDataCategory::Distortion
615       Объявляет — const TConstArrayView<FDistortionFocusPoint> FocusPoints = LensFile->DistortionTable.GetFocusPoints();
616       Вызывает LensDataUtils::MakeFocusEntries(LensFile.Get(), CategoryItem->Category, CategoryItem->ParameterIndex, FocusPoints, DataEntries, DataChangedCallback)
617       Выходит из ближайшего цикла или switch — break;
619     Ветка ELensDataCategory::ImageCenter
621       Объявляет — const TConstArrayView<FImageCenterFocusPoint> FocusPoints = LensFile->ImageCenterTable.GetFocusPoints();
622       Вызывает LensDataUtils::MakeFocusEntries(LensFile.Get(), CategoryItem->Category, CategoryItem->ParameterIndex, FocusPoints, DataEntries, DataChangedCallback)
623       Выходит из ближайшего цикла или switch — break;
625     Ветка ELensDataCategory::NodalOffset
627       Объявляет — const TConstArrayView<FNodalOffsetFocusPoint> Points = LensFile->NodalOffsetTable.GetFocusPoints();
628       Вызывает LensDataUtils::MakeFocusEntries(LensFile.Get(), CategoryItem->Category, CategoryItem->ParameterIndex, Points, DataEntries, DataChangedCallback)
629       Выходит из ближайшего цикла или switch — break;
631     Ветка ELensDataCategory::STMap
633       Объявляет — const TConstArrayView<FSTMapFocusPoint> Points = LensFile->STMapTable.GetFocusPoints();
634       Вызывает LensDataUtils::MakeFocusEntries(LensFile.Get(), CategoryItem->Category, CategoryItem->ParameterIndex, Points, DataEntries, DataChangedCallback)
635       Выходит из ближайшего цикла или switch — break;
641 Вызывает DataEntriesTree->RequestListRefresh()
644 Перебор — for (const TSharedPtr<FLensDataListItem>& Item : DataEntries)
646   Объявляет — TOptional<float> ItemFocus = Item->GetFocus();
647   Если (ItemFocus.IsSet() && FocusesToExpand.Contains(ItemFocus.GetValue()))
649     Вызывает DataEntriesTree->SetItemExpansion(Item, true)
654 Вызывает UpdateDataSelection(CurrentSelection)
```

<a id="sym-852166"></a>

## SLensDataViewer::RefreshCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 657 · function

```
void SLensDataViewer::RefreshCurve() const
```

AST · строки 657–709

```
659 Вызывает CurveEditor->RemoveAllCurves()
660 Объявляет — TUniquePtr<FLensDataCurveModel> NewCurve;
662 Объявляет — TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection();
663 Если (CategoryItem.IsValid())
665   Объявляет — const ELensDataCategory Category = CategoryItem->Category;
666   Если (Category == ELensDataCategory::Focus || Category == ELensDataCategory::Iris)
668     Объявляет — const EEncoderType EncoderType = Category == ELensDataCategory::Focus ? EEncoderType::Focus : EEncoderType::Iris;
669     Записывает в NewCurve значение MakeUnique<FLensEncodersCurveModel>(LensFile.Get(), EncoderType)
671   Иначе
673     Объявляет — const TSharedPtr<FLensDataListItem> CurrentDataItem = GetSelectedDataEntry();
674     Если (CurrentDataItem)
676       Объявляет — TOptional<float> CurveValue = TOptional<float>();
677       Если (CurveAxisType == ELensCurveAxis::Focus)
679         Записывает в CurveValue значение CurrentDataItem->GetZoom()
680         Если (!CurveValue.IsSet() && CurrentDataItem->Children.Num())
684           Записывает в CurveValue значение CurrentDataItem->Children[0]->GetZoom()
687       Иначе
689         Записывает в CurveValue значение CurrentDataItem->GetFocus()
692       Если (CurveValue.IsSet())
694         Записывает в NewCurve значение MakeUnique<FLensDataMultiAxisCurveModel>(LensFile.Get(), CategoryItem->Category, CurveAxisType, CurveValue.GetValue(), CategoryItem->ParameterIndex)
701 Если (NewCurve && NewCurve->IsValid())
703   Вызывает NewCurve->SetShortDisplayName(FText::FromName(CategoryItem->Label))
704   Объявляет — const UCameraCalibrationEditorSettings* EditorSettings = GetDefault<UCameraCalibrationEditorSettings>();
705   Вызывает NewCurve->SetColor(EditorSettings->CategoryColor.GetColorForCategory(CategoryItem->Category))
706   Объявляет — const FCurveModelID CurveId = CurveEditor->AddCurve(MoveTemp(NewCurve));
707   Вызывает CurveEditor->PinCurve(CurveId)
```

<a id="sym-852167"></a>

## SLensDataViewer::RefreshTimeSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 711 · function

```
void SLensDataViewer::RefreshTimeSlider() const
```

AST · строки 711–738

```
713 Объявляет — const TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection();
714 Объявляет — const TSharedPtr<FLensDataListItem> CurrentDataItem = GetSelectedDataEntry();
715 Объявляет — const TSharedPtr<FCameraCalibrationTimeSliderController> TimeSliderController = TimeSliderControllerWeakPtr.Pin();
716 Если (!TimeSliderController.IsValid())
718   Завершает вызов без значения
720 Если (!CurrentDataItem.IsValid() || !CategoryItem.IsValid())
722   Вызывает TimeSliderController->ResetSelection()
723   Завершает вызов без значения
726 Объявляет — const bool bHasParameterIndex = CategoryItem->Category == ELensDataCategory::ImageCenter || CategoryItem->Category == ELensDataCategory::NodalOffset;
727 Объявляет — const int32 ParameterIndex = CategoryItem->ParameterIndex;
730 Если (bHasParameterIndex && ParameterIndex == INDEX_NONE)
732   Вызывает TimeSliderController->ResetSelection()
734 Иначе
736   Вызывает TimeSliderController->UpdateSelection(CurrentDataItem->Category, CurrentDataItem->GetFocus())
```

<a id="sym-852168"></a>

## SLensDataViewer::OnLensDataPointAdded

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 740 · function

```
void SLensDataViewer::OnLensDataPointAdded()
```

Передаёт управление RefreshDataEntriesTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 740–743

```
742 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852169"></a>

## SLensDataViewer::OnDataPointChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 745 · function

```
void SLensDataViewer::OnDataPointChanged(ELensDataChangedReason ChangedReason,float InFocus,TOptional<float> InZoom)
```

Передаёт управление RefreshDataEntriesTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 745–748

```
747 Вызывает RefreshDataEntriesTree()
```

<a id="sym-852170"></a>

## SLensDataViewer::OnDataTablePointsUpdated

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 750 · function

```
void SLensDataViewer::OnDataTablePointsUpdated(ELensDataCategory InCategory)
```

AST · строки 750–759

```
752 Если (TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection())
754   Если (CategoryItem->Category == InCategory)
756     Вызывает RefreshDataEntriesTree()
```

<a id="sym-852171"></a>

## SLensDataViewer::UpdateDataSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 761 · function

```
void SLensDataViewer::UpdateDataSelection(const TSharedPtr<FLensDataListItem> & PreviousSelection)
```

AST · строки 761–788

```
763 Если (PreviousSelection.IsValid())
765   Объявляет — const TOptional<float> FocusValue = PreviousSelection->GetFocus();
766   Если (FocusValue.IsSet())
768     Перебор — for(const TSharedPtr<FLensDataListItem>& Item : DataEntries)
770       Если (Item->GetFocus() == FocusValue)
772         Вызывает DataEntriesTree->SetSelection(Item)
773         Завершает вызов без значения
780 Если (DataEntries.Num())
782   Вызывает DataEntriesTree->SetSelection(DataEntries[0])
784 Иначе
786   Вызывает DataEntriesTree->SetSelection(nullptr)
```

<a id="sym-852172"></a>

## SLensDataViewer::GetCurveAxisButtonVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.cpp, строка 790 · function

```
EVisibility SLensDataViewer::GetCurveAxisButtonVisibility() const
```

AST · строки 790–802

```
792 Объявляет — TSharedPtr<FLensDataCategoryItem> CategoryItem = GetDataCategorySelection();
793 Если (CategoryItem.IsValid())
795   Если (CategoryItem->Category != ELensDataCategory::Focus && CategoryItem->Category != ELensDataCategory::Iris)
797     Возвращает EVisibility::Visible
801 Возвращает EVisibility::Hidden
```

<a id="sym-852173"></a>

## SLensDataViewer::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 28 · function

```
SLensDataViewer::SLATE_BEGIN_ARGS(SLensDataViewer)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-852174"></a>

## SLensDataViewer::SLATE_ATTRIBUTE

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 32 · prototype

```
SLensDataViewer::SLATE_ATTRIBUTE(FCachedFIZData,CachedFIZData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
FIZ data
```

<a id="sym-852175"></a>

## SLensDataViewer::GetDataCategorySelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 39 · prototype

```
TSharedPtr<FLensDataCategoryItem> SLensDataViewer::GetDataCategorySelection() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852141)

Комментарий исходника

```
Get the currently selected data category.
```

<a id="sym-852176"></a>

## SLensDataViewer::OnGenerateDataCategoryRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 42 · prototype

```
TSharedRef<ITableRow> SLensDataViewer::OnGenerateDataCategoryRow(TSharedPtr<FLensDataCategoryItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852142)

Комментарий исходника

```
Generates one data category row
```

<a id="sym-852177"></a>

## SLensDataViewer::OnGetDataCategoryItemChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 45 · prototype

```
void SLensDataViewer::OnGetDataCategoryItemChildren(TSharedPtr<FLensDataCategoryItem> Item,TArray<TSharedPtr<FLensDataCategoryItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0853.md#sym-852143)

Комментарий исходника

```
Used to get the children of a data category item
```

<a id="sym-852178"></a>

## SLensDataViewer::OnDataCategorySelectionChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 48 · prototype

```
void SLensDataViewer::OnDataCategorySelectionChanged(TSharedPtr<FLensDataCategoryItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0853.md#sym-852144)

Комментарий исходника

```
Triggered when data category selection has changed
```

<a id="sym-852179"></a>

## SLensDataViewer::GetSelectedDataEntry

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 51 · prototype

```
TSharedPtr<FLensDataListItem> SLensDataViewer::GetSelectedDataEntry() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852145)

Комментарий исходника

```
Get the currently selected data entry
```

<a id="sym-852180"></a>

## SLensDataViewer::OnGenerateDataEntryRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 54 · prototype

```
TSharedRef<ITableRow> SLensDataViewer::OnGenerateDataEntryRow(TSharedPtr<FLensDataListItem> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852146)

Комментарий исходника

```
Generates one data entry row
```

<a id="sym-852181"></a>

## SLensDataViewer::OnGetDataEntryChildren

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 57 · prototype

```
void SLensDataViewer::OnGetDataEntryChildren(TSharedPtr<FLensDataListItem> Node,TArray<TSharedPtr<FLensDataListItem>> & OutNodes)
```

[Разбор связанной реализации](symbols-0853.md#sym-852147)

Комментарий исходника

```
Used to get the children of a data entry item
```

<a id="sym-852182"></a>

## SLensDataViewer::OnDataEntrySelectionChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 60 · prototype

```
void SLensDataViewer::OnDataEntrySelectionChanged(TSharedPtr<FLensDataListItem> Node,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0853.md#sym-852148)

Комментарий исходника

```
Triggered when data entry selection has changed
```

<a id="sym-852183"></a>

## SLensDataViewer::PostUndo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 63 · prototype

```
void SLensDataViewer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0853.md#sym-852149)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-852184"></a>

## SLensDataViewer::PostRedo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 64 · prototype

```
void SLensDataViewer::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0853.md#sym-852150)

<a id="sym-852185"></a>

## SLensDataViewer::MakeLensDataWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 70 · prototype

```
TSharedRef<SWidget> SLensDataViewer::MakeLensDataWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852151)

Комментарий исходника

```
Makes the widget showing lens data and curve editor
```

<a id="sym-852186"></a>

## SLensDataViewer::MakeToolbarWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 73 · prototype

```
TSharedRef<SWidget> SLensDataViewer::MakeToolbarWidget(TSharedRef<SCameraCalibrationCurveEditorPanel> InEditorPanel)
```

[Разбор связанной реализации](symbols-0853.md#sym-852153)

Комментарий исходника

```
Makes the Toolbar with data manipulation buttons
```

<a id="sym-852187"></a>

## SLensDataViewer::MakeCurveEditorToolbarWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 76 · prototype

```
TSharedRef<SWidget> SLensDataViewer::MakeCurveEditorToolbarWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852155)

Комментарий исходника

```
Makes the toolbar for the curve editor, which sits on top of the curve editor
```

<a id="sym-852188"></a>

## SLensDataViewer::OnAddDataPointHandler

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 79 · prototype

```
void SLensDataViewer::OnAddDataPointHandler()
```

[Разбор связанной реализации](symbols-0853.md#sym-852160)

Комментарий исходника

```
Curve Editor add point delegate handler
```

<a id="sym-852189"></a>

## SLensDataViewer::OnClearLensFileClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 82 · prototype

```
FReply SLensDataViewer::OnClearLensFileClicked()
```

[Разбор связанной реализации](symbols-0853.md#sym-852161)

Комментарий исходника

```
Called when user clicks on Clear LensFile button
```

<a id="sym-852190"></a>

## SLensDataViewer::OnDataModeChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 85 · prototype

```
void SLensDataViewer::OnDataModeChanged()
```

[Разбор связанной реализации](symbols-0853.md#sym-852162)

Комментарий исходника

```
Called when DataMode is changed
```

<a id="sym-852191"></a>

## SLensDataViewer::Refresh

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 88 · prototype

```
void SLensDataViewer::Refresh()
```

[Разбор связанной реализации](symbols-0853.md#sym-852163)

Комментарий исходника

```
Refreshes the widget's trees
```

<a id="sym-852192"></a>

## SLensDataViewer::RefreshDataCategoriesTree

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 91 · prototype

```
void SLensDataViewer::RefreshDataCategoriesTree()
```

[Разбор связанной реализации](symbols-0853.md#sym-852164)

Комментарий исходника

```
Refreshes data categories tree
```

<a id="sym-852193"></a>

## SLensDataViewer::RefreshDataEntriesTree

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 94 · prototype

```
void SLensDataViewer::RefreshDataEntriesTree()
```

[Разбор связанной реализации](symbols-0853.md#sym-852165)

Комментарий исходника

```
Refreshes data entries tree
```

<a id="sym-852194"></a>

## SLensDataViewer::RefreshCurve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 97 · prototype

```
void SLensDataViewer::RefreshCurve() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852166)

Комментарий исходника

```
Refreshes curve editor
```

<a id="sym-852195"></a>

## SLensDataViewer::RefreshTimeSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 100 · prototype

```
void SLensDataViewer::RefreshTimeSlider() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852167)

Комментарий исходника

```
Refreshes time slider controller
```

<a id="sym-852196"></a>

## SLensDataViewer::OnLensDataPointAdded

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 103 · prototype

```
void SLensDataViewer::OnLensDataPointAdded()
```

[Разбор связанной реализации](symbols-0853.md#sym-852168)

Комментарий исходника

```
Callbacked when user clicks AddPoint from the dialog
```

<a id="sym-852197"></a>

## SLensDataViewer::OnDataPointChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 106 · prototype

```
void SLensDataViewer::OnDataPointChanged(ELensDataChangedReason ChangedReason,float InFocus,TOptional<float> InZoom)
```

[Разбор связанной реализации](symbols-0853.md#sym-852169)

Комментарий исходника

```
Callbacked when user changes anything about the data point that may require a refresh
```

<a id="sym-852198"></a>

## SLensDataViewer::OnDataTablePointsUpdated

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 109 · prototype

```
void SLensDataViewer::OnDataTablePointsUpdated(ELensDataCategory InCategory)
```

[Разбор связанной реализации](symbols-0853.md#sym-852170)

Комментарий исходника

```
Called when the data table points list of a data category was updated
```

<a id="sym-852199"></a>

## SLensDataViewer::UpdateDataSelection

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 112 · prototype

```
void SLensDataViewer::UpdateDataSelection(const TSharedPtr<FLensDataListItem> & PreviousSelection)
```

[Разбор связанной реализации](symbols-0853.md#sym-852171)

Комментарий исходника

```
Used to keep same selected data point when rebuilding tree
```

<a id="sym-852200"></a>

## SLensDataViewer::GetCurveAxisButtonVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDataViewer.h, строка 115 · prototype

```
EVisibility SLensDataViewer::GetCurveAxisButtonVisibility() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852172)

Комментарий исходника

```
Gets whether the axis selection buttons should be visible in the curve editor toolbar
```

<a id="sym-852201"></a>

## SCalibrationDatasetRow::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 19 · function

```
void SCalibrationDatasetRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView,TSharedPtr<FCalibrationRow> & InRowData)
```

AST · строки 19–28

```
21 Записывает в RowData значение InRowData
23 Объявляет — FSuperRowType::FArguments StyleArguments = FSuperRowType::FArguments() .Padding(1.0f) .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow"));
27 Вызывает SMultiColumnTableRow<TSharedPtr<FCalibrationRow>>::Construct(StyleArguments, OwnerTableView)
```

<a id="sym-852202"></a>

## SCalibrationDatasetRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 30 · function

```
TSharedRef<SWidget> SCalibrationDatasetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 30–88

```
32 Если (ColumnName == TEXT("Index"))
34   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [SNew(STextBlock).Text(FText::AsNumber(RowData->Index))]
40 Иначе
40   Если (ColumnName == TEXT("Image"))
43     Объявляет — const FImage& MediaImage = RowData->MediaImage;
45     Если ((MediaImage.SizeX < 1) || (MediaImage.SizeY < 1))
47       Объявляет — const FString Text = FString::Printf(TEXT("Image Unavailable"));
48       Возвращает SNew(STextBlock).Text(FText::FromString(Text))
51     Объявляет — constexpr int32 ResolutionDivider = 4;
52     Объявляет — const FIntPoint ThumbnailSize = FIntPoint(MediaImage.SizeX / ResolutionDivider, MediaImage.SizeY / ResolutionDivider);
54     Объявляет — FImage ThumbnailImage;
55     Вызывает FImageCore::ResizeTo(MediaImage, ThumbnailImage, ThumbnailSize.X, ThumbnailSize.Y, MediaImage.Format, MediaImage.GetGammaSpace())
57     Если (UTexture2D* Thumbnail = FImageUtils::CreateTexture2DFromImage(ThumbnailImage))
59       Возвращает SNew(SImageTexture, Thumbnail) .MinDesiredHeight(4 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) .MaxDesiredHeight(4 * FCameraCalibrationWidgetHelpers::DefaultRowHeight)
63     Иначе
65       Объявляет — const FString Text = FString::Printf(TEXT("Image Unavailable"));
66       Возвращает SNew(STextBlock).Text(FText::FromString(Text))
69   Иначе
69     Если (ColumnName == TEXT("ImagePoint"))
71       Объявляет — const FString Text = FString::Printf(TEXT("(%.2f, %.2f)"), RowData->ImagePoints.Points[0].X, RowData->ImagePoints.Points[0].Y);
75       Возвращает SNew(STextBlock).Text(FText::FromString(Text))
77     Иначе
77       Если (ColumnName == TEXT("ObjectPoint"))
79         Объявляет — const FString Text = FString::Printf(TEXT("(%.2f, %.2f, %.2f)"), RowData->ObjectPoints.Points[0].X, RowData->ObjectPoints.Points[0].Y, RowData->ObjectPoints.Points[0].Z);
84         Возвращает SNew(STextBlock).Text(FText::FromString(Text))
87 Возвращает SNullWidget::NullWidget
```

<a id="sym-852203"></a>

## FCaptureSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 90 · function

```
void FCaptureSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 90–121

```
92 Записывает в PropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FLensCaptureSettings, Calibrator))
94 Объявляет — IDetailPropertyRow* CalibratorRow = DetailBuilder.EditDefaultProperty(PropertyHandle);
95 Операция — CalibratorRow->CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SFilterableActorPicker) .OnSetObject(this, &FCaptureSettingsCustomization::OnCalibratorSelected) .OnShouldFilterAsset(this, &FCaptureSettingsCustomization::DoesAssetHaveCalibrationComponent) .ActorAssetData(this, &FCaptureSettingsCustomization::GetCalibratorAssetData) ]
108 Записывает в NextPointPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FLensCaptureSettings, NextPoint))
109 Объявляет — IDetailPropertyRow* NextPointRow = DetailBuilder.EditDefaultProperty(NextPointPropertyHandle);
110 Операция — NextPointRow->CustomWidget() .NameContent() [ NextPointPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextBlock) .Text(this, &FCaptureSettingsCustomization::GetNextPointName) .Font(DetailBuilder.GetDetailFont()) ]
```

<a id="sym-852204"></a>

## FCaptureSettingsCustomization::GetNextPointName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 123 · function

```
FText FCaptureSettingsCustomization::GetNextPointName() const
```

AST · строки 123–128

```
125 Объявляет — FText Name;
126 Вызывает NextPointPropertyHandle->GetValue(Name)
127 Возвращает Name
```

<a id="sym-852205"></a>

## FCaptureSettingsCustomization::OnCalibratorSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 130 · function

```
void FCaptureSettingsCustomization::OnCalibratorSelected(const FAssetData & AssetData)
```

AST · строки 130–136

```
132 Если (AssetData.IsValid())
134   Вызывает PropertyHandle->SetValue(AssetData)
```

<a id="sym-852206"></a>

## FCaptureSettingsCustomization::DoesAssetHaveCalibrationComponent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 138 · function

```
bool FCaptureSettingsCustomization::DoesAssetHaveCalibrationComponent(const FAssetData & AssetData) const
```

AST · строки 138–150

```
140 Если (const AActor* Actor = Cast<AActor>(AssetData.GetAsset()))
142   Объявляет — constexpr uint32 NumInlineAllocations = 32;
143   Объявляет — TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationPoints;
144   Вызывает Actor->GetComponents(CalibrationPoints)
146   Возвращает (CalibrationPoints.Num() > 0)
149 Возвращает false
```

<a id="sym-852207"></a>

## FCaptureSettingsCustomization::GetCalibratorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 152 · function

```
FAssetData FCaptureSettingsCustomization::GetCalibratorAssetData() const
```

AST · строки 152–157

```
154 Объявляет — FAssetData Tmp;
155 Вызывает PropertyHandle->GetValue(Tmp)
156 Возвращает Tmp
```

<a id="sym-852208"></a>

## SLensDistortionToolPanel::IsSolverSettingPropertyReadOnly

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 159 · function

```
bool SLensDistortionToolPanel::IsSolverSettingPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 159–166

```
161 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FLensSolverSettings, bSolveNodalOffset) && Tool.IsValid())
163   Возвращает !(Tool->CaptureSettings.bIsCalibratorTracked && Tool->CaptureSettings.bIsCameraTracked)
165 Возвращает false
```

<a id="sym-852209"></a>

## SLensDistortionToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 168 · function

```
void SLensDistortionToolPanel::Construct(const FArguments & InArgs,ULensDistortionTool * InTool,TWeakPtr<FCameraCalibrationStepsController> InStepsController)
```

AST · строки 168–260

```
170 Записывает в Tool значение InTool
171 Записывает в WeakStepsController значение InStepsController
173 Вызывает BuildProgressWindow()
175 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
177 Объявляет — FStructureDetailsViewArgs DefaultStructuDetailsViewArgs;
178 Объявляет — FDetailsViewArgs DefaultDetailsViewArgs;
179 Записывает в DefaultDetailsViewArgs.bAllowSearch значение false
181 Объявляет — TSharedRef<FStructOnScope> SolverSettingsStruct = MakeShared<FStructOnScope>(FLensSolverSettings::StaticStruct(), reinterpret_cast<uint8*>(&Tool->SolverSettings));
182 Объявляет — TSharedPtr<IStructureDetailsView> SolverSettingsDetailsView = PropertyEditor.CreateStructureDetailView(DefaultDetailsViewArgs, DefaultStructuDetailsViewArgs, SolverSettingsStruct);
183 Вызывает SolverSettingsDetailsView->GetDetailsView()->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SLensDistortionToolPanel::IsSolverSettingPropertyReadOnly))
185 Объявляет — TSharedRef<FStructOnScope> CaptureSettingsStruct = MakeShared<FStructOnScope>(FLensCaptureSettings::StaticStruct(), reinterpret_cast<uint8*>(&Tool->CaptureSettings));
187 Объявляет — TSharedPtr<IStructureDetailsView> CaptureSettingsDetailsView = PropertyEditor.CreateStructureDetailView(DefaultDetailsViewArgs, DefaultStructuDetailsViewArgs, TSharedPtr<FStructOnScope>());
188 Вызывает CaptureSettingsDetailsView->GetDetailsView()->OnFinishedChangingProperties().AddSP(this, &SLensDistortionToolPanel::OnCaptureSettingsChanged)
190 Вызывает CaptureSettingsDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyLayout(FLensCaptureSettings::StaticStruct(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FCaptureSettingsCustomization>(); }))
193 Вызывает CaptureSettingsDetailsView->SetStructureData(CaptureSettingsStruct)
195 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.25f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CaptureSettingsDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SolverSettingsDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ BuildDatasetListView() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 20) [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SLensDistortionToolPanel::OnClearCalibrationRowsClicked) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 20) [ SNew(SButton) .Text(LOCTEXT("ImportDataset", "Import Dataset")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SLensDistortionToolPanel::OnImportDatasetClicked) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 20) [ SNew(SButton) .Text(LOCTEXT("CalibrateLens", "Calibrate Lens")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SLensDistortionToolPanel::OnCalibrateClicked) ] ] ]
```

<a id="sym-852210"></a>

## SLensDistortionToolPanel::Construct::__anon3a4f6f0d0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 191 · function

```
SLensDistortionToolPanel::Construct::__anon3a4f6f0d0102()
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает MakeShared<FCaptureSettingsCustomization>()
```

<a id="sym-852211"></a>

## SLensDistortionToolPanel::OpenProgressWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 262 · function

```
void SLensDistortionToolPanel::OpenProgressWindow()
```

AST · строки 262–269

```
264 Вызывает ProgressTextWidget->SetText(LOCTEXT("CalibrationProgressText", "Calibrating..."))
267 Вызывает OkayButton->SetEnabled(false)
268 Вызывает ProgressWindow->ShowWindow()
```

<a id="sym-852212"></a>

## SLensDistortionToolPanel::MarkProgressFinished

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 271 · function

```
void SLensDistortionToolPanel::MarkProgressFinished()
```

Передаёт управление OkayButton->SetEnabled с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает OkayButton->SetEnabled(true)
```

<a id="sym-852213"></a>

## SLensDistortionToolPanel::UpdateProgressText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 276 · function

```
void SLensDistortionToolPanel::UpdateProgressText(const FText & ProgressText)
```

Передаёт управление ProgressTextWidget->SetText с аргументами ProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает ProgressTextWidget->SetText(ProgressText)
```

<a id="sym-852214"></a>

## SLensDistortionToolPanel::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 281 · function

```
void SLensDistortionToolPanel::Shutdown()
```

Передаёт управление ProgressWindow->HideWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает ProgressWindow->HideWindow()
```

<a id="sym-852215"></a>

## SLensDistortionToolPanel::OnCaptureSettingsChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 286 · function

```
void SLensDistortionToolPanel::OnCaptureSettingsChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 286–310

```
288 Если (!Tool.IsValid())
290   Завершает вызов без значения
293 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
295 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensCaptureSettings, bShowOverlay))
297   Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin())
299     Вызывает StepsController->SetOverlayEnabled(Tool->CaptureSettings.bShowOverlay)
302 Иначе
302   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensCaptureSettings, Calibrator))
304     Вызывает Tool->SetCalibrator(Tool->CaptureSettings.Calibrator.Get())
306   Иначе
306     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensCaptureSettings, CalibrationPattern))
308       Вызывает RefreshListView()
```

<a id="sym-852216"></a>

## SLensDistortionToolPanel::OnClearCalibrationRowsClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 312 · function

```
FReply SLensDistortionToolPanel::OnClearCalibrationRowsClicked()
```

AST · строки 312–319

```
314 Если (Tool.IsValid())
316   Вызывает Tool->ClearCalibrationRows()
318 Возвращает FReply::Handled()
```

<a id="sym-852217"></a>

## SLensDistortionToolPanel::OnImportDatasetClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 321 · function

```
FReply SLensDistortionToolPanel::OnImportDatasetClicked()
```

AST · строки 321–328

```
323 Если (Tool.IsValid())
325   Вызывает Tool->ImportCalibrationDataset()
327 Возвращает FReply::Handled()
```

<a id="sym-852218"></a>

## SLensDistortionToolPanel::OnCalibrateClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 330 · function

```
FReply SLensDistortionToolPanel::OnCalibrateClicked()
```

AST · строки 330–337

```
332 Если (Tool.IsValid())
334   Вызывает Tool->CalibrateLens()
336 Возвращает FReply::Handled()
```

<a id="sym-852219"></a>

## SLensDistortionToolPanel::BuildDatasetListView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 339 · function

```
TSharedRef<SWidget> SLensDistortionToolPanel::BuildDatasetListView()
```

AST · строки 339–375

```
341 Если (!Tool.IsValid())
343   Возвращает SNullWidget::NullWidget
346 Объявляет — TArray<FName> HiddenColumns = { "ImagePoint", "ObjectPoint" };
348 Записывает в DatasetListHeader значение SNew(SHeaderRow) .HiddenColumnsList(HiddenColumns) + SHeaderRow::Column("Index") .DefaultLabel(LOCTEXT("IndexHeaderLabel", "Index")) .FillWidth(0.2f) + SHeaderRow::Column("Image") .DefaultLabel(LOCTEXT("ImageHeaderLabel", "Image")) .FillWidth(0.8f) + SHeaderRow::Column("ImagePoint") .DefaultLabel(LOCTEXT("ImagePointHeaderLabel", "Pixel Location")) .FillWidth(0.4f) + SHeaderRow::Column("ObjectPoint") .DefaultLabel(LOCTEXT("ObjectPointHeaderLabel", "World Position")) .FillWidth(0.4f)
367 Записывает в DatasetListView значение SNew(SListView<TSharedPtr<FCalibrationRow>>) .ListItemsSource(&Tool->Dataset.CalibrationRows) .SelectionMode(ESelectionMode::Multi) .HeaderRow(DatasetListHeader.ToSharedRef()) .OnGenerateRow(this, &SLensDistortionToolPanel::OnGenerateDatasetRow) .OnKeyDownHandler(this, &SLensDistortionToolPanel::OnDatasetRowKeyPressed)
374 Возвращает DatasetListView.ToSharedRef()
```

<a id="sym-852220"></a>

## SLensDistortionToolPanel::OnGenerateDatasetRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 377 · function

```
TSharedRef<ITableRow> SLensDistortionToolPanel::OnGenerateDatasetRow(TSharedPtr<FCalibrationRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SCalibrationDatasetRow, OwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает SNew(SCalibrationDatasetRow, OwnerTable, InItem)
```

<a id="sym-852221"></a>

## SLensDistortionToolPanel::OnDatasetRowKeyPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 382 · function

```
FReply SLensDistortionToolPanel::OnDatasetRowKeyPressed(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

AST · строки 382–420

```
384 Если (!Tool.IsValid())
386   Возвращает FReply::Unhandled()
389 Если ((KeyEvent.GetKey() == EKeys::A) && KeyEvent.GetModifierKeys().IsControlDown())
392   Вызывает DatasetListView->SetItemSelection(Tool->Dataset.CalibrationRows, true)
393   Возвращает FReply::Handled()
395 Иначе
395   Если (KeyEvent.GetKey() == EKeys::Escape)
398     Вызывает DatasetListView->ClearSelection()
399     Возвращает FReply::Handled()
401   Иначе
401     Если (KeyEvent.GetKey() == EKeys::Delete)
404       Объявляет — const TArray<TSharedPtr<FCalibrationRow>> SelectedItems = DatasetListView->GetSelectedItems();
406       Перебор — for (const TSharedPtr<FCalibrationRow>& SelectedItem : SelectedItems)
408         Вызывает Tool->Dataset.CalibrationRows.Remove(SelectedItem)
409         Вызывает Tool->DeleteExportedRow(SelectedItem->Index)
412       Вызывает RefreshListView()
414       Вызывает Tool->RefreshCoverage()
416       Возвращает FReply::Handled()
419 Возвращает FReply::Unhandled()
```

<a id="sym-852222"></a>

## SLensDistortionToolPanel::RefreshListView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 422 · function

```
void SLensDistortionToolPanel::RefreshListView()
```

AST · строки 422–432

```
424 Если (DatasetListView)
426   Вызывает DatasetListHeader->SetShowGeneratedColumn("Image", (Tool->CaptureSettings.CalibrationPattern != ECalibrationPattern::Points))
427   Вызывает DatasetListHeader->SetShowGeneratedColumn("ImagePoint", (Tool->CaptureSettings.CalibrationPattern == ECalibrationPattern::Points))
428   Вызывает DatasetListHeader->SetShowGeneratedColumn("ObjectPoint", (Tool->CaptureSettings.CalibrationPattern == ECalibrationPattern::Points))
430   Вызывает DatasetListView->RequestListRefresh()
```

<a id="sym-852223"></a>

## SLensDistortionToolPanel::BuildProgressWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 434 · function

```
void SLensDistortionToolPanel::BuildProgressWindow()
```

AST · строки 434–492

```
436 Записывает в ProgressWindow значение SNew(SWindow) .Title(LOCTEXT("ProgressWindowTitle", "Distortion Calibration Progress")) .SizingRule(ESizingRule::Autosized) .IsTopmostWindow(true) .HasCloseButton(false) .SupportsMaximize(false) .SupportsMinimize(true)
444 Записывает в ProgressTextWidget значение SNew(STextBlock).Text(FText::GetEmpty())
446 Записывает в OkayButton значение SNew(SButton) .IsEnabled(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("OkText", "Ok")) .OnClicked(this, &SLensDistortionToolPanel::OnOkPressed)
453 Объявляет — TSharedRef<SWidget> WindowContent = SNew(SVerticalBox) // Text widget to display the current progress of the calibration + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ ProgressTextWidget.ToSharedRef() ] // Ok and Cancel buttons + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ OkayButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelText", "Cancel")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SLensDistortionToolPanel::OnCancelPressed) ] ];
487 Вызывает ProgressWindow->SetContent(WindowContent)
490 Вызывает FSlateApplication::Get().AddWindow(ProgressWindow.ToSharedRef())
491 Вызывает ProgressWindow->HideWindow()
```

<a id="sym-852224"></a>

## SLensDistortionToolPanel::OnCancelPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 494 · function

```
FReply SLensDistortionToolPanel::OnCancelPressed()
```

AST · строки 494–506

```
496 Если (Tool.IsValid())
498   Вызывает Tool->CancelCalibration()
499   Записывает в Tool->CalibrationTask значение {}
502 Вызывает ProgressWindow->HideWindow()
503 Вызывает SetEnabled(true)
505 Возвращает FReply::Handled()
```

<a id="sym-852225"></a>

## SLensDistortionToolPanel::OnOkPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.cpp, строка 508 · function

```
FReply SLensDistortionToolPanel::OnOkPressed()
```

AST · строки 508–519

```
510 Если (Tool.IsValid())
512   Вызывает Tool->SaveCalibrationResult()
515 Вызывает ProgressWindow->HideWindow()
516 Вызывает SetEnabled(true)
518 Возвращает FReply::Handled()
```

<a id="sym-852226"></a>

## FCaptureSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 24 · prototype

```
void FCaptureSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0853.md#sym-852203)

<a id="sym-852227"></a>

## FCaptureSettingsCustomization::GetNextPointName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 30 · prototype

```
FText FCaptureSettingsCustomization::GetNextPointName() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852204)

<a id="sym-852228"></a>

## FCaptureSettingsCustomization::OnCalibratorSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 32 · prototype

```
void FCaptureSettingsCustomization::OnCalibratorSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0853.md#sym-852205)

<a id="sym-852229"></a>

## FCaptureSettingsCustomization::DoesAssetHaveCalibrationComponent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 34 · prototype

```
bool FCaptureSettingsCustomization::DoesAssetHaveCalibrationComponent(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852206)

<a id="sym-852230"></a>

## FCaptureSettingsCustomization::GetCalibratorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 36 · prototype

```
FAssetData FCaptureSettingsCustomization::GetCalibratorAssetData() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852207)

<a id="sym-852231"></a>

## SCalibrationDatasetRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 43 · function

```
SCalibrationDatasetRow::SLATE_BEGIN_ARGS(SCalibrationDatasetRow)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-852232"></a>

## SCalibrationDatasetRow::SLATE_END_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 44 · prototype

```
SCalibrationDatasetRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-852233"></a>

## SCalibrationDatasetRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 48 · prototype

```
TSharedRef<SWidget> SCalibrationDatasetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0853.md#sym-852202)

<a id="sym-852234"></a>

## SLensDistortionToolPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 57 · function

```
SLensDistortionToolPanel::SLATE_BEGIN_ARGS(SLensDistortionToolPanel)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-852235"></a>

## SLensDistortionToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 61 · prototype

```
void SLensDistortionToolPanel::Construct(const FArguments & InArgs,ULensDistortionTool * InTool,TWeakPtr<FCameraCalibrationStepsController> InStepsController)
```

[Разбор связанной реализации](symbols-0853.md#sym-852209)

<a id="sym-852236"></a>

## SLensDistortionToolPanel::RefreshListView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 64 · prototype

```
void SLensDistortionToolPanel::RefreshListView()
```

[Разбор связанной реализации](symbols-0853.md#sym-852222)

Комментарий исходника

```
Refresh the dataset list view
```

<a id="sym-852237"></a>

## SLensDistortionToolPanel::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 67 · prototype

```
void SLensDistortionToolPanel::Shutdown()
```

[Разбор связанной реализации](symbols-0853.md#sym-852214)

Комментарий исходника

```
Hides the modal progress window before the rest of the UI is destroyed
```

<a id="sym-852238"></a>

## SLensDistortionToolPanel::OpenProgressWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 70 · prototype

```
void SLensDistortionToolPanel::OpenProgressWindow()
```

[Разбор связанной реализации](symbols-0853.md#sym-852211)

Комментарий исходника

```
Shows the modal progress window
```

<a id="sym-852239"></a>

## SLensDistortionToolPanel::MarkProgressFinished

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 73 · prototype

```
void SLensDistortionToolPanel::MarkProgressFinished()
```

[Разбор связанной реализации](symbols-0853.md#sym-852212)

Комментарий исходника

```
Enables the OkayButton in the progress window
```

<a id="sym-852240"></a>

## SLensDistortionToolPanel::UpdateProgressText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 75 · prototype

```
void SLensDistortionToolPanel::UpdateProgressText(const FText & ProgressText)
```

[Разбор связанной реализации](symbols-0853.md#sym-852213)

<a id="sym-852241"></a>

## SLensDistortionToolPanel::OnCaptureSettingsChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 79 · prototype

```
void SLensDistortionToolPanel::OnCaptureSettingsChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852215)

Комментарий исходника

```
Callback to handle changes to the customized capture settings
```

<a id="sym-852242"></a>

## SLensDistortionToolPanel::IsSolverSettingPropertyReadOnly

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 80 · prototype

```
bool SLensDistortionToolPanel::IsSolverSettingPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852208)

<a id="sym-852243"></a>

## SLensDistortionToolPanel::BuildDatasetListView

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 82 · prototype

```
TSharedRef<SWidget> SLensDistortionToolPanel::BuildDatasetListView()
```

[Разбор связанной реализации](symbols-0853.md#sym-852219)

<a id="sym-852244"></a>

## SLensDistortionToolPanel::OnGenerateDatasetRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 83 · prototype

```
TSharedRef<ITableRow> SLensDistortionToolPanel::OnGenerateDatasetRow(TSharedPtr<FCalibrationRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0853.md#sym-852220)

<a id="sym-852245"></a>

## SLensDistortionToolPanel::OnDatasetRowKeyPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 84 · prototype

```
FReply SLensDistortionToolPanel::OnDatasetRowKeyPressed(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852221)

<a id="sym-852246"></a>

## SLensDistortionToolPanel::OnClearCalibrationRowsClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 86 · prototype

```
FReply SLensDistortionToolPanel::OnClearCalibrationRowsClicked()
```

[Разбор связанной реализации](symbols-0853.md#sym-852216)

<a id="sym-852247"></a>

## SLensDistortionToolPanel::OnImportDatasetClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 87 · prototype

```
FReply SLensDistortionToolPanel::OnImportDatasetClicked()
```

[Разбор связанной реализации](symbols-0853.md#sym-852217)

<a id="sym-852248"></a>

## SLensDistortionToolPanel::OnCalibrateClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 88 · prototype

```
FReply SLensDistortionToolPanel::OnCalibrateClicked()
```

[Разбор связанной реализации](symbols-0853.md#sym-852218)

<a id="sym-852249"></a>

## SLensDistortionToolPanel::BuildProgressWindow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 90 · prototype

```
void SLensDistortionToolPanel::BuildProgressWindow()
```

[Разбор связанной реализации](symbols-0853.md#sym-852223)

<a id="sym-852250"></a>

## SLensDistortionToolPanel::OnOkPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 91 · prototype

```
FReply SLensDistortionToolPanel::OnOkPressed()
```

[Разбор связанной реализации](symbols-0853.md#sym-852225)

<a id="sym-852251"></a>

## SLensDistortionToolPanel::OnCancelPressed

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensDistortionToolPanel.h, строка 92 · prototype

```
FReply SLensDistortionToolPanel::OnCancelPressed()
```

[Разбор связанной реализации](symbols-0853.md#sym-852224)

<a id="sym-852252"></a>

## SLensEvaluation::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 20 · function

```
void SLensEvaluation::Construct(const FArguments & InArgs,TWeakPtr<FCameraCalibrationStepsController> StepsController,ULensFile * InLensFile)
```

AST · строки 20–87

```
22 Записывает в LensFile значение TStrongObjectPtr<ULensFile>(InLensFile)
24 Записывает в WeakStepsController значение StepsController
26 Если (InLensFile)
28   Вызывает MakeDistortionWidget(InLensFile->LensInfo.LensModel)
29   Вызывает InLensFile->OnLensFileModelChanged().AddSP(this, &SLensEvaluation::MakeDistortionWidget)
32 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SHorizontalBox) //Tracking section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ MakeTrackingWidget() ] //Raw Input FIZ section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ MakeRawInputFIZWidget() ] //Evaluated FIZ section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ MakeEvaluatedFIZWidget() ] //Distortion section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ DistortionWidget.ToSharedRef() ] //Image Center section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ MakeIntrinsicsWidget() ] //Nodal offset section + SHorizontalBox::Slot() .Padding(5.0f, 5.0f) .FillWidth(0.2f) [ MakeNodalOffsetWidget() ] ] ] ]
```

<a id="sym-852253"></a>

## SLensEvaluation::~SLensEvaluation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 89 · function

```
SLensEvaluation::~SLensEvaluation()
```

AST · строки 89–95

```
91 Если (ULensFile* LensFilePtr = LensFile.Get())
93   Вызывает LensFilePtr->OnLensFileModelChanged().RemoveAll(this)
```

<a id="sym-852254"></a>

## SLensEvaluation::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 97 · function

```
void SLensEvaluation::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 97–104

```
100 Вызывает CacheLensFileEvaluationInputs()
101 Вызывает CacheLensFileData()
103 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-852255"></a>

## SLensEvaluation::CacheLensFileEvaluationInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 106 · function

```
void SLensEvaluation::CacheLensFileEvaluationInputs()
```

AST · строки 106–143

```
109 Вызывает CachedFIZData.RawFocus.Reset()
110 Вызывает CachedFIZData.RawIris.Reset()
111 Вызывает CachedFIZData.RawZoom.Reset()
112 Вызывает CachedFIZData.EvaluatedFocus.Reset()
113 Вызывает CachedFIZData.EvaluatedIris.Reset()
114 Вызывает CachedFIZData.EvaluatedZoom.Reset()
116 Если (TSharedPtr<FCameraCalibrationStepsController> StepsController = WeakStepsController.Pin())
118   Объявляет — const FLensFileEvaluationInputs EvalInputs = StepsController->GetLensFileEvaluationInputs();
119   Если (!EvalInputs.bIsValid)
121     Завершает вызов без значения
124   Записывает в CachedFIZData.RawFocus значение EvalInputs.Focus
125   Если (LensFile->HasFocusEncoderMapping())
127     Записывает в CachedFIZData.EvaluatedFocus значение LensFile->EvaluateNormalizedFocus(EvalInputs.Focus)
130   Записывает в CachedFIZData.RawIris значение EvalInputs.Iris
131   Если (LensFile->HasIrisEncoderMapping())
133     Записывает в CachedFIZData.EvaluatedIris значение LensFile->EvaluateNormalizedIris(EvalInputs.Iris)
136   Записывает в CachedFIZData.RawZoom значение EvalInputs.Zoom
137   Объявляет — FFocalLengthInfo FocalLength;
138   Если (LensFile->EvaluateFocalLength(EvalInputs.Focus, EvalInputs.Zoom, FocalLength))
140     Записывает в CachedFIZData.EvaluatedZoom значение FocalLength.FxFy.X * LensFile->LensInfo.SensorDimensions.X * LensFile->LensInfo.SqueezeFactor
```

<a id="sym-852256"></a>

## SLensEvaluation::CacheLensFileData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 145 · function

```
void SLensEvaluation::CacheLensFileData()
```

AST · строки 145–156

```
149 Объявляет — const float Focus = CachedFIZData.RawFocus.IsSet() ? CachedFIZData.RawFocus.GetValue() : 0.0f;
150 Объявляет — const float Zoom = CachedFIZData.RawZoom.IsSet() ? CachedFIZData.RawZoom.GetValue() : 0.0f;
151 Записывает в bCouldEvaluateDistortion значение LensFile->EvaluateDistortionParameters(Focus, Zoom, CachedDistortionInfo)
152 Записывает в bCouldEvaluateFocalLength значение LensFile->EvaluateFocalLength(Focus, Zoom, CachedFocalLengthInfo)
153 Записывает в bCouldEvaluateImageCenter значение LensFile->EvaluateImageCenterParameters(Focus, Zoom, CachedImageCenter)
154 Записывает в bCouldEvaluateNodalOffset значение LensFile->EvaluateNodalPointOffset(Focus, Zoom, CachedNodalOffset)
```

<a id="sym-852257"></a>

## SLensEvaluation::MakeTrackingWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 158 · function

```
TSharedRef<SWidget> SLensEvaluation::MakeTrackingWidget()
```

AST · строки 158–198

```
160 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SGridPanel) .FillColumn(0, 1.0f) + SGridPanel::Slot(0, 0) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("TrackedCameraLabelSection", "Tracked Camera")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Text(this, &SLensEvaluation::GetTrackedCameraLabel) .ColorAndOpacity(this, &SLensEvaluation::GetTrackedCameraLabelColor) .AutoWrapText(true) ] + SGridPanel::Slot(0, 2) .Padding(0.0f, 15.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("LensComponentLabelSection", "Lens Component")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SGridPanel::Slot(0, 3) [ SNew(STextBlock) .Text(this, &SLensEvaluation::GetLensComponentLabel) .ColorAndOpacity(this, &SLensEvaluation::GetLensComponentLabelColor) .AutoWrapText(true) ] ]
```

<a id="sym-852258"></a>

## SLensEvaluation::GetTrackedCameraLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 200 · function

```
FText SLensEvaluation::GetTrackedCameraLabel() const
```

AST · строки 200–210

```
202 Если (WeakStepsController.IsValid())
204   Если (ACameraActor* SelectedCamera = WeakStepsController.Pin()->GetCamera())
206     Возвращает FText::FromString(SelectedCamera->GetActorLabel())
209 Возвращает LOCTEXT("NoTrackedCameraPresent", "No camera is selected. Select a CameraActor in the Calibration Steps tab.")
```

<a id="sym-852259"></a>

## SLensEvaluation::GetTrackedCameraLabelColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 212 · function

```
FSlateColor SLensEvaluation::GetTrackedCameraLabelColor() const
```

AST · строки 212–222

```
214 Если (WeakStepsController.IsValid())
216   Если (ACameraActor* SelectedCamera = WeakStepsController.Pin()->GetCamera())
218     Возвращает FLinearColor::White
221 Возвращает FLinearColor::Yellow
```

<a id="sym-852260"></a>

## SLensEvaluation::GetLensComponentLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 225 · function

```
FText SLensEvaluation::GetLensComponentLabel() const
```

AST · строки 225–235

```
227 Если (WeakStepsController.IsValid())
229   Если (ULensComponent* LensComponent = WeakStepsController.Pin()->FindLensComponent())
231     Возвращает FText::FromName(LensComponent->GetFName())
234 Возвращает LOCTEXT("NoLensComponent", "The tracked camera does not have a Lens Component, or the LensFile assigned in that Lens Component does not match this one.")
```

<a id="sym-852261"></a>

## SLensEvaluation::GetLensComponentLabelColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 237 · function

```
FSlateColor SLensEvaluation::GetLensComponentLabelColor() const
```

AST · строки 237–247

```
239 Если (WeakStepsController.IsValid())
241   Если (ULensComponent* LensComponent = WeakStepsController.Pin()->FindLensComponent())
243     Возвращает FLinearColor::White
246 Возвращает FLinearColor::Yellow
```

<a id="sym-852262"></a>

## SLensEvaluation::MakeRawInputFIZWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 249 · function

```
TSharedRef<SWidget> SLensEvaluation::MakeRawInputFIZWidget() const
```

AST · строки 249–350

```
251 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("FIZ Section", "Raw FIZ Input")) .ToolTipText(LOCTEXT("FIZSectionTooltip", "The raw values for Focus/Iris/Zoom (FIZ) used to evaluate the lens file")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SGridPanel) .FillColumn(0, 0.2f) .FillColumn(1, 0.8f) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("FocusLabel", "Focus")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Text(LOCTEXT("IrisLabel", "Iris")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(0, 2) [ SNew(STextBlock) .Text(LOCTEXT("ZoomLabel", "Zoom")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (CachedFIZData.RawFocus.IsSet()) { return FText::AsNumber(CachedFIZData.RawFocus.GetValue()); } return LOCTEXT("NoRawFocus", "No Focus Input"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.RawFocus.IsSet()) { return FSlateColor(FLinearColor::White); } return FSlateColor(FLinearColor::Yellow); })) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (CachedFIZData.RawIris.IsSet()) { return FText::AsNumber(CachedFIZData.RawIris.GetValue()); } return LOCTEXT("NoRawIris", "No Iris Input"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.RawIris.IsSet()) { return FSlateColor(FLinearColor::White); } return FSlateColor(FLinearColor::Yellow); })) ] + SGridPanel::Slot(1, 2) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (CachedFIZData.RawZoom.IsSet()) { return FText::AsNumber(CachedFIZData.RawZoom.GetValue()); } return LOCTEXT("NoRawZoom", "No Zoom Input"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.RawZoom.IsSet()) { return FSlateColor(FLinearColor::White); } return FSlateColor(FLinearColor::Yellow); })) ] ]
```

<a id="sym-852263"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 293 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680102
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [this]
294 Если (CachedFIZData.RawFocus.IsSet())
296   Возвращает FText::AsNumber(CachedFIZData.RawFocus.GetValue())
298 Возвращает LOCTEXT("NoRawFocus", "No Focus Input")
```

<a id="sym-852264"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 301 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680202
```

Лямбда AST · строки 301–307

```
300 Захват лямбды — [this]
302 Если (CachedFIZData.RawFocus.IsSet())
304   Возвращает FSlateColor(FLinearColor::White)
306 Возвращает FSlateColor(FLinearColor::Yellow)
```

<a id="sym-852265"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 313 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680302
```

Лямбда AST · строки 313–319

```
312 Захват лямбды — [this]
314 Если (CachedFIZData.RawIris.IsSet())
316   Возвращает FText::AsNumber(CachedFIZData.RawIris.GetValue())
318 Возвращает LOCTEXT("NoRawIris", "No Iris Input")
```

<a id="sym-852266"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 321 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680402
```

Лямбда AST · строки 321–327

```
320 Захват лямбды — [this]
322 Если (CachedFIZData.RawIris.IsSet())
324   Возвращает FSlateColor(FLinearColor::White)
326 Возвращает FSlateColor(FLinearColor::Yellow)
```

<a id="sym-852267"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 333 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680502
```

Лямбда AST · строки 333–339

```
332 Захват лямбды — [this]
334 Если (CachedFIZData.RawZoom.IsSet())
336   Возвращает FText::AsNumber(CachedFIZData.RawZoom.GetValue())
338 Возвращает LOCTEXT("NoRawZoom", "No Zoom Input")
```

<a id="sym-852268"></a>

## SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 341 · function

```
SLensEvaluation::MakeRawInputFIZWidget::__anonf10244680602
```

Лямбда AST · строки 341–347

```
340 Захват лямбды — [this]
342 Если (CachedFIZData.RawZoom.IsSet())
344   Возвращает FSlateColor(FLinearColor::White)
346 Возвращает FSlateColor(FLinearColor::Yellow)
```

<a id="sym-852269"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 352 · function

```
TSharedRef<SWidget> SLensEvaluation::MakeEvaluatedFIZWidget() const
```

AST · строки 352–509

```
354 Объявляет — FNumberFormattingOptions FloatOptions;
355 Записывает в FloatOptions.MinimumFractionalDigits значение 3
356 Записывает в FloatOptions.MaximumFractionalDigits значение 3
358 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("EvaluatedFIZSection", "Evaluated Camera Settings")) .ToolTipText(LOCTEXT("EvaluatedFIZSectionTooltip", "Camera settings that were evaluated from the lens file using the raw input FIZ data")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .MinDesiredWidth(100.0f) .Text(LOCTEXT("FocusDistanceLabel", "Focus Distance")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .MinDesiredWidth(100.0f) .Text(LOCTEXT("ApertureLabel", "Aperture")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(0, 2) [ SNew(STextBlock) .MinDesiredWidth(100.0f) .Text(LOCTEXT("FocalLengthLabel", "Focal Length")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(0, 3) [ SNew(STextBlock) .MinDesiredWidth(100.0f) .Text(LOCTEXT("FOVLabel", "Horizontal FOV")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, FloatOptions] { if (CachedFIZData.EvaluatedFocus.IsSet()) { const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedFocus.GetValue(), &FloatOptions); return FText::Format(LOCTEXT("PhysicalUnitsFocusValue", "{0} cm"), ValueText); } else if (!LensFile->HasSamples(ELensDataCategory::Focus)) { return LOCTEXT("NoFocusCurve", "No Focus Curve"); } return LOCTEXT("UndefinedValue", "N/A"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.EvaluatedFocus.IsSet()) { return FSlateColor(FLinearColor::White); } else if (!LensFile->HasSamples(ELensDataCategory::Focus)) { return FSlateColor(FLinearColor::Yellow); } return FSlateColor(FLinearColor::White); })) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (CachedFIZData.EvaluatedIris.IsSet()) { FNumberFormattingOptions IrisOptions; IrisOptions.MinimumFractionalDigits = 1; IrisOptions.MaximumFractionalDigits = 1; const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedIris.GetValue(), &IrisOptions); return FText::Format(LOCTEXT("PhysicalUnitsIrisValue", "{0} F-Stop"), ValueText); } else if (!LensFile->HasSamples(ELensDataCategory::Iris)) { return LOCTEXT("NoIrisCurve", "No Iris Curve"); } return LOCTEXT("UndefinedValue", "N/A"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.EvaluatedIris.IsSet()) { return FSlateColor(FLinearColor::White); } else if (!LensFile->HasSamples(ELensDataCategory::Iris)) { return FSlateColor(FLinearColor::Yellow); } return FSlateColor(FLinearColor::White); })) ] + SGridPanel::Slot(1, 2) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, FloatOptions] { if (CachedFIZData.EvaluatedZoom.IsSet()) { const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedZoom.GetValue(), &FloatOptions); return FText::Format(LOCTEXT("PhysicalUnitsZoomValue", "{0} mm"), ValueText); } else if (!LensFile->HasSamples(ELensDataCategory::Zoom)) { return LOCTEXT("NoZoomCurve", "No Focal Length Curve"); } return LOCTEXT("UndefinedValue", "N/A"); })) .ColorAndOpacity(MakeAttributeLambda([this] { if (CachedFIZData.EvaluatedZoom.IsSet()) { return FSlateColor(FLinearColor::White); } else if (!LensFile->HasSamples(ELensDataCategory::Zoom)) { return FSlateColor(FLinearColor::Yellow); } return FSlateColor(FLinearColor::White); })) ] + SGridPanel::Slot(1, 3) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, FloatOptions] { if (CachedFIZData.EvaluatedZoom.IsSet()) { const float DesqueezedSensorWidth = LensFile->LensInfo.SensorDimensions.X * LensFile->LensInfo.SqueezeFactor; const float FOV = FMath::RadiansToDegrees(2.f * FMath::Atan(DesqueezedSensorWidth / (2.f * CachedFIZData.EvaluatedZoom.GetValue()))); const FText ValueText = FText::AsNumber(FOV, &FloatOptions); return FText::Format(LOCTEXT("PhysicalUnitsFOVValue", "{0} deg"), ValueText); } return LOCTEXT("UndefinedValue", "N/A"); })) ] ]
```

<a id="sym-852270"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 407 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680702
```

Лямбда AST · строки 407–418

```
406 Захват лямбды — [this, FloatOptions]
408 Если (CachedFIZData.EvaluatedFocus.IsSet())
410   Объявляет — const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedFocus.GetValue(), &FloatOptions);
411   Возвращает FText::Format(LOCTEXT("PhysicalUnitsFocusValue", "{0} cm"), ValueText)
413 Иначе
413   Если (!LensFile->HasSamples(ELensDataCategory::Focus))
415     Возвращает LOCTEXT("NoFocusCurve", "No Focus Curve")
417 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852271"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 420 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680802
```

Лямбда AST · строки 420–430

```
419 Захват лямбды — [this]
421 Если (CachedFIZData.EvaluatedFocus.IsSet())
423   Возвращает FSlateColor(FLinearColor::White)
425 Иначе
425   Если (!LensFile->HasSamples(ELensDataCategory::Focus))
427     Возвращает FSlateColor(FLinearColor::Yellow)
429 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-852272"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 436 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680902
```

Лямбда AST · строки 436–450

```
435 Захват лямбды — [this]
437 Если (CachedFIZData.EvaluatedIris.IsSet())
439   Объявляет — FNumberFormattingOptions IrisOptions;
440   Записывает в IrisOptions.MinimumFractionalDigits значение 1
441   Записывает в IrisOptions.MaximumFractionalDigits значение 1
442   Объявляет — const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedIris.GetValue(), &IrisOptions);
443   Возвращает FText::Format(LOCTEXT("PhysicalUnitsIrisValue", "{0} F-Stop"), ValueText)
445 Иначе
445   Если (!LensFile->HasSamples(ELensDataCategory::Iris))
447     Возвращает LOCTEXT("NoIrisCurve", "No Iris Curve")
449 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852273"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 452 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680a02
```

Лямбда AST · строки 452–462

```
451 Захват лямбды — [this]
453 Если (CachedFIZData.EvaluatedIris.IsSet())
455   Возвращает FSlateColor(FLinearColor::White)
457 Иначе
457   Если (!LensFile->HasSamples(ELensDataCategory::Iris))
459     Возвращает FSlateColor(FLinearColor::Yellow)
461 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-852274"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 468 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680b02
```

Лямбда AST · строки 468–479

```
467 Захват лямбды — [this, FloatOptions]
469 Если (CachedFIZData.EvaluatedZoom.IsSet())
471   Объявляет — const FText ValueText = FText::AsNumber(CachedFIZData.EvaluatedZoom.GetValue(), &FloatOptions);
472   Возвращает FText::Format(LOCTEXT("PhysicalUnitsZoomValue", "{0} mm"), ValueText)
474 Иначе
474   Если (!LensFile->HasSamples(ELensDataCategory::Zoom))
476     Возвращает LOCTEXT("NoZoomCurve", "No Focal Length Curve")
478 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852275"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 481 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680c02
```

Лямбда AST · строки 481–491

```
480 Захват лямбды — [this]
482 Если (CachedFIZData.EvaluatedZoom.IsSet())
484   Возвращает FSlateColor(FLinearColor::White)
486 Иначе
486   Если (!LensFile->HasSamples(ELensDataCategory::Zoom))
488     Возвращает FSlateColor(FLinearColor::Yellow)
490 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-852276"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 497 · function

```
SLensEvaluation::MakeEvaluatedFIZWidget::__anonf10244680d02
```

Лямбда AST · строки 497–506

```
496 Захват лямбды — [this, FloatOptions]
498 Если (CachedFIZData.EvaluatedZoom.IsSet())
500   Объявляет — const float DesqueezedSensorWidth = LensFile->LensInfo.SensorDimensions.X * LensFile->LensInfo.SqueezeFactor;
501   Объявляет — const float FOV = FMath::RadiansToDegrees(2.f * FMath::Atan(DesqueezedSensorWidth / (2.f * CachedFIZData.EvaluatedZoom.GetValue())));
502   Объявляет — const FText ValueText = FText::AsNumber(FOV, &FloatOptions);
503   Возвращает FText::Format(LOCTEXT("PhysicalUnitsFOVValue", "{0} deg"), ValueText)
505 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852277"></a>

## SLensEvaluation::MakeDistortionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 511 · function

```
void SLensEvaluation::MakeDistortionWidget(const TSubclassOf<ULensModel> & LensModel)
```

AST · строки 511–597

```
513 Если (!DistortionWidget)
515   Записывает в DistortionWidget значение SNew(SVerticalBox)
518 Вызывает DistortionWidget->ClearChildren()
521 Объявляет — TArray<FText> Parameters;
522 Если (LensFile->LensInfo.LensModel)
524   Записывает в Parameters значение LensFile->LensInfo.LensModel.GetDefaultObject()->GetParameterDisplayNames()
527 Объявляет — const TSharedRef<SWidget> Title = SNew(STextBlock) .Text(LOCTEXT("DistortionSection", "Distortion Parameters")) .ToolTipText(LOCTEXT("DistortionSectionTooltip", "Coefficients associated with the distortion equation of the selected lens model")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f));
533 Операция — DistortionWidget->AddSlot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ Title ]
543 Если (Parameters.Num() <= 0)
545   Операция — DistortionWidget->AddSlot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("NoParameters", "No parameters")) ]
555 Объявляет — TSharedRef<SGridPanel> ParameterGrid = SNew(SGridPanel);
557 Цикл — for (int32 Index = 0; Index < Parameters.Num(); ++Index)
559   Операция — ParameterGrid->AddSlot(0, Index) [ SNew(STextBlock) .MinDesiredWidth(35.0f) .Text(MakeAttributeLambda([Parameters, Index] { if (Parameters.IsValidIndex(Index)) { return Parameters[Index]; } else { return LOCTEXT("InvalidParam", "Invalid"); } })) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ]
577   Операция — ParameterGrid->AddSlot(1, Index) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, Index] { if (bCouldEvaluateDistortion && CachedDistortionInfo.Parameters.IsValidIndex(Index)) { return FText::AsNumber(CachedDistortionInfo.Parameters[Index]); } return LOCTEXT("UndefinedValue", "N/A"); })) ]
591 Операция — DistortionWidget->AddSlot() .AutoHeight() .HAlign(HAlign_Left) [ ParameterGrid ]
```

<a id="sym-852278"></a>

## SLensEvaluation::MakeDistortionWidget::__anonf10244680e02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 564 · function

```
SLensEvaluation::MakeDistortionWidget::__anonf10244680e02
```

Лямбда AST · строки 564–573

```
563 Захват лямбды — [Parameters, Index]
565 Если (Parameters.IsValidIndex(Index))
567   Возвращает Parameters[Index]
569 Иначе
571   Возвращает LOCTEXT("InvalidParam", "Invalid")
```

<a id="sym-852279"></a>

## SLensEvaluation::MakeDistortionWidget::__anonf10244680f02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 581 · function

```
SLensEvaluation::MakeDistortionWidget::__anonf10244680f02
```

Лямбда AST · строки 581–587

```
580 Захват лямбды — [this, Index]
582 Если (bCouldEvaluateDistortion && CachedDistortionInfo.Parameters.IsValidIndex(Index))
584   Возвращает FText::AsNumber(CachedDistortionInfo.Parameters[Index])
586 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852280"></a>

## SLensEvaluation::MakeIntrinsicsWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 599 · function

```
TSharedRef<SWidget> SLensEvaluation::MakeIntrinsicsWidget() const
```

AST · строки 599–669

```
601 Объявляет — FNumberFormattingOptions FloatOptions;
602 Записывает в FloatOptions.MinimumFractionalDigits значение 2
603 Записывает в FloatOptions.MaximumFractionalDigits значение 2
605 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("IntrinsicsSection", "Normalized Camera Intrinsics")) .ToolTipText(LOCTEXT("IntrinsicsSectionTooltip", "Normalized values from the camera intrinsic matrix")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("ImageCenterLabel", "Image Center")) .ToolTipText(LOCTEXT("ImageCenterTooltip", "Normalized Center in the range [0, 1], with (0, 0) representing the top left corner of the image")) .MinDesiredWidth(100.0f) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, FloatOptions] { if (bCouldEvaluateImageCenter) { const FText CxText = FText::AsNumber(CachedImageCenter.PrincipalPoint.X, &FloatOptions); const FText CyText = FText::AsNumber(CachedImageCenter.PrincipalPoint.Y, &FloatOptions); return FText::Format(LOCTEXT("PrincipalPointValue", "({0}, {1})"), CxText, CyText); } return LOCTEXT("UndefinedValue", "N/A"); })) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Text(LOCTEXT("FxFyLabel", "FxFy")) .ToolTipText(LOCTEXT("FxFyTooltip", "Normalized values representing the camera focal length divided by the sensor/image size. The ratio of Fx to Fy should roughly equal the camera's aspect ratio")) .MinDesiredWidth(100.0f) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Text(MakeAttributeLambda([this, FloatOptions] { if (bCouldEvaluateFocalLength) { const FText FxText = FText::AsNumber(CachedFocalLengthInfo.FxFy.X, &FloatOptions); const FText FyText = FText::AsNumber(CachedFocalLengthInfo.FxFy.Y, &FloatOptions); return FText::Format(LOCTEXT("FxFyValue", "({0}, {1})"), FxText, FyText); } return LOCTEXT("UndefinedValue", "N/A"); })) ] ]
```

<a id="sym-852281"></a>

## SLensEvaluation::MakeIntrinsicsWidget::__anonf10244681002

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 636 · function

```
SLensEvaluation::MakeIntrinsicsWidget::__anonf10244681002
```

Лямбда AST · строки 636–644

```
635 Захват лямбды — [this, FloatOptions]
637 Если (bCouldEvaluateImageCenter)
639   Объявляет — const FText CxText = FText::AsNumber(CachedImageCenter.PrincipalPoint.X, &FloatOptions);
640   Объявляет — const FText CyText = FText::AsNumber(CachedImageCenter.PrincipalPoint.Y, &FloatOptions);
641   Возвращает FText::Format(LOCTEXT("PrincipalPointValue", "({0}, {1})"), CxText, CyText)
643 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852282"></a>

## SLensEvaluation::MakeIntrinsicsWidget::__anonf10244681102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 658 · function

```
SLensEvaluation::MakeIntrinsicsWidget::__anonf10244681102
```

Лямбда AST · строки 658–666

```
657 Захват лямбды — [this, FloatOptions]
659 Если (bCouldEvaluateFocalLength)
661   Объявляет — const FText FxText = FText::AsNumber(CachedFocalLengthInfo.FxFy.X, &FloatOptions);
662   Объявляет — const FText FyText = FText::AsNumber(CachedFocalLengthInfo.FxFy.Y, &FloatOptions);
663   Возвращает FText::Format(LOCTEXT("FxFyValue", "({0}, {1})"), FxText, FyText)
665 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852283"></a>

## SLensEvaluation::MakeNodalOffsetWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 671 · function

```
TSharedRef<SWidget> SLensEvaluation::MakeNodalOffsetWidget() const
```

AST · строки 671–746

```
673 Объявляет — FNumberFormattingOptions FloatOptions;
674 Записывает в FloatOptions.MinimumFractionalDigits значение 2
675 Записывает в FloatOptions.MaximumFractionalDigits значение 2
677 Объявляет — const FRotator CachedRotationOffset = CachedNodalOffset.RotationOffset.Rotator();
679 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 5.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("NodalOffsetSection", "Nodal Point Offset")) .ToolTipText(LOCTEXT("NodalOffsetTooltip", "The offset required to go from the tracked camera transform to the nodal point of the physical lens")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("LocationOffsetLabel", "Location")) .MinDesiredWidth(75.0f) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .MinDesiredWidth(15.0f) .Text(MakeAttributeLambda([this, FloatOptions] { if (bCouldEvaluateNodalOffset) { const FText LocXText = FText::AsNumber(CachedNodalOffset.LocationOffset.X, &FloatOptions); const FText LocYText = FText::AsNumber(CachedNodalOffset.LocationOffset.Y, &FloatOptions); const FText LocZText = FText::AsNumber(CachedNodalOffset.LocationOffset.Z, &FloatOptions); return FText::Format(LOCTEXT("LocationOffsetValue", "({0}, {1}, {2})"), LocXText, LocYText, LocZText); } return LOCTEXT("UndefinedValue", "N/A"); })) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Text(LOCTEXT("RotationOffsetLabel", "Rotation")) .MinDesiredWidth(75.0f) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .MinDesiredWidth(15.0f) .Text(MakeAttributeLambda([this, FloatOptions] { if (bCouldEvaluateNodalOffset) { const FText RotXText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::X), &FloatOptions); const FText RotYText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::Y), &FloatOptions); const FText RotZText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::Z), &FloatOptions); return FText::Format(LOCTEXT("RotationOffsetValue", "({0}, {1}, {2})"), RotXText, RotYText, RotZText); } return LOCTEXT("UndefinedValue", "N/A"); })) ] ]
```

<a id="sym-852284"></a>

## SLensEvaluation::MakeNodalOffsetWidget::__anonf10244681202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 710 · function

```
SLensEvaluation::MakeNodalOffsetWidget::__anonf10244681202
```

Лямбда AST · строки 710–719

```
709 Захват лямбды — [this, FloatOptions]
711 Если (bCouldEvaluateNodalOffset)
713   Объявляет — const FText LocXText = FText::AsNumber(CachedNodalOffset.LocationOffset.X, &FloatOptions);
714   Объявляет — const FText LocYText = FText::AsNumber(CachedNodalOffset.LocationOffset.Y, &FloatOptions);
715   Объявляет — const FText LocZText = FText::AsNumber(CachedNodalOffset.LocationOffset.Z, &FloatOptions);
716   Возвращает FText::Format(LOCTEXT("LocationOffsetValue", "({0}, {1}, {2})"), LocXText, LocYText, LocZText)
718 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852285"></a>

## SLensEvaluation::MakeNodalOffsetWidget::__anonf10244681302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.cpp, строка 734 · function

```
SLensEvaluation::MakeNodalOffsetWidget::__anonf10244681302
```

Лямбда AST · строки 734–743

```
733 Захват лямбды — [this, FloatOptions]
735 Если (bCouldEvaluateNodalOffset)
737   Объявляет — const FText RotXText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::X), &FloatOptions);
738   Объявляет — const FText RotYText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::Y), &FloatOptions);
739   Объявляет — const FText RotZText = FText::AsNumber(CachedNodalOffset.RotationOffset.Rotator().GetComponentForAxis(EAxis::Z), &FloatOptions);
740   Возвращает FText::Format(LOCTEXT("RotationOffsetValue", "({0}, {1}, {2})"), RotXText, RotYText, RotZText)
742 Возвращает LOCTEXT("UndefinedValue", "N/A")
```

<a id="sym-852286"></a>

## SLensEvaluation::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 25 · function

```
SLensEvaluation::SLATE_BEGIN_ARGS(SLensEvaluation)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-852287"></a>

## SLensEvaluation::~SLensEvaluation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 29 · prototype

```
SLATE_END_ARGS () SLensEvaluation::~SLensEvaluation()
```

Реализация для этой записи пока не установлена.

<a id="sym-852288"></a>

## SLensEvaluation::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 31 · prototype

```
void SLensEvaluation::Construct(const FArguments & InArgs,TWeakPtr<FCameraCalibrationStepsController> StepsController,ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852252)

<a id="sym-852289"></a>

## SLensEvaluation::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 34 · prototype

```
void SLensEvaluation::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852254)

Комментарий исходника

```
~ Begin SCompoundWidget interface
```

<a id="sym-852290"></a>

## SLensEvaluation::GetLastEvaluatedData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 38 · function

```
FCachedFIZData SLensEvaluation::GetLastEvaluatedData() const
```

AST · строки 38–38

```
38 Возвращает CachedFIZData
```

<a id="sym-852291"></a>

## SLensEvaluation::CacheLensFileEvaluationInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 43 · prototype

```
void SLensEvaluation::CacheLensFileEvaluationInputs()
```

[Разбор связанной реализации](symbols-0853.md#sym-852255)

Комментарий исходника

```
Caches latest evaluation inputs and evaluates LensFile for FIZ
```

<a id="sym-852292"></a>

## SLensEvaluation::CacheLensFileData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 46 · prototype

```
void SLensEvaluation::CacheLensFileData()
```

[Разбор связанной реализации](symbols-0853.md#sym-852256)

Комментарий исходника

```
Evaluates LensFile using tracking data
```

<a id="sym-852293"></a>

## SLensEvaluation::GetTrackedCameraLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 49 · prototype

```
FText SLensEvaluation::GetTrackedCameraLabel() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852258)

Комментарий исходника

```
Get the name of the selected camera actor
```

<a id="sym-852294"></a>

## SLensEvaluation::GetTrackedCameraLabelColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 52 · prototype

```
FSlateColor SLensEvaluation::GetTrackedCameraLabelColor() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852259)

Комментарий исходника

```
Get the text color for the tracked camera text
```

<a id="sym-852295"></a>

## SLensEvaluation::GetLensComponentLabel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 55 · prototype

```
FText SLensEvaluation::GetLensComponentLabel() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852260)

Комментарий исходника

```
Get the name of the lens component driving the selected camera
```

<a id="sym-852296"></a>

## SLensEvaluation::GetLensComponentLabelColor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 58 · prototype

```
FSlateColor SLensEvaluation::GetLensComponentLabelColor() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852261)

Комментарий исходника

```
Get the text color for the lens component text
```

<a id="sym-852297"></a>

## SLensEvaluation::MakeTrackingWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 61 · prototype

```
TSharedRef<SWidget> SLensEvaluation::MakeTrackingWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852257)

Комментарий исходника

```
Make widget to display selected camera and lens component
```

<a id="sym-852298"></a>

## SLensEvaluation::MakeRawInputFIZWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 64 · prototype

```
TSharedRef<SWidget> SLensEvaluation::MakeRawInputFIZWidget() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852262)

Комментарий исходника

```
Make Raw FIZ widget
```

<a id="sym-852299"></a>

## SLensEvaluation::MakeEvaluatedFIZWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 67 · prototype

```
TSharedRef<SWidget> SLensEvaluation::MakeEvaluatedFIZWidget() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852269)

Комментарий исходника

```
Make Evaluated FIZ widget
```

<a id="sym-852300"></a>

## SLensEvaluation::MakeDistortionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 70 · prototype

```
void SLensEvaluation::MakeDistortionWidget(const TSubclassOf<ULensModel> & LensModel)
```

[Разбор связанной реализации](symbols-0853.md#sym-852277)

Комментарий исходника

```
Make widget showing distortion data evaluated from LensFile
```

<a id="sym-852301"></a>

## SLensEvaluation::MakeIntrinsicsWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 73 · prototype

```
TSharedRef<SWidget> SLensEvaluation::MakeIntrinsicsWidget() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852280)

Комментарий исходника

```
Make widget showing Intrinsic data evaluated from LensFile
```

<a id="sym-852302"></a>

## SLensEvaluation::MakeNodalOffsetWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensEvaluation.h, строка 76 · prototype

```
TSharedRef<SWidget> SLensEvaluation::MakeNodalOffsetWidget() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852283)

Комментарий исходника

```
Make widget showing NodalOffset data evaluated from LensFile
```

<a id="sym-852303"></a>

## SLensFilePanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensFilePanel.cpp, строка 13 · function

```
void SLensFilePanel::Construct(const FArguments & InArgs,ULensFile * InLensFile,const TSharedRef<FCameraCalibrationStepsController> & InCalibrationStepsController)
```

AST · строки 13–28

```
15 Записывает в LensFile значение TStrongObjectPtr<ULensFile>(InLensFile)
16 Записывает в CachedFIZ значение InArgs._CachedFIZData
18 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SLensDataViewer, InLensFile, InCalibrationStepsController) .CachedFIZData(InArgs._CachedFIZData) ] ]
```

<a id="sym-852304"></a>

## SLensFilePanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensFilePanel.h, строка 18 · function

```
SLensFilePanel::SLATE_BEGIN_ARGS(SLensFilePanel)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-852305"></a>

## SLensFilePanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SLensFilePanel.h, строка 26 · prototype

```
void SLensFilePanel::Construct(const FArguments & InArgs,ULensFile * InLensFile,const TSharedRef<FCameraCalibrationStepsController> & InCalibrationStepsController)
```

[Разбор связанной реализации](symbols-0853.md#sym-852303)

<a id="sym-852306"></a>

## SNodalOffsetToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 30 · function

```
void SNodalOffsetToolPanel::Construct(const FArguments & InArgs,UNodalOffsetTool * InNodalOffsetTool)
```

AST · строки 30–118

```
32 Записывает в NodalOffsetTool значение InNodalOffsetTool
35 Записывает в NodalOffsetUI значение SNew(SVerticalBox)
37 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Right toolbar .FillWidth(0.25f) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Algo picker .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("NodalOffsetAlgo", "Nodal Offset Algo"), BuildNodalOffsetAlgoPickerWidget())] + SVerticalBox::Slot() // Algo UI .AutoHeight() [ BuildNodalOffsetUIWrapper() ] + SVerticalBox::Slot() // Import dataset .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 20) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton).Text(LOCTEXT("ImportCalibrationDataset", "Import Nodal Offset Dataset")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() -> FReply { if (UNodalOffsetTool* Tool = NodalOffsetTool.Get()) { Tool->ImportCalibrationDataset(); // After importing, the tool may have switched the active algo, so redraw the UI accordingly UCameraNodalOffsetAlgo* Algo = Tool->GetNodalOffsetAlgo(); NodalOffsetUI->ClearChildren(); NodalOffsetUI->AddSlot()[Algo->BuildUI()]; for (const TSharedPtr<FString>& AlgoString : CurrentAlgos) { if (AlgoString->Equals(Algo->FriendlyName().ToString())) { AlgosComboBox->SetSelectedItem(AlgoString); break; } } } return FReply::Handled(); }) .Visibility_Lambda([]() -> EVisibility { if (GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled()) { return EVisibility::Visible; } return EVisibility::Collapsed; }) ] ] + SVerticalBox::Slot() // Save Offset .AutoHeight() .Padding(0, 20) [ SNew(SButton).Text(LOCTEXT("AddToNodalOffsetLUT", "Add To Nodal Offset Calibration")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([WeakTool = NodalOffsetTool]() -> FReply { if (UNodalOffsetTool* Tool = WeakTool.Get()) { Tool->OnSaveCurrentNodalOffset(); } return FReply::Handled(); }) ] ] ]
```

<a id="sym-852307"></a>

## SNodalOffsetToolPanel::Construct::__anond6b7dc610102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 68 · function

```
FReply SNodalOffsetToolPanel::Construct::__anond6b7dc610102()
```

Лямбда AST · строки 68–88

```
67 Захват лямбды — [this]
69 Если (UNodalOffsetTool* Tool = NodalOffsetTool.Get())
71   Вызывает Tool->ImportCalibrationDataset()
74   Объявляет — UCameraNodalOffsetAlgo* Algo = Tool->GetNodalOffsetAlgo();
75   Вызывает NodalOffsetUI->ClearChildren()
76   Операция — NodalOffsetUI->AddSlot()[Algo->BuildUI()]
78   Перебор — for (const TSharedPtr<FString>& AlgoString : CurrentAlgos)
80     Если (AlgoString->Equals(Algo->FriendlyName().ToString()))
82       Вызывает AlgosComboBox->SetSelectedItem(AlgoString)
83       Выходит из ближайшего цикла или switch — break;
87 Возвращает FReply::Handled()
```

<a id="sym-852308"></a>

## SNodalOffsetToolPanel::Construct::__anond6b7dc610202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 90 · function

```
EVisibility SNodalOffsetToolPanel::Construct::__anond6b7dc610202()
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — []
91 Если (GetDefault<UCameraCalibrationSettings>()->IsCalibrationDatasetImportExportEnabled())
93   Возвращает EVisibility::Visible
95 Возвращает EVisibility::Collapsed
```

<a id="sym-852309"></a>

## SNodalOffsetToolPanel::Construct::__anond6b7dc610302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 108 · function

```
FReply SNodalOffsetToolPanel::Construct::__anond6b7dc610302()
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [WeakTool = NodalOffsetTool]
109 Если (UNodalOffsetTool* Tool = WeakTool.Get())
111   Вызывает Tool->OnSaveCurrentNodalOffset()
113 Возвращает FReply::Handled()
```

<a id="sym-852310"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetUIWrapper

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 120 · function

```
TSharedRef<SWidget> SNodalOffsetToolPanel::BuildNodalOffsetUIWrapper()
```

AST · строки 120–127

```
122 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Algo's Widget .AutoHeight() [ NodalOffsetUI.ToSharedRef() ]
```

<a id="sym-852311"></a>

## SNodalOffsetToolPanel::UpdateNodalOffsetUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 129 · function

```
void SNodalOffsetToolPanel::UpdateNodalOffsetUI()
```

AST · строки 129–162

```
131 Вызывает check(AlgosComboBox.IsValid())
134 Объявляет — const UCameraNodalOffsetAlgo* OldAlgo = NodalOffsetTool->GetNodalOffsetAlgo();
137 Объявляет — const FName AlgoName(*AlgosComboBox->GetSelectedItem());
138 Вызывает NodalOffsetTool->SetNodalOffsetAlgo(AlgoName)
141 Объявляет — UCameraNodalOffsetAlgo* Algo = NodalOffsetTool->GetNodalOffsetAlgo();
144 Если (!Algo)
146   Вызывает UpdateAlgosOptions()
147   Завершает вызов без значения
151 Если (Algo == OldAlgo)
153   Завершает вызов без значения
157 Вызывает check(NodalOffsetUI.IsValid())
158 Вызывает NodalOffsetUI->ClearChildren()
161 Операция — NodalOffsetUI->AddSlot() [Algo->BuildUI()]
```

<a id="sym-852312"></a>

## SNodalOffsetToolPanel::UpdateAlgosOptions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 164 · function

```
void SNodalOffsetToolPanel::UpdateAlgosOptions()
```

AST · строки 164–180

```
166 Вызывает CurrentAlgos.Empty()
170 Объявляет — UCameraCalibrationSubsystem* Subsystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
171 Вызывает check(Subsystem)
173 Перебор — for (FName& Name : Subsystem->GetCameraNodalOffsetAlgos())
175   Вызывает CurrentAlgos.Add(MakeShared<FString>(Name.ToString()))
179 Вызывает AlgosComboBox->RefreshOptions()
```

<a id="sym-852313"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 182 · function

```
TSharedRef<SWidget> SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget()
```

AST · строки 182–274

```
186 Записывает в AlgosComboBox значение SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&CurrentAlgos) .OnSelectionChanged_Lambda([&](TSharedPtr<FString> NewValue, ESelectInfo::Type Type) -> void { // Replace the custom algo widget UpdateNodalOffsetUI(); }) .OnGenerateWidget_Lambda([&](TSharedPtr<FString> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::FromString(*InOption)); }) .InitiallySelectedItem(nullptr) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { if (AlgosComboBox.IsValid() && AlgosComboBox->GetSelectedItem().IsValid()) { return FText::FromString(*AlgosComboBox->GetSelectedItem()); } return LOCTEXT("InvalidComboOption", "Invalid"); }) ]
212 Вызывает UpdateAlgosOptions()
215 Если (CurrentAlgos.Num())
217   Вызывает AlgosComboBox->SetSelectedItem(CurrentAlgos[0])
219 Иначе
221   Вызывает AlgosComboBox->SetSelectedItem(nullptr)
224 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() // algo picker [ AlgosComboBox.ToSharedRef() ] + SHorizontalBox::Slot() // Help button .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ShowHelp_Tip", "Help about this algo")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked_Lambda([&]() -> FReply { if (!NodalOffsetTool.IsValid()) { return FReply::Handled(); } UCameraNodalOffsetAlgo* Algo = NodalOffsetTool->GetNodalOffsetAlgo(); if (!Algo) { return FReply::Handled(); } TSharedRef<SCustomDialog> AlgoHelpWindow = SNew(SCustomDialog) .Title(FText::FromName(NodalOffsetTool->FriendlyName())) .Content() [ Algo->BuildHelpWidget() ] .Buttons({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")) }); AlgoHelpWindow->Show(); return FReply::Handled(); }) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.12")) .Text(FEditorFontGlyphs::Info_Circle) .ColorAndOpacity(FLinearColor::White) ] ]
```

<a id="sym-852314"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 189 · function

```
void SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610402(TSharedPtr<FString> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [&]
191 Вызывает UpdateNodalOffsetUI()
```

<a id="sym-852315"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 194 · function

```
TSharedRef<SWidget> SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610502(TSharedPtr<FString> InOption)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [&]
195 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption))
```

<a id="sym-852316"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 201 · function

```
FText SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610602()
```

Лямбда AST · строки 201–208

```
200 Захват лямбды — [&]
202 Если (AlgosComboBox.IsValid() && AlgosComboBox->GetSelectedItem().IsValid())
204   Возвращает FText::FromString(*AlgosComboBox->GetSelectedItem())
207 Возвращает LOCTEXT("InvalidComboOption", "Invalid")
```

<a id="sym-852317"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.cpp, строка 240 · function

```
FReply SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget::__anond6b7dc610702()
```

Лямбда AST · строки 240–265

```
239 Захват лямбды — [&]
241 Если (!NodalOffsetTool.IsValid())
243   Возвращает FReply::Handled()
246 Объявляет — UCameraNodalOffsetAlgo* Algo = NodalOffsetTool->GetNodalOffsetAlgo();
248 Если (!Algo)
250   Возвращает FReply::Handled()
253 Объявляет — TSharedRef<SCustomDialog> AlgoHelpWindow = SNew(SCustomDialog) .Title(FText::FromName(NodalOffsetTool->FriendlyName())) .Content() [ Algo->BuildHelpWidget() ] .Buttons({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")) });
262 Вызывает AlgoHelpWindow->Show()
264 Возвращает FReply::Handled()
```

<a id="sym-852318"></a>

## SNodalOffsetToolPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 25 · function

```
SNodalOffsetToolPanel::SLATE_BEGIN_ARGS(SNodalOffsetToolPanel)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-852319"></a>

## SNodalOffsetToolPanel::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 29 · prototype

```
void SNodalOffsetToolPanel::Construct(const FArguments & InArgs,UNodalOffsetTool * InNodalOffsetTool)
```

[Разбор связанной реализации](symbols-0853.md#sym-852306)

<a id="sym-852320"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetUIWrapper

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 34 · prototype

```
TSharedRef<SWidget> SNodalOffsetToolPanel::BuildNodalOffsetUIWrapper()
```

[Разбор связанной реализации](symbols-0853.md#sym-852310)

Комментарий исходника

```
Builds the wrapper for the currently selected nodal offset UI
```

<a id="sym-852321"></a>

## SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> SNodalOffsetToolPanel::BuildNodalOffsetAlgoPickerWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852313)

Комментарий исходника

```
Builds the UI for the nodal offset algorithm picker
```

<a id="sym-852322"></a>

## SNodalOffsetToolPanel::UpdateNodalOffsetUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 40 · prototype

```
void SNodalOffsetToolPanel::UpdateNodalOffsetUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852311)

Комментарий исходника

```
Updates the UI so that it matches the selected nodal offset algorithm (if necessary)
```

<a id="sym-852323"></a>

## SNodalOffsetToolPanel::UpdateAlgosOptions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SNodalOffsetToolPanel.h, строка 43 · prototype

```
void SNodalOffsetToolPanel::UpdateAlgosOptions()
```

[Разбор связанной реализации](symbols-0853.md#sym-852312)

Комментарий исходника

```
Refreshes the list of available nodal offset algorithms shown in the AlgosComboBox
```

<a id="sym-852324"></a>

## SSimulcamViewport::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 8 · function

```
void SSimulcamViewport::Construct(const FArguments & InArgs)
```

AST · строки 8–27

```
10 Записывает в ViewActor значение InArgs._ViewActor
11 Записывает в FilmbackAspectRatio значение InArgs._FilmbackAspectRatio
12 Записывает в MediaOverlayTexture значение InArgs._MediaOverlayTexture
13 Записывает в MediaOverlayOpacity значение InArgs._MediaOverlayOpacity
14 Записывает в ToolOverlayMaterial значение InArgs._ToolOverlayMaterial
15 Записывает в UserOverlayMaterial значение InArgs._UserOverlayMaterial
16 Записывает в OverrideTexture значение TStrongObjectPtr<UTexture>(InArgs._OverrideTexture)
17 Записывает в OnSimulcamViewportClicked значение InArgs._OnSimulcamViewportClicked
18 Записывает в OnSimulcamViewportInputKey значение InArgs._OnSimulcamViewportInputKey
19 Записывает в OnSimulcamViewportMarqueeSelect значение InArgs._OnSimulcamViewportMarqueeSelect
21 Записывает в TextureViewport значение SNew(SSimulcamEditorViewport, SharedThis(this), InArgs._WithZoom.Get(), InArgs._WithPan.Get())
23 Операция — ChildSlot [ TextureViewport.ToSharedRef() ]
```

<a id="sym-852325"></a>

## SSimulcamViewport::GetCameraActor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 29 · function

```
ACameraActor * SSimulcamViewport::GetCameraActor() const
```

Возвращает результат ViewActor.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ViewActor.Get(nullptr)
```

<a id="sym-852326"></a>

## SSimulcamViewport::GetCameraFeedAspectRatio

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 34 · function

```
float SSimulcamViewport::GetCameraFeedAspectRatio() const
```

Возвращает результат FilmbackAspectRatio.Get с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FilmbackAspectRatio.Get(1.0f)
```

<a id="sym-852327"></a>

## SSimulcamViewport::GetMediaOverlayTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 39 · function

```
UTexture * SSimulcamViewport::GetMediaOverlayTexture() const
```

Возвращает результат MediaOverlayTexture.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MediaOverlayTexture.Get(nullptr)
```

<a id="sym-852328"></a>

## SSimulcamViewport::GetMediaOverlayOpacity

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 44 · function

```
float SSimulcamViewport::GetMediaOverlayOpacity() const
```

Возвращает результат MediaOverlayOpacity.Get с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает MediaOverlayOpacity.Get(1.0f)
```

<a id="sym-852329"></a>

## SSimulcamViewport::GetToolOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 49 · function

```
UMaterialInterface * SSimulcamViewport::GetToolOverlayMaterial() const
```

Возвращает результат ToolOverlayMaterial.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ToolOverlayMaterial.Get(nullptr)
```

<a id="sym-852330"></a>

## SSimulcamViewport::GetUserOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 54 · function

```
UMaterialInterface * SSimulcamViewport::GetUserOverlayMaterial() const
```

Возвращает результат UserOverlayMaterial.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает UserOverlayMaterial.Get(nullptr)
```

<a id="sym-852331"></a>

## SSimulcamViewport::GetOverrideTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 59 · function

```
UTexture * SSimulcamViewport::GetOverrideTexture() const
```

Возвращает результат OverrideTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает OverrideTexture.Get()
```

<a id="sym-852332"></a>

## SSimulcamViewport::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.cpp, строка 64 · function

```
bool SSimulcamViewport::OnViewportInputKey(const FKey & Key,const EInputEvent & Event)
```

AST · строки 64–71

```
66 Если (OnSimulcamViewportInputKey.IsBound())
68   Возвращает OnSimulcamViewportInputKey.Execute(Key, Event)
70 Возвращает false
```

<a id="sym-852333"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 22 · prototype

```
DECLARE_DELEGATE_TwoParams(FSimulcamViewportClickedEventHandler,const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FSimulcamViewportClickedEventHandler,const FGeometry & MyGeometry,const FPointerEvent & PointerEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-852334"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FSimulcamViewportInputKeyEventHandler,const FKey & Key,const EInputEvent & Event)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSimulcamViewportInputKeyEventHandler,const FKey & Key,const EInputEvent & Event). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-852335"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 28 · prototype

```
DECLARE_DELEGATE_TwoParams(FSimulcamViewportMarqueeSelectEventHandler,FVector2D StartPosition,FVector2D EndPosition)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FSimulcamViewportMarqueeSelectEventHandler,FVector2D StartPosition,FVector2D EndPosition). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-852336"></a>

## SSimulcamViewport::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 36 · function

```
SSimulcamViewport::SLATE_BEGIN_ARGS(SSimulcamViewport)
```

AST · строки 36–47

```
37 Инициализирует — : _ViewActor(nullptr), _FilmbackAspectRatio(1.0f), _MediaOverlayTexture(nullptr), _MediaOverlayOpacity(0.5f), _ToolOverlayMaterial(nullptr), _UserOverlayMaterial(nullptr), _OverrideTexture(nullptr), _WithZoom(true), _WithPan(true)
47 Пустое тело функции.
```

<a id="sym-852337"></a>

## SSimulcamViewport::SLATE_ATTRIBUTE

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 48 · prototype

```
SSimulcamViewport::SLATE_ATTRIBUTE(ACameraActor *,ViewActor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-852338"></a>

## SSimulcamViewport::GetCameraActor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 70 · prototype

```
ACameraActor * SSimulcamViewport::GetCameraActor() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852325)

Комментарий исходника

```
~ Begin FSimulcamViewportElementsProvider interface
```

<a id="sym-852339"></a>

## SSimulcamViewport::GetCameraFeedAspectRatio

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 71 · prototype

```
float SSimulcamViewport::GetCameraFeedAspectRatio() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852326)

<a id="sym-852340"></a>

## SSimulcamViewport::GetMediaOverlayTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 72 · prototype

```
UTexture * SSimulcamViewport::GetMediaOverlayTexture() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852327)

<a id="sym-852341"></a>

## SSimulcamViewport::GetMediaOverlayOpacity

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 73 · prototype

```
float SSimulcamViewport::GetMediaOverlayOpacity() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852328)

<a id="sym-852342"></a>

## SSimulcamViewport::GetToolOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 74 · prototype

```
UMaterialInterface * SSimulcamViewport::GetToolOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852329)

<a id="sym-852343"></a>

## SSimulcamViewport::GetUserOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 75 · prototype

```
UMaterialInterface * SSimulcamViewport::GetUserOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852330)

<a id="sym-852344"></a>

## SSimulcamViewport::GetOverrideTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 76 · prototype

```
UTexture * SSimulcamViewport::GetOverrideTexture() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852331)

<a id="sym-852345"></a>

## SSimulcamViewport::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 77 · function

```
void SSimulcamViewport::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

Передаёт управление OnSimulcamViewportClicked.ExecuteIfBound с аргументами MyGeometry, PointerEvent. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает OnSimulcamViewportClicked.ExecuteIfBound(MyGeometry, PointerEvent)
```

<a id="sym-852346"></a>

## SSimulcamViewport::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 78 · prototype

```
bool SSimulcamViewport::OnViewportInputKey(const FKey & InKey,const EInputEvent & InInputEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852332)

<a id="sym-852347"></a>

## SSimulcamViewport::OnMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/SSimulcamViewport.h, строка 79 · function

```
void SSimulcamViewport::OnMarqueeSelect(const FVector2D & InStartPosition,const FVector2D & InEndPosition)
```

Передаёт управление OnSimulcamViewportMarqueeSelect.ExecuteIfBound с аргументами InStartPosition, InEndPosition. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает OnSimulcamViewportMarqueeSelect.ExecuteIfBound(InStartPosition, InEndPosition)
```

<a id="sym-852348"></a>

## SSimulcamEditorViewport::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 17 · function

```
void SSimulcamEditorViewport::Construct(const FArguments & InArgs,const TSharedRef<SSimulcamViewport> & InSimulcamViewport,const bool bWithZoom,const bool bWithPan)
```

AST · строки 17–73

```
19 Записывает в bIsRenderingEnabled значение true
20 Записывает в SimulcamViewportWeakPtr значение InSimulcamViewport
22 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) // viewport canvas + SOverlay::Slot() [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) .EnableBlending(true) .ToolTip(SNew(SToolTip).Text(this, &SSimulcamEditorViewport::GetDisplayedResolution)) ] // tool bar + SOverlay::Slot() .Padding(2.0f) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SSimulcamEditorViewport::HandleZoomPercentageText) .Visibility(bWithZoom ? EVisibility::Visible : EVisibility::Hidden) ] ] ] ] ] ]
71 Записывает в ViewportClient значение MakeShared<FSimulcamEditorViewportClient>(InSimulcamViewport, bWithZoom, bWithPan)
72 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-852349"></a>

## SSimulcamEditorViewport::EnableRendering

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 75 · function

```
void SSimulcamEditorViewport::EnableRendering()
```

Выполняет присваивание bIsRenderingEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в bIsRenderingEnabled значение true
```

<a id="sym-852350"></a>

## SSimulcamEditorViewport::DisableRendering

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 80 · function

```
void SSimulcamEditorViewport::DisableRendering()
```

Выполняет присваивание bIsRenderingEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в bIsRenderingEnabled значение false
```

<a id="sym-852351"></a>

## SSimulcamEditorViewport::GetViewport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 85 · function

```
TSharedPtr<FSceneViewport> SSimulcamEditorViewport::GetViewport() const
```

AST · строки 85–88

```
87 Возвращает Viewport
```

<a id="sym-852352"></a>

## SSimulcamEditorViewport::GetViewportWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 90 · function

```
TSharedPtr<SViewport> SSimulcamEditorViewport::GetViewportWidget() const
```

AST · строки 90–93

```
92 Возвращает ViewportWidget
```

<a id="sym-852353"></a>

## SSimulcamEditorViewport::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 95 · function

```
void SSimulcamEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 95–101

```
97 Если (bIsRenderingEnabled)
99   Вызывает Viewport->Invalidate()
```

<a id="sym-852354"></a>

## SSimulcamEditorViewport::GetDisplayedResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 103 · function

```
FText SSimulcamEditorViewport::GetDisplayedResolution() const
```

Возвращает результат ViewportClient->GetDisplayedResolution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ViewportClient->GetDisplayedResolution()
```

<a id="sym-852355"></a>

## SSimulcamEditorViewport::HandleZoomPercentageText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.cpp, строка 108 · function

```
FText SSimulcamEditorViewport::HandleZoomPercentageText() const
```

AST · строки 108–132

```
110 Объявляет — UTexture* Texture = nullptr;
111 Если (SimulcamViewportWeakPtr.IsValid())
113   Записывает в Texture значение SimulcamViewportWeakPtr.Pin()->GetOverrideTexture()
115   Если (!Texture)
117     Записывает в Texture значение SimulcamViewportWeakPtr.Pin()->GetMediaOverlayTexture()
121 Если (Texture)
123   Объявляет — FText FormattedText = FText::FromString(TEXT("{0}: {1}"));
124   Объявляет — double DisplayedZoomLevel = ViewportClient->GetMediaOverlayScale();
126   Возвращает FText::Format(FormattedText, FText::FromName(Texture->GetFName()), FText::AsPercent(DisplayedZoomLevel))
128 Иначе
130   Возвращает LOCTEXT("InvalidTexture", "Invalid Texture")
```

<a id="sym-852356"></a>

## SSimulcamEditorViewport::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 19 · function

```
SSimulcamEditorViewport::SLATE_BEGIN_ARGS(SSimulcamEditorViewport)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-852357"></a>

## SSimulcamEditorViewport::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 28 · prototype

```
void SSimulcamEditorViewport::Construct(const FArguments & InArgs,const TSharedRef<SSimulcamViewport> & InSimulcamViewport,const bool bWithZoom,const bool bWithPan)
```

[Разбор связанной реализации](symbols-0853.md#sym-852348)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-852358"></a>

## SSimulcamEditorViewport::EnableRendering

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 31 · prototype

```
void SSimulcamEditorViewport::EnableRendering()
```

[Разбор связанной реализации](symbols-0853.md#sym-852349)

Комментарий исходника

```
Enable viewport rendering
```

<a id="sym-852359"></a>

## SSimulcamEditorViewport::DisableRendering

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 33 · prototype

```
void SSimulcamEditorViewport::DisableRendering()
```

[Разбор связанной реализации](symbols-0853.md#sym-852350)

Комментарий исходника

```
Disable viewport rendering
```

<a id="sym-852360"></a>

## SSimulcamEditorViewport::GetViewport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 36 · prototype

```
TSharedPtr<FSceneViewport> SSimulcamEditorViewport::GetViewport() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852351)

Комментарий исходника

```
Get the current SceneViewport
```

<a id="sym-852361"></a>

## SSimulcamEditorViewport::GetViewportWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 39 · prototype

```
TSharedPtr<SViewport> SSimulcamEditorViewport::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852352)

Комментарий исходника

```
Get The SViewport Widget using this editor
```

<a id="sym-852362"></a>

## SSimulcamEditorViewport::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 42 · prototype

```
void SSimulcamEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852353)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-852363"></a>

## SSimulcamEditorViewport::GetDisplayedResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 51 · prototype

```
FText SSimulcamEditorViewport::GetDisplayedResolution() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852354)

Комментарий исходника

```
Gets the displayed textures resolution as a string.

@return Texture resolution string.
```

<a id="sym-852364"></a>

## SSimulcamEditorViewport::HandleZoomPercentageText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SSimulcamEditorViewport.h, строка 56 · prototype

```
FText SSimulcamEditorViewport::HandleZoomPercentageText() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852355)

Комментарий исходника

```
Callback for getting the zoom percentage text.
```

<a id="sym-852365"></a>

## FSimulcamEditorViewportClient::FSimulcamEditorViewportClient

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 16 · function

```
FSimulcamEditorViewportClient::FSimulcamEditorViewportClient(TSharedPtr<FSimulcamViewportElementsProvider> InElementsProvider,const bool bInWithZoom,const bool bInWithPan)
```

AST · строки 16–34

```
17 Инициализирует — : FLevelEditorViewportClient(nullptr) , ElementsProvider(InElementsProvider) , bWithZoom(bInWithZoom) , bWithPan(bInWithPan)
22 Записывает в bIsRealtime значение true
24 Вызывает VisibilityDelegate.BindLambda([] {return true; })
26 Записывает в EngineShowFlags значение ESFIM_Game
27 Вызывает EngineShowFlags.SetFog(false)
29 Объявляет — FSoftObjectPath CropToViewRectMaterialPath("/CameraCalibration/Materials/M_CropToViewRect.M_CropToViewRect");
30 Если (UMaterialInterface* CropToViewRectMaterial = Cast<UMaterialInterface>(CropToViewRectMaterialPath.TryLoad()))
32   Записывает в CropToViewRectMaterialInstance значение TStrongObjectPtr<UMaterialInstanceDynamic>(UMaterialInstanceDynamic::Create(CropToViewRectMaterial, nullptr))
```

<a id="sym-852366"></a>

## FSimulcamEditorViewportClient::FSimulcamEditorViewportClient::__anonc99536db0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 24 · function

```
FSimulcamEditorViewportClient::FSimulcamEditorViewportClient::__anonc99536db0102
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает true
```

<a id="sym-852367"></a>

## FSimulcamEditorViewportClient::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 36 · function

```
void FSimulcamEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 36–50

```
38 Объявляет — ACameraActor* ViewActor = ElementsProvider.IsValid() ? ElementsProvider.Pin()->GetCameraActor() : nullptr;
39 Вызывает SetActorLock(ViewActor)
41 Вызывает FLevelEditorViewportClient::Tick(DeltaSeconds)
45 Объявляет — FPostProcessSettings CropToViewRectPPSettings;
46 Вызывает CropToViewRectPPSettings.AddBlendable(CropToViewRectMaterialInstance.Get(), 1.0f)
48 Вызывает ControllingActorExtraPostProcessBlends.Add(CropToViewRectPPSettings)
49 Вызывает ControllingActorExtraPostProcessBlendWeights.Add(1.0f)
```

<a id="sym-852368"></a>

## FSimulcamEditorViewportClient::Draw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 52 · function

```
void FSimulcamEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 52–72

```
54 Объявляет — UTexture* OverrideTexture = ElementsProvider.IsValid() ? ElementsProvider.Pin()->GetOverrideTexture() : nullptr;
55 Если (OverrideTexture && OverrideTexture->GetResource())
57   Записывает в ViewportSize значение FVector2D(InViewport->GetSizeXY())
59   Объявляет — const FVector2D TextureSize(OverrideTexture->GetSurfaceWidth(), OverrideTexture->GetSurfaceHeight());
60   Объявляет — const float RawZoom = GetCurrentZoom();
61   Объявляет — const float TextureScale = FMath::Min(ViewportSize.X / TextureSize.X, ViewportSize.Y / TextureSize.Y);
62   Объявляет — const FVector2D TextureOffset = 0.5 * (ViewportSize - TextureSize * TextureScale);
64   Объявляет — FCanvasTileItem TileItem(TextureOffset * RawZoom - ViewportSize * RawZoom * ViewRect.Min, OverrideTexture->GetResource(), TextureSize * TextureScale * RawZoom, FLinearColor::White);
65   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_Translucent
66   Вызывает Canvas->DrawItem(TileItem)
67   Завершает вызов без значения
70 Вызывает PreDraw(InViewport, Canvas)
71 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-852369"></a>

## FSimulcamEditorViewportClient::Draw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 74 · function

```
void FSimulcamEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FLevelEditorViewportClient::Draw с аргументами View, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FLevelEditorViewportClient::Draw(View, PDI)
```

<a id="sym-852370"></a>

## FSimulcamEditorViewportClient::DrawCanvas

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 79 · function

```
void FSimulcamEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 79–149

```
81 Объявляет — TSharedPtr<FSimulcamViewportElementsProvider> PinnedElementsProvider = ElementsProvider.Pin();
82 Если (!PinnedElementsProvider.IsValid())
84   Завершает вызов без значения
87 Объявляет — const FBox2D ConstrainedRect(FVector2D(View.UnscaledViewRect.Min), FVector2D(View.UnscaledViewRect.Max));
88 Объявляет — const float RawZoom = GetCurrentZoom();
90 Объявляет — UTexture* MediaOverlayTexture = PinnedElementsProvider->GetMediaOverlayTexture();
91 Если (MediaOverlayTexture && MediaOverlayTexture->GetResource())
93   Объявляет — const FLinearColor Color = FLinearColor::White * PinnedElementsProvider->GetMediaOverlayOpacity();
95   Записывает в MediaOverlayTexturePosition значение ConstrainedRect.Min * (1.0 - RawZoom) + MediaOverlayTextureOffset * RawZoom - ConstrainedRect.GetSize() * RawZoom * ViewRect.Min
97   Объявляет — FCanvasTileItem TileItem(MediaOverlayTexturePosition, MediaOverlayTexture->GetResource(), MediaOverlayTextureScaledSize * RawZoom, Color);
98   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_Translucent
99   Вызывает Canvas.DrawItem(TileItem)
102 Объявляет — UMaterialInterface* ToolOverlayMaterial = PinnedElementsProvider->GetToolOverlayMaterial();
103 Если (ToolOverlayMaterial && ToolOverlayMaterial->GetRenderProxy())
105   Объявляет — FCanvasTileItem TileItem(MediaOverlayTexturePosition, ToolOverlayMaterial->GetRenderProxy(), MediaOverlayTextureScaledSize * RawZoom);
106   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_Translucent
107   Вызывает Canvas.DrawItem(TileItem)
110 Объявляет — UMaterialInterface* UserOverlayMaterial = PinnedElementsProvider->GetUserOverlayMaterial();
111 Если (UserOverlayMaterial && UserOverlayMaterial->GetRenderProxy())
113   Объявляет — FCanvasTileItem TileItem(MediaOverlayTexturePosition, UserOverlayMaterial->GetRenderProxy(), MediaOverlayTextureScaledSize * RawZoom);
114   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_Translucent
115   Вызывает Canvas.DrawItem(TileItem)
119 Если (ConstrainedRect.Min.X > 0.0)
121   Объявляет — FCanvasTileItem LeftBar(FVector2D::ZeroVector, GBlackTexture, FVector2D(ConstrainedRect.Min.X, ViewportSize.Y), FLinearColor::White);
122   Вызывает Canvas.DrawItem(LeftBar)
125 Если (ConstrainedRect.Max.X < ViewportSize.X)
127   Объявляет — FCanvasTileItem RightBar(FVector2D(ConstrainedRect.Max.X, 0.0), GBlackTexture, FVector2D(ViewportSize.X - ConstrainedRect.Max.X, ViewportSize.Y), FLinearColor::White);
128   Вызывает Canvas.DrawItem(RightBar)
131 Если (ConstrainedRect.Min.Y > 0.0)
133   Объявляет — FCanvasTileItem TopBar(FVector2D::ZeroVector, GBlackTexture, FVector2D(ViewportSize.X, ConstrainedRect.Min.Y), FLinearColor::White);
134   Вызывает Canvas.DrawItem(TopBar)
137 Если (ConstrainedRect.Max.Y < ViewportSize.Y)
139   Объявляет — FCanvasTileItem BottomBar(FVector2D(0.0, ConstrainedRect.Max.Y), GBlackTexture, FVector2D(ViewportSize.X, ViewportSize.Y - ConstrainedRect.Max.Y), FLinearColor::White);
140   Вызывает Canvas.DrawItem(BottomBar)
144 Если (bIsMarqueeSelecting)
146   Объявляет — FCanvasBoxItem BoxItem(SelectionStartCanvas, SelectionBoxSize);
147   Вызывает Canvas.DrawItem(BoxItem)
```

<a id="sym-852371"></a>

## FSimulcamEditorViewportClient::MouseMove

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 151 · function

```
void FSimulcamEditorViewportClient::MouseMove(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 151–154

```
153 Записывает в MousePosition значение FIntPoint(X, Y)
```

<a id="sym-852372"></a>

## FSimulcamEditorViewportClient::InputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 156 · function

```
bool FSimulcamEditorViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 156–266

```
158 Объявляет — TSharedPtr<FSimulcamViewportElementsProvider> PinnedElementsProvider = ElementsProvider.Pin();
159 Если (!PinnedElementsProvider.IsValid())
161   Возвращает false
164 Если (InEventArgs.Event == IE_Pressed)
166   Объявляет — const bool bIsCtrlDown = FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys().IsControlDown();
167   Объявляет — const bool bIsAltDown = FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys().IsAltDown();
169   Объявляет — const FVector2D LocalMouse = FVector2D(InEventArgs.Viewport->GetMouseX(), InEventArgs.Viewport->GetMouseY());
170   Записывает в MousePosition.X значение FMath::Floor(LocalMouse.X)
171   Записывает в MousePosition.Y значение FMath::Floor(LocalMouse.Y)
173   Если (InEventArgs.Key == EKeys::LeftMouseButton || InEventArgs.Key == EKeys::MiddleMouseButton || InEventArgs.Key == EKeys::RightMouseButton)
176     Если (LocalMouse.ComponentwiseAllGreaterOrEqual(FVector2D(0, 0)) && LocalMouse.ComponentwiseAllLessThan(InEventArgs.Viewport->GetSizeXY()))
180       Объявляет — const FVector2D FakeMousePosition = GetMousePositionInMediaOverlaySpace();
181       Объявляет — const FIntPoint TextureSize = MediaOverlayTextureRawSize;
184       Если (FakeMousePosition.X >= 0 && FakeMousePosition.Y >= 0 && FakeMousePosition.X < TextureSize.X && FakeMousePosition.Y < TextureSize.Y)
186         Если (bIsCtrlDown && bIsAltDown && !bIsMarqueeSelecting)
189           Записывает в bIsMarqueeSelecting значение true
190           Записывает в SelectionStartCanvas значение LocalMouse
191           Записывает в SelectionStartTexture значение FakeMousePosition
192           Записывает в SelectionBoxSize значение FVector2D(0)
194         Иначе
197           Объявляет — const FGeometry FakeGeometry = FGeometry::MakeRoot(FVector2D(TextureSize), FSlateLayoutTransform());
198           Объявляет — FPointerEvent PointerEvent( FSlateApplicationBase::CursorPointerIndex, FakeMousePosition, FakeMousePosition, TSet<FKey>(), InEventArgs.Key, 0, FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys());
207           Вызывает PinnedElementsProvider->OnViewportClicked(FakeGeometry, PointerEvent)
213   Если (bWithZoom)
215     Если (InEventArgs.Key == EKeys::MouseScrollUp || (InEventArgs.Key == EKeys::Add && bIsCtrlDown))
217       Вызывает ChangeZoom(InEventArgs.Viewport, MousePosition, ZoomIncrement)
218       Возвращает true
221     Если (InEventArgs.Key == EKeys::MouseScrollDown || (InEventArgs.Key == EKeys::Subtract && bIsCtrlDown))
223       Вызывает ChangeZoom(InEventArgs.Viewport, MousePosition, -ZoomIncrement)
224       Возвращает true
227     Если ((InEventArgs.Key == EKeys::Zero || InEventArgs.Key == EKeys::NumPadZero) && bIsCtrlDown)
229       Вызывает ResetZoom()
230       Возвращает true
234   Возвращает PinnedElementsProvider->OnViewportInputKey(InEventArgs.Key, InEventArgs.Event)
236 Иначе
236   Если (InEventArgs.Event == IE_Released)
238     Если (bIsMarqueeSelecting)
241       Записывает в bIsMarqueeSelecting значение false
244       Объявляет — const double CurrentZoom = GetCurrentZoom() * MediaOverlayTextureScale;
245       Объявляет — FVector2D SelectionEndTexture = (SelectionStartTexture + (SelectionBoxSize / CurrentZoom));
248       Объявляет — const FIntPoint TextureSize = MediaOverlayTextureRawSize;
249       Записывает в SelectionEndTexture.X значение FMath::Clamp(SelectionEndTexture.X, 0, TextureSize.X)
250       Записывает в SelectionEndTexture.Y значение FMath::Clamp(SelectionEndTexture.Y, 0, TextureSize.Y)
252       Объявляет — const FVector2D TopLeftPoint = FIntPoint(FMath::Min(SelectionStartTexture.X, SelectionEndTexture.X), FMath::Min(SelectionStartTexture.Y, SelectionEndTexture.Y));
253       Объявляет — const FVector2D BottomRightPoint = FIntPoint(FMath::Max(SelectionStartTexture.X, SelectionEndTexture.X), FMath::Max(SelectionStartTexture.Y, SelectionEndTexture.Y));
255       Вызывает PinnedElementsProvider->OnMarqueeSelect(TopLeftPoint, BottomRightPoint)
258     Возвращает PinnedElementsProvider->OnViewportInputKey(InEventArgs.Key, InEventArgs.Event)
260   Иначе
260     Если (InEventArgs.Event == IE_Repeat)
262       Возвращает PinnedElementsProvider->OnViewportInputKey(InEventArgs.Key, InEventArgs.Event)
265 Возвращает false
```

<a id="sym-852373"></a>

## FSimulcamEditorViewportClient::GetCurrentZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 268 · function

```
float FSimulcamEditorViewportClient::GetCurrentZoom() const
```

AST · строки 268–271

```
270 Возвращает 1.0 / GetCurrentInvZoom()
```

<a id="sym-852374"></a>

## FSimulcamEditorViewportClient::GetCurrentInvZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 273 · function

```
float FSimulcamEditorViewportClient::GetCurrentInvZoom() const
```

AST · строки 273–276

```
275 Возвращает ViewRect.Max.X - ViewRect.Min.X
```

<a id="sym-852375"></a>

## FSimulcamEditorViewportClient::GetMediaOverlayScale

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 278 · function

```
float FSimulcamEditorViewportClient::GetMediaOverlayScale() const
```

AST · строки 278–281

```
280 Возвращает GetCurrentZoom() * MediaOverlayTextureScale
```

<a id="sym-852376"></a>

## FSimulcamEditorViewportClient::PreDraw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 285 · function

```
void FSimulcamEditorViewportClient::PreDraw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 285–410

```
287 Объявляет — TSharedPtr<FSimulcamViewportElementsProvider> PinnedElementsProvider = ElementsProvider.Pin();
288 Если (!PinnedElementsProvider.IsValid())
290   Завершает вызов без значения
293 Объявляет — bool bViewportSizeChanged = false;
294 Если (ViewportSize != InViewport->GetSizeXY())
296   Записывает в ViewportSize значение InViewport->GetSizeXY()
297   Записывает в bViewportSizeChanged значение true
300 Если (UTexture* MediaOverlayTexture = PinnedElementsProvider->GetMediaOverlayTexture())
302   Объявляет — const FIntPoint TextureSize = FIntPoint(MediaOverlayTexture->GetSurfaceWidth(), MediaOverlayTexture->GetSurfaceHeight());
303   Объявляет — bool bOverlayTextureSizeChanged = false;
304   Если (TextureSize != MediaOverlayTextureRawSize)
306     Записывает в MediaOverlayTextureRawSize значение TextureSize
307     Записывает в bOverlayTextureSizeChanged значение true
310   Если (bViewportSizeChanged || bOverlayTextureSizeChanged)
312     Записывает в MediaOverlayTextureScale значение FMath::Min(SAFE_DIVIDE(ViewportSize.X, MediaOverlayTextureRawSize.X, 1.0f), SAFE_DIVIDE(ViewportSize.Y, MediaOverlayTextureRawSize.Y, 1.0f))
313     Записывает в MediaOverlayTextureScaledSize значение FVector2D(MediaOverlayTextureRawSize) * MediaOverlayTextureScale
314     Записывает в MediaOverlayTextureOffset значение 0.5 * (ViewportSize - MediaOverlayTextureScaledSize)
316     Вызывает ResetZoom()
319 Иначе
321   Записывает в MediaOverlayTextureRawSize значение FIntPoint::ZeroValue
322   Записывает в MediaOverlayTextureScale значение 1.0f
323   Записывает в MediaOverlayTextureScaledSize значение FVector2D::ZeroVector
324   Записывает в MediaOverlayTextureOffset значение FVector2D::ZeroVector
327 Объявляет — const float ViewportAspectRatio = SAFE_DIVIDE(ViewportSize.X, ViewportSize.Y, 1.0f);
328 Объявляет — const float CGAspectRatio = bUseControllingActorViewInfo ? ControllingActorViewInfo.AspectRatio : ViewportAspectRatio;
329 Объявляет — const float FilmbackAspectRatio = PinnedElementsProvider->GetCameraFeedAspectRatio();
330 Объявляет — const float MediaOverlayAspectRatio = SAFE_DIVIDE(MediaOverlayTextureScaledSize.X, MediaOverlayTextureScaledSize.Y, 1.0f);
333 Записывает в CGViewportSize значение CGAspectRatio > MediaOverlayAspectRatio ? FVector2D(MediaOverlayTextureScaledSize.X, SAFE_DIVIDE(MediaOverlayTextureScaledSize.X, CGAspectRatio, 0.0f)) : FVector2D(MediaOverlayTextureScaledSize.Y * CGAspectRatio, MediaOverlayTextureScaledSize.Y)
339 Если (ViewportAspectRatio > CGAspectRatio)
341   Записывает в CGViewportSize.X значение CGViewportSize.Y * ViewportAspectRatio
343 Иначе
345   Записывает в CGViewportSize.Y значение SAFE_DIVIDE(CGViewportSize.X, ViewportAspectRatio, 0.0f)
348 Если (FilmbackAspectRatio < CGAspectRatio)
350   Обновляет CGViewportSize.X операцией *= с SAFE_DIVIDE(FilmbackAspectRatio, CGAspectRatio, 0.0f)
352 Иначе
354   Обновляет CGViewportSize.Y операцией *= с SAFE_DIVIDE(CGAspectRatio, FilmbackAspectRatio, 0.0f)
363 Если (CropToViewRectMaterialInstance.IsValid())
367   Если (CGViewportSize.X <= KINDA_SMALL_NUMBER || CGViewportSize.Y <= KINDA_SMALL_NUMBER)
369     Вызывает CropToViewRectMaterialInstance->ClearParameterValues()
370     Завершает вызов без значения
373   Объявляет — float Overscan = 1.0f;
374   Если (ElementsProvider.IsValid())
376     Если (ACameraActor* Camera = ElementsProvider.Pin()->GetCameraActor())
378       Если (UCineCameraComponent* CineCamera = Cast<UCineCameraComponent>(Camera->GetCameraComponent()))
381         Если (CineCamera->bCropOverscan)
383           Записывает в Overscan значение CineCamera->Overscan + 1.0f
386           Если (Overscan <= KINDA_SMALL_NUMBER)
388             Записывает в Overscan значение 1.0f
397   Объявляет — const FBox2D CGViewRect((ViewRect.Min - 0.5) * ViewportSize / CGViewportSize + 0.5, (ViewRect.Max - 0.5) * ViewportSize / CGViewportSize + 0.5);
402   Объявляет — const FBox2D OverscannedViewRect = CGViewRect.ShiftBy((CGViewRect.GetCenter() - 0.5) * (1.0 / Overscan - 1.0));
405   Объявляет — const FBox2D OverscanBounds = FBox2D(-FVector2D(0.5, 0.5) / Overscan + 0.5, FVector2D(0.5, 0.5) / Overscan + 0.5);
407   Вызывает CropToViewRectMaterialInstance->SetVectorParameterValue("ViewRect", FVector4(OverscannedViewRect.Min.X, OverscannedViewRect.Min.Y, OverscannedViewRect.Max.X, OverscannedViewRect.Max.Y))
408   Вызывает CropToViewRectMaterialInstance->SetVectorParameterValue("ViewBounds", FVector4(OverscanBounds.Min.X, OverscanBounds.Min.Y, OverscanBounds.Max.X, OverscanBounds.Max.Y))
```

<a id="sym-852377"></a>

## FSimulcamEditorViewportClient::GetMousePositionInMediaOverlaySpace

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 412 · function

```
FVector2D FSimulcamEditorViewportClient::GetMousePositionInMediaOverlaySpace() const
```

AST · строки 412–415

```
414 Возвращает (FVector2D(MousePosition) - MediaOverlayTexturePosition) * GetCurrentInvZoom() / MediaOverlayTextureScale
```

<a id="sym-852378"></a>

## FSimulcamEditorViewportClient::GetScaledMediaOverlayTextureSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 417 · function

```
FVector2D FSimulcamEditorViewportClient::GetScaledMediaOverlayTextureSize() const
```

AST · строки 417–420

```
419 Возвращает MediaOverlayTextureScaledSize * GetCurrentZoom()
```

<a id="sym-852379"></a>

## FSimulcamEditorViewportClient::ResetZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 422 · function

```
void FSimulcamEditorViewportClient::ResetZoom()
```

AST · строки 422–425

```
424 Записывает в ViewRect значение FBox2D(FVector2D(0.0, 0.0), FVector2D(1.0, 1.0))
```

<a id="sym-852380"></a>

## FSimulcamEditorViewportClient::InputChar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 427 · function

```
bool FSimulcamEditorViewportClient::InputChar(FViewport * InViewport,int32 ControllerId,TCHAR Character)
```

AST · строки 427–449

```
429 Если (!bWithZoom)
431   Возвращает false
434 Объявляет — const bool bIsCtrlDown = FSlateApplication::Get().GetPlatformApplication()->GetModifierKeys().IsControlDown();
436 Если (Character == TCHAR('+') && bIsCtrlDown)
438   Вызывает ChangeZoom(InViewport, MousePosition, ZoomIncrement)
439   Возвращает true
442 Если (Character == TCHAR('-') && bIsCtrlDown)
444   Вызывает ChangeZoom(InViewport, MousePosition, -ZoomIncrement)
445   Возвращает true
448 Возвращает false
```

<a id="sym-852381"></a>

## FSimulcamEditorViewportClient::InputAxis

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 451 · function

```
bool FSimulcamEditorViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 451–483

```
453 Объявляет — const FKey& Key = InEventArgs.Key;
454 Объявляет — const float MouseDelta = InEventArgs.AmountDepressed;
455 Объявляет — FViewport* InViewport = InEventArgs.Viewport;
457 Если (Key == EKeys::MouseX || Key == EKeys::MouseY)
459   Если (ShouldUseMousePanning(InViewport))
461     Если (Key == EKeys::MouseY)
463       Записывает в ViewRect значение ViewRect.ShiftBy(FVector2D(0.0, GetClampedVerticalPanDelta(MouseDelta)))
465     Иначе
465       Если (Key == EKeys::MouseX)
467         Записывает в ViewRect значение ViewRect.ShiftBy(FVector2D(GetClampedHorizontalPanDelta(MouseDelta), 0.0))
472   Если (bIsMarqueeSelecting)
474     Объявляет — FVector2D LocalMouse = FVector2D(InViewport->GetMouseX(), InViewport->GetMouseY());
475     Записывает в SelectionBoxSize значение LocalMouse - SelectionStartCanvas
476     Вызывает ClampSelectionBoxSizeToTextureSize()
479   Возвращает true
482 Возвращает false
```

<a id="sym-852382"></a>

## FSimulcamEditorViewportClient::ClampSelectionBoxSizeToTextureSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 485 · function

```
void FSimulcamEditorViewportClient::ClampSelectionBoxSizeToTextureSize()
```

AST · строки 485–495

```
487 Объявляет — const FIntPoint TextureSize = MediaOverlayTextureRawSize;
488 Объявляет — const double CurrentZoom = GetCurrentZoom() * MediaOverlayTextureScale;
490 Объявляет — const FVector2D MinBoxSize = (FVector2D(0.0f, 0.0f) - SelectionStartTexture) * CurrentZoom;
491 Объявляет — const FVector2D MaxBoxSize = (FVector2D(TextureSize) - SelectionStartTexture) * CurrentZoom;
493 Записывает в SelectionBoxSize.X значение FMath::Clamp(SelectionBoxSize.X, MinBoxSize.X, MaxBoxSize.X)
494 Записывает в SelectionBoxSize.Y значение FMath::Clamp(SelectionBoxSize.Y, MinBoxSize.Y, MaxBoxSize.Y)
```

<a id="sym-852383"></a>

## FSimulcamEditorViewportClient::ShouldUseMousePanning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 497 · function

```
bool FSimulcamEditorViewportClient::ShouldUseMousePanning(FViewport * InViewport) const
```

AST · строки 497–500

```
499 Возвращает bWithPan && InViewport->KeyState(EKeys::RightMouseButton)
```

<a id="sym-852384"></a>

## FSimulcamEditorViewportClient::GetClampedHorizontalPanDelta

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 502 · function

```
float FSimulcamEditorViewportClient::GetClampedHorizontalPanDelta(float MouseDelta)
```

AST · строки 502–515

```
504 Объявляет — const float ViewportWidth = Viewport->GetSizeXY().X;
505 Объявляет — const float ScaledMouseDelta = MouseDelta / ViewportWidth;
508 Если (MouseDelta < 0)
510   Возвращает FMath::Min(-ScaledMouseDelta, 1.0 - ViewRect.Max.X)
514 Возвращает FMath::Max(-ScaledMouseDelta, -ViewRect.Min.X)
```

<a id="sym-852385"></a>

## FSimulcamEditorViewportClient::GetClampedVerticalPanDelta

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 517 · function

```
float FSimulcamEditorViewportClient::GetClampedVerticalPanDelta(float MouseDelta)
```

AST · строки 517–530

```
519 Объявляет — const float ViewportHeight = Viewport->GetSizeXY().Y;
520 Объявляет — const float ScaledMouseDelta = MouseDelta / ViewportHeight;
523 Если (MouseDelta > 0)
525   Возвращает FMath::Min(ScaledMouseDelta, 1.0 - ViewRect.Max.Y)
529 Возвращает FMath::Max(ScaledMouseDelta, -ViewRect.Min.Y)
```

<a id="sym-852386"></a>

## FSimulcamEditorViewportClient::ChangeZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 532 · function

```
void FSimulcamEditorViewportClient::ChangeZoom(FViewport * InViewport,const FIntPoint & InMousePosition,float ZoomDelta)
```

AST · строки 532–561

```
534 Объявляет — const float CurrentZoom = GetCurrentZoom();
535 Объявляет — const float NewZoom = FMath::Clamp(CurrentZoom + ZoomDelta, 1.0, MaxZoom);
537 Записывает в ViewRect.Min значение ViewRect.Min + FVector2D(InMousePosition) / FVector2D(InViewport->GetSizeXY()) * ( 1.0 / CurrentZoom - 1.0 / NewZoom)
538 Записывает в ViewRect.Max значение ViewRect.Min + 1.0 / NewZoom
541 Объявляет — FVector2D Correction = FVector2D::ZeroVector;
542 Если (ViewRect.Max.X > 1.0)
544   Записывает в Correction.X значение 1.0 - ViewRect.Max.X
546 Иначе
546   Если (ViewRect.Min.X < 0.0)
548     Записывает в Correction.X значение -ViewRect.Min.X
551 Если (ViewRect.Max.Y > 1.0)
553   Записывает в Correction.Y значение 1.0 - ViewRect.Max.Y
555 Иначе
555   Если (ViewRect.Min.Y < 0.0)
557     Записывает в Correction.Y значение -ViewRect.Min.Y
560 Записывает в ViewRect значение ViewRect.ShiftBy(Correction)
```

<a id="sym-852387"></a>

## FSimulcamEditorViewportClient::GetCursor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 563 · function

```
EMouseCursor::Type FSimulcamEditorViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 563–566

```
565 Возвращает ShouldUseMousePanning(InViewport) ? EMouseCursor::GrabHandClosed : EMouseCursor::Default
```

<a id="sym-852388"></a>

## FSimulcamEditorViewportClient::GetDisplayedResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.cpp, строка 568 · function

```
FText FSimulcamEditorViewportClient::GetDisplayedResolution() const
```

AST · строки 568–637

```
570 Объявляет — TSharedPtr<FSimulcamViewportElementsProvider> PinnedElementsProvider = ElementsProvider.Pin();
571 Если (!PinnedElementsProvider.IsValid())
573   Возвращает FText::GetEmpty()
576 Объявляет — UTexture* Texture = PinnedElementsProvider->GetOverrideTexture();
577 Объявляет — const bool bIsOverrideTexture = Texture != nullptr;
579 Если (!bIsOverrideTexture)
581   Записывает в Texture значение PinnedElementsProvider->GetMediaOverlayTexture()
584 Если (!Texture)
586   Возвращает FText::GetEmpty()
589 Объявляет — FVector2D TextureSize;
590 Объявляет — FVector2D ScaledTextureSize;
591 Объявляет — float Zoom;
592 Объявляет — FVector2D MouseTexturePosition;
594 Если (bIsOverrideTexture)
596   Записывает в TextureSize значение FVector2D(Texture->GetSurfaceWidth(), Texture->GetSurfaceHeight())
597   Записывает в Zoom значение GetCurrentZoom() * FMath::Min(ViewportSize.X / TextureSize.X, ViewportSize.Y / TextureSize.Y)
598   Записывает в ScaledTextureSize значение TextureSize * Zoom
599   Записывает в MouseTexturePosition значение (FVector2D(MousePosition) - 0.5 * (ViewportSize - ScaledTextureSize * GetCurrentInvZoom())) / Zoom
601 Иначе
603   Записывает в TextureSize значение MediaOverlayTextureRawSize
604   Записывает в Zoom значение GetCurrentZoom() * MediaOverlayTextureScale
605   Записывает в ScaledTextureSize значение GetScaledMediaOverlayTextureSize()
606   Записывает в MouseTexturePosition значение GetMousePositionInMediaOverlaySpace()
609 Если (MouseTexturePosition.X < 0)
611   Записывает в MouseTexturePosition.X значение 0.0
613 Иначе
613   Если (MouseTexturePosition.X > TextureSize.X)
615     Записывает в MouseTexturePosition.X значение TextureSize.X
618 Если (MouseTexturePosition.Y < 0)
620   Записывает в MouseTexturePosition.Y значение 0.0
622 Иначе
622   Если (MouseTexturePosition.Y > TextureSize.Y)
624     Записывает в MouseTexturePosition.Y значение TextureSize.Y
627 Возвращает FText::Format( FText::FromString("Displayed: {0}x{1}\nTextureSize: {2}x{3}\nTexturePosition: {4}x{5}\nZoom: {6}\n\nCtrl+Alt+Drag: Marquee ROI selection"), FText::AsNumber(ScaledTextureSize.X), FText::AsNumber(ScaledTextureSize.Y), FText::AsNumber(TextureSize.X), FText::AsNumber(TextureSize.Y), FText::AsNumber((int32)MouseTexturePosition.X), FText::AsNumber((int32)MouseTexturePosition.Y), FText::AsNumber(Zoom) )
```

<a id="sym-852389"></a>

## FSimulcamViewportElementsProvider::GetCameraActor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 19 · function

```
ACameraActor * FSimulcamViewportElementsProvider::GetCameraActor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-852390"></a>

## FSimulcamViewportElementsProvider::GetCameraFeedAspectRatio

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 20 · function

```
float FSimulcamViewportElementsProvider::GetCameraFeedAspectRatio() const
```

AST · строки 20–20

```
20 Возвращает 1.0f
```

<a id="sym-852391"></a>

## FSimulcamViewportElementsProvider::GetMediaOverlayTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 21 · function

```
UTexture * FSimulcamViewportElementsProvider::GetMediaOverlayTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–21

```
21 Возвращает nullptr
```

<a id="sym-852392"></a>

## FSimulcamViewportElementsProvider::GetMediaOverlayOpacity

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 22 · function

```
float FSimulcamViewportElementsProvider::GetMediaOverlayOpacity() const
```

AST · строки 22–22

```
22 Возвращает 1.0f
```

<a id="sym-852393"></a>

## FSimulcamViewportElementsProvider::GetToolOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 23 · function

```
UMaterialInterface * FSimulcamViewportElementsProvider::GetToolOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-852394"></a>

## FSimulcamViewportElementsProvider::GetUserOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 24 · function

```
UMaterialInterface * FSimulcamViewportElementsProvider::GetUserOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-852395"></a>

## FSimulcamViewportElementsProvider::GetOverrideTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 25 · function

```
UTexture * FSimulcamViewportElementsProvider::GetOverrideTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–25

```
25 Возвращает nullptr
```

<a id="sym-852396"></a>

## FSimulcamViewportElementsProvider::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 27 · function

```
void FSimulcamViewportElementsProvider::OnViewportClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-852397"></a>

## FSimulcamViewportElementsProvider::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 28 · function

```
bool FSimulcamViewportElementsProvider::OnViewportInputKey(const FKey & InKey,const EInputEvent & InInputEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-852398"></a>

## FSimulcamViewportElementsProvider::OnMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 29 · function

```
void FSimulcamViewportElementsProvider::OnMarqueeSelect(const FVector2D & InStartPosition,const FVector2D & InEndPosition)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-852399"></a>

## FSimulcamEditorViewportClient::FSimulcamEditorViewportClient

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 41 · prototype

```
FSimulcamEditorViewportClient::FSimulcamEditorViewportClient(TSharedPtr<FSimulcamViewportElementsProvider> InElementsProvider,const bool bInWithZoom,const bool bInWithPan)
```

[Разбор связанной реализации](symbols-0853.md#sym-852365)

Комментарий исходника

```
Constructor
```

<a id="sym-852400"></a>

## FSimulcamEditorViewportClient::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 44 · prototype

```
void FSimulcamEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0853.md#sym-852367)

Комментарий исходника

```
Begin FViewportClient interface
```

<a id="sym-852401"></a>

## FSimulcamEditorViewportClient::Draw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 45 · prototype

```
void FSimulcamEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0853.md#sym-852368)

<a id="sym-852402"></a>

## FSimulcamEditorViewportClient::Draw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 46 · prototype

```
void FSimulcamEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0853.md#sym-852369)

<a id="sym-852403"></a>

## FSimulcamEditorViewportClient::DrawCanvas

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 47 · prototype

```
void FSimulcamEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0853.md#sym-852370)

<a id="sym-852404"></a>

## FSimulcamEditorViewportClient::InputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 48 · prototype

```
bool FSimulcamEditorViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0853.md#sym-852372)

<a id="sym-852405"></a>

## FSimulcamEditorViewportClient::InputChar

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 49 · prototype

```
bool FSimulcamEditorViewportClient::InputChar(FViewport * InViewport,int32 ControllerId,TCHAR Character)
```

[Разбор связанной реализации](symbols-0853.md#sym-852380)

<a id="sym-852406"></a>

## FSimulcamEditorViewportClient::InputAxis

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 50 · prototype

```
bool FSimulcamEditorViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0853.md#sym-852381)

<a id="sym-852407"></a>

## FSimulcamEditorViewportClient::GetCursor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 51 · prototype

```
EMouseCursor::Type FSimulcamEditorViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0853.md#sym-852387)

<a id="sym-852408"></a>

## FSimulcamEditorViewportClient::MouseMove

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 52 · prototype

```
void FSimulcamEditorViewportClient::MouseMove(FViewport * InViewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0853.md#sym-852371)

<a id="sym-852409"></a>

## FSimulcamEditorViewportClient::GetDisplayedResolution

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 56 · prototype

```
FText FSimulcamEditorViewportClient::GetDisplayedResolution() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852388)

Комментарий исходника

```
Returns a string representation of the currently displayed textures resolution
```

<a id="sym-852410"></a>

## FSimulcamEditorViewportClient::GetCurrentZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 59 · prototype

```
float FSimulcamEditorViewportClient::GetCurrentZoom() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852373)

Комментарий исходника

```
Gets the current zoom level of the view rectangle
```

<a id="sym-852411"></a>

## FSimulcamEditorViewportClient::GetCurrentInvZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 62 · prototype

```
float FSimulcamEditorViewportClient::GetCurrentInvZoom() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852374)

Комментарий исходника

```
Gets the current inverse zoom level of the view rectangle
```

<a id="sym-852412"></a>

## FSimulcamEditorViewportClient::GetMediaOverlayScale

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 65 · prototype

```
float FSimulcamEditorViewportClient::GetMediaOverlayScale() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852375)

Комментарий исходника

```
Gets the amount that the media overlay texture is being scaled by, including zoom scaling
```

<a id="sym-852413"></a>

## FSimulcamEditorViewportClient::PreDraw

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 69 · prototype

```
void FSimulcamEditorViewportClient::PreDraw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0853.md#sym-852376)

Комментарий исходника

```
Performs any necessary processing needed before the viewport client renders
```

<a id="sym-852414"></a>

## FSimulcamEditorViewportClient::GetMousePositionInMediaOverlaySpace

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 72 · prototype

```
FVector2D FSimulcamEditorViewportClient::GetMousePositionInMediaOverlaySpace() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852377)

Комментарий исходника

```
Gets the current mouse position in the pixel coordinates of the media overlay texture
```

<a id="sym-852415"></a>

## FSimulcamEditorViewportClient::GetScaledMediaOverlayTextureSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 75 · prototype

```
FVector2D FSimulcamEditorViewportClient::GetScaledMediaOverlayTextureSize() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852378)

Комментарий исходника

```
Gets the size the media overlay texture is being scaled to when displayed in the viewport
```

<a id="sym-852416"></a>

## FSimulcamEditorViewportClient::ShouldUseMousePanning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 78 · prototype

```
bool FSimulcamEditorViewportClient::ShouldUseMousePanning(FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852383)

Комментарий исходника

```
TRUE if right clicking and dragging for panning a texture 2D
```

<a id="sym-852417"></a>

## FSimulcamEditorViewportClient::GetClampedHorizontalPanDelta

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 81 · prototype

```
float FSimulcamEditorViewportClient::GetClampedHorizontalPanDelta(float MouseDelta)
```

[Разбор связанной реализации](symbols-0853.md#sym-852384)

Комментарий исходника

```
Converts a horizontal mouse delta in pixels and converts it to relative coordinates, clamping to ensure that the view rect stays bounded between 0.0 and 1.0
```

<a id="sym-852418"></a>

## FSimulcamEditorViewportClient::GetClampedVerticalPanDelta

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 84 · prototype

```
float FSimulcamEditorViewportClient::GetClampedVerticalPanDelta(float MouseDelta)
```

[Разбор связанной реализации](symbols-0853.md#sym-852385)

Комментарий исходника

```
Converts a vertical mouse delta in pixels and converts it to relative coordinates, clamping to ensure that the view rect stays bounded between 0.0 and 1.0
```

<a id="sym-852419"></a>

## FSimulcamEditorViewportClient::ChangeZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 86 · prototype

```
void FSimulcamEditorViewportClient::ChangeZoom(FViewport * InViewport,const FIntPoint & InMousePosition,float ZoomDelta)
```

[Разбор связанной реализации](symbols-0853.md#sym-852386)

<a id="sym-852420"></a>

## FSimulcamEditorViewportClient::ResetZoom

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 89 · prototype

```
void FSimulcamEditorViewportClient::ResetZoom()
```

[Разбор связанной реализации](symbols-0853.md#sym-852379)

Комментарий исходника

```
Zoom to fit the texture in the viewport
```

<a id="sym-852421"></a>

## FSimulcamEditorViewportClient::ClampSelectionBoxSizeToTextureSize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/AssetEditor/Viewport/SimulcamEditorViewportClient.h, строка 92 · prototype

```
void FSimulcamEditorViewportClient::ClampSelectionBoxSizeToTextureSize()
```

[Разбор связанной реализации](symbols-0853.md#sym-852382)

Комментарий исходника

```
Clamp the selection box size to only be large as the texture size
```

<a id="sym-852422"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCameraCalibrationSolver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-852423"></a>

## ULensDistortionSolver::GetStatusText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 28 · function

```
bool ULensDistortionSolver::GetStatusText(FText & OutStatusText)
```

AST · строки 28–37

```
30 Записывает в OutStatusText значение StatusText
31 Если (bHasStatusChanged)
33   Записывает в bHasStatusChanged значение false
34   Возвращает true
36 Возвращает false
```

<a id="sym-852424"></a>

## ULensDistortionSolver::SetStatusText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 39 · function

```
void ULensDistortionSolver::SetStatusText(FText InStatusText)
```

AST · строки 39–43

```
41 Записывает в StatusText значение InStatusText
42 Записывает в bHasStatusChanged значение true
```

<a id="sym-852425"></a>

## ULensDistortionSolverOpenCV::GetDisplayName_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 45 · function

```
FText ULensDistortionSolverOpenCV::GetDisplayName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "OpenCVSolverDisplayName", "OpenCV Solver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("OpenCVSolverDisplayName", "OpenCV Solver")
```

<a id="sym-852426"></a>

## ULensDistortionSolverOpenCV::Solve_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 50 · function

```
FDistortionCalibrationResult ULensDistortionSolverOpenCV::Solve_Implementation(const TArray<FObjectPoints> & ObjectPointArray,const TArray<FImagePoints> & ImagePointArray,const FIntPoint ImageSize,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const TArray<FTransform> & CameraPoses,const TArray<FTransform> & TargetPoses,TSubclassOf<ULensModel> LensModel,double PixelAspect,ECalibrationFlags SolverFlags)
```

AST · строки 50–596

```
63 Объявляет — FDistortionCalibrationResult Result;
65 Ветка препроцессора — #if WITH_OPENCV
66   Объявляет — const int NumImages = ObjectPointArray.Num();
69   Объявляет — cv::Mat NumPointsMat = cv::Mat(1, NumImages, CV_32S);
71   Объявляет — int NumTotalPoints = 0;
72   Объявляет — int MaxPoints = 0;
73   Цикл — for (int ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
75     Объявляет — const int NumPointsInImage = ObjectPointArray[ImageIndex].Points.Num();
77     Записывает в NumPointsMat.at<int>(ImageIndex) значение NumPointsInImage
78     Обновляет NumTotalPoints операцией += с NumPointsInImage
80     Записывает в MaxPoints значение MAX(MaxPoints, NumPointsInImage)
83   Объявляет — cv::Mat ObjectPointsMat = cv::Mat(1, NumTotalPoints, CV_64FC3);
84   Объявляет — cv::Mat ImagePointsMat = cv::Mat(1, NumTotalPoints, CV_64FC2);
87   Вызывает GatherPoints(ObjectPointArray, ImagePointArray, ObjectPointsMat, ImagePointsMat)
89   Объявляет — TArray<int32> CameraPoseIndices;
90   Объявляет — TArray<FTransform> UniqueCameraPoses;
91   Если ((EnumHasAnyFlags(SolverFlags, ECalibrationFlags::GroupCameraPoses)))
94     Вызывает FindUniqueCameraPoses(CameraPoses, UniqueCameraPoses, CameraPoseIndices)
96   Иначе
99     Цикл — for (int32 PoseIndex = 0; PoseIndex < CameraPoses.Num(); ++PoseIndex)
101       Вызывает UniqueCameraPoses.Add(CameraPoses[PoseIndex])
102       Вызывает CameraPoseIndices.Add(PoseIndex)
106   Объявляет — double RMSE = 0.0;
108   Объявляет — cv::Mat CameraMatrix = cv::Mat::eye(3, 3, CV_64F);
110   Записывает в CameraMatrix.at<double>(0, 0) значение FocalLength.X
111   Записывает в CameraMatrix.at<double>(1, 1) значение FocalLength.Y
112   Записывает в CameraMatrix.at<double>(0, 2) значение ImageCenter.X
113   Записывает в CameraMatrix.at<double>(1, 2) значение ImageCenter.Y
115   Объявляет — const int NumDistortionCoefficients = LensModel->GetDefaultObject<ULensModel>()->GetNumParameters();
116   Объявляет — cv::Mat DistCoeffs = cv::Mat(1, NumDistortionCoefficients, CV_64F);
119   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess) && (DistortionParameters.Num() == NumDistortionCoefficients))
121     Цикл — for (int CoeffIndex = 0; CoeffIndex < NumDistortionCoefficients; ++CoeffIndex)
123       Записывает в DistCoeffs.at<double>(CoeffIndex) значение DistortionParameters[CoeffIndex]
126   Иначе
128     Объявляет — TArray<float> DefaultCoefficients;
129     Вызывает LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(DefaultCoefficients)
131     Цикл — for (int CoeffIndex = 0; CoeffIndex < NumDistortionCoefficients; ++CoeffIndex)
133       Записывает в DistCoeffs.at<double>(CoeffIndex) значение DefaultCoefficients[CoeffIndex]
137   Если (LensModel == UAnamorphicLensModel::StaticClass())
139     Записывает в DistCoeffs.at<double>(0) значение PixelAspect
141   Иначе
141     Если (LensModel == USphericalLensModel::StaticClass())
145       Объявляет — const double K3 = DistCoeffs.at<double>(2);
146       Объявляет — const double P1 = DistCoeffs.at<double>(3);
147       Объявляет — const double P2 = DistCoeffs.at<double>(4);
148       Записывает в DistCoeffs.at<double>(2) значение P1
149       Записывает в DistCoeffs.at<double>(3) значение P2
150       Записывает в DistCoeffs.at<double>(4) значение K3
153   Объявляет — cv::Size CvImageSize = cv::Size(ImageSize.X, ImageSize.Y);
157   Если (CVarUseLegacySphericalSolver.GetValueOnAnyThread() && LensModel == USphericalLensModel::StaticClass())
159     Объявляет — std::vector<cv::Mat> Rvecs;
160     Объявляет — std::vector<cv::Mat> Tvecs;
162     Объявляет — std::vector<std::vector<cv::Point2f>> Samples2d;
163     Объявляет — std::vector<std::vector<cv::Point3f>> Samples3d;
165     Вызывает Samples2d.reserve(ImagePointArray.Num())
166     Вызывает Samples3d.reserve(ObjectPointArray.Num())
168     Перебор — for (const FObjectPoints& PointsInImage : ObjectPointArray)
170       Объявляет — std::vector<cv::Point3f> Points3d;
171       Вызывает Points3d.reserve(PointsInImage.Points.Num())
173       Перебор — for (const FVector& Point3d : PointsInImage.Points)
175         Объявляет — const FVector Point3dCV = FOpenCVHelper::ConvertUnrealToOpenCV(Point3d);
176         Вызывает Points3d.push_back(cv::Point3f(Point3dCV.X, Point3dCV.Y, Point3dCV.Z))
179       Вызывает Samples3d.push_back(Points3d)
182     Перебор — for (const FImagePoints& PointsInImage : ImagePointArray)
184       Объявляет — std::vector<cv::Point2f> Points2d;
185       Вызывает Points2d.reserve(PointsInImage.Points.Num())
187       Перебор — for (const FVector2D& Point2d : PointsInImage.Points)
189         Вызывает Points2d.push_back(cv::Point2f(Point2d.X, Point2d.Y))
192       Вызывает Samples2d.push_back(Points2d)
195     Объявляет — int LegacyFlags = 0;
196     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess))
198       Обновляет LegacyFlags операцией |= с cv::CALIB_USE_INTRINSIC_GUESS
200     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixFocalLength))
202       Обновляет LegacyFlags операцией |= с cv::CALIB_FIX_FOCAL_LENGTH
204     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint))
206       Обновляет LegacyFlags операцией |= с cv::CALIB_FIX_PRINCIPAL_POINT
208     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixAspectRatio))
210       Обновляет LegacyFlags операцией |= с cv::CALIB_FIX_ASPECT_RATIO
213     Записывает в RMSE значение cv::calibrateCamera( Samples3d, Samples2d, CvImageSize, CameraMatrix, DistCoeffs, Rvecs, Tvecs, cv::noArray(), cv::noArray(), cv::noArray(), LegacyFlags )
228     Записывает в Result.FocalLength.FxFy.X значение CameraMatrix.at<double>(0, 0)
229     Записывает в Result.FocalLength.FxFy.Y значение CameraMatrix.at<double>(1, 1)
230     Записывает в Result.ImageCenter.PrincipalPoint.X значение CameraMatrix.at<double>(0, 2)
231     Записывает в Result.ImageCenter.PrincipalPoint.Y значение CameraMatrix.at<double>(1, 2)
234     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(0))
235     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(1))
236     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(4))
237     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(2))
238     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(3))
240     Записывает в Result.ReprojectionError значение RMSE
242     Вызывает Result.CameraPoses.Reserve(NumImages)
243     Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
245       Объявляет — FTransform LegacyCameraPose;
246       Вызывает FOpenCVHelper::MakeCameraPoseFromObjectVectors(Rvecs[ImageIndex], Tvecs[ImageIndex], LegacyCameraPose)
248       Вызывает Result.CameraPoses.Add(LegacyCameraPose)
251     Возвращает Result
255   Объявляет — const bool bUseCanonicalPlaneInit = CanUseHomographyInitialization(ObjectPointsMat);
258   Если (!(EnumHasAnyFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess)))
260     Вызывает InitCameraIntrinsics(ObjectPointsMat, ImagePointsMat, NumPointsMat, CvImageSize, CameraMatrix, bUseCanonicalPlaneInit)
264   Объявляет — int NumIntrinsics = NumDistortionCoefficients + 4;
265   Объявляет — const int NumExtrinsics = 6;
267   Если ((EnumHasAnyFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset)))
269     Объявляет — const int NumObjectOffsetParams = 6;
270     Обновляет NumIntrinsics операцией += с NumObjectOffsetParams
275   Объявляет — const bool bConstrainWithCameraMotion = CVarConstrainWithCameraMotion.GetValueOnAnyThread();
277   Объявляет — int NumPosesToSolve = 0;
278   Если (bConstrainWithCameraMotion)
280     Записывает в NumPosesToSolve значение 1
282   Иначе
284     Записывает в NumPosesToSolve значение UniqueCameraPoses.Num()
287   Объявляет — const int NumParamsToSolve = NumIntrinsics + (NumPosesToSolve * NumExtrinsics);
289   Объявляет — constexpr int NumErrors = 0;
290   Объявляет — constexpr int MaxIterations = 30;
292   Объявляет — FLevMarqSolver Solver(NumParamsToSolve, NumErrors, MaxIterations);
295   Объявляет — double* SolverParams = Solver.Params.ptr<double>();
296   Записывает в SolverParams[0] значение CameraMatrix.at<double>(0, 0)
297   Записывает в SolverParams[1] значение CameraMatrix.at<double>(1, 1)
298   Записывает в SolverParams[2] значение CameraMatrix.at<double>(0, 2)
299   Записывает в SolverParams[3] значение CameraMatrix.at<double>(1, 2)
302   Если ((EnumHasAnyFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset)))
304     Записывает в SolverParams[4] значение 0.0f
305     Записывает в SolverParams[5] значение 0.0f
306     Записывает в SolverParams[6] значение 0.0f
307     Записывает в SolverParams[7] значение 0.0f
308     Записывает в SolverParams[8] значение 0.0f
309     Записывает в SolverParams[9] значение 0.0f
313   Объявляет — const int32 DistortionParameterOffset = NumIntrinsics - NumDistortionCoefficients;
314   Вызывает FMemory::Memcpy(SolverParams + DistortionParameterOffset, DistCoeffs.ptr<double>(), NumDistortionCoefficients * sizeof(double))
317   Объявляет — uchar* Mask = Solver.Mask.ptr<uchar>();
318   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixAspectRatio))
320     Записывает в Mask[0] значение 0
322   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixFocalLength))
324     Записывает в Mask[0] значение 0
325     Записывает в Mask[1] значение 0
327   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint))
329     Записывает в Mask[2] значение 0
330     Записывает в Mask[3] значение 0
332   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixExtrinsics))
334     Цикл — for (int ParamIndex = NumIntrinsics; ParamIndex < NumParamsToSolve; ++ParamIndex)
336       Записывает в Mask[ParamIndex] значение 0
339   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixDistortion))
341     Цикл — for (int ParamIndex = DistortionParameterOffset; ParamIndex < DistortionParameterOffset + NumDistortionCoefficients; ++ParamIndex)
343       Записывает в Mask[ParamIndex] значение 0
347   Если (LensModel == UAnamorphicLensModel::StaticClass())
349     Записывает в Mask[DistortionParameterOffset] значение 0
355   Объявляет — int ObjectPointsIndex = 0;
356   Цикл — for (int ImageIndex = 0; ImageIndex < NumPosesToSolve; ImageIndex++)
359     Объявляет — const int ExtrinsicOffset = NumIntrinsics + (ImageIndex * NumExtrinsics);
360     Объявляет — cv::Mat Rotation = Solver.Params.rowRange(ExtrinsicOffset, ExtrinsicOffset + 3);
361     Объявляет — cv::Mat Translation = Solver.Params.rowRange(ExtrinsicOffset + 3, ExtrinsicOffset + 6);
363     Если ((EnumHasAnyFlags(SolverFlags, ECalibrationFlags::UseExtrinsicGuess)))
365       Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(UniqueCameraPoses[ImageIndex], Rotation, Translation)
367     Иначе
369       Объявляет — const int NumImagePoints = NumPointsMat.at<int>(ImageIndex);
372       Объявляет — cv::Mat ObjectPointsInImage = ObjectPointsMat.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints);
373       Объявляет — cv::Mat ImagePointsInImage = ImagePointsMat.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints);
375       Обновляет ObjectPointsIndex операцией += с NumImagePoints
377       Вызывает InitCameraExtrinsics(LensModel, ObjectPointsInImage, ImagePointsInImage, CameraMatrix, DistCoeffs, CvImageSize, Rotation, Translation, SolverFlags, bUseCanonicalPlaneInit)
384   Объявляет — TArray<FTransform> CameraMovements;
385   Если (bConstrainWithCameraMotion)
387     Вызывает CameraMovements.Reserve(CameraPoses.Num())
389     Перебор — for (const FTransform& Pose : CameraPoses)
391       Объявляет — const FTransform CameraMovement = CameraPoses[0].Inverse() * Pose;
392       Вызывает CameraMovements.Add(CameraMovement)
396   Объявляет — double ReprojectionError = 0.0;
398   Объявляет — cv::Mat Jacobian(MaxPoints * 2, NumExtrinsics + NumIntrinsics, CV_64FC1, cv::Scalar(0));
399   Объявляет — cv::Mat Diffs(MaxPoints * 2, 1, CV_64FC1);
401   Объявляет — int32 LoopCounter = 0;
402   Цикл с условием — while (true)
405     Объявляет — bool bShouldProceed = Solver.UpdateAlt() && IsRunning();
406     Объявляет — bool bComputeJacobian = Solver.State == FLevMarqSolver::ESolverState::ComputeJacobian;
408     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixAspectRatio))
410       Записывает в SolverParams[0] значение SolverParams[1] * PixelAspect
414     Записывает в CameraMatrix.at<double>(0, 0) значение SolverParams[0]
415     Записывает в CameraMatrix.at<double>(1, 1) значение SolverParams[1]
416     Записывает в CameraMatrix.at<double>(0, 2) значение SolverParams[2]
417     Записывает в CameraMatrix.at<double>(1, 2) значение SolverParams[3]
419     Объявляет — cv::Mat TargetOffsetRotation = cv::Mat::zeros(3, 1, CV_64F);
419     Операция — ;
420     Объявляет — cv::Mat TargetOffsetTranslation = cv::Mat::zeros(3, 1, CV_64F);
420     Операция — ;
421     Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset))
423       Записывает в TargetOffsetRotation значение Solver.Params.rowRange(4, 7)
424       Записывает в TargetOffsetTranslation значение Solver.Params.rowRange(7, 10)
427     Вызывает FMemory::Memcpy(DistCoeffs.ptr<double>(), SolverParams + DistortionParameterOffset, NumDistortionCoefficients * sizeof(double))
430     Если (!bShouldProceed)
432       Выходит из ближайшего цикла или switch — break;
436     Объявляет — FTransform CurrentSolverPose;
437     Если (bConstrainWithCameraMotion)
439       Объявляет — cv::Mat Rotation = Solver.Params.rowRange(NumIntrinsics, NumIntrinsics + 3);
440       Объявляет — cv::Mat Translation = Solver.Params.rowRange(NumIntrinsics + 3, NumIntrinsics + 6);
442       Вызывает FOpenCVHelper::MakeCameraPoseFromObjectVectors(Rotation, Translation, CurrentSolverPose)
445     Записывает в ReprojectionError значение 0
447     Записывает в ObjectPointsIndex значение 0
448     Цикл — for (int ImageIndex = 0; ImageIndex < NumImages; ImageIndex++)
450       Объявляет — int NumImagePoints = NumPointsMat.at<int>(ImageIndex);
453       Объявляет — cv::Mat ObjectPointsInImage = cv::Mat(ObjectPointsMat.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints));
454       Объявляет — cv::Mat ImagePointsInImage = cv::Mat(ImagePointsMat.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints));
456       Объявляет — FTransform TargetPose = FTransform::Identity;
457       Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset))
459         Если (TargetPoses.IsValidIndex(ImageIndex))
461           Записывает в TargetPose значение TargetPoses[ImageIndex]
465       Обновляет ObjectPointsIndex операцией += с NumImagePoints
467       Объявляет — int ExtrinsicOffset = 0;
468       Если (bConstrainWithCameraMotion)
470         Записывает в ExtrinsicOffset значение NumIntrinsics
472       Иначе
474         Записывает в ExtrinsicOffset значение NumIntrinsics + (CameraPoseIndices[ImageIndex] * NumExtrinsics)
477       Объявляет — cv::Mat Rotation;
478       Объявляет — cv::Mat Translation;
479       Если (bConstrainWithCameraMotion)
482         Объявляет — FTransform ImagePose = CurrentSolverPose * CameraMovements[ImageIndex];
483         Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(ImagePose, Rotation, Translation)
485       Иначе
488         Записывает в Rotation значение Solver.Params.rowRange(ExtrinsicOffset, ExtrinsicOffset + 3)
489         Записывает в Translation значение Solver.Params.rowRange(ExtrinsicOffset + 3, ExtrinsicOffset + 6)
492       Вызывает Jacobian.resize(NumImagePoints * 2)
493       Вызывает Diffs.resize(NumImagePoints * 2)
495       Объявляет — cv::Mat ProjectedPoints = cv::Mat(Diffs.reshape(2, 1));
498       Если (bComputeJacobian)
500         Вызывает ProjectPoints(LensModel, ObjectPointsInImage, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, CvImageSize, ProjectedPoints, Jacobian, SolverFlags)
502       Иначе
504         Вызывает ProjectPoints(LensModel, ObjectPointsInImage, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, CvImageSize, ProjectedPoints)
508       Записывает в ProjectedPoints значение ProjectedPoints - ImagePointsInImage
511       Если (bComputeJacobian)
513         Объявляет — cv::Mat JacobianExtrinsics = Jacobian.colRange(0, NumExtrinsics);
514         Объявляет — cv::Mat JacobianIntrinsics = Jacobian.colRange(NumExtrinsics, NumExtrinsics + NumIntrinsics);
516         Обновляет Solver.JacTJac(cv::Rect(0, 0, NumIntrinsics, NumIntrinsics)) операцией += с JacobianIntrinsics.t() * JacobianIntrinsics
517         Обновляет Solver.JacTJac(cv::Rect(ExtrinsicOffset, ExtrinsicOffset, 6, 6)) операцией += с JacobianExtrinsics.t() * JacobianExtrinsics
518         Обновляет Solver.JacTJac(cv::Rect(ExtrinsicOffset, 0, 6, NumIntrinsics)) операцией += с JacobianIntrinsics.t() * JacobianExtrinsics
520         Обновляет Solver.JacTErr.rowRange(0, NumIntrinsics) операцией += с JacobianIntrinsics.t() * Diffs
521         Обновляет Solver.JacTErr.rowRange(ExtrinsicOffset, ExtrinsicOffset + 6) операцией += с JacobianExtrinsics.t() * Diffs
524       Объявляет — const double ViewError = cv::norm(Diffs, cv::NORM_L2SQR);
526       Обновляет ReprojectionError операцией += с ViewError
530     Записывает в Solver.ErrorNorm значение ReprojectionError
532     Объявляет — const double CurrentRMSE = FMath::Sqrt(ReprojectionError / NumTotalPoints);
533     Вызывает SetStatusText(FText::Format(LOCTEXT("ReprojectionError", "Reprojection Error: {0} pixels for loop {1}"), CurrentRMSE, LoopCounter))
535     Операция — ++LoopCounter
538   Записывает в RMSE значение FMath::Sqrt(ReprojectionError / NumTotalPoints)
541   Записывает в Result.FocalLength.FxFy.X значение CameraMatrix.at<double>(0, 0)
542   Записывает в Result.FocalLength.FxFy.Y значение CameraMatrix.at<double>(1, 1)
543   Записывает в Result.ImageCenter.PrincipalPoint.X значение CameraMatrix.at<double>(0, 2)
544   Записывает в Result.ImageCenter.PrincipalPoint.Y значение CameraMatrix.at<double>(1, 2)
546   Вызывает Result.CameraPoses.Reserve(NumImages)
547   Цикл — for (int ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
550     Объявляет — int ExtrinsicOffset = NumIntrinsics + (CameraPoseIndices[ImageIndex] * NumExtrinsics);
551     Объявляет — cv::Mat Rotation = Solver.Params.rowRange(ExtrinsicOffset, ExtrinsicOffset + 3);
552     Объявляет — cv::Mat Translation = Solver.Params.rowRange(ExtrinsicOffset + 3, ExtrinsicOffset + 6);
555     Объявляет — FTransform CameraPoseForImage;
556     Вызывает FOpenCVHelper::MakeCameraPoseFromObjectVectors(Rotation, Translation, CameraPoseForImage)
558     Вызывает Result.CameraPoses.Add(CameraPoseForImage)
562   Если (UniqueCameraPoses.Num() == 1)
564     Объявляет — const FTransform& TrackedCameraPose = CameraPoses[0];
565     Объявляет — const FTransform& CalibratedCameraPose = Result.CameraPoses[0];
566     Объявляет — const FTransform TargetOffset = CalibratedCameraPose * TrackedCameraPose.Inverse();
568     Записывает в Result.NodalOffset.LocationOffset значение TargetOffset.GetLocation()
569     Записывает в Result.NodalOffset.RotationOffset значение TargetOffset.GetRotation()
572   Если (LensModel == UAnamorphicLensModel::StaticClass())
574     Цикл — for (int CoeffIndex = 0; CoeffIndex < NumDistortionCoefficients; ++CoeffIndex)
576       Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(CoeffIndex))
579   Иначе
582     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(0))
583     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(1))
584     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(4))
585     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(2))
586     Вызывает Result.Parameters.Parameters.Add(DistCoeffs.at<double>(3))
589   Записывает в Result.ReprojectionError значение RMSE
591   Возвращает Result
592   Ветка препроцессора — #else
593     Записывает в Result.ErrorMessage значение LOCTEXT("OpenCVNotSupportedError", "OpenCV is not supported")
594     Возвращает Result
```

<a id="sym-852427"></a>

## FCameraCalibrationSolver::OptimizeNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 598 · function

```
double FCameraCalibrationSolver::OptimizeNodalOffset(const TArray<TArray<FVector>> & InObjectPoints,const TArray<TArray<FVector2f>> & InImagePoints,const FVector2D & InFocalLength,const FVector2D & InImageCenter,const TArray<FTransform> & InCameraPoses,FTransform & InOutNodalOffset)
```

AST · строки 598–672

```
606 Ветка препроцессора — #if WITH_OPENCV
607   Объявляет — const int32 NumViews = InObjectPoints.Num();
608   Если (NumViews < 1)
610     Возвращает -1.0
613   Объявляет — cv::Ptr<cv::DownhillSolver> Solver = cv::DownhillSolver::create();
615   Объявляет — const FQuat InitialRotation = InOutNodalOffset.GetRotation();
616   Объявляет — const FVector InitialLocation = InOutNodalOffset.GetLocation();
618   Объявляет — constexpr int32 NumRotationParameters = 4;
619   Объявляет — constexpr int32 NumLocationParameters = 3;
620   Объявляет — cv::Mat WorkingSolution = cv::Mat(1, NumRotationParameters + NumLocationParameters, CV_64FC1);
621   Записывает в WorkingSolution.at<double>(0, 0) значение InitialRotation.X
622   Записывает в WorkingSolution.at<double>(0, 1) значение InitialRotation.Y
623   Записывает в WorkingSolution.at<double>(0, 2) значение InitialRotation.Z
624   Записывает в WorkingSolution.at<double>(0, 3) значение InitialRotation.W
625   Записывает в WorkingSolution.at<double>(0, 4) значение InitialLocation.X
626   Записывает в WorkingSolution.at<double>(0, 5) значение InitialLocation.Y
627   Записывает в WorkingSolution.at<double>(0, 6) значение InitialLocation.Z
630   Объявляет — const double RotationStep = CVarRotationStepValue.GetValueOnGameThread();
631   Объявляет — const double LocationStep = CVarLocationStepValue.GetValueOnGameThread();
632   Объявляет — cv::Mat Step = cv::Mat(1, NumRotationParameters + NumLocationParameters, CV_64FC1);
633   Записывает в Step.at<double>(0, 0) значение RotationStep
634   Записывает в Step.at<double>(0, 1) значение RotationStep
635   Записывает в Step.at<double>(0, 2) значение RotationStep
636   Записывает в Step.at<double>(0, 3) значение RotationStep
637   Записывает в Step.at<double>(0, 4) значение LocationStep
638   Записывает в Step.at<double>(0, 5) значение LocationStep
639   Записывает в Step.at<double>(0, 6) значение LocationStep
641   Вызывает Solver->setInitStep(Step)
643   Объявляет — cv::Ptr<FOptimizeNodalOffsetSolver> SolverFunction = cv::makePtr<FOptimizeNodalOffsetSolver>();
644   Вызывает Solver->setFunction(SolverFunction)
646   Записывает в SolverFunction->FocalLength значение InFocalLength
647   Записывает в SolverFunction->ImageCenter значение InImageCenter
649   Вызывает SolverFunction->CameraPoses.Reserve(NumViews)
650   Вызывает SolverFunction->Points3d.Reserve(NumViews)
651   Вызывает SolverFunction->Points2d.Reserve(NumViews)
653   Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
655     Вызывает SolverFunction->CameraPoses.Add(InCameraPoses[ViewIndex])
656     Вызывает SolverFunction->Points3d.Add(InObjectPoints[ViewIndex])
657     Вызывает SolverFunction->Points2d.Add(InImagePoints[ViewIndex])
660   Объявляет — const double Error = Solver->minimize(WorkingSolution);
662   Объявляет — const FQuat FinalRotation = FQuat(WorkingSolution.at<double>(0, 0), WorkingSolution.at<double>(0, 1), WorkingSolution.at<double>(0, 2), WorkingSolution.at<double>(0, 3)).GetNormalized();
663   Объявляет — const FVector FinalLocation = FVector(WorkingSolution.at<double>(0, 4), WorkingSolution.at<double>(0, 5), WorkingSolution.at<double>(0, 6));
665   Вызывает InOutNodalOffset.SetRotation(FinalRotation)
666   Вызывает InOutNodalOffset.SetLocation(FinalLocation)
668   Возвращает Error
669   Ветка препроцессора — #else
670     Возвращает -1.0
```

<a id="sym-852428"></a>

## ULensDistortionSolverOpenCV::InitCameraIntrinsics

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 675 · function

```
void ULensDistortionSolverOpenCV::InitCameraIntrinsics(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix,bool bUseCanonicalPlaneInit)
```

AST · строки 675–693

```
683 Если (bUseCanonicalPlaneInit)
685   Вызывает UE_LOGF(LogCameraCalibrationSolver, Verbose, "Using homography-based initialization for objects point in a canonical plane")
686   Вызывает InitIntrinsicsFromCanonicalPlane(ObjectPoints, ImagePoints, NumPoints, ImageSize, CameraMatrix)
688 Иначе
690   Вызывает UE_LOGF(LogCameraCalibrationSolver, Verbose, "Using 3D point initialization for object points in general world coordinates")
691   Вызывает InitIntrinsicsFrom3DPoints(ObjectPoints, ImagePoints, NumPoints, ImageSize, CameraMatrix)
```

<a id="sym-852429"></a>

## ULensDistortionSolverOpenCV::InitIntrinsicsFromCanonicalPlane

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 695 · function

```
void ULensDistortionSolverOpenCV::InitIntrinsicsFromCanonicalPlane(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix)
```

AST · строки 695–836

```
703 Объявляет — const int NumImages = NumPoints.cols;
705 Объявляет — const double Cx = (ImageSize.width - 1) * 0.5;
706 Объявляет — const double Cy = (ImageSize.height - 1) * 0.5;
709 Объявляет — std::vector<double> ValidMatrixARows;
710 Объявляет — std::vector<double> ValidVecBRows;
711 Вызывает ValidMatrixARows.reserve(2 * NumImages * 2)
712 Вызывает ValidVecBRows.reserve(2 * NumImages)
715 Объявляет — int ObjectPointsIndex = 0;
716 Объявляет — int ValidImageCount = 0;
717 Цикл — for (int ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
719   Объявляет — const int NumImagePoints = NumPoints.ptr<int>()[ImageIndex];
721   Объявляет — const cv::Mat ObjectPointsInImage = ObjectPoints.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints);
722   Объявляет — const cv::Mat ImagePointsInImage = ImagePoints.colRange(ObjectPointsIndex, ObjectPointsIndex + NumImagePoints);
724   Обновляет ObjectPointsIndex операцией += с NumImagePoints
726   Объявляет — cv::Mat HomographyMat = cv::findHomography(ObjectPointsInImage, ImagePointsInImage);
728   Если (HomographyMat.empty() || HomographyMat.rows != 3 || HomographyMat.cols != 3 || HomographyMat.type() != CV_64F)
730     Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "findHomography failed or returned invalid matrix for image %d", ImageIndex)
731     Переходит к следующей итерации — continue;
734   Объявляет — double* Homography = HomographyMat.ptr<double>();
736   Обновляет Homography[0] операцией -= с Homography[6] * Cx
737   Обновляет Homography[1] операцией -= с Homography[7] * Cx
738   Обновляет Homography[2] операцией -= с Homography[8] * Cx
739   Обновляет Homography[3] операцией -= с Homography[6] * Cy
740   Обновляет Homography[4] операцией -= с Homography[7] * Cy
741   Обновляет Homography[5] операцией -= с Homography[8] * Cy
743   Объявляет — double H[3];
744   Объявляет — double V[3];
745   Объявляет — double D1[3];
746   Объявляет — double D2[3];
747   Объявляет — double N[4] = { 0 };
749   Цикл — for (int Index = 0; Index < 3; ++Index)
751     Объявляет — double T0 = Homography[Index * 3];
752     Объявляет — double T1 = Homography[Index * 3 + 1];
754     Записывает в H[Index] значение T0
755     Записывает в V[Index] значение T1
757     Записывает в D1[Index] значение (T0 + T1) * 0.5
758     Записывает в D2[Index] значение (T0 - T1) * 0.5
760     Обновляет N[0] операцией += с H[Index] * H[Index]
761     Обновляет N[1] операцией += с V[Index] * V[Index]
762     Обновляет N[2] операцией += с D1[Index] * D1[Index]
763     Обновляет N[3] операцией += с D2[Index] * D2[Index]
766   Записывает в N[0] значение FMath::InvSqrt(N[0])
767   Записывает в N[1] значение FMath::InvSqrt(N[1])
768   Записывает в N[2] значение FMath::InvSqrt(N[2])
769   Записывает в N[3] значение FMath::InvSqrt(N[3])
771   Цикл — for (int32 Index = 0; Index < 3; ++Index)
773     Обновляет H[Index] операцией *= с N[0]
774     Обновляет V[Index] операцией *= с N[1]
776     Обновляет D1[Index] операцией *= с N[2]
777     Обновляет D2[Index] операцией *= с N[3]
781   Вызывает ValidMatrixARows.push_back(H[0] * V[0])
782   Вызывает ValidMatrixARows.push_back(H[1] * V[1])
783   Вызывает ValidMatrixARows.push_back(D1[0] * D2[0])
784   Вызывает ValidMatrixARows.push_back(D1[1] * D2[1])
786   Вызывает ValidVecBRows.push_back(-H[2] * V[2])
787   Вызывает ValidVecBRows.push_back(-D1[2] * D2[2])
789   Операция — ValidImageCount++
793 Если (ValidImageCount < 2)
795   Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "InitIntrinsicsFromCanonicalPlane: Insufficient valid homographies (%d) for focal length estimation. Need at least 2.", ValidImageCount)
798   Объявляет — const double Fx = ImageSize.width;
799   Объявляет — const double Fy = ImageSize.width;
801   Записывает в CameraMatrix.at<double>(0, 0) значение Fx
802   Записывает в CameraMatrix.at<double>(1, 1) значение Fy
803   Записывает в CameraMatrix.at<double>(0, 2) значение Cx
804   Записывает в CameraMatrix.at<double>(1, 2) значение Cy
805   Завершает вызов без значения
809 Объявляет — cv::Mat MatrixA = cv::Mat(2 * ValidImageCount, 2, CV_64F, ValidMatrixARows.data());
810 Объявляет — cv::Mat VecB = cv::Mat(2 * ValidImageCount, 1, CV_64F, ValidVecBRows.data());
812 Объявляет — double FxFy[2] = { 0 };
813 Объявляет — cv::Mat FxFyMat = cv::Mat(2, 1, CV_64F, FxFy);
815 Вызывает cv::solve(MatrixA, VecB, FxFyMat, cv::DECOMP_NORMAL + cv::DECOMP_SVD)
817 Объявляет — constexpr double MinFocalLength = 1e-6;
819 Если (FxFy[0] < MinFocalLength || FxFy[1] < MinFocalLength)
821   Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "InitIntrinsicsFromPlane2d: FxFy did not have reasonable values: [%f, %f]. ", FxFy[0], FxFy[1] )
825   Записывает в FxFy[0] значение FMath::Max(FxFy[0], MinFocalLength)
826   Записывает в FxFy[1] значение FMath::Max(FxFy[1], MinFocalLength)
829 Объявляет — const double Fx = FMath::Sqrt(FMath::Abs(1.0 / FxFy[0]));
830 Объявляет — const double Fy = FMath::Sqrt(FMath::Abs(1.0 / FxFy[1]));
832 Записывает в CameraMatrix.at<double>(0, 0) значение Fx
833 Записывает в CameraMatrix.at<double>(1, 1) значение Fy
834 Записывает в CameraMatrix.at<double>(0, 2) значение Cx
835 Записывает в CameraMatrix.at<double>(1, 2) значение Cy
```

<a id="sym-852430"></a>

## ULensDistortionSolverOpenCV::InitCameraExtrinsics

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 838 · function

```
void ULensDistortionSolverOpenCV::InitCameraExtrinsics(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & Rotation,cv::Mat & Translation,const ECalibrationFlags SolverFlags,bool bUseCanonicalPlaneInit)
```

AST · строки 838–1033

```
850 Объявляет — const int NumPoints = ObjectPoints.total();
853 Объявляет — cv::Mat ZeroDistortion = cv::Mat::zeros(5, 1, CV_64F);
854 Объявляет — cv::Mat UndistortedPoints = cv::Mat(1, NumPoints, CV_64FC2);
855 Вызывает cv::undistortPoints(ImagePoints, UndistortedPoints, CameraMatrix, ZeroDistortion)
858 Объявляет — cv::Mat ObjectPointAvg = cv::Mat(1, 3, CV_64F, cv::mean(ObjectPoints).val);
861 Объявляет — cv::Mat ObjectPoints3Column = ObjectPoints.reshape(1, NumPoints);
864 Объявляет — constexpr bool bTransposeFirstMatrix = true;
865 Объявляет — cv::Mat MM = cv::Mat(3, 3, CV_64F);
867 Вызывает cv::mulTransposed(ObjectPoints3Column, MM, bTransposeFirstMatrix, ObjectPointAvg)
870 Объявляет — double V[9] = { 0 };
871 Объявляет — cv::Mat MatrixV = cv::Mat(3, 3, CV_64F, V);
873 Объявляет — double W[3] = { 0 };
874 Объявляет — cv::Mat MatrixW = cv::Mat(3, 1, CV_64F, W);
876 Вызывает cv::SVDecomp(MM, MatrixW, cv::noArray(), MatrixV, cv::SVD::MODIFY_A + cv::SVD::FULL_UV)
879 Если (bUseCanonicalPlaneInit)
881   Объявляет — cv::Mat RotationMatrix = MatrixV;
883   Если ((V[2] * V[2] + V[5] * V[5]) < 1e-10)
885     Записывает в RotationMatrix значение cv::Mat::eye(3, 3, CV_64F)
888   Если (cv::determinant(RotationMatrix) < 0)
890     Записывает в RotationMatrix значение RotationMatrix.mul(-1)
893   Записывает в Translation значение -RotationMatrix * ObjectPointAvg.t()
895   Объявляет — cv::Mat TransformedPoints = cv::Mat(1, NumPoints, CV_64FC2);
897   Цикл — for (int PointIndex = 0; PointIndex < NumPoints; PointIndex++)
899     Объявляет — const cv::Point3d& ObjectPoint = ObjectPoints.at<cv::Point3d>(PointIndex);
900     Объявляет — cv::Point2d& TransformedPoint = TransformedPoints.at<cv::Point2d>(PointIndex);
902     Объявляет — const double* RPtr = RotationMatrix.ptr<double>();
903     Объявляет — const double* TPtr = Translation.ptr<double>();
905     Записывает в TransformedPoint.x значение (ObjectPoint.x * RPtr[0]) + (ObjectPoint.y * RPtr[1]) + (ObjectPoint.z * RPtr[2]) + TPtr[0]
906     Записывает в TransformedPoint.y значение (ObjectPoint.x * RPtr[3]) + (ObjectPoint.y * RPtr[4]) + (ObjectPoint.z * RPtr[5]) + TPtr[1]
909   Объявляет — cv::Mat Homography = cv::findHomography(TransformedPoints, UndistortedPoints);
911   Если (cv::checkRange(Homography, true))
913     Объявляет — cv::Mat H1 = Homography.col(0);
914     Объявляет — cv::Mat H2 = Homography.col(1);
915     Объявляет — cv::Mat H3 = Homography.col(2);
917     Объявляет — const double H1Norm = FMath::Max(cv::norm(H1), DBL_EPSILON);
918     Объявляет — const double H2Norm = FMath::Max(cv::norm(H2), DBL_EPSILON);
920     Записывает в H1 значение H1.mul(1.0 / H1Norm)
921     Записывает в H2 значение H2.mul(1.0 / H2Norm)
922     Объявляет — cv::Mat H3Norm = H3.mul(2.0 / (H1Norm + H2Norm));
924     Записывает в H3 значение H1.cross(H2)
926     Записывает в RotationMatrix значение Homography * RotationMatrix
928     Записывает в Translation значение Homography * Translation
929     Обновляет Translation операцией += с H3Norm
931   Иначе
933     Записывает в RotationMatrix значение cv::Mat::eye(3, 3, CV_64F)
934     Вызывает Translation.setTo(cv::Scalar::all(0))
937   Вызывает cv::Rodrigues(RotationMatrix, Rotation)
939 Иначе
941   Вызывает UE_LOGF(LogCameraCalibrationSolver, Verbose, "Initializing extrinsics for non-planar 3D points using solvePnP")
945   Объявляет — cv::Mat ObjectPoints3x1 = ObjectPoints.reshape(1, NumPoints);
948   Объявляет — cv::Mat ImagePoints2x1 = ImagePoints.reshape(2, NumPoints);
950   Защищённый блок — try
952     Объявляет — bool bSolveSuccess = cv::solvePnP( ObjectPoints3x1, // (NumPoints x 3) object points ImagePoints2x1, // (NumPoints x 1, 2-channel) image points CameraMatrix, // 3x3 camera matrix cv::Mat::zeros(5, 1, CV_64F), // No distortion for initial estimate Rotation, // Output: 3x1 rotation vector Translation, // Output: 3x1 translation vector false, // useExtrinsicGuess = false cv::SOLVEPNP_ITERATIVE );
963     Если (!bSolveSuccess)
965       Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "solvePnP failed, using identity pose")
966       Объявляет — cv::Mat RotationMatrix = cv::Mat::eye(3, 3, CV_64F);
967       Вызывает cv::Rodrigues(RotationMatrix, Rotation)
968       Вызывает Translation.setTo(cv::Scalar::all(0))
971     Обработчик исключения — catch (const cv::Exception& e)
973       Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "solvePnP exception: %ls, using identity pose", ANSI_TO_TCHAR(e.what()))
974       Объявляет — cv::Mat RotationMatrix = cv::Mat::eye(3, 3, CV_64F);
975       Вызывает cv::Rodrigues(RotationMatrix, Rotation)
976       Вызывает Translation.setTo(cv::Scalar::all(0))
981 Объявляет — constexpr int NumExtrinsicParams = 6;
982 Объявляет — const int NumErrors = NumPoints * 2;
983 Объявляет — constexpr int MaxIterations = 30;
985 Объявляет — FLevMarqSolver Solver(NumExtrinsicParams, NumErrors, MaxIterations, FLevMarqSolver::ESymmetryMode::UpperToLower);
987 Объявляет — double* SolverParams = Solver.Params.ptr<double>();
989 Записывает в SolverParams[0] значение Rotation.at<double>(0)
990 Записывает в SolverParams[1] значение Rotation.at<double>(1)
991 Записывает в SolverParams[2] значение Rotation.at<double>(2)
993 Записывает в SolverParams[3] значение Translation.at<double>(0)
994 Записывает в SolverParams[4] значение Translation.at<double>(1)
995 Записывает в SolverParams[5] значение Translation.at<double>(2)
997 Цикл с условием — while (true)
999   Объявляет — bool bShouldProceed = Solver.Update();
1000   Объявляет — bool bComputeJacobian = Solver.State == FLevMarqSolver::ESolverState::ComputeJacobian;
1002   Записывает в Rotation.at<double>(0) значение SolverParams[0]
1003   Записывает в Rotation.at<double>(1) значение SolverParams[1]
1004   Записывает в Rotation.at<double>(2) значение SolverParams[2]
1006   Записывает в Translation.at<double>(0) значение SolverParams[3]
1007   Записывает в Translation.at<double>(1) значение SolverParams[4]
1008   Записывает в Translation.at<double>(2) значение SolverParams[5]
1010   Если (!bShouldProceed)
1012     Выходит из ближайшего цикла или switch — break;
1015   Объявляет — cv::Mat ProjectedPoints = Solver.Error.reshape(2, 1);
1018   Объявляет — FTransform TargetPose = FTransform::Identity;
1019   Объявляет — cv::Mat TargetOffsetRotation = cv::Mat::zeros(3, 1, CV_64F);
1020   Объявляет — cv::Mat TargetOffsetTranslation = cv::Mat::zeros(3, 1, CV_64F);
1022   Если (bComputeJacobian)
1024     Вызывает ProjectPoints(LensModel, ObjectPoints, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, ImageSize, ProjectedPoints, Solver.Jacobian, SolverFlags)
1026   Иначе
1028     Вызывает ProjectPoints(LensModel, ObjectPoints, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, ImageSize, ProjectedPoints)
1031   Записывает в ProjectedPoints значение ProjectedPoints - ImagePoints
```

<a id="sym-852431"></a>

## ULensDistortionSolverOpenCV::ProjectPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1035 · function

```
void ULensDistortionSolverOpenCV::ProjectPoints(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & TargetOffsetRotation,const cv::Mat & TargetOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints)
```

AST · строки 1035–1051

```
1048 Объявляет — cv::Mat Jacobian;
1049 Объявляет — const ECalibrationFlags SolverFlags = ECalibrationFlags::None;
1050 Вызывает ProjectPoints(LensModel, ObjectPoints, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, ImageSize, ProjectedPoints, Jacobian, SolverFlags)
```

<a id="sym-852432"></a>

## ULensDistortionSolverOpenCV::ProjectPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1053 · function

```
void ULensDistortionSolverOpenCV::ProjectPoints(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & TargetOffsetRotation,const cv::Mat & TargetOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

AST · строки 1053–1097

```
1069 Если (LensModel == USphericalLensModel::StaticClass())
1071   Вызывает ProjectPointsSpherical( ObjectPoints, TargetPose, TargetOffsetRotation, TargetOffsetTranslation, Rotation, Translation, CameraMatrix, DistCoeffs, ProjectedPoints, Jacobian, SolverFlags)
1084 Иначе
1084   Если (LensModel == UAnamorphicLensModel::StaticClass())
1086     Вызывает ProjectPointsAnamorphic( ObjectPoints, Rotation, Translation, CameraMatrix, DistCoeffs, ImageSize, ProjectedPoints, Jacobian, SolverFlags)
```

<a id="sym-852433"></a>

## ULensDistortionSolverOpenCV::ProjectPointsAnamorphic

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1099 · function

```
void ULensDistortionSolverOpenCV::ProjectPointsAnamorphic(const cv::Mat & ObjectPoints,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

AST · строки 1099–1422

```
1110 Объявляет — const bool bComputeJacobian = !Jacobian.empty();
1113 Объявляет — double R[9];
1114 Объявляет — cv::Mat RotationMatrix = cv::Mat(3, 3, CV_64F, R);
1116 Объявляет — double JacR[27];
1117 Объявляет — cv::Mat RotationJacobian = cv::Mat(3, 9, CV_64F, JacR);
1119 Вызывает cv::Rodrigues(Rotation, RotationMatrix, RotationJacobian)
1121 Объявляет — const double* TranslationVector = Translation.ptr<double>();
1124 Объявляет — const double Fx = CameraMatrix.at<double>(0, 0);
1125 Объявляет — const double Fy = CameraMatrix.at<double>(1, 1);
1126 Объявляет — const double Cx = CameraMatrix.at<double>(0, 2);
1127 Объявляет — const double Cy = CameraMatrix.at<double>(1, 2);
1130 Объявляет — const double* DistortionParams = DistCoeffs.ptr<double>();
1132 Объявляет — const double PixelAspect = DistortionParams[0];
1133 Объявляет — const double CX02 = DistortionParams[1];
1134 Объявляет — const double CX04 = DistortionParams[2];
1135 Объявляет — const double CX22 = DistortionParams[3];
1136 Объявляет — const double CX24 = DistortionParams[4];
1137 Объявляет — const double CX44 = DistortionParams[5];
1138 Объявляет — const double CY02 = DistortionParams[6];
1139 Объявляет — const double CY04 = DistortionParams[7];
1140 Объявляет — const double CY22 = DistortionParams[8];
1141 Объявляет — const double CY24 = DistortionParams[9];
1142 Объявляет — const double CY44 = DistortionParams[10];
1143 Объявляет — const double SqueezeX = DistortionParams[11];
1144 Объявляет — const double SqueezeY = DistortionParams[12];
1145 Объявляет — const double LensRotationDeg = DistortionParams[13];
1148 Объявляет — const double LensRotationRad = LensRotationDeg * (PI / 180.0);
1149 Объявляет — const double CosLensRotation = FMath::Cos(LensRotationRad);
1150 Объявляет — const double SinLensRotation = FMath::Sin(LensRotationRad);
1152 Объявляет — const double FilmbackWidth = ImageSize.width;
1153 Объявляет — const double FilmbackHeight = ImageSize.height;
1155 Объявляет — const double FilmbackRadius = (0.5) * FMath::Sqrt((FilmbackWidth * FilmbackWidth) + (FilmbackHeight * FilmbackHeight));
1157 Объявляет — const int NumPoints = ObjectPoints.total();
1159 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
1161   Объявляет — const cv::Point3d& WorldPoint = ObjectPoints.at<cv::Point3d>(PointIndex);
1162   Объявляет — cv::Point2d& ProjectedPoint = ProjectedPoints.at<cv::Point2d>(PointIndex);
1165   Объявляет — cv::Point3d CameraPoint;
1166   Записывает в CameraPoint.x значение (WorldPoint.x * R[0]) + (WorldPoint.y * R[1]) + (WorldPoint.z * R[2]) + TranslationVector[0]
1167   Записывает в CameraPoint.y значение (WorldPoint.x * R[3]) + (WorldPoint.y * R[4]) + (WorldPoint.z * R[5]) + TranslationVector[1]
1168   Записывает в CameraPoint.z значение (WorldPoint.x * R[6]) + (WorldPoint.y * R[7]) + (WorldPoint.z * R[8]) + TranslationVector[2]
1171   Записывает в CameraPoint.z значение CameraPoint.z ? (1.0 / CameraPoint.z) : 1.0
1173   Обновляет CameraPoint.x операцией *= с CameraPoint.z
1174   Обновляет CameraPoint.y операцией *= с CameraPoint.z
1177   Объявляет — cv::Point2d ImagePoint;
1178   Записывает в ImagePoint.x значение CameraPoint.x * Fx + Cx
1179   Записывает в ImagePoint.y значение CameraPoint.y * Fy + Cy
1182   Объявляет — cv::Point2d DiagNormPoint;
1183   Записывает в DiagNormPoint.x значение (ImagePoint.x - Cx) / FilmbackRadius
1184   Записывает в DiagNormPoint.y значение (ImagePoint.y - Cy) / FilmbackRadius
1187   Объявляет — cv::Point2d RotatedPoint;
1188   Записывает в RotatedPoint.x значение (DiagNormPoint.x * CosLensRotation) + (DiagNormPoint.y * SinLensRotation)
1189   Записывает в RotatedPoint.y значение (DiagNormPoint.y * CosLensRotation) - (DiagNormPoint.x * SinLensRotation)
1192   Записывает в RotatedPoint.x значение RotatedPoint.x / PixelAspect
1195   Объявляет — cv::Point2d DistortedPoint;
1196   Записывает в DistortedPoint.x значение RotatedPoint.x
1197   Записывает в DistortedPoint.y значение RotatedPoint.y
1199   Объявляет — double RadiusSq = 0.0;
1200   Объявляет — double Radius4th = 0.0;
1201   Объявляет — double Angle = 0.0;
1202   Объявляет — double DistortionX = 0.0;
1203   Объявляет — double DistortionY = 0.0;
1204   Объявляет — double CosAngle2 = 0.0;
1205   Объявляет — double CosAngle4 = 0.0;
1206   Цикл — for (int Index = 0; Index < 10; ++Index)
1209     Записывает в RadiusSq значение (DistortedPoint.x * DistortedPoint.x) + (DistortedPoint.y * DistortedPoint.y)
1210     Записывает в Radius4th значение RadiusSq * RadiusSq
1211     Записывает в Angle значение FMath::Atan2(DistortedPoint.y, DistortedPoint.x)
1212     Записывает в CosAngle2 значение FMath::Cos(Angle * 2)
1213     Записывает в CosAngle4 значение FMath::Cos(Angle * 4)
1216     Записывает в DistortionX значение 1 + (CX02 * RadiusSq) + (CX04 * Radius4th) + (CX22 * RadiusSq * CosAngle2) + (CX24 * Radius4th * CosAngle2) + (CX44 * Radius4th * CosAngle4)
1217     Записывает в DistortionY значение 1 + (CY02 * RadiusSq) + (CY04 * Radius4th) + (CY22 * RadiusSq * CosAngle2) + (CY24 * Radius4th * CosAngle2) + (CY44 * Radius4th * CosAngle4)
1220     Записывает в DistortedPoint.x значение (RotatedPoint.x / DistortionX) / SqueezeX
1221     Записывает в DistortedPoint.y значение (RotatedPoint.y / DistortionY) / SqueezeY
1225   Объявляет — cv::Point2d DistortedPointRot;
1226   Записывает в DistortedPointRot.x значение (DistortedPoint.x * CosLensRotation) - (DistortedPoint.y * SinLensRotation)
1227   Записывает в DistortedPointRot.y значение (DistortedPoint.y * CosLensRotation) + (DistortedPoint.x * SinLensRotation)
1230   Записывает в DistortedPointRot.x значение DistortedPointRot.x * PixelAspect
1233   Записывает в ProjectedPoint.x значение (DistortedPointRot.x * FilmbackRadius) + Cx
1234   Записывает в ProjectedPoint.y значение (DistortedPointRot.y * FilmbackRadius) + Cy
1236   Если (bComputeJacobian)
1238     Объявляет — const int JacobianStep = Jacobian.cols;
1240     Объявляет — cv::Mat JacRotation;
1241     Объявляет — cv::Mat JacTranslation;
1242     Объявляет — cv::Mat JacFocalLength;
1243     Объявляет — cv::Mat JacImageCenter;
1244     Объявляет — cv::Mat JacTargetOffsetRotation;
1245     Объявляет — cv::Mat JacTargetOffsetTranslation;
1246     Объявляет — cv::Mat JacDistortion;
1247     Вызывает SubdivideJacobian(Jacobian, JacRotation, JacTranslation, JacFocalLength, JacImageCenter, JacTargetOffsetRotation, JacTargetOffsetTranslation, JacDistortion, SolverFlags)
1249     Если (!JacDistortion.empty())
1251       Объявляет — const double DDistortedPointXDCX02 = (RotatedPoint.x * (-1.0 / (DistortionX * DistortionX)) * (RadiusSq)) / SqueezeX;
1252       Объявляет — const double DDistortedPointXDCX04 = (RotatedPoint.x * (-1.0 / (DistortionX * DistortionX)) * (Radius4th)) / SqueezeX;
1253       Объявляет — const double DDistortedPointXDCX22 = (RotatedPoint.x * (-1.0 / (DistortionX * DistortionX)) * (RadiusSq * CosAngle2)) / SqueezeX;
1254       Объявляет — const double DDistortedPointXDCX24 = (RotatedPoint.x * (-1.0 / (DistortionX * DistortionX)) * (Radius4th * CosAngle2)) / SqueezeX;
1255       Объявляет — const double DDistortedPointXDCX44 = (RotatedPoint.x * (-1.0 / (DistortionX * DistortionX)) * (Radius4th * CosAngle4)) / SqueezeX;
1257       Объявляет — const double DDistortedPointYDCY02 = (RotatedPoint.y * (-1.0 / (DistortionY * DistortionY)) * (RadiusSq)) / SqueezeY;
1258       Объявляет — const double DDistortedPointYDCY04 = (RotatedPoint.y * (-1.0 / (DistortionY * DistortionY)) * (Radius4th)) / SqueezeY;
1259       Объявляет — const double DDistortedPointYDCY22 = (RotatedPoint.y * (-1.0 / (DistortionY * DistortionY)) * (RadiusSq * CosAngle2)) / SqueezeY;
1260       Объявляет — const double DDistortedPointYDCY24 = (RotatedPoint.y * (-1.0 / (DistortionY * DistortionY)) * (Radius4th * CosAngle2)) / SqueezeY;
1261       Объявляет — const double DDistortedPointYDCY44 = (RotatedPoint.y * (-1.0 / (DistortionY * DistortionY)) * (Radius4th * CosAngle4)) / SqueezeY;
1263       Объявляет — double DDistortedPointXDSX = -(RotatedPoint.x / DistortionX) / (SqueezeX * SqueezeX);
1264       Объявляет — double DDistortedPointYDSY = -(RotatedPoint.y / DistortionY) / (SqueezeY * SqueezeY);
1266       Объявляет — double DRotatedPointXDRot = ((DiagNormPoint.x * -SinLensRotation) + (DiagNormPoint.y * CosLensRotation)) * (PI / 180.0) / PixelAspect;
1267       Объявляет — double DRotatedPointYDRot = ((DiagNormPoint.y * -SinLensRotation) - (DiagNormPoint.x * CosLensRotation)) * (PI / 180.0);
1269       Объявляет — double DDistortedPointRotXDRot = ((DRotatedPointXDRot * CosLensRotation - SinLensRotation * (PI / 180.0) * DistortedPoint.x) - (DRotatedPointYDRot * SinLensRotation + CosLensRotation * (PI / 180.0) * DistortedPoint.y)) * PixelAspect;
1270       Объявляет — double DDistortedPointRotYDRot = (DRotatedPointYDRot * CosLensRotation - SinLensRotation * (PI / 180.0) * DistortedPoint.y) + (DRotatedPointXDRot * SinLensRotation + CosLensRotation * (PI / 180.0) * DistortedPoint.x);
1272       Объявляет — double* JacDistortionPtr = JacDistortion.ptr<double>(PointIndex * 2);
1274       Записывает в JacDistortionPtr[0] значение 0
1275       Записывает в JacDistortionPtr[1] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDCX02
1276       Записывает в JacDistortionPtr[2] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDCX04
1277       Записывает в JacDistortionPtr[3] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDCX22
1278       Записывает в JacDistortionPtr[4] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDCX24
1279       Записывает в JacDistortionPtr[5] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDCX44
1280       Записывает в JacDistortionPtr[6] значение 0
1281       Записывает в JacDistortionPtr[7] значение 0
1282       Записывает в JacDistortionPtr[8] значение 0
1283       Записывает в JacDistortionPtr[9] значение 0
1284       Записывает в JacDistortionPtr[10] значение 0
1285       Записывает в JacDistortionPtr[11] значение FilmbackRadius * CosLensRotation * PixelAspect * DDistortedPointXDSX
1286       Записывает в JacDistortionPtr[12] значение 0
1287       Записывает в JacDistortionPtr[13] значение FilmbackRadius * DDistortedPointRotXDRot
1289       Записывает в JacDistortionPtr[JacobianStep + 0] значение 0
1290       Записывает в JacDistortionPtr[JacobianStep + 1] значение 0
1291       Записывает в JacDistortionPtr[JacobianStep + 2] значение 0
1292       Записывает в JacDistortionPtr[JacobianStep + 3] значение 0
1293       Записывает в JacDistortionPtr[JacobianStep + 4] значение 0
1294       Записывает в JacDistortionPtr[JacobianStep + 5] значение 0
1295       Записывает в JacDistortionPtr[JacobianStep + 6] значение FilmbackRadius * CosLensRotation * DDistortedPointYDCY02
1296       Записывает в JacDistortionPtr[JacobianStep + 7] значение FilmbackRadius * CosLensRotation * DDistortedPointYDCY04
1297       Записывает в JacDistortionPtr[JacobianStep + 8] значение FilmbackRadius * CosLensRotation * DDistortedPointYDCY22
1298       Записывает в JacDistortionPtr[JacobianStep + 9] значение FilmbackRadius * CosLensRotation * DDistortedPointYDCY24
1299       Записывает в JacDistortionPtr[JacobianStep + 10] значение FilmbackRadius * CosLensRotation * DDistortedPointYDCY44
1300       Записывает в JacDistortionPtr[JacobianStep + 11] значение 0
1301       Записывает в JacDistortionPtr[JacobianStep + 12] значение FilmbackRadius * CosLensRotation * DDistortedPointYDSY
1302       Записывает в JacDistortionPtr[JacobianStep + 13] значение FilmbackRadius * DDistortedPointRotYDRot
1305     Если (!JacImageCenter.empty())
1307       Объявляет — double* JacImageCenterPtr = JacImageCenter.ptr<double>(PointIndex * 2);
1309       Записывает в JacImageCenterPtr[0] значение 1.0
1310       Записывает в JacImageCenterPtr[1] значение 0.0
1312       Записывает в JacImageCenterPtr[JacobianStep + 0] значение 0.0
1313       Записывает в JacImageCenterPtr[JacobianStep + 1] значение 1.0
1316     Если (!JacFocalLength.empty())
1319       Объявляет — const cv::Point2d DImagePointXDFxFy = { CameraPoint.x, 0.0 };
1320       Объявляет — const cv::Point2d DImagePointYDFxFy = { 0.0, CameraPoint.y };
1323       Объявляет — const cv::Point2d DDiagNormPointXDFxFy = (1.0 / FilmbackRadius) * DImagePointXDFxFy;
1324       Объявляет — const cv::Point2d DDiagNormPointYDFxFy = (1.0 / FilmbackRadius) * DImagePointYDFxFy;
1327       Объявляет — const cv::Point2d DRotatedPointXDFxFy = (DDiagNormPointXDFxFy * CosLensRotation + DDiagNormPointYDFxFy * SinLensRotation) / PixelAspect;
1328       Объявляет — const cv::Point2d DRotatedPointYDFxFy = (DDiagNormPointYDFxFy * CosLensRotation + DDiagNormPointXDFxFy * SinLensRotation);
1331       Объявляет — const cv::Point2d DDistortedPointXDFxFy = (DRotatedPointXDFxFy * CosLensRotation - DRotatedPointYDFxFy * SinLensRotation) * PixelAspect;
1332       Объявляет — const cv::Point2d DDistortedPointYDFxFy = (DRotatedPointYDFxFy * CosLensRotation + DRotatedPointXDFxFy * SinLensRotation);
1335       Объявляет — double* JacFocalLengthPtr = JacFocalLength.ptr<double>(PointIndex * 2);
1337       Записывает в JacFocalLengthPtr[0] значение FilmbackRadius * DDistortedPointXDFxFy.x
1338       Записывает в JacFocalLengthPtr[1] значение FilmbackRadius * DDistortedPointXDFxFy.y
1340       Записывает в JacFocalLengthPtr[JacobianStep + 0] значение FilmbackRadius * DDistortedPointYDFxFy.x
1341       Записывает в JacFocalLengthPtr[JacobianStep + 1] значение FilmbackRadius * DDistortedPointYDFxFy.y
1344     Если (!JacTranslation.empty())
1347       Объявляет — const cv::Point3d DImagePointXDT = { Fx * CameraPoint.z, 0.0, Fx * (-CameraPoint.x * CameraPoint.z) };
1348       Объявляет — const cv::Point3d DImagePointYDT = { 0.0, Fy * CameraPoint.z, Fy * (-CameraPoint.y * CameraPoint.z) };
1351       Объявляет — const cv::Point3d DDiagNormPointXDT = (1.0 / FilmbackRadius) * DImagePointXDT;
1352       Объявляет — const cv::Point3d DDiagNormPointYDT = (1.0 / FilmbackRadius) * DImagePointYDT;
1355       Объявляет — const cv::Point3d DRotatedPointXDT = (DDiagNormPointXDT * CosLensRotation + DDiagNormPointYDT * SinLensRotation) / PixelAspect;
1356       Объявляет — const cv::Point3d DRotatedPointYDT = (DDiagNormPointYDT * CosLensRotation + DDiagNormPointXDT * SinLensRotation);
1359       Объявляет — const cv::Point3d DDistortedPointXDT = (DRotatedPointXDT * CosLensRotation - DRotatedPointYDT * SinLensRotation) * PixelAspect;
1360       Объявляет — const cv::Point3d DDistortedPointYDT = (DRotatedPointYDT * CosLensRotation + DRotatedPointXDT * SinLensRotation);
1363       Объявляет — double* JacTranslationPtr = JacTranslation.ptr<double>(PointIndex * 2);
1365       Записывает в JacTranslationPtr[0] значение FilmbackRadius * DDistortedPointXDT.x
1366       Записывает в JacTranslationPtr[1] значение FilmbackRadius * DDistortedPointXDT.y
1367       Записывает в JacTranslationPtr[2] значение FilmbackRadius * DDistortedPointXDT.z
1369       Записывает в JacTranslationPtr[JacobianStep + 0] значение FilmbackRadius * DDistortedPointYDT.x
1370       Записывает в JacTranslationPtr[JacobianStep + 1] значение FilmbackRadius * DDistortedPointYDT.y
1371       Записывает в JacTranslationPtr[JacobianStep + 2] значение FilmbackRadius * DDistortedPointYDT.z
1374     Если (!JacRotation.empty())
1378       Объявляет — cv::Point3d DCameraPointXDR;
1379       Записывает в DCameraPointXDR.x значение WorldPoint.x * JacR[0] + WorldPoint.y * JacR[1] + WorldPoint.z * JacR[2]
1380       Записывает в DCameraPointXDR.y значение WorldPoint.x * JacR[9] + WorldPoint.y * JacR[10] + WorldPoint.z * JacR[11]
1381       Записывает в DCameraPointXDR.z значение WorldPoint.x * JacR[18] + WorldPoint.y * JacR[19] + WorldPoint.z * JacR[20]
1383       Объявляет — cv::Point3d DCameraPointYDR;
1384       Записывает в DCameraPointYDR.x значение WorldPoint.x * JacR[3] + WorldPoint.y * JacR[4] + WorldPoint.z * JacR[5]
1385       Записывает в DCameraPointYDR.y значение WorldPoint.x* JacR[12] + WorldPoint.y * JacR[13] + WorldPoint.z * JacR[14]
1386       Записывает в DCameraPointYDR.z значение WorldPoint.x* JacR[21] + WorldPoint.y * JacR[22] + WorldPoint.z * JacR[23]
1388       Объявляет — cv::Point3d DCameraPointZDR;
1389       Записывает в DCameraPointZDR.x значение WorldPoint.x* JacR[6] + WorldPoint.y * JacR[7] + WorldPoint.z * JacR[8]
1390       Записывает в DCameraPointZDR.y значение WorldPoint.x* JacR[15] + WorldPoint.y * JacR[16] + WorldPoint.z * JacR[17]
1391       Записывает в DCameraPointZDR.z значение WorldPoint.x* JacR[24] + WorldPoint.y * JacR[25] + WorldPoint.z * JacR[26]
1394       Объявляет — const cv::Point3d DImagePointXDR = Fx * CameraPoint.z * (DCameraPointXDR - CameraPoint.x * DCameraPointZDR);
1395       Объявляет — const cv::Point3d DImagePointYDR = Fy * CameraPoint.z * (DCameraPointYDR - CameraPoint.y * DCameraPointZDR);
1398       Объявляет — const cv::Point3d DDiagNormPointXDR = (1.0 / FilmbackRadius) * DImagePointXDR;
1399       Объявляет — const cv::Point3d DDiagNormPointYDR = (1.0 / FilmbackRadius) * DImagePointYDR;
1402       Объявляет — const cv::Point3d DRotatedPointXDR = (DDiagNormPointXDR * CosLensRotation + DDiagNormPointYDR * SinLensRotation) / PixelAspect;
1403       Объявляет — const cv::Point3d DRotatedPointYDR = (DDiagNormPointYDR * CosLensRotation + DDiagNormPointXDR * SinLensRotation);
1406       Объявляет — const cv::Point3d DDistortedPointXDR = (DRotatedPointXDR * CosLensRotation - DRotatedPointYDR * SinLensRotation) * PixelAspect;
1407       Объявляет — const cv::Point3d DDistortedPointYDR = (DRotatedPointYDR * CosLensRotation + DRotatedPointXDR * SinLensRotation);
1410       Объявляет — double* JacRotationPtr = JacRotation.ptr<double>(PointIndex * 2);
1412       Записывает в JacRotationPtr[0] значение FilmbackRadius * DDistortedPointXDR.x
1413       Записывает в JacRotationPtr[1] значение FilmbackRadius * DDistortedPointXDR.y
1414       Записывает в JacRotationPtr[2] значение FilmbackRadius * DDistortedPointXDR.z
1416       Записывает в JacRotationPtr[JacobianStep + 0] значение FilmbackRadius * DDistortedPointYDR.x
1417       Записывает в JacRotationPtr[JacobianStep + 1] значение FilmbackRadius * DDistortedPointYDR.y
1418       Записывает в JacRotationPtr[JacobianStep + 2] значение FilmbackRadius * DDistortedPointYDR.z
```

<a id="sym-852434"></a>

## ULensDistortionSolverOpenCV::ProjectPointsSpherical

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1424 · function

```
void ULensDistortionSolverOpenCV::ProjectPointsSpherical(const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & TargetOffsetRotation,const cv::Mat & TargetOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

AST · строки 1424–1816

```
1437 Объявляет — const bool bComputeJacobian = !Jacobian.empty();
1440 Объявляет — double R[9];
1441 Объявляет — cv::Mat RotationMatrix = cv::Mat(3, 3, CV_64F, R);
1443 Объявляет — double JacR[27];
1444 Объявляет — cv::Mat RotationJacobian = cv::Mat(3, 9, CV_64F, JacR);
1446 Вызывает cv::Rodrigues(Rotation, RotationMatrix, RotationJacobian)
1448 Объявляет — const double* TranslationVector = Translation.ptr<double>();
1451 Объявляет — const double Fx = CameraMatrix.at<double>(0, 0);
1452 Объявляет — const double Fy = CameraMatrix.at<double>(1, 1);
1453 Объявляет — const double Cx = CameraMatrix.at<double>(0, 2);
1454 Объявляет — const double Cy = CameraMatrix.at<double>(1, 2);
1457 Объявляет — const double* DistortionParams = DistCoeffs.ptr<double>();
1458 Объявляет — const double K1 = DistortionParams[0];
1459 Объявляет — const double K2 = DistortionParams[1];
1460 Объявляет — const double P1 = DistortionParams[2];
1461 Объявляет — const double P2 = DistortionParams[3];
1462 Объявляет — const double K3 = DistortionParams[4];
1465 Объявляет — double TargetOffsetR[9];
1466 Объявляет — cv::Mat TargetOffsetRotationMatrix = cv::Mat(3, 3, CV_64F, TargetOffsetR);
1468 Объявляет — double TargetOffsetJacR[27];
1469 Объявляет — cv::Mat TargetOffsetRotationJacobian = cv::Mat(3, 9, CV_64F, TargetOffsetJacR);
1471 Вызывает cv::Rodrigues(TargetOffsetRotation, TargetOffsetRotationMatrix, TargetOffsetRotationJacobian)
1473 Объявляет — const double* TargetOffsetT = TargetOffsetTranslation.ptr<double>();
1476 Объявляет — cv::Mat TargetPoseRvec;
1477 Объявляет — cv::Mat TargetPoseTvec;
1478 Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(TargetPose, TargetPoseRvec, TargetPoseTvec)
1481 Объявляет — double TrackerR[9];
1482 Объявляет — cv::Mat TrackerRotationMatrix = cv::Mat(3, 3, CV_64F, TrackerR);
1484 Объявляет — double TrackerJacR[27];
1485 Объявляет — cv::Mat TrackerRotationJacobian = cv::Mat(3, 9, CV_64F, TrackerJacR);
1487 Вызывает cv::Rodrigues(TargetPoseRvec, TrackerRotationMatrix, TrackerRotationJacobian)
1489 Объявляет — const double* TrackerT = TargetPoseTvec.ptr<double>();
1492 Объявляет — cv::Mat InvTargetPoseRvec;
1493 Объявляет — cv::Mat InvTargetPoseTvec;
1494 Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(TargetPose.Inverse(), InvTargetPoseRvec, InvTargetPoseTvec)
1497 Объявляет — double InvTrackerR[9];
1498 Объявляет — cv::Mat InvTrackerRotationMatrix = cv::Mat(3, 3, CV_64F, InvTrackerR);
1500 Объявляет — double InvTrackerJacR[27];
1501 Объявляет — cv::Mat InvTrackerRotationJacobian = cv::Mat(3, 9, CV_64F, InvTrackerJacR);
1503 Вызывает cv::Rodrigues(InvTargetPoseRvec, InvTrackerRotationMatrix, InvTrackerRotationJacobian)
1505 Объявляет — const double* InvTrackerT = InvTargetPoseTvec.ptr<double>();
1507 Объявляет — const int NumPoints = ObjectPoints.total();
1509 Цикл — for (int PointIndex = 0; PointIndex < NumPoints; PointIndex++)
1511   Объявляет — const cv::Point3d& InputPoint = ObjectPoints.at<cv::Point3d>(PointIndex);
1514   Объявляет — cv::Point3d TargetPoint;
1515   Записывает в TargetPoint.x значение TrackerR[0] * InputPoint.x + TrackerR[1] * InputPoint.y + TrackerR[2] * InputPoint.z + TrackerT[0]
1516   Записывает в TargetPoint.y значение TrackerR[3] * InputPoint.x + TrackerR[4] * InputPoint.y + TrackerR[5] * InputPoint.z + TrackerT[1]
1517   Записывает в TargetPoint.z значение TrackerR[6] * InputPoint.x + TrackerR[7] * InputPoint.y + TrackerR[8] * InputPoint.z + TrackerT[2]
1520   Объявляет — cv::Point3d OffsetPoint;
1521   Записывает в OffsetPoint.x значение TargetOffsetR[0] * TargetPoint.x + TargetOffsetR[1] * TargetPoint.y + TargetOffsetR[2] * TargetPoint.z + TargetOffsetT[0]
1522   Записывает в OffsetPoint.y значение TargetOffsetR[3] * TargetPoint.x + TargetOffsetR[4] * TargetPoint.y + TargetOffsetR[5] * TargetPoint.z + TargetOffsetT[1]
1523   Записывает в OffsetPoint.z значение TargetOffsetR[6] * TargetPoint.x + TargetOffsetR[7] * TargetPoint.y + TargetOffsetR[8] * TargetPoint.z + TargetOffsetT[2]
1526   Объявляет — cv::Point3d WorldPoint;
1527   Записывает в WorldPoint.x значение InvTrackerR[0] * OffsetPoint.x + InvTrackerR[1] * OffsetPoint.y + InvTrackerR[2] * OffsetPoint.z + InvTrackerT[0]
1528   Записывает в WorldPoint.y значение InvTrackerR[3] * OffsetPoint.x + InvTrackerR[4] * OffsetPoint.y + InvTrackerR[5] * OffsetPoint.z + InvTrackerT[1]
1529   Записывает в WorldPoint.z значение InvTrackerR[6] * OffsetPoint.x + InvTrackerR[7] * OffsetPoint.y + InvTrackerR[8] * OffsetPoint.z + InvTrackerT[2]
1531   Объявляет — cv::Point3d CameraPoint;
1532   Записывает в CameraPoint.x значение R[0] * WorldPoint.x + R[1] * WorldPoint.y + R[2] * WorldPoint.z + TranslationVector[0]
1533   Записывает в CameraPoint.y значение R[3] * WorldPoint.x + R[4] * WorldPoint.y + R[5] * WorldPoint.z + TranslationVector[1]
1534   Записывает в CameraPoint.z значение R[6] * WorldPoint.x + R[7] * WorldPoint.y + R[8] * WorldPoint.z + TranslationVector[2]
1537   Записывает в CameraPoint.z значение CameraPoint.z ? (1.0 / CameraPoint.z) : 1.0
1539   Обновляет CameraPoint.x операцией *= с CameraPoint.z
1540   Обновляет CameraPoint.y операцией *= с CameraPoint.z
1542   Объявляет — const double R2 = CameraPoint.x * CameraPoint.x + CameraPoint.y * CameraPoint.y;
1543   Объявляет — const double R4 = R2 * R2;
1544   Объявляет — const double R6 = R4 * R2;
1546   Объявляет — const double A1 = 2 * CameraPoint.x * CameraPoint.y;
1547   Объявляет — const double A2 = R2 + 2 * CameraPoint.x * CameraPoint.x;
1548   Объявляет — const double A3 = R2 + 2 * CameraPoint.y * CameraPoint.y;
1550   Объявляет — const double Radial = 1 + K1 * R2 + K2 * R4 + K3 * R6;
1551   Объявляет — const double TangentialX = (P1 * A1) + (P2 * A2);
1552   Объявляет — const double TangentialY = (P1 * A3) + (P2 * A1);
1554   Объявляет — cv::Point2d DistortedPoint;
1555   Записывает в DistortedPoint.x значение (CameraPoint.x * Radial) + TangentialX
1556   Записывает в DistortedPoint.y значение (CameraPoint.y * Radial) + TangentialY
1558   Объявляет — cv::Point2d& ProjectedPoint = ProjectedPoints.at<cv::Point2d>(PointIndex);
1559   Записывает в ProjectedPoint.x значение DistortedPoint.x * Fx + Cx
1560   Записывает в ProjectedPoint.y значение DistortedPoint.y * Fy + Cy
1562   Если (bComputeJacobian)
1564     Объявляет — const int JacobianStep = Jacobian.cols;
1566     Объявляет — cv::Mat JacRotation;
1567     Объявляет — cv::Mat JacTranslation;
1568     Объявляет — cv::Mat JacFocalLength;
1569     Объявляет — cv::Mat JacImageCenter;
1570     Объявляет — cv::Mat JacTargetOffsetRotation;
1571     Объявляет — cv::Mat JacTargetOffsetTranslation;
1572     Объявляет — cv::Mat JacDistortion;
1573     Вызывает SubdivideJacobian(Jacobian, JacRotation, JacTranslation, JacFocalLength, JacImageCenter, JacTargetOffsetRotation, JacTargetOffsetTranslation, JacDistortion, SolverFlags)
1575     Если (!JacImageCenter.empty())
1577       Объявляет — double* JacImageCenterPtr = JacImageCenter.ptr<double>(PointIndex * 2);
1579       Записывает в JacImageCenterPtr[0] значение 1
1580       Записывает в JacImageCenterPtr[1] значение 0
1582       Записывает в JacImageCenterPtr[JacobianStep + 0] значение 0
1583       Записывает в JacImageCenterPtr[JacobianStep + 1] значение 1
1586     Если (!JacFocalLength.empty())
1588       Объявляет — double* JacFocalLengthPtr = JacFocalLength.ptr<double>(PointIndex * 2);
1590       Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixAspectRatio))
1592         Объявляет — double PixelAspect = Fx / Fy;
1593         Записывает в JacFocalLengthPtr[0] значение 0
1594         Записывает в JacFocalLengthPtr[1] значение DistortedPoint.x * PixelAspect
1596       Иначе
1598         Записывает в JacFocalLengthPtr[0] значение DistortedPoint.x
1599         Записывает в JacFocalLengthPtr[1] значение 0
1602       Записывает в JacFocalLengthPtr[JacobianStep + 0] значение 0
1603       Записывает в JacFocalLengthPtr[JacobianStep + 1] значение DistortedPoint.y
1606     Если (!JacDistortion.empty())
1608       Объявляет — double* JacDistortionPtr = JacDistortion.ptr<double>(PointIndex * 2);
1610       Записывает в JacDistortionPtr[0] значение Fx * CameraPoint.x * R2
1611       Записывает в JacDistortionPtr[1] значение Fx * CameraPoint.x * R4
1612       Записывает в JacDistortionPtr[2] значение Fx * A1
1613       Записывает в JacDistortionPtr[3] значение Fx * A2
1614       Записывает в JacDistortionPtr[4] значение Fx * CameraPoint.x * R6
1616       Записывает в JacDistortionPtr[JacobianStep + 0] значение Fy * CameraPoint.y * R2
1617       Записывает в JacDistortionPtr[JacobianStep + 1] значение Fy * CameraPoint.y * R4
1618       Записывает в JacDistortionPtr[JacobianStep + 2] значение Fy * A3
1619       Записывает в JacDistortionPtr[JacobianStep + 3] значение Fy * A1
1620       Записывает в JacDistortionPtr[JacobianStep + 4] значение Fy * CameraPoint.y * R6
1623     Если (!JacTranslation.empty())
1626       Объявляет — cv::Point3d DCameraPointXDT;
1627       Записывает в DCameraPointXDT.x значение CameraPoint.z
1628       Записывает в DCameraPointXDT.y значение 0
1629       Записывает в DCameraPointXDT.z значение -CameraPoint.x * CameraPoint.z
1631       Объявляет — cv::Point3d DCameraPointYDT;
1632       Записывает в DCameraPointYDT.x значение 0
1633       Записывает в DCameraPointYDT.y значение CameraPoint.z
1634       Записывает в DCameraPointYDT.z значение -CameraPoint.y * CameraPoint.z
1637       Объявляет — const cv::Point3d DR2DT = (2 * CameraPoint.x * DCameraPointXDT) + (2 * CameraPoint.y * DCameraPointYDT);
1640       Объявляет — const cv::Point3d DRadialDT = (K1 * DR2DT) + (2 * K2 * R2 * DR2DT) + (3 * K3 * R4 * DR2DT);
1643       Объявляет — const cv::Point3d DA1DT = 2 * (CameraPoint.x * DCameraPointYDT + CameraPoint.y * DCameraPointXDT);
1646       Объявляет — const cv::Point3d DDistortedPointXDT = (DCameraPointXDT * Radial) + (CameraPoint.x * DRadialDT) + (P1 * DA1DT) + (P2 * (DR2DT + 4 * CameraPoint.x * DCameraPointXDT));
1647       Объявляет — const cv::Point3d DDistortedPointYDT = (DCameraPointYDT * Radial) + (CameraPoint.y * DRadialDT) + (P2 * DA1DT) + (P1 * (DR2DT + 4 * CameraPoint.y * DCameraPointYDT));
1650       Объявляет — double* JacTranslationPtr = JacTranslation.ptr<double>(PointIndex * 2);
1652       Записывает в JacTranslationPtr[0] значение Fx * DDistortedPointXDT.x
1653       Записывает в JacTranslationPtr[1] значение Fx * DDistortedPointXDT.y
1654       Записывает в JacTranslationPtr[2] значение Fx * DDistortedPointXDT.z
1656       Записывает в JacTranslationPtr[JacobianStep + 0] значение Fy * DDistortedPointYDT.x
1657       Записывает в JacTranslationPtr[JacobianStep + 1] значение Fy * DDistortedPointYDT.y
1658       Записывает в JacTranslationPtr[JacobianStep + 2] значение Fy * DDistortedPointYDT.z
1661     Если (!JacRotation.empty())
1665       Объявляет — cv::Point3d DCameraPointXDR;
1666       Записывает в DCameraPointXDR.x значение WorldPoint.x * JacR[0] + WorldPoint.y * JacR[1] + WorldPoint.z * JacR[2]
1667       Записывает в DCameraPointXDR.y значение WorldPoint.x * JacR[9] + WorldPoint.y * JacR[10] + WorldPoint.z * JacR[11]
1668       Записывает в DCameraPointXDR.z значение WorldPoint.x * JacR[18] + WorldPoint.y * JacR[19] + WorldPoint.z * JacR[20]
1670       Объявляет — cv::Point3d DCameraPointYDR;
1671       Записывает в DCameraPointYDR.x значение WorldPoint.x * JacR[3] + WorldPoint.y * JacR[4] + WorldPoint.z * JacR[5]
1672       Записывает в DCameraPointYDR.y значение WorldPoint.x * JacR[12] + WorldPoint.y * JacR[13] + WorldPoint.z * JacR[14]
1673       Записывает в DCameraPointYDR.z значение WorldPoint.x * JacR[21] + WorldPoint.y * JacR[22] + WorldPoint.z * JacR[23]
1675       Объявляет — cv::Point3d DCameraPointZDR;
1676       Записывает в DCameraPointZDR.x значение WorldPoint.x * JacR[6] + WorldPoint.y * JacR[7] + WorldPoint.z * JacR[8]
1677       Записывает в DCameraPointZDR.y значение WorldPoint.x * JacR[15] + WorldPoint.y * JacR[16] + WorldPoint.z * JacR[17]
1678       Записывает в DCameraPointZDR.z значение WorldPoint.x * JacR[24] + WorldPoint.y * JacR[25] + WorldPoint.z * JacR[26]
1681       Объявляет — const cv::Point3d DImagePointXDR = CameraPoint.z * (DCameraPointXDR - CameraPoint.x * DCameraPointZDR);
1682       Объявляет — const cv::Point3d DImagePointYDR = CameraPoint.z * (DCameraPointYDR - CameraPoint.y * DCameraPointZDR);
1685       Объявляет — const cv::Point3d DR2DR = 2 * ((CameraPoint.x * DImagePointXDR) + (CameraPoint.y * DImagePointYDR));
1688       Объявляет — const cv::Point3d DRadialDR = DR2DR * (K1 + (2 * K2 * R2) + (3 * K3 * R4));
1691       Объявляет — const cv::Point3d DA1DR = 2 * ((CameraPoint.x * DImagePointYDR) + (CameraPoint.y * DImagePointXDR));
1694       Объявляет — const cv::Point3d DDistortedPointXDR = (DImagePointXDR * Radial) + (CameraPoint.x * DRadialDR) + (P1 * DA1DR) + (P2 * (DR2DR + 4 * CameraPoint.x * DImagePointXDR));
1695       Объявляет — const cv::Point3d DDistortedPointYDR = (DImagePointYDR * Radial) + (CameraPoint.y * DRadialDR) + (P2 * DA1DR) + (P1 * (DR2DR + 4 * CameraPoint.y * DImagePointYDR));
1698       Объявляет — double* JacRotationPtr = JacRotation.ptr<double>(PointIndex * 2);
1700       Записывает в JacRotationPtr[0] значение Fx * DDistortedPointXDR.x
1701       Записывает в JacRotationPtr[1] значение Fx * DDistortedPointXDR.y
1702       Записывает в JacRotationPtr[2] значение Fx * DDistortedPointXDR.z
1704       Записывает в JacRotationPtr[JacobianStep + 0] значение Fy * DDistortedPointYDR.x
1705       Записывает в JacRotationPtr[JacobianStep + 1] значение Fy * DDistortedPointYDR.y
1706       Записывает в JacRotationPtr[JacobianStep + 2] значение Fy * DDistortedPointYDR.z
1709     Если (!JacTargetOffsetTranslation.empty())
1711       Объявляет — cv::Point3d DWorldPointXDT;
1712       Записывает в DWorldPointXDT.x значение InvTrackerR[0]
1713       Записывает в DWorldPointXDT.y значение InvTrackerR[1]
1714       Записывает в DWorldPointXDT.z значение InvTrackerR[2]
1716       Объявляет — cv::Point3d DWorldPointYDT;
1717       Записывает в DWorldPointYDT.x значение InvTrackerR[3]
1718       Записывает в DWorldPointYDT.y значение InvTrackerR[4]
1719       Записывает в DWorldPointYDT.z значение InvTrackerR[5]
1721       Объявляет — cv::Point3d DWorldPointZDT;
1722       Записывает в DWorldPointZDT.x значение InvTrackerR[6]
1723       Записывает в DWorldPointZDT.y значение InvTrackerR[7]
1724       Записывает в DWorldPointZDT.z значение InvTrackerR[8]
1726       Объявляет — cv::Point3d DCameraPointXDT = R[0] * DWorldPointXDT + R[1] * DWorldPointYDT + R[2] * DWorldPointZDT;
1726       Операция — ;
1727       Объявляет — cv::Point3d DCameraPointYDT = R[3] * DWorldPointXDT + R[4] * DWorldPointYDT + R[5] * DWorldPointZDT;
1728       Объявляет — cv::Point3d DCameraPointZDT = R[6] * DWorldPointXDT + R[7] * DWorldPointYDT + R[8] * DWorldPointZDT;
1731       Объявляет — const cv::Point3d DImagePointXDT = CameraPoint.z * (DCameraPointXDT - CameraPoint.x * DCameraPointZDT);
1732       Объявляет — const cv::Point3d DImagePointYDT = CameraPoint.z * (DCameraPointYDT - CameraPoint.y * DCameraPointZDT);
1735       Объявляет — const cv::Point3d DR2DT= 2 * ((CameraPoint.x * DImagePointXDT) + (CameraPoint.y * DImagePointYDT));
1738       Объявляет — const cv::Point3d DRadialDT = DR2DT * (K1 + (2 * K2 * R2) + (3 * K3 * R4));
1741       Объявляет — const cv::Point3d DA1DT = 2 * ((CameraPoint.x * DImagePointYDT) + (CameraPoint.y * DImagePointXDT));
1744       Объявляет — const cv::Point3d DDistortedPointXDT = (DImagePointXDT * Radial) + (CameraPoint.x * DRadialDT) + (P1 * DA1DT) + (P2 * (DR2DT + 4 * CameraPoint.x * DImagePointXDT));
1745       Объявляет — const cv::Point3d DDistortedPointYDT = (DImagePointYDT * Radial) + (CameraPoint.y * DRadialDT) + (P2 * DA1DT) + (P1 * (DR2DT + 4 * CameraPoint.y * DImagePointYDT));
1748       Объявляет — double* JacTargetOffsetTranslationPtr = JacTargetOffsetTranslation.ptr<double>(PointIndex * 2);
1750       Записывает в JacTargetOffsetTranslationPtr[0] значение Fx * DDistortedPointXDT.x
1751       Записывает в JacTargetOffsetTranslationPtr[1] значение Fx * DDistortedPointXDT.y
1752       Записывает в JacTargetOffsetTranslationPtr[2] значение Fx * DDistortedPointXDT.z
1754       Записывает в JacTargetOffsetTranslationPtr[JacobianStep + 0] значение Fy * DDistortedPointYDT.x
1755       Записывает в JacTargetOffsetTranslationPtr[JacobianStep + 1] значение Fy * DDistortedPointYDT.y
1756       Записывает в JacTargetOffsetTranslationPtr[JacobianStep + 2] значение Fy * DDistortedPointYDT.z
1759     Если (!JacTargetOffsetRotation.empty())
1761       Объявляет — cv::Point3d DOffsetPointXDR;
1762       Записывает в DOffsetPointXDR.x значение TargetPoint.x * TargetOffsetJacR[0] + TargetPoint.y * TargetOffsetJacR[1] + TargetPoint.z * TargetOffsetJacR[2]
1763       Записывает в DOffsetPointXDR.y значение TargetPoint.x * TargetOffsetJacR[9] + TargetPoint.y * TargetOffsetJacR[10] + TargetPoint.z * TargetOffsetJacR[11]
1764       Записывает в DOffsetPointXDR.z значение TargetPoint.x * TargetOffsetJacR[18] + TargetPoint.y * TargetOffsetJacR[19] + TargetPoint.z * TargetOffsetJacR[20]
1766       Объявляет — cv::Point3d DOffsetPointYDR;
1767       Записывает в DOffsetPointYDR.x значение TargetPoint.x * TargetOffsetJacR[3] + TargetPoint.y * TargetOffsetJacR[4] + TargetPoint.z * TargetOffsetJacR[5]
1768       Записывает в DOffsetPointYDR.y значение TargetPoint.x * TargetOffsetJacR[12] + TargetPoint.y * TargetOffsetJacR[13] + TargetPoint.z * TargetOffsetJacR[14]
1769       Записывает в DOffsetPointYDR.z значение TargetPoint.x * TargetOffsetJacR[21] + TargetPoint.y * TargetOffsetJacR[22] + TargetPoint.z * TargetOffsetJacR[23]
1771       Объявляет — cv::Point3d DOffsetPointZDR;
1772       Записывает в DOffsetPointZDR.x значение TargetPoint.x * TargetOffsetJacR[6] + TargetPoint.y * TargetOffsetJacR[7] + TargetPoint.z * TargetOffsetJacR[8]
1773       Записывает в DOffsetPointZDR.y значение TargetPoint.x * TargetOffsetJacR[15] + TargetPoint.y * TargetOffsetJacR[16] + TargetPoint.z * TargetOffsetJacR[17]
1774       Записывает в DOffsetPointZDR.z значение TargetPoint.x * TargetOffsetJacR[24] + TargetPoint.y * TargetOffsetJacR[25] + TargetPoint.z * TargetOffsetJacR[26]
1776       Объявляет — cv::Point3d DWorldPointXDR = InvTrackerR[0] * DOffsetPointXDR + InvTrackerR[1] * DOffsetPointYDR + InvTrackerR[2] * DOffsetPointZDR;
1777       Объявляет — cv::Point3d DWorldPointYDR = InvTrackerR[3] * DOffsetPointXDR + InvTrackerR[4] * DOffsetPointYDR + InvTrackerR[5] * DOffsetPointZDR;
1778       Объявляет — cv::Point3d DWorldPointZDR = InvTrackerR[6] * DOffsetPointXDR + InvTrackerR[7] * DOffsetPointYDR + InvTrackerR[8] * DOffsetPointZDR;
1782       Объявляет — cv::Point3d DCameraPointXDR = R[0] * DWorldPointXDR + R[1] * DWorldPointYDR + R[2] * DWorldPointZDR;
1783       Объявляет — cv::Point3d DCameraPointYDR = R[3] * DWorldPointXDR + R[4] * DWorldPointYDR + R[5] * DWorldPointZDR;
1784       Объявляет — cv::Point3d DCameraPointZDR = R[6] * DWorldPointXDR + R[7] * DWorldPointYDR + R[8] * DWorldPointZDR;
1787       Объявляет — const cv::Point3d DImagePointXDR = CameraPoint.z * (DCameraPointXDR - CameraPoint.x * DCameraPointZDR);
1788       Объявляет — const cv::Point3d DImagePointYDR = CameraPoint.z * (DCameraPointYDR - CameraPoint.y * DCameraPointZDR);
1791       Объявляет — const cv::Point3d DR2DR = 2 * ((CameraPoint.x * DImagePointXDR) + (CameraPoint.y * DImagePointYDR));
1794       Объявляет — const cv::Point3d DRadialDR = DR2DR * (K1 + (2 * K2 * R2) + (3 * K3 * R4));
1797       Объявляет — const cv::Point3d DA1DR = 2 * ((CameraPoint.x * DImagePointYDR) + (CameraPoint.y * DImagePointXDR));
1800       Объявляет — const cv::Point3d DDistortedPointXDR = (DImagePointXDR * Radial) + (CameraPoint.x * DRadialDR) + (P1 * DA1DR) + (P2 * (DR2DR + 4 * CameraPoint.x * DImagePointXDR));
1801       Объявляет — const cv::Point3d DDistortedPointYDR = (DImagePointYDR * Radial) + (CameraPoint.y * DRadialDR) + (P2 * DA1DR) + (P1 * (DR2DR + 4 * CameraPoint.y * DImagePointYDR));
1804       Объявляет — double* JacTargetOffsetRotationPtr = JacTargetOffsetRotation.ptr<double>(PointIndex * 2);
1806       Записывает в JacTargetOffsetRotationPtr[0] значение Fx * DDistortedPointXDR.x
1807       Записывает в JacTargetOffsetRotationPtr[1] значение Fx * DDistortedPointXDR.y
1808       Записывает в JacTargetOffsetRotationPtr[2] значение Fx * DDistortedPointXDR.z
1810       Записывает в JacTargetOffsetRotationPtr[JacobianStep + 0] значение Fy * DDistortedPointYDR.x
1811       Записывает в JacTargetOffsetRotationPtr[JacobianStep + 1] значение Fy * DDistortedPointYDR.y
1812       Записывает в JacTargetOffsetRotationPtr[JacobianStep + 2] значение Fy * DDistortedPointYDR.z
```

<a id="sym-852435"></a>

## ULensDistortionSolverOpenCV::GatherPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1818 · function

```
void ULensDistortionSolverOpenCV::GatherPoints(const TArray<FObjectPoints> & InObjectPointsArray,const TArray<FImagePoints> & InImagePointsArray,cv::Mat & ObjectPointsMat,cv::Mat & ImagePointsMat)
```

AST · строки 1818–1848

```
1824 Объявляет — cv::Point3d* ObjectPointsMatData = ObjectPointsMat.ptr<cv::Point3d>();
1825 Объявляет — cv::Point2d* ImagePointsMatData = ImagePointsMat.ptr<cv::Point2d>();
1827 Объявляет — int TotalPointIndex = 0;
1829 Объявляет — const int NumImages = InObjectPointsArray.Num();
1831 Цикл — for (int ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
1833   Объявляет — const FObjectPoints& CurrentObjectPoints = InObjectPointsArray[ImageIndex];
1834   Объявляет — const FImagePoints& CurrentImagePoints = InImagePointsArray[ImageIndex];
1836   Объявляет — const int NumPointsInImage = CurrentObjectPoints.Points.Num();
1838   Цикл — for (int PointIndex = 0; PointIndex < NumPointsInImage; ++PointIndex)
1840     Объявляет — const FVector ObjectPointCV = FOpenCVHelper::ConvertUnrealToOpenCV(CurrentObjectPoints.Points[PointIndex]);
1841     Записывает в ObjectPointsMatData[TotalPointIndex + PointIndex] значение cv::Point3d(ObjectPointCV.X, ObjectPointCV.Y, ObjectPointCV.Z)
1843     Записывает в ImagePointsMatData[TotalPointIndex + PointIndex] значение cv::Point2d(CurrentImagePoints.Points[PointIndex].X, CurrentImagePoints.Points[PointIndex].Y)
1846   Обновляет TotalPointIndex операцией += с NumPointsInImage
```

<a id="sym-852436"></a>

## ULensDistortionSolverOpenCV::SubdivideJacobian

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1850 · function

```
void ULensDistortionSolverOpenCV::SubdivideJacobian(const cv::Mat & Jacobian,cv::Mat & JacRotation,cv::Mat & JacTranslation,cv::Mat & JacFocalLength,cv::Mat & JacImageCenter,cv::Mat & JacTargetOffsetRotation,cv::Mat & JacTargetOffsetTranslation,cv::Mat & JacDistortion,ECalibrationFlags SolverFlags)
```

AST · строки 1850–1904

```
1861 Объявляет — const bool bComputeJacobian = !Jacobian.empty();
1863 Если (bComputeJacobian)
1865   Если (Jacobian.cols >= 6)
1867     Если (!(EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixExtrinsics)))
1869       Записывает в JacRotation значение cv::Mat(Jacobian.colRange(0, 3))
1870       Записывает в JacTranslation значение cv::Mat(Jacobian.colRange(3, 6))
1874   Если (Jacobian.cols >= 10)
1876     Если (!(EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixFocalLength)))
1878       Записывает в JacFocalLength значение cv::Mat(Jacobian.colRange(6, 8))
1881     Если (!(EnumHasAnyFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint)))
1883       Записывает в JacImageCenter значение cv::Mat(Jacobian.colRange(8, 10))
1887   Объявляет — int DistortionParameterOffset = 10;
1888   Если (EnumHasAnyFlags(SolverFlags, ECalibrationFlags::SolveTargetOffset))
1890     Если (Jacobian.cols >= 16)
1892       Записывает в JacTargetOffsetRotation значение cv::Mat(Jacobian.colRange(10, 13))
1893       Записывает в JacTargetOffsetTranslation значение cv::Mat(Jacobian.colRange(13, 16))
1896     Обновляет DistortionParameterOffset операцией += с 6
1899   Если (Jacobian.cols > DistortionParameterOffset)
1901     Записывает в JacDistortion значение cv::Mat(Jacobian.colRange(DistortionParameterOffset, Jacobian.cols))
```

<a id="sym-852437"></a>

## ULensDistortionSolverOpenCV::FindUniqueCameraPoses

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1906 · function

```
void ULensDistortionSolverOpenCV::FindUniqueCameraPoses(const TArray<FTransform> & InCameraPoses,TArray<FTransform> & OutUniqueCameraPoses,TArray<int32> & OutUniquePoseIndices)
```

AST · строки 1906–1926

```
1908 Объявляет — const int32 NumPoses = InCameraPoses.Num();
1910 Объявляет — FTransform LastCameraPose = InCameraPoses[0];
1911 Объявляет — FTransform CurrentCameraPose;
1912 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
1914   Записывает в CurrentCameraPose значение InCameraPoses[PoseIndex]
1916   Если (!FCameraCalibrationUtils::IsNearlyEqual(LastCameraPose, CurrentCameraPose))
1918     Вызывает OutUniqueCameraPoses.Add(LastCameraPose)
1919     Записывает в LastCameraPose значение CurrentCameraPose
1922   Вызывает OutUniquePoseIndices.Add(OutUniqueCameraPoses.Num())
1925 Вызывает OutUniqueCameraPoses.Add(LastCameraPose)
```

<a id="sym-852438"></a>

## FLevMarqSolver::FLevMarqSolver

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1928 · function

```
FLevMarqSolver::FLevMarqSolver(int NumParamsToSolve,int NumErrors,int NumMaxIterations,ESymmetryMode SymmetryMode)
```

AST · строки 1928–1946

```
1930 Записывает в Params значение cv::Mat(NumParamsToSolve, 1, CV_64F)
1931 Записывает в PreviousParams значение cv::Mat(NumParamsToSolve, 1, CV_64F)
1932 Записывает в Mask значение cv::Mat(NumParamsToSolve, 1, CV_8U, cv::Scalar(1))
1934 Записывает в JacTJac значение cv::Mat::zeros(NumParamsToSolve, NumParamsToSolve, CV_64F)
1935 Записывает в JacTErr значение cv::Mat::zeros(NumParamsToSolve, 1, CV_64F)
1937 Если (NumErrors > 0)
1939   Записывает в Jacobian значение cv::Mat::zeros(NumErrors, NumParamsToSolve, CV_64F)
1940   Записывает в Error значение cv::Mat::zeros(NumErrors, 1, CV_64F)
1943 Записывает в MaxIterations значение FMath::Clamp(NumMaxIterations, 1, 1000)
1945 Записывает в SymmMode значение SymmetryMode
```

<a id="sym-852439"></a>

## FLevMarqSolver::Update

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 1948 · function

```
bool FLevMarqSolver::Update()
```

AST · строки 1948–2004

```
1950 Если (State == ESolverState::Done)
1952   Возвращает false
1955 Если (State == ESolverState::Started)
1957   Записывает в State значение ESolverState::ComputeJacobian
1958   Возвращает true
1961 Если (State == ESolverState::ComputeJacobian)
1963   Записывает в JacTJac значение Jacobian.t() * Jacobian
1964   Записывает в JacTErr значение Jacobian.t() * Error
1966   Вызывает Params.copyTo(PreviousParams)
1968   Вызывает Step()
1970   Если (Iterations == 0)
1972     Записывает в PreviousErrorNorm значение cv::norm(Error, cv::NORM_L2)
1975   Вызывает Error.setTo(cv::Scalar::all(0))
1977   Записывает в State значение ESolverState::CheckError
1978   Возвращает true
1981 Записывает в ErrorNorm значение cv::norm(Error, cv::NORM_L2)
1982 Если (ErrorNorm > PreviousErrorNorm)
1984   Если (++LambdaLog10 <= 16)
1986     Вызывает Step()
1987     Вызывает Error.setTo(cv::Scalar::all(0))
1988     Записывает в State значение ESolverState::CheckError
1989     Возвращает true
1993 Записывает в LambdaLog10 значение MAX(LambdaLog10 - 1, -16)
1994 Если (++Iterations >= MaxIterations || cv::norm(Params, PreviousParams, cv::NORM_L2 | cv::NORM_RELATIVE) < DBL_EPSILON)
1996   Записывает в State значение ESolverState::Done
1997   Возвращает false
2000 Записывает в PreviousErrorNorm значение ErrorNorm
2001 Вызывает Jacobian.setTo(cv::Scalar::all(0))
2002 Записывает в State значение ESolverState::ComputeJacobian
2003 Возвращает true
```

<a id="sym-852440"></a>

## FLevMarqSolver::UpdateAlt

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2006 · function

```
bool FLevMarqSolver::UpdateAlt()
```

AST · строки 2006–2052

```
2008 Если (State == ESolverState::Done)
2010   Возвращает false
2013 Если (State == ESolverState::Started)
2015   Записывает в State значение ESolverState::ComputeJacobian
2016   Возвращает true
2019 Если (State == ESolverState::ComputeJacobian)
2021   Вызывает Params.copyTo(PreviousParams)
2022   Вызывает Step()
2023   Записывает в PreviousErrorNorm значение ErrorNorm
2024   Записывает в ErrorNorm значение 0
2025   Записывает в State значение ESolverState::CheckError
2026   Возвращает true
2029 Если (ErrorNorm > PreviousErrorNorm)
2031   Если (++LambdaLog10 <= 16)
2033     Вызывает Step()
2034     Записывает в ErrorNorm значение 0
2035     Записывает в State значение ESolverState::CheckError
2036     Возвращает true
2040 Записывает в LambdaLog10 значение MAX(LambdaLog10 - 1, -16)
2041 Если (++Iterations >= MaxIterations || cv::norm(Params, PreviousParams, cv::NORM_L2 | cv::NORM_RELATIVE) < DBL_EPSILON)
2043   Записывает в State значение ESolverState::Done
2044   Возвращает false
2047 Записывает в PreviousErrorNorm значение ErrorNorm
2048 Вызывает JacTJac.setTo(cv::Scalar::all(0))
2049 Вызывает JacTErr.setTo(cv::Scalar::all(0))
2050 Записывает в State значение ESolverState::ComputeJacobian
2051 Возвращает true
```

<a id="sym-852441"></a>

## FLevMarqSolver::SubMatrix

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2054 · function

```
void FLevMarqSolver::SubMatrix(const cv::Mat & Src,cv::Mat & Dst,const cv::Mat & Cols,const cv::Mat & Rows)
```

AST · строки 2054–2076

```
2056 Объявляет — int NumNonZerosCols = cv::countNonZero(Cols);
2057 Объявляет — cv::Mat tmp(Src.rows, NumNonZerosCols, CV_64FC1);
2059 Цикл — for (int i = 0, Index = 0; i < Cols.total(); i++)
2061   Если (Cols.at<uchar>(i))
2063     Вызывает Src.col(i).copyTo(tmp.col(Index++))
2067 Объявляет — int NumNonZeroRows = cv::countNonZero(Rows);
2068 Вызывает Dst.create(NumNonZeroRows, NumNonZerosCols, CV_64FC1)
2069 Цикл — for (int i = 0, Index = 0; i < Rows.total(); i++)
2071   Если (Rows.at<uchar>(i))
2073     Вызывает tmp.row(i).copyTo(Dst.row(Index++))
```

<a id="sym-852442"></a>

## FLevMarqSolver::Step

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2078 · function

```
void FLevMarqSolver::Step()
```

AST · строки 2078–2108

```
2080 Если (cv::countNonZero(Mask) == 0)
2082   Завершает вызов без значения
2085 Объявляет — cv::Mat SubJtJ;
2086 Вызывает SubMatrix(JacTJac, SubJtJ, Mask, Mask)
2088 Объявляет — cv::Mat SubJtErr;
2089 Вызывает SubMatrix(JacTErr, SubJtErr, cv::Mat::ones(1, 1, CV_8U), Mask)
2091 Объявляет — bool bLowerToUpper = !(SymmMode == ESymmetryMode::LowerToUpper);
2092 Вызывает cv::completeSymm(SubJtJ, bLowerToUpper)
2094 Объявляет — const double Lambda = FMath::Exp(LambdaLog10 * FMath::Loge(10.0));
2095 Обновляет SubJtJ.diag() операцией *= с 1.0 + Lambda
2097 Объявляет — cv::Mat NonZeroParams;
2098 Вызывает cv::solve(SubJtJ, SubJtErr, NonZeroParams, cv::DECOMP_SVD)
2100 Объявляет — int NonZeroParamIndex = 0;
2101 Объявляет — int NumParamsToSolve = Params.rows;
2103 Цикл — for (int ParamIndex = 0; ParamIndex < NumParamsToSolve; ++ParamIndex)
2105   Объявляет — bool bNonZero = (Mask.at<uchar>(ParamIndex) == 1);
2106   Записывает в Params.at<double>(ParamIndex) значение PreviousParams.at<double>(ParamIndex) - (bNonZero ? NonZeroParams.at<double>(NonZeroParamIndex++) : 0)
```

<a id="sym-852443"></a>

## FOptimizeNodalOffsetSolver::getDims

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2110 · function

```
int FOptimizeNodalOffsetSolver::getDims() const
```

AST · строки 2110–2115

```
2112 Объявляет — constexpr int32 NumRotationParameters = 4;
2113 Объявляет — constexpr int32 NumLocationParameters = 3;
2114 Возвращает NumRotationParameters + NumLocationParameters
```

<a id="sym-852444"></a>

## FOptimizeNodalOffsetSolver::calc

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2117 · function

```
double FOptimizeNodalOffsetSolver::calc(const double * x) const
```

AST · строки 2117–2157

```
2120 Объявляет — const FQuat Rotation = FQuat(x[0], x[1], x[2], x[3]).GetNormalized();
2121 Объявляет — const FVector Location = FVector(x[4], x[5], x[6]);
2123 Вызывает UE_LOGF(LogCameraCalibrationSolver, VeryVerbose, "Nodal Offset Candidate:  Rotation: (%lf, %lf, %lf, %lf)  Location: (%lf, %lf, %lf)", Rotation.X, Rotation.Y, Rotation.Z, Rotation.W, Location.X, Location.Y, Location.Z)
2126 Объявляет — FTransform NodalOffsetCandidate;
2129 Вызывает NodalOffsetCandidate.SetRotation(Rotation)
2130 Вызывает NodalOffsetCandidate.SetLocation(Location)
2132 Объявляет — double ReprojectionErrorTotal = 0.0;
2133 Объявляет — int32 NumTotalPoints = 0;
2135 Объявляет — const int32 NumCameraViews = CameraPoses.Num();
2136 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumCameraViews; ++ViewIndex)
2138   Объявляет — const FTransform& CameraPose = CameraPoses[ViewIndex];
2139   Объявляет — const TArray<FVector>& ObjectPoints = Points3d[ViewIndex];
2140   Объявляет — const TArray<FVector2f>& ImagePoints = Points2d[ViewIndex];
2143   Объявляет — const FTransform OptimalCameraPose = NodalOffsetCandidate * CameraPose;
2146   Объявляет — double ViewError = FOpenCVHelper::ComputeReprojectionError(ObjectPoints, ImagePoints, FocalLength, ImageCenter, OptimalCameraPose);
2147   Обновляет ReprojectionErrorTotal операцией += с ViewError
2149   Обновляет NumTotalPoints операцией += с ImagePoints.Num()
2152 Объявляет — const double RootMeanSquareError = FMath::Sqrt(ReprojectionErrorTotal / NumTotalPoints);
2154 Вызывает UE_LOGF(LogCameraCalibrationSolver, VeryVerbose, "Reprojection Error: %lf", RootMeanSquareError)
2156 Возвращает RootMeanSquareError
```

<a id="sym-852445"></a>

## ULensDistortionSolverOpenCV::CanUseHomographyInitialization

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2159 · function

```
bool ULensDistortionSolverOpenCV::CanUseHomographyInitialization(const cv::Mat & ObjectPoints,double StdDevTolerance)
```

AST · строки 2159–2176

```
2161 Если (ObjectPoints.channels() == 2)
2163   Возвращает true
2166 Если (ObjectPoints.channels() != 3)
2168   Возвращает false
2172 Объявляет — cv::Scalar Mean, StdDev;
2173 Вызывает cv::meanStdDev(ObjectPoints, Mean, StdDev)
2175 Возвращает (StdDev[0] < StdDevTolerance) || (StdDev[1] < StdDevTolerance) || (StdDev[2] < StdDevTolerance)
```

<a id="sym-852446"></a>

## ULensDistortionSolverOpenCV::InitIntrinsicsFrom3DPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.cpp, строка 2178 · function

```
void ULensDistortionSolverOpenCV::InitIntrinsicsFrom3DPoints(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix)
```

AST · строки 2178–2259

```
2188 Объявляет — const int32 NumImages = NumPoints.cols;
2191 Объявляет — std::vector<std::vector<cv::Point3f>> ObjectPointsVec;
2192 Объявляет — std::vector<std::vector<cv::Point2f>> ImagePointsVec;
2194 Вызывает ObjectPointsVec.reserve(NumImages)
2195 Вызывает ImagePointsVec.reserve(NumImages)
2197 Объявляет — int32 ObjectPointsIndex = 0;
2198 Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
2200   Объявляет — const int32 NumImagePoints = NumPoints.ptr<int32>()[ImageIndex];
2202   Объявляет — std::vector<cv::Point3f> ObjectPointsInImage;
2203   Объявляет — std::vector<cv::Point2f> ImagePointsInImage;
2205   Вызывает ObjectPointsInImage.reserve(NumImagePoints)
2206   Вызывает ImagePointsInImage.reserve(NumImagePoints)
2208   Цикл — for (int32 PointIndex = 0; PointIndex < NumImagePoints; ++PointIndex)
2210     Объявляет — const cv::Point3d& ObjectPoint = ObjectPoints.at<cv::Point3d>(0, ObjectPointsIndex + PointIndex);
2211     Объявляет — const cv::Point2d& ImagePoint = ImagePoints.at<cv::Point2d>(0, ObjectPointsIndex + PointIndex);
2213     Вызывает ObjectPointsInImage.push_back(cv::Point3f(ObjectPoint.x, ObjectPoint.y, ObjectPoint.z))
2214     Вызывает ImagePointsInImage.push_back(cv::Point2f(ImagePoint.x, ImagePoint.y))
2217   Вызывает ObjectPointsVec.push_back(ObjectPointsInImage)
2218   Вызывает ImagePointsVec.push_back(ImagePointsInImage)
2220   Обновляет ObjectPointsIndex операцией += с NumImagePoints
2224 Объявляет — cv::Mat DistCoeffs = cv::Mat::zeros(5, 1, CV_64F);
2225 Объявляет — std::vector<cv::Mat> Rvecs, Tvecs;
2227 Защищённый блок — try
2229   Вызывает cv::calibrateCamera( ObjectPointsVec, ImagePointsVec, ImageSize, CameraMatrix, DistCoeffs, Rvecs, Tvecs, cv::CALIB_USE_INTRINSIC_GUESS )
2240   Вызывает UE_LOGF(LogCameraCalibrationSolver, Log, "Initialized intrinsics from 3D points: Fx=%.2f, Fy=%.2f, Cx=%.2f, Cy=%.2f", CameraMatrix.at<double>(0, 0), CameraMatrix.at<double>(1, 1), CameraMatrix.at<double>(0, 2), CameraMatrix.at<double>(1, 2))
2244   Обработчик исключения — catch (const cv::Exception& e)
2246     Вызывает UE_LOGF(LogCameraCalibrationSolver, Warning, "cv::calibrateCamera failed for 3D point initialization: %ls", ANSI_TO_TCHAR(e.what()))
2249     Объявляет — const double Fx = ImageSize.width;
2250     Объявляет — const double Fy = ImageSize.width;
2251     Объявляет — const double Cx = (ImageSize.width - 1) * 0.5;
2252     Объявляет — const double Cy = (ImageSize.height - 1) * 0.5;
2254     Записывает в CameraMatrix.at<double>(0, 0) значение Fx
2255     Записывает в CameraMatrix.at<double>(1, 1) значение Fy
2256     Записывает в CameraMatrix.at<double>(0, 2) значение Cx
2257     Записывает в CameraMatrix.at<double>(1, 2) значение Cy
```

<a id="sym-852447"></a>

## ULensDistortionSolver::Solve

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 76 · prototype

```
FDistortionCalibrationResult ULensDistortionSolver::Solve(const TArray<FObjectPoints> & ObjectPointArray,const TArray<FImagePoints> & ImagePointArray,const FIntPoint ImageSize,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const TArray<FTransform> & CameraPoses,const TArray<FTransform> & TargetPoses,TSubclassOf<ULensModel> LensModel,double PixelAspect,ECalibrationFlags SolverFlags)
```

Явное объявление · строки 76–76

```
76 Событие ULensDistortionSolver::Solve допускает переопределение в Blueprint. Нативная точка реализации — Solve_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-852448"></a>

## ULensDistortionSolver::GetDisplayName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 91 · prototype

```
FText ULensDistortionSolver::GetDisplayName() const
```

Явное объявление · строки 91–91

```
91 Событие ULensDistortionSolver::GetDisplayName допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-852449"></a>

## ULensDistortionSolver::IsEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 95 · prototype

```
bool ULensDistortionSolver::IsEnabled() const
```

Явное объявление · строки 95–95

```
95 Событие ULensDistortionSolver::IsEnabled допускает переопределение в Blueprint. Нативная точка реализации — IsEnabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0853.md#sym-852454)

<a id="sym-852450"></a>

## ULensDistortionSolver::GetStatusText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 99 · prototype

```
bool ULensDistortionSolver::GetStatusText(FText & OutStatusText)
```

[Разбор связанной реализации](symbols-0853.md#sym-852423)

Комментарий исходника

```
Get the latest status of the solve and marks the status as old. Returns true if this status was new, or false if this status was old.
```

<a id="sym-852451"></a>

## ULensDistortionSolver::Cancel

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 102 · function

```
void ULensDistortionSolver::Cancel()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в bIsRunning значение false
```

<a id="sym-852452"></a>

## ULensDistortionSolver::Solve_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 104 · prototype

```
FDistortionCalibrationResult ULensDistortionSolver::Solve_Implementation(const TArray<FObjectPoints> & ObjectPointArray,const TArray<FImagePoints> & ImagePointArray,const FIntPoint ImageSize,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const TArray<FTransform> & CameraPoses,const TArray<FTransform> & TargetPoses,TSubclassOf<ULensModel> LensModel,double PixelAspect,ECalibrationFlags SolverFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-852453"></a>

## ULensDistortionSolver::GetDisplayName_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 117 · prototype

```
FText ULensDistortionSolver::GetDisplayName_Implementation() const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-852454"></a>

## ULensDistortionSolver::IsEnabled_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 119 · function

```
bool ULensDistortionSolver::IsEnabled_Implementation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-852455"></a>

## ULensDistortionSolver::IsRunning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 124 · function

```
bool ULensDistortionSolver::IsRunning() const
```

AST · строки 124–124

```
124 Возвращает bIsRunning
```

<a id="sym-852456"></a>

## ULensDistortionSolver::SetStatusText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 127 · prototype

```
void ULensDistortionSolver::SetStatusText(FText InStatusText)
```

[Разбор связанной реализации](symbols-0853.md#sym-852424)

Комментарий исходника

```
Sets the latest status text and marks bIsStatusNew to true
```

<a id="sym-852457"></a>

## ULensDistortionSolverOpenCV::Solve_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 155 · prototype

```
FDistortionCalibrationResult ULensDistortionSolverOpenCV::Solve_Implementation(const TArray<FObjectPoints> & ObjectPointArray,const TArray<FImagePoints> & ImagePointArray,const FIntPoint ImageSize,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const TArray<FTransform> & CameraPoses,const TArray<FTransform> & TargetPoses,TSubclassOf<ULensModel> LensModel,double PixelAspect,ECalibrationFlags SolverFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852426)

Комментарий исходника

```
Calibrate camera intrinsics and distortion parameters using a set of input 3D and 2D point correspondences
Returns the root mean reprojection error between the input image points and the projection of the input object points
```

<a id="sym-852458"></a>

## ULensDistortionSolverOpenCV::GetDisplayName_Implementation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 168 · prototype

```
FText ULensDistortionSolverOpenCV::GetDisplayName_Implementation() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852425)

<a id="sym-852459"></a>

## ULensDistortionSolverOpenCV::InitCameraIntrinsics

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 173 · prototype

```
void ULensDistortionSolverOpenCV::InitCameraIntrinsics(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix,bool bUseCanonicalPlaneInit)
```

[Разбор связанной реализации](symbols-0853.md#sym-852428)

Комментарий исходника

```
Initialize the camera matrix of intrinsic parameters using linear algebra techniques
```

<a id="sym-852460"></a>

## ULensDistortionSolverOpenCV::InitCameraExtrinsics

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 182 · prototype

```
void ULensDistortionSolverOpenCV::InitCameraExtrinsics(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & Rotation,cv::Mat & Translation,const ECalibrationFlags SolverFlags,bool bUseCanonicalPlaneInit)
```

[Разбор связанной реализации](symbols-0853.md#sym-852430)

Комментарий исходника

```
Initialize the camera extrinsics (rotation and translation vectors) for each image using linear algebra techniques
```

<a id="sym-852461"></a>

## ULensDistortionSolverOpenCV::ProjectPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 195 · prototype

```
void ULensDistortionSolverOpenCV::ProjectPoints(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & ObjectPointOffsetRotation,const cv::Mat & ObjectPointOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints)
```

[Разбор связанной реализации](symbols-0853.md#sym-852431)

Комментарий исходника

```
Project the input object points to 2D using the input camera intrinsics, extrinsics, and distortion parameters
```

<a id="sym-852462"></a>

## ULensDistortionSolverOpenCV::ProjectPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 209 · prototype

```
void ULensDistortionSolverOpenCV::ProjectPoints(const TSubclassOf<ULensModel> LensModel,const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & ObjectPointOffsetRotation,const cv::Mat & ObjectPointOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852432)

Комментарий исходника

```
Project the input object points to 2D using the input camera intrinsics, extrinsics, and distortion parameters
```

<a id="sym-852463"></a>

## ULensDistortionSolverOpenCV::ProjectPointsAnamorphic

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 225 · prototype

```
void ULensDistortionSolverOpenCV::ProjectPointsAnamorphic(const cv::Mat & ObjectPoints,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,const cv::Size ImageSize,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852433)

Комментарий исходника

```
Project the input object points to 2D using the input camera intrinsics, extrinsics, and anamorphic distortion parameters
```

<a id="sym-852464"></a>

## ULensDistortionSolverOpenCV::ProjectPointsSpherical

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 237 · prototype

```
void ULensDistortionSolverOpenCV::ProjectPointsSpherical(const cv::Mat & ObjectPoints,const FTransform & TargetPose,const cv::Mat & ObjectPointOffsetRotation,const cv::Mat & ObjectPointOffsetTranslation,const cv::Mat & Rotation,const cv::Mat & Translation,const cv::Mat & CameraMatrix,const cv::Mat & DistCoeffs,cv::Mat & ProjectedPoints,cv::Mat & Jacobian,ECalibrationFlags SolverFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852434)

Комментарий исходника

```
Project the input object points to 2D using the input camera intrinsics, extrinsics, and spherical distortion parameters
```

<a id="sym-852465"></a>

## ULensDistortionSolverOpenCV::GatherPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 251 · prototype

```
void ULensDistortionSolverOpenCV::GatherPoints(const TArray<FObjectPoints> & InObjectPointsArray,const TArray<FImagePoints> & InImagePointsArray,cv::Mat & ObjectPointsMat,cv::Mat & ImagePointsMat)
```

[Разбор связанной реализации](symbols-0853.md#sym-852435)

Комментарий исходника

```
Copy the input 3D and 2D points to OpenCV matrices for ease of use with the solver
```

<a id="sym-852466"></a>

## ULensDistortionSolverOpenCV::SubdivideJacobian

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 258 · prototype

```
void ULensDistortionSolverOpenCV::SubdivideJacobian(const cv::Mat & Jacobian,cv::Mat & JacRotation,cv::Mat & JacTranslation,cv::Mat & JacFocalLength,cv::Mat & JacImageCenter,cv::Mat & JacObjectPointOffsetRotation,cv::Mat & JacObjectPointOffsetTranslation,cv::Mat & JacDistortion,ECalibrationFlags SolverFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852436)

Комментарий исходника

```
Divide large jacobian matrix into smaller views for each of the parameter groups the solver will solve
```

<a id="sym-852467"></a>

## ULensDistortionSolverOpenCV::FindUniqueCameraPoses

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 270 · prototype

```
void ULensDistortionSolverOpenCV::FindUniqueCameraPoses(const TArray<FTransform> & InCameraPoses,TArray<FTransform> & OutUniqueCameraPoses,TArray<int32> & OutUniquePoseIndices)
```

[Разбор связанной реализации](symbols-0853.md#sym-852437)

Комментарий исходника

```
Find the unique set of camera poses and the index into that set for each image
```

<a id="sym-852468"></a>

## ULensDistortionSolverOpenCV::CanUseHomographyInitialization

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 273 · prototype

```
bool ULensDistortionSolverOpenCV::CanUseHomographyInitialization(const cv::Mat & ObjectPoints,double Tolerance=1e-6)
```

[Разбор связанной реализации](symbols-0853.md#sym-852445)

Комментарий исходника

```
Check if the input points lie in a canonical plane suitable for homography
```

<a id="sym-852469"></a>

## ULensDistortionSolverOpenCV::InitIntrinsicsFromCanonicalPlane

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 276 · prototype

```
void ULensDistortionSolverOpenCV::InitIntrinsicsFromCanonicalPlane(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix)
```

[Разбор связанной реализации](symbols-0853.md#sym-852429)

Комментарий исходника

```
Initialize camera intrinsics from 2D plane points using homography
```

<a id="sym-852470"></a>

## ULensDistortionSolverOpenCV::InitIntrinsicsFrom3DPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 284 · prototype

```
void ULensDistortionSolverOpenCV::InitIntrinsicsFrom3DPoints(const cv::Mat & ObjectPoints,const cv::Mat & ImagePoints,const cv::Mat & NumPoints,const cv::Size ImageSize,cv::Mat & CameraMatrix)
```

[Разбор связанной реализации](symbols-0853.md#sym-852446)

Комментарий исходника

```
Initialize camera intrinsics from 3D world coordinates (not requiring canonical plane like homography)
```

<a id="sym-852471"></a>

## FCameraCalibrationSolver::OptimizeNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 299 · prototype

```
double FCameraCalibrationSolver::OptimizeNodalOffset(const TArray<TArray<FVector>> & InObjectPoints,const TArray<TArray<FVector2f>> & InImagePoints,const FVector2D & InFocalLength,const FVector2D & InImageCenter,const TArray<FTransform> & InCameraPoses,FTransform & InOutNodalOffset)
```

[Разбор связанной реализации](symbols-0853.md#sym-852427)

Комментарий исходника

```
Optimize the input nodal offset transform by running a downhill solver that attempts to minimize the reprojection error of the input points
```

<a id="sym-852472"></a>

## FLevMarqSolver::FLevMarqSolver

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 330 · prototype

```
FLevMarqSolver::FLevMarqSolver(int NumParamsToSolve,int NumErrors,int NumMaxIterations,ESymmetryMode SymmetryMode=ESymmetryMode::LowerToUpper)
```

[Разбор связанной реализации](symbols-0853.md#sym-852438)

<a id="sym-852473"></a>

## FLevMarqSolver::Update

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 333 · prototype

```
bool FLevMarqSolver::Update()
```

[Разбор связанной реализации](symbols-0853.md#sym-852439)

Комментарий исходника

```
Update the solver with the input jacobian and error matrices
```

<a id="sym-852474"></a>

## FLevMarqSolver::UpdateAlt

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 336 · prototype

```
bool FLevMarqSolver::UpdateAlt()
```

[Разбор связанной реализации](symbols-0853.md#sym-852440)

Комментарий исходника

```
Update the solver with the input pre-multiplied jacobian and error matrices
```

<a id="sym-852475"></a>

## FLevMarqSolver::Step

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 340 · prototype

```
void FLevMarqSolver::Step()
```

[Разбор связанной реализации](symbols-0853.md#sym-852442)

Комментарий исходника

```
Step the solver, modifying the values of each of the parameters
```

<a id="sym-852476"></a>

## FLevMarqSolver::SubMatrix

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 343 · prototype

```
void FLevMarqSolver::SubMatrix(const cv::Mat & Src,cv::Mat & Dst,const cv::Mat & Cols,const cv::Mat & Rows)
```

[Разбор связанной реализации](symbols-0853.md#sym-852441)

Комментарий исходника

```
Create a submatrix from the source matrix using only the columns and rows specified
```

<a id="sym-852477"></a>

## FOptimizeNodalOffsetSolver::getDims

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 394 · prototype

```
int FOptimizeNodalOffsetSolver::getDims() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852443)

Комментарий исходника

```
~ Begin cv::MinProblemSolver::Function interface
```

<a id="sym-852478"></a>

## FOptimizeNodalOffsetSolver::calc

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraCalibrationSolver.h, строка 395 · prototype

```
double FOptimizeNodalOffsetSolver::calc(const double * x) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852444)

<a id="sym-852479"></a>

## UCameraImageCenterAlgoManual::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 16 · function

```
void UCameraImageCenterAlgoManual::Initialize(UImageCenterTool * InImageCenterTool)
```

AST · строки 16–33

```
18 Записывает в Tool значение InImageCenterTool
21 Если (FCameraCalibrationStepsController* StepsController = Tool->GetCameraCalibrationStepsController())
23   Записывает в LensFile значение StepsController->GetLensFile()
27 Вызывает SensitivtyOptions.Add(MakeShared<float>(0.25f))
28 Вызывает SensitivtyOptions.Add(MakeShared<float>(0.5f))
29 Вызывает SensitivtyOptions.Add(MakeShared<float>(1.0f))
30 Вызывает SensitivtyOptions.Add(MakeShared<float>(2.0f))
31 Вызывает SensitivtyOptions.Add(MakeShared<float>(5.0f))
32 Вызывает SensitivtyOptions.Add(MakeShared<float>(10.0f))
```

<a id="sym-852480"></a>

## UCameraImageCenterAlgoManual::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 35 · function

```
void UCameraImageCenterAlgoManual::Shutdown()
```

AST · строки 35–41

```
38 Вызывает ApplyOrRevertAdjustedImageCenter()
40 Вызывает Tool.Reset()
```

<a id="sym-852481"></a>

## UCameraImageCenterAlgoManual::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 43 · function

```
void UCameraImageCenterAlgoManual::Activate()
```

AST · строки 43–71

```
45 Объявляет — FCameraCalibrationStepsController* StepsController = Tool->GetCameraCalibrationStepsController();
46 Если (!StepsController)
48   Завершает вызов без значения
51 Если (!LensFile.IsValid())
53   Завершает вызов без значения
56 Записывает в RenderTargetSize значение StepsController->GetMediaOverlayResolution()
58 Объявляет — const FLensFileEvaluationInputs EvalInputs = StepsController->GetLensFileEvaluationInputs();
59 Если (!EvalInputs.bIsValid)
61   Завершает вызов без значения
65 Записывает в CurrentEvalFocus значение EvalInputs.Focus
66 Записывает в CurrentEvalZoom значение EvalInputs.Zoom
67 Вызывает LensFile->EvaluateImageCenterParameters(CurrentEvalFocus, CurrentEvalZoom, OriginalImageCenter)
68 Записывает в AdjustedImageCenter значение OriginalImageCenter
70 Записывает в bIsActive значение true
```

<a id="sym-852482"></a>

## UCameraImageCenterAlgoManual::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 73 · function

```
void UCameraImageCenterAlgoManual::Deactivate()
```

AST · строки 73–79

```
76 Вызывает ApplyOrRevertAdjustedImageCenter()
78 Записывает в bIsActive значение false
```

<a id="sym-852483"></a>

## UCameraImageCenterAlgoManual::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 81 · function

```
void UCameraImageCenterAlgoManual::Tick(float DeltaTime)
```

AST · строки 81–108

```
83 Объявляет — FCameraCalibrationStepsController* StepsController = Tool->GetCameraCalibrationStepsController();
84 Если (!StepsController)
86   Завершает вызов без значения
89 Если (LensFile.IsValid())
91   Объявляет — const FLensFileEvaluationInputs EvalInputs = StepsController->GetLensFileEvaluationInputs();
92   Если (EvalInputs.bIsValid)
95     Объявляет — const float InputTolerance = GetDefault<UCameraCalibrationSettings>()->GetCalibrationInputTolerance();
96     Если (!FMath::IsNearlyEqual(CurrentEvalFocus, EvalInputs.Focus, InputTolerance) || !FMath::IsNearlyEqual(CurrentEvalZoom, EvalInputs.Zoom, InputTolerance))
99       Вызывает ApplyOrRevertAdjustedImageCenter()
101       Записывает в CurrentEvalFocus значение EvalInputs.Focus
102       Записывает в CurrentEvalZoom значение EvalInputs.Zoom
103       Вызывает LensFile->EvaluateImageCenterParameters(CurrentEvalFocus, CurrentEvalZoom, OriginalImageCenter)
104       Записывает в AdjustedImageCenter значение OriginalImageCenter
```

<a id="sym-852484"></a>

## UCameraImageCenterAlgoManual::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 110 · function

```
bool UCameraImageCenterAlgoManual::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

AST · строки 110–160

```
112 Если (!LensFile.IsValid())
114   Возвращает false
118 Если ((RenderTargetSize.X == 0) || (RenderTargetSize.Y == 0))
120   Возвращает false
123 Объявляет — bool bHandled = false;
126 Если (InKey == EKeys::Left)
128   Обновляет AdjustedImageCenter.PrincipalPoint.X операцией -= с (AdjustmentIncrement / RenderTargetSize.X)
129   Записывает в bHandled значение true
131 Иначе
131   Если (InKey == EKeys::Right)
133     Обновляет AdjustedImageCenter.PrincipalPoint.X операцией += с (AdjustmentIncrement / RenderTargetSize.X)
134     Записывает в bHandled значение true
136   Иначе
136     Если (InKey == EKeys::Up)
138       Обновляет AdjustedImageCenter.PrincipalPoint.Y операцией -= с (AdjustmentIncrement / RenderTargetSize.Y)
139       Записывает в bHandled значение true
141     Иначе
141       Если (InKey == EKeys::Down)
143         Обновляет AdjustedImageCenter.PrincipalPoint.Y операцией += с (AdjustmentIncrement / RenderTargetSize.Y)
144         Записывает в bHandled значение true
147 Если (bHandled)
150   Объявляет — bool bPointExistsInTable = LensFile->ImageCenterTable.SetPoint(CurrentEvalFocus, CurrentEvalZoom, AdjustedImageCenter);
153   Если (!bPointExistsInTable)
155     Вызывает LensFile->AddImageCenterPoint(CurrentEvalFocus, CurrentEvalZoom, AdjustedImageCenter)
159 Возвращает bHandled
```

<a id="sym-852485"></a>

## UCameraImageCenterAlgoManual::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 162 · function

```
TSharedRef<SWidget> UCameraImageCenterAlgoManual::BuildUI()
```

AST · строки 162–172

```
164 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Sensitivity .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("SensitivityWidget", "Sensitivity"), BuildSensitivityWidget())]
```

<a id="sym-852486"></a>

## UCameraImageCenterAlgoManual::HasImageCenterChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 174 · function

```
bool UCameraImageCenterAlgoManual::HasImageCenterChanged()
```

AST · строки 174–177

```
176 Возвращает (OriginalImageCenter.PrincipalPoint != AdjustedImageCenter.PrincipalPoint)
```

<a id="sym-852487"></a>

## UCameraImageCenterAlgoManual::OnSavedImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 179 · function

```
void UCameraImageCenterAlgoManual::OnSavedImageCenter()
```

AST · строки 179–198

```
182 Объявляет — const FImageCenterInfo CachedAdjustedImageCenter = AdjustedImageCenter;
183 Записывает в AdjustedImageCenter значение OriginalImageCenter
184 Вызывает LensFile->ImageCenterTable.SetPoint(CurrentEvalFocus, CurrentEvalZoom, OriginalImageCenter)
187 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveAdjustedImageCenter", "Save Adjusted Image Center"));
188 Вызывает this->Modify()
189 Вызывает LensFile->Modify()
192 Записывает в AdjustedImageCenter значение CachedAdjustedImageCenter
193 Вызывает LensFile->ImageCenterTable.SetPoint(CurrentEvalFocus, CurrentEvalZoom, AdjustedImageCenter)
196 Записывает в OriginalImageCenter значение AdjustedImageCenter
```

<a id="sym-852488"></a>

## UCameraImageCenterAlgoManual::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 200 · function

```
TSharedRef<SWidget> UCameraImageCenterAlgoManual::BuildSensitivityWidget()
```

AST · строки 200–220

```
202 Возвращает SNew(SComboBox<TSharedPtr<float>>) .OptionsSource(&SensitivtyOptions) .OnSelectionChanged_Lambda([&](TSharedPtr<float> NewValue, ESelectInfo::Type Type) -> void { AdjustmentIncrement = *NewValue; }) .OnGenerateWidget_Lambda([&](TSharedPtr<float> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::AsNumber(*InOption)); }) .InitiallySelectedItem(SensitivtyOptions[2]) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { return FText::AsNumber(AdjustmentIncrement); }) ]
```

<a id="sym-852489"></a>

## UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 205 · function

```
void UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80102(TSharedPtr<float> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [&]
206 Записывает в AdjustmentIncrement значение *NewValue
```

<a id="sym-852490"></a>

## UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 209 · function

```
TSharedRef<SWidget> UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80202(TSharedPtr<float> InOption)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&]
210 Возвращает SNew(STextBlock).Text(FText::AsNumber(*InOption))
```

<a id="sym-852491"></a>

## UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 216 · function

```
FText UCameraImageCenterAlgoManual::BuildSensitivityWidget::__anoncf048ea80302()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [&]
217 Возвращает FText::AsNumber(AdjustmentIncrement)
```

<a id="sym-852492"></a>

## UCameraImageCenterAlgoManual::ApplyOrRevertAdjustedImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.cpp, строка 222 · function

```
void UCameraImageCenterAlgoManual::ApplyOrRevertAdjustedImageCenter()
```

AST · строки 222–246

```
225 Если (OriginalImageCenter.PrincipalPoint != AdjustedImageCenter.PrincipalPoint)
227   Объявляет — FText Message = LOCTEXT("UnsavedImageCenterChanges", "Would you like to apply the changes of the modified image center to the lens file?");
230   Объявляет — EAppReturnType::Type ReturnValue = FMessageDialog::Open(EAppMsgType::YesNo, Message);
232   Если (ReturnValue == EAppReturnType::No)
235     Если (LensFile.IsValid())
237       Вызывает LensFile->ImageCenterTable.SetPoint(CurrentEvalFocus, CurrentEvalZoom, OriginalImageCenter)
238       Записывает в AdjustedImageCenter значение OriginalImageCenter
241   Иначе
241     Если (ReturnValue == EAppReturnType::Yes)
243       Вызывает OnSavedImageCenter()
```

<a id="sym-852493"></a>

## UCameraImageCenterAlgoManual::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 26 · prototype

```
void UCameraImageCenterAlgoManual::Initialize(UImageCenterTool * InImageCenterTool)
```

[Разбор связанной реализации](symbols-0853.md#sym-852479)

Комментарий исходника

```
~ Begin UCameraImageCenterAlgo
```

<a id="sym-852494"></a>

## UCameraImageCenterAlgoManual::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 27 · prototype

```
void UCameraImageCenterAlgoManual::Shutdown()
```

[Разбор связанной реализации](symbols-0853.md#sym-852480)

<a id="sym-852495"></a>

## UCameraImageCenterAlgoManual::Activate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 28 · prototype

```
void UCameraImageCenterAlgoManual::Activate()
```

[Разбор связанной реализации](symbols-0853.md#sym-852481)

<a id="sym-852496"></a>

## UCameraImageCenterAlgoManual::Deactivate

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 29 · prototype

```
void UCameraImageCenterAlgoManual::Deactivate()
```

[Разбор связанной реализации](symbols-0853.md#sym-852482)

<a id="sym-852497"></a>

## UCameraImageCenterAlgoManual::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 30 · prototype

```
void UCameraImageCenterAlgoManual::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852483)

<a id="sym-852498"></a>

## UCameraImageCenterAlgoManual::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 31 · prototype

```
bool UCameraImageCenterAlgoManual::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852484)

<a id="sym-852499"></a>

## UCameraImageCenterAlgoManual::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 32 · prototype

```
TSharedRef<SWidget> UCameraImageCenterAlgoManual::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852485)

<a id="sym-852500"></a>

## UCameraImageCenterAlgoManual::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 33 · function

```
FName UCameraImageCenterAlgoManual::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Manual Image Center Adjustment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("Manual Image Center Adjustment")
```

<a id="sym-852501"></a>

## UCameraImageCenterAlgoManual::HasImageCenterChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 34 · prototype

```
bool UCameraImageCenterAlgoManual::HasImageCenterChanged()
```

[Разбор связанной реализации](symbols-0853.md#sym-852486)

<a id="sym-852502"></a>

## UCameraImageCenterAlgoManual::OnSavedImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 35 · prototype

```
void UCameraImageCenterAlgoManual::OnSavedImageCenter()
```

[Разбор связанной реализации](symbols-0853.md#sym-852487)

<a id="sym-852503"></a>

## UCameraImageCenterAlgoManual::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 40 · prototype

```
TSharedRef<SWidget> UCameraImageCenterAlgoManual::BuildSensitivityWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852488)

Комментарий исходника

```
Builds the UI of the sensitivity widget
```

<a id="sym-852504"></a>

## UCameraImageCenterAlgoManual::ApplyOrRevertAdjustedImageCenter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraImageCenterAlgoManual.h, строка 43 · prototype

```
void UCameraImageCenterAlgoManual::ApplyOrRevertAdjustedImageCenter()
```

[Разбор связанной реализации](symbols-0853.md#sym-852492)

Комментарий исходника

```
Open a dialog to let the user decide whether to save their adjustments or revert to the original state
```

<a id="sym-852505"></a>

## UCameraNodalOffsetAlgoAruco::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 22 · function

```
bool UCameraNodalOffsetAlgoAruco::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 22–39

```
25 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
27   Возвращает false
30 Объявляет — const FText TitleError = LOCTEXT("CalibrationError", "CalibrationError");
31 Объявляет — FText ErrorMessage;
33 Если (!PopulatePoints(ErrorMessage))
35   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
38 Возвращает true
```

<a id="sym-852506"></a>

## UCameraNodalOffsetAlgoAruco::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 41 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildUI()
```

AST · строки 41–79

```
43 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Calibrator picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Calibrator", "Calibrator"), BuildCalibrationDevicePickerWidget())] + SVerticalBox::Slot() // Calibrator component picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorComponents", "Calibrator Component(s)"), BuildCalibrationComponentPickerWidget())] + SVerticalBox::Slot() // Calibrator point names .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorPoint", "Calibrator Point"), BuildCalibrationPointsComboBox())] + SVerticalBox::Slot() // Show Detection .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("ShowDetection", "Show Detection"), BuildShowDetectionWidget())] + SVerticalBox::Slot() // Calibration Rows .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [BuildCalibrationPointsTable()] + SVerticalBox::Slot() // Action buttons (e.g. Remove, Clear) .HAlign(EHorizontalAlignment::HAlign_Center) .AutoHeight() .Padding(0, 20) [BuildCalibrationActionButtons()]
```

<a id="sym-852507"></a>

## UCameraNodalOffsetAlgoAruco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 81 · function

```
bool UCameraNodalOffsetAlgoAruco::PopulatePoints(FText & OutErrorMessage)
```

AST · строки 81–221

```
83 Объявляет — const FCameraCalibrationStepsController* StepsController;
85 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, nullptr)))
87   Записывает в OutErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
88   Возвращает false
91 Если (!Calibrator.IsValid())
93   Записывает в OutErrorMessage значение LOCTEXT("InvalidCalibrator", "Please select a calibrator with Aruco markers in the given combo box.")
94   Возвращает false
97 Если (!LastCameraData.bIsValid)
99   Записывает в OutErrorMessage значение LOCTEXT("InvalidLastCameraData", "Could not find a cached set of camera data (e.g. FIZ). Check the Lens Component to make sure it has valid evaluation inputs.")
100   Возвращает false
105 Объявляет — EArucoDictionary Dictionary = UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator(Calibrator.Get());
107 Если (Dictionary == EArucoDictionary::None)
109   Записывает в OutErrorMessage значение LOCTEXT("InvalidArucoDictionary", "We could not find an appropriate Aruco dictionary for the selected Calibrator.\n" "Make sure you have selected a Calibrator containing Calibration Point components\n" "with names per the naming convention described in the info section of this algo" )
115   Возвращает false
120 Объявляет — TArray<FColor> Pixels;
121 Объявляет — FIntPoint Size;
123 Если (!StepsController->ReadMediaPixels(Pixels, Size, OutErrorMessage, ESimulcamViewportPortion::CameraFeed))
125   Возвращает false
128 Объявляет — TArray<FArucoMarker> IdentifiedMarkers;
129 Объявляет — bool bResult = FOpenCVHelper::IdentifyArucoMarkers(Pixels, Size, Dictionary, IdentifiedMarkers);
131 Если (!bResult || IdentifiedMarkers.IsEmpty())
133   Записывает в OutErrorMessage значение LOCTEXT("NoMarkerCornersFound", "No Aruco markers were detected in the media image, " "or they did not match the aruco dictionary of any of the selected calibrator components." )
136   Возвращает false
140 Если (bShouldShowDetectionWindow)
142   Объявляет — UTexture2D* DebugTexture = UTexture2D::CreateTransient(Size.X, Size.Y, EPixelFormat::PF_B8G8R8A8);
143   Вызывает UE::CameraCalibration::Private::SetTextureData(DebugTexture, Pixels)
144   Вызывает FOpenCVHelper::DrawArucoMarkers(IdentifiedMarkers, DebugTexture)
146   Вызывает FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen(DebugTexture, LOCTEXT("ArucoMarkerDetection", "ArucoMarkerDetection"))
150 Цикл — for(int32 MarkerIdx=0; MarkerIdx < IdentifiedMarkers.Num(); ++MarkerIdx)
160   Объявляет — FArucoMarker Marker = IdentifiedMarkers[MarkerIdx];
162   Объявляет — static const TArray<FString> CornerNames = { TEXT("TL"), TEXT("TR"), TEXT("BR"), TEXT("BL") };
165   Вызывает ExportSessionData()
168   Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
171     Объявляет — const FString DictionaryName = UE::CameraCalibration::Private::GetArucoDictionaryName(Dictionary);
172     Объявляет — const FString MarkerName = FString::Printf(TEXT("%s-%d-%s"), *DictionaryName, Marker.MarkerID, *CornerNames[CornerIdx]);
174     Объявляет — FNodalOffsetPointsCalibratorPointData PointCache;
176     Если (!CalibratorPointCacheFromName(MarkerName, PointCache))
178       Переходит к следующей итерации — continue;
182     Объявляет — TSharedPtr<FNodalOffsetPointsRowData> Row = MakeShared<FNodalOffsetPointsRowData>();
185     Объявляет — const uint32 RowIndex = NodalOffsetTool->AdvanceSessionRowIndex();
187     Записывает в Row->Index значение RowIndex
188     Записывает в Row->Point2D значение Marker.Corners[CornerIdx] / Size
190     Записывает в Row->CalibratorPointData.Location значение PointCache.Location
191     Записывает в Row->CalibratorPointData.Name значение MarkerName
192     Записывает в Row->CalibratorPointData.bIsValid значение true
194     Записывает в Row->CameraData значение LastCameraData
196     Если (!ValidateNewRow(Row, OutErrorMessage))
199       Если (CalibrationListView.IsValid())
201         Вызывает CalibrationListView->RequestListRefresh()
204       Возвращает false
207     Вызывает CalibrationRows.Add(Row)
210     Вызывает ExportRow(Row)
215 Если (CalibrationListView.IsValid())
217   Вызывает CalibrationListView->RequestListRefresh()
220 Возвращает true
```

<a id="sym-852508"></a>

## UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 223 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget()
```

AST · строки 223–234

```
225 Возвращает SNew(SCheckBox) .IsChecked_Lambda([&]() -> ECheckBoxState { return bShouldShowDetectionWindow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&](ECheckBoxState NewState) -> void { bShouldShowDetectionWindow = (NewState == ECheckBoxState::Checked); })
```

<a id="sym-852509"></a>

## UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget::__anon06e386b50102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 227 · function

```
ECheckBoxState UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget::__anon06e386b50102()
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [&]
228 Возвращает bShouldShowDetectionWindow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852510"></a>

## UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget::__anon06e386b50202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 231 · function

```
void UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget::__anon06e386b50202(ECheckBoxState NewState)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [&]
232 Записывает в bShouldShowDetectionWindow значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-852511"></a>

## UCameraNodalOffsetAlgoAruco::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.cpp, строка 236 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildHelpWidget()
```

AST · строки 236–256

```
238 Возвращает SNew(STextBlock) .Text(LOCTEXT("CameraNodalOffsetAlgoArucoHelp", "This nodal offset algorithm is equivalent to the 'Nodal Offset Points Method', except that\n" "instead of explicitly clicking on the 2d calibrator point locations, it will automatically\n" "detect the Aruco markers when the viewport is clicked and add them to the calibration\n" "points table.\n\n" "The calibrator model should have calibration point components that match one of four\n" "corners of any given Aruco marker. The algorithm will match the detected Aruco fiducials\n" "with the calibration points based on the following naming convention:\n\n" "     DICTIONARY-ID-CORNER\n" " Where CORNER can have the following 4 values:\n" "     TL, TR, BR, BL, corresponding to 'Top-Left' and so on.\n" " Examples:\n" "     DICT_6X6_250-23-TL\n" "     DICT_6X6_250-23-TR\n\n" ))
```

<a id="sym-852512"></a>

## UCameraNodalOffsetAlgoAruco::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 23 · prototype

```
bool UCameraNodalOffsetAlgoAruco::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852505)

Комментарий исходника

```
~ Begin CalibPointsNodalOffsetAlgo
```

<a id="sym-852513"></a>

## UCameraNodalOffsetAlgoAruco::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 24 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852506)

<a id="sym-852514"></a>

## UCameraNodalOffsetAlgoAruco::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 25 · function

```
FName UCameraNodalOffsetAlgoAruco::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Aruco Markers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("Nodal Offset Aruco Markers")
```

<a id="sym-852515"></a>

## UCameraNodalOffsetAlgoAruco::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 26 · function

```
FName UCameraNodalOffsetAlgoAruco::ShortName() const
```

Возвращает результат TEXT с аргументами "Aruco". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Aruco")
```

<a id="sym-852516"></a>

## UCameraNodalOffsetAlgoAruco::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 27 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852511)

<a id="sym-852517"></a>

## UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 38 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoAruco::BuildShowDetectionWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852508)

Комментарий исходника

```
Builds the UI for the user to select if they want a detection window to be shown after every capture
```

<a id="sym-852518"></a>

## UCameraNodalOffsetAlgoAruco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoAruco.h, строка 43 · prototype

```
bool UCameraNodalOffsetAlgoAruco::PopulatePoints(FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852507)

Комментарий исходника

```
Populates the calibration rows. True if successful.
```

<a id="sym-852519"></a>

## UCameraNodalOffsetAlgoCharuco::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 22 · function

```
bool UCameraNodalOffsetAlgoCharuco::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 22–37

```
25 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
27   Возвращает false
30 Объявляет — FText ErrorMessage;
31 Если (!PopulatePoints(ErrorMessage))
33   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, LOCTEXT("CalibrationError", "Calibration Error"))
36 Возвращает true
```

<a id="sym-852520"></a>

## UCameraNodalOffsetAlgoCharuco::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 39 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildUI()
```

AST · строки 39–72

```
41 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Charuco board picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CharucoBoard", "Charuco Board"), BuildCharucoBoardPickerWidget())] + SVerticalBox::Slot() // Calibrator component picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorComponents", "Calibrator Component(s)"), BuildCalibrationComponentPickerWidget())] + SVerticalBox::Slot() // Show Detection .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("ShowDetection", "Show Detection"), BuildShowDetectionWidget())] + SVerticalBox::Slot() // Calibration Rows .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [BuildCalibrationPointsTable()] + SVerticalBox::Slot() // Action buttons (e.g. Remove, Clear) .HAlign(EHorizontalAlignment::HAlign_Center) .AutoHeight() .Padding(0, 20) [BuildCalibrationActionButtons()]
```

<a id="sym-852521"></a>

## UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 74 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget()
```

AST · строки 74–92

```
76 Возвращает SNew(SFilterableActorPicker) .OnSetObject_Lambda([&](const FAssetData& AssetData) -> void { if (AssetData.IsValid()) { SetCalibrator(Cast<ACameraCalibrationCharucoBoard>(AssetData.GetAsset())); } }) .OnShouldFilterAsset_Lambda([&](const FAssetData& AssetData) -> bool { return !!Cast<ACameraCalibrationCharucoBoard>(AssetData.GetAsset()); }) .ActorAssetData_Lambda([&]() -> FAssetData { return FAssetData(GetCalibrator(), true); })
```

<a id="sym-852522"></a>

## UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 78 · function

```
void UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00102(const FAssetData& AssetData)
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [&]
79 Если (AssetData.IsValid())
81   Вызывает SetCalibrator(Cast<ACameraCalibrationCharucoBoard>(AssetData.GetAsset()))
```

<a id="sym-852523"></a>

## UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 85 · function

```
bool UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00202(const FAssetData& AssetData)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&]
86 Возвращает !!Cast<ACameraCalibrationCharucoBoard>(AssetData.GetAsset())
```

<a id="sym-852524"></a>

## UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 89 · function

```
FAssetData UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget::__anon38860ec00302()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&]
90 Возвращает FAssetData(GetCalibrator(), true)
```

<a id="sym-852525"></a>

## UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 94 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget()
```

AST · строки 94–105

```
96 Возвращает SNew(SCheckBox) .IsChecked_Lambda([&]() -> ECheckBoxState { return bShouldShowDetectionWindow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&](ECheckBoxState NewState) -> void { bShouldShowDetectionWindow = (NewState == ECheckBoxState::Checked); })
```

<a id="sym-852526"></a>

## UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget::__anon38860ec00402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 98 · function

```
ECheckBoxState UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget::__anon38860ec00402()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&]
99 Возвращает bShouldShowDetectionWindow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852527"></a>

## UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget::__anon38860ec00502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 102 · function

```
void UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget::__anon38860ec00502(ECheckBoxState NewState)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&]
103 Записывает в bShouldShowDetectionWindow значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-852528"></a>

## UCameraNodalOffsetAlgoCharuco::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 107 · function

```
bool UCameraNodalOffsetAlgoCharuco::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

AST · строки 107–127

```
110 Объявляет — FIntRect MarqueeROI;
111 Записывает в MarqueeROI.Min значение FIntPoint(FMath::Floor(FMath::Min(StartPosition.X, EndPosition.X)), FMath::Floor(FMath::Min(StartPosition.Y, EndPosition.Y)))
113 Записывает в MarqueeROI.Max значение FIntPoint(FMath::Floor(FMath::Max(StartPosition.X, EndPosition.X)), FMath::Floor(FMath::Max(StartPosition.Y, EndPosition.Y)))
118 Объявляет — FText ErrorMessage;
119 Объявляет — bool bResult = PopulatePoints(ErrorMessage, MarqueeROI);
121 Если (!bResult)
123   Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "CameraNodalOffsetAlgoCharuco: Marquee selection failed: %ls", *ErrorMessage.ToString())
126 Возвращает bResult
```

<a id="sym-852529"></a>

## UCameraNodalOffsetAlgoCharuco::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 129 · function

```
AActor * UCameraNodalOffsetAlgoCharuco::FindFirstCalibrator() const
```

AST · строки 129–143

```
131 Объявляет — UWorld* World = GetWorld();
132 Если (!World)
134   Возвращает nullptr
137 Если (TActorIterator<ACameraCalibrationCharucoBoard> ActorIterator(World); ActorIterator)
139   Возвращает *ActorIterator
142 Возвращает nullptr
```

<a id="sym-852530"></a>

## UCameraNodalOffsetAlgoCharuco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 145 · function

```
bool UCameraNodalOffsetAlgoCharuco::PopulatePoints(FText & OutErrorMessage)
```

AST · строки 145–149

```
148 Возвращает PopulatePoints(OutErrorMessage, FIntRect())
```

<a id="sym-852531"></a>

## UCameraNodalOffsetAlgoCharuco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 151 · function

```
bool UCameraNodalOffsetAlgoCharuco::PopulatePoints(FText & OutErrorMessage,const FIntRect & ROI)
```

AST · строки 151–272

```
153 Объявляет — const FCameraCalibrationStepsController* StepsController;
155 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, nullptr)))
157   Записывает в OutErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
158   Возвращает false
161 Если (!Calibrator.IsValid())
163   Записывает в OutErrorMessage значение LOCTEXT("InvalidCalibrator", "Please select a Charuco board calibrator in the given combo box.")
164   Возвращает false
167 Если (!LastCameraData.bIsValid)
169   Записывает в OutErrorMessage значение LOCTEXT("InvalidLastCameraData", "Could not find a cached set of camera data (e.g. FIZ). Check the Lens Component to make sure it has valid evaluation inputs.")
170   Возвращает false
174 Объявляет — ACameraCalibrationCharucoBoard* CharucoBoard = Cast<ACameraCalibrationCharucoBoard>(Calibrator.Get());
175 Если (!CharucoBoard)
177   Записывает в OutErrorMessage значение LOCTEXT("InvalidCharucoBoard", "The selected calibrator is not a Charuco board.")
178   Возвращает false
182 Объявляет — TArray<FColor> Pixels;
183 Объявляет — FIntPoint Size;
185 Если (!StepsController->ReadMediaPixels(Pixels, Size, OutErrorMessage, ESimulcamViewportPortion::CameraFeed))
187   Возвращает false
191 Записывает в CachedBoardConfig.SquaresX значение CharucoBoard->NumCornerCols + 1
192 Записывает в CachedBoardConfig.SquaresY значение CharucoBoard->NumCornerRows + 1
193 Записывает в CachedBoardConfig.SquareSize значение CharucoBoard->SquareSideLength
194 Записывает в CachedBoardConfig.MarkerSize значение CharucoBoard->SquareSideLength * CharucoBoard->MarkerSizeRatio
195 Записывает в CachedBoardConfig.Dictionary значение UE::CameraCalibration::Private::ShadowToOpenCV(CharucoBoard->ArucoDictionary)
198 Объявляет — FCharucoCorners DetectedCorners;
199 Объявляет — bool bDetectionSuccess = FOpenCVHelper::IdentifyCharucoCorners(Pixels, Size, CachedBoardConfig, DetectedCorners, ROI);
201 Если (!bDetectionSuccess || DetectedCorners.Corners.IsEmpty())
203   Записывает в OutErrorMessage значение FText::FromString(FString::Printf(TEXT( "Could not identify Charuco corners. " "The expected board has %dx%d squares with ArUco dictionary %s. " "Make sure the board is clearly visible and well-lit."), CachedBoardConfig.SquaresX, CachedBoardConfig.SquaresY, *UEnum::GetValueAsString(CachedBoardConfig.Dictionary) ))
210   Возвращает false
214 Если (bShouldShowDetectionWindow)
216   Вызывает ShowDetectionVisualization(DetectedCorners, Pixels, Size, ROI)
220 Вызывает ExportSessionData()
222 Если (!ensure(DetectedCorners.Corners.Num() == DetectedCorners.CornerIds.Num()))
224   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("CharucoArrayMismatch", "Charuco detection failed: corner count ({0}) does not match corner ID count ({1})"), DetectedCorners.Corners.Num(), DetectedCorners.CornerIds.Num())
226   Возвращает false
230 Цикл — for (int32 CornerIdx = 0; CornerIdx < DetectedCorners.Corners.Num(); ++CornerIdx)
232   Объявляет — int32 CornerId = DetectedCorners.CornerIds[CornerIdx];
233   Объявляет — FVector2f ImageCorner = DetectedCorners.Corners[CornerIdx];
236   Объявляет — int32 CornerRow = CornerId / CharucoBoard->NumCornerCols;
237   Объявляет — int32 CornerCol = CornerId % CharucoBoard->NumCornerCols;
239   Объявляет — FTransform LocalPoint3d;
242   Объявляет — const FVector LocalPosition = CharucoBoard->SquareSideLength * FVector(0, CornerCol + 1, CornerRow + 1);
243   Вызывает LocalPoint3d.SetLocation(LocalPosition)
245   Объявляет — const FVector WorldCorner = (LocalPoint3d * Calibrator->GetTransform()).GetLocation();
247   Объявляет — TSharedPtr<FNodalOffsetPointsRowData> Row = MakeShared<FNodalOffsetPointsRowData>();
250   Записывает в Row->Point2D значение FVector2f(ImageCorner.X / Size.X, ImageCorner.Y / Size.Y)
251   Записывает в Row->CameraData значение LastCameraData
254   Записывает в Row->CalibratorPointData.bIsValid значение true
255   Записывает в Row->CalibratorPointData.Name значение FString::Printf(TEXT("Corner_%d"), CornerId)
256   Записывает в Row->CalibratorPointData.Location значение WorldCorner
259   Вызывает CalibrationRows.Add(Row)
262   Вызывает ExportRow(Row)
266 Если (CalibrationListView.IsValid())
268   Вызывает CalibrationListView->RequestListRefresh()
271 Возвращает true
```

<a id="sym-852532"></a>

## UCameraNodalOffsetAlgoCharuco::ShowDetectionVisualization

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 274 · function

```
void UCameraNodalOffsetAlgoCharuco::ShowDetectionVisualization(const FCharucoCorners & DetectedCorners,const TArray<FColor> & Image,FIntPoint ImageSize,const FIntRect & ROI)
```

AST с фрагментами · строки 274–324

```
277 Объявляет — UTexture2D* DebugTexture = UTexture2D::CreateTransient(ImageSize.X, ImageSize.Y, EPixelFormat::PF_B8G8R8A8);
279 Если (!DebugTexture)
281   Завершает вызов без значения
286 Объявляет — FTexture2DMipMap& Mip = DebugTexture->GetPlatformData()->Mips[0];
287 Объявляет — uint8* TextureData = static_cast<uint8*>(Mip.BulkData.Lock(LOCK_READ_WRITE));
289 Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
297 Если (!TextureData)
299   Вызывает DebugTexture->MarkAsGarbage()
300   Завершает вызов без значения
303 Вызывает FMemory::Memcpy(TextureData, Image.GetData(), Image.Num() * sizeof(FColor))
306 Вызывает DebugTexture->UpdateResource()
309 Вызывает FOpenCVHelper::DrawCharucoCorners(DetectedCorners, DebugTexture)
312 Если (ROI.Width() > 0 && ROI.Height() > 0)
314   Вызывает DrawROIRectangle(DebugTexture, ROI, ImageSize)
318 Объявляет — FText WindowTitle = ROI.Width() > 0 && ROI.Height() > 0 ? FText::Format(LOCTEXT("CharucoDetectionROI", "Charuco Corner Detection ROI ({0},{1}) to ({2},{3})"), ROI.Min.X, ROI.Min.Y, ROI.Max.X, ROI.Max.Y) : LOCTEXT("CharucoDetection", "Charuco Corner Detection");
323 Вызывает FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen(DebugTexture, MoveTemp(WindowTitle))
```

<a id="sym-852533"></a>

## UCameraNodalOffsetAlgoCharuco::DrawROIRectangle

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 326 · function

```
void UCameraNodalOffsetAlgoCharuco::DrawROIRectangle(UTexture2D * DebugTexture,const FIntRect & ROI,FIntPoint ImageSize)
```

AST с фрагментами · строки 326–403

```
328 Если (!DebugTexture)
330   Завершает вызов без значения
335 Объявляет — FTexture2DMipMap& Mip = DebugTexture->GetPlatformData()->Mips[0];
336 Объявляет — uint8* TextureData = static_cast<uint8*>(Mip.BulkData.Lock(LOCK_READ_WRITE));
338 Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
346 Если (!TextureData)
348   Завершает вызов без значения
352 Объявляет — const FColor ROIColor = FColor::Cyan;
353 Объявляет — const int32 LineThickness = 3;
356 Объявляет — const int32 MinX = FMath::Clamp(ROI.Min.X, 0, ImageSize.X - 1);
357 Объявляет — const int32 MinY = FMath::Clamp(ROI.Min.Y, 0, ImageSize.Y - 1);
358 Объявляет — const int32 MaxX = FMath::Clamp(ROI.Max.X, MinX + 1, ImageSize.X);
359 Объявляет — const int32 MaxY = FMath::Clamp(ROI.Max.Y, MinY + 1, ImageSize.Y);
362 Цикл — for (int32 Thickness = 0; Thickness < LineThickness; ++Thickness)
365   Объявляет — int32 TopY = FMath::Clamp(MinY + Thickness, 0, ImageSize.Y - 1);
366   Цикл — for (int32 X = MinX; X < MaxX; ++X)
368     Объявляет — int32 PixelIndex = TopY * ImageSize.X + X;
369     Записывает в reinterpret_cast<FColor*>(TextureData)[PixelIndex] значение ROIColor
373   Объявляет — int32 BottomY = FMath::Clamp(MaxY - 1 - Thickness, 0, ImageSize.Y - 1);
374   Цикл — for (int32 X = MinX; X < MaxX; ++X)
376     Объявляет — int32 PixelIndex = BottomY * ImageSize.X + X;
377     Записывает в reinterpret_cast<FColor*>(TextureData)[PixelIndex] значение ROIColor
382 Цикл — for (int32 Thickness = 0; Thickness < LineThickness; ++Thickness)
385   Объявляет — int32 LeftX = FMath::Clamp(MinX + Thickness, 0, ImageSize.X - 1);
386   Цикл — for (int32 Y = MinY; Y < MaxY; ++Y)
388     Объявляет — int32 PixelIndex = Y * ImageSize.X + LeftX;
389     Записывает в reinterpret_cast<FColor*>(TextureData)[PixelIndex] значение ROIColor
393   Объявляет — int32 RightX = FMath::Clamp(MaxX - 1 - Thickness, 0, ImageSize.X - 1);
394   Цикл — for (int32 Y = MinY; Y < MaxY; ++Y)
396     Объявляет — int32 PixelIndex = Y * ImageSize.X + RightX;
397     Записывает в reinterpret_cast<FColor*>(TextureData)[PixelIndex] значение ROIColor
402 Вызывает DebugTexture->UpdateResource()
```

<a id="sym-852534"></a>

## UCameraNodalOffsetAlgoCharuco::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.cpp, строка 405 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildHelpWidget()
```

AST · строки 405–422

```
407 Возвращает SNew(STextBlock) .Text(LOCTEXT("CharucoHelp", "This algorithm uses a Charuco board (chessboard with embedded ArUco markers) for calibration.\n\n" "Advantages:\n" "• Higher precision than pure ArUco markers\n" "• More robust than pure checkerboards\n" "• Partial occlusion handling\n" "Instructions:\n" "1. Create a Charuco board actor in your scene\n" "2. Select the board in the 'Charuco Board' dropdown\n" "3. Position the board so it's clearly visible in the media feed\n" "4. Click on the media viewport to capture calibration points\n" "5. Repeat from different positions and orientations" )) .AutoWrapText(true)
```

<a id="sym-852535"></a>

## UCameraNodalOffsetAlgoCharuco::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 27 · prototype

```
bool UCameraNodalOffsetAlgoCharuco::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852519)

Комментарий исходника

```
~ Begin UCameraNodalOffsetAlgoPoints Interface
```

<a id="sym-852536"></a>

## UCameraNodalOffsetAlgoCharuco::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 28 · prototype

```
bool UCameraNodalOffsetAlgoCharuco::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

[Разбор связанной реализации](symbols-0853.md#sym-852528)

<a id="sym-852537"></a>

## UCameraNodalOffsetAlgoCharuco::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 29 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852520)

<a id="sym-852538"></a>

## UCameraNodalOffsetAlgoCharuco::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 30 · function

```
FName UCameraNodalOffsetAlgoCharuco::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Charuco". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("Nodal Offset Charuco")
```

<a id="sym-852539"></a>

## UCameraNodalOffsetAlgoCharuco::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 31 · function

```
FName UCameraNodalOffsetAlgoCharuco::ShortName() const
```

Возвращает результат TEXT с аргументами "Charuco". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("Charuco")
```

<a id="sym-852540"></a>

## UCameraNodalOffsetAlgoCharuco::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 32 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852534)

<a id="sym-852541"></a>

## UCameraNodalOffsetAlgoCharuco::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 39 · prototype

```
AActor * UCameraNodalOffsetAlgoCharuco::FindFirstCalibrator() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852529)

Комментарий исходника

```
~ Begin UCameraNodalOffsetAlgoPoints Interface
```

<a id="sym-852542"></a>

## UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 45 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildCharucoBoardPickerWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852521)

Комментарий исходника

```
Builds the UI for the Charuco board picker
```

<a id="sym-852543"></a>

## UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 48 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCharuco::BuildShowDetectionWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852525)

Комментарий исходника

```
Builds the UI for showing/hiding detection visualization
```

<a id="sym-852544"></a>

## UCameraNodalOffsetAlgoCharuco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 51 · prototype

```
bool UCameraNodalOffsetAlgoCharuco::PopulatePoints(FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852530)

Комментарий исходника

```
Populates the calibration rows with detected Charuco corners. True if successful.
```

<a id="sym-852545"></a>

## UCameraNodalOffsetAlgoCharuco::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 54 · prototype

```
bool UCameraNodalOffsetAlgoCharuco::PopulatePoints(FText & OutErrorMessage,const FIntRect & ROI)
```

[Разбор связанной реализации](symbols-0853.md#sym-852531)

Комментарий исходника

```
Populates the calibration rows with detected Charuco corners using ROI. True if successful.
```

<a id="sym-852546"></a>

## UCameraNodalOffsetAlgoCharuco::ShowDetectionVisualization

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 57 · prototype

```
void UCameraNodalOffsetAlgoCharuco::ShowDetectionVisualization(const FCharucoCorners & DetectedCorners,const TArray<FColor> & Image,FIntPoint ImageSize,const FIntRect & ROI=FIntRect ())
```

[Разбор связанной реализации](symbols-0853.md#sym-852532)

Комментарий исходника

```
Shows a debug window with the detected corners and markers, optionally showing ROI
```

<a id="sym-852547"></a>

## UCameraNodalOffsetAlgoCharuco::DrawROIRectangle

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCharuco.h, строка 60 · prototype

```
void UCameraNodalOffsetAlgoCharuco::DrawROIRectangle(UTexture2D * DebugTexture,const FIntRect & ROI,FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-0853.md#sym-852533)

Комментарий исходника

```
Draws an ROI rectangle on the debug texture
```

<a id="sym-852548"></a>

## UCameraNodalOffsetAlgoCheckerboard::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 20 · function

```
bool UCameraNodalOffsetAlgoCheckerboard::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 20–38

```
23 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
25   Возвращает false
29 Объявляет — FText ErrorMessage;
31 Если (!PopulatePoints(ErrorMessage))
33   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, LOCTEXT("CalibrationError", "CalibrationError"))
37 Возвращает true
```

<a id="sym-852549"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 40 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildUI()
```

AST · строки 40–67

```
42 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Checkerboard picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Checkerboard", "Checkerboard"), BuildCheckerboardPickerWidget())] + SVerticalBox::Slot() // Calibrator component picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorComponents", "Calibrator Component(s)"), BuildCalibrationComponentPickerWidget())] + SVerticalBox::Slot() // Calibration Rows .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [BuildCalibrationPointsTable()] + SVerticalBox::Slot() // Action buttons (e.g. Remove, Clear) .HAlign(EHorizontalAlignment::HAlign_Center) .AutoHeight() .Padding(0, 20) [BuildCalibrationActionButtons()]
```

<a id="sym-852550"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 69 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget()
```

AST · строки 69–87

```
71 Возвращает SNew(SFilterableActorPicker) .OnSetObject_Lambda([&](const FAssetData& AssetData) -> void { if (AssetData.IsValid()) { SetCalibrator(Cast<ACameraCalibrationCheckerboard>(AssetData.GetAsset())); } }) .OnShouldFilterAsset_Lambda([&](const FAssetData& AssetData) -> bool { return !!Cast<ACameraCalibrationCheckerboard>(AssetData.GetAsset()); }) .ActorAssetData_Lambda([&]() -> FAssetData { return FAssetData(GetCalibrator(), true); })
```

<a id="sym-852551"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 73 · function

```
void UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580102(const FAssetData& AssetData)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [&]
74 Если (AssetData.IsValid())
76   Вызывает SetCalibrator(Cast<ACameraCalibrationCheckerboard>(AssetData.GetAsset()))
```

<a id="sym-852552"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 80 · function

```
bool UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580202(const FAssetData& AssetData)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [&]
81 Возвращает !!Cast<ACameraCalibrationCheckerboard>(AssetData.GetAsset())
```

<a id="sym-852553"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 84 · function

```
FAssetData UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget::__anon9dae47580302()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&]
85 Возвращает FAssetData(GetCalibrator(), true)
```

<a id="sym-852554"></a>

## UCameraNodalOffsetAlgoCheckerboard::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 90 · function

```
bool UCameraNodalOffsetAlgoCheckerboard::PopulatePoints(FText & OutErrorMessage)
```

AST · строки 90–191

```
92 Объявляет — const FCameraCalibrationStepsController* StepsController;
94 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, nullptr)))
96   Записывает в OutErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
97   Возвращает false
100 Если (!Calibrator.IsValid())
102   Записывает в OutErrorMessage значение LOCTEXT("InvalidCalibrator", "Please select a calibrator with Aruco markers in the given combo box.")
103   Возвращает false
106 Если (!LastCameraData.bIsValid)
108   Записывает в OutErrorMessage значение LOCTEXT("InvalidLastCameraData", "Could not find a cached set of camera data (e.g. FIZ). Check the Lens Component to make sure it has valid evaluation inputs.")
109   Возвращает false
112 Объявляет — TArray<FColor> Pixels;
113 Объявляет — FIntPoint Size;
115 Если (!StepsController->ReadMediaPixels(Pixels, Size, OutErrorMessage, ESimulcamViewportPortion::CameraFeed))
117   Возвращает false
120 Объявляет — const ACameraCalibrationCheckerboard* Checkerboard = Cast<ACameraCalibrationCheckerboard>(Calibrator.Get());
121 Вызывает check(Checkerboard)
123 Объявляет — const FIntPoint CheckerboardDimensions = FIntPoint(Checkerboard->NumCornerCols, Checkerboard->NumCornerRows);
125 Объявляет — TArray<FVector2f> Corners;
126 Объявляет — const bool bCornersFound = FOpenCVHelper::IdentifyCheckerboard(Pixels, Size, CheckerboardDimensions, Corners);
128 Если (!bCornersFound || Corners.IsEmpty())
130   Записывает в OutErrorMessage значение FText::FromString(FString::Printf(TEXT( "Could not identify the expected checkerboard points of interest. " "The expected checkerboard has %dx%d inner corners."), Checkerboard->NumCornerCols, Checkerboard->NumCornerRows) )
136   Возвращает false
140 Вызывает ExportSessionData()
143 Цикл — for (int32 RowIdx = 0; RowIdx < Checkerboard->NumCornerRows; ++RowIdx)
145   Цикл — for (int32 ColIdx = 0; ColIdx < Checkerboard->NumCornerCols; ++ColIdx)
147     Объявляет — const int32 PointIdx = RowIdx * Checkerboard->NumCornerCols + ColIdx;
149     Объявляет — TSharedPtr<FNodalOffsetPointsRowData> Row = MakeShared<FNodalOffsetPointsRowData>();
152     Объявляет — const uint32 RowIndex = NodalOffsetTool->AdvanceSessionRowIndex();
154     Записывает в Row->Index значение RowIndex
155     Записывает в Row->Point2D значение Corners[PointIdx] / Size
157     Объявляет — FTransform LocalPoint3d;
158     Вызывает LocalPoint3d.SetLocation(Checkerboard->SquareSideLength * FVector(0, ColIdx, Checkerboard->NumCornerRows - RowIdx - 1))
160     Записывает в Row->CalibratorPointData.Location значение (LocalPoint3d * Calibrator->GetTransform()).GetLocation()
161     Записывает в Row->CalibratorPointData.Name значение FString::Printf(TEXT("Corner[%d][%d]"), RowIdx, ColIdx)
162     Записывает в Row->CalibratorPointData.bIsValid значение true
164     Записывает в Row->CameraData значение LastCameraData
166     Если (!ValidateNewRow(Row, OutErrorMessage))
169       Если (CalibrationListView.IsValid())
171         Вызывает CalibrationListView->RequestListRefresh()
174       Возвращает false
177     Вызывает CalibrationRows.Add(Row)
180     Вызывает ExportRow(Row)
185 Если (CalibrationListView.IsValid())
187   Вызывает CalibrationListView->RequestListRefresh()
190 Возвращает true
```

<a id="sym-852555"></a>

## UCameraNodalOffsetAlgoCheckerboard::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 193 · function

```
AActor * UCameraNodalOffsetAlgoCheckerboard::FindFirstCalibrator() const
```

AST · строки 193–212

```
195 Объявляет — const FCameraCalibrationStepsController* StepsController;
197 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, nullptr)))
199   Возвращает nullptr
202 Объявляет — UWorld* World = StepsController->GetWorld();
204 Объявляет — const EActorIteratorFlags Flags = EActorIteratorFlags::SkipPendingKill;
206 Если (TActorIterator<AActor> It(World, ACameraCalibrationCheckerboard::StaticClass(), Flags); It)
208   Возвращает CastChecked<ACameraCalibrationCheckerboard>(*It)
211 Возвращает nullptr
```

<a id="sym-852556"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.cpp, строка 214 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildHelpWidget()
```

AST · строки 214–231

```
216 Возвращает SNew(STextBlock) .Text(LOCTEXT("CameraNodalOffsetAlgoCheckerboardHelp", "This nodal offset algorithm is equivalent to the 'Nodal Offset Points Method', except that\n" "instead of explicitly clicking on the 2d calibrator point locations, it will automatically\n" "detect the chessboard corners when the viewport is clicked and add them to the calibration\n" "points table.\n\n" "Notes:\n\n" "- Due the symmetrical nature of chessboards, it is required that the chessboard appears\n" "  sufficiently upright in the media plate, in order to avoid orientation ambiguities.\n\n" "- In addition, due to the planar nature of the chessboard, the yielded nodal offset may not\n" "  be as accurate as when using other calibrator devices.\n" ))
```

<a id="sym-852557"></a>

## UCameraNodalOffsetAlgoCheckerboard::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 24 · prototype

```
bool UCameraNodalOffsetAlgoCheckerboard::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852548)

Комментарий исходника

```
~ Begin CalibPointsNodalOffsetAlgo
```

<a id="sym-852558"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 25 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852549)

<a id="sym-852559"></a>

## UCameraNodalOffsetAlgoCheckerboard::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 26 · function

```
FName UCameraNodalOffsetAlgoCheckerboard::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Checkerboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Nodal Offset Checkerboard")
```

<a id="sym-852560"></a>

## UCameraNodalOffsetAlgoCheckerboard::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 27 · function

```
FName UCameraNodalOffsetAlgoCheckerboard::ShortName() const
```

Возвращает результат TEXT с аргументами "Checkerboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("Checkerboard")
```

<a id="sym-852561"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 28 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852556)

<a id="sym-852562"></a>

## UCameraNodalOffsetAlgoCheckerboard::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 34 · prototype

```
AActor * UCameraNodalOffsetAlgoCheckerboard::FindFirstCalibrator() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852555)

Комментарий исходника

```
~ Begin UCameraNodalOffsetAlgoPoints
```

<a id="sym-852563"></a>

## UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 40 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoCheckerboard::BuildCheckerboardPickerWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852550)

Комментарий исходника

```
Builds the UI of the checkerboard device picker
```

<a id="sym-852564"></a>

## UCameraNodalOffsetAlgoCheckerboard::PopulatePoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoCheckerboard.h, строка 45 · prototype

```
bool UCameraNodalOffsetAlgoCheckerboard::PopulatePoints(FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852554)

Комментарий исходника

```
Populates the calibration rows. True if successful.
```

<a id="sym-852565"></a>

## UCameraNodalOffsetAlgoManual::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 16 · function

```
void UCameraNodalOffsetAlgoManual::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

Выполняет присваивание NodalOffsetTool из InNodalOffsetTool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в NodalOffsetTool значение InNodalOffsetTool
```

<a id="sym-852566"></a>

## UCameraNodalOffsetAlgoManual::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 21 · function

```
void UCameraNodalOffsetAlgoManual::Tick(float DeltaTime)
```

AST · строки 21–59

```
23 Объявляет — const FCameraCalibrationStepsController* const StepsController = GetStepsController();
25 Если (!StepsController)
27   Завершает вызов без значения
30 Объявляет — const FLensFileEvaluationInputs CurrentEvalInputs = StepsController->GetLensFileEvaluationInputs();
32 Если (CurrentEvalInputs.bIsValid)
34   Если (const ULensFile* const LensFile = StepsController->GetLensFile())
37     Записывает в bNodalPointExists значение LensFile->GetNodalOffsetPoint(CurrentEvalInputs.Focus, CurrentEvalInputs.Zoom, CurrentNodalOffset)
40     Если (!bNodalPointExists)
42       Вызывает LensFile->EvaluateNodalPointOffset(CurrentEvalInputs.Focus, CurrentEvalInputs.Zoom, CurrentNodalOffset)
46     Если ((!CachedEvalInputs.bIsValid) || (CachedEvalInputs.Focus != CurrentEvalInputs.Focus) || (CachedEvalInputs.Zoom != CurrentEvalInputs.Zoom))
48       Записывает в StartingNodalOffset значение CurrentNodalOffset
52 Иначе
54   Записывает в bNodalPointExists значение false
55   Записывает в CurrentNodalOffset значение FNodalPointOffset()
58 Записывает в CachedEvalInputs значение CurrentEvalInputs
```

<a id="sym-852567"></a>

## UCameraNodalOffsetAlgoManual::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 61 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildUI()
```

AST · строки 61–133

```
63 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Sensitivity Control .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("SensitivityWidget", "Sensitivity"), BuildSensitivityWidget()) ] + SVerticalBox::Slot() // Location Widget .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("LocationWidget", "Location"), BuildLocationWidget()) ] + SVerticalBox::Slot() // Rotation Widget .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("RotationWidget", "Rotation"), BuildRotationWidget()) ] + SVerticalBox::Slot() // Text Warning that there is no nodal offset point at the current Focus and Zoom .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .Padding(0, 10) [ SNew(STextBlock) .Text(LOCTEXT("NoNodalPointWarning", "There is not a nodal offset point at the current Focus and Zoom. To make manual adjustments, you must first add a new nodal offset point.")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .Justification(ETextJustify::Center) .AutoWrapText(true) .Visibility_UObject(this, &UCameraNodalOffsetAlgoManual::GetNodalPointVisibility, false) ] + SVerticalBox::Slot() // Button to add a nodal offset point at the current Focus and Zoom .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0, 10) [ SNew(SButton) .Text(LOCTEXT("AddNodalPointButton", "Add Nodal Point at Current Focus/Zoom")) .OnClicked_UObject(this, &UCameraNodalOffsetAlgoManual::AddNodalPointAtEvalInputs) .Visibility_UObject(this, &UCameraNodalOffsetAlgoManual::GetNodalPointVisibility, false) ] ] + SVerticalBox::Slot() // Undo Manual Changes Button .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0, 10) [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Undo Manual Changes")) .OnClicked_UObject(this, &UCameraNodalOffsetAlgoManual::OnUndoManualChanges) .Visibility_UObject(this, &UCameraNodalOffsetAlgoManual::GetNodalPointVisibility, true) ] ]
```

<a id="sym-852568"></a>

## UCameraNodalOffsetAlgoManual::OnUndoManualChanges

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 135 · function

```
FReply UCameraNodalOffsetAlgoManual::OnUndoManualChanges()
```

AST · строки 135–140

```
137 Вызывает SaveNodalOffset(StartingNodalOffset)
139 Возвращает FReply::Handled()
```

<a id="sym-852569"></a>

## UCameraNodalOffsetAlgoManual::AddNodalPointAtEvalInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 142 · function

```
FReply UCameraNodalOffsetAlgoManual::AddNodalPointAtEvalInputs()
```

AST · строки 142–159

```
144 Если (CachedEvalInputs.bIsValid)
146   Если (const FCameraCalibrationStepsController* const StepsController = GetStepsController())
148     Если (ULensFile* const LensFile = StepsController->GetLensFile())
151       Объявляет — FNodalPointOffset NewNodalOffset;
152       Вызывает LensFile->EvaluateNodalPointOffset(CachedEvalInputs.Focus, CachedEvalInputs.Zoom, NewNodalOffset)
154       Вызывает LensFile->AddNodalOffsetPoint(CachedEvalInputs.Focus, CachedEvalInputs.Zoom, NewNodalOffset)
158 Возвращает FReply::Handled()
```

<a id="sym-852570"></a>

## UCameraNodalOffsetAlgoManual::DoesNodalPointExist

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 161 · function

```
bool UCameraNodalOffsetAlgoManual::DoesNodalPointExist() const
```

AST · строки 161–164

```
163 Возвращает bNodalPointExists
```

<a id="sym-852571"></a>

## UCameraNodalOffsetAlgoManual::GetNodalPointVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 166 · function

```
EVisibility UCameraNodalOffsetAlgoManual::GetNodalPointVisibility(bool bShowIfNodalPointExists) const
```

AST · строки 166–174

```
168 Если (bShowIfNodalPointExists == bNodalPointExists)
170   Возвращает EVisibility::Visible
173 Возвращает EVisibility::Collapsed
```

<a id="sym-852572"></a>

## UCameraNodalOffsetAlgoManual::GetSensitivity

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 176 · function

```
double UCameraNodalOffsetAlgoManual::GetSensitivity() const
```

AST · строки 176–189

```
178 Выбор ветви — switch (CurrentSensitivity)
180   Ветка EAdjustmentSensitivity::Fine
181     Возвращает 0.01
182   Ветка EAdjustmentSensitivity::Medium
183     Возвращает 0.1
184   Ветка EAdjustmentSensitivity::Coarse
185     Возвращает 1.0
186   Ветка default
187     Возвращает 0.0
```

<a id="sym-852573"></a>

## UCameraNodalOffsetAlgoManual::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 191 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildSensitivityWidget()
```

AST · строки 191–236

```
193 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked_UObject(this, &UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected, EAdjustmentSensitivity::Fine) .OnCheckStateChanged_UObject(this, &UCameraNodalOffsetAlgoManual::OnSensitivityChanged, EAdjustmentSensitivity::Fine) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("FineButtonText", "Fine")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked_UObject(this, &UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected, EAdjustmentSensitivity::Medium) .OnCheckStateChanged_UObject(this, &UCameraNodalOffsetAlgoManual::OnSensitivityChanged, EAdjustmentSensitivity::Medium) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("MediumButtonText", "Medium")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked_UObject(this, &UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected, EAdjustmentSensitivity::Coarse) .OnCheckStateChanged_UObject(this, &UCameraNodalOffsetAlgoManual::OnSensitivityChanged, EAdjustmentSensitivity::Coarse) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("CoarseButtonText", "Coarse")) ] ]
```

<a id="sym-852574"></a>

## UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 238 · function

```
ECheckBoxState UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected(EAdjustmentSensitivity InSensitivity) const
```

AST · строки 238–241

```
240 Возвращает CurrentSensitivity == InSensitivity ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852575"></a>

## UCameraNodalOffsetAlgoManual::OnSensitivityChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 243 · function

```
void UCameraNodalOffsetAlgoManual::OnSensitivityChanged(ECheckBoxState CheckBoxState,EAdjustmentSensitivity InSensitivity)
```

AST · строки 243–249

```
245 Если (CheckBoxState == ECheckBoxState::Checked)
247   Записывает в CurrentSensitivity значение InSensitivity
```

<a id="sym-852576"></a>

## UCameraNodalOffsetAlgoManual::BuildLocationWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 251 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildLocationWidget()
```

AST · строки 251–268

```
253 Возвращает SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled_UObject(this, &UCameraNodalOffsetAlgoManual::DoesNodalPointExist) .X_UObject(this, &UCameraNodalOffsetAlgoManual::GetLocation, EAxis::X) .Y_UObject(this, &UCameraNodalOffsetAlgoManual::GetLocation, EAxis::Y) .Z_UObject(this, &UCameraNodalOffsetAlgoManual::GetLocation, EAxis::Z) .OnXChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetLocation, EAxis::X) .OnYChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetLocation, EAxis::Y) .OnZChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetLocation, EAxis::Z) .SpinDelta_UObject(this, &UCameraNodalOffsetAlgoManual::GetSensitivity) .OnBeginSliderMovement_UObject(this, &UCameraNodalOffsetAlgoManual::OnBeginSlider) .OnEndSliderMovement_UObject(this, &UCameraNodalOffsetAlgoManual::OnEndSlider)
```

<a id="sym-852577"></a>

## UCameraNodalOffsetAlgoManual::BuildRotationWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 270 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildRotationWidget()
```

AST · строки 270–287

```
272 Возвращает SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled_UObject(this, &UCameraNodalOffsetAlgoManual::DoesNodalPointExist) .X_UObject(this, &UCameraNodalOffsetAlgoManual::GetRotation, EAxis::X) .Y_UObject(this, &UCameraNodalOffsetAlgoManual::GetRotation, EAxis::Y) .Z_UObject(this, &UCameraNodalOffsetAlgoManual::GetRotation, EAxis::Z) .OnXChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetRotation, EAxis::X) .OnYChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetRotation, EAxis::Y) .OnZChanged_UObject(this, &UCameraNodalOffsetAlgoManual::SetRotation, EAxis::Z) .SpinDelta_UObject(this, &UCameraNodalOffsetAlgoManual::GetSensitivity) .OnBeginSliderMovement_UObject(this, &UCameraNodalOffsetAlgoManual::OnBeginSlider) .OnEndSliderMovement_UObject(this, &UCameraNodalOffsetAlgoManual::OnEndSlider)
```

<a id="sym-852578"></a>

## UCameraNodalOffsetAlgoManual::GetLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 289 · function

```
TOptional<double> UCameraNodalOffsetAlgoManual::GetLocation(EAxis::Type Axis) const
```

AST · строки 289–302

```
291 Выбор ветви — switch (Axis)
293   Ветка EAxis::X
294     Возвращает CurrentNodalOffset.LocationOffset.X
295   Ветка EAxis::Y
296     Возвращает CurrentNodalOffset.LocationOffset.Y
297   Ветка EAxis::Z
298     Возвращает CurrentNodalOffset.LocationOffset.Z
299   Ветка default
300     Возвращает TOptional<double>()
```

<a id="sym-852579"></a>

## UCameraNodalOffsetAlgoManual::GetRotation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 304 · function

```
TOptional<double> UCameraNodalOffsetAlgoManual::GetRotation(EAxis::Type Axis) const
```

AST · строки 304–319

```
306 Объявляет — const FRotator Rotator = CurrentNodalOffset.RotationOffset.Rotator();
308 Выбор ветви — switch (Axis)
310   Ветка EAxis::X
311     Возвращает Rotator.Roll
312   Ветка EAxis::Y
313     Возвращает Rotator.Pitch
314   Ветка EAxis::Z
315     Возвращает Rotator.Yaw
316   Ветка default
317     Возвращает TOptional<double>()
```

<a id="sym-852580"></a>

## UCameraNodalOffsetAlgoManual::SetLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 321 · function

```
void UCameraNodalOffsetAlgoManual::SetLocation(double NewValue,EAxis::Type Axis)
```

AST · строки 321–351

```
323 Объявляет — FVector Diff = FVector::ZeroVector;
325 Если (Axis == EAxis::X)
327   Если (FMath::IsNearlyEqual(CurrentNodalOffset.LocationOffset.X, NewValue))
329     Завершает вызов без значения
331   Записывает в Diff.X значение NewValue - CurrentNodalOffset.LocationOffset.X
333 Иначе
333   Если (Axis == EAxis::Y)
335     Если (FMath::IsNearlyEqual(CurrentNodalOffset.LocationOffset.Y, NewValue))
337       Завершает вызов без значения
339     Записывает в Diff.Y значение NewValue - CurrentNodalOffset.LocationOffset.Y
341   Иначе
341     Если (Axis == EAxis::Z)
343       Если (FMath::IsNearlyEqual(CurrentNodalOffset.LocationOffset.Z, NewValue))
345         Завершает вызов без значения
347       Записывает в Diff.Z значение NewValue - CurrentNodalOffset.LocationOffset.Z
350 Вызывает UpdateNodalOffset(Diff, FRotator::ZeroRotator)
```

<a id="sym-852581"></a>

## UCameraNodalOffsetAlgoManual::SetRotation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 353 · function

```
void UCameraNodalOffsetAlgoManual::SetRotation(double NewValue,EAxis::Type Axis)
```

AST · строки 353–385

```
355 Объявляет — const FRotator CurrentRotation = CurrentNodalOffset.RotationOffset.Rotator();
357 Объявляет — FRotator Diff = FRotator::ZeroRotator;
359 Если (Axis == EAxis::X)
361   Если (FMath::IsNearlyEqual(CurrentRotation.Roll, NewValue))
363     Завершает вызов без значения
365   Записывает в Diff.Roll значение NewValue - CurrentRotation.Roll
367 Иначе
367   Если (Axis == EAxis::Y)
369     Если (FMath::IsNearlyEqual(CurrentRotation.Pitch, NewValue))
371       Завершает вызов без значения
373     Записывает в Diff.Pitch значение NewValue - CurrentRotation.Pitch
375   Иначе
375     Если (Axis == EAxis::Z)
377       Если (FMath::IsNearlyEqual(CurrentRotation.Yaw, NewValue))
379         Завершает вызов без значения
381       Записывает в Diff.Yaw значение NewValue - CurrentRotation.Yaw
384 Вызывает UpdateNodalOffset(FVector::ZeroVector, Diff)
```

<a id="sym-852582"></a>

## UCameraNodalOffsetAlgoManual::GetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 387 · function

```
ACameraActor * UCameraNodalOffsetAlgoManual::GetCamera()
```

AST · строки 387–394

```
389 Если (const FCameraCalibrationStepsController* const StepsController = GetStepsController())
391   Возвращает StepsController->GetCamera()
393 Возвращает nullptr
```

<a id="sym-852583"></a>

## UCameraNodalOffsetAlgoManual::GetStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 396 · function

```
FCameraCalibrationStepsController * UCameraNodalOffsetAlgoManual::GetStepsController()
```

AST · строки 396–403

```
398 Если (UNodalOffsetTool* NodalOffsetToolPtr = NodalOffsetTool.Get())
400   Возвращает NodalOffsetToolPtr->GetCameraCalibrationStepsController()
402 Возвращает nullptr
```

<a id="sym-852584"></a>

## UCameraNodalOffsetAlgoManual::UpdateNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 405 · function

```
void UCameraNodalOffsetAlgoManual::UpdateNodalOffset(FVector LocationOffset,FRotator RotationOffset)
```

AST · строки 405–434

```
407 Если (ACameraActor* const Camera = GetCamera())
410   Если (!bIsSliderMoving)
412     Записывает в BaseCameraTransform значение Camera->GetActorTransform()
413     Записывает в BaseNodalOffset значение CurrentNodalOffset
419   Вызывает Camera->AddActorLocalOffset(LocationOffset)
420   Вызывает Camera->AddActorLocalRotation(RotationOffset)
422   Объявляет — FTransform BaseNodalTransform;
423   Вызывает BaseNodalTransform.SetLocation(BaseNodalOffset.LocationOffset)
424   Вызывает BaseNodalTransform.SetRotation(BaseNodalOffset.RotationOffset)
427   Объявляет — const FTransform NewNodalTransform = Camera->GetActorTransform() * BaseCameraTransform.Inverse() * BaseNodalTransform;
428   Записывает в CurrentNodalOffset.LocationOffset значение NewNodalTransform.GetLocation()
429   Записывает в CurrentNodalOffset.RotationOffset значение NewNodalTransform.GetRotation()
432   Вызывает SaveNodalOffset(CurrentNodalOffset)
```

<a id="sym-852585"></a>

## UCameraNodalOffsetAlgoManual::SaveNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 436 · function

```
void UCameraNodalOffsetAlgoManual::SaveNodalOffset(FNodalPointOffset NewNodalOffset)
```

AST · строки 436–462

```
438 Если (CachedEvalInputs.bIsValid)
440   Если (const FCameraCalibrationStepsController* const StepsController = GetStepsController())
442     Если (ULensFile* const LensFile = StepsController->GetLensFile())
445       Объявляет — const bool bShouldTransact = !bIsSliderMoving;
447       Если (bShouldTransact)
449         Вызывает GEditor->BeginTransaction(LOCTEXT("AdjustNodalOffset", "Manually Adjust Nodal Offset"))
452       Вызывает LensFile->Modify()
453       Вызывает LensFile->AddNodalOffsetPoint(CachedEvalInputs.Focus, CachedEvalInputs.Zoom, NewNodalOffset)
455       Если (bShouldTransact)
457         Вызывает GEditor->EndTransaction()
```

<a id="sym-852586"></a>

## UCameraNodalOffsetAlgoManual::OnBeginSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 464 · function

```
void UCameraNodalOffsetAlgoManual::OnBeginSlider()
```

AST · строки 464–475

```
466 Записывает в bIsSliderMoving значение true
467 Вызывает GEditor->BeginTransaction(LOCTEXT("AdjustNodalOffset", "Manually Adjust Nodal Offset"))
469 Если (const ACameraActor* const Camera = GetCamera())
471   Записывает в BaseCameraTransform значение Camera->GetActorTransform()
474 Записывает в BaseNodalOffset значение CurrentNodalOffset
```

<a id="sym-852587"></a>

## UCameraNodalOffsetAlgoManual::OnEndSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 477 · function

```
void UCameraNodalOffsetAlgoManual::OnEndSlider(double NewValue)
```

AST · строки 477–481

```
479 Записывает в bIsSliderMoving значение false
480 Вызывает GEditor->EndTransaction()
```

<a id="sym-852588"></a>

## UCameraNodalOffsetAlgoManual::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.cpp, строка 483 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildHelpWidget()
```

AST · строки 483–501

```
485 Возвращает SNew(STextBlock) .Text(LOCTEXT("NodalOffsetAlgoPointsHelp", "Adjust the nodal offset of the camera by using the location and rotation widgets to manually\n" "align one or more features from the media plate and CG scene.\n\n" "You can adjust the sensitivity for finer or coarser adjustments.\n\n" "If the LensFile does not contain a nodal offset point at the current Focus and Zoom settings,\n" "you will see a prompt to add a new point before making adjustments to it. This can be useful\n" "for fine-tuning the nodal offset between two calibrated points if the interpolate offset is\n" "not accurate enough.\n\n" "Note: Adjustments are made relative to the current camera view. Therefore, as you change values\n" "in the location and rotation widgets, more than one value will likely change at the same time\n" "as the absolute nodal offset is recomputed based on the adjustments." ))
```

<a id="sym-852589"></a>

## UCameraNodalOffsetAlgoManual::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 32 · prototype

```
void UCameraNodalOffsetAlgoManual::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

[Разбор связанной реализации](symbols-0853.md#sym-852565)

Комментарий исходника

```
~ Begin UCameraNodalOffsetAlgo
```

<a id="sym-852590"></a>

## UCameraNodalOffsetAlgoManual::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 33 · prototype

```
void UCameraNodalOffsetAlgoManual::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852566)

<a id="sym-852591"></a>

## UCameraNodalOffsetAlgoManual::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 34 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852567)

<a id="sym-852592"></a>

## UCameraNodalOffsetAlgoManual::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 36 · function

```
FName UCameraNodalOffsetAlgoManual::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Manual". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("Nodal Offset Manual")
```

<a id="sym-852593"></a>

## UCameraNodalOffsetAlgoManual::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 41 · function

```
FName UCameraNodalOffsetAlgoManual::ShortName() const
```

Возвращает результат TEXT с аргументами "Manual". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("Manual")
```

<a id="sym-852594"></a>

## UCameraNodalOffsetAlgoManual::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 46 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852588)

<a id="sym-852595"></a>

## UCameraNodalOffsetAlgoManual::GetLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 51 · prototype

```
TOptional<double> UCameraNodalOffsetAlgoManual::GetLocation(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852578)

Комментарий исходника

```
Returns the value of the nodal offset's location offset for the given axis
```

<a id="sym-852596"></a>

## UCameraNodalOffsetAlgoManual::GetRotation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 54 · prototype

```
TOptional<double> UCameraNodalOffsetAlgoManual::GetRotation(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852579)

Комментарий исходника

```
Returns the value of the nodal offset's rotation offset for the given axis
```

<a id="sym-852597"></a>

## UCameraNodalOffsetAlgoManual::SetLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 57 · prototype

```
void UCameraNodalOffsetAlgoManual::SetLocation(double NewValue,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0853.md#sym-852580)

Комментарий исходника

```
Updates the value of the nodal offset's location offset for the given axis to the input value
```

<a id="sym-852598"></a>

## UCameraNodalOffsetAlgoManual::SetRotation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 60 · prototype

```
void UCameraNodalOffsetAlgoManual::SetRotation(double NewValue,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0853.md#sym-852581)

Комментарий исходника

```
Updates the value of the nodal offset's rotation offset for the given axis to the input value
```

<a id="sym-852599"></a>

## UCameraNodalOffsetAlgoManual::UpdateNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 63 · prototype

```
void UCameraNodalOffsetAlgoManual::UpdateNodalOffset(FVector LocationOffset,FRotator RotationOffset)
```

[Разбор связанной реализации](symbols-0853.md#sym-852584)

Комментарий исходника

```
Updates the camera's pose by the new location and rotation offset and computes the new nodal offset that would get to the new camera pose
```

<a id="sym-852600"></a>

## UCameraNodalOffsetAlgoManual::SaveNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 66 · prototype

```
void UCameraNodalOffsetAlgoManual::SaveNodalOffset(FNodalPointOffset NewNodalOffset)
```

[Разбор связанной реализации](symbols-0853.md#sym-852585)

Комментарий исходника

```
Saves the input nodal offset to the Lens File at the current Focus and Zoom
```

<a id="sym-852601"></a>

## UCameraNodalOffsetAlgoManual::OnBeginSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 69 · prototype

```
void UCameraNodalOffsetAlgoManual::OnBeginSlider()
```

[Разбор связанной реализации](symbols-0853.md#sym-852586)

Комментарий исходника

```
Triggered when the user begins dragging any of the location/rotation sliders, caching the current camera pose and nodal offset, and beginning a new transaction
```

<a id="sym-852602"></a>

## UCameraNodalOffsetAlgoManual::OnEndSlider

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 72 · prototype

```
void UCameraNodalOffsetAlgoManual::OnEndSlider(double NewValue)
```

[Разбор связанной реализации](symbols-0853.md#sym-852587)

Комментарий исходника

```
Triggered when the uesr releases any of the location/rotation sliders, ending the current transaction
```

<a id="sym-852603"></a>

## UCameraNodalOffsetAlgoManual::OnUndoManualChanges

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 75 · prototype

```
FReply UCameraNodalOffsetAlgoManual::OnUndoManualChanges()
```

[Разбор связанной реализации](symbols-0853.md#sym-852568)

Комментарий исходника

```
Reset the nodal offset at the current Focus and Zoom to their values before the user began making any manual adjustments
```

<a id="sym-852604"></a>

## UCameraNodalOffsetAlgoManual::AddNodalPointAtEvalInputs

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 78 · prototype

```
FReply UCameraNodalOffsetAlgoManual::AddNodalPointAtEvalInputs()
```

[Разбор связанной реализации](symbols-0853.md#sym-852569)

Комментарий исходника

```
Add a new nodal offset point to the Lens File at the current Focus and Zoom
```

<a id="sym-852605"></a>

## UCameraNodalOffsetAlgoManual::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 81 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildSensitivityWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852573)

Комментарий исходника

```
Create the sensitivity checkbox widgets
```

<a id="sym-852606"></a>

## UCameraNodalOffsetAlgoManual::BuildLocationWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 84 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildLocationWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852576)

Комментарий исходника

```
Create the location widget
```

<a id="sym-852607"></a>

## UCameraNodalOffsetAlgoManual::BuildRotationWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 87 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoManual::BuildRotationWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852577)

Комментарий исходника

```
Create the roation widget
```

<a id="sym-852608"></a>

## UCameraNodalOffsetAlgoManual::GetNodalPointVisibility

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 90 · prototype

```
EVisibility UCameraNodalOffsetAlgoManual::GetNodalPointVisibility(bool bShowIfNodalPointExists) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852571)

Комментарий исходника

```
Determines widget visibility based on whether there is a nodal offset point at the current Focus and Zoom
```

<a id="sym-852609"></a>

## UCameraNodalOffsetAlgoManual::DoesNodalPointExist

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 93 · prototype

```
bool UCameraNodalOffsetAlgoManual::DoesNodalPointExist() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852570)

Комментарий исходника

```
Returns true if there is a nodal offset point at the current Focus and Zoom
```

<a id="sym-852610"></a>

## UCameraNodalOffsetAlgoManual::GetSensitivity

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 96 · prototype

```
double UCameraNodalOffsetAlgoManual::GetSensitivity() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852572)

Комментарий исходника

```
Returns a value corresponding to the currently selected sensitivity to drive the delta of the location and rotation sliders
```

<a id="sym-852611"></a>

## UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 99 · prototype

```
ECheckBoxState UCameraNodalOffsetAlgoManual::IsSensitivityOptionSelected(EAdjustmentSensitivity InSensitivity) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852574)

Комментарий исходника

```
Determines whether the input sensitivity option is currently selected
```

<a id="sym-852612"></a>

## UCameraNodalOffsetAlgoManual::OnSensitivityChanged

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 102 · prototype

```
void UCameraNodalOffsetAlgoManual::OnSensitivityChanged(ECheckBoxState CheckBoxState,EAdjustmentSensitivity InSensitivity)
```

[Разбор связанной реализации](symbols-0853.md#sym-852575)

Комментарий исходника

```
Changes the current adjustment sensitivity
```

<a id="sym-852613"></a>

## UCameraNodalOffsetAlgoManual::GetCamera

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 105 · prototype

```
ACameraActor * UCameraNodalOffsetAlgoManual::GetCamera()
```

[Разбор связанной реализации](symbols-0853.md#sym-852582)

Комментарий исходника

```
Returns the camera actor that the nodal offset is being applied to
```

<a id="sym-852614"></a>

## UCameraNodalOffsetAlgoManual::GetStepsController

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoManual.h, строка 108 · prototype

```
FCameraCalibrationStepsController * UCameraNodalOffsetAlgoManual::GetStepsController()
```

[Разбор связанной реализации](symbols-0853.md#sym-852583)

Комментарий исходника

```
Returns the steps controller
```

<a id="sym-852615"></a>

## UCameraNodalOffsetAlgoOpticalAxis::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 26 · function

```
void UCameraNodalOffsetAlgoOpticalAxis::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

AST · строки 26–67

```
28 Вызывает Super::Initialize(InNodalOffsetTool)
30 Вызывает OpticalAxis.Reset()
32 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
34 Если (!StepsController)
36   Завершает вызов без значения
40 Объявляет — FIntPoint OverlaySize = StepsController->GetMediaOverlayResolution();
41 Если (OverlaySize.SizeSquared() == 0)
44   Записывает в OverlaySize значение FIntPoint(1920, 1080)
47 Записывает в OverlayTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass()))
49 Записывает в OverlayTexture->RenderTargetFormat значение RTF_RGBA16f
50 Записывает в OverlayTexture->ClearColor значение FLinearColor::Transparent
51 Записывает в OverlayTexture->bAutoGenerateMips значение false
52 Вызывает OverlayTexture->InitAutoFormat(OverlaySize.X, OverlaySize.Y)
53 Вызывает OverlayTexture->UpdateResourceImmediate(true)
55 Если (UMaterialInstanceDynamic* OverlayMID = NodalOffsetTool->GetOverlayMID())
57   Вызывает OverlayMID->SetTextureParameterValue(FName(TEXT("OutputTexture")), OverlayTexture)
61 Вызывает SensitivityOptions.Add(MakeShared<float>(0.001f))
62 Вызывает SensitivityOptions.Add(MakeShared<float>(0.005f))
63 Вызывает SensitivityOptions.Add(MakeShared<float>(0.01f))
64 Вызывает SensitivityOptions.Add(MakeShared<float>(0.05f))
65 Вызывает SensitivityOptions.Add(MakeShared<float>(0.1f))
66 Вызывает SensitivityOptions.Add(MakeShared<float>(0.5f))
```

<a id="sym-852616"></a>

## UCameraNodalOffsetAlgoOpticalAxis::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 69 · function

```
void UCameraNodalOffsetAlgoOpticalAxis::Tick(float DeltaTime)
```

AST · строки 69–130

```
71 Вызывает Super::Tick(DeltaTime)
73 Если (!NodalOffsetTool.IsValid())
75   Завершает вызов без значения
78 Объявляет — FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
80 Если (!StepsController)
82   Завершает вызов без значения
85 Объявляет — const ULensDistortionModelHandlerBase* DistortionHandler = StepsController->GetDistortionHandler();
87 Если (!DistortionHandler)
89   Завершает вызов без значения
92 Объявляет — const FLensDistortionState DistortionState = DistortionHandler->GetCurrentDistortionState();
95 Если (OpticalAxis.IsSet() && !bFocusZoomWarningIssued)
97   Объявляет — const FLensFileEvaluationInputs EvalInputs = StepsController->GetLensFileEvaluationInputs();
98   Если (EvalInputs.bIsValid)
100     Объявляет — const float InputTolerance = GetDefault<UCameraCalibrationSettings>()->GetCalibrationInputTolerance();
101     Если (!FMath::IsNearlyEqual(CachedFocus, EvalInputs.Focus, InputTolerance) || !FMath::IsNearlyEqual(CachedZoom, EvalInputs.Zoom, InputTolerance))
103       Объявляет — FFormatOrderedArguments Arguments;
104       Вызывает Arguments.Add(FText::FromString(FString::Printf(TEXT("%.2f"), CachedFocus)))
105       Вызывает Arguments.Add(FText::FromString(FString::Printf(TEXT("%.2f"), CachedZoom)))
107       Объявляет — FText Message = FText::Format(LOCTEXT("Focus or Zoom has changed", "The focus or zoom input has changed. You may continue to modify the entrance pupil position, " "but note that those modifications will affect the nodal offset at the previous values of " "Focus = {0}, Zoom = {1}. You may calibrate at the new focus and zoom values by capturing new " "points and clicking 'Add To Nodal Offset Calibration'." ), Arguments);
114       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
116       Записывает в bFocusZoomWarningIssued значение true
122 Если (LastPrincipalPoint != DistortionState.ImageCenter.PrincipalPoint)
124   Объявляет — FCrosshairOverlayParams OverlayParams;
125   Записывает в OverlayParams.PrincipalPoint значение FVector2f(DistortionState.ImageCenter.PrincipalPoint)
126   Вызывает OverlayRendering::DrawCrosshairOverlay(OverlayTexture, OverlayParams)
128   Записывает в LastPrincipalPoint значение DistortionState.ImageCenter.PrincipalPoint
```

<a id="sym-852617"></a>

## UCameraNodalOffsetAlgoOpticalAxis::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 132 · function

```
bool UCameraNodalOffsetAlgoOpticalAxis::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

AST · строки 132–171

```
134 Если (!OpticalAxis.IsSet())
136   Возвращает false
139 Объявляет — bool bHandled = false;
142 Если (InEvent == EInputEvent::IE_Pressed || InEvent == EInputEvent::IE_Repeat)
144   Если (InKey == EKeys::Up)
146     Обновляет EntrancePupilPosition операцией -= с (AdjustmentIncrement)
147     Записывает в bHandled значение true
149   Иначе
149     Если (InKey == EKeys::Down)
151       Обновляет EntrancePupilPosition операцией += с (AdjustmentIncrement)
152       Записывает в bHandled значение true
155   Если (bHandled)
157     Вызывает UpdateNodalOffset()
160 Иначе
160   Если (InEvent == EInputEvent::IE_Released)
163     Если (InKey == EKeys::Up || InKey == EKeys::Down)
165       Вызывает SaveUpdatedNodalOffset()
166       Записывает в bHandled значение true
170 Возвращает bHandled
```

<a id="sym-852618"></a>

## UCameraNodalOffsetAlgoOpticalAxis::GetNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 173 · function

```
bool UCameraNodalOffsetAlgoOpticalAxis::GetNodalOffset(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,FText & OutErrorMessage)
```

AST · строки 173–294

```
175 Если (!NodalOffsetTool.IsValid())
177   Возвращает false
180 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
182 Если (!StepsController)
184   Возвращает false
187 Объявляет — const ULensFile* LensFile = StepsController->GetLensFile();
189 Если (!LensFile)
191   Возвращает false
194 Объявляет — const ULensDistortionModelHandlerBase* DistortionHandler = StepsController->GetDistortionHandler();
196 Если (!DistortionHandler)
198   Возвращает false
202 Если (CalibrationRows.Num() < 2)
204   Записывает в OutErrorMessage значение LOCTEXT("AtLeastTwoPoints", "At least two points are required")
205   Возвращает false
209 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = CalibrationRows[0];
210 Объявляет — const FTransform CameraPose = FirstRow->CameraData.Pose;
211 Записывает в CachedInverseCameraPose значение CameraPose.Inverse()
213 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
215   Если (!FCameraCalibrationUtils::IsNearlyEqual(CameraPose, Row->CameraData.Pose))
217     Записывает в OutErrorMessage значение LOCTEXT("CameraMoved", "Camera moved too much between samples.")
218     Возвращает false
223 Записывает в CachedFocus значение FirstRow->CameraData.InputFocus
224 Записывает в CachedZoom значение FirstRow->CameraData.InputZoom
226 Записывает в OutFocus значение CachedFocus
227 Записывает в OutZoom значение CachedZoom
230 Объявляет — const int32 NumPoints = CalibrationRows.Num();
232 Объявляет — TArray<FVector> Points3d;
233 Вызывает Points3d.Reserve(NumPoints)
235 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
237   Вызывает Points3d.Add(Row->CalibratorPointData.Location)
240 Объявляет — FVector FitLine;
241 Вызывает FOpenCVHelper::FitLine3D(Points3d, FitLine, PointAlongAxis)
242 Записывает в OpticalAxis значение FitLine
245 Объявляет — const FVector Point0 = PointAlongAxis + (0.0f * OpticalAxis.GetValue());
246 Объявляет — const FVector Point1 = PointAlongAxis - (1.0f * OpticalAxis.GetValue());
248 Записывает в LookAtRotation значение UKismetMathLibrary::FindLookAtRotation(Point1, Point0)
251 Записывает в CachedNodalOffset значение FTransform::Identity
253 Если (FirstRow->CameraData.bWasNodalOffsetApplied)
255   Объявляет — FNodalPointOffset NodalPointOffset;
257   Если (LensFile->EvaluateNodalPointOffset(OutFocus, OutZoom, NodalPointOffset))
259     Вызывает CachedNodalOffset.SetTranslation(NodalPointOffset.LocationOffset)
260     Вызывает CachedNodalOffset.SetRotation(NodalPointOffset.RotationOffset)
265 Записывает в EntrancePupilPosition значение 0.0f
266 Записывает в OutNodalOffset значение ComputeNodalOffset()
268 Записывает в LastSavedNodalOffset значение OutNodalOffset
269 Записывает в LastSavedEntrancePupilPosition значение EntrancePupilPosition
273 Объявляет — const FLensDistortionState DistortionState = DistortionHandler->GetCurrentDistortionState();
275 Объявляет — const FVector2D FocalLength = DistortionState.FocalLengthInfo.FxFy;
276 Объявляет — const FVector2D ImageCenter = DistortionState.ImageCenter.PrincipalPoint;
279 Объявляет — FTransform NewNodalOffsetTransform;
280 Вызывает NewNodalOffsetTransform.SetLocation(OutNodalOffset.LocationOffset)
281 Вызывает NewNodalOffsetTransform.SetRotation(OutNodalOffset.RotationOffset)
283 Объявляет — FTransform OptimalCameraPose = NewNodalOffsetTransform * CachedNodalOffset.Inverse() * CameraPose;
286 Объявляет — TArray<FVector2f> ImagePoints;
287 Вызывает ImagePoints.Init(FVector2f(ImageCenter.X, ImageCenter.Y), NumPoints)
289 Записывает в OutError значение FOpenCVHelper::ComputeReprojectionError(Points3d, ImagePoints, FocalLength, ImageCenter, OptimalCameraPose)
291 Записывает в bFocusZoomWarningIssued значение false
293 Возвращает true
```

<a id="sym-852619"></a>

## UCameraNodalOffsetAlgoOpticalAxis::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 296 · function

```
UMaterialInterface * UCameraNodalOffsetAlgoOpticalAxis::GetOverlayMaterial() const
```

AST · строки 296–299

```
298 Возвращает TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibration/Materials/M_OutputTexture.M_OutputTexture"))).LoadSynchronous()
```

<a id="sym-852620"></a>

## UCameraNodalOffsetAlgoOpticalAxis::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 301 · function

```
bool UCameraNodalOffsetAlgoOpticalAxis::IsOverlayEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–305

```
304 Возвращает true
```

<a id="sym-852621"></a>

## UCameraNodalOffsetAlgoOpticalAxis::ComputeNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 307 · function

```
FNodalPointOffset UCameraNodalOffsetAlgoOpticalAxis::ComputeNodalOffset() const
```

AST · строки 307–322

```
309 Объявляет — const FVector CameraLocation = PointAlongAxis + (EntrancePupilPosition * OpticalAxis.GetValue());
311 Объявляет — FTransform DesiredCameraTransform;
312 Вызывает DesiredCameraTransform.SetLocation(CameraLocation)
313 Вызывает DesiredCameraTransform.SetRotation(LookAtRotation.Quaternion())
315 Объявляет — const FTransform DesiredOffset = DesiredCameraTransform * CachedInverseCameraPose * CachedNodalOffset;
317 Объявляет — FNodalPointOffset NodalOffset;
318 Записывает в NodalOffset.LocationOffset значение DesiredOffset.GetLocation()
319 Записывает в NodalOffset.RotationOffset значение DesiredOffset.GetRotation()
321 Возвращает NodalOffset
```

<a id="sym-852622"></a>

## UCameraNodalOffsetAlgoOpticalAxis::UpdateNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 324 · function

```
bool UCameraNodalOffsetAlgoOpticalAxis::UpdateNodalOffset()
```

AST · строки 324–357

```
327 Если (!OpticalAxis.IsSet())
329   Возвращает false
332 Если (!NodalOffsetTool.IsValid())
334   Возвращает false
337 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
339 Если (!StepsController)
341   Возвращает false
344 Объявляет — ULensFile* LensFile = StepsController->GetLensFile();
346 Если (!LensFile)
348   Возвращает false
351 Записывает в AdjustedNodalOffset значение ComputeNodalOffset()
354 Объявляет — bool bPointExistsInTable = LensFile->NodalOffsetTable.SetPoint(CachedFocus, CachedZoom, AdjustedNodalOffset);
356 Возвращает bPointExistsInTable
```

<a id="sym-852623"></a>

## UCameraNodalOffsetAlgoOpticalAxis::SaveUpdatedNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 359 · function

```
void UCameraNodalOffsetAlgoOpticalAxis::SaveUpdatedNodalOffset()
```

AST · строки 359–402

```
361 Если (!NodalOffsetTool.IsValid())
363   Завершает вызов без значения
366 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
368 Если (!StepsController)
370   Завершает вызов без значения
373 Объявляет — ULensFile* LensFile = StepsController->GetLensFile();
375 Если (!LensFile)
377   Завершает вызов без значения
381 Объявляет — const FNodalPointOffset CurrentNodalOffset = AdjustedNodalOffset;
382 Объявляет — const float CurrentEntrancePupilPosition = EntrancePupilPosition;
384 Записывает в AdjustedNodalOffset значение LastSavedNodalOffset
385 Записывает в EntrancePupilPosition значение LastSavedEntrancePupilPosition
387 Вызывает LensFile->NodalOffsetTable.SetPoint(CachedFocus, CachedZoom, LastSavedNodalOffset)
389 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveAdjustedNodalOffset", "Save Adjusted Nodal Offset"));
390 Вызывает this->Modify()
391 Вызывает LensFile->Modify()
394 Записывает в AdjustedNodalOffset значение CurrentNodalOffset
395 Записывает в EntrancePupilPosition значение CurrentEntrancePupilPosition
396 Вызывает LensFile->NodalOffsetTable.SetPoint(CachedFocus, CachedZoom, AdjustedNodalOffset)
399 Записывает в LastSavedNodalOffset значение AdjustedNodalOffset
400 Записывает в LastSavedEntrancePupilPosition значение EntrancePupilPosition
```

<a id="sym-852624"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 404 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildUI()
```

AST · строки 404–460

```
406 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Calibrator picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Calibrator", "Calibrator"), BuildCalibrationDevicePickerWidget())] + SVerticalBox::Slot() // Calibrator component picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorComponents", "Calibrator Component(s)"), BuildCalibrationComponentPickerWidget())] + SVerticalBox::Slot() // Calibrator point names .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorPoint", "Calibrator Point"), BuildCalibrationPointsComboBox())] + SVerticalBox::Slot() // Entrance Pupil Position .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("EntrancePupilPosition", "Entrance Pupil Position"), BuildEntrancePupilPositionWidget())] + SVerticalBox::Slot() // Entrance Pupil Position .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Sensitivity", "Sensitivity"), BuildSensitivityWidget())] + SVerticalBox::Slot() // Calibration Rows .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [BuildCalibrationPointsTable()] + SVerticalBox::Slot() // Row manipulation .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Button to clear all rows .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { ClearCalibrationRows(); return FReply::Handled(); }) ] ]
```

<a id="sym-852625"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildUI::__anonc6a17c3c0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 453 · function

```
FReply UCameraNodalOffsetAlgoOpticalAxis::BuildUI::__anonc6a17c3c0102()
```

Лямбда AST · строки 453–456

```
452 Захват лямбды — [&]
454 Вызывает ClearCalibrationRows()
455 Возвращает FReply::Handled()
```

<a id="sym-852626"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 462 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget()
```

AST · строки 462–474

```
464 Возвращает SNew(SNumericEntryBox<float>) .Value_Lambda([&]() { return EntrancePupilPosition; }) .ToolTipText(LOCTEXT("EntrancePupil", "Entrance Pupil")) .IsEnabled_Lambda([&] { return OpticalAxis.IsSet(); }) .OnValueChanged_Lambda([&](double InValue) { EntrancePupilPosition = InValue; UpdateNodalOffset(); SaveUpdatedNodalOffset(); })
```

<a id="sym-852627"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 465 · function

```
UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0202()
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — [&]
465 Возвращает EntrancePupilPosition
```

<a id="sym-852628"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 467 · function

```
UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0302
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [&]
467 Возвращает OpticalAxis.IsSet()
```

<a id="sym-852629"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 469 · function

```
UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget::__anonc6a17c3c0402(double InValue)
```

Лямбда AST · строки 469–473

```
468 Захват лямбды — [&]
470 Записывает в EntrancePupilPosition значение InValue
471 Вызывает UpdateNodalOffset()
472 Вызывает SaveUpdatedNodalOffset()
```

<a id="sym-852630"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 476 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget()
```

AST · строки 476–497

```
478 Возвращает SNew(SComboBox<TSharedPtr<float>>) .OptionsSource(&SensitivityOptions) .IsEnabled_Lambda([&] { return OpticalAxis.IsSet(); }) .OnSelectionChanged_Lambda([&](TSharedPtr<float> NewValue, ESelectInfo::Type Type) -> void { AdjustmentIncrement = *NewValue; }) .OnGenerateWidget_Lambda([&](TSharedPtr<float> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::AsNumber(*InOption)); }) .InitiallySelectedItem(SensitivityOptions[2]) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { return FText::AsNumber(AdjustmentIncrement); }) ]
```

<a id="sym-852631"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 480 · function

```
UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0502
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [&]
480 Возвращает OpticalAxis.IsSet()
```

<a id="sym-852632"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 482 · function

```
void UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0602(TSharedPtr<float> NewValue, ESelectInfo::Type Type)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [&]
483 Записывает в AdjustmentIncrement значение *NewValue
```

<a id="sym-852633"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 486 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0702(TSharedPtr<float> InOption)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [&]
487 Возвращает SNew(STextBlock).Text(FText::AsNumber(*InOption))
```

<a id="sym-852634"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 493 · function

```
FText UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget::__anonc6a17c3c0802()
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [&]
494 Возвращает FText::AsNumber(AdjustmentIncrement)
```

<a id="sym-852635"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.cpp, строка 499 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildHelpWidget()
```

AST · строки 499–533

```
501 Возвращает SNew(STextBlock) .Text(LOCTEXT("NodalOffsetAlgoOpticalAxisHelp", "This nodal offset algorithm will find the nodal point of the lens and compute an offset based\n" "on the current camera pose. First, it will use a set of 3D points that project to the center\n" "of the image to find the optical axis of the lens. Then it will find the nodal point by\n" "finding the entrance pupil point which lies along the optical axis.\n\n" "The 3D points are taken from the calibrator object, which you need to select using the\n" "provided picker. All that is required is that the object contains one or more 'Calibration\n'" "Point Components'. These 3d calibration points will appear in the provided drop-down.\n" "The calibrator you use should have some identifiable marker that will be easy to locate\n" "in the viewport (such as a bright LED).\n\n" "To build the set of 3d points that lie along the optical axis, align the marker on your\n" "calibrator to the center of the crosshair that appears over the viewport. Note that the\n" "crosshair may not be centered at the precise center of the image, but rather at the principal\n" "point (which should already have been calibrated in the lens distortion calibration). You will\n" "need to capture at least two points to find the optical axis, but more points may give more\n" "accurate results.\n\n" "Once those points are captured, the algorithm will find a best-fit line that passes through\n" "the set of points. This is the optical axis of the lens, and the nodal point lies somewhere\n" "along that axis.\n\n" "The final step is to adjust the entrance pupil position until a tracked object in the scene\n" "is visibly aligned with its CG counterpart in the simulcam viewport.\n\n" "Notes:\n\n" " - This calibration step relies on the camera having a lens distortion calibration.\n" " - It requires the camera to not move much from the moment you capture the first\n" "   point until you capture the last one.\n" ))
```

<a id="sym-852636"></a>

## UCameraNodalOffsetAlgoOpticalAxis::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 28 · prototype

```
void UCameraNodalOffsetAlgoOpticalAxis::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

[Разбор связанной реализации](symbols-0853.md#sym-852615)

Комментарий исходника

```
~ Begin CalibPointsNodalOffsetAlgo
```

<a id="sym-852637"></a>

## UCameraNodalOffsetAlgoOpticalAxis::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 29 · prototype

```
void UCameraNodalOffsetAlgoOpticalAxis::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852616)

<a id="sym-852638"></a>

## UCameraNodalOffsetAlgoOpticalAxis::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 30 · prototype

```
bool UCameraNodalOffsetAlgoOpticalAxis::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852617)

<a id="sym-852639"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 31 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852624)

<a id="sym-852640"></a>

## UCameraNodalOffsetAlgoOpticalAxis::GetNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 32 · prototype

```
bool UCameraNodalOffsetAlgoOpticalAxis::GetNodalOffset(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852618)

<a id="sym-852641"></a>

## UCameraNodalOffsetAlgoOpticalAxis::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 33 · function

```
FName UCameraNodalOffsetAlgoOpticalAxis::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Optical Axis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("Nodal Offset Optical Axis")
```

<a id="sym-852642"></a>

## UCameraNodalOffsetAlgoOpticalAxis::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 34 · function

```
FName UCameraNodalOffsetAlgoOpticalAxis::ShortName() const
```

Возвращает результат TEXT с аргументами "OpticalAxis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("OpticalAxis")
```

<a id="sym-852643"></a>

## UCameraNodalOffsetAlgoOpticalAxis::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 35 · prototype

```
UMaterialInterface * UCameraNodalOffsetAlgoOpticalAxis::GetOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852619)

<a id="sym-852644"></a>

## UCameraNodalOffsetAlgoOpticalAxis::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 36 · prototype

```
bool UCameraNodalOffsetAlgoOpticalAxis::IsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852620)

<a id="sym-852645"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 37 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852635)

<a id="sym-852646"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 94 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildEntrancePupilPositionWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852626)

Комментарий исходника

```
Build a widget that allows the user to manually enter a value for the entrance pupil position
```

<a id="sym-852647"></a>

## UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 97 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoOpticalAxis::BuildSensitivityWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852630)

Комментарий исходника

```
Builds the UI of the sensitivity widget
```

<a id="sym-852648"></a>

## UCameraNodalOffsetAlgoOpticalAxis::ComputeNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 100 · prototype

```
FNodalPointOffset UCameraNodalOffsetAlgoOpticalAxis::ComputeNodalOffset() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852621)

Комментарий исходника

```
Compute the nodal offset based on the cached data and the current entrance pupil position
```

<a id="sym-852649"></a>

## UCameraNodalOffsetAlgoOpticalAxis::UpdateNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 103 · prototype

```
bool UCameraNodalOffsetAlgoOpticalAxis::UpdateNodalOffset()
```

[Разбор связанной реализации](symbols-0853.md#sym-852622)

Комментарий исходника

```
Recomputes the nodal offset and updates the lens file table
```

<a id="sym-852650"></a>

## UCameraNodalOffsetAlgoOpticalAxis::SaveUpdatedNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoOpticalAxis.h, строка 106 · prototype

```
void UCameraNodalOffsetAlgoOpticalAxis::SaveUpdatedNodalOffset()
```

[Разбор связанной реализации](symbols-0853.md#sym-852623)

Комментарий исходника

```
Modifies the Lens File so that there is a transaction associated with the most recent nodal offset update
```

<a id="sym-852651"></a>

## UE::NodalOffsetAlgoPointsAnalytics::RecordEvent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 52 · function

```
void UE::NodalOffsetAlgoPointsAnalytics::RecordEvent(FString FriendlyName,int32 DatasetSize)
```

AST · строки 52–63

```
54 Если (FEngineAnalytics::IsAvailable())
56   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
58   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Pattern"), *FriendlyName))
59   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DatasetSize"), FString::Printf(TEXT("%d"), DatasetSize)))
61   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CameraCalibration.NodalOffsetCalibrationStarted"), EventAttributes)
```

<a id="sym-852652"></a>

## CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 73 · function

```
CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::SLATE_BEGIN_ARGS(SCalibrationRowGenerator)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-852653"></a>

## CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::SLATE_ARGUMENT

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 76 · function

```
CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::SLATE_ARGUMENT(TSharedPtr<FNodalOffsetPointsRowData>,CalibrationRowData)
```

Границы Ctags · строки 76–89

```
82 Записывает в CalibrationRowData значение Args._CalibrationRowData
84 Вызывает SMultiColumnTableRow<TSharedPtr<FNodalOffsetPointsRowData>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-852654"></a>

## CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::GenerateWidgetForColumn

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 92 · function

```
TSharedRef<SWidget> CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 92–120

```
94 Если (ColumnName == TEXT("Name"))
96   Объявляет — const FString Text = CalibrationRowData->CalibratorPointData.Name;
97   Возвращает SNew(STextBlock).Text(FText::FromString(Text))
100 Если (ColumnName == TEXT("Point2D"))
102   Объявляет — const FString Text = FString::Printf(TEXT("(%.2f, %.2f)"), CalibrationRowData->Point2D.X, CalibrationRowData->Point2D.Y);
106   Возвращает SNew(STextBlock).Text(FText::FromString(Text))
109 Если (ColumnName == TEXT("Point3D"))
111   Объявляет — const FString Text = FString::Printf(TEXT("(%.0f, %.0f, %.0f)"), CalibrationRowData->CalibratorPointData.Location.X, CalibrationRowData->CalibratorPointData.Location.Y, CalibrationRowData->CalibratorPointData.Location.Z);
116   Возвращает SNew(STextBlock).Text(FText::FromString(Text))
119 Возвращает SNullWidget::NullWidget
```

<a id="sym-852655"></a>

## CameraNodalOffsetAlgoPoints::AverageSinglePoseResults

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 147 · function

```
bool CameraNodalOffsetAlgoPoints::AverageSinglePoseResults(const TArray<FSinglePoseResult> & SinglePoseResults,FTransform & OutAvgTransform)
```

AST · строки 147–210

```
151 Объявляет — int32 TotalNumSamples = 0;
153 Перебор — for (const FSinglePoseResult& SinglePoseResult : SinglePoseResults)
155   Обновляет TotalNumSamples операцией += с SinglePoseResult.NumSamples
158 Если (TotalNumSamples < 1)
160   Возвращает false
165 Объявляет — FVector AverageLocation(0);
167 Перебор — for (const FSinglePoseResult& SinglePoseResult : SinglePoseResults)
169   Объявляет — const float Weight = float(SinglePoseResult.NumSamples) / TotalNumSamples;
170   Обновляет AverageLocation операцией += с Weight * SinglePoseResult.Transform.GetLocation()
175 Объявляет — FQuat::FReal AverageQuatVec[4] = { 0 };
177 Перебор — for (const FSinglePoseResult& SinglePoseResult : SinglePoseResults)
179   Объявляет — const FQuat Rotation = SinglePoseResult.Transform.GetRotation();
181   Объявляет — const FQuat::FReal ThisQuat[4] = { Rotation.X, Rotation.Y, Rotation.Z, Rotation.W, };
188   Объявляет — float Weight = float(SinglePoseResult.NumSamples) / TotalNumSamples;
190   Если ((Rotation | SinglePoseResults[0].Transform.GetRotation()) < 0)
192     Записывает в Weight значение -Weight
195   Цикл — for (int32 QuatIdx = 0; QuatIdx < 4; ++QuatIdx)
197     Обновляет AverageQuatVec[QuatIdx] операцией += с Weight * ThisQuat[QuatIdx]
201 Объявляет — const FQuat AverageQuat(AverageQuatVec[0], AverageQuatVec[1], AverageQuatVec[2], AverageQuatVec[3]);
205 Вызывает OutAvgTransform.SetTranslation(AverageLocation)
206 Вызывает OutAvgTransform.SetRotation(AverageQuat.GetNormalized())
207 Вызывает OutAvgTransform.SetScale3D(FVector(1))
209 Возвращает true
```

<a id="sym-852656"></a>

## UCameraNodalOffsetAlgoPoints::MinimizeReprojectionError

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 213 · function

```
double UCameraNodalOffsetAlgoPoints::MinimizeReprojectionError(FTransform & InOutNodalOffset,const TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & SamePoseRowGroups) const
```

AST · строки 213–303

```
215 Объявляет — const FCameraCalibrationStepsController* StepsController;
216 Объявляет — const ULensFile* LensFile;
218 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
220   Возвращает -1.0
223 Объявляет — const ULensDistortionModelHandlerBase* DistortionHandler = StepsController->GetDistortionHandler();
224 Если (!DistortionHandler)
226   Возвращает -1.0
229 Объявляет — const FLensDistortionState DistortionState = DistortionHandler->GetCurrentDistortionState();
231 Объявляет — const FVector2D FocalLength = DistortionState.FocalLengthInfo.FxFy;
232 Объявляет — const FVector2D ImageCenter = FVector2D(0.5, 0.5);
234 Если (!ensureMsgf((CalibrationRows.Num() > 0), TEXT("Not enough calibration rows")))
236   Возвращает -1.0
239 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = CalibrationRows[0];
241 Объявляет — FTransform ExistingOffset = FTransform::Identity;
243 Если (FirstRow->CameraData.bWasNodalOffsetApplied)
245   Объявляет — FNodalPointOffset NodalPointOffset;
246   Объявляет — const float Focus = FirstRow->CameraData.InputFocus;
247   Объявляет — const float Zoom = FirstRow->CameraData.InputZoom;
249   Если (LensFile->EvaluateNodalPointOffset(Focus, Zoom, NodalPointOffset))
251     Вызывает ExistingOffset.SetTranslation(NodalPointOffset.LocationOffset)
252     Вызывает ExistingOffset.SetRotation(NodalPointOffset.RotationOffset)
256 Если (!ensureMsgf(FirstRow->bUndistortedIsValid, TEXT("This method operates on undistorted 2D points. Call UndistortCalibrationRowPoints() prior to calling this method")))
258   Возвращает -1.0
261 Объявляет — const int32 NumGroups = SamePoseRowGroups.Num();
263 Объявляет — TArray<TArray<FVector>> ObjectPoints;
264 Вызывает ObjectPoints.Reserve(NumGroups)
266 Объявляет — TArray<TArray<FVector2f>> ImagePoints;
267 Вызывает ImagePoints.Reserve(NumGroups)
269 Объявляет — TArray<FTransform> CameraPoses;
270 Вызывает CameraPoses.Reserve(NumGroups)
272 Цикл — for (int32 PoseGroupIndex = 0; PoseGroupIndex < NumGroups; ++PoseGroupIndex)
274   Объявляет — const TArray<TSharedPtr<FNodalOffsetPointsRowData>>& PoseGroup = *(SamePoseRowGroups[PoseGroupIndex]);
276   Если (!ensureMsgf((PoseGroup.Num() > 0), TEXT("Not enough calibration rows")))
278     Возвращает -1.0
281   Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRowInPoseGroup = PoseGroup[0];
282   Объявляет — const FTransform CameraPose = FirstRowInPoseGroup->CameraData.Pose;
285   Вызывает CameraPoses.Add(ExistingOffset.Inverse() * CameraPose)
287   Объявляет — TArray<FVector> Points3d;
288   Объявляет — TArray<FVector2f> Points2d;
289   Вызывает Points3d.Reserve(PoseGroup.Num())
290   Вызывает Points2d.Reserve(PoseGroup.Num())
292   Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : PoseGroup)
294     Вызывает Points3d.Add(Row->CalibratorPointData.Location)
295     Вызывает Points2d.Add(Row->UndistortedPoint2D)
298   Вызывает ObjectPoints.Add(Points3d)
299   Вызывает ImagePoints.Add(Points2d)
302 Возвращает FCameraCalibrationSolver::OptimizeNodalOffset(ObjectPoints, ImagePoints, FocalLength, ImageCenter, CameraPoses, InOutNodalOffset)
```

<a id="sym-852657"></a>

## UCameraNodalOffsetAlgoPoints::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 305 · function

```
void UCameraNodalOffsetAlgoPoints::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

AST · строки 305–313

```
307 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UCameraNodalOffsetAlgoPoints::OnObjectsReplaced)
309 Записывает в NodalOffsetTool значение InNodalOffsetTool
312 Вызывает SetCalibrator(FindFirstCalibrator())
```

<a id="sym-852658"></a>

## UCameraNodalOffsetAlgoPoints::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 315 · function

```
void UCameraNodalOffsetAlgoPoints::Shutdown()
```

AST · строки 315–320

```
317 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
319 Вызывает NodalOffsetTool.Reset()
```

<a id="sym-852659"></a>

## UCameraNodalOffsetAlgoPoints::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 322 · function

```
void UCameraNodalOffsetAlgoPoints::Tick(float DeltaTime)
```

AST · строки 322–453

```
324 Если (!NodalOffsetTool.IsValid())
326   Завершает вызов без значения
329 Объявляет — FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
331 Если (!StepsController)
333   Завершает вызов без значения
337 Если (!StepsController->IsPaused())
340   Тело цикла — do
342     Вызывает LastCalibratorPoints.Empty()
344     Перебор — for (const TSharedPtr<FCalibratorPointData>& CalibratorPoint : CurrentCalibratorPoints)
346       Если (!CalibratorPoint.IsValid())
348         Переходит к следующей итерации — continue;
351       Объявляет — FNodalOffsetPointsCalibratorPointData PointCache;
353       Если (!CalibratorPointCacheFromName(CalibratorPoint->Name, PointCache))
355         Переходит к следующей итерации — continue;
358       Вызывает LastCalibratorPoints.Emplace(MoveTemp(PointCache))
340   Условие продолжения — (0)
363   Тело цикла — do
365     Записывает в LastCameraData.bIsValid значение false
367     Объявляет — const FLensFileEvaluationInputs EvalInputs = StepsController->GetLensFileEvaluationInputs();
370     Если (!EvalInputs.bIsValid)
372       Выходит из ближайшего цикла или switch — break;
375     Объявляет — const ACameraActor* Camera = StepsController->GetCamera();
377     Если (!Camera)
379       Выходит из ближайшего цикла или switch — break;
382     Объявляет — const UCameraComponent* CameraComponent = Camera->GetCameraComponent();
384     Если (!CameraComponent)
386       Выходит из ближайшего цикла или switch — break;
389     Записывает в LastCameraData.Pose значение CameraComponent->GetComponentToWorld()
390     Записывает в LastCameraData.UniqueId значение Camera->GetUniqueID()
391     Записывает в LastCameraData.InputFocus значение EvalInputs.Focus
392     Записывает в LastCameraData.InputZoom значение EvalInputs.Zoom
394     Объявляет — const ULensComponent* LensComponent = StepsController->FindLensComponent();
395     Если (LensComponent)
397       Записывает в LastCameraData.bWasNodalOffsetApplied значение LensComponent->WasNodalOffsetAppliedThisTick()
398       Записывает в LastCameraData.bWasDistortionEvaluated значение LensComponent->WasDistortionEvaluated()
401     Объявляет — const AActor* CameraParentActor = Camera->GetAttachParentActor();
403     Если (CameraParentActor)
405       Записывает в LastCameraData.ParentPose значение CameraParentActor->GetTransform()
406       Записывает в LastCameraData.ParentUniqueId значение CameraParentActor->GetUniqueID()
408     Иначе
410       Записывает в LastCameraData.ParentUniqueId значение INDEX_NONE
413     Если (Calibrator.IsValid())
415       Записывает в LastCameraData.CalibratorPose значение Calibrator->GetTransform()
416       Записывает в LastCameraData.CalibratorUniqueId значение Calibrator->GetUniqueID()
418       Объявляет — const AActor* CalibratorParentActor = Calibrator->GetAttachParentActor();
420       Если (CalibratorParentActor)
422         Записывает в LastCameraData.CalibratorParentPose значение CalibratorParentActor->GetTransform()
423         Записывает в LastCameraData.CalibratorParentUniqueId значение CalibratorParentActor->GetUniqueID()
425       Иначе
427         Записывает в LastCameraData.CalibratorParentUniqueId значение INDEX_NONE
430       Вызывает LastCameraData.CalibratorComponentPoses.Empty()
432       Перебор — for (const TWeakObjectPtr<const UCalibrationPointComponent>& CalibrationComponentPtr : ActiveCalibratorComponents)
434         Если (const UCalibrationPointComponent* const CalibrationComponent = CalibrationComponentPtr.Get())
436           Если (USceneComponent* AttachComponent = CalibrationComponent->GetAttachParent())
438             Вызывает LastCameraData.CalibratorComponentPoses.Add(AttachComponent->GetUniqueID(), AttachComponent->GetComponentTransform())
443     Иначе
445       Записывает в LastCameraData.CalibratorUniqueId значение INDEX_NONE
446       Записывает в LastCameraData.CalibratorParentUniqueId значение INDEX_NONE
449     Записывает в LastCameraData.bIsValid значение true
363   Условие продолжения — (0)
```

<a id="sym-852660"></a>

## UCameraNodalOffsetAlgoPoints::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 455 · function

```
bool UCameraNodalOffsetAlgoPoints::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 455–561

```
458 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
460   Возвращает false
463 Если (!ensure(NodalOffsetTool.IsValid()))
465   Возвращает true
468 Объявляет — FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
470 Если (!ensure(StepsController))
472   Возвращает true
475 Если (!LastCameraData.bIsValid)
477   Объявляет — FText ErrorMessage = LOCTEXT("InvalidLastCameraData", "Could not find a cached set of camera data (e.g. FIZ). Check the Lens Component to make sure it has valid evaluation inputs.");
478   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
479   Возвращает true
483 Объявляет — FNodalOffsetPointsCalibratorPointData LastCalibratorPoint;
484 Записывает в LastCalibratorPoint.bIsValid значение false
486 Объявляет — TSharedPtr<FCalibratorPointData> CalibratorPoint = CalibratorPointsComboBox->GetSelectedItem();
488 Если (!CalibratorPoint.IsValid())
490   Возвращает true
494 Перебор — for (const FNodalOffsetPointsCalibratorPointData& PointCache : LastCalibratorPoints)
496   Если (PointCache.bIsValid && (PointCache.Name == CalibratorPoint->Name))
498     Записывает в LastCalibratorPoint значение PointCache
499     Выходит из ближайшего цикла или switch — break;
505 Если (!LastCalibratorPoint.bIsValid)
507   Возвращает true
511 Вызывает ExportSessionData()
514 Объявляет — TSharedPtr<FNodalOffsetPointsRowData> Row = MakeShared<FNodalOffsetPointsRowData>();
517 Объявляет — const uint32 RowIndex = NodalOffsetTool->AdvanceSessionRowIndex();
519 Записывает в Row->Index значение RowIndex
520 Записывает в Row->CameraData значение LastCameraData
521 Записывает в Row->CalibratorPointData значение LastCalibratorPoint
524 Если (!StepsController->CalculateNormalizedMouseClickPosition(MyGeometry, MouseEvent, Row->Point2D, ESimulcamViewportPortion::CameraFeed))
526   Возвращает true
531 Объявляет — FText ErrorMessage;
533 Если (!ValidateNewRow(Row, ErrorMessage))
535   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, LOCTEXT("NewRowError", "New Row Error"))
536   Возвращает true
541 Вызывает CalibrationRows.Add(Row)
544 Вызывает ExportRow(Row)
547 Если (CalibrationListView.IsValid())
549   Вызывает CalibrationListView->RequestListRefresh()
550   Вызывает CalibrationListView->RequestNavigateToItem(Row)
554 Если (AdvanceCalibratorPoint())
557   Вызывает StepsController->Play()
560 Возвращает true
```

<a id="sym-852661"></a>

## UCameraNodalOffsetAlgoPoints::AdvanceCalibratorPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 563 · function

```
bool UCameraNodalOffsetAlgoPoints::AdvanceCalibratorPoint()
```

AST · строки 563–585

```
565 Объявляет — TSharedPtr<FCalibratorPointData> CurrentItem = CalibratorPointsComboBox->GetSelectedItem();
567 Если (!CurrentItem.IsValid())
569   Возвращает false
572 Цикл — for (int32 PointIdx = 0; PointIdx < CurrentCalibratorPoints.Num(); PointIdx++)
574   Если (CurrentCalibratorPoints[PointIdx]->Name == CurrentItem->Name)
576     Объявляет — const int32 NextIdx = (PointIdx + 1) % CurrentCalibratorPoints.Num();
577     Вызывает CalibratorPointsComboBox->SetSelectedItem(CurrentCalibratorPoints[NextIdx])
580     Возвращает !NextIdx
584 Возвращает false
```

<a id="sym-852662"></a>

## UCameraNodalOffsetAlgoPoints::GetCurrentCalibratorPointLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 587 · function

```
bool UCameraNodalOffsetAlgoPoints::GetCurrentCalibratorPointLocation(FVector & OutLocation)
```

AST · строки 587–606

```
589 Объявляет — TSharedPtr<FCalibratorPointData> CalibratorPointData = CalibratorPointsComboBox->GetSelectedItem();
591 Если (!CalibratorPointData.IsValid())
593   Возвращает false
596 Объявляет — FNodalOffsetPointsCalibratorPointData PointCache;
598 Если (!CalibratorPointCacheFromName(CalibratorPointData->Name, PointCache))
600   Возвращает false
603 Записывает в OutLocation значение PointCache.Location
605 Возвращает true
```

<a id="sym-852663"></a>

## UCameraNodalOffsetAlgoPoints::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 608 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildUI()
```

AST · строки 608–640

```
610 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Calibrator picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("Calibrator", "Calibrator"), BuildCalibrationDevicePickerWidget()) ] + SVerticalBox::Slot() // Calibrator component picker .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorComponents", "Calibrator Component(s)"), BuildCalibrationComponentPickerWidget())] +SVerticalBox::Slot() // Calibrator point names .AutoHeight() .MaxHeight(FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(LOCTEXT("CalibratorPoint", "Calibrator Point"), BuildCalibrationPointsComboBox()) ] + SVerticalBox::Slot() // Calibration Rows .AutoHeight() .MaxHeight(12 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) [ BuildCalibrationPointsTable() ] + SVerticalBox::Slot() // Action buttons (e.g. Remove, Clear) .HAlign(EHorizontalAlignment::HAlign_Center) .AutoHeight() .Padding(0,20) [ BuildCalibrationActionButtons() ]
```

<a id="sym-852664"></a>

## UCameraNodalOffsetAlgoPoints::ValidateNewRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 642 · function

```
bool UCameraNodalOffsetAlgoPoints::ValidateNewRow(TSharedPtr<FNodalOffsetPointsRowData> & Row,FText & OutErrorMessage) const
```

AST · строки 642–719

```
644 Объявляет — const FCameraCalibrationStepsController* StepsController;
645 Объявляет — const ULensFile* LensFile;
647 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
649   Записывает в OutErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
650   Возвращает false
653 Если (!Row.IsValid())
655   Записывает в OutErrorMessage значение LOCTEXT("InvalidRowPointer", "Invalid row pointer")
656   Возвращает false
661 Если (!Row->CameraData.bWasDistortionEvaluated)
663   Записывает в OutErrorMessage значение LOCTEXT("DistortionNotEvaluated", "Distortion was not evaluated")
664   Возвращает false
669 Объявляет — const ACameraActor* Camera = StepsController->GetCamera();
671 Если (!Camera || !Camera->GetCameraComponent())
673   Записывает в OutErrorMessage значение LOCTEXT("MissingCamera", "Missing camera")
674   Возвращает false
677 Если (Camera->GetUniqueID() != Row->CameraData.UniqueId)
679   Записывает в OutErrorMessage значение LOCTEXT("DifferentCameraAsSelected", "Different camera as selected")
680   Возвращает false
683 Если (!CalibrationRows.Num())
685   Возвращает true
689 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = CalibrationRows[0];
691 Если (FirstRow->CameraData.UniqueId != Row->CameraData.UniqueId)
693   Записывает в OutErrorMessage значение LOCTEXT("CameraChangedDuringTheTest", "Camera changed during the test")
694   Возвращает false
699 Если (FirstRow->CameraData.ParentUniqueId != Row->CameraData.ParentUniqueId)
701   Записывает в OutErrorMessage значение LOCTEXT("CameraParentChangedDuringTheTest", "Camera parent changed during the test")
702   Возвращает false
709 Если (FirstRow->CameraData.bWasNodalOffsetApplied != Row->CameraData.bWasNodalOffsetApplied)
711   Записывает в OutErrorMessage значение LOCTEXT("ApplyNodalOffsetChanged", "Apply nodal offset changed")
712   Возвращает false
718 Возвращает true
```

<a id="sym-852665"></a>

## UCameraNodalOffsetAlgoPoints::BasicCalibrationChecksPass

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 721 · function

```
bool UCameraNodalOffsetAlgoPoints::BasicCalibrationChecksPass(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

AST · строки 721–794

```
723 Объявляет — const FCameraCalibrationStepsController* StepsController;
724 Объявляет — const ULensFile* LensFile;
726 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
728   Записывает в OutErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
729   Возвращает false
736 Если (Rows.Num() < 4)
738   Записывает в OutErrorMessage значение LOCTEXT("LessThanFourSamples", "At least 4 correspondence points are required")
739   Возвращает false
743 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : Rows)
745   Если (!ensure(Row.IsValid()))
747     Записывает в OutErrorMessage значение LOCTEXT("InvalidRow", "Invalid Row")
748     Возвращает false
754 Объявляет — const ACameraActor* Camera = StepsController->GetCamera();
756 Если (!Camera || !Camera->GetCameraComponent())
758   Записывает в OutErrorMessage значение LOCTEXT("MissingCamera", "Missing camera")
759   Возвращает false
762 Объявляет — UCameraComponent* CameraComponent = Camera->GetCameraComponent();
763 Вызывает check(CameraComponent)
765 Объявляет — UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CameraComponent);
767 Если (!CineCameraComponent)
769   Записывает в OutErrorMessage значение LOCTEXT("OnlyCineCamerasSupported", "Only cine cameras are supported")
770   Возвращает false
773 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = Rows[0];
777 Если (Camera->GetUniqueID() != FirstRow->CameraData.UniqueId)
779   Записывает в OutErrorMessage значение LOCTEXT("DifferentCameraAsSelected", "Different camera as selected")
780   Возвращает false
784 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : Rows)
786   Если (!FCameraCalibrationUtils::IsNearlyEqual(FirstRow->CameraData.Pose, Row->CameraData.Pose))
788     Записывает в OutErrorMessage значение LOCTEXT("CameraMoved", "Camera moved too much between samples.")
789     Возвращает false
793 Возвращает true
```

<a id="sym-852666"></a>

## UCameraNodalOffsetAlgoPoints::CalculatedOptimalCameraComponentPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 796 · function

```
bool UCameraNodalOffsetAlgoPoints::CalculatedOptimalCameraComponentPose(FTransform & OutDesiredCameraTransform,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

AST · строки 796–852

```
801 Если (!BasicCalibrationChecksPass(Rows, OutErrorMessage))
803   Возвращает false
806 Если (!NodalOffsetTool.IsValid())
808   Возвращает false
811 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
813 Если (!StepsController)
815   Возвращает false
818 Объявляет — const ULensDistortionModelHandlerBase* DistortionHandler = StepsController->GetDistortionHandler();
819 Если (!DistortionHandler)
821   Записывает в OutErrorMessage значение LOCTEXT("DistortionHandlerNotFound", "No distortion source found")
822   Возвращает false
825 Объявляет — TArray<FVector> ObjectPoints;
826 Вызывает ObjectPoints.Reserve(Rows.Num())
828 Объявляет — TArray<FVector2f> ImagePoints;
829 Вызывает ImagePoints.Reserve(Rows.Num())
831 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : Rows)
833   Вызывает ObjectPoints.Add(Row->CalibratorPointData.Location)
834   Вызывает ImagePoints.Add(Row->UndistortedPoint2D)
837 Объявляет — const FLensDistortionState DistortionState = DistortionHandler->GetCurrentDistortionState();
838 Объявляет — const FVector2D FocalLength = DistortionState.FocalLengthInfo.FxFy;
839 Объявляет — const FVector2D ImageCenter = FVector2D(0.5, 0.5);
841 Объявляет — TArray<float> DistortionParameters = { 0.0f, 0.0f, 0.0f, 0.0f, 0.0f };
844 Объявляет — bool bResult = FOpenCVHelper::SolvePnP(ObjectPoints, ImagePoints, FocalLength, ImageCenter, DistortionParameters, OutDesiredCameraTransform);
845 Если (!bResult)
847   Записывает в OutErrorMessage значение LOCTEXT("SolvePnpFailed", "Failed to resolve a camera position given the data in the calibration rows. Please retry the calibration.")
848   Возвращает false
851 Возвращает true
```

<a id="sym-852667"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorMovedInAnyRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 854 · function

```
bool UCameraNodalOffsetAlgoPoints::CalibratorMovedInAnyRow(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows) const
```

AST · строки 854–888

```
857 Если (!Rows.Num())
859   Возвращает false
862 Объявляет — TSharedPtr<FNodalOffsetPointsRowData> FirstRow;
864 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : Rows)
866   Если (!FirstRow.IsValid())
868     Если (ensure(Row.IsValid()))
870       Записывает в FirstRow значение Row
873     Переходит к следующей итерации — continue;
876   Если (!ensure(Row.IsValid()))
878     Переходит к следующей итерации — continue;
881   Если (!FCameraCalibrationUtils::IsNearlyEqual(FirstRow->CameraData.CalibratorPose, Row->CameraData.CalibratorPose))
883     Возвращает true
887 Возвращает false
```

<a id="sym-852668"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorMovedAcrossGroups

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 891 · function

```
bool UCameraNodalOffsetAlgoPoints::CalibratorMovedAcrossGroups(const TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & SamePoseRowGroups) const
```

AST · строки 891–907

```
894 Объявляет — TArray<TSharedPtr<FNodalOffsetPointsRowData>> Rows;
896 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
898   Если (!ensure(SamePoseRowGroup.IsValid()))
900     Переходит к следующей итерации — continue;
903   Вызывает Rows.Append(*SamePoseRowGroup)
906 Возвращает CalibratorMovedInAnyRow(Rows)
```

<a id="sym-852669"></a>

## UCameraNodalOffsetAlgoPoints::GetNodalOffsetSinglePose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 909 · function

```
bool UCameraNodalOffsetAlgoPoints::GetNodalOffsetSinglePose(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

AST · строки 909–977

```
917 Объявляет — const FCameraCalibrationStepsController* StepsController;
918 Объявляет — const ULensFile* LensFile;
920 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
922   Записывает в OutErrorMessage значение LOCTEXT("LensNotFound", "Lens not found")
923   Возвращает false
926 Объявляет — FTransform DesiredCameraTransform;
928 Если (!CalculatedOptimalCameraComponentPose(DesiredCameraTransform, Rows, OutErrorMessage))
930   Возвращает false
948 Вызывает check(Rows.Num())
949 Вызывает check(Rows[0].IsValid())
951 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = Rows[0];
953 Записывает в OutFocus значение FirstRow->CameraData.InputFocus
954 Записывает в OutZoom значение FirstRow->CameraData.InputZoom
958 Объявляет — FTransform ExistingOffset = FTransform::Identity;
960 Если (FirstRow->CameraData.bWasNodalOffsetApplied)
962   Объявляет — FNodalPointOffset NodalPointOffset;
964   Если (LensFile->EvaluateNodalPointOffset(OutFocus, OutZoom, NodalPointOffset))
966     Вызывает ExistingOffset.SetTranslation(NodalPointOffset.LocationOffset)
967     Вызывает ExistingOffset.SetRotation(NodalPointOffset.RotationOffset)
971 Объявляет — FTransform DesiredOffset = DesiredCameraTransform * FirstRow->CameraData.Pose.Inverse() * ExistingOffset;
973 Записывает в OutNodalOffset.LocationOffset значение DesiredOffset.GetLocation()
974 Записывает в OutNodalOffset.RotationOffset значение DesiredOffset.GetRotation()
976 Возвращает true
```

<a id="sym-852670"></a>

## UCameraNodalOffsetAlgoPoints::GetNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 979 · function

```
bool UCameraNodalOffsetAlgoPoints::GetNodalOffset(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,FText & OutErrorMessage)
```

AST · строки 979–1070

```
981 Объявляет — using namespace CameraNodalOffsetAlgoPoints;
983 Объявляет — const FCameraCalibrationStepsController* StepsController;
984 Объявляет — const ULensFile* LensFile;
986 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
988   Записывает в OutErrorMessage значение LOCTEXT("LensNotFound", "Lens not found")
989   Возвращает false
993 Объявляет — TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> SamePoseRowGroups;
994 Вызывает GroupRowsByCameraPose(SamePoseRowGroups, CalibrationRows)
996 Если (!SamePoseRowGroups.Num())
998   Записывает в OutErrorMessage значение LOCTEXT("NotEnoughRows", "Not enough calibration rows. Please add more samples and try again.")
999   Возвращает false
1003 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1005   Если (!BasicCalibrationChecksPass(*SamePoseRowGroup, OutErrorMessage))
1007     Возвращает false
1011 Вызывает UE::NodalOffsetAlgoPointsAnalytics::RecordEvent(FriendlyName().ToString(), CalibrationRows.Num())
1014 Вызывает UndistortCalibrationRowPoints()
1016 Объявляет — TArray<FSinglePoseResult> SinglePoseResults;
1017 Вызывает SinglePoseResults.Reserve(SamePoseRowGroups.Num())
1020 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1022   Объявляет — FNodalPointOffset NodalOffset;
1024   Если (!GetNodalOffsetSinglePose( NodalOffset, OutFocus, OutZoom, OutError, *SamePoseRowGroup, OutErrorMessage))
1032     Возвращает false
1037   Объявляет — FSinglePoseResult SinglePoseResult;
1039   Вызывает SinglePoseResult.Transform.SetLocation(NodalOffset.LocationOffset)
1040   Вызывает SinglePoseResult.Transform.SetRotation(NodalOffset.RotationOffset)
1041   Записывает в SinglePoseResult.NumSamples значение SamePoseRowGroup->Num()
1043   Вызывает SinglePoseResults.Add(SinglePoseResult)
1046 Вызывает check(SinglePoseResults.Num())
1048 Объявляет — FTransform AverageTransform;
1050 Если (!AverageSinglePoseResults(SinglePoseResults, AverageTransform))
1052   Записывает в OutErrorMessage значение LOCTEXT("CouldNotAverageSinglePoseResults", "There was an error when averaging the single pose results")
1055   Возвращает false
1059 Записывает в OutError значение MinimizeReprojectionError(AverageTransform, SamePoseRowGroups)
1063 Записывает в OutNodalOffset.LocationOffset значение AverageTransform.GetLocation()
1064 Записывает в OutNodalOffset.RotationOffset значение AverageTransform.GetRotation()
1069 Возвращает true
```

<a id="sym-852671"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1072 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget()
```

AST · строки 1072–1100

```
1074 Возвращает SNew(SFilterableActorPicker) .OnSetObject_Lambda([&](const FAssetData& AssetData) -> void { if (AssetData.IsValid()) { SetCalibrator(Cast<AActor>(AssetData.GetAsset())); } }) .OnShouldFilterAsset_Lambda([&](const FAssetData& AssetData) -> bool { const AActor* Actor = Cast<AActor>(AssetData.GetAsset()); if (!Actor) { return false; } TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationPoints; Actor->GetComponents(CalibrationPoints); return (CalibrationPoints.Num() > 0); }) .ActorAssetData_Lambda([&]() -> FAssetData { return FAssetData(GetCalibrator(), true); })
```

<a id="sym-852672"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1076 · function

```
void UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80102(const FAssetData& AssetData)
```

Лямбда AST · строки 1076–1081

```
1075 Захват лямбды — [&]
1077 Если (AssetData.IsValid())
1079   Вызывает SetCalibrator(Cast<AActor>(AssetData.GetAsset()))
```

<a id="sym-852673"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1083 · function

```
bool UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80202(const FAssetData& AssetData)
```

Лямбда AST · строки 1083–1095

```
1082 Захват лямбды — [&]
1084 Объявляет — const AActor* Actor = Cast<AActor>(AssetData.GetAsset());
1086 Если (!Actor)
1088   Возвращает false
1091 Объявляет — TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationPoints;
1092 Вызывает Actor->GetComponents(CalibrationPoints)
1094 Возвращает (CalibrationPoints.Num() > 0)
```

<a id="sym-852674"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1097 · function

```
FAssetData UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget::__anon0e954bf80302()
```

Лямбда AST · строки 1097–1099

```
1096 Захват лямбды — [&]
1098 Возвращает FAssetData(GetCalibrator(), true)
```

<a id="sym-852675"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1102 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu()
```

AST · строки 1102–1147

```
1105 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1106 Вызывает MenuBuilder.BeginSection("CalibrationComponents", LOCTEXT("CalibrationComponents", "Calibration Point Components"))
1108 Если (AActor* CalibratorPtr = Calibrator.Get())
1110   Объявляет — TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationPointComponents;
1111   Вызывает CalibratorPtr->GetComponents(CalibrationPointComponents)
1113   Перебор — for (UCalibrationPointComponent* CalibratorComponent : CalibrationPointComponents)
1115     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ComponentLabel", "{0}"), FText::FromString(CalibratorComponent->GetName())), FText::Format(LOCTEXT("ComponentTooltip", "{0}"), FText::FromString(CalibratorComponent->GetName())), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, CalibratorComponent] { OnCalibrationComponentSelected(CalibratorComponent);}), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, CalibratorComponent] { return IsCalibrationComponentSelected(CalibratorComponent); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1129 Иначе
1131   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(NAME_None), FText::FromName(NAME_None), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked() ), NAME_None, EUserInterfaceActionType::None )
1144 Вызывает MenuBuilder.EndSection()
1146 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-852676"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu::__anon0e954bf80402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1120 · function

```
UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu::__anon0e954bf80402
```

Лямбда AST · строки 1120–1120

```
1120 Захват лямбды — [this, CalibratorComponent]
1120 Вызывает OnCalibrationComponentSelected(CalibratorComponent)
```

<a id="sym-852677"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu::__anon0e954bf80502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1122 · function

```
UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu::__anon0e954bf80502
```

Лямбда AST · строки 1122–1122

```
1122 Захват лямбды — [this, CalibratorComponent]
1122 Возвращает IsCalibrationComponentSelected(CalibratorComponent)
```

<a id="sym-852678"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1149 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget()
```

AST · строки 1149–1179

```
1151 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SComboButton) .OnGetMenuContent_Lambda([this]() { return BuildCalibrationComponentMenu(); }) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { if (ActiveCalibratorComponents.Num() > 1) { return LOCTEXT("MultipleCalibrationComponents", "Multiple Values"); } else if (ActiveCalibratorComponents.Num() == 1) { if (const UCalibrationPointComponent* CalibratorComponent = ActiveCalibratorComponents[0].Get()) { return FText::FromString(CalibratorComponent->GetName()); } } return LOCTEXT("NoCalibrationComponents", "None"); }) ] ]
```

<a id="sym-852679"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget::__anon0e954bf80602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1157 · function

```
UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget::__anon0e954bf80602()
```

Лямбда AST · строки 1157–1157

```
1157 Захват лямбды — [this]
1157 Возвращает BuildCalibrationComponentMenu()
```

<a id="sym-852680"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget::__anon0e954bf80702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1162 · function

```
UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget::__anon0e954bf80702()
```

Лямбда AST · строки 1162–1176

```
1162 Захват лямбды — [this]
1163 Если (ActiveCalibratorComponents.Num() > 1)
1165   Возвращает LOCTEXT("MultipleCalibrationComponents", "Multiple Values")
1167 Иначе
1167   Если (ActiveCalibratorComponents.Num() == 1)
1169     Если (const UCalibrationPointComponent* CalibratorComponent = ActiveCalibratorComponents[0].Get())
1171       Возвращает FText::FromString(CalibratorComponent->GetName())
1175 Возвращает LOCTEXT("NoCalibrationComponents", "None")
```

<a id="sym-852681"></a>

## UCameraNodalOffsetAlgoPoints::OnObjectsReplaced

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1181 · function

```
void UCameraNodalOffsetAlgoPoints::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 1181–1192

```
1183 Перебор — for (TWeakObjectPtr<const UCalibrationPointComponent>& OldComponentPtr : ActiveCalibratorComponents)
1185   Объявляет — constexpr bool bEvenIfPendingKill = true;
1186   Если (UObject* NewObject = OldToNewInstanceMap.FindRef(OldComponentPtr.Get(bEvenIfPendingKill)))
1189     Записывает в OldComponentPtr значение Cast<UCalibrationPointComponent>(NewObject)
```

<a id="sym-852682"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1194 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons()
```

AST · строки 1194–1284

```
1196 Объявляет — const float ButtonPadding = 3.0f;
1198 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() // Row manipulation .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Button to clear all rows .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { ClearCalibrationRows(); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() // Spacer [ SNew(SBox) .MinDesiredHeight(0.5 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) .MaxDesiredHeight(0.5 * FCameraCalibrationWidgetHelpers::DefaultRowHeight) ] + SVerticalBox::Slot() // Apply To Calibrator .AutoHeight() .Padding(0, ButtonPadding) [ SNew(SButton) .Text(LOCTEXT("ApplyToCalibrator", "Apply To Calibrator")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibrator", "Applying Nodal Offset to Calibrator")); ApplyNodalOffsetToCalibrator(); return FReply::Handled(); }) ] + SVerticalBox::Slot() // Apply To Camera Parent .AutoHeight() .Padding(0, ButtonPadding) [ SNew(SButton) .Text(LOCTEXT("ApplyToTrackingOrigin", "Apply To Camera Parent")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToTrackingOrigin", "Applying Nodal Offset to Tracking Origin")); ApplyNodalOffsetToTrackingOrigin(); return FReply::Handled(); }) ] + SVerticalBox::Slot() // Apply To Calibrator Parent .AutoHeight() .Padding(0, ButtonPadding) [ SNew(SButton) .Text(LOCTEXT("ApplyToCalibratorParent", "Apply To Calibrator Parent")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibratorParent", "Applying Nodal Offset to Calibrator Parent")); ApplyNodalOffsetToCalibratorParent(); return FReply::Handled(); }) ] + SVerticalBox::Slot() // Apply To Calibrator Component [ SNew(SButton) .Text(LOCTEXT("ApplyToCalibratorComponentParent", "Apply To Calibrator Component")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([&]() -> FReply { FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibratorComponents", "Applying Nodal Offset to Calibrator Components")); ApplyNodalOffsetToCalibratorComponents(); return FReply::Handled(); }) ]
```

<a id="sym-852683"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1213 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80802()
```

Лямбда AST · строки 1213–1216

```
1212 Захват лямбды — [&]
1214 Вызывает ClearCalibrationRows()
1215 Возвращает FReply::Handled()
```

<a id="sym-852684"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1234 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80902()
```

Лямбда AST · строки 1234–1238

```
1233 Захват лямбды — [&]
1235 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibrator", "Applying Nodal Offset to Calibrator"));
1236 Вызывает ApplyNodalOffsetToCalibrator()
1237 Возвращает FReply::Handled()
```

<a id="sym-852685"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1249 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80a02()
```

Лямбда AST · строки 1249–1253

```
1248 Захват лямбды — [&]
1250 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToTrackingOrigin", "Applying Nodal Offset to Tracking Origin"));
1251 Вызывает ApplyNodalOffsetToTrackingOrigin()
1252 Возвращает FReply::Handled()
```

<a id="sym-852686"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1264 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80b02()
```

Лямбда AST · строки 1264–1268

```
1263 Захват лямбды — [&]
1265 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibratorParent", "Applying Nodal Offset to Calibrator Parent"));
1266 Вызывает ApplyNodalOffsetToCalibratorParent()
1267 Возвращает FReply::Handled()
```

<a id="sym-852687"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80c02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1277 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons::__anon0e954bf80c02()
```

Лямбда AST · строки 1277–1281

```
1276 Захват лямбды — [&]
1278 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyNodalOffsetToCalibratorComponents", "Applying Nodal Offset to Calibrator Components"));
1279 Вызывает ApplyNodalOffsetToCalibratorComponents()
1280 Возвращает FReply::Handled()
```

<a id="sym-852688"></a>

## UCameraNodalOffsetAlgoPoints::OnCalibrationComponentSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1286 · function

```
void UCameraNodalOffsetAlgoPoints::OnCalibrationComponentSelected(const UCalibrationPointComponent * const SelectedComponent)
```

AST · строки 1286–1328

```
1288 Если (IsCalibrationComponentSelected(SelectedComponent))
1290   Вызывает ActiveCalibratorComponents.Remove(SelectedComponent)
1292 Иначе
1294   Вызывает ActiveCalibratorComponents.Add(SelectedComponent)
1297 Вызывает CurrentCalibratorPoints.Empty()
1298 Перебор — for (const TWeakObjectPtr<const UCalibrationPointComponent>& CalibrationPointPtr : ActiveCalibratorComponents)
1300   Если (const UCalibrationPointComponent* const CalibrationPoint = CalibrationPointPtr.Get())
1302     Объявляет — TArray<FString> PointNames;
1304     Вызывает CalibrationPoint->GetNamespacedPointNames(PointNames)
1306     Перебор — for (FString& PointName : PointNames)
1308       Вызывает CurrentCalibratorPoints.Add(MakeShared<FCalibratorPointData>(PointName))
1313 Если (!CalibratorPointsComboBox)
1315   Завершает вызов без значения
1318 Вызывает CalibratorPointsComboBox->RefreshOptions()
1320 Если (CurrentCalibratorPoints.Num())
1322   Вызывает CalibratorPointsComboBox->SetSelectedItem(CurrentCalibratorPoints[0])
1324 Иначе
1326   Вызывает CalibratorPointsComboBox->SetSelectedItem(nullptr)
```

<a id="sym-852689"></a>

## UCameraNodalOffsetAlgoPoints::IsCalibrationComponentSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1330 · function

```
bool UCameraNodalOffsetAlgoPoints::IsCalibrationComponentSelected(const UCalibrationPointComponent * const SelectedComponent) const
```

Возвращает результат ActiveCalibratorComponents.Contains с аргументами SelectedComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1333

```
1332 Возвращает ActiveCalibratorComponents.Contains(SelectedComponent)
```

<a id="sym-852690"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1335 · function

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibrator()
```

AST · строки 1335–1448

```
1337 Объявляет — using namespace CameraNodalOffsetAlgoPoints;
1341 Объявляет — FText ErrorMessage;
1342 Объявляет — const FText TitleError = LOCTEXT("CalibrationError", "CalibrationError");
1346 Если (!Calibrator.IsValid())
1348   Записывает в ErrorMessage значение LOCTEXT("MissingCalibrator", "Missing Calibrator")
1349   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1351   Возвращает false
1354 Если (!CalibrationRows.Num())
1356   Записывает в ErrorMessage значение LOCTEXT("NotEnoughSampleRows", "Not enough sample rows. Please add more and try again.")
1357   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1359   Возвращает false
1364 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
1366   Вызывает check(Row.IsValid())
1368   Если (Row->CameraData.CalibratorUniqueId != Calibrator->GetUniqueID())
1370     Записывает в ErrorMessage значение LOCTEXT("WrongCalibrator", "All rows must belong to the same calibrator")
1371     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1373     Возвращает false
1377 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = CalibrationRows[CalibrationRows.Num() - 1];
1378 Вызывает check(LastRow.IsValid())
1381 Если (CalibratorMovedInAnyRow(CalibrationRows))
1383   Записывает в ErrorMessage значение LOCTEXT("CalibratorMoved", "The calibrator moved during the calibration")
1384   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1386   Возвращает false
1390 Объявляет — TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> SamePoseRowGroups;
1391 Вызывает GroupRowsByCameraPose(SamePoseRowGroups, CalibrationRows)
1393 Если (!SamePoseRowGroups.Num())
1395   Записывает в ErrorMessage значение LOCTEXT("NotEnoughRows", "Not enough calibration rows. Please add more samples and try again.")
1396   Возвращает false
1399 Объявляет — TArray<FSinglePoseResult> SinglePoseResults;
1400 Вызывает SinglePoseResults.Reserve(SamePoseRowGroups.Num())
1403 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1405   Объявляет — FSinglePoseResult SinglePoseResult;
1407   Объявляет — const bool bSucceeded = CalcCalibratorPoseForSingleCamPose(*SamePoseRowGroup, SinglePoseResult.Transform, ErrorMessage);
1409   Если (!bSucceeded)
1411     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1413     Возвращает false
1416   Записывает в SinglePoseResult.NumSamples значение SamePoseRowGroup->Num()
1417   Вызывает SinglePoseResults.Add(SinglePoseResult)
1420 Если (!SinglePoseResults.Num())
1422   Записывает в ErrorMessage значение LOCTEXT("NoSinglePoseResults", "There were no valid single pose results. See Output Log for additional details.")
1424   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1426   Возвращает false
1429 Объявляет — FTransform DesiredCalibratorPose;
1431 Если (!AverageSinglePoseResults(SinglePoseResults, DesiredCalibratorPose))
1433   Записывает в ErrorMessage значение LOCTEXT("CouldNotAverageSinglePoseResults", "There was an error when averaging the single pose results")
1435   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1437   Возвращает false
1441 Вызывает Calibrator->Modify()
1442 Вызывает Calibrator->SetActorTransform(DesiredCalibratorPose)
1445 Вызывает ClearCalibrationRows()
1447 Возвращает true
```

<a id="sym-852691"></a>

## UCameraNodalOffsetAlgoPoints::CalcTrackingOriginPoseForSingleCamPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1450 · function

```
bool UCameraNodalOffsetAlgoPoints::CalcTrackingOriginPoseForSingleCamPose(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FTransform & OutTransform,FText & OutErrorMessage)
```

AST · строки 1450–1487

```
1459 Объявляет — FTransform DesiredCameraPose;
1462 Вызывает UndistortCalibrationRowPoints()
1464 Если (!CalculatedOptimalCameraComponentPose(DesiredCameraPose, Rows, OutErrorMessage))
1466   Возвращает false
1469 Вызывает check(Rows.Num())
1471 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = Rows[Rows.Num() - 1];
1472 Вызывает check(LastRow.IsValid())
1484 Записывает в OutTransform значение LastRow->CameraData.ParentPose * LastRow->CameraData.Pose.Inverse() * DesiredCameraPose
1486 Возвращает true
```

<a id="sym-852692"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToTrackingOrigin

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1490 · function

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToTrackingOrigin()
```

AST · строки 1490–1606

```
1492 Объявляет — using namespace CameraNodalOffsetAlgoPoints;
1498 Объявляет — const FCameraCalibrationStepsController* StepsController;
1499 Объявляет — const ULensFile* LensFile;
1501 Объявляет — const FText TitleError = LOCTEXT("CalibrationError", "CalibrationError");
1502 Объявляет — FText ErrorMessage;
1504 Если (!ensure(GetStepsControllerAndLensFile(&StepsController, &LensFile)))
1506   Записывает в ErrorMessage значение LOCTEXT("ToolNotFound", "Tool not found")
1507   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1509   Возвращает false
1512 Объявляет — const ACameraActor* Camera = StepsController->GetCamera();
1514 Если (!Camera)
1516   Записывает в ErrorMessage значение LOCTEXT("CameraNotFound", "Camera Not Found")
1517   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1519   Возвращает false
1524 Объявляет — AActor* ParentActor = Camera->GetAttachParentActor();
1526 Если (!ParentActor)
1528   Записывает в ErrorMessage значение LOCTEXT("CameraParentNotFound", "Camera Parent not found")
1529   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1531   Возвращает false
1534 Если (!CalibrationRows.Num())
1536   Записывает в ErrorMessage значение LOCTEXT("NotEnoughSamples", "Not Enough Samples")
1537   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1539   Возвращает false
1542 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = CalibrationRows[CalibrationRows.Num() - 1];
1543 Вызывает check(LastRow.IsValid())
1545 Если (LastRow->CameraData.ParentUniqueId != ParentActor->GetUniqueID())
1547   Записывает в ErrorMessage значение LOCTEXT("ParentChanged", "Parent changed")
1548   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1550   Возвращает false
1554 Объявляет — TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> SamePoseRowGroups;
1555 Вызывает GroupRowsByCameraPose(SamePoseRowGroups, CalibrationRows)
1557 Объявляет — TArray<FSinglePoseResult> SinglePoseResults;
1558 Вызывает SinglePoseResults.Reserve(SamePoseRowGroups.Num())
1561 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1563   Объявляет — FSinglePoseResult SinglePoseResult;
1565   Объявляет — const bool bSucceeded = CalcTrackingOriginPoseForSingleCamPose(*SamePoseRowGroup, SinglePoseResult.Transform, ErrorMessage);
1567   Если (!bSucceeded)
1569     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1571     Возвращает false
1574   Записывает в SinglePoseResult.NumSamples значение SamePoseRowGroup->Num()
1575   Вызывает SinglePoseResults.Add(SinglePoseResult)
1578 Если (!SinglePoseResults.Num())
1580   Записывает в ErrorMessage значение LOCTEXT("NoSinglePoseResults", "There were no valid single pose results. See Output Log for additional details.")
1582   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1584   Возвращает false
1587 Объявляет — FTransform DesiredParentPose;
1589 Если (!AverageSinglePoseResults(SinglePoseResults, DesiredParentPose))
1591   Записывает в ErrorMessage значение LOCTEXT("CouldNotAverageSinglePoseResults", "There was an error when averaging the single pose results")
1593   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1595   Возвращает false
1599 Вызывает ParentActor->Modify()
1600 Вызывает ParentActor->SetActorTransform(DesiredParentPose)
1603 Вызывает ClearCalibrationRows()
1605 Возвращает true
```

<a id="sym-852693"></a>

## UCameraNodalOffsetAlgoPoints::CalcCalibratorPoseForSingleCamPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1608 · function

```
bool UCameraNodalOffsetAlgoPoints::CalcCalibratorPoseForSingleCamPose(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FTransform & OutTransform,FText & OutErrorMessage)
```

AST · строки 1608–1639

```
1613 Объявляет — FTransform DesiredCameraPose;
1616 Вызывает UndistortCalibrationRowPoints()
1618 Если (!CalculatedOptimalCameraComponentPose(DesiredCameraPose, Rows, OutErrorMessage))
1620   Возвращает false
1623 Вызывает check(Rows.Num())
1625 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = Rows[Rows.Num() - 1];
1626 Вызывает check(LastRow.IsValid())
1636 Записывает в OutTransform значение LastRow->CameraData.CalibratorPose * DesiredCameraPose.Inverse() * LastRow->CameraData.Pose
1638 Возвращает true
```

<a id="sym-852694"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorParent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1641 · function

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorParent()
```

AST · строки 1641–1768

```
1643 Объявляет — using namespace CameraNodalOffsetAlgoPoints;
1647 Объявляет — FText ErrorMessage;
1648 Объявляет — const FText TitleError = LOCTEXT("CalibrationError", "CalibrationError");
1652 Если (!Calibrator.IsValid())
1654   Записывает в ErrorMessage значение LOCTEXT("MissingCalibrator", "Missing Calibrator")
1655   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1657   Возвращает false
1662 Объявляет — AActor* ParentActor = Calibrator->GetAttachParentActor();
1664 Если (!ParentActor)
1666   Записывает в ErrorMessage значение LOCTEXT("CalibratorParentNotFound", "Calibrator Parent not found")
1667   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1669   Возвращает false
1674 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
1676   Вызывает check(Row.IsValid())
1678   Если (Row->CameraData.CalibratorUniqueId != Calibrator->GetUniqueID())
1680     Записывает в ErrorMessage значение LOCTEXT("WrongCalibrator", "All rows must belong to the same calibrator")
1681     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1683     Возвращает false
1686   Если (Row->CameraData.CalibratorParentUniqueId != ParentActor->GetUniqueID())
1688     Записывает в ErrorMessage значение LOCTEXT("WrongCalibratorParent", "All rows must belong to the same calibrator parent")
1689     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1691     Возвращает false
1696 Если (CalibratorMovedInAnyRow(CalibrationRows))
1698   Записывает в ErrorMessage значение LOCTEXT("CalibratorMoved", "The calibrator moved during the calibration")
1699   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1701   Возвращает false
1705 Объявляет — TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> SamePoseRowGroups;
1706 Вызывает GroupRowsByCameraPose(SamePoseRowGroups, CalibrationRows)
1708 Если (!SamePoseRowGroups.Num())
1710   Записывает в ErrorMessage значение LOCTEXT("NotEnoughRows", "Not enough calibration rows. Please add more samples and try again.")
1711   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1713   Возвращает false
1716 Объявляет — TArray<FSinglePoseResult> SinglePoseResults;
1717 Вызывает SinglePoseResults.Reserve(SamePoseRowGroups.Num())
1720 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1722   Объявляет — FSinglePoseResult SinglePoseResult;
1724   Объявляет — const bool bSucceeded = CalcCalibratorPoseForSingleCamPose(*SamePoseRowGroup, SinglePoseResult.Transform, ErrorMessage);
1726   Если (!bSucceeded)
1728     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1730     Возвращает false
1733   Записывает в SinglePoseResult.NumSamples значение SamePoseRowGroup->Num()
1734   Вызывает SinglePoseResults.Add(SinglePoseResult)
1737 Если (!SinglePoseResults.Num())
1739   Записывает в ErrorMessage значение LOCTEXT("NoSinglePoseResults", "There were no valid single pose results. See Output Log for additional details.")
1741   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1743   Возвращает false
1746 Объявляет — FTransform DesiredCalibratorPose;
1748 Если (!AverageSinglePoseResults(SinglePoseResults, DesiredCalibratorPose))
1750   Записывает в ErrorMessage значение LOCTEXT("CouldNotAverageSinglePoseResults", "There was an error when averaging the single pose results")
1752   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1754   Возвращает false
1757 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = CalibrationRows[CalibrationRows.Num() - 1];
1758 Вызывает check(LastRow.IsValid())
1761 Вызывает ParentActor->Modify()
1762 Вызывает ParentActor->SetActorTransform(LastRow->CameraData.CalibratorParentPose * LastRow->CameraData.CalibratorPose.Inverse() * DesiredCalibratorPose)
1765 Вызывает ClearCalibrationRows()
1767 Возвращает true
```

<a id="sym-852695"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1770 · function

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorComponents()
```

AST · строки 1770–1924

```
1772 Объявляет — using namespace CameraNodalOffsetAlgoPoints;
1776 Объявляет — FText ErrorMessage;
1777 Объявляет — const FText TitleError = LOCTEXT("CalibrationError", "CalibrationError");
1781 Если (!Calibrator.IsValid())
1783   Записывает в ErrorMessage значение LOCTEXT("MissingCalibrator", "Missing Calibrator")
1784   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1787   Возвращает false
1790 Объявляет — TArray<uint32> ActiveComponentUniqueIDs;
1791 Вызывает ActiveComponentUniqueIDs.Reserve(ActiveCalibratorComponents.Num())
1793 Перебор — for (const TWeakObjectPtr<const UCalibrationPointComponent>& CalibratorComponentPtr : ActiveCalibratorComponents)
1795   Если (const UCalibrationPointComponent* const CalibratorComponent = CalibratorComponentPtr.Get())
1797     Если (USceneComponent* AttachComponent = CalibratorComponent->GetAttachParent())
1799       Вызывает ActiveComponentUniqueIDs.Add(AttachComponent->GetUniqueID())
1801     Иначе
1803       Записывает в ErrorMessage значение FText::Format(LOCTEXT("CalibratorSceneComponentNotFound", "{0} is not attached to another scene component.\n\nConsider \"Apply To Calibrator\" instead."), FText::FromString(CalibratorComponent->GetName()))
1804       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1806       Возвращает false
1813 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
1815   Вызывает check(Row.IsValid())
1817   Если (Row->CameraData.CalibratorUniqueId != Calibrator->GetUniqueID())
1819     Записывает в ErrorMessage значение LOCTEXT("WrongCalibrator", "All rows must belong to the same calibrator")
1820     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1822     Возвращает false
1825   Объявляет — TArray<uint32> CalibratorComponentUniqueIDs;
1826   Вызывает Row->CameraData.CalibratorComponentPoses.GetKeys(CalibratorComponentUniqueIDs)
1827   Вызывает CalibratorComponentUniqueIDs.Sort()
1828   Вызывает ActiveComponentUniqueIDs.Sort()
1830   Если (CalibratorComponentUniqueIDs != ActiveComponentUniqueIDs)
1832     Записывает в ErrorMessage значение LOCTEXT("CalibratorComponentsChanged", "The set of active calibrator components changed during the calibration")
1833     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1835     Возвращает false
1840 Если (CalibratorMovedInAnyRow(CalibrationRows))
1842   Записывает в ErrorMessage значение LOCTEXT("CalibratorMoved", "The calibrator moved during the calibration")
1843   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1845   Возвращает false
1849 Объявляет — TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> SamePoseRowGroups;
1850 Вызывает GroupRowsByCameraPose(SamePoseRowGroups, CalibrationRows)
1852 Если (!SamePoseRowGroups.Num())
1854   Записывает в ErrorMessage значение LOCTEXT("NotEnoughRows", "Not enough calibration rows. Please add more samples and try again.")
1855   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1857   Возвращает false
1860 Объявляет — TArray<FSinglePoseResult> SinglePoseResults;
1861 Вызывает SinglePoseResults.Reserve(SamePoseRowGroups.Num())
1864 Перебор — for (const auto& SamePoseRowGroup : SamePoseRowGroups)
1866   Объявляет — FSinglePoseResult SinglePoseResult;
1868   Объявляет — const bool bSucceeded = CalcCalibratorPoseForSingleCamPose(*SamePoseRowGroup, SinglePoseResult.Transform, ErrorMessage);
1870   Если (!bSucceeded)
1872     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1874     Возвращает false
1877   Записывает в SinglePoseResult.NumSamples значение SamePoseRowGroup->Num()
1878   Вызывает SinglePoseResults.Add(SinglePoseResult)
1881 Если (!SinglePoseResults.Num())
1883   Записывает в ErrorMessage значение LOCTEXT("NoSinglePoseResults", "There were no valid single pose results. See Output Log for additional details.")
1885   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1887   Возвращает false
1890 Объявляет — FTransform DesiredCalibratorPose;
1892 Если (!AverageSinglePoseResults(SinglePoseResults, DesiredCalibratorPose))
1894   Записывает в ErrorMessage значение LOCTEXT("CouldNotAverageSinglePoseResults", "There was an error when averaging the single pose results")
1896   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, TitleError)
1898   Возвращает false
1901 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& LastRow = CalibrationRows[CalibrationRows.Num() - 1];
1902 Вызывает check(LastRow.IsValid())
1905 Перебор — for (const TWeakObjectPtr<const UCalibrationPointComponent>& CalibratorComponentPtr : ActiveCalibratorComponents)
1907   Если (const UCalibrationPointComponent* const CalibratorComponent = CalibratorComponentPtr.Get())
1909     Если (USceneComponent* AttachComponent = CalibratorComponent->GetAttachParent())
1911       Если (LastRow->CameraData.CalibratorComponentPoses.Contains(AttachComponent->GetUniqueID()))
1913         Вызывает AttachComponent->Modify()
1914         Вызывает AttachComponent->SetWorldTransform(LastRow->CameraData.CalibratorComponentPoses[AttachComponent->GetUniqueID()] * LastRow->CameraData.CalibratorPose.Inverse()* DesiredCalibratorPose)
1921 Вызывает ClearCalibrationRows()
1923 Возвращает true
```

<a id="sym-852696"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1926 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox()
```

AST · строки 1926–1952

```
1928 Записывает в CalibratorPointsComboBox значение SNew(SComboBox<TSharedPtr<FCalibratorPointData>>) .OptionsSource(&CurrentCalibratorPoints) .OnGenerateWidget_Lambda([&](TSharedPtr<FCalibratorPointData> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock).Text(FText::FromString(*InOption->Name)); }) .InitiallySelectedItem(nullptr) [ SNew(STextBlock) .Text_Lambda([&]() -> FText { if (CalibratorPointsComboBox.IsValid() && CalibratorPointsComboBox->GetSelectedItem().IsValid()) { return FText::FromString(CalibratorPointsComboBox->GetSelectedItem()->Name); } return LOCTEXT("InvalidComboOption", "None"); }) ]
1949 Вызывает SetCalibrator(GetCalibrator())
1951 Возвращает CalibratorPointsComboBox.ToSharedRef()
```

<a id="sym-852697"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox::__anon0e954bf80d02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1931 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox::__anon0e954bf80d02(TSharedPtr<FCalibratorPointData> InOption)
```

Лямбда AST · строки 1931–1933

```
1930 Захват лямбды — [&]
1932 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption->Name))
```

<a id="sym-852698"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox::__anon0e954bf80e02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1938 · function

```
FText UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox::__anon0e954bf80e02()
```

Лямбда AST · строки 1938–1945

```
1937 Захват лямбды — [&]
1939 Если (CalibratorPointsComboBox.IsValid() && CalibratorPointsComboBox->GetSelectedItem().IsValid())
1941   Возвращает FText::FromString(CalibratorPointsComboBox->GetSelectedItem()->Name)
1944 Возвращает LOCTEXT("InvalidComboOption", "None")
```

<a id="sym-852699"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1954 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable()
```

AST · строки 1954–2022

```
1956 Записывает в CalibrationListView значение SNew(SListView<TSharedPtr<FNodalOffsetPointsRowData>>) .ListItemsSource(&CalibrationRows) .OnGenerateRow_Lambda([&](TSharedPtr<FNodalOffsetPointsRowData> InItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator, OwnerTable).CalibrationRowData(InItem); }) .SelectionMode(ESelectionMode::Multi) .OnKeyDownHandler_Lambda([&](const FGeometry& Geometry, const FKeyEvent& KeyEvent) -> FReply { if (!CalibrationListView.IsValid()) { return FReply::Unhandled(); } if (KeyEvent.GetKey() == EKeys::Delete) { // Delete selected items const TArray<TSharedPtr<FNodalOffsetPointsRowData>> SelectedItems = CalibrationListView->GetSelectedItems(); for (const TSharedPtr<FNodalOffsetPointsRowData>& SelectedItem : SelectedItems) { CalibrationRows.Remove(SelectedItem); // Delete the previously exported .json file for the row that is being deleted if (UNodalOffsetTool* Tool = NodalOffsetTool.Get()) { Tool->DeleteExportedRow(SelectedItem->Index); } } CalibrationListView->RequestListRefresh(); return FReply::Handled(); } else if (KeyEvent.GetModifierKeys().IsControlDown() && (KeyEvent.GetKey() == EKeys::A)) { // Select all items CalibrationListView->SetItemSelection(CalibrationRows, true); return FReply::Handled(); } else if (KeyEvent.GetKey() == EKeys::Escape) { // Deselect all items CalibrationListView->ClearSelection(); return FReply::Handled(); } return FReply::Unhandled(); }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("Name", "Name")) + SHeaderRow::Column("Point2D") .DefaultLabel(LOCTEXT("Point2D", "Point2D")) + SHeaderRow::Column("Point3D") .DefaultLabel(LOCTEXT("Point3D", "Point3D")) )
2021 Возвращает CalibrationListView.ToSharedRef()
```

<a id="sym-852700"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable::__anon0e954bf80f02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1959 · function

```
TSharedRef<ITableRow> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable::__anon0e954bf80f02(TSharedPtr<FNodalOffsetPointsRowData> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1959–1961

```
1958 Захват лямбды — [&]
1960 Возвращает SNew(CameraNodalOffsetAlgoPoints::SCalibrationRowGenerator, OwnerTable).CalibrationRowData(InItem)
```

<a id="sym-852701"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable::__anon0e954bf81002

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 1964 · function

```
FReply UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable::__anon0e954bf81002(const FGeometry& Geometry, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 1964–2006

```
1963 Захват лямбды — [&]
1965 Если (!CalibrationListView.IsValid())
1967   Возвращает FReply::Unhandled()
1970 Если (KeyEvent.GetKey() == EKeys::Delete)
1974   Объявляет — const TArray<TSharedPtr<FNodalOffsetPointsRowData>> SelectedItems = CalibrationListView->GetSelectedItems();
1976   Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& SelectedItem : SelectedItems)
1978     Вызывает CalibrationRows.Remove(SelectedItem)
1981     Если (UNodalOffsetTool* Tool = NodalOffsetTool.Get())
1983       Вызывает Tool->DeleteExportedRow(SelectedItem->Index)
1987   Вызывает CalibrationListView->RequestListRefresh()
1988   Возвращает FReply::Handled()
1990 Иначе
1990   Если (KeyEvent.GetModifierKeys().IsControlDown() && (KeyEvent.GetKey() == EKeys::A))
1994     Вызывает CalibrationListView->SetItemSelection(CalibrationRows, true)
1995     Возвращает FReply::Handled()
1997   Иначе
1997     Если (KeyEvent.GetKey() == EKeys::Escape)
2001       Вызывает CalibrationListView->ClearSelection()
2002       Возвращает FReply::Handled()
2005 Возвращает FReply::Unhandled()
```

<a id="sym-852702"></a>

## UCameraNodalOffsetAlgoPoints::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2024 · function

```
AActor * UCameraNodalOffsetAlgoPoints::FindFirstCalibrator() const
```

AST · строки 2024–2054

```
2028 Если (!NodalOffsetTool.IsValid())
2030   Возвращает nullptr
2033 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
2035 Если (!StepsController)
2037   Возвращает nullptr
2040 Объявляет — const UWorld* World = StepsController->GetWorld();
2041 Объявляет — const EObjectFlags ExcludeFlags = RF_ClassDefaultObject;
2043 Цикл — for (TObjectIterator<UCalibrationPointComponent> It(ExcludeFlags, true, EInternalObjectFlags::Garbage); It; ++It)
2045   Объявляет — AActor* Actor = It->GetOwner();
2047   Если (Actor && (Actor->GetWorld() == World))
2049     Возвращает Actor
2053 Возвращает nullptr
```

<a id="sym-852703"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorPointCacheFromName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2056 · function

```
bool UCameraNodalOffsetAlgoPoints::CalibratorPointCacheFromName(const FString & Name,FNodalOffsetPointsCalibratorPointData & CalibratorPointCache) const
```

AST · строки 2056–2079

```
2058 Записывает в CalibratorPointCache.bIsValid значение false
2060 Если (!Calibrator.IsValid())
2062   Возвращает false
2065 Перебор — for (const TWeakObjectPtr<const UCalibrationPointComponent>& CalibrationPointPtr : ActiveCalibratorComponents)
2067   Если (const UCalibrationPointComponent* const CalibrationPoint = CalibrationPointPtr.Get())
2069     Если (CalibrationPoint->GetWorldLocation(Name, CalibratorPointCache.Location))
2071       Записывает в CalibratorPointCache.bIsValid значение true
2072       Записывает в CalibratorPointCache.Name значение Name
2073       Возвращает true
2078 Возвращает false
```

<a id="sym-852704"></a>

## UCameraNodalOffsetAlgoPoints::SetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2081 · function

```
void UCameraNodalOffsetAlgoPoints::SetCalibrator(AActor * InCalibrator)
```

AST · строки 2081–2134

```
2083 Записывает в Calibrator значение InCalibrator
2087 Вызывает CurrentCalibratorPoints.Empty()
2089 Если (!Calibrator.IsValid())
2091   Завершает вызов без значения
2094 Объявляет — TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationPoints;
2095 Вызывает Calibrator->GetComponents(CalibrationPoints)
2097 Вызывает ActiveCalibratorComponents.Empty()
2099 Перебор — for (const UCalibrationPointComponent* CalibrationPoint : CalibrationPoints)
2101   Объявляет — TArray<FString> PointNames;
2103   Вызывает CalibrationPoint->GetNamespacedPointNames(PointNames)
2105   Перебор — for (FString& PointName : PointNames)
2107     Вызывает CurrentCalibratorPoints.Add(MakeShared<FCalibratorPointData>(PointName))
2111   Если (CalibrationPoint->GetAttachParent())
2113     Вызывает ActiveCalibratorComponents.Add(CalibrationPoint)
2119 Если (!CalibratorPointsComboBox)
2121   Завершает вызов без значения
2124 Вызывает CalibratorPointsComboBox->RefreshOptions()
2126 Если (CurrentCalibratorPoints.Num())
2128   Вызывает CalibratorPointsComboBox->SetSelectedItem(CurrentCalibratorPoints[0])
2130 Иначе
2132   Вызывает CalibratorPointsComboBox->SetSelectedItem(nullptr)
```

<a id="sym-852705"></a>

## UCameraNodalOffsetAlgoPoints::GetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2136 · function

```
AActor * UCameraNodalOffsetAlgoPoints::GetCalibrator() const
```

Возвращает результат Calibrator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2136–2139

```
2138 Возвращает Calibrator.Get()
```

<a id="sym-852706"></a>

## UCameraNodalOffsetAlgoPoints::OnSavedNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2141 · function

```
void UCameraNodalOffsetAlgoPoints::OnSavedNodalOffset()
```

Передаёт управление ClearCalibrationRows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2141–2145

```
2144 Вызывает ClearCalibrationRows()
```

<a id="sym-852707"></a>

## UCameraNodalOffsetAlgoPoints::ClearCalibrationRows

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2147 · function

```
void UCameraNodalOffsetAlgoPoints::ClearCalibrationRows()
```

AST · строки 2147–2161

```
2149 Вызывает CalibrationRows.Empty()
2151 Если (CalibrationListView.IsValid())
2153   Вызывает CalibrationListView->RequestListRefresh()
2157 Если (UNodalOffsetTool* Tool = NodalOffsetTool.Get())
2159   Вызывает Tool->EndCalibrationSession()
```

<a id="sym-852708"></a>

## UCameraNodalOffsetAlgoPoints::UndistortCalibrationRowPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2163 · function

```
void UCameraNodalOffsetAlgoPoints::UndistortCalibrationRowPoints()
```

AST · строки 2163–2215

```
2165 Если (CalibrationRows.Num() == 0)
2167   Завершает вызов без значения
2171 Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& FirstRow = CalibrationRows[0];
2172 Если (FirstRow->bUndistortedIsValid)
2174   Завершает вызов без значения
2177 Если (!NodalOffsetTool.IsValid())
2179   Завершает вызов без значения
2182 Объявляет — const FCameraCalibrationStepsController* StepsController = NodalOffsetTool->GetCameraCalibrationStepsController();
2184 Если (!StepsController)
2186   Завершает вызов без значения
2189 Объявляет — const ULensDistortionModelHandlerBase* DistortionHandler = StepsController->GetDistortionHandler();
2190 Если (!DistortionHandler)
2192   Завершает вызов без значения
2195 Объявляет — const int32 NumPoints = CalibrationRows.Num();
2197 Объявляет — TArray<FVector2f> ImagePoints;
2198 Вызывает ImagePoints.Reserve(NumPoints)
2200 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : CalibrationRows)
2202   Вызывает ImagePoints.Add(Row->Point2D)
2205 Объявляет — TArray<FVector2f> UndistortedPoints;
2206 Вызывает UndistortedPoints.AddZeroed(ImagePoints.Num())
2207 Вызывает DistortionRenderingUtils::UndistortImagePoints(DistortionHandler->GetDistortionDisplacementMap(), ImagePoints, UndistortedPoints)
2209 Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
2211   Объявляет — const TSharedPtr<FNodalOffsetPointsRowData>& Row = CalibrationRows[Index];
2212   Записывает в Row->UndistortedPoint2D значение UndistortedPoints[Index]
2213   Записывает в Row->bUndistortedIsValid значение true
```

<a id="sym-852709"></a>

## UCameraNodalOffsetAlgoPoints::GetStepsControllerAndLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2217 · function

```
bool UCameraNodalOffsetAlgoPoints::GetStepsControllerAndLensFile(const FCameraCalibrationStepsController ** OutStepsController,const ULensFile ** OutLensFile) const
```

AST · строки 2217–2252

```
2221 Если (!NodalOffsetTool.IsValid())
2223   Возвращает false
2226 Если (OutStepsController)
2228   Записывает в *OutStepsController значение NodalOffsetTool->GetCameraCalibrationStepsController()
2230   Если (!*OutStepsController)
2232     Возвращает false
2236 Если (OutLensFile)
2238   Если (!OutStepsController)
2240     Возвращает false
2243   Записывает в *OutLensFile значение (*OutStepsController)->GetLensFile()
2245   Если (!*OutLensFile)
2247     Возвращает false
2251 Возвращает true
```

<a id="sym-852710"></a>

## UCameraNodalOffsetAlgoPoints::GroupRowsByCameraPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2254 · function

```
void UCameraNodalOffsetAlgoPoints::GroupRowsByCameraPose(TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & OutSamePoseRowGroups,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows) const
```

AST · строки 2254–2282

```
2258 Перебор — for (const TSharedPtr<FNodalOffsetPointsRowData>& Row : Rows)
2260   Вызывает check(Row.IsValid())
2263   Объявляет — TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>> ClosestGroup;
2265   Перебор — for (const auto& SamePoseRowGroup : OutSamePoseRowGroups)
2267     Если (FCameraCalibrationUtils::IsNearlyEqual(Row->CameraData.Pose, (*SamePoseRowGroup)[0]->CameraData.Pose))
2269       Записывает в ClosestGroup значение SamePoseRowGroup
2270       Выходит из ближайшего цикла или switch — break;
2274   Если (!ClosestGroup.IsValid())
2276     Записывает в ClosestGroup значение MakeShared<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>()
2277     Вызывает OutSamePoseRowGroups.Add(ClosestGroup)
2280   Вызывает ClosestGroup->Add(Row)
```

<a id="sym-852711"></a>

## UCameraNodalOffsetAlgoPoints::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2284 · function

```
void UCameraNodalOffsetAlgoPoints::ExportSessionData()
```

AST · строки 2284–2298

```
2286 Объявляет — using namespace UE::CameraCalibration::Private;
2288 Если (UNodalOffsetTool* Tool = NodalOffsetTool.Get())
2291   Объявляет — TSharedPtr<FJsonObject> JsonSessionData = MakeShared<FJsonObject>();
2293   Вызывает JsonSessionData->SetNumberField(NodalOffsetPointsExportFields::Version, DATASET_VERSION)
2296   Вызывает Tool->ExportSessionData(JsonSessionData.ToSharedRef())
```

<a id="sym-852712"></a>

## UCameraNodalOffsetAlgoPoints::ExportRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2300 · function

```
void UCameraNodalOffsetAlgoPoints::ExportRow(TSharedPtr<FNodalOffsetPointsRowData> Row)
```

AST · строки 2300–2310

```
2302 Если (UNodalOffsetTool* Tool = NodalOffsetTool.Get())
2304   Если (const TSharedPtr<FJsonObject>& RowObject = FJsonObjectConverter::UStructToJsonObject<FNodalOffsetPointsRowData>(Row.ToSharedRef().Get()))
2307     Вызывает Tool->ExportCalibrationRow(Row->Index, RowObject.ToSharedRef())
```

<a id="sym-852713"></a>

## UCameraNodalOffsetAlgoPoints::HasCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2312 · function

```
bool UCameraNodalOffsetAlgoPoints::HasCalibrationData() const
```

AST · строки 2312–2315

```
2314 Возвращает (CalibrationRows.Num() > 0)
```

<a id="sym-852714"></a>

## UCameraNodalOffsetAlgoPoints::PreImportCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2317 · function

```
void UCameraNodalOffsetAlgoPoints::PreImportCalibrationData()
```

Передаёт управление CalibrationRows.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2317–2321

```
2320 Вызывает CalibrationRows.Empty()
```

<a id="sym-852715"></a>

## UCameraNodalOffsetAlgoPoints::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2323 · function

```
int32 UCameraNodalOffsetAlgoPoints::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage)
```

AST · строки 2323–2385

```
2325 Объявляет — UNodalOffsetTool* Tool = NodalOffsetTool.Get();
2326 Если (Tool == nullptr)
2328   Возвращает -1
2331 Объявляет — const FCameraCalibrationStepsController* StepsController = Tool->GetCameraCalibrationStepsController();
2332 Если (StepsController == nullptr)
2334   Возвращает -1
2338 Объявляет — TSharedPtr<FNodalOffsetPointsRowData> NewRow = MakeShared<FNodalOffsetPointsRowData>();
2342 Объявляет — constexpr int64 CheckFlags = 0;
2343 Объявляет — constexpr int64 SkipFlags = 0;
2344 Объявляет — constexpr bool bStrictMode = true;
2345 Если (FJsonObjectConverter::JsonObjectToUStruct<FNodalOffsetPointsRowData>(CalibrationRowObject, NewRow.Get(), CheckFlags, SkipFlags, bStrictMode))
2347   Вызывает CalibrationRows.Add(NewRow)
2350   Если (const ACameraActor* Camera = StepsController->GetCamera())
2352     Записывает в NewRow->CameraData.UniqueId значение Camera->GetUniqueID()
2356   Если (const ACameraActor* Camera = StepsController->GetCamera())
2358     Если (const AActor* CameraParentActor = Camera->GetAttachParentActor())
2360       Записывает в NewRow->CameraData.ParentUniqueId значение CameraParentActor->GetUniqueID()
2365   Если (AActor* CalibratorActor = Calibrator.Get())
2367     Записывает в NewRow->CameraData.CalibratorUniqueId значение Calibrator->GetUniqueID()
2371   Если (AActor* CalibratorActor = Calibrator.Get())
2373     Если (const AActor* CalibratorParentActor = Calibrator->GetAttachParentActor())
2375       Записывает в NewRow->CameraData.CalibratorParentUniqueId значение CalibratorParentActor->GetUniqueID()
2379 Иначе
2381   Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "NodalOffsetPoints algo failed to import calibration row because at least one field could not be deserialized from the json file.")
2384 Возвращает NewRow->Index
```

<a id="sym-852716"></a>

## UCameraNodalOffsetAlgoPoints::PostImportCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2387 · function

```
void UCameraNodalOffsetAlgoPoints::PostImportCalibrationData()
```

AST · строки 2387–2397

```
2390 Вызывает CalibrationRows.Sort([](const TSharedPtr<FNodalOffsetPointsRowData>& LHS, const TSharedPtr<FNodalOffsetPointsRowData>& RHS) { return LHS->Index < RHS->Index; })
2393 Если (CalibrationListView.IsValid())
2395   Вызывает CalibrationListView->RequestListRefresh()
```

<a id="sym-852717"></a>

## UCameraNodalOffsetAlgoPoints::PostImportCalibrationData::__anon0e954bf81102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2390 · function

```
UCameraNodalOffsetAlgoPoints::PostImportCalibrationData::__anon0e954bf81102(const TSharedPtr<FNodalOffsetPointsRowData>& LHS, const TSharedPtr<FNodalOffsetPointsRowData>& RHS)
```

Лямбда AST · строки 2390–2390

```
2390 Захват лямбды — []
2390 Возвращает LHS->Index < RHS->Index
```

<a id="sym-852718"></a>

## UCameraNodalOffsetAlgoPoints::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.cpp, строка 2399 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildHelpWidget()
```

AST · строки 2399–2443

```
2401 Возвращает SNew(STextBlock) .Text(LOCTEXT("NodalOffsetAlgoPointsHelp", "This nodal offset algorithm will estimate the camera pose by minimizing the reprojection\n" "error of a set of 3d points.\n\n" "The 3d points are taken from the calibrator object, which you need to select using the\n" "provided picker. All that is required is that the object contains one or more 'Calibration\n'" "Point Components'. These 3d calibration points will appear in the provided drop-down.\n\n" "To build the table that correlates these 3d points with where they are in the media plate,\n" "simply click on the viewport, as accurately as possible, where their physical counterpart\n" "appears. You can right-click the viewport to pause it if it helps in accuracy.\n\n" "Once the table is built, the algorithm will calculate where the camera must be so that\n" "the projection of these 3d points onto the camera plane are as close as possible to their\n" "actual 2d location that specified by clicking on the viewport.\n\n" "This camera pose information can then be used in the following ways:\n\n" "- To calculate the offset between where it currently is and where it should be. This offset\n" "  will be added to the lens file when 'Add To Nodal Offset Calibration' is clicked, and will\n" "  ultimately be applied to the tracking data so that the camera's position in the CG scene\n" "  is accurate. This requires that the position of the calibrator is accurate with respect to\n" "  the camera tracking system.\n\n" "- To place the calibrator actor, and any actors parented to it, in such a way that it coincides\n" "  with its physical counterpart as seen by both the live action camera and the virtual camera.\n" "  In this case, it is not required that the calibrator is tracked, and its pose will be\n" "  altered directly. In this case, the lens file is not modified, and requires that the camera\n" "  nodal offset (i.e. no parallax point) is already calibrated.\n\n" "- The same as above, but by offsetting the calibrator's parent. In this case, it is implied\n" "  that we are adjusting the calibrator's tracking system origin.\n\n" "- Similarly as above, but by offsetting the camera's parent. The camera lens file is not\n" "  changed, and it is implied that we are calibrating the camera tracking system origin.\n\n" "Notes:\n\n" " - This calibration step relies on the camera having a lens distortion calibration.\n" " - It requires the camera to not move much from the moment you capture the first\n" "   point until you capture the last one.\n" ))
```

<a id="sym-852719"></a>

## UCameraNodalOffsetAlgoPoints::Initialize

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 159 · prototype

```
void UCameraNodalOffsetAlgoPoints::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

[Разбор связанной реализации](symbols-0853.md#sym-852657)

Комментарий исходника

```
~ Begin CalibPointsNodalOffsetAlgo
```

<a id="sym-852720"></a>

## UCameraNodalOffsetAlgoPoints::Shutdown

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 160 · prototype

```
void UCameraNodalOffsetAlgoPoints::Shutdown()
```

[Разбор связанной реализации](symbols-0853.md#sym-852658)

<a id="sym-852721"></a>

## UCameraNodalOffsetAlgoPoints::Tick

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 161 · prototype

```
void UCameraNodalOffsetAlgoPoints::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0853.md#sym-852659)

<a id="sym-852722"></a>

## UCameraNodalOffsetAlgoPoints::OnViewportClicked

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 162 · prototype

```
bool UCameraNodalOffsetAlgoPoints::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852660)

<a id="sym-852723"></a>

## UCameraNodalOffsetAlgoPoints::BuildUI

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 163 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildUI()
```

[Разбор связанной реализации](symbols-0853.md#sym-852663)

<a id="sym-852724"></a>

## UCameraNodalOffsetAlgoPoints::GetNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 164 · prototype

```
bool UCameraNodalOffsetAlgoPoints::GetNodalOffset(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852670)

<a id="sym-852725"></a>

## UCameraNodalOffsetAlgoPoints::FriendlyName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 165 · function

```
FName UCameraNodalOffsetAlgoPoints::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Nodal Offset Points Method". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает TEXT("Nodal Offset Points Method")
```

<a id="sym-852726"></a>

## UCameraNodalOffsetAlgoPoints::ShortName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 166 · function

```
FName UCameraNodalOffsetAlgoPoints::ShortName() const
```

Возвращает результат TEXT с аргументами "Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает TEXT("Points")
```

<a id="sym-852727"></a>

## UCameraNodalOffsetAlgoPoints::OnSavedNodalOffset

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 167 · prototype

```
void UCameraNodalOffsetAlgoPoints::OnSavedNodalOffset()
```

[Разбор связанной реализации](symbols-0853.md#sym-852706)

<a id="sym-852728"></a>

## UCameraNodalOffsetAlgoPoints::HasCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 168 · prototype

```
bool UCameraNodalOffsetAlgoPoints::HasCalibrationData() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852713)

<a id="sym-852729"></a>

## UCameraNodalOffsetAlgoPoints::PreImportCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 169 · prototype

```
void UCameraNodalOffsetAlgoPoints::PreImportCalibrationData()
```

[Разбор связанной реализации](symbols-0853.md#sym-852714)

<a id="sym-852730"></a>

## UCameraNodalOffsetAlgoPoints::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 170 · prototype

```
int32 UCameraNodalOffsetAlgoPoints::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852715)

<a id="sym-852731"></a>

## UCameraNodalOffsetAlgoPoints::PostImportCalibrationData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 171 · prototype

```
void UCameraNodalOffsetAlgoPoints::PostImportCalibrationData()
```

[Разбор связанной реализации](symbols-0853.md#sym-852716)

<a id="sym-852732"></a>

## UCameraNodalOffsetAlgoPoints::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 172 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildHelpWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852718)

<a id="sym-852733"></a>

## UCameraNodalOffsetAlgoPoints::FCalibratorPointData::FCalibratorPointData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 183 · function

```
UCameraNodalOffsetAlgoPoints::FCalibratorPointData::FCalibratorPointData(FString & InName)
```

AST · строки 183–185

```
184 Инициализирует — : Name(InName)
185 Пустое тело функции.
```

<a id="sym-852734"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 228 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationDevicePickerWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852671)

Комментарий исходника

```
Builds the UI of the calibration device picker
```

<a id="sym-852735"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 231 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentPickerWidget()
```

[Разбор связанной реализации](symbols-0853.md#sym-852678)

Комментарий исходника

```
Builds the UI of the calibration component picker
```

<a id="sym-852736"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 234 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsTable()
```

[Разбор связанной реализации](symbols-0853.md#sym-852699)

Комментарий исходника

```
Builds the UI of the calibration points table
```

<a id="sym-852737"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 237 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationPointsComboBox()
```

[Разбор связанной реализации](symbols-0853.md#sym-852696)

Комментарий исходника

```
Buils the UI for selecting the current calibrator point
```

<a id="sym-852738"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 240 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationActionButtons()
```

[Разбор связанной реализации](symbols-0853.md#sym-852682)

Комментарий исходника

```
Builds the UI for the action buttons (RemoveLast, ClearAll)
```

<a id="sym-852739"></a>

## UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 243 · prototype

```
TSharedRef<SWidget> UCameraNodalOffsetAlgoPoints::BuildCalibrationComponentMenu()
```

[Разбор связанной реализации](symbols-0853.md#sym-852675)

Комментарий исходника

```
Builds the UI of the calibration component picker
```

<a id="sym-852740"></a>

## UCameraNodalOffsetAlgoPoints::FindFirstCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 248 · prototype

```
AActor * UCameraNodalOffsetAlgoPoints::FindFirstCalibrator() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852702)

Комментарий исходника

```
Returns the first calibrator object in the scene that it can find
```

<a id="sym-852741"></a>

## UCameraNodalOffsetAlgoPoints::SetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 251 · prototype

```
void UCameraNodalOffsetAlgoPoints::SetCalibrator(AActor * InCalibrator)
```

[Разбор связанной реализации](symbols-0853.md#sym-852704)

Комментарий исходника

```
Sets the calibrator object to be used. Updates the selection picker.
```

<a id="sym-852742"></a>

## UCameraNodalOffsetAlgoPoints::GetCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 254 · prototype

```
AActor * UCameraNodalOffsetAlgoPoints::GetCalibrator() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852705)

Комментарий исходника

```
Returns the currently selected calibrator object.
```

<a id="sym-852743"></a>

## UCameraNodalOffsetAlgoPoints::ClearCalibrationRows

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 257 · prototype

```
void UCameraNodalOffsetAlgoPoints::ClearCalibrationRows()
```

[Разбор связанной реализации](symbols-0853.md#sym-852707)

Комментарий исходника

```
Clears the list of calibration sample rows
```

<a id="sym-852744"></a>

## UCameraNodalOffsetAlgoPoints::UndistortCalibrationRowPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 260 · prototype

```
void UCameraNodalOffsetAlgoPoints::UndistortCalibrationRowPoints()
```

[Разбор связанной реализации](symbols-0853.md#sym-852708)

Комментарий исходника

```
Undistort the 2D points in each calibration row using the current distortion displacement map
```

<a id="sym-852745"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorPointCacheFromName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 270 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalibratorPointCacheFromName(const FString & Name,FNodalOffsetPointsCalibratorPointData & CalibratorPointCache) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852703)

Комментарий исходника

```
Retrieves by name the calibration point data of the currently selected calibrator.

@param Name The name of the point (namespaced if it is a subpoint).
@param CalibratorPointCache This data structure will be populated with the information found.

@return True if successful.
```

<a id="sym-852746"></a>

## UCameraNodalOffsetAlgoPoints::GetCurrentCalibratorPointLocation

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 273 · prototype

```
bool UCameraNodalOffsetAlgoPoints::GetCurrentCalibratorPointLocation(FVector & OutLocation)
```

[Разбор связанной реализации](symbols-0853.md#sym-852662)

Комментарий исходника

```
Returns the world 3d location of the currently selected calibrator
```

<a id="sym-852747"></a>

## UCameraNodalOffsetAlgoPoints::AdvanceCalibratorPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 276 · prototype

```
bool UCameraNodalOffsetAlgoPoints::AdvanceCalibratorPoint()
```

[Разбор связанной реализации](symbols-0853.md#sym-852661)

Комментарий исходника

```
Selects the next available UCalibrationPointComponent of the currently selected calibrator object. Returns true when it wraps around
```

<a id="sym-852748"></a>

## UCameraNodalOffsetAlgoPoints::OnCalibrationComponentSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 279 · prototype

```
void UCameraNodalOffsetAlgoPoints::OnCalibrationComponentSelected(const UCalibrationPointComponent * const SelectedComponent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852688)

Комментарий исходника

```
Add or remove the selected component from the set of active components and refresh the calibrator point combobox
```

<a id="sym-852749"></a>

## UCameraNodalOffsetAlgoPoints::IsCalibrationComponentSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 282 · prototype

```
bool UCameraNodalOffsetAlgoPoints::IsCalibrationComponentSelected(const UCalibrationPointComponent * const SelectedComponent) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852689)

Комментарий исходника

```
Returns true if the input component is in the set of active calibration components
```

<a id="sym-852750"></a>

## UCameraNodalOffsetAlgoPoints::OnObjectsReplaced

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 285 · prototype

```
void UCameraNodalOffsetAlgoPoints::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0853.md#sym-852681)

Комментарий исходника

```
Update any calibration components in the set of active components if they were replaced by an in-editor event
```

<a id="sym-852751"></a>

## UCameraNodalOffsetAlgoPoints::ValidateNewRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 288 · prototype

```
bool UCameraNodalOffsetAlgoPoints::ValidateNewRow(TSharedPtr<FNodalOffsetPointsRowData> & Row,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852664)

Комментарий исходника

```
Validates a new calibration point to determine if it should be added as a new sample row
```

<a id="sym-852752"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 291 · prototype

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibrator()
```

[Разбор связанной реализации](symbols-0853.md#sym-852690)

Комментарий исходника

```
Applies the nodal offset to the calibrator
```

<a id="sym-852753"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToTrackingOrigin

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 294 · prototype

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToTrackingOrigin()
```

[Разбор связанной реализации](symbols-0853.md#sym-852692)

Комментарий исходника

```
Applies the nodal offset to the tracker origin (normally the camera parent)
```

<a id="sym-852754"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorParent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 297 · prototype

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorParent()
```

[Разбор связанной реализации](symbols-0853.md#sym-852694)

Комментарий исходника

```
Applies the nodal offset to the parent of the calibrator
```

<a id="sym-852755"></a>

## UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 300 · prototype

```
bool UCameraNodalOffsetAlgoPoints::ApplyNodalOffsetToCalibratorComponents()
```

[Разбор связанной реализации](symbols-0853.md#sym-852695)

Комментарий исходника

```
Applies the nodal offset to the parent of the calibrator
```

<a id="sym-852756"></a>

## UCameraNodalOffsetAlgoPoints::BasicCalibrationChecksPass

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 303 · prototype

```
bool UCameraNodalOffsetAlgoPoints::BasicCalibrationChecksPass(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852665)

Комментарий исходника

```
Does basic checks on the data before performing the actual calibration
```

<a id="sym-852757"></a>

## UCameraNodalOffsetAlgoPoints::GetStepsControllerAndLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 313 · prototype

```
bool UCameraNodalOffsetAlgoPoints::GetStepsControllerAndLensFile(const FCameraCalibrationStepsController ** OutStepsController,const ULensFile ** OutLensFile) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852709)

Комментарий исходника

```
Gets the step controller and the lens file. 

@param OutStepsController Steps Controller
@param OutLensFile Lens File

@return True if successful
```

<a id="sym-852758"></a>

## UCameraNodalOffsetAlgoPoints::CalculatedOptimalCameraComponentPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 324 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalculatedOptimalCameraComponentPose(FTransform & OutDesiredCameraTransform,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852666)

Комментарий исходника

```
Calculates the optimal camera component pose that minimizes the reprojection error 

@param OutDesiredCameraTransform The camera transform in world coordinates that minimizes the reprojection error.
@param Rows Calibration samples.
@param OutErrorMessage Documents any error that may have happened.

@return True if successful.
```

<a id="sym-852759"></a>

## UCameraNodalOffsetAlgoPoints::GetNodalOffsetSinglePose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 341 · prototype

```
bool UCameraNodalOffsetAlgoPoints::GetNodalOffsetSinglePose(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852669)

Комментарий исходника

```
Calculates nodal offset based on a single camera pose 

@param OutNodalOffset Camera nodal offset
@param OutFocus Focus distance associated with this nodal offset
@param OutZoom Focal length associated with this nodal offset
@param OutError Reprojection error
@param Rows Calibration samples
@param OutErrorMessage Describes any error that may have happened

@return True if successful
```

<a id="sym-852760"></a>

## UCameraNodalOffsetAlgoPoints::GroupRowsByCameraPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 355 · prototype

```
void UCameraNodalOffsetAlgoPoints::GroupRowsByCameraPose(TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & OutSamePoseRowGroups,const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852710)

Комментарий исходника

```
Groups the calibration samples by camera pose.

@param OutSamePoseRowGroups Output array of arrays of samples, where the samples in each group have the same camera pose.
@param Rows Ungrouped calibration samples.
```

<a id="sym-852761"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorMovedAcrossGroups

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 366 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalibratorMovedAcrossGroups(const TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & OutSamePoseRowGroups) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852668)

Комментарий исходника

```
Detects if the calibrator moved significantly in the given sample points 

@param OutSamePoseRowGroups Array of array of calibration samples.

@return True if the calibrator moved significantly across all the samples.
```

<a id="sym-852762"></a>

## UCameraNodalOffsetAlgoPoints::CalibratorMovedInAnyRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 375 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalibratorMovedInAnyRow(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852667)

Комментарий исходника

```
Detects if the calibrator moved significantly in the given sample points

@param Rows Array of calibration samples.

@return True if the calibrator moved significantly across all the samples.
```

<a id="sym-852763"></a>

## UCameraNodalOffsetAlgoPoints::CalcTrackingOriginPoseForSingleCamPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 386 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalcTrackingOriginPoseForSingleCamPose(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FTransform & OutTransform,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852691)

Комментарий исходника

```
Calculates the optimal camera parent transform that minimizes the reprojection of the sample points.

@param Rows The calibration points
@param OutTransform The optimal camera parent transform
@param OutErrorMessage Describes any errors encountered

@return True if successful
```

<a id="sym-852764"></a>

## UCameraNodalOffsetAlgoPoints::CalcCalibratorPoseForSingleCamPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 400 · prototype

```
bool UCameraNodalOffsetAlgoPoints::CalcCalibratorPoseForSingleCamPose(const TArray<TSharedPtr<FNodalOffsetPointsRowData>> & Rows,FTransform & OutTransform,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0853.md#sym-852693)

Комментарий исходника

```
Calculates the optimal calibrator transform that minimizes the reprojection of the sample points.

@param Rows The calibration points
@param OutTransform The optimal calibrator transform
@param OutErrorMessage Describes any errors encountered

@return True if successful
```

<a id="sym-852765"></a>

## UCameraNodalOffsetAlgoPoints::MinimizeReprojectionError

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 406 · prototype

```
double UCameraNodalOffsetAlgoPoints::MinimizeReprojectionError(FTransform & InOutNodalOffset,const TArray<TSharedPtr<TArray<TSharedPtr<FNodalOffsetPointsRowData>>>> & SamePoseRowGroups) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852656)

Комментарий исходника

```
Refine the input nodal offset by running a minimization algorithm designed to minimize the sum of the reprojection errors for the camera views in the set of input pose groups
```

<a id="sym-852766"></a>

## UCameraNodalOffsetAlgoPoints::ExportSessionData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 409 · prototype

```
void UCameraNodalOffsetAlgoPoints::ExportSessionData()
```

[Разбор связанной реализации](symbols-0853.md#sym-852711)

Комментарий исходника

```
Export global session data to a .json file
```

<a id="sym-852767"></a>

## UCameraNodalOffsetAlgoPoints::ExportRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Calibrators/CameraNodalOffsetAlgoPoints.h, строка 412 · prototype

```
void UCameraNodalOffsetAlgoPoints::ExportRow(TSharedPtr<FNodalOffsetPointsRowData> Row)
```

[Разбор связанной реализации](symbols-0853.md#sym-852712)

Комментарий исходника

```
Export the row data to a json file
```

<a id="sym-852768"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCameraCalibrationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-852769"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogCameraCalibrationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-852770"></a>

## FCameraCalibrationEditorModule::StartupModule

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 35 · function

```
void FCameraCalibrationEditorModule::StartupModule()
```

AST · строки 35–66

```
37 Вызывает FCameraCalibrationCommands::Register()
38 Вызывает FCameraCalibrationEditorStyle::Get()
41 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
42 Объявляет — TSharedRef<FWorkspaceItem> BrowserGroup = MenuStructure.GetDeveloperToolsMiscCategory()->GetParent()->AddGroup( LOCTEXT("WorkspaceMenu_VirtualProduction", "Virtual Production"), FSlateIcon(), true);
48 Вызывает FCameraCalibrationMenuEntry::Register()
50 Вызывает RegisterPlacementModeItems()
52 Вызывает RegisterOverlayMaterials()
54 Вызывает RegisterCharucoBoardTextureGenerator()
56 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
57 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
59 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::LoadModuleChecked<ICurveEditorModule>("CurveEditor");
60 Записывает в FLensDataCurveModel::ViewId значение CurveEditorModule.RegisterView(FOnCreateCurveEditorView::CreateStatic( [](TWeakPtr<FCurveEditor> WeakCurveEditor) -> TSharedRef<SCurveEditorView> { return SNew(SCameraCalibrationCurveEditorView, WeakCurveEditor); } ))
```

<a id="sym-852771"></a>

## FCameraCalibrationEditorModule::StartupModule::__anonafe38e130102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 62 · function

```
TSharedRef<SCurveEditorView> FCameraCalibrationEditorModule::StartupModule::__anonafe38e130102(TWeakPtr<FCurveEditor> WeakCurveEditor)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает SNew(SCameraCalibrationCurveEditorView, WeakCurveEditor)
```

<a id="sym-852772"></a>

## FCameraCalibrationEditorModule::GetVirtualProductionCategoryRegisteredInfo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 68 · function

```
const FPlacementCategoryInfo * FCameraCalibrationEditorModule::GetVirtualProductionCategoryRegisteredInfo() const
```

AST · строки 68–90

```
70 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
72 Если (const FPlacementCategoryInfo* RegisteredInfo = PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
74   Возвращает RegisteredInfo
76 Иначе
78   Объявляет — FPlacementCategoryInfo Info( LOCTEXT("VirtualProductionCategoryName", "Virtual Production"), FSlateIcon(FCameraCalibrationEditorStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.VirtualProduction"), FLevelEditorOutlinerBuiltInCategories::VirtualProduction(), TEXT("PMVirtualProduction"), 25 );
85   Записывает в Info.ShortDisplayName значение LOCTEXT("VirtualProductionShortCategoryName", "VP")
86   Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
88   Возвращает PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction())
```

<a id="sym-852773"></a>

## FCameraCalibrationEditorModule::RegisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 92 · function

```
void FCameraCalibrationEditorModule::RegisterPlacementModeItems()
```

AST · строки 92–171

```
94 Объявляет — auto RegisterPlaceActors = [&]() -> void { if (!GEditor) { return; } const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo(); if (!Info) { UE_LOGF(LogCameraCalibrationEditor, Warning, "Could not find or create VirtualProduction Place Actor Category"); return; } // Register the Trackers, Version 2 and 3 { const FAssetData TrackerAssetDataV2( TEXT("/CameraCalibration/Devices/Tracker/BP_UE_Tracker"), TEXT("/CameraCalibration/Devices/Tracker"), TEXT("BP_UE_Tracker"), FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint")) ); PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactoryBlueprint::StaticClass(), TrackerAssetDataV2, NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "TrackerV2", "TrackerV2") ))); const FAssetData TrackerAssetDataV3( TEXT("/CameraCalibration/Devices/Tracker/BP_UE_Tracker3"), TEXT("/CameraCalibration/Devices/Tracker"), TEXT("BP_UE_Tracker3"), FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint")) ); PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactoryBlueprint::StaticClass(), TrackerAssetDataV3, NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "TrackerV3", "TrackerV3") ))); } // Register the Charuco Board { PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactory::StaticClass(), FAssetData(ACameraCalibrationCharucoBoard::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "CharucoBoard", "Charuco Board") ))); } };
160 Если (FApp::CanEverRender())
162   Если (GEngine && GEngine->IsInitialized())
164     Вызывает RegisterPlaceActors()
166   Иначе
168     Записывает в PostEngineInitHandle_PlacementMode значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterPlaceActors)
```

<a id="sym-852774"></a>

## FCameraCalibrationEditorModule::RegisterPlacementModeItems::__anonafe38e130202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 95 · function

```
void FCameraCalibrationEditorModule::RegisterPlacementModeItems::__anonafe38e130202()
```

Лямбда AST · строки 95–158

```
94 Захват лямбды — [&]
96 Если (!GEditor)
98   Завершает вызов без значения
101 Объявляет — const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo();
103 Если (!Info)
105   Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "Could not find or create VirtualProduction Place Actor Category")
106   Завершает вызов без значения
111 Объявляет — const FAssetData TrackerAssetDataV2( TEXT("/CameraCalibration/Devices/Tracker/BP_UE_Tracker"), TEXT("/CameraCalibration/Devices/Tracker"), TEXT("BP_UE_Tracker"), FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint")) );
118 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactoryBlueprint::StaticClass(), TrackerAssetDataV2, NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "TrackerV2", "TrackerV2") )))
128 Объявляет — const FAssetData TrackerAssetDataV3( TEXT("/CameraCalibration/Devices/Tracker/BP_UE_Tracker3"), TEXT("/CameraCalibration/Devices/Tracker"), TEXT("BP_UE_Tracker3"), FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint")) );
135 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactoryBlueprint::StaticClass(), TrackerAssetDataV3, NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "TrackerV3", "TrackerV3") )))
148 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *UActorFactory::StaticClass(), FAssetData(ACameraCalibrationCharucoBoard::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "CharucoBoard", "Charuco Board") )))
```

<a id="sym-852775"></a>

## FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 173 · function

```
void FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator()
```

AST · строки 173–209

```
175 Объявляет — auto RegisterGenerator = [this]() { UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>(); // Create delegate that converts shadow types to OpenCV types and generates texture FGenerateCharucoBoardDelegate GeneratorDelegate; GeneratorDelegate.BindLambda([](const FCharucoBoardConfigShadow& BoardConfig, FIntPoint ImageSize, int32 MarginSize) -> UTexture2D* { // Convert shadow config to OpenCV config FCharucoBoardConfig OpenCVConfig; OpenCVConfig.SquaresX = BoardConfig.SquaresX; OpenCVConfig.SquaresY = BoardConfig.SquaresY; OpenCVConfig.SquareSize = BoardConfig.SquareSize; OpenCVConfig.MarkerSize = BoardConfig.MarkerSize; OpenCVConfig.Dictionary = UE::CameraCalibration::Private::ShadowToOpenCV(BoardConfig.Dictionary); // Generate texture using OpenCV return FOpenCVHelper::GenerateCharucoBoard(OpenCVConfig, ImageSize, MarginSize); }); SubSystem->SetCharucoBoardTextureGenerator(GeneratorDelegate); };
198 Если (FApp::CanEverRender())
200   Если (GEngine && GEngine->IsInitialized())
202     Вызывает RegisterGenerator()
204   Иначе
206     Записывает в PostEngineInitHandle_CharucoGenerator значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterGenerator)
```

<a id="sym-852776"></a>

## FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator::__anonafe38e130302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 176 · function

```
FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator::__anonafe38e130302()
```

Лямбда AST · строки 176–196

```
175 Захват лямбды — [this]
177 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
180 Объявляет — FGenerateCharucoBoardDelegate GeneratorDelegate;
181 Вызывает GeneratorDelegate.BindLambda([](const FCharucoBoardConfigShadow& BoardConfig, FIntPoint ImageSize, int32 MarginSize) -> UTexture2D* { // Convert shadow config to OpenCV config FCharucoBoardConfig OpenCVConfig; OpenCVConfig.SquaresX = BoardConfig.SquaresX; OpenCVConfig.SquaresY = BoardConfig.SquaresY; OpenCVConfig.SquareSize = BoardConfig.SquareSize; OpenCVConfig.MarkerSize = BoardConfig.MarkerSize; OpenCVConfig.Dictionary = UE::CameraCalibration::Private::ShadowToOpenCV(BoardConfig.Dictionary); // Generate texture using OpenCV return FOpenCVHelper::GenerateCharucoBoard(OpenCVConfig, ImageSize, MarginSize); })
195 Вызывает SubSystem->SetCharucoBoardTextureGenerator(GeneratorDelegate)
```

<a id="sym-852777"></a>

## FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator::__anonafe38e130302::__anonafe38e130402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 182 · function

```
UTexture2D * FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator::__anonafe38e130302::__anonafe38e130402(const FCharucoBoardConfigShadow& BoardConfig, FIntPoint ImageSize, int32 MarginSize)
```

Лямбда AST · строки 182–193

```
181 Захват лямбды — []
184 Объявляет — FCharucoBoardConfig OpenCVConfig;
185 Записывает в OpenCVConfig.SquaresX значение BoardConfig.SquaresX
186 Записывает в OpenCVConfig.SquaresY значение BoardConfig.SquaresY
187 Записывает в OpenCVConfig.SquareSize значение BoardConfig.SquareSize
188 Записывает в OpenCVConfig.MarkerSize значение BoardConfig.MarkerSize
189 Записывает в OpenCVConfig.Dictionary значение UE::CameraCalibration::Private::ShadowToOpenCV(BoardConfig.Dictionary)
192 Возвращает FOpenCVHelper::GenerateCharucoBoard(OpenCVConfig, ImageSize, MarginSize)
```

<a id="sym-852778"></a>

## FCameraCalibrationEditorModule::UnregisterCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 211 · function

```
void FCameraCalibrationEditorModule::UnregisterCharucoBoardTextureGenerator()
```

AST · строки 211–221

```
213 Если (GEngine)
215   Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
218     Вызывает SubSystem->SetCharucoBoardTextureGenerator(FGenerateCharucoBoardDelegate())
```

<a id="sym-852779"></a>

## FCameraCalibrationEditorModule::RegisterOverlayMaterials

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 223 · function

```
void FCameraCalibrationEditorModule::RegisterOverlayMaterials()
```

AST · строки 223–243

```
225 Объявляет — auto RegisterOverlays = [this]() { // Register all overlay materials defined in this module UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>(); SubSystem->RegisterOverlayMaterial(TEXT("Crosshair"), FSoftObjectPath(TEXT("/CameraCalibration/Materials/M_Crosshair.M_Crosshair"))); };
232 Если (FApp::CanEverRender())
234   Если (GEngine && GEngine->IsInitialized())
236     Вызывает RegisterOverlays()
238   Иначе
240     Записывает в PostEngineInitHandle_OverlayMaterials значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterOverlays)
```

<a id="sym-852780"></a>

## FCameraCalibrationEditorModule::RegisterOverlayMaterials::__anonafe38e130502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 226 · function

```
FCameraCalibrationEditorModule::RegisterOverlayMaterials::__anonafe38e130502()
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — [this]
228 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
229 Вызывает SubSystem->RegisterOverlayMaterial(TEXT("Crosshair"), FSoftObjectPath(TEXT("/CameraCalibration/Materials/M_Crosshair.M_Crosshair")))
```

<a id="sym-852781"></a>

## FCameraCalibrationEditorModule::UnregisterOverlayMaterials

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 245 · function

```
void FCameraCalibrationEditorModule::UnregisterOverlayMaterials()
```

AST · строки 245–255

```
247 Если (GEngine)
250   Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
252     Вызывает SubSystem->UnregisterOverlayMaterial(TEXT("Crosshair"))
```

<a id="sym-852782"></a>

## FCameraCalibrationEditorModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 257 · function

```
void FCameraCalibrationEditorModule::ShutdownModule()
```

AST · строки 257–298

```
259 Если (!IsEngineExitRequested() && GEditor && UObjectInitialized())
261   Вызывает FCameraCalibrationMenuEntry::Unregister()
263   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
265   Вызывает FCameraCalibrationCommands::Unregister()
267   Вызывает UnregisterPlacementModeItems()
269   Вызывает UnregisterOverlayMaterials()
271   Вызывает UnregisterCharucoBoardTextureGenerator()
274 Если (PostEngineInitHandle.IsValid())
276   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
279 Если (PostEngineInitHandle_PlacementMode.IsValid())
281   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle_PlacementMode)
284 Если (PostEngineInitHandle_OverlayMaterials.IsValid())
286   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle_OverlayMaterials)
289 Если (PostEngineInitHandle_CharucoGenerator.IsValid())
291   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle_CharucoGenerator)
294 Если (ICurveEditorModule* CurveEditorModule = FModuleManager::GetModulePtr<ICurveEditorModule>("CurveEditor"))
296   Вызывает CurveEditorModule->UnregisterView(FLensDataCurveModel::ViewId)
```

<a id="sym-852783"></a>

## FCameraCalibrationEditorModule::UnregisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 301 · function

```
void FCameraCalibrationEditorModule::UnregisterPlacementModeItems()
```

AST · строки 301–314

```
303 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
305 Перебор — for (TOptional<FPlacementModeID>& PlaceActor : PlaceActors)
307   Если (PlaceActor.IsSet())
309     Вызывает PlacementModeModule.UnregisterPlaceableItem(*PlaceActor)
313 Вызывает PlaceActors.Empty()
```

<a id="sym-852784"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.cpp, строка 316 · prototype

```
IMPLEMENT_MODULE(FCameraCalibrationEditorModule,CameraCalibrationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-852785"></a>

## FCameraCalibrationEditorModule::StartupModule

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 22 · prototype

```
void FCameraCalibrationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0853.md#sym-852770)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-852786"></a>

## FCameraCalibrationEditorModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 23 · prototype

```
void FCameraCalibrationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0853.md#sym-852782)

<a id="sym-852787"></a>

## FCameraCalibrationEditorModule::RegisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 29 · prototype

```
void FCameraCalibrationEditorModule::RegisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0853.md#sym-852773)

Комментарий исходника

```
Register items to show up in the Place Actors panel.
```

<a id="sym-852788"></a>

## FCameraCalibrationEditorModule::UnregisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 32 · prototype

```
void FCameraCalibrationEditorModule::UnregisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0853.md#sym-852783)

Комментарий исходника

```
Unregister items in Place Actors panel
```

<a id="sym-852789"></a>

## FCameraCalibrationEditorModule::RegisterOverlayMaterials

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 35 · prototype

```
void FCameraCalibrationEditorModule::RegisterOverlayMaterials()
```

[Разбор связанной реализации](symbols-0853.md#sym-852779)

Комментарий исходника

```
Register overlay materials to use in the calibration tool
```

<a id="sym-852790"></a>

## FCameraCalibrationEditorModule::UnregisterOverlayMaterials

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 38 · prototype

```
void FCameraCalibrationEditorModule::UnregisterOverlayMaterials()
```

[Разбор связанной реализации](symbols-0853.md#sym-852781)

Комментарий исходника

```
Unregister overlay materials
```

<a id="sym-852791"></a>

## FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 41 · prototype

```
void FCameraCalibrationEditorModule::RegisterCharucoBoardTextureGenerator()
```

[Разбор связанной реализации](symbols-0853.md#sym-852775)

Комментарий исходника

```
Register Charuco board texture generator with the calibration subsystem
```

<a id="sym-852792"></a>

## FCameraCalibrationEditorModule::UnregisterCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 44 · prototype

```
void FCameraCalibrationEditorModule::UnregisterCharucoBoardTextureGenerator()
```

[Разбор связанной реализации](symbols-0853.md#sym-852778)

Комментарий исходника

```
Unregister Charuco board texture generator
```

<a id="sym-852793"></a>

## FCameraCalibrationEditorModule::GetVirtualProductionCategoryRegisteredInfo

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationEditorModule.h, строка 47 · prototype

```
const FPlacementCategoryInfo * FCameraCalibrationEditorModule::GetVirtualProductionCategoryRegisteredInfo() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852772)

Комментарий исходника

```
Gathers the Info on the Virtual Production Place Actors Category
```

<a id="sym-852794"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryFromName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 37 · function

```
EArucoDictionary UE::CameraCalibration::Private::GetArucoDictionaryFromName(FString Name)
```

AST · строки 37–52

```
39 Объявляет — TSet<EArucoDictionary> Keys;
40 Вызывает ArucoDictionaries.GetKeys(Keys)
42 Перебор — for (EArucoDictionary Key : Keys)
44   Объявляет — FString DictionaryName = GetArucoDictionaryName(Key);
45   Если (Name.StartsWith(DictionaryName))
47     Возвращает Key
51 Возвращает EArucoDictionary::None
```

<a id="sym-852795"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 54 · function

```
FString UE::CameraCalibration::Private::GetArucoDictionaryName(EArucoDictionary Dictionary)
```

AST · строки 54–65

```
56 Объявляет — const FString* DictionaryName = ArucoDictionaries.Find(Dictionary);
58 Если (DictionaryName)
60   Объявляет — FString FoundDictionaryName = *DictionaryName;
61   Возвращает FoundDictionaryName
64 Возвращает TEXT("")
```

<a id="sym-852796"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 67 · function

```
EArucoDictionary UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator(AActor * CalibratorActor)
```

AST · строки 67–108

```
69 Если (!CalibratorActor)
71   Возвращает EArucoDictionary::None
75 Объявляет — constexpr uint32 NumInlineAllocations = 32;
76 Объявляет — TArray<UCalibrationPointComponent*, TInlineAllocator<NumInlineAllocations>> CalibrationComponents;
77 Вызывает CalibratorActor->GetComponents(CalibrationComponents)
79 Объявляет — EArucoDictionary Dictionary = EArucoDictionary::None;
80 Перебор — for (const UCalibrationPointComponent* Component : CalibrationComponents)
82   Если (!Component)
84     Переходит к следующей итерации — continue;
88   Записывает в Dictionary значение GetArucoDictionaryFromName(Component->GetName())
90   Если (Dictionary != EArucoDictionary::None)
92     Выходит из ближайшего цикла или switch — break;
96   Перебор — for (const TPair<FString, FVector>& SubPoint : Component->SubPoints)
98     Записывает в Dictionary значение GetArucoDictionaryFromName(SubPoint.Key)
100     Если (Dictionary != EArucoDictionary::None)
102       Выходит из ближайшего цикла или switch — break;
107 Возвращает Dictionary
```

<a id="sym-852797"></a>

## UE::CameraCalibration::Private::FindActorsWithCalibrationComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 110 · function

```
void UE::CameraCalibration::Private::FindActorsWithCalibrationComponents(TArray<AActor * > & ActorsWithCalibrationComponents)
```

AST · строки 110–131

```
112 Вызывает ActorsWithCalibrationComponents.Empty()
114 Объявляет — const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
115 Объявляет — const EObjectFlags ExcludeFlags = RF_ClassDefaultObject;
117 Цикл — for (TObjectIterator<UCalibrationPointComponent> It(ExcludeFlags, true, EInternalObjectFlags::Garbage); It; ++It)
119   Объявляет — AActor* Actor = It->GetOwner();
121   Если (Actor && (Actor->GetWorld() == World))
124     Объявляет — ULevel* Level = Actor->GetLevel();
125     Если (Level && Level->bIsVisible)
127       Вызывает ActorsWithCalibrationComponents.Add(Actor)
```

<a id="sym-852798"></a>

## UE::CameraCalibration::Private::FindArucoCalibrationPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 133 · function

```
bool UE::CameraCalibration::Private::FindArucoCalibrationPoint(const TArray<TWeakObjectPtr<UCalibrationPointComponent>> & CalibrationComponents,EArucoDictionary ArucoDictionary,const FArucoMarker & ArucoMarker,FArucoCalibrationPoint & OutArucoCalibrationPoint)
```

AST · строки 133–175

```
136 Объявляет — const FString DictionaryName = GetArucoDictionaryName(ArucoDictionary);
138 Объявляет — constexpr int32 NumExpectedCorners = 4;
139 Объявляет — static const TArray<FString> CornerNames = { TEXT("TL"), TEXT("TR"), TEXT("BR"), TEXT("BL") };
141 Записывает в OutArucoCalibrationPoint.MarkerID значение ArucoMarker.MarkerID
142 Записывает в OutArucoCalibrationPoint.Name значение FString::Printf(TEXT("%s-%d"), *DictionaryName, ArucoMarker.MarkerID)
144 Перебор — for (TWeakObjectPtr<UCalibrationPointComponent> Component : CalibrationComponents)
146   Если (!Component.IsValid())
148     Переходит к следующей итерации — continue;
152   Объявляет — int32 FoundCorners = 0;
153   Цикл — for (int32 CornerIndex = 0; CornerIndex < NumExpectedCorners; ++CornerIndex)
155     Объявляет — const FString CornerName = FString::Printf(TEXT("%s-%s"), *OutArucoCalibrationPoint.Name, *CornerNames[CornerIndex]);
156     Записывает в OutArucoCalibrationPoint.Corners2D[CornerIndex] значение ArucoMarker.Corners[CornerIndex]
159     Объявляет — FVector Corner;
160     Если (Component->GetWorldLocation(CornerName, Corner))
162       Записывает в OutArucoCalibrationPoint.Corners3D[CornerIndex] значение Corner
163       Операция — ++FoundCorners
168   Если (FoundCorners == NumExpectedCorners)
170     Возвращает true
174 Возвращает false
```

<a id="sym-852799"></a>

## UE::CameraCalibration::Private::ClearTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 177 · function

```
void UE::CameraCalibration::Private::ClearTexture(UTexture2D * Texture,FColor ClearColor)
```

AST с фрагментами · строки 177–211

```
179 Если (Texture)
181   Объявляет — TArray<FColor> Pixels;
182   Вызывает Pixels.Init(ClearColor, Texture->GetSizeX() * Texture->GetSizeY())
185   Объявляет — FTexture2DMipMap& Mip = Texture->GetPlatformData()->Mips[0];
187   Объявляет — const SIZE_T SrcBytes = SIZE_T(Pixels.Num()) * SIZE_T(sizeof(FColor));
188   Объявляет — const SIZE_T DstBytes = SIZE_T(Mip.BulkData.GetBulkDataSize());
190   Объявляет — const SIZE_T NumBytes = FMath::Min(SrcBytes, DstBytes);
192   Объявляет — void* TextureData = Mip.BulkData.Lock(LOCK_READ_WRITE);
194   Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
202   Если (!TextureData)
204     Завершает вызов без значения
207   Вызывает FMemory::Memcpy(TextureData, Pixels.GetData(), NumBytes)
209   Вызывает Texture->UpdateResource()
```

<a id="sym-852800"></a>

## UE::CameraCalibration::Private::SetTextureData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 213 · function

```
void UE::CameraCalibration::Private::SetTextureData(UTexture2D * Texture,const TArray<FColor> & PixelData)
```

AST с фрагментами · строки 213–245

```
215 Если (Texture)
218   Объявляет — FTexture2DMipMap& Mip = Texture->GetPlatformData()->Mips[0];
220   Объявляет — const SIZE_T SrcBytes = SIZE_T(PixelData.Num()) * SIZE_T(sizeof(FColor));
221   Объявляет — const SIZE_T DstBytes = SIZE_T(Mip.BulkData.GetBulkDataSize());
223   Объявляет — const SIZE_T NumBytes = FMath::Min(SrcBytes, DstBytes);
225   Объявляет — void* TextureData = Mip.BulkData.Lock(LOCK_READ_WRITE);
227   Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
235   Если (!TextureData)
237     Завершает вызов без значения
240   Вызывает FMemory::Memcpy(TextureData, PixelData.GetData(), NumBytes)
243   Вызывает Texture->UpdateResource()
```

<a id="sym-852801"></a>

## UE::CameraCalibration::Private::GroupPointsByCameraPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.cpp, строка 247 · function

```
void UE::CameraCalibration::Private::GroupPointsByCameraPose(TArray<FObjectPoints> & InOutObjectPoints,TArray<FImagePoints> & InOutImagePoints,TArray<FTransform> & InOutCameraPoses)
```

AST · строки 247–294

```
249 Объявляет — const int NumPoses = InOutCameraPoses.Num();
250 Если (!ensure(NumPoses == InOutObjectPoints.Num()) && (NumPoses == InOutImagePoints.Num()))
252   Завершает вызов без значения
255 Объявляет — TArray<FObjectPoints> GroupedObjectPoints;
256 Объявляет — TArray<FImagePoints> GroupedImagePoints;
257 Объявляет — TArray<FTransform> GroupedCameraPoses;
259 Объявляет — FTransform LastCameraPose = InOutCameraPoses[0];
260 Объявляет — FTransform CurrentCameraPose;
262 Объявляет — FObjectPoints CurrentObjectPoints;
263 Объявляет — FImagePoints CurrentImagePoints;
264 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
266   Записывает в CurrentCameraPose значение InOutCameraPoses[PoseIndex]
268   Если (!FCameraCalibrationUtils::IsNearlyEqual(CurrentCameraPose, LastCameraPose))
270     Вызывает GroupedCameraPoses.Add(LastCameraPose)
271     Записывает в LastCameraPose значение CurrentCameraPose
273     Вызывает GroupedObjectPoints.Add(CurrentObjectPoints)
274     Вызывает CurrentObjectPoints.Points.Reset()
276     Вызывает GroupedImagePoints.Add(CurrentImagePoints)
277     Вызывает CurrentImagePoints.Points.Reset()
280   Вызывает CurrentObjectPoints.Points.Append(InOutObjectPoints[PoseIndex].Points)
281   Вызывает CurrentImagePoints.Points.Append(InOutImagePoints[PoseIndex].Points)
284 Если (!CurrentObjectPoints.Points.IsEmpty())
286   Вызывает GroupedObjectPoints.Add(CurrentObjectPoints)
287   Вызывает GroupedImagePoints.Add(CurrentImagePoints)
288   Вызывает GroupedCameraPoses.Add(LastCameraPose)
291 Записывает в InOutObjectPoints значение GroupedObjectPoints
292 Записывает в InOutImagePoints значение GroupedImagePoints
293 Записывает в InOutCameraPoses значение GroupedCameraPoses
```

<a id="sym-852802"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 41 · prototype

```
EArucoDictionary UE::CameraCalibration::Private::GetArucoDictionaryForCalibrator(AActor * CalibratorActor)
```

[Разбор связанной реализации](symbols-0853.md#sym-852796)

Комментарий исходника

```
Returns the aruco dictionary that matches the calibration point component(s) of the input calibrator actor
```

<a id="sym-852803"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryFromName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 44 · prototype

```
EArucoDictionary UE::CameraCalibration::Private::GetArucoDictionaryFromName(FString Name)
```

[Разбор связанной реализации](symbols-0853.md#sym-852794)

Комментарий исходника

```
Get the aruco dictionary from a string representation matching the dictionary name
```

<a id="sym-852804"></a>

## UE::CameraCalibration::Private::GetArucoDictionaryName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 47 · prototype

```
FString UE::CameraCalibration::Private::GetArucoDictionaryName(EArucoDictionary Dictionary)
```

[Разбор связанной реализации](symbols-0853.md#sym-852795)

Комментарий исходника

```
Get the string representation of the input aruco dictionary
```

<a id="sym-852805"></a>

## UE::CameraCalibration::Private::ShadowToOpenCV

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 50 · function

```
EArucoDictionary UE::CameraCalibration::Private::ShadowToOpenCV(EArucoDictionaryShadow Shadow)
```

AST · строки 50–53

```
52 Возвращает static_cast<EArucoDictionary>(Shadow)
```

<a id="sym-852806"></a>

## UE::CameraCalibration::Private::OpenCVToShadow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 56 · function

```
EArucoDictionaryShadow UE::CameraCalibration::Private::OpenCVToShadow(EArucoDictionary OpenCV)
```

AST · строки 56–59

```
58 Возвращает static_cast<EArucoDictionaryShadow>(OpenCV)
```

<a id="sym-852807"></a>

## UE::CameraCalibration::Private::FindActorsWithCalibrationComponents

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 62 · prototype

```
void UE::CameraCalibration::Private::FindActorsWithCalibrationComponents(TArray<AActor * > & ActorsWithCalibrationComponents)
```

[Разбор связанной реализации](symbols-0853.md#sym-852797)

Комментарий исходника

```
Find all actors in the current world that have a calibration point component attached (excluding CDOs and actors in levels that are not currently visible)
```

<a id="sym-852808"></a>

## UE::CameraCalibration::Private::FindArucoCalibrationPoint

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 65 · prototype

```
bool UE::CameraCalibration::Private::FindArucoCalibrationPoint(const TArray<TWeakObjectPtr<UCalibrationPointComponent>> & CalibrationComponents,EArucoDictionary ArucoDictionary,const FArucoMarker & ArucoMarker,FArucoCalibrationPoint & OutArucoCalibrationPoint)
```

[Разбор связанной реализации](symbols-0853.md#sym-852798)

Комментарий исходника

```
Find an aruco marker calibration point in one of the input calibration components that matches the input dictionary and marker ID
```

<a id="sym-852809"></a>

## UE::CameraCalibration::Private::ClearTexture

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 68 · prototype

```
void UE::CameraCalibration::Private::ClearTexture(UTexture2D * Texture,FColor ClearColor=FColor::Transparent)
```

[Разбор связанной реализации](symbols-0853.md#sym-852799)

Комментарий исходника

```
Set every pixel in the input texture to the clear color
```

<a id="sym-852810"></a>

## UE::CameraCalibration::Private::SetTextureData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 71 · prototype

```
void UE::CameraCalibration::Private::SetTextureData(UTexture2D * Texture,const TArray<FColor> & PixelData)
```

[Разбор связанной реализации](symbols-0853.md#sym-852800)

Комментарий исходника

```
Set the texture data to the input array of pixels
```

<a id="sym-852811"></a>

## UE::CameraCalibration::Private::GroupPointsByCameraPose

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/CameraCalibrationUtilsPrivate.h, строка 74 · prototype

```
void UE::CameraCalibration::Private::GroupPointsByCameraPose(TArray<FObjectPoints> & InOutObjectPoints,TArray<FImagePoints> & InOutImagePoints,TArray<FTransform> & InOutCameraPoses)
```

[Разбор связанной реализации](symbols-0853.md#sym-852801)

Комментарий исходника

```
Group the input points together if they share the same camera pose, and output the unique camera poses
```

<a id="sym-852812"></a>

## ULensFileExporter::ULensFileExporter

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Exporters/LensFileExporter.cpp, строка 10 · function

```
ULensFileExporter::ULensFileExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
11 Инициализирует — : Super{ ObjectInitializer }
13 Записывает в SupportedClass значение ULensFile::StaticClass()
14 Записывает в bText значение true
15 Записывает в PreferredFormatIndex значение 0
16 Вызывает FormatExtension.Add(TEXT("ulens"))
17 Вызывает FormatDescription.Add(TEXT("Unreal LensFile"))
```

<a id="sym-852813"></a>

## ULensFileExporter::ExportText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Exporters/LensFileExporter.cpp, строка 20 · function

```
bool ULensFileExporter::ExportText(const class FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags)
```

AST · строки 20–115

```
22 Объявляет — const ULensFile* LensFile = Cast<ULensFile>(Object);
23 Если (LensFile == nullptr)
25   Возвращает false
28 Объявляет — FLensFileExchange LensFileExchange{ LensFile };
30 Объявляет — FJsonObjectConverter::CustomExportCallback CustomExportCallback;
31 Вызывает CustomExportCallback.BindLambda([](FProperty* Property, const void* Value) -> TSharedPtr<FJsonValue> { TSharedPtr<FJsonValue> Result = nullptr; if (FStructProperty* PropertyAsStruct = CastField<FStructProperty>(Property)) { // If this is a FLensFileParameterTable we need to do a custom export if (PropertyAsStruct->Struct->IsChildOf(FLensFileParameterTable::StaticStruct())) { // Cast the property to our known struct type const FLensFileParameterTable* ParameterTable = (const FLensFileParameterTable*)Value; // Use the reflection system to get the FProperty representing the fields of the table FProperty* ParameterNameProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, ParameterName)); FProperty* HeaderProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, Header)); FProperty* DataProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, Data)); // Convert the Header and Data field to Strings FString HeaderValuesStr; const int32 NumHeaders = ParameterTable->Header.Num(); for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex) { const FName& Header = ParameterTable->Header[HeaderIndex]; HeaderValuesStr.Append(Header.ToString()); if (HeaderIndex < (NumHeaders - 1)) { HeaderValuesStr.Append(TEXT(", ")); } } FString DataStr; const int32 NumDataRows = ParameterTable->Data.Num(); for (int32 DataRowIndex = 0; DataRowIndex < NumDataRows; ++DataRowIndex) { const FLensFileParameterTableRow& DataRow = ParameterTable->Data[DataRowIndex]; const int32 NumDataElements = DataRow.Values.Num(); for (int32 DataIndex = 0; DataIndex < NumDataElements; ++DataIndex) { const float DataElement = DataRow.Values[DataIndex]; DataStr.Append(FString::SanitizeFloat(DataElement)); if (DataIndex < (NumDataElements - 1)) { DataStr.Append(TEXT(", ")); } } if (DataRowIndex < (NumDataRows - 1)) { DataStr.Append(TEXT("; ")); } } // Convert the ParameterNameProperty to a Json representation TSharedPtr<FJsonValue> ParameterNameJson = FJsonObjectConverter::UPropertyToJsonValue(ParameterNameProperty, &ParameterTable->ParameterName); // Json Object that will hold the serialized FLensFileParameterTable TSharedPtr<FJsonObject> ParameterTableJson = MakeShared<FJsonObject>(); ParameterTableJson->SetField(FJsonObjectConverter::StandardizeCase(ParameterNameProperty->GetName()), ParameterNameJson); ParameterTableJson->SetStringField(FJsonObjectConverter::StandardizeCase(HeaderProperty->GetName()), HeaderValuesStr); ParameterTableJson->SetStringField(FJsonObjectConverter::StandardizeCase(DataProperty->GetName()), DataStr); Result = MakeShared<FJsonValueObject>(ParameterTableJson); } } return Result; })
100 Объявляет — const int64 CheckFlags = 0;
101 Объявляет — const int64 SkipFlags = 0;
102 Объявляет — const int32 Indent = 0;
103 Объявляет — const bool bPrettyPrint = true;
104 Объявляет — FString SerializedJson;
105 Если (FJsonObjectConverter::UStructToJsonObjectString<FLensFileExchange>(LensFileExchange, SerializedJson, CheckFlags, SkipFlags, Indent, &CustomExportCallback, bPrettyPrint))
107   Вызывает Ar.Log(SerializedJson)
109   Возвращает true
111 Иначе
113   Возвращает false
```

<a id="sym-852814"></a>

## ULensFileExporter::ExportText::__anoneb68c45b0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Exporters/LensFileExporter.cpp, строка 32 · function

```
TSharedPtr<FJsonValue> ULensFileExporter::ExportText::__anoneb68c45b0102(FProperty* Property, const void* Value)
```

Лямбда AST · строки 32–98

```
31 Захват лямбды — []
33 Объявляет — TSharedPtr<FJsonValue> Result = nullptr;
35 Если (FStructProperty* PropertyAsStruct = CastField<FStructProperty>(Property))
38   Если (PropertyAsStruct->Struct->IsChildOf(FLensFileParameterTable::StaticStruct()))
41     Объявляет — const FLensFileParameterTable* ParameterTable = (const FLensFileParameterTable*)Value;
44     Объявляет — FProperty* ParameterNameProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, ParameterName));
45     Объявляет — FProperty* HeaderProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, Header));
46     Объявляет — FProperty* DataProperty = ParameterTable->StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FLensFileParameterTable, Data));
49     Объявляет — FString HeaderValuesStr;
50     Объявляет — const int32 NumHeaders = ParameterTable->Header.Num();
51     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
53       Объявляет — const FName& Header = ParameterTable->Header[HeaderIndex];
54       Вызывает HeaderValuesStr.Append(Header.ToString())
55       Если (HeaderIndex < (NumHeaders - 1))
57         Вызывает HeaderValuesStr.Append(TEXT(", "))
61     Объявляет — FString DataStr;
62     Объявляет — const int32 NumDataRows = ParameterTable->Data.Num();
63     Цикл — for (int32 DataRowIndex = 0; DataRowIndex < NumDataRows; ++DataRowIndex)
65       Объявляет — const FLensFileParameterTableRow& DataRow = ParameterTable->Data[DataRowIndex];
66       Объявляет — const int32 NumDataElements = DataRow.Values.Num();
68       Цикл — for (int32 DataIndex = 0; DataIndex < NumDataElements; ++DataIndex)
70         Объявляет — const float DataElement = DataRow.Values[DataIndex];
71         Вызывает DataStr.Append(FString::SanitizeFloat(DataElement))
72         Если (DataIndex < (NumDataElements - 1))
74           Вызывает DataStr.Append(TEXT(", "))
78       Если (DataRowIndex < (NumDataRows - 1))
80         Вызывает DataStr.Append(TEXT("; "))
85     Объявляет — TSharedPtr<FJsonValue> ParameterNameJson = FJsonObjectConverter::UPropertyToJsonValue(ParameterNameProperty, &ParameterTable->ParameterName);
88     Объявляет — TSharedPtr<FJsonObject> ParameterTableJson = MakeShared<FJsonObject>();
89     Вызывает ParameterTableJson->SetField(FJsonObjectConverter::StandardizeCase(ParameterNameProperty->GetName()), ParameterNameJson)
90     Вызывает ParameterTableJson->SetStringField(FJsonObjectConverter::StandardizeCase(HeaderProperty->GetName()), HeaderValuesStr)
91     Вызывает ParameterTableJson->SetStringField(FJsonObjectConverter::StandardizeCase(DataProperty->GetName()), DataStr)
93     Записывает в Result значение MakeShared<FJsonValueObject>(ParameterTableJson)
97 Возвращает Result
```

<a id="sym-852815"></a>

## ULensFileExporter::ExportText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Exporters/LensFileExporter.h, строка 18 · prototype

```
bool ULensFileExporter::ExportText(const class FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-0853.md#sym-852813)

Комментарий исходника

```
~ Begin UExporter interface
```

<a id="sym-852816"></a>

## ULensFileFactoryNew::ULensFileFactoryNew

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.cpp, строка 12 · function

```
ULensFileFactoryNew::ULensFileFactoryNew()
```

AST · строки 12–17

```
14 Записывает в SupportedClass значение ULensFile::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-852817"></a>

## ULensFileFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.cpp, строка 23 · function

```
UObject * ULensFileFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<ULensFile>(InParent, InClass, InName, Flags)
```

<a id="sym-852818"></a>

## ULensFileFactoryNew::GetMenuCategories

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.cpp, строка 29 · function

```
uint32 ULensFileFactoryNew::GetMenuCategories() const
```

AST · строки 29–33

```
31 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
32 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-852819"></a>

## ULensFileFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.cpp, строка 36 · function

```
bool ULensFileFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-852820"></a>

## ULensFileFactoryNew::ULensFileFactoryNew

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.h, строка 21 · prototype

```
ULensFileFactoryNew::ULensFileFactoryNew()
```

[Разбор связанной реализации](symbols-0853.md#sym-852816)

<a id="sym-852821"></a>

## ULensFileFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.h, строка 24 · prototype

```
UObject * ULensFileFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0853.md#sym-852817)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-852822"></a>

## ULensFileFactoryNew::GetMenuCategories

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.h, строка 25 · prototype

```
uint32 ULensFileFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852818)

<a id="sym-852823"></a>

## ULensFileFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileFactoryNew.h, строка 26 · prototype

```
bool ULensFileFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852819)

<a id="sym-852824"></a>

## ULensFileImporterFactory::ULensFileImporterFactory

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 16 · function

```
ULensFileImporterFactory::ULensFileImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super{ ObjectInitializer }
19 Записывает в bCreateNew значение false
20 Записывает в bEditAfterNew значение false
21 Записывает в SupportedClass значение ULensFile::StaticClass()
22 Записывает в bEditorImport значение true
23 Записывает в bText значение true
25 Вызывает Formats.Add(TEXT("ulens;Unreal LensFile"))
```

<a id="sym-852825"></a>

## ULensFileImporterFactory::GetToolTip

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 28 · function

```
FText ULensFileImporterFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "LensFileImporterFactoryDescription", "LensFile conformant with the ulens specification". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("LensFileImporterFactoryDescription", "LensFile conformant with the ulens specification")
```

<a id="sym-852826"></a>

## ULensFileImporterFactory::FactoryCanImport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 33 · function

```
bool ULensFileImporterFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 33–37

```
35 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
36 Возвращает Extension.Compare(TEXT("ulens"), ESearchCase::IgnoreCase) == 0
```

<a id="sym-852827"></a>

## ULensFileImporterFactory::FactoryCreateText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 39 · function

```
UObject * ULensFileImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 39–67

```
41 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
43 Объявляет — ULensFile* LensFile = nullptr;
45 Объявляет — FJsonObjectWrapper JsonWrapper;
46 Если (JsonWrapper.JsonObjectFromString(Buffer))
48   Объявляет — bool bLoadedSuccesfully = true;
50   Объявляет — const FLensFileExchange LensFileExchange{ JsonWrapper.JsonObject.ToSharedRef(), bLoadedSuccesfully, Warn };
52   Если (bLoadedSuccesfully)
54     Записывает в LensFile значение NewObject<ULensFile>(InParent, InName, Flags | RF_Transactional)
55     Вызывает LensFileExchange.PopulateLensFile(*LensFile)
57     Если (LensFile->AssetImportData != nullptr)
59       Вызывает LensFile->AssetImportData->Update(GetCurrentFilename())
64 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, LensFile)
66 Возвращает LensFile
```

<a id="sym-852828"></a>

## ULensFileImporterFactory::CanReimport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 69 · function

```
bool ULensFileImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 69–88

```
71 Если (ULensFile* LensFile = Cast<ULensFile>(Obj))
73   Если (LensFile->AssetImportData != nullptr)
75     Вызывает LensFile->AssetImportData->ExtractFilenames(OutFilenames)
77   Иначе
79     Вызывает OutFilenames.Add(FString{})
82   Возвращает true
84 Иначе
86   Возвращает false
```

<a id="sym-852829"></a>

## ULensFileImporterFactory::SetReimportPaths

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 90 · function

```
void ULensFileImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 90–104

```
92 Если (NewReimportPaths.IsEmpty())
94   Завершает вызов без значения
97 Если (ULensFile* LensFile = Cast<ULensFile>(Obj))
99   Если (FactoryCanImport(NewReimportPaths[0]))
101     Вызывает LensFile->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-852830"></a>

## ULensFileImporterFactory::Reimport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.cpp, строка 106 · function

```
EReimportResult::Type ULensFileImporterFactory::Reimport(UObject * Obj)
```

AST · строки 106–145

```
108 Если (ULensFile* LensFile = Cast<ULensFile>(Obj))
111   Объявляет — const FString Filename = LensFile->AssetImportData->GetFirstFilename();
112   Если (Filename.Len() == 0 || IFileManager::Get().FileSize(*Filename) == INDEX_NONE)
114     Возвращает EReimportResult::Failed
117   Объявляет — bool bImportCancelled = false;
118   Если (ImportObject(LensFile->GetClass(), LensFile->GetOuter(), *LensFile->GetName(), RF_Public | RF_Standalone, Filename, nullptr, bImportCancelled))
120     Вызывает LensFile->AssetImportData->Update(Filename)
122     Если (LensFile->GetOuter())
124       Вызывает LensFile->GetOuter()->MarkPackageDirty()
127     Вызывает LensFile->MarkPackageDirty()
129     Возвращает EReimportResult::Succeeded
131   Иначе
133     Если (bImportCancelled)
135       Возвращает EReimportResult::Cancelled
137     Иначе
139       Возвращает EReimportResult::Failed
144 Возвращает EReimportResult::Failed
```

<a id="sym-852831"></a>

## ULensFileImporterFactory::ULensFileImporterFactory

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 18 · prototype

```
ULensFileImporterFactory::ULensFileImporterFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0853.md#sym-852824)

<a id="sym-852832"></a>

## ULensFileImporterFactory::GetToolTip

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 23 · prototype

```
FText ULensFileImporterFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852825)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-852833"></a>

## ULensFileImporterFactory::FactoryCanImport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 24 · prototype

```
bool ULensFileImporterFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0853.md#sym-852826)

<a id="sym-852834"></a>

## ULensFileImporterFactory::FactoryCreateText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 25 · prototype

```
UObject * ULensFileImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0853.md#sym-852827)

<a id="sym-852835"></a>

## ULensFileImporterFactory::CanReimport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 29 · prototype

```
bool ULensFileImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0853.md#sym-852828)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-852836"></a>

## ULensFileImporterFactory::SetReimportPaths

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 30 · prototype

```
void ULensFileImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0853.md#sym-852829)

<a id="sym-852837"></a>

## ULensFileImporterFactory::Reimport

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 31 · prototype

```
EReimportResult::Type ULensFileImporterFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0853.md#sym-852830)

<a id="sym-852838"></a>

## ULensFileImporterFactory::GetFactoryObject

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/Factories/LensFileImporterFactory.h, строка 33 · function

```
TObjectPtr<UObject> * ULensFileImporterFactory::GetFactoryObject() const
```

Применяет унарный оператор & к GCMark и возвращает результат.

AST · строки 33–36

```
35 Возвращает &GCMark
```

<a id="sym-852839"></a>

## FLensInfoExchange::FLensInfoExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 16 · function

```
FLensInfoExchange::FLensInfoExchange(const ULensFile * LensFile)
```

AST · строки 16–32

```
18 Если (LensFile == nullptr)
20   Завершает вызов без значения
23 Объявляет — const FLensInfo& LensInfo = LensFile->LensInfo;
25 Записывает в SerialNumber значение *LensInfo.LensSerialNumber
26 Записывает в ModelName значение *LensInfo.LensModelName
28 Если (const ULensModel* LensModelObject = LensInfo.LensModel->GetDefaultObject<ULensModel>())
30   Записывает в DistortionModel значение LensModelObject->GetShortModelName()
```

<a id="sym-852840"></a>

## FLensFileMetadata::FLensFileMetadata

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 34 · function

```
FLensFileMetadata::FLensFileMetadata(const ULensFile * LensFile)
```

AST · строки 34–57

```
35 Инициализирует — : LensInfo{ LensFile }
37 Записывает в Type значение FLensFileExchange::LensFileType
38 Записывает в Version значение FLensFileExchange::LensFileVersion
40 Если (LensFile == nullptr)
42   Завершает вызов без значения
46 Записывает в Name значение *LensFile->GetName()
49 Вызывает UserMetadata.Reserve(LensFile->UserMetadata.Num())
50 Перебор — for (const TPair<FString, FString>& UserMetadataPair : LensFile->UserMetadata)
52   Объявляет — FLensFileUserMetadataEntry UserMetadataEntry;
53   Записывает в UserMetadataEntry.Name значение *UserMetadataPair.Key
54   Записывает в UserMetadataEntry.Value значение *UserMetadataPair.Value
55   Вызывает UserMetadata.Add(UserMetadataEntry)
```

<a id="sym-852841"></a>

## FLensFileParameterTableRow::FLensFileParameterTableRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 59 · function

```
FLensFileParameterTableRow::FLensFileParameterTableRow(int32 NumHeaders)
```

Передаёт управление Values.Reserve с аргументами NumHeaders. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Values.Reserve(NumHeaders)
```

<a id="sym-852842"></a>

## FLensFileParameterTableImporter::ConvertToParameterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 64 · function

```
bool FLensFileParameterTableImporter::ConvertToParameterTable(FLensFileParameterTable & OutParamterTable,FFeedbackContext * InWarn) const
```

AST · строки 64–116

```
66 Записывает в OutParamterTable.ParameterName значение ParameterName
69 Объявляет — TArray<FString> HeaderTokens;
70 Вызывает Header.ParseIntoArrayWS(HeaderTokens, TEXT(","))
72 Объявляет — const int32 NumHeaders = HeaderTokens.Num();
74 Вызывает OutParamterTable.Header.Reserve(NumHeaders)
75 Перебор — for (const FString& HeaderToken : HeaderTokens)
77   Вызывает OutParamterTable.Header.Add(*HeaderToken)
81 Объявляет — TArray<FString> DataRowTokens;
82 Вызывает Data.ParseIntoArray(DataRowTokens, TEXT(";"), 1)
85 Вызывает OutParamterTable.Data.Reserve(NumHeaders * DataRowTokens.Num())
89 Перебор — for (const FString& DataRowToken : DataRowTokens)
91   Объявляет — TArray<FString> DataTokens;
92   Вызывает DataRowToken.ParseIntoArrayWS(DataTokens, TEXT(","))
94   Объявляет — FLensFileParameterTableRow DataRow{ NumHeaders };
96   Перебор — for (const FString& DataToken : DataTokens)
98     Объявляет — float DataValue = 0.0f;
99     Если (LexTryParseString(DataValue, *DataToken))
101       Вызывает DataRow.Values.Add(DataValue)
103     Иначе
105       Вызывает InWarn->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Error converting '%s' value in table '%s'"), *DataToken, *ParameterName.ToString())
112   Вызывает OutParamterTable.Data.Add(DataRow)
115 Возвращает true
```

<a id="sym-852843"></a>

## FLensFileExchange::FLensFileExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 118 · function

```
FLensFileExchange::FLensFileExchange(const ULensFile * LensFile)
```

AST · строки 118–143

```
119 Инициализирует — : Metadata{ LensFile } , FeedbackContext{ nullptr }
122 Если (LensFile == nullptr)
124   Завершает вызов без значения
127 Объявляет — const FLensInfo& LensInfo = LensFile->LensInfo;
128 Объявляет — const FVector2D& Sensor = LensInfo.SensorDimensions;
130 Записывает в SensorDimensions.Width значение Sensor.X
131 Записывает в SensorDimensions.Height значение Sensor.Y
132 Записывает в SensorDimensions.Units значение ELensFileUnit::Millimeters
134 Записывает в ImageDimensions.Width значение LensInfo.ImageDimensions.X
135 Записывает в ImageDimensions.Height значение LensInfo.ImageDimensions.Y
137 Вызывает ExtractFocalLengthTable(LensFile)
138 Вызывает ExtractImageCenterTable(LensFile)
139 Вызывает ExtractNodalOffsetTable(LensFile)
140 Вызывает ExtractEncoderTables(LensFile)
141 Вызывает ExtractDistortionParameters(LensFile)
142 Вызывает ExtractSTMaps(LensFile)
```

<a id="sym-852844"></a>

## FLensFileExchange::FLensFileExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 145 · function

```
FLensFileExchange::FLensFileExchange(const TSharedRef<FJsonObject> & InLensFileJson,bool & bOutIsValidJson,FFeedbackContext * InWarn)
```

AST · строки 145–344

```
146 Инициализирует — : FeedbackContext{ InWarn }
149 Записывает в bOutIsValidJson значение true
151 Объявляет — const int64 CheckFlags = 0;
152 Объявляет — const int64 SkipFlags = 0;
153 Объявляет — const bool bStrictMode = true;
155 Объявляет — const TSharedPtr<FJsonObject>* MetadataJsonObject;
156 Объявляет — const FString MetadataJsonFieldName = FJsonObjectConverter::StandardizeCase(GET_MEMBER_NAME_CHECKED(FLensFileExchange, Metadata).ToString());
157 Если (InLensFileJson->TryGetObjectField(*MetadataJsonFieldName, MetadataJsonObject))
159   Если (FJsonObjectConverter::JsonObjectToUStruct(MetadataJsonObject->ToSharedRef(), &Metadata, CheckFlags, SkipFlags, bStrictMode))
161     Если (Metadata.Type != FLensFileExchange::LensFileType)
163       Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Invalid value for field 'type'. Expected '%s' but got '%s'"), FLensFileExchange::LensFileType, *Metadata.Type.ToString())
167       Записывает в bOutIsValidJson значение false
170     Если (Metadata.Version != FLensFileExchange::LensFileVersion)
173       Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Invalid value for field 'version'. Expected '%s' but got '%s'"), FLensFileExchange::LensFileVersion, *Metadata.Type.ToString())
177       Записывает в bOutIsValidJson значение false
180   Иначе
182     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Error parsing '%s' field"), *MetadataJsonFieldName)
186     Записывает в bOutIsValidJson значение false
189 Иначе
191   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Field '%s' not found"), *MetadataJsonFieldName)
194   Записывает в bOutIsValidJson значение false
197 Если (!bOutIsValidJson)
199   Завершает вызов без значения
202 Объявляет — const TSharedPtr<FJsonObject>* SensorDimensionsJsonObject;
203 Объявляет — const FString SensorDimensionsJsonFieldName = FJsonObjectConverter::StandardizeCase(GET_MEMBER_NAME_CHECKED(FLensFileExchange, SensorDimensions).ToString());
204 Если (InLensFileJson->TryGetObjectField(SensorDimensionsJsonFieldName, SensorDimensionsJsonObject))
206   Если (FJsonObjectConverter::JsonObjectToUStruct(SensorDimensionsJsonObject->ToSharedRef(), &SensorDimensions, CheckFlags, SkipFlags, bStrictMode))
208     Если (SensorDimensions.Units != ELensFileUnit::Millimeters)
210       Вызывает GetFeedbackContext()->Log(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Invalid unit for sensor dimensions"))
213   Иначе
215     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Error parsing '%s' field"), *SensorDimensionsJsonFieldName)
221 Иначе
223   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Field '%s' not found"), *SensorDimensionsJsonFieldName)
227   Записывает в bOutIsValidJson значение false
230 Если (!bOutIsValidJson)
232   Завершает вызов без значения
235 Объявляет — const TSharedPtr<FJsonObject>* ImageDimensionsJsonObject;
236 Объявляет — const FString ImageDimensionsJsonFieldName = FJsonObjectConverter::StandardizeCase(GET_MEMBER_NAME_CHECKED(FLensFileExchange, ImageDimensions).ToString());
237 Если (InLensFileJson->TryGetObjectField(ImageDimensionsJsonFieldName, ImageDimensionsJsonObject))
239   Если (!FJsonObjectConverter::JsonObjectToUStruct(ImageDimensionsJsonObject->ToSharedRef(), &ImageDimensions, CheckFlags, SkipFlags, bStrictMode))
241     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Error parsing '%s' field"), *ImageDimensionsJsonFieldName)
245     Записывает в bOutIsValidJson значение false
248 Иначе
250   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Field '%s' not found"), *ImageDimensionsJsonFieldName)
251   Записывает в bOutIsValidJson значение false
254 Если (!bOutIsValidJson)
256   Завершает вызов без значения
259 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CameraParameterTablesValueArray;
260 Объявляет — const FString CameraParameterTablesJsonFieldName = FJsonObjectConverter::StandardizeCase(GET_MEMBER_NAME_CHECKED(FLensFileExchange, CameraParameterTables).ToString());
261 Если (InLensFileJson->TryGetArrayField(CameraParameterTablesJsonFieldName, CameraParameterTablesValueArray))
263   Вызывает CameraParameterTables.Reserve(CameraParameterTablesValueArray->Num())
265   Перебор — for (const TSharedPtr<FJsonValue>& CameraParameterTableObjectValue : *CameraParameterTablesValueArray)
267     Объявляет — const TSharedPtr<FJsonObject>* ParameterTableJsonObject;
268     Если (CameraParameterTableObjectValue->TryGetObject(ParameterTableJsonObject))
270       Объявляет — FLensFileParameterTableImporter ParameterTableImporter;
271       Если (FJsonObjectConverter::JsonObjectToUStruct(ParameterTableJsonObject->ToSharedRef(), &ParameterTableImporter, CheckFlags, SkipFlags, bStrictMode))
273         Объявляет — FLensFileParameterTable CameraParameterTable;
274         Вызывает ParameterTableImporter.ConvertToParameterTable(CameraParameterTable, GetFeedbackContext())
275         Вызывает CameraParameterTables.Add(CameraParameterTable)
277       Иначе
279         Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Error parsing array entry in '%s' field"), *CameraParameterTablesJsonFieldName)
285     Иначе
287       Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Entries in the '%s' array should be objects"), *CameraParameterTablesJsonFieldName)
294 Иначе
296   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Array field '%s' not found"), *CameraParameterTablesJsonFieldName)
302 Объявляет — const TArray<TSharedPtr<FJsonValue>>* EncoderTablesValueArray;
303 Объявляет — const FString EncoderTablesJsonFieldName = FJsonObjectConverter::StandardizeCase(GET_MEMBER_NAME_CHECKED(FLensFileExchange, EncoderTables).ToString());
304 Если (InLensFileJson->TryGetArrayField(EncoderTablesJsonFieldName, EncoderTablesValueArray))
306   Вызывает EncoderTables.Reserve(EncoderTablesValueArray->Num())
308   Перебор — for (const TSharedPtr<FJsonValue>& EncoderTableObjectValue : *EncoderTablesValueArray)
310     Объявляет — const TSharedPtr<FJsonObject>* EncoderTableJsonObject;
311     Если (EncoderTableObjectValue->TryGetObject(EncoderTableJsonObject))
313       Объявляет — FLensFileParameterTableImporter EncoderTableImporter;
314       Если (FJsonObjectConverter::JsonObjectToUStruct(EncoderTableJsonObject->ToSharedRef(), &EncoderTableImporter, CheckFlags, SkipFlags, bStrictMode))
316         Объявляет — FLensFileParameterTable EncoderTable;
317         Вызывает EncoderTableImporter.ConvertToParameterTable(EncoderTable, GetFeedbackContext())
318         Вызывает EncoderTables.Add(EncoderTable)
320       Иначе
322         Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Error parsing array entry in '%s' field"), *EncoderTablesJsonFieldName)
328     Иначе
330       Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Entries in the '%s' array should be objects"), *EncoderTablesJsonFieldName)
337 Иначе
339   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Array field '%s' not found"), *EncoderTablesJsonFieldName)
```

<a id="sym-852845"></a>

## FLensFileExchange::PopulateLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 346 · function

```
bool FLensFileExchange::PopulateLensFile(ULensFile & OutLensFile) const
```

AST · строки 346–408

```
348 Объявляет — FLensInfo& LensInfo = OutLensFile.LensInfo;
350 Объявляет — const USphericalLensModel* SphericalLensModel = USphericalLensModel::StaticClass()->GetDefaultObject<USphericalLensModel>();
351 Объявляет — const bool bIsSphericalLensModel = Metadata.LensInfo.DistortionModel == SphericalLensModel->GetShortModelName();
352 Если (bIsSphericalLensModel)
354   Записывает в LensInfo.LensModel значение USphericalLensModel::StaticClass()
356 Иначе
358   Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Error, TEXT("Only %s is supported at the moment"), *SphericalLensModel->GetShortModelName().ToString())
362   Возвращает false
365 Записывает в LensInfo.LensModelName значение Metadata.LensInfo.ModelName.ToString()
366 Записывает в LensInfo.LensSerialNumber значение Metadata.LensInfo.SerialNumber.ToString()
369 Записывает в LensInfo.SensorDimensions.X значение SensorDimensions.Width
370 Записывает в LensInfo.SensorDimensions.Y значение SensorDimensions.Height
372 Записывает в LensInfo.ImageDimensions.X значение ImageDimensions.Width
373 Записывает в LensInfo.ImageDimensions.Y значение ImageDimensions.Height
375 Перебор — for (const FLensFileParameterTable& CameraParameterTable : CameraParameterTables)
377   Если (CameraParameterTable.ParameterName == GET_MEMBER_NAME_CHECKED(ULensFile, FocalLengthTable))
379     Вызывает PopulateFocalLengthTable(OutLensFile, CameraParameterTable)
381   Иначе
381     Если (CameraParameterTable.ParameterName == GET_MEMBER_NAME_CHECKED(ULensFile, ImageCenterTable))
383       Вызывает PopulateImageCenterTable(OutLensFile, CameraParameterTable)
385     Иначе
385       Если (CameraParameterTable.ParameterName == GET_MEMBER_NAME_CHECKED(ULensFile, DistortionTable))
387         Вызывает PopulateDistortionTable(OutLensFile, CameraParameterTable)
389       Иначе
389         Если (CameraParameterTable.ParameterName == GET_MEMBER_NAME_CHECKED(ULensFile, NodalOffsetTable))
391           Вызывает PopulateNodalOffsetTable(OutLensFile, CameraParameterTable)
395 Перебор — for (const FLensFileParameterTable& EncoderTable : EncoderTables)
397   Если (EncoderTable.ParameterName == GET_MEMBER_NAME_CHECKED(FEncodersTable, Focus))
399     Вызывает PopulateEncoderTable(OutLensFile.EncodersTable.Focus, EncoderTable, FocusEncoderHeaderName, FocusCMHeaderName)
401   Иначе
401     Если (EncoderTable.ParameterName == GET_MEMBER_NAME_CHECKED(FEncodersTable, Iris))
403       Вызывает PopulateEncoderTable(OutLensFile.EncodersTable.Iris, EncoderTable, IrisEncoderHeaderName, IrisFstopHeaderName)
407 Возвращает true
```

<a id="sym-852846"></a>

## FLensFileExchange::ExtractFocalLengthTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 410 · function

```
void FLensFileExchange::ExtractFocalLengthTable(const ULensFile * LensFile)
```

AST · строки 410–446

```
413 Объявляет — FLensFileParameterTable FocalLengthParametersTable;
414 Записывает в FocalLengthParametersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(ULensFile, FocalLengthTable)
415 Записывает в FocalLengthParametersTable.Header значение { FocusEncoderHeaderName, ZoomEncoderHeaderName, FocalLengthFxHeaderName, FocalLengthFyHeaderName }
417 Объявляет — const FFocalLengthTable& LensFileFocalLengthTable = LensFile->FocalLengthTable;
419 Цикл — for (int32 FocusPointIndex = 0; FocusPointIndex < LensFileFocalLengthTable.GetFocusPointNum(); ++FocusPointIndex)
421   Объявляет — const FFocalLengthFocusPoint& FocalLengthFocusPoint = LensFileFocalLengthTable.FocusPoints[FocusPointIndex];
422   Объявляет — const float Focus = FocalLengthFocusPoint.GetFocus();
424   Цикл — for (int32 FocalLengthInfoIndex = 0; FocalLengthInfoIndex < FocalLengthFocusPoint.GetNumPoints(); ++FocalLengthInfoIndex)
426     Объявляет — FFocalLengthInfo FocalLengthInfo;
427     Если (FocalLengthFocusPoint.GetValue(FocalLengthInfoIndex, FocalLengthInfo))
429       Объявляет — const float Zoom = FocalLengthFocusPoint.GetZoom(FocalLengthInfoIndex);
430       Объявляет — const float Fx = FocalLengthInfo.FxFy.X;
431       Объявляет — const float Fy = FocalLengthInfo.FxFy.Y;
433       Объявляет — FLensFileParameterTableRow DataRow{ FocalLengthParametersTable.Header.Num() };
435       Вызывает DataRow.Values.Add(Focus)
436       Вызывает DataRow.Values.Add(Zoom)
437       Вызывает DataRow.Values.Add(Fx)
438       Вызывает DataRow.Values.Add(Fy)
440       Вызывает FocalLengthParametersTable.Data.Add(DataRow)
445 Вызывает CameraParameterTables.Add(FocalLengthParametersTable)
```

<a id="sym-852847"></a>

## FLensFileExchange::ExtractImageCenterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 448 · function

```
void FLensFileExchange::ExtractImageCenterTable(const ULensFile * LensFile)
```

AST · строки 448–485

```
451 Объявляет — FLensFileParameterTable ImageCenterParametersTable;
452 Записывает в ImageCenterParametersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(ULensFile, ImageCenterTable)
453 Записывает в ImageCenterParametersTable.Header значение { FocusEncoderHeaderName, ZoomEncoderHeaderName, ImageCenterCxHeaderName, ImageCenterCyHeaderName }
455 Объявляет — const FImageCenterTable& LensFileImageCenterTable = LensFile->ImageCenterTable;
457 Цикл — for (int32 ImageCenterFocusPointIndex = 0; ImageCenterFocusPointIndex < LensFileImageCenterTable.GetFocusPointNum(); ++ImageCenterFocusPointIndex)
459   Объявляет — const FImageCenterFocusPoint& ImageCenterFocusPoint = LensFileImageCenterTable.FocusPoints[ImageCenterFocusPointIndex];
460   Объявляет — const float Focus = ImageCenterFocusPoint.GetFocus();
462   Цикл — for (int32 ImageCenterInfoIndex = 0; ImageCenterInfoIndex < ImageCenterFocusPoint.GetNumPoints(); ++ImageCenterInfoIndex)
464     Объявляет — const float Zoom = ImageCenterFocusPoint.GetZoom(ImageCenterInfoIndex);
466     Объявляет — FImageCenterInfo ImageCenterInfo;
467     Если (ImageCenterFocusPoint.GetPoint(Zoom, ImageCenterInfo))
469       Объявляет — const float Cx = ImageCenterInfo.PrincipalPoint.X;
470       Объявляет — const float Cy = ImageCenterInfo.PrincipalPoint.Y;
472       Объявляет — FLensFileParameterTableRow DataRow{ ImageCenterParametersTable.Header.Num() };
474       Вызывает DataRow.Values.Add(Focus)
475       Вызывает DataRow.Values.Add(Zoom)
476       Вызывает DataRow.Values.Add(Cx)
477       Вызывает DataRow.Values.Add(Cy)
479       Вызывает ImageCenterParametersTable.Data.Add(DataRow)
484 Вызывает CameraParameterTables.Add(ImageCenterParametersTable)
```

<a id="sym-852848"></a>

## FLensFileExchange::ExtractNodalOffsetTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 487 · function

```
void FLensFileExchange::ExtractNodalOffsetTable(const ULensFile * LensFile)
```

AST · строки 487–542

```
490 Объявляет — FLensFileParameterTable NodalOffsetParametersTable;
491 Записывает в NodalOffsetParametersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(ULensFile, NodalOffsetTable)
492 Записывает в NodalOffsetParametersTable.Header значение { FocusEncoderHeaderName, ZoomEncoderHeaderName, NodalOffsetQxHeaderName, NodalOffsetQyHeaderName, NodalOffsetQzHeaderName, NodalOffsetQwHeaderName, NodalOffsetTxHeaderName, NodalOffsetTyHeaderName, NodalOffsetTzHeaderName }
504 Объявляет — const FNodalOffsetTable& LensFileNodalOffsetTable = LensFile->NodalOffsetTable;
506 Цикл — for (int32 NodalOffsetFocusPointIndex = 0; NodalOffsetFocusPointIndex < LensFileNodalOffsetTable.GetFocusPointNum(); ++NodalOffsetFocusPointIndex)
508   Объявляет — const FNodalOffsetFocusPoint& NodalOffsetFocusPoint = LensFileNodalOffsetTable.FocusPoints[NodalOffsetFocusPointIndex];
509   Объявляет — const float Focus = NodalOffsetFocusPoint.GetFocus();
511   Цикл — for (int32 NodalOffsetPointIndex = 0; NodalOffsetPointIndex < NodalOffsetFocusPoint.GetNumPoints(); ++NodalOffsetPointIndex)
513     Объявляет — const float Zoom = NodalOffsetFocusPoint.GetZoom(NodalOffsetPointIndex);
515     Объявляет — FNodalPointOffset NodalOffsetInfo;
516     Если (NodalOffsetFocusPoint.GetPoint(Zoom, NodalOffsetInfo))
518       Объявляет — FTransform NodalOffsetTransform{ NodalOffsetInfo.RotationOffset, NodalOffsetInfo.LocationOffset };
519       Вызывает FOpenCVHelper::ConvertUnrealToOpenCV(NodalOffsetTransform)
521       Объявляет — const FQuat RotationOffset = NodalOffsetTransform.GetRotation();
522       Объявляет — const FVector LocationOffset = NodalOffsetTransform.GetTranslation();
524       Объявляет — FLensFileParameterTableRow DataRow{ NodalOffsetParametersTable.Header.Num() };
526       Вызывает DataRow.Values.Add(Focus)
527       Вызывает DataRow.Values.Add(Zoom)
528       Вызывает DataRow.Values.Add(RotationOffset.X)
529       Вызывает DataRow.Values.Add(RotationOffset.Y)
530       Вызывает DataRow.Values.Add(RotationOffset.Z)
531       Вызывает DataRow.Values.Add(RotationOffset.W)
532       Вызывает DataRow.Values.Add(LocationOffset.X)
533       Вызывает DataRow.Values.Add(LocationOffset.Y)
534       Вызывает DataRow.Values.Add(LocationOffset.Z)
536       Вызывает NodalOffsetParametersTable.Data.Add(DataRow)
541 Вызывает CameraParameterTables.Add(NodalOffsetParametersTable)
```

<a id="sym-852849"></a>

## FLensFileExchange::ExtractEncoderTables

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 544 · function

```
void FLensFileExchange::ExtractEncoderTables(const ULensFile * LensFile)
```

AST · строки 544–589

```
547 Объявляет — FLensFileParameterTable FocusEncordersTable;
548 Объявляет — FLensFileParameterTable IrisEncodersTable;
550 Записывает в FocusEncordersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(FEncodersTable, Focus)
551 Записывает в FocusEncordersTable.Header значение { FocusEncoderHeaderName, FocusCMHeaderName }
553 Записывает в IrisEncodersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(FEncodersTable, Iris)
554 Записывает в IrisEncodersTable.Header значение { IrisEncoderHeaderName, IrisFstopHeaderName }
556 Объявляет — const FEncodersTable& LensFileEncodersTable = LensFile->EncodersTable;
558 Вызывает FocusEncordersTable.Data.Reserve(LensFileEncodersTable.GetNumFocusPoints() * 2)
559 Вызывает IrisEncodersTable.Data.Reserve(LensFileEncodersTable.GetNumIrisPoints() * 2)
561 Цикл — for (int32 FocusPointIndex = 0; FocusPointIndex < LensFileEncodersTable.GetNumFocusPoints(); ++FocusPointIndex)
563   Объявляет — const float FocusInput = LensFileEncodersTable.GetFocusInput(FocusPointIndex);
564   Объявляет — const float FocusValue = LensFileEncodersTable.GetFocusValue(FocusPointIndex);
566   Объявляет — FLensFileParameterTableRow DataRow{ FocusEncordersTable.Header.Num() };
568   Вызывает DataRow.Values.Add(FocusInput)
569   Вызывает DataRow.Values.Add(FocusValue)
571   Вызывает FocusEncordersTable.Data.Add(DataRow)
574 Цикл — for (int32 IrisPointIndex = 0; IrisPointIndex < LensFileEncodersTable.GetNumIrisPoints(); ++IrisPointIndex)
576   Объявляет — const float IrisInput = LensFileEncodersTable.GetIrisInput(IrisPointIndex);
577   Объявляет — const float IrisValue = LensFileEncodersTable.GetIrisValue(IrisPointIndex);
579   Объявляет — FLensFileParameterTableRow DataRow{ IrisEncodersTable.Header.Num() };
581   Вызывает DataRow.Values.Add(IrisInput)
582   Вызывает DataRow.Values.Add(IrisValue)
584   Вызывает IrisEncodersTable.Data.Add(DataRow)
587 Вызывает EncoderTables.Add(FocusEncordersTable)
588 Вызывает EncoderTables.Add(IrisEncodersTable)
```

<a id="sym-852850"></a>

## FLensFileExchange::ExtractDistortionParameters

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 591 · function

```
void FLensFileExchange::ExtractDistortionParameters(const ULensFile * LensFile)
```

AST · строки 591–651

```
594 Объявляет — FLensFileParameterTable DistortionParametersTable;
595 Записывает в DistortionParametersTable.ParameterName значение GET_MEMBER_NAME_CHECKED(ULensFile, DistortionTable)
597 Если (const ULensModel* LensModelObject = LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>())
599   Объявляет — const int32 NumDistortionParams = LensModelObject->GetNumParameters();
600   Вызывает DistortionParametersTable.Header.Reserve(NumDistortionParams + 2)
603   Вызывает DistortionParametersTable.Header.Add(FocusEncoderHeaderName)
604   Вызывает DistortionParametersTable.Header.Add(ZoomEncoderHeaderName)
606   Перебор — for (const FText& ParamName : LensModelObject->GetParameterDisplayNames())
608     Вызывает DistortionParametersTable.Header.Add(*ParamName.ToString())
611   Объявляет — const FDistortionTable& LensFileDistortionTable = LensFile->DistortionTable;
612   Вызывает DistortionParametersTable.Data.Reserve(LensFileDistortionTable.GetFocusPointNum())
614   Цикл — for (int32 DistortionFocusPointIndex = 0; DistortionFocusPointIndex < LensFileDistortionTable.GetFocusPointNum(); ++DistortionFocusPointIndex)
616     Объявляет — const FDistortionFocusPoint& DistortionFocusPoint = LensFileDistortionTable.FocusPoints[DistortionFocusPointIndex];
617     Объявляет — const float Focus = DistortionFocusPoint.GetFocus();
619     Цикл — for (int32 DistortionPointIndex = 0; DistortionPointIndex < DistortionFocusPoint.GetNumPoints(); ++DistortionPointIndex)
621       Объявляет — const float Zoom = DistortionFocusPoint.GetZoom(DistortionPointIndex);
623       Объявляет — FDistortionInfo DistortionInfo;
624       Если (DistortionFocusPoint.GetPoint(Zoom, DistortionInfo))
626         Если (DistortionInfo.Parameters.Num() == NumDistortionParams)
628           Объявляет — FLensFileParameterTableRow DataRow{ DistortionParametersTable.Header.Num() };
631           Вызывает DataRow.Values.Add(Focus)
632           Вызывает DataRow.Values.Add(Zoom)
634           Перебор — for (const float ParamValue : DistortionInfo.Parameters)
636             Вызывает DataRow.Values.Add(ParamValue)
639           Вызывает DistortionParametersTable.Data.Add(DataRow)
641         Иначе
643           Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "Expected %d parameters for zoom %f but only %d are available.", NumDistortionParams, Zoom, DistortionInfo.Parameters.Num())
650 Вызывает CameraParameterTables.Add(DistortionParametersTable)
```

<a id="sym-852851"></a>

## FLensFileExchange::ExtractSTMaps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 653 · function

```
void FLensFileExchange::ExtractSTMaps(const ULensFile * LensFile)
```

AST · строки 653–660

```
655 Если (LensFile->STMapTable.GetFocusPointNum() > 0)
658   Вызывает UE_LOGF(LogCameraCalibrationEditor, Warning, "STMaps are not yet supported when exporting a LensFile")
```

<a id="sym-852852"></a>

## FLensFileExchange::PopulateFocalLengthTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 662 · function

```
void FLensFileExchange::PopulateFocalLengthTable(ULensFile & OutLensFile,const FLensFileParameterTable & InFocalLengthTable) const
```

AST · строки 662–710

```
664 Объявляет — const int32 NumHeaders = InFocalLengthTable.Header.Num();
666 Цикл — for (int32 DataRowIndex = 0; DataRowIndex < InFocalLengthTable.Data.Num(); ++DataRowIndex)
668   Объявляет — const FLensFileParameterTableRow& DataRow = InFocalLengthTable.Data[DataRowIndex];
669   Объявляет — const int32 NumDataValues = DataRow.Values.Num();
671   Если (NumDataValues == NumHeaders)
673     Объявляет — float Focus = 0.0f;
674     Объявляет — float Zoom = 0.0f;
675     Объявляет — FVector2D FxFy = FVector2D::ZeroVector;
677     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
679       Объявляет — const FName& HeaderName = InFocalLengthTable.Header[HeaderIndex];
680       Объявляет — const float Value = DataRow.Values[HeaderIndex];
682       Если (HeaderName == FocusEncoderHeaderName)
684         Записывает в Focus значение Value
686       Иначе
686         Если (HeaderName == ZoomEncoderHeaderName)
688           Записывает в Zoom значение Value
690         Иначе
690           Если (HeaderName == FocalLengthFxHeaderName)
692             Записывает в FxFy.X значение Value
694           Иначе
694             Если (HeaderName == FocalLengthFyHeaderName)
696               Записывает в FxFy.Y значение Value
700     Вызывает OutLensFile.AddFocalLengthPoint(Focus, Zoom, FFocalLengthInfo{ FxFy })
702   Иначе
704     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Number of values in row %d of table '%s' doesn't match with the number of headers. Expected %d values but got %d. Skipping line."), DataRowIndex, *InFocalLengthTable.ParameterName.ToString(), NumHeaders, NumDataValues)
```

<a id="sym-852853"></a>

## FLensFileExchange::PopulateImageCenterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 712 · function

```
void FLensFileExchange::PopulateImageCenterTable(ULensFile & OutLensFile,const FLensFileParameterTable & InImageCenterTable) const
```

AST · строки 712–760

```
714 Объявляет — const int32 NumHeaders = InImageCenterTable.Header.Num();
716 Цикл — for (int32 DataRowIndex = 0; DataRowIndex < InImageCenterTable.Data.Num(); ++DataRowIndex)
718   Объявляет — const FLensFileParameterTableRow& DataRow = InImageCenterTable.Data[DataRowIndex];
719   Объявляет — const int32 NumDataValues = DataRow.Values.Num();
721   Если (NumDataValues == NumHeaders)
723     Объявляет — float Focus = 0.0f;
724     Объявляет — float Zoom = 0.0f;
725     Объявляет — FVector2D FxFy = FVector2D::ZeroVector;
727     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
729       Объявляет — const FName& HeaderName = InImageCenterTable.Header[HeaderIndex];
730       Объявляет — const float Value = DataRow.Values[HeaderIndex];
732       Если (HeaderName == FocusEncoderHeaderName)
734         Записывает в Focus значение Value
736       Иначе
736         Если (HeaderName == ZoomEncoderHeaderName)
738           Записывает в Zoom значение Value
740         Иначе
740           Если (HeaderName == ImageCenterCxHeaderName)
742             Записывает в FxFy.X значение Value
744           Иначе
744             Если (HeaderName == ImageCenterCyHeaderName)
746               Записывает в FxFy.Y значение Value
750     Вызывает OutLensFile.AddImageCenterPoint(Focus, Zoom, FImageCenterInfo{ FxFy })
752   Иначе
754     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Number of values in row %d of table '%s' doesn't match with the number of headers. Expected %d values but got %d. Skipping line."), DataRowIndex, *InImageCenterTable.ParameterName.ToString(), NumHeaders, NumDataValues)
```

<a id="sym-852854"></a>

## FLensFileExchange::PopulateNodalOffsetTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 762 · function

```
void FLensFileExchange::PopulateNodalOffsetTable(ULensFile & OutLensFile,const FLensFileParameterTable & InNodalOffsetTable) const
```

AST · строки 762–841

```
764 Объявляет — const int32 NumHeaders = InNodalOffsetTable.Header.Num();
766 Цикл — for (int32 DataRowIndex = 0; DataRowIndex < InNodalOffsetTable.Data.Num(); ++DataRowIndex)
768   Объявляет — const FLensFileParameterTableRow& DataRow = InNodalOffsetTable.Data[DataRowIndex];
769   Объявляет — const int32 NumDataValues = DataRow.Values.Num();
771   Если (NumDataValues == NumHeaders)
773     Объявляет — float Focus = 0.0f;
774     Объявляет — float Zoom = 0.0f;
775     Объявляет — FQuat RotationOffset;
776     Объявляет — FVector LocationOffset;
778     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
780       Объявляет — const FName& HeaderName = InNodalOffsetTable.Header[HeaderIndex];
781       Объявляет — const float Value = DataRow.Values[HeaderIndex];
783       Если (HeaderName == FocusEncoderHeaderName)
785         Записывает в Focus значение Value
787       Иначе
787         Если (HeaderName == ZoomEncoderHeaderName)
789           Записывает в Zoom значение Value
791         Иначе
791           Если (HeaderName == NodalOffsetQxHeaderName)
793             Записывает в RotationOffset.X значение Value
795           Иначе
795             Если (HeaderName == NodalOffsetQyHeaderName)
797               Записывает в RotationOffset.Y значение Value
799             Иначе
799               Если (HeaderName == NodalOffsetQzHeaderName)
801                 Записывает в RotationOffset.Z значение Value
803               Иначе
803                 Если (HeaderName == NodalOffsetQwHeaderName)
805                   Записывает в RotationOffset.W значение Value
807                 Иначе
807                   Если (HeaderName == NodalOffsetTxHeaderName)
809                     Записывает в LocationOffset.X значение Value
811                   Иначе
811                     Если (HeaderName == NodalOffsetTyHeaderName)
813                       Записывает в LocationOffset.Y значение Value
815                     Иначе
815                       Если (HeaderName == NodalOffsetTzHeaderName)
817                         Записывает в LocationOffset.Z значение Value
821     Объявляет — FTransform NodalOffsetTransform{ RotationOffset, LocationOffset };
823     Если (Metadata.NodalOffsetCoordinateSystem == ENodalOffsetCoordinateSystem::OpenCV)
825       Вызывает FOpenCVHelper::ConvertOpenCVToUnreal(NodalOffsetTransform)
828     Объявляет — FNodalPointOffset NodalPointOffset;
829     Записывает в NodalPointOffset.LocationOffset значение NodalOffsetTransform.GetLocation()
830     Записывает в NodalPointOffset.RotationOffset значение NodalOffsetTransform.GetRotation()
831     Вызывает OutLensFile.AddNodalOffsetPoint(Focus, Zoom, NodalPointOffset)
833   Иначе
835     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Number of values in row %d of table '%s' doesn't match with the number of headers. Expected %d values but got %d. Skipping line."), DataRowIndex, *InNodalOffsetTable.ParameterName.ToString(), NumHeaders, NumDataValues)
```

<a id="sym-852855"></a>

## FLensFileExchange::PopulateDistortionTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 843 · function

```
void FLensFileExchange::PopulateDistortionTable(ULensFile & OutLensFile,const FLensFileParameterTable & InDistortionTable) const
```

AST · строки 843–890

```
845 Объявляет — const int32 NumHeaders = InDistortionTable.Header.Num();
847 Цикл — for (int32 DataRowIndex = 0; DataRowIndex < InDistortionTable.Data.Num(); ++DataRowIndex)
849   Объявляет — const FLensFileParameterTableRow& DataRow = InDistortionTable.Data[DataRowIndex];
850   Объявляет — const int32 NumDataValues = DataRow.Values.Num();
852   Если (NumDataValues == NumHeaders)
854     Объявляет — float Focus = 0.0f;
855     Объявляет — float Zoom = 0.0f;
856     Объявляет — TArray<float> DistortionParams;
858     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
860       Объявляет — const FName& HeaderName = InDistortionTable.Header[HeaderIndex];
861       Объявляет — const float Value = DataRow.Values[HeaderIndex];
863       Если (HeaderName == FocusEncoderHeaderName)
865         Записывает в Focus значение Value
867       Иначе
867         Если (HeaderName == ZoomEncoderHeaderName)
869           Записывает в Zoom значение Value
871         Иначе
874           Вызывает DistortionParams.Add(Value)
878     Объявляет — FDistortionInfo DistortionInfo;
879     Записывает в DistortionInfo.Parameters значение DistortionParams
880     Вызывает OutLensFile.DistortionTable.AddPoint(Focus, Zoom, DistortionInfo, OutLensFile.InputTolerance, false)
882   Иначе
884     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Number of values in row %d of table '%s' doesn't match with the number of headers. Expected %d values but got %d. Skipping line."), DataRowIndex, *InDistortionTable.ParameterName.ToString(), NumHeaders, NumDataValues)
```

<a id="sym-852856"></a>

## FLensFileExchange::PopulateEncoderTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 892 · function

```
void FLensFileExchange::PopulateEncoderTable(FRichCurve & OutCurve,const FLensFileParameterTable & InEncoderTable,const TCHAR * InputHeaderName,const TCHAR * OutputHeaderName) const
```

AST · строки 892–931

```
894 Объявляет — const int32 NumHeaders = InEncoderTable.Header.Num();
896 Цикл — for (int32 DataRowIndex = 0; DataRowIndex < InEncoderTable.Data.Num(); ++DataRowIndex)
898   Объявляет — const FLensFileParameterTableRow& DataRow = InEncoderTable.Data[DataRowIndex];
899   Объявляет — const int32 NumDataValues = DataRow.Values.Num();
901   Если (NumDataValues == NumHeaders)
903     Объявляет — float Input = 0.0f;
904     Объявляет — float Output = 0.0f;
906     Цикл — for (int32 HeaderIndex = 0; HeaderIndex < NumHeaders; ++HeaderIndex)
908       Объявляет — const FName& HeaderName = InEncoderTable.Header[HeaderIndex];
909       Объявляет — const float Value = DataRow.Values[HeaderIndex];
911       Если (HeaderName == InputHeaderName)
913         Записывает в Input значение Value
915       Иначе
915         Если (HeaderName == OutputHeaderName)
917           Записывает в Output значение Value
921     Вызывает OutCurve.AddKey(Input, Output)
923   Иначе
925     Вызывает GetFeedbackContext()->CategorizedLogf(LogCameraCalibrationEditor.GetCategoryName(), ELogVerbosity::Warning, TEXT("Number of values in row %d of table '%s' doesn't match with the number of headers. Expected %d values but got %d. Skipping line."), DataRowIndex, *InEncoderTable.ParameterName.ToString(), NumHeaders, NumDataValues)
```

<a id="sym-852857"></a>

## FLensFileExchange::GetFeedbackContext

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.cpp, строка 933 · function

```
FFeedbackContext * FLensFileExchange::GetFeedbackContext() const
```

Выбирает возвращаемое выражение по условию FeedbackContext. При истинном условии вычисляется FeedbackContext, при ложном — GWarn.

AST · строки 933–936

```
935 Возвращает FeedbackContext ? FeedbackContext : GWarn
```

<a id="sym-852858"></a>

## FLensInfoExchange::FLensInfoExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 28 · prototype

```
FLensInfoExchange::FLensInfoExchange(const class ULensFile * LensFile=nullptr)
```

[Разбор связанной реализации](symbols-0853.md#sym-852839)

<a id="sym-852859"></a>

## FLensFileMetadata::FLensFileMetadata

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 57 · prototype

```
FLensFileMetadata::FLensFileMetadata(const class ULensFile * LensFile=nullptr)
```

[Разбор связанной реализации](symbols-0853.md#sym-852840)

<a id="sym-852860"></a>

## FLensFileParameterTableRow::FLensFileParameterTableRow

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 117 · prototype

```
FLensFileParameterTableRow::FLensFileParameterTableRow(int32 InNumHeaders=0)
```

[Разбор связанной реализации](symbols-0853.md#sym-852841)

<a id="sym-852861"></a>

## FLensFileParameterTableImporter::ConvertToParameterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 152 · prototype

```
bool FLensFileParameterTableImporter::ConvertToParameterTable(struct FLensFileParameterTable & OutParamterTable,class FFeedbackContext * InWarn) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852842)

<a id="sym-852862"></a>

## FLensFileExchange::FLensFileExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 160 · prototype

```
FLensFileExchange::FLensFileExchange(const class ULensFile * LensFile=nullptr)
```

[Разбор связанной реализации](symbols-0853.md#sym-852843)

<a id="sym-852863"></a>

## FLensFileExchange::FLensFileExchange

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 162 · prototype

```
FLensFileExchange::FLensFileExchange(const TSharedRef<class FJsonObject> & InLensFileJson,bool & bOutIsValidJson,class FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0853.md#sym-852844)

<a id="sym-852864"></a>

## FLensFileExchange::PopulateLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 164 · prototype

```
bool FLensFileExchange::PopulateLensFile(class ULensFile & LensFile) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852845)

<a id="sym-852865"></a>

## FLensFileExchange::GetFeedbackContext

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 209 · prototype

```
FFeedbackContext * FLensFileExchange::GetFeedbackContext() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852857)

<a id="sym-852866"></a>

## FLensFileExchange::ExtractFocalLengthTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 211 · prototype

```
void FLensFileExchange::ExtractFocalLengthTable(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852846)

<a id="sym-852867"></a>

## FLensFileExchange::ExtractImageCenterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 212 · prototype

```
void FLensFileExchange::ExtractImageCenterTable(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852847)

<a id="sym-852868"></a>

## FLensFileExchange::ExtractNodalOffsetTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 213 · prototype

```
void FLensFileExchange::ExtractNodalOffsetTable(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852848)

<a id="sym-852869"></a>

## FLensFileExchange::ExtractEncoderTables

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 214 · prototype

```
void FLensFileExchange::ExtractEncoderTables(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852849)

<a id="sym-852870"></a>

## FLensFileExchange::ExtractDistortionParameters

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 215 · prototype

```
void FLensFileExchange::ExtractDistortionParameters(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852850)

<a id="sym-852871"></a>

## FLensFileExchange::ExtractSTMaps

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 216 · prototype

```
void FLensFileExchange::ExtractSTMaps(const class ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852851)

<a id="sym-852872"></a>

## FLensFileExchange::PopulateFocalLengthTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 218 · prototype

```
void FLensFileExchange::PopulateFocalLengthTable(class ULensFile & OutLensFile,const FLensFileParameterTable & FocalLengthTable) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852852)

<a id="sym-852873"></a>

## FLensFileExchange::PopulateImageCenterTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 219 · prototype

```
void FLensFileExchange::PopulateImageCenterTable(class ULensFile & OutLensFile,const FLensFileParameterTable & InImageCenterTable) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852853)

<a id="sym-852874"></a>

## FLensFileExchange::PopulateNodalOffsetTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 220 · prototype

```
void FLensFileExchange::PopulateNodalOffsetTable(class ULensFile & OutLensFile,const FLensFileParameterTable & InNodalOffsetTable) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852854)

<a id="sym-852875"></a>

## FLensFileExchange::PopulateDistortionTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 221 · prototype

```
void FLensFileExchange::PopulateDistortionTable(class ULensFile & OutLensFile,const FLensFileParameterTable & InDistortionTable) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852855)

<a id="sym-852876"></a>

## FLensFileExchange::PopulateEncoderTable

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/LensFileExchangeFormat.h, строка 222 · prototype

```
void FLensFileExchange::PopulateEncoderTable(struct FRichCurve & OutCurve,const FLensFileParameterTable & InEncoderTable,const TCHAR * InputHeaderName,const TCHAR * OutputHeaderName) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852856)

<a id="sym-852877"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTestCameraCalibration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-852878"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::GetSolverFlagString

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 30 · function

```
FString UE::Private::CameraCalibration::AutomatedTests::Logging::GetSolverFlagString(const TOptional<bool> & Flag)
```

AST · строки 30–37

```
32 Если (Flag.IsSet() && Flag.GetValue())
34   Возвращает TEXT("true")
36 Возвращает TEXT("false")
```

<a id="sym-852879"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::LogDistortionParameters

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 39 · function

```
void UE::Private::CameraCalibration::AutomatedTests::Logging::LogDistortionParameters(const TArray<float> & DistortionParameters)
```

AST · строки 39–51

```
41 Если (ensure(DistortionParameters.Num() == 5))
43   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "\t\t(%lf, %lf, %lf, %lf, %lf)", DistortionParameters[0], // K1 DistortionParameters[1], // K2 DistortionParameters[3], // P1 DistortionParameters[4], // P2 DistortionParameters[2] // K3 )
```

<a id="sym-852880"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::LogPoses

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 53 · function

```
void UE::Private::CameraCalibration::AutomatedTests::Logging::LogPoses(const TArray<FTransform> & Poses)
```

AST · строки 53–65

```
55 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
57   Объявляет — const FTransform& Pose = Poses[PoseIndex];
58   Объявляет — const FVector Location = Pose.GetTranslation();
59   Объявляет — const FRotator Rotation = Pose.GetRotation().Rotator();
61   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Pose %d:", PoseIndex)
62   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "\t\tLocation: (%lf, %lf, %lf)", Location.X, Location.Y, Location.Z)
63   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "\t\tRotation: (%lf, %lf, %lf)", Rotation.Roll, Rotation.Pitch, Rotation.Yaw)
```

<a id="sym-852881"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::LogPoses

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 67 · function

```
void UE::Private::CameraCalibration::AutomatedTests::Logging::LogPoses(const TArray<FLocationRotation> & Poses)
```

AST · строки 67–77

```
69 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
71   Объявляет — const FLocationRotation& Pose = Poses[PoseIndex];
73   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Pose %d:", PoseIndex)
74   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "\t\tLocation: (%lf, %lf, %lf)", Pose.Location.X, Pose.Location.Y, Pose.Location.Z)
75   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "\t\tRotation: (%lf, %lf, %lf)", Pose.Rotation.Roll, Pose.Rotation.Pitch, Pose.Rotation.Yaw)
```

<a id="sym-852882"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::LogTestDescription

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 79 · function

```
void UE::Private::CameraCalibration::AutomatedTests::Logging::LogTestDescription(const FCalibrationTest & Test)
```

AST · строки 79–132

```
81 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Test #%d:", Test.TestIndex)
83 Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
85 Если (Test.DatasetPath.IsEmpty())
87   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Camera Profile:")
88   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Sensor Dimensions: (%.3lfmm x %.3lfmm)", Test.CameraProfile.SensorSize.X, Test.CameraProfile.SensorSize.Y)
89   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Image Resolution: (%d, %d)", Test.CameraProfile.ImageSize.X, Test.CameraProfile.ImageSize.Y)
91   Объявляет — const FVector2D FxFyInPixels = Test.CameraProfile.GetFxFyInPixels();
92   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Focal Length: %lf mm (%lf pixels)", Test.CameraProfile.FocalLengthInMM, FxFyInPixels.X)
94   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Image Center: (%lf, %lf)", Test.CameraProfile.ImageCenter.X, Test.CameraProfile.ImageCenter.Y)
96   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Distortion Parameters:")
97   Вызывает LogDistortionParameters(Test.CameraProfile.DistortionParameters)
99   Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
101   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Checkerboard Profile:")
102   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Checkerboard Dimensions: %d columns by %d rows", Test.CheckerboardProfile.CheckerboardDimensions.X, Test.CheckerboardProfile.CheckerboardDimensions.Y)
103   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Checkerboard Square Size: %.2lfcm", Test.CheckerboardProfile.SquareSize)
105   Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
107   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Camera Poses:")
108   Вызывает LogPoses(Test.CameraPoses)
110   Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
112   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Checkerboard Poses:")
113   Вызывает LogPoses(Test.CheckerboardPoses)
115 Иначе
117   Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Using dataset: %ls", *Test.DatasetPath)
120 Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
122 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Solver Settings:")
123 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Focal Length Guess: %lf mm", Test.SolverSettings.FocalLengthGuess)
124 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Image Center Guess: (%lf, %lf)", Test.SolverSettings.ImageCenterGuess.X, Test.SolverSettings.ImageCenterGuess.Y)
125 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Use Intrinsic Guess: %ls", *GetSolverFlagString(Test.SolverSettings.bUseIntrinsicGuess))
126 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Use Extrinsic Guess: %ls", *GetSolverFlagString(Test.SolverSettings.bUseExtrinsicGuess))
127 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Fix Focal Length: %ls", *GetSolverFlagString(Test.SolverSettings.bFixFocalLength))
128 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Fix Image Center: %ls", *GetSolverFlagString(Test.SolverSettings.bFixPrincipalPoint))
129 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Fix Extrinsics: %ls", *GetSolverFlagString(Test.SolverSettings.bFixExtrinsics))
130 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Fix Distortion: %ls", *GetSolverFlagString(Test.SolverSettings.bFixDistortion))
131 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Fix Aspect Ratio: %ls", *GetSolverFlagString(Test.SolverSettings.bFixAspectRatio))
```

<a id="sym-852883"></a>

## UE::Private::CameraCalibration::AutomatedTests::Logging::LogCalibrationResult

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 134 · function

```
void UE::Private::CameraCalibration::AutomatedTests::Logging::LogCalibrationResult(const FDistortionCalibrationResult & Result,double FocalLengthInMM)
```

AST · строки 134–149

```
136 Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
137 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Calibration Result:")
138 Вызывает UE_LOGF(LogTestCameraCalibration, Log, " ")
139 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "FxFy: (%lf, %lf) pixels (%lf mm)", Result.FocalLength.FxFy.X, Result.FocalLength.FxFy.Y, FocalLengthInMM)
140 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Image Center: (%lf, %lf)", Result.ImageCenter.PrincipalPoint.X, Result.ImageCenter.PrincipalPoint.Y)
142 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Distortion Parameters:")
143 Вызывает LogDistortionParameters(Result.Parameters.Parameters)
145 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "Camera Poses:")
146 Вызывает LogPoses(Result.CameraPoses)
148 Вызывает UE_LOGF(LogTestCameraCalibration, Log, "RMSE: %.9lf", Result.ReprojectionError)
```

<a id="sym-852884"></a>

## UE::Private::CameraCalibration::AutomatedTests::TestDistortionCalibration

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 152 · function

```
void UE::Private::CameraCalibration::AutomatedTests::TestDistortionCalibration(FAutomationTestBase & Test)
```

AST · строки 152–404

```
154 Объявляет — const UTestCameraCalibrationSettings* TestSettings = GetDefault<UTestCameraCalibrationSettings>();
157 Объявляет — ECalibrationFlags SolverFlags = ECalibrationFlags::None;
158 Если (TestSettings->bUseCameraIntrinsicGuess)
160   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess)
162 Если (TestSettings->bUseCameraExtrinsicGuess)
164   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseExtrinsicGuess)
166 Если (TestSettings->bFixFocalLength)
168   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixFocalLength)
170 Если (TestSettings->bFixImageCenter)
172   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint)
174 Если (TestSettings->bFixExtrinsics)
176   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixExtrinsics)
178 Если (TestSettings->bFixDistortion)
180   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixDistortion)
188 Объявляет — const FIntPoint ImageSize = TestSettings->ImageSize;
189 Объявляет — const float SensorWidth = TestSettings->SensorDimensions.X;
192 Объявляет — const double TrueFocalLength = TestSettings->FocalLength;
193 Объявляет — const double TrueFocalLengthPixels = (TrueFocalLength / SensorWidth) * ImageSize.X;
194 Объявляет — const FVector2D TrueFxFy = FVector2D(TrueFocalLengthPixels, TrueFocalLengthPixels);
196 Объявляет — const FVector2D ImageCenter = FVector2D((ImageSize.X - 1) * 0.5, (ImageSize.Y - 1) * 0.5);
199 Объявляет — const FTransform TrueCameraPose = TestSettings->CameraTransform;
202 Объявляет — const FSphericalDistortionParameters SphericalParams = TestSettings->SphericalDistortionParameters;
203 Объявляет — const TArray<float> DistortionParameters = { SphericalParams.K1, SphericalParams.K2, SphericalParams.P1, SphericalParams.P2, SphericalParams.K3 };
208 Объявляет — TArray<TArray<FVector>> ObjectPoints;
209 Объявляет — TArray<TArray<FVector2f>> ImagePoints;
210 Объявляет — TArray<FTransform> TrueCameraPoses;
211 Объявляет — TArray<FTransform> EstimatedCameraPoses;
213 Объявляет — TArray<FVector> Points3d;
219 Объявляет — const double DistanceFromCamera = TestSettings->CalibratorDistanceFromCamera;
220 Объявляет — const double SquareSize = TestSettings->CheckerboardSquareSize;
223 Объявляет — const FIntPoint CheckerboardCornerDimensions = TestSettings->CheckerboardDimensions - FIntPoint(1, 1);
226 Объявляет — const double TopLeftCornerX = -(TestSettings->CheckerboardDimensions.X * 0.5 * SquareSize) + SquareSize;
227 Объявляет — const double TopLeftCornerY = (TestSettings->CheckerboardDimensions.Y * 0.5 * SquareSize) - SquareSize;
229 Цикл — for (int32 RowIndex = 0; RowIndex < CheckerboardCornerDimensions.Y; ++RowIndex)
231   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerboardCornerDimensions.X; ++ColumnIndex)
233     Объявляет — const double Y = TopLeftCornerX + (SquareSize * ColumnIndex);
234     Объявляет — const double Z = TopLeftCornerY - (SquareSize * RowIndex);
235     Вызывает Points3d.Add(FVector(DistanceFromCamera, Y, Z))
243 Объявляет — double StartRotation = 0.0;
244 Объявляет — double StartTranslation = 0.0;
245 Объявляет — double RotationStep = 0.0;
246 Объявляет — double TranslationStep = 0.0;
247 Если (TestSettings->NumCameraViews > 1)
249   Записывает в StartRotation значение 30.0
250   Записывает в StartTranslation значение TestSettings->CalibratorDistanceFromCamera * 0.6
252   Записывает в RotationStep значение (StartRotation * 2) / (TestSettings->NumCameraViews - 1)
253   Записывает в TranslationStep значение (StartTranslation * 2) / (TestSettings->NumCameraViews - 1)
257 Цикл — for (int32 ViewIndex = 0; ViewIndex < TestSettings->NumCameraViews; ++ViewIndex)
259   Объявляет — const FVector ViewTranslation = FVector(0, StartTranslation - (TranslationStep * ViewIndex), 0);
260   Объявляет — const FRotator ViewRotation = FRotator(0, -StartRotation + (RotationStep * ViewIndex), 0);
262   Объявляет — FTransform CameraMotion = FTransform::Identity;
263   Вызывает CameraMotion.SetTranslation(ViewTranslation)
264   Вызывает CameraMotion.SetRotation(ViewRotation.Quaternion())
266   Объявляет — FTransform CameraPoseForView = CameraMotion * TrueCameraPose;
267   Объявляет — FTransform EstimatedCameraPoseForView = CameraMotion * TestSettings->EstimatedCameraTransform;
269   Объявляет — TArray<FVector2f> Points2d;
270   Объявляет — bool bResult = FOpenCVHelper::ProjectPoints(Points3d, TrueFxFy, ImageCenter, DistortionParameters, CameraPoseForView, Points2d);
271   Если (!bResult)
273     Вызывает Test.AddError(TEXT("Project Points failed. Test could not be completed"))
274     Завершает вызов без значения
277   Вызывает ObjectPoints.Add(Points3d)
278   Вызывает ImagePoints.Add(Points2d)
279   Вызывает TrueCameraPoses.Add(CameraPoseForView)
280   Вызывает EstimatedCameraPoses.Add(EstimatedCameraPoseForView)
289 Объявляет — TArray<FObjectPoints> NoisyObjectPoints;
290 Вызывает NoisyObjectPoints.Reserve(ObjectPoints.Num())
291 Перебор — for (const TArray<FVector>& Object : ObjectPoints)
293   Объявляет — FObjectPoints NoisyPoints;
294   Вызывает NoisyPoints.Points.Reserve(Object.Num())
296   Объявляет — const double NoiseScale = TestSettings->ObjectPointNoiseScale;
297   Объявляет — const double NoiseX = (FMath::SRand() - 0.5) * (NoiseScale * 2);
298   Объявляет — const double NoiseY = (FMath::SRand() - 0.5) * (NoiseScale * 2);
299   Объявляет — const double NoiseZ = (FMath::SRand() - 0.5) * (NoiseScale * 2);
301   Перебор — for (const FVector& Point : Object)
303     Вызывает NoisyPoints.Points.Add(Point + FVector(NoiseX, NoiseY, NoiseZ))
306   Вызывает NoisyObjectPoints.Add(NoisyPoints)
311 Объявляет — TArray<FImagePoints> NoisyImagePoints;
312 Вызывает NoisyImagePoints.Reserve(ImagePoints.Num())
313 Перебор — for (const TArray<FVector2f>& Image : ImagePoints)
315   Объявляет — FImagePoints NoisyPoints;
316   Вызывает NoisyPoints.Points.Reserve(Image.Num())
319   Перебор — for (const FVector2f& Point : Image)
321     Объявляет — const double NoiseScale = TestSettings->ImagePointNoiseScale;
322     Объявляет — const double NoiseX = (FMath::SRand() - 0.5) * (NoiseScale * 2);
323     Объявляет — const double NoiseY = (FMath::SRand() - 0.5) * (NoiseScale * 2);
325     Объявляет — const FVector2f PointWithNoise = Point + FVector2f(NoiseX, NoiseY);
326     Вызывает NoisyPoints.Points.Add(FVector2D(PointWithNoise.X, PointWithNoise.Y))
329   Вызывает NoisyImagePoints.Add(NoisyPoints)
340 Объявляет — constexpr float PixelAspect = 1.0f;
342 Объявляет — FVector2D CalibratedFxFy = TrueFxFy;
343 Если (TestSettings->bUseCameraIntrinsicGuess)
345   Объявляет — const double EstimatedFocalLength = TestSettings->EstimatedFocalLength;
346   Объявляет — const double EstimatedFocalLengthPixels = (EstimatedFocalLength / SensorWidth) * ImageSize.X;
347   Записывает в CalibratedFxFy значение FVector2D(EstimatedFocalLengthPixels, EstimatedFocalLengthPixels)
350 Объявляет — FVector2D CalibratedImageCenter = ImageCenter;
351 Объявляет — TArray<float> DistortionGuess;
353 Объявляет — ULensDistortionSolverOpenCV* TestSolver = NewObject<ULensDistortionSolverOpenCV>();
355 Объявляет — TArray<FTransform> TargetPoses;
357 Объявляет — FDistortionCalibrationResult Result = TestSolver->Solve( NoisyObjectPoints, NoisyImagePoints, ImageSize, CalibratedFxFy, CalibratedImageCenter, DistortionGuess, EstimatedCameraPoses, TargetPoses, USphericalLensModel::StaticClass(), PixelAspect, SolverFlags );
375 Вызывает Test.AddInfo(TEXT("Ground-Truth Image Properties:"))
376 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tImage Dimensions: (%d, %d)"), TestSettings->ImageSize.X, TestSettings->ImageSize.Y))
377 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tSensor Dimensions: (%f, %f)"), TestSettings->SensorDimensions.X, TestSettings->SensorDimensions.Y))
379 Вызывает Test.AddInfo(TEXT("Ground-Truth Camera Intrinsics:"))
380 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tFocal Length: %lf mm (%lf pixels)"), TrueFocalLength, TrueFxFy.X))
381 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tImage Center: (%lf, %lf)"), ImageCenter.X, ImageCenter.Y))
383 Вызывает Test.AddInfo(TEXT("Ground-Truth Distortion Coefficients:"))
384 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK1: %f"), SphericalParams.K1))
385 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK2: %f"), SphericalParams.K2))
386 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK3: %f"), SphericalParams.K3))
387 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tP1: %f"), SphericalParams.P1))
388 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tP2: %f"), SphericalParams.P2))
390 Вызывает Test.AddInfo(TEXT("\n"))
391 Вызывает Test.AddInfo(FString::Printf(TEXT("Result RMS Error: %lf"), Result.ReprojectionError))
392 Вызывает Test.AddInfo(TEXT("\n"))
394 Вызывает Test.AddInfo(TEXT("Calibrated Camera Intrinsics:"))
395 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tFocal Length: %lf mm (%lf pixels)"), (Result.FocalLength.FxFy.X / ImageSize.X)* SensorWidth, Result.FocalLength.FxFy.X))
396 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tImage Center: (%lf, %lf)"), Result.ImageCenter.PrincipalPoint.X, Result.ImageCenter.PrincipalPoint.Y))
398 Вызывает Test.AddInfo(TEXT("Calibrated Distortion Coefficients:"))
399 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK1: %f"), Result.Parameters.Parameters[0]))
400 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK2: %f"), Result.Parameters.Parameters[1]))
401 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tK3: %f"), Result.Parameters.Parameters[2]))
402 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tP1: %f"), Result.Parameters.Parameters[3]))
403 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\tP2: %f"), Result.Parameters.Parameters[4]))
```

<a id="sym-852885"></a>

## UE::Private::CameraCalibration::AutomatedTests::TestNodalOffsetCalibration

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 406 · function

```
void UE::Private::CameraCalibration::AutomatedTests::TestNodalOffsetCalibration(FAutomationTestBase & Test)
```

AST · строки 406–545

```
408 Объявляет — const UTestCameraCalibrationSettings* TestSettings = GetDefault<UTestCameraCalibrationSettings>();
415 Объявляет — const FIntPoint ImageSize = TestSettings->ImageSize;
416 Объявляет — const float SensorWidth = TestSettings->SensorDimensions.X;
419 Объявляет — const double TrueFocalLength = TestSettings->FocalLength;
420 Объявляет — const double TrueFocalLengthPixels = (TrueFocalLength / SensorWidth) * ImageSize.X;
421 Объявляет — const FVector2D TrueFxFy = FVector2D(TrueFocalLengthPixels, TrueFocalLengthPixels);
423 Объявляет — const FVector2D ImageCenter = FVector2D((ImageSize.X - 1) * 0.5, (ImageSize.Y - 1) * 0.5);
426 Объявляет — const FTransform TrueCameraPose = TestSettings->CameraTransform;
429 Объявляет — const FSphericalDistortionParameters SphericalParams = TestSettings->SphericalDistortionParameters;
430 Объявляет — const TArray<float> DistortionParameters = { SphericalParams.K1, SphericalParams.K2, SphericalParams.P1, SphericalParams.P2, SphericalParams.K3 };
435 Объявляет — const double DistanceFromCamera = TestSettings->CalibratorDistanceFromCamera;
436 Объявляет — const double SquareSize = TestSettings->CheckerboardSquareSize;
439 Объявляет — const FIntPoint CheckerboardCornerDimensions = TestSettings->CheckerboardDimensions - FIntPoint(1, 1);
442 Объявляет — const double TopLeftCornerX = -(TestSettings->CheckerboardDimensions.X * 0.5 * SquareSize) + SquareSize;
443 Объявляет — const double TopLeftCornerY = (TestSettings->CheckerboardDimensions.Y * 0.5 * SquareSize) - SquareSize;
445 Объявляет — TArray<FVector> ObjectPoints;
446 Цикл — for (int32 RowIndex = 0; RowIndex < CheckerboardCornerDimensions.Y; ++RowIndex)
448   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerboardCornerDimensions.X; ++ColumnIndex)
450     Объявляет — const double Y = TopLeftCornerX + (SquareSize * ColumnIndex);
451     Объявляет — const double Z = TopLeftCornerY - (SquareSize * RowIndex);
452     Вызывает ObjectPoints.Add(FVector(DistanceFromCamera, Y, Z))
456 Объявляет — TArray<FVector2f> ImagePoints;
457 Объявляет — bool bResult = FOpenCVHelper::ProjectPoints(ObjectPoints, TrueFxFy, ImageCenter, DistortionParameters, TrueCameraPose, ImagePoints);
458 Если (!bResult)
460   Вызывает Test.AddError(TEXT("Project Points failed. Test could not be completed"))
461   Завершает вызов без значения
468 Объявляет — FTransform PerfectCameraPoseResult;
469 Вызывает FOpenCVHelper::SolvePnP(ObjectPoints, ImagePoints, TrueFxFy, ImageCenter, DistortionParameters, PerfectCameraPoseResult)
477 Объявляет — TArray<FVector> NoisyObjectPoints;
478 Вызывает NoisyObjectPoints.Reserve(ObjectPoints.Num())
480 Объявляет — const double NoiseScale = TestSettings->ObjectPointNoiseScale;
481 Объявляет — const double NoiseX = (FMath::SRand() - 0.5) * (NoiseScale * 2);
482 Объявляет — const double NoiseY = (FMath::SRand() - 0.5) * (NoiseScale * 2);
483 Объявляет — const double NoiseZ = (FMath::SRand() - 0.5) * (NoiseScale * 2);
485 Перебор — for (const FVector& Point : ObjectPoints)
487   Вызывает NoisyObjectPoints.Add(Point + FVector(NoiseX, NoiseY, NoiseZ))
493 Объявляет — TArray<FVector2f> NoisyImagePoints;
494 Вызывает NoisyImagePoints.Reserve(ImagePoints.Num())
495 Перебор — for (const FVector2f& Point : ImagePoints)
497   Объявляет — const double NoiseScale = TestSettings->ImagePointNoiseScale;
498   Объявляет — const double NoiseX = (FMath::SRand() - 0.5) * (NoiseScale * 2);
499   Объявляет — const double NoiseY = (FMath::SRand() - 0.5) * (NoiseScale * 2);
501   Вызывает NoisyImagePoints.Add(Point + FVector2f(NoiseX, NoiseY))
508 Объявляет — const double EstimatedFocalLength = TestSettings->EstimatedFocalLength;
509 Объявляет — const double EstimatedFocalLengthPixels = (EstimatedFocalLength / SensorWidth) * ImageSize.X;
510 Объявляет — const FVector2D EstimatedFxFy = FVector2D(EstimatedFocalLengthPixels, EstimatedFocalLengthPixels);
512 Объявляет — FTransform ImperfectCameraPoseResult;
513 Вызывает FOpenCVHelper::SolvePnP(NoisyObjectPoints, NoisyImagePoints, EstimatedFxFy, ImageCenter, DistortionParameters, ImperfectCameraPoseResult)
520 Вызывает Test.AddInfo(TEXT("Ground-Truth Camera Pose"))
521 Объявляет — const FVector Translation = TrueCameraPose.GetTranslation();
522 Объявляет — const FRotator Rotator = TrueCameraPose.GetRotation().Rotator();
524 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tTranslation: (%lf, %lf, %lf)"), Translation.X, Translation.Y, Translation.Z))
525 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tRotation:    (%lf, %lf, %lf)"), Rotator.Roll, Rotator.Pitch, Rotator.Yaw))
529 Вызывает Test.AddInfo(TEXT("Perfectly Solved Camera Pose"))
530 Объявляет — const FVector Translation = PerfectCameraPoseResult.GetTranslation();
531 Объявляет — const FRotator Rotator = PerfectCameraPoseResult.GetRotation().Rotator();
533 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tTranslation: (%lf, %lf, %lf)"), Translation.X, Translation.Y, Translation.Z))
534 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tRotation:    (%lf, %lf, %lf)"), Rotator.Roll, Rotator.Pitch, Rotator.Yaw))
538 Вызывает Test.AddInfo(TEXT("Imperfectly Solved Camera Pose"))
539 Объявляет — const FVector Translation = ImperfectCameraPoseResult.GetTranslation();
540 Объявляет — const FRotator Rotator = ImperfectCameraPoseResult.GetRotation().Rotator();
542 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tTranslation: (%lf, %lf, %lf)"), Translation.X, Translation.Y, Translation.Z))
543 Вызывает Test.AddInfo(FString::Printf(TEXT("\t\t\t\tRotation:    (%lf, %lf, %lf)"), Rotator.Roll, Rotator.Pitch, Rotator.Yaw))
```

<a id="sym-852886"></a>

## UE::Private::CameraCalibration::AutomatedTests::CopyDefaultsFromBase

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 547 · function

```
void UE::Private::CameraCalibration::AutomatedTests::CopyDefaultsFromBase(const UStruct * StructDef,void * TestStruct,void * BaseStruct,void * DefaultsStruct)
```

AST · строки 547–578

```
550 Цикл — for (TFieldIterator<FProperty> PropIt(StructDef); PropIt; ++PropIt)
552   Объявляет — FProperty* Property = *PropIt;
555   Если (Property->IsA<FStructProperty>())
557     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
559     Объявляет — void* TmpTestValue = Property->ContainerPtrToValuePtr<uint8>(TestStruct);
560     Объявляет — void* TmpBaseValue = Property->ContainerPtrToValuePtr<uint8>(BaseStruct);
561     Объявляет — void* TmpDefaultValue = Property->ContainerPtrToValuePtr<uint8>(DefaultsStruct);
563     Вызывает CopyDefaultsFromBase(StructProperty->Struct, TmpTestValue, TmpBaseValue, TmpDefaultValue)
565   Иначе
569     Объявляет — void* TestValue = Property->ContainerPtrToValuePtr<uint8>(TestStruct);
570     Объявляет — void* DefaultValue = Property->ContainerPtrToValuePtr<uint8>(DefaultsStruct);
571     Если (Property->Identical(TestValue, DefaultValue, PPF_None))
573       Объявляет — void* ValueToCopy = Property->ContainerPtrToValuePtr<uint8>(BaseStruct);
574       Вызывает Property->SetValue_InContainer(TestStruct, ValueToCopy)
```

<a id="sym-852887"></a>

## UE::Private::CameraCalibration::AutomatedTests::LoadCalibrationTestsFromFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 580 · function

```
void UE::Private::CameraCalibration::AutomatedTests::LoadCalibrationTestsFromFile(const FString FileName,FCalibrationTestSet & TestSet)
```

AST · строки 580–617

```
582 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FileName)))
584   Объявляет — TSharedRef< TJsonReader<UTF8CHAR> > JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(FileReader.Get());
586   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
587   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
589     Если (FJsonObjectConverter::JsonObjectToUStruct<FCalibrationTestSet>(JsonObject.ToSharedRef(), &TestSet))
591       Объявляет — FCalibrationTest DefaultCalibrationTest;
592       Перебор — for (FCalibrationTest& TestStruct : TestSet.Tests)
595         Объявляет — const int32 BaseTestIndex = TestStruct.BaseTestIndex;
596         Если (BaseTestIndex >= 0)
598           Объявляет — FCalibrationTest* BaseTestPtr = TestSet.Tests.FindByPredicate([BaseTestIndex](const FCalibrationTest& TestStruct) { return TestStruct.TestIndex == BaseTestIndex; });
599           Вызывает CopyDefaultsFromBase(FCalibrationTest::StaticStruct(), &TestStruct, BaseTestPtr, &DefaultCalibrationTest)
603     Иначе
605       Вызывает UE_LOGF(LogTestCameraCalibration, Error, "Failed to convert json object to Calibration Test Set structure.")
608   Иначе
610     Вызывает UE_LOGF(LogTestCameraCalibration, Error, "Failed to deserialize json file. Check that it is properly formatted.")
613 Иначе
615   Вызывает UE_LOGF(LogTestCameraCalibration, Error, "Failed to read test filename")
```

<a id="sym-852888"></a>

## UE::Private::CameraCalibration::AutomatedTests::LoadCalibrationTestsFromFile::__anond012a1860102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 598 · function

```
UE::Private::CameraCalibration::AutomatedTests::LoadCalibrationTestsFromFile::__anond012a1860102(const FCalibrationTest& TestStruct)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [BaseTestIndex]
598 Возвращает TestStruct.TestIndex == BaseTestIndex
```

<a id="sym-852889"></a>

## UE::Private::CameraCalibration::AutomatedTests::LoadDatasetFromFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 619 · function

```
void UE::Private::CameraCalibration::AutomatedTests::LoadDatasetFromFile(FCalibrationTest & CalibrationTest,TArray<FObjectPoints> & ObjectPoints,TArray<FImagePoints> & ImagePoints)
```

AST · строки 619–671

```
622 Если (FPaths::IsRelative(CalibrationTest.DatasetPath))
624   Записывает в CalibrationTest.DatasetPath значение FPaths::ProjectContentDir() / CalibrationTest.DatasetPath
628 Объявляет — TArray<FString> FoundFiles;
629 Объявляет — const FString FileExtension = TEXT(".json");
630 Вызывает IFileManager::Get().FindFiles(FoundFiles, *CalibrationTest.DatasetPath, *FileExtension)
633 Если (FoundFiles.Num() < 1)
635   Вызывает UE_LOGF(LogTestCameraCalibration, Error, "The following dataset had no json files to import: %ls", *CalibrationTest.DatasetPath)
636   Завершает вызов без значения
639 Перебор — for (const FString& File : FoundFiles)
641   Объявляет — const FString JsonFileName = CalibrationTest.DatasetPath / File;
644   Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*JsonFileName)))
646     Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
649     Объявляет — TSharedPtr<FJsonObject> JsonData = MakeShared<FJsonObject>();
650     Если (FJsonSerializer::Deserialize(JsonReader, JsonData))
652       Объявляет — FCalibrationDatasetImage LoadedDataset;
653       Если (FJsonObjectConverter::JsonObjectToUStruct<FCalibrationDatasetImage>(JsonData.ToSharedRef(), &LoadedDataset))
656         Объявляет — FObjectPoints Point3d;
657         Записывает в Point3d.Points значение LoadedDataset.Points3d
659         Объявляет — FImagePoints Points2d;
660         Записывает в Points2d.Points значение LoadedDataset.Points2d
662         Вызывает ObjectPoints.Add(Point3d)
663         Вызывает ImagePoints.Add(Points2d)
666         Записывает в CalibrationTest.CameraProfile.ImageSize значение FIntPoint(LoadedDataset.ImageWidth, LoadedDataset.ImageHeight)
```

<a id="sym-852890"></a>

## UE::Private::CameraCalibration::AutomatedTests::GenerateCalibratorPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 673 · function

```
void UE::Private::CameraCalibration::AutomatedTests::GenerateCalibratorPoints(const FCheckerboardProfile & CheckerboardProfile,const TArray<FTransform> & CheckerboardPoses,TArray<FObjectPoints> & OutCheckerboardPoints)
```

AST · строки 673–710

```
675 Вызывает OutCheckerboardPoints.Empty()
676 Вызывает OutCheckerboardPoints.Reserve(CheckerboardPoses.Num())
678 Объявляет — const FIntPoint CheckerboardCornerDimensions = CheckerboardProfile.GetCornerDimensions();
679 Объявляет — const int32 NumInnerCorners = CheckerboardCornerDimensions.X * CheckerboardCornerDimensions.Y;
682 Объявляет — FObjectPoints CheckerboardPointsAtOrigin;
685 Объявляет — const double TopLeftCornerX = 0.0 - (CheckerboardProfile.CheckerboardDimensions.X * 0.5 * CheckerboardProfile.SquareSize) + CheckerboardProfile.SquareSize;
686 Объявляет — const double TopLeftCornerY = 0.0 + (CheckerboardProfile.CheckerboardDimensions.Y * 0.5 * CheckerboardProfile.SquareSize) - CheckerboardProfile.SquareSize;
688 Цикл — for (int32 RowIndex = 0; RowIndex < CheckerboardCornerDimensions.Y; ++RowIndex)
690   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerboardCornerDimensions.X; ++ColumnIndex)
692     Объявляет — const double Y = TopLeftCornerX + (CheckerboardProfile.SquareSize * ColumnIndex);
693     Объявляет — const double Z = TopLeftCornerY - (CheckerboardProfile.SquareSize * RowIndex);
694     Вызывает CheckerboardPointsAtOrigin.Points.Add(FVector(0, Y, Z))
699 Перебор — for (const FTransform& Pose : CheckerboardPoses)
701   Объявляет — FObjectPoints CheckerboardPoints;
702   Вызывает CheckerboardPoints.Points.Reserve(NumInnerCorners)
703   Перебор — for (const FVector& Point : CheckerboardPointsAtOrigin.Points)
705     Вызывает CheckerboardPoints.Points.Add(Pose.TransformPosition(Point))
708   Вызывает OutCheckerboardPoints.Add(CheckerboardPoints)
```

<a id="sym-852891"></a>

## UE::Private::CameraCalibration::AutomatedTests::ProjectCalibratorPoints

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 712 · function

```
bool UE::Private::CameraCalibration::AutomatedTests::ProjectCalibratorPoints(const FCameraProfile & CameraProfile,const TArray<FTransform> & CameraPoses,const TArray<FObjectPoints> & CalibratorPoints,TArray<FImagePoints> & OutImagePoints)
```

AST · строки 712–739

```
714 Объявляет — const int32 NumTestImages = CalibratorPoints.Num();
715 Если (NumTestImages != CameraPoses.Num())
717   Возвращает false
720 Вызывает OutImagePoints.Empty()
721 Вызывает OutImagePoints.Reserve(NumTestImages)
723 Цикл — for (int32 ImageIndex = 0; ImageIndex < NumTestImages; ++ImageIndex)
725   Объявляет — const FObjectPoints& CalibratorPointsForImage = CalibratorPoints[ImageIndex];
726   Объявляет — const FTransform& CameraPoseForImage = CameraPoses[ImageIndex];
728   Объявляет — FImagePoints Image;
729   Объявляет — bool bResult = FOpenCVHelper::ProjectPoints(CalibratorPointsForImage.Points, CameraProfile.GetFxFyInPixels(), CameraProfile.ImageCenter, CameraProfile.DistortionParameters, CameraPoseForImage, Image.Points);
730   Если (!bResult)
732     Возвращает false
735   Вызывает OutImagePoints.Add(Image)
738 Возвращает true
```

<a id="sym-852892"></a>

## UE::Private::CameraCalibration::AutomatedTests::DrawDebugCoverage

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 741 · function

```
void UE::Private::CameraCalibration::AutomatedTests::DrawDebugCoverage(const TArray<FImagePoints> & CheckerboardImages,FIntPoint CheckerboardCornerDimensions,FIntPoint ImageSize)
```

AST · строки 741–768

```
743 Объявляет — const UTestCameraCalibrationSettings* TestSettings = GetDefault<UTestCameraCalibrationSettings>();
744 Если (TestSettings->bShowCheckerboardImage)
746   Объявляет — UTexture2D* DebugTexture = UTexture2D::CreateTransient(ImageSize.X, ImageSize.Y, EPixelFormat::PF_B8G8R8A8);
747   Вызывает UE::CameraCalibration::Private::ClearTexture(DebugTexture, FColor::Black)
749   Перебор — for (const FImagePoints& Image : CheckerboardImages)
751     Вызывает FOpenCVHelper::DrawCheckerboardCorners(Image.Points, CheckerboardCornerDimensions, DebugTexture)
754   Объявляет — TSharedRef<SCustomDialog> DebugImageDialog = SNew(SCustomDialog) .UseScrollBox(false) .Content() [ SNew(SImageTexture, DebugTexture) ] .Buttons ({ SCustomDialog::FButton(NSLOCTEXT("TestCameraCalibration", "OkButton", "Ok")), });
766   Вызывает DebugImageDialog->Show()
```

<a id="sym-852893"></a>

## UE::Private::CameraCalibration::AutomatedTests::GetCalibrationFlags

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 770 · function

```
ECalibrationFlags UE::Private::CameraCalibration::AutomatedTests::GetCalibrationFlags(const FSolverSettings & SolverSettings)
```

AST · строки 770–804

```
772 Объявляет — static auto TestOptional = [](const TOptional<bool>& Value) {return Value && *Value; };
774 Объявляет — ECalibrationFlags SolverFlags = ECalibrationFlags::None;
775 Если (TestOptional(SolverSettings.bUseIntrinsicGuess))
777   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseIntrinsicGuess)
779 Если (TestOptional(SolverSettings.bUseExtrinsicGuess))
781   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::UseExtrinsicGuess)
783 Если (TestOptional(SolverSettings.bFixFocalLength))
785   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixFocalLength)
787 Если (TestOptional(SolverSettings.bFixPrincipalPoint))
789   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixPrincipalPoint)
791 Если (TestOptional(SolverSettings.bFixExtrinsics))
793   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixExtrinsics)
795 Если (TestOptional(SolverSettings.bFixDistortion))
797   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixDistortion)
799 Если (TestOptional(SolverSettings.bFixAspectRatio))
801   Вызывает EnumAddFlags(SolverFlags, ECalibrationFlags::FixAspectRatio)
803 Возвращает SolverFlags
```

<a id="sym-852894"></a>

## UE::Private::CameraCalibration::AutomatedTests::GetCalibrationFlags::__anond012a1860202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 772 · function

```
UE::Private::CameraCalibration::AutomatedTests::GetCalibrationFlags::__anond012a1860202(const TOptional<bool>& Value)
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — []
772 Возвращает Value && *Value
```

<a id="sym-852895"></a>

## UE::Private::CameraCalibration::AutomatedTests::TestCameraCalibration

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 806 · function

```
void UE::Private::CameraCalibration::AutomatedTests::TestCameraCalibration(FCalibrationTest & CalibrationTest,bool bLogVerboseTestDescription)
```

AST · строки 806–871

```
808 Если (bLogVerboseTestDescription)
810   Вызывает Logging::LogTestDescription(CalibrationTest)
813 Объявляет — TArray<FObjectPoints> CalibratorPoints3D;
814 Объявляет — TArray<FImagePoints> ImagePoints2D;
817 Если (CalibrationTest.DatasetPath.IsEmpty())
820   Объявляет — TArray<FTransform> CheckerboardPoses;
821   Вызывает CalibrationTest.GetCheckerboardTransforms(CheckerboardPoses)
823   Вызывает GenerateCalibratorPoints(CalibrationTest.CheckerboardProfile, CheckerboardPoses, CalibratorPoints3D)
826   Объявляет — TArray<FTransform> CameraPoses;
827   Вызывает CalibrationTest.GetCameraTransforms(CameraPoses)
829   Вызывает ProjectCalibratorPoints(CalibrationTest.CameraProfile, CameraPoses, CalibratorPoints3D, ImagePoints2D)
832   Вызывает DrawDebugCoverage(ImagePoints2D, CalibrationTest.CheckerboardProfile.GetCornerDimensions(), CalibrationTest.CameraProfile.ImageSize)
834 Иначе
836   Вызывает LoadDatasetFromFile(CalibrationTest, CalibratorPoints3D, ImagePoints2D)
839 Объявляет — ULensDistortionSolverOpenCV* TestSolver = NewObject<ULensDistortionSolverOpenCV>();
841 Объявляет — const FSolverSettings SolverSettings = CalibrationTest.SolverSettings;
842 Объявляет — const ECalibrationFlags SolverFlags = GetCalibrationFlags(SolverSettings);
845 Объявляет — TArray<FTransform> CameraPoseGuesses;
846 Вызывает CameraPoseGuesses.Empty()
848 Объявляет — TArray<float> InitialDistortion;
849 Вызывает InitialDistortion.Empty()
851 Объявляет — const FVector2D FocalLengthGuessInPixels = CalibrationTest.CameraProfile.ConvertFocalLengthToPixels(SolverSettings.FocalLengthGuess);
853 Объявляет — TArray<FTransform> TargetPoses;
855 Объявляет — FDistortionCalibrationResult Result = TestSolver->Solve( CalibratorPoints3D, ImagePoints2D, CalibrationTest.CameraProfile.ImageSize, FocalLengthGuessInPixels, SolverSettings.ImageCenterGuess, InitialDistortion, CameraPoseGuesses, TargetPoses, USphericalLensModel::StaticClass(), 1.0, SolverFlags );
869 Объявляет — const double FocalLengthInMM = (Result.FocalLength.FxFy.X / CalibrationTest.CameraProfile.ImageSize.X) * CalibrationTest.CameraProfile.SensorSize.X;
870 Вызывает Logging::LogCalibrationResult(Result, FocalLengthInMM)
```

<a id="sym-852896"></a>

## FTestDistortionSpherical::RunTest

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 874 · function

```
bool FTestDistortionSpherical::RunTest(const FString & Parameters)
```

AST · строки 874–878

```
876 Вызывает UE::Private::CameraCalibration::AutomatedTests::TestDistortionCalibration(*this)
877 Возвращает true
```

<a id="sym-852897"></a>

## FTestNodalOffset::RunTest

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 880 · function

```
bool FTestNodalOffset::RunTest(const FString & Parameters)
```

AST · строки 880–884

```
882 Вызывает UE::Private::CameraCalibration::AutomatedTests::TestNodalOffsetCalibration(*this)
883 Возвращает true
```

<a id="sym-852898"></a>

## UAutoCalibrationTest::RunTests

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.cpp, строка 888 · function

```
void UAutoCalibrationTest::RunTests(FString Filename,bool bLogVerboseTestDescription)
```

AST · строки 888–906

```
891 Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
892   Если (FPaths::IsRelative(Filename))
894     Записывает в Filename значение FPaths::ProjectContentDir() / Filename
897   Объявляет — FCalibrationTestSet CalibrationTestSet;
898   Вызывает UE::Private::CameraCalibration::AutomatedTests::LoadCalibrationTestsFromFile(Filename, CalibrationTestSet)
900   Перебор — for (FCalibrationTest& Test : CalibrationTestSet.Tests)
902     Вызывает UE::Private::CameraCalibration::AutomatedTests::TestCameraCalibration(Test, bLogVerboseTestDescription)
```

<a id="sym-852899"></a>

## UAutoCalibrationTest::RunTests

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 16 · prototype

```
void UAutoCalibrationTest::RunTests(FString Filename,bool bLogVerboseTestDescription=false)
```

[Разбор связанной реализации](symbols-0853.md#sym-852898)

Комментарий исходника

```
Runs the calibration test set defined in the input file
```

<a id="sym-852900"></a>

## FCameraProfile::ConvertFocalLengthToPixels

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 75 · function

```
FVector2D FCameraProfile::ConvertFocalLengthToPixels(double FocalLength) const
```

AST · строки 75–78

```
77 Возвращает (FVector2D(FocalLength) / SensorSize) * FVector2D(ImageSize)
```

<a id="sym-852901"></a>

## FCameraProfile::GetFxFyInPixels

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 80 · function

```
FVector2D FCameraProfile::GetFxFyInPixels() const
```

Возвращает результат ConvertFocalLengthToPixels с аргументами FocalLengthInMM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает ConvertFocalLengthToPixels(FocalLengthInMM)
```

<a id="sym-852902"></a>

## FCheckerboardProfile::GetCornerDimensions

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 98 · function

```
FIntPoint FCheckerboardProfile::GetCornerDimensions() const
```

AST · строки 98–101

```
100 Возвращает CheckerboardDimensions - FIntPoint(1, 1)
```

<a id="sym-852903"></a>

## FCalibrationTest::GetCameraTransforms

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 168 · function

```
void FCalibrationTest::GetCameraTransforms(TArray<FTransform> & Transforms) const
```

Передаёт управление GetTransforms с аргументами CameraPoses, Transforms. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает GetTransforms(CameraPoses, Transforms)
```

<a id="sym-852904"></a>

## FCalibrationTest::GetCheckerboardTransforms

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 173 · function

```
void FCalibrationTest::GetCheckerboardTransforms(TArray<FTransform> & Transforms) const
```

Передаёт управление GetTransforms с аргументами CheckerboardPoses, Transforms. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает GetTransforms(CheckerboardPoses, Transforms)
```

<a id="sym-852905"></a>

## FCalibrationTest::GetTransforms

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibration.h, строка 178 · function

```
void FCalibrationTest::GetTransforms(const TArray<FLocationRotation> & Poses,TArray<FTransform> & Transforms) const
```

AST · строки 178–186

```
180 Вызывает Transforms.Empty()
181 Вызывает Transforms.Reserve(Poses.Num())
182 Перебор — for (const FLocationRotation& Pose : Poses)
184   Вызывает Transforms.Add(FTransform(Pose.Rotation, Pose.Location))
```

<a id="sym-852906"></a>

## UTestCameraCalibrationSettings::UTestCameraCalibrationSettings

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.cpp, строка 4 · function

```
UTestCameraCalibrationSettings::UTestCameraCalibrationSettings()
```

AST · строки 4–6

```
5 Пустое тело функции.
```

<a id="sym-852907"></a>

## UTestCameraCalibrationSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.cpp, строка 8 · function

```
FName UTestCameraCalibrationSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает TEXT("Plugins")
```

<a id="sym-852908"></a>

## UTestCameraCalibrationSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.cpp, строка 14 · function

```
FText UTestCameraCalibrationSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "TestCameraCalibrationSettings", "TestCameraCalibrationSettingsSection", "Camera Calibration Test Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("TestCameraCalibrationSettings", "TestCameraCalibrationSettingsSection", "Camera Calibration Test Settings")
```

<a id="sym-852909"></a>

## UTestCameraCalibrationSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.cpp, строка 19 · function

```
FName UTestCameraCalibrationSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Camera Calibration Test". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("Camera Calibration Test")
```

<a id="sym-852910"></a>

## UTestCameraCalibrationSettings::UTestCameraCalibrationSettings

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.h, строка 18 · prototype

```
UTestCameraCalibrationSettings::UTestCameraCalibrationSettings()
```

[Разбор связанной реализации](symbols-0853.md#sym-852906)

<a id="sym-852911"></a>

## UTestCameraCalibrationSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.h, строка 21 · prototype

```
FName UTestCameraCalibrationSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852907)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-852912"></a>

## UTestCameraCalibrationSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.h, строка 23 · prototype

```
FText UTestCameraCalibrationSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852908)

<a id="sym-852913"></a>

## UTestCameraCalibrationSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/TestCameraCalibrationSettings.h, строка 24 · prototype

```
FName UTestCameraCalibrationSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852909)

<a id="sym-852914"></a>

## FCameraCalibrationEditorStyle::FCameraCalibrationEditorStyle

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationEditorStyle.h, строка 19 · function

```
FCameraCalibrationEditorStyle::FCameraCalibrationEditorStyle()
```

AST · строки 19–46

```
19 Инициализирует — : FSlateStyleSet("CameraCalibrationEditorStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
22 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
23 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
26 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/"))
27 Вызывает Set("PlacementBrowser.Icons.VirtualProduction", new IMAGE_BRUSH_SVG("Starship/Common/VirtualProduction", Icon16x16))
30 Вызывает Set("CameraCalibration.ShowMediaPlaybackControls", new IMAGE_BRUSH_SVG("Starship/AssetIcons/MediaPlayer_16", Icon16x16))
33 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("VirtualProduction/CameraCalibration/Content/Editor/Icons/"))
34 Вызывает Set("ClassThumbnail.LensFile", new IMAGE_BRUSH("LensFileIcon_64x", Icon64x64))
35 Вызывает Set("ClassIcon.LensFile", new IMAGE_BRUSH("LensFileIcon_20x", Icon20x20))
37 Вызывает Set("CameraCalibration.RewindMedia.Small", new IMAGE_BRUSH("icon_rewind_40x", Icon20x20))
38 Вызывает Set("CameraCalibration.ReverseMedia.Small", new IMAGE_BRUSH("icon_reverse_40x", Icon20x20))
39 Вызывает Set("CameraCalibration.StepBackMedia.Small", new IMAGE_BRUSH("icon_step_back_40x", Icon20x20))
40 Вызывает Set("CameraCalibration.PlayMedia.Small", new IMAGE_BRUSH("icon_play_40x", Icon20x20))
41 Вызывает Set("CameraCalibration.PauseMedia.Small", new IMAGE_BRUSH("icon_pause_40x", Icon20x20))
42 Вызывает Set("CameraCalibration.StepForwardMedia.Small", new IMAGE_BRUSH("icon_step_40x", Icon20x20))
43 Вызывает Set("CameraCalibration.ForwardMedia.Small", new IMAGE_BRUSH("icon_forward_40x", Icon20x20))
45 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-852915"></a>

## FCameraCalibrationEditorStyle::~FCameraCalibrationEditorStyle

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationEditorStyle.h, строка 49 · function

```
FCameraCalibrationEditorStyle::~FCameraCalibrationEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-852916"></a>

## FCameraCalibrationEditorStyle::Get

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationEditorStyle.h, строка 54 · function

```
FCameraCalibrationEditorStyle & FCameraCalibrationEditorStyle::Get()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FCameraCalibrationEditorStyle Inst;
57 Возвращает Inst
```

<a id="sym-852917"></a>

## FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 28 · function

```
FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl()
```

AST · строки 28–82

```
30 Объявляет — TSharedPtr<FUICommandList> Actions = MakeShared<FUICommandList>();
33 Вызывает Actions->MapAction(FCameraCalibrationCommands::Get().Edit, FExecuteAction::CreateLambda([this]() { if (ULensFile* LensFile = GetDefaultLensFile()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LensFile); } }), FCanExecuteAction::CreateLambda([this] { return GetDefaultLensFile() != nullptr; }) )
47 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
48 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LensFile");
50 Объявляет — auto ButtonTooltipLambda = [this]() { ULensFile* LensFile = GetDefaultLensFile(); if (LensFile == nullptr) { return LOCTEXT("NoFile_ToolTip", "Select a Lens File to edit it."); } return FText::Format(LOCTEXT("LensFile_ToolTip", "Edit '{0}'") , FText::FromName(LensFile->GetFName())); };
61 Объявляет — FToolMenuEntry LensFileButtonEntry = FToolMenuEntry::InitToolBarButton( FCameraCalibrationCommands::Get().Edit, LOCTEXT("LensFile_Label", "Lens File"), MakeAttributeLambda(ButtonTooltipLambda), FSlateIcon(FCameraCalibrationEditorStyle::Get().GetStyleSetName(), TEXT("ClassIcon.LensFile")) );
67 Вызывает LensFileButtonEntry.SetCommandList(Actions)
69 Объявляет — FToolMenuEntry LensFileMenuEntry = FToolMenuEntry::InitComboButton( "LensFileMenu", FUIAction(), FOnGetContent::CreateRaw(this, &FCameraCalibrationMenuEntryImpl::GenerateMenuContent), LOCTEXT("LevelEditorToolbarLensFileButtonLabel", "LensFile"), LOCTEXT("LevelEditorToolbarLensFileButtonTooltip", "Configure default LensFile"), FSlateIcon(), true //bInSimpleComboBox );
79 Записывает в LensFileMenuEntry.StyleNameOverride значение "CalloutToolbar"
80 Вызывает Section.AddEntry(LensFileButtonEntry)
81 Вызывает Section.AddEntry(LensFileMenuEntry)
```

<a id="sym-852918"></a>

## FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 35 · function

```
FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0102()
```

Лямбда AST · строки 35–40

```
34 Захват лямбды — [this]
36 Если (ULensFile* LensFile = GetDefaultLensFile())
38   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LensFile)
```

<a id="sym-852919"></a>

## FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 42 · function

```
FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0202
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Возвращает GetDefaultLensFile() != nullptr
```

<a id="sym-852920"></a>

## FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 51 · function

```
FCameraCalibrationMenuEntryImpl::FCameraCalibrationMenuEntryImpl::__anon929dc2fa0302()
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — [this]
52 Объявляет — ULensFile* LensFile = GetDefaultLensFile();
53 Если (LensFile == nullptr)
55   Возвращает LOCTEXT("NoFile_ToolTip", "Select a Lens File to edit it.")
57 Возвращает FText::Format(LOCTEXT("LensFile_ToolTip", "Edit '{0}'") , FText::FromName(LensFile->GetFName()))
```

<a id="sym-852921"></a>

## FCameraCalibrationMenuEntryImpl::~FCameraCalibrationMenuEntryImpl

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 84 · function

```
FCameraCalibrationMenuEntryImpl::~FCameraCalibrationMenuEntryImpl()
```

AST · строки 84–90

```
86 Если (!IsEngineExitRequested())
88   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "LensFile")
```

<a id="sym-852922"></a>

## FCameraCalibrationMenuEntryImpl::GetDefaultLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 92 · function

```
ULensFile * FCameraCalibrationMenuEntryImpl::GetDefaultLensFile()
```

AST · строки 92–96

```
94 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
95 Возвращает SubSystem->GetDefaultLensFile()
```

<a id="sym-852923"></a>

## FCameraCalibrationMenuEntryImpl::CreateNewLensFile

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 98 · function

```
void FCameraCalibrationMenuEntryImpl::CreateNewLensFile()
```

AST · строки 98–114

```
100 Объявляет — ULensFileFactoryNew* FactoryInstance = DuplicateObject<ULensFileFactoryNew>(GetDefault<ULensFileFactoryNew>(), GetTransientPackage());
101 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
102 Объявляет — ULensFile* NewAsset = Cast<ULensFile>(FAssetToolsModule::GetModule().Get().CreateAssetWithDialog(FactoryInstance->GetSupportedClass(), FactoryInstance));
103 Если (NewAsset != nullptr)
107   Вызывает GetMutableDefault<UCameraCalibrationEditorSettings>()->SetUserLensFile(NewAsset)
108   Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
109   Вызывает SubSystem->SetDefaultLensFile(NewAsset)
111   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
```

<a id="sym-852924"></a>

## FCameraCalibrationMenuEntryImpl::NewLensFileSelected

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 116 · function

```
void FCameraCalibrationMenuEntryImpl::NewLensFileSelected(const FAssetData & AssetData)
```

AST · строки 116–129

```
118 Вызывает FSlateApplication::Get().DismissAllMenus()
120 Вызывает GWarn->BeginSlowTask(LOCTEXT("LensFileLoadPackage", "Loading Lens File"), true, false)
121 Объявляет — ULensFile* Asset = Cast<ULensFile>(AssetData.GetAsset());
122 Вызывает GWarn->EndSlowTask()
126 Вызывает GetMutableDefault<UCameraCalibrationEditorSettings>()->SetUserLensFile(Asset)
127 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
128 Вызывает SubSystem->SetDefaultLensFile(Asset)
```

<a id="sym-852925"></a>

## FCameraCalibrationMenuEntryImpl::GenerateMenuContent

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 131 · function

```
TSharedRef<SWidget> FCameraCalibrationMenuEntryImpl::GenerateMenuContent()
```

AST · строки 131–166

```
133 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
134 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
136 Вызывает MenuBuilder.BeginSection("LensFile", LOCTEXT("NewLensFileSection", "New"))
138 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateMenuLabel", "New Empty Lens File"), LOCTEXT("CreateMenuTooltip", "Create a new Lens File asset."), FSlateIcon(FCameraCalibrationEditorStyle::Get().GetStyleSetName(), TEXT("ClassIcon.LensFile")), FUIAction( FExecuteAction::CreateRaw(this, &FCameraCalibrationMenuEntryImpl::CreateNewLensFile) ) )
147 Вызывает MenuBuilder.EndSection()
149 Вызывает MenuBuilder.BeginSection("LensFile", LOCTEXT("LensFileSection", "Lens File"))
151 Объявляет — ULensFile* LensFile = GetDefaultLensFile();
152 Объявляет — const bool bIsFileValid = (LensFile != nullptr);
154 Вызывает MenuBuilder.AddSubMenu( bIsFileValid ? FText::FromName(LensFile->GetFName()) : LOCTEXT("SelectMenuLabel", "Select the default Lens File"), LOCTEXT("SelectMenuTooltip", "Select the default lens file for the project."), FNewMenuDelegate::CreateRaw(this, &FCameraCalibrationMenuEntryImpl::AddObjectSubMenu), FUIAction(), NAME_None, EUserInterfaceActionType::RadioButton )
163 Вызывает MenuBuilder.EndSection()
165 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-852926"></a>

## FCameraCalibrationMenuEntryImpl::AddObjectSubMenu

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 168 · function

```
void FCameraCalibrationMenuEntryImpl::AddObjectSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 168–191

```
170 Объявляет — ULensFile* LensFile = GetDefaultLensFile();
171 Объявляет — FAssetData CurrentAssetData = LensFile ? FAssetData(LensFile) : FAssetData();
173 Объявляет — TArray<const UClass*> ClassFilters;
174 Вызывает ClassFilters.Add(ULensFile::StaticClass())
176 Вызывает MenuBuilder.AddWidget( PropertyCustomizationHelpers::MakeAssetPickerWithMenu( CurrentAssetData, LensFile != nullptr, false, ClassFilters, TArray<UFactory*>(), FOnShouldFilterAsset::CreateLambda([CurrentAssetData](const FAssetData& InAssetData){ return InAssetData == CurrentAssetData; }), FOnAssetSelected::CreateRaw(this, &FCameraCalibrationMenuEntryImpl::NewLensFileSelected), FSimpleDelegate() ), FText::GetEmpty(), true, false )
```

<a id="sym-852927"></a>

## FCameraCalibrationMenuEntryImpl::AddObjectSubMenu::__anon929dc2fa0402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 183 · function

```
FCameraCalibrationMenuEntryImpl::AddObjectSubMenu::__anon929dc2fa0402(const FAssetData& InAssetData)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [CurrentAssetData]
183 Возвращает InAssetData == CurrentAssetData
```

<a id="sym-852928"></a>

## FCameraCalibrationMenuEntry::Register

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 200 · function

```
void FCameraCalibrationMenuEntry::Register()
```

AST · строки 200–206

```
202 Если (!IsRunningCommandlet() && GetDefault<UCameraCalibrationEditorSettings>()->bShowEditorToolbarButton)
204   Записывает в FCameraCalibrationMenuEntryImpl::Implementation значение MakeUnique<FCameraCalibrationMenuEntryImpl>()
```

<a id="sym-852929"></a>

## FCameraCalibrationMenuEntry::Unregister

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.cpp, строка 208 · function

```
void FCameraCalibrationMenuEntry::Unregister()
```

Передаёт управление FCameraCalibrationMenuEntryImpl::Implementation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает FCameraCalibrationMenuEntryImpl::Implementation.Reset()
```

<a id="sym-852930"></a>

## FCameraCalibrationMenuEntry::Register

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.h, строка 14 · prototype

```
void FCameraCalibrationMenuEntry::Register()
```

[Разбор связанной реализации](symbols-0853.md#sym-852928)

<a id="sym-852931"></a>

## FCameraCalibrationMenuEntry::Unregister

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationMenuEntry.h, строка 15 · prototype

```
void FCameraCalibrationMenuEntry::Unregister()
```

[Разбор связанной реализации](symbols-0853.md#sym-852929)

<a id="sym-852932"></a>

## FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 21 · function

```
TSharedRef<SWidget> FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(FText && Text,TSharedRef<SWidget> Widget)
```

AST · строки 21–36

```
23 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5,5) .FillWidth(0.35f) [SNew(STextBlock).Text(Text)] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5, 5) .FillWidth(0.65f) [Widget]
```

<a id="sym-852933"></a>

## FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 38 · function

```
void FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen(UTexture2D * Texture,FText && Title,float ScreenMarginFactor)
```

AST · строки 38–114

```
40 Если (!Texture || (Texture->GetSurfaceWidth() < 1) || (Texture->GetSurfaceHeight() < 1))
42   Завершает вызов без значения
48 Объявляет — FDisplayMetrics Display;
49 Вызывает FDisplayMetrics::RebuildDisplayMetrics(Display)
51 Объявляет — float DetectionWindowMaxWidth = Texture->GetSurfaceWidth();
52 Объявляет — float DetectionWindowMaxHeight = Texture->GetSurfaceHeight();
54 Объявляет — const float FactorWidth = ScreenMarginFactor * Display.PrimaryDisplayWidth / DetectionWindowMaxWidth;
55 Объявляет — const float FactorHeight = ScreenMarginFactor * Display.PrimaryDisplayHeight / DetectionWindowMaxHeight;
57 Если (FactorWidth < FactorHeight)
59   Обновляет DetectionWindowMaxWidth операцией *= с FactorWidth
60   Обновляет DetectionWindowMaxHeight операцией *= с FactorWidth
62 Иначе
64   Обновляет DetectionWindowMaxWidth операцией *= с FactorHeight
65   Обновляет DetectionWindowMaxHeight операцией *= с FactorHeight
68 Объявляет — TSharedPtr<SBox> ViewportWrapper;
70 Объявляет — TSharedRef<SCustomDialog> DetectionWindow = SNew(SCustomDialog) .Title(Title) .ScrollBoxMaxHeight(DetectionWindowMaxHeight) .Content() [ SAssignNew(ViewportWrapper, SBox) .MinDesiredWidth(DetectionWindowMaxWidth) .MinDesiredHeight(DetectionWindowMaxHeight) [ SNew(SSimulcamViewport) .OverrideTexture(Texture) ] ] .Buttons ({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")), });
89 Вызывает DetectionWindow->Show()
93 Объявляет — const float DPIScale = DetectionWindow->GetDPIScaleFactor();
95 Если (!FMath::IsNearlyEqual(DPIScale, 1.0f))
97   Вызывает check(DPIScale > KINDA_SMALL_NUMBER)
99   Объявляет — const int32 DetectionWindowMaxWidthScaled = DetectionWindowMaxWidth / DPIScale;
100   Объявляет — const int32 DetectionWindowMaxHeightScaled = DetectionWindowMaxHeight / DPIScale;
102   Вызывает ViewportWrapper->SetMaxDesiredWidth(DetectionWindowMaxWidthScaled)
103   Вызывает ViewportWrapper->SetMaxDesiredHeight(DetectionWindowMaxHeightScaled)
105   Объявляет — const int32 DisplayWidthScaled = Display.PrimaryDisplayWidth / DPIScale;
106   Объявляет — const int32 DisplayHeightScaled = Display.PrimaryDisplayHeight / DPIScale;
108   Вызывает DetectionWindow->MoveWindowTo(FVector2D( (DisplayWidthScaled - DetectionWindowMaxWidthScaled) / 2, (DisplayHeightScaled - DetectionWindowMaxHeightScaled) / 2 ))
```

<a id="sym-852934"></a>

## FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 116 · function

```
bool FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning(bool & bOutReplaceExistingZoomPoints)
```

AST · строки 116–154

```
118 Объявляет — bool bReplaceExistingZoomPoints = false;
119 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("FocusMergeWarningTitle", "Merge existing focus point?"))) .ContentAreaPadding(16.0) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("FocusMergeWarningLabel", "A focus point already exists with that value. Would you like to merge this point with that point?")) ] +SVerticalBox::Slot() .Padding(0.0, 4.0, 0.0, 0.0) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ReplaceExistingToolTip", "When checked, any existing zoom points in the destination focus will be replaced with those in the source focus")) .IsChecked_Lambda([&bReplaceExistingZoomPoints]() { return bReplaceExistingZoomPoints ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bReplaceExistingZoomPoints](ECheckBoxState CheckBoxState) { bReplaceExistingZoomPoints = CheckBoxState == ECheckBoxState::Checked; }) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock).Text(LOCTEXT("ReplaceExistingLabel", "Replace existing zoom points?")) ] ] ] .Buttons({ SCustomDialog::FButton(LOCTEXT("MergeButtonLabel", "Merge")), SCustomDialog::FButton(LOCTEXT("CancelButtonLabel", "Cancel")) } );
151 Объявляет — const int32 DialogResult = Dialog->ShowModal();
152 Записывает в bOutReplaceExistingZoomPoints значение bReplaceExistingZoomPoints
153 Возвращает DialogResult == 0
```

<a id="sym-852935"></a>

## FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning::__anon3f18ac6a0102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 137 · function

```
FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning::__anon3f18ac6a0102()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&bReplaceExistingZoomPoints]
137 Возвращает bReplaceExistingZoomPoints ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-852936"></a>

## FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning::__anon3f18ac6a0202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 138 · function

```
FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning::__anon3f18ac6a0202(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [&bReplaceExistingZoomPoints]
138 Записывает в bReplaceExistingZoomPoints значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-852937"></a>

## FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.cpp, строка 156 · function

```
bool FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning()
```

AST · строки 156–173

```
158 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("ZoomReplaceWarningTitle", "Replace existing zoom point?"))) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ZoomReplaceWarningLabel", "A point with that zoom value already exists, would you like to replace it with this point?")) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ReplaceButtonLabel", "Replace")), SCustomDialog::FButton(LOCTEXT("CancelButtonLabel", "Cancel")) } );
171 Объявляет — const int32 DialogResult = Dialog->ShowModal();
172 Возвращает DialogResult == 0
```

<a id="sym-852938"></a>

## FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.h, строка 20 · prototype

```
TSharedRef<SWidget> FCameraCalibrationWidgetHelpers::BuildLabelWidgetPair(FText && Text,TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0853.md#sym-852932)

Комментарий исходника

```
Builds a UI with a horizontal box with a lable on the left and the provided widget on the right
```

<a id="sym-852939"></a>

## FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.h, строка 26 · prototype

```
void FCameraCalibrationWidgetHelpers::DisplayTextureInWindowAlmostFullScreen(UTexture2D * Texture,FText && Title,float ScreenMarginFactor=0.85f)
```

[Разбор связанной реализации](symbols-0853.md#sym-852933)

Комментарий исходника

```
Displays a window with the given texture, preserving aspect ratio and almost full screen
```

<a id="sym-852940"></a>

## FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.h, строка 31 · prototype

```
bool FCameraCalibrationWidgetHelpers::ShowMergeFocusWarning(bool & bOutReplaceExistingZoomPoints)
```

[Разбор связанной реализации](symbols-0853.md#sym-852934)

Комментарий исходника

```
Displays a warning dialog box asking if a user wants to merge one focus point into another
@param bOutReplaceExistingZoomPoints Whether the user wants to replace existing zoom points in the merge
@return true if the user accepted the merge, false otherwise
```

<a id="sym-852941"></a>

## FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/CameraCalibrationWidgetHelpers.h, строка 35 · prototype

```
bool FCameraCalibrationWidgetHelpers::ShowReplaceZoomWarning()
```

[Разбор связанной реализации](symbols-0853.md#sym-852937)

Комментарий исходника

```
Displays a warning dialog box asking if the user wants to replace one zoom point with another
@return true if the user accepted the replace, false otherwise
```

<a id="sym-852942"></a>

## SFilterableActorPicker::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 18 · function

```
void SFilterableActorPicker::Construct(const FArguments & InArgs)
```

AST · строки 18–188

```
20 Записывает в OnSetObject значение InArgs._OnSetObject
21 Записывает в OnShouldFilterAsset значение InArgs._OnShouldFilterAsset
22 Записывает в ActorAssetData значение InArgs._ActorAssetData
24 Объявляет — TSharedPtr<SHorizontalBox> ValueContentBox;
26 Операция — ChildSlot [ // Allow drag and dropping valid actors onto the widget SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDropWithReason_Lambda([&](TArrayView<FAssetData> InAssets, FText& OutReason) -> bool { return OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(InAssets[0]); }) .OnAssetsDropped_Lambda([&](const FDragDropEvent& Event, TArrayView<FAssetData> InAssets) -> void { AssetComboButton->SetIsOpen(false); OnSetObject.ExecuteIfBound(InAssets[0]); }) [ SAssignNew(ValueContentBox, SHorizontalBox) ] ]
45 Записывает в AssetComboButton значение SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent_Lambda([&]() -> TSharedRef<SWidget> { FAssetData AssetData; GetActorAssetData(AssetData); return PropertyCustomizationHelpers::MakeActorPickerWithMenu( Cast<AActor>(AssetData.GetAsset()), false, FOnShouldFilterActor::CreateLambda([&](const AActor* const InActor) -> bool // ActorFilter { // Validate using the bound filter. return OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(InActor); }), FOnActorSelected::CreateLambda([&](AActor* InActor) -> void // OnSet { // InActor should already be validated SetActorAssetData(InActor); }), FSimpleDelegate:: CreateLambda([&]() -> void // OnClose { AssetComboButton->SetIsOpen(false); }), FSimpleDelegate::CreateLambda([&]() -> void // OnUseSelected (when you click on that option in the menu) { // Get selected actor UObject* Selection = GEditor->GetSelectedActors()->GetTop(AActor::StaticClass()); // Validate it and it passes, assign it if (Selection && OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(FAssetData(Selection))) { SetActorAssetData(Selection); } })); }) .OnMenuOpenChanged_Lambda([&](bool bOpen) -> void { if (!bOpen) { AssetComboButton->SetMenuContent(SNullWidget::NullWidget); } }) .IsEnabled(true) .ContentPadding(2.0f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Actor name text block .FillWidth(1.0f) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SFilterableActorPicker::OnGetAssetName) ] ]
108 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() // Browse for actor button .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateLambda([&]() -> void // OnFindClicked { FAssetData AssetData; GetActorAssetData(AssetData); TArray<FAssetData> AssetDataList; AssetDataList.Add(AssetData); GEditor->SyncBrowserToObjects(AssetDataList); }) ) ];
130 Объявляет — TSharedPtr<SWidget> ButtonBoxWrapper;
131 Объявляет — TSharedPtr<SVerticalBox> CustomContentBox;
133 Операция — ValueContentBox->AddSlot() [ SAssignNew(CustomContentBox, SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // the actor combo button [ AssetComboButton.ToSharedRef() ] + SHorizontalBox::Slot() // the buttons that are on the right of the combo button .AutoWidth() [ SAssignNew(ButtonBoxWrapper, SBox) .Padding(FMargin(4.f, 0.f)) [ ButtonBox ] ] ] ]
161 Объявляет — TSharedRef<SWidget> ActorPicker = PropertyCustomizationHelpers::MakeInteractiveActorPicker( FOnGetAllowedClasses::CreateLambda([&](TArray<const UClass*>& AllowedClasses) -> void { AllowedClasses.Add(AActor::StaticClass()); }), FOnShouldFilterActor(), FOnActorSelected::CreateLambda([&](AActor* InActor) -> void { SetActorAssetData(InActor); }) );
173 Вызывает ActorPicker->SetEnabled(true)
175 Операция — ButtonBox->AddSlot() .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ ActorPicker ]
184 Если (ButtonBoxWrapper.IsValid())
186   Вызывает ButtonBoxWrapper->SetVisibility(ButtonBox->NumSlots() > 0 ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-852943"></a>

## SFilterableActorPicker::Construct::__anon23894a860102

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 31 · function

```
bool SFilterableActorPicker::Construct::__anon23894a860102(TArrayView<FAssetData> InAssets, FText& OutReason)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&]
32 Возвращает OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(InAssets[0])
```

<a id="sym-852944"></a>

## SFilterableActorPicker::Construct::__anon23894a860202

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 35 · function

```
void SFilterableActorPicker::Construct::__anon23894a860202(const FDragDropEvent& Event, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 35–39

```
34 Захват лямбды — [&]
36 Вызывает AssetComboButton->SetIsOpen(false)
38 Вызывает OnSetObject.ExecuteIfBound(InAssets[0])
```

<a id="sym-852945"></a>

## SFilterableActorPicker::Construct::__anon23894a860302

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 49 · function

```
TSharedRef<SWidget> SFilterableActorPicker::Construct::__anon23894a860302()
```

Лямбда AST · строки 49–81

```
48 Захват лямбды — [&]
50 Объявляет — FAssetData AssetData;
51 Вызывает GetActorAssetData(AssetData)
53 Возвращает PropertyCustomizationHelpers::MakeActorPickerWithMenu( Cast<AActor>(AssetData.GetAsset()), false, FOnShouldFilterActor::CreateLambda([&](const AActor* const InActor) -> bool // ActorFilter { // Validate using the bound filter. return OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(InActor); }), FOnActorSelected::CreateLambda([&](AActor* InActor) -> void // OnSet { // InActor should already be validated SetActorAssetData(InActor); }), FSimpleDelegate:: CreateLambda([&]() -> void // OnClose { AssetComboButton->SetIsOpen(false); }), FSimpleDelegate::CreateLambda([&]() -> void // OnUseSelected (when you click on that option in the menu) { // Get selected actor UObject* Selection = GEditor->GetSelectedActors()->GetTop(AActor::StaticClass()); // Validate it and it passes, assign it if (Selection && OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(FAssetData(Selection))) { SetActorAssetData(Selection); } }))
```

<a id="sym-852946"></a>

## SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860402

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 57 · function

```
bool SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860402(const AActor* const InActor)
```

Лямбда AST · строки 57–60

```
56 Захват лямбды — [&]
59 Возвращает OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(InActor)
```

<a id="sym-852947"></a>

## SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860502

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 62 · function

```
void SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860502(AActor* InActor)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [&]
64 Вызывает SetActorAssetData(InActor)
```

<a id="sym-852948"></a>

## SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860602

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 67 · function

```
void SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860602()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&]
68 Вызывает AssetComboButton->SetIsOpen(false)
```

<a id="sym-852949"></a>

## SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860702

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 71 · function

```
void SFilterableActorPicker::Construct::__anon23894a860302::__anon23894a860702()
```

Лямбда AST · строки 71–80

```
70 Захват лямбды — [&]
73 Объявляет — UObject* Selection = GEditor->GetSelectedActors()->GetTop(AActor::StaticClass());
76 Если (Selection && OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(FAssetData(Selection)))
78   Вызывает SetActorAssetData(Selection)
```

<a id="sym-852950"></a>

## SFilterableActorPicker::Construct::__anon23894a860802

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 83 · function

```
void SFilterableActorPicker::Construct::__anon23894a860802(bool bOpen)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [&]
84 Если (!bOpen)
86   Вызывает AssetComboButton->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-852951"></a>

## SFilterableActorPicker::Construct::__anon23894a860902

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 119 · function

```
void SFilterableActorPicker::Construct::__anon23894a860902()
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [&]
120 Объявляет — FAssetData AssetData;
121 Вызывает GetActorAssetData(AssetData)
123 Объявляет — TArray<FAssetData> AssetDataList;
124 Вызывает AssetDataList.Add(AssetData)
125 Вызывает GEditor->SyncBrowserToObjects(AssetDataList)
```

<a id="sym-852952"></a>

## SFilterableActorPicker::Construct::__anon23894a860a02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 163 · function

```
void SFilterableActorPicker::Construct::__anon23894a860a02(TArray<const UClass*>& AllowedClasses)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&]
164 Вызывает AllowedClasses.Add(AActor::StaticClass())
```

<a id="sym-852953"></a>

## SFilterableActorPicker::Construct::__anon23894a860b02

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 168 · function

```
void SFilterableActorPicker::Construct::__anon23894a860b02(AActor* InActor)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [&]
169 Вызывает SetActorAssetData(InActor)
```

<a id="sym-852954"></a>

## SFilterableActorPicker::OnGetAssetName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 190 · function

```
FText SFilterableActorPicker::OnGetAssetName() const
```

AST · строки 190–207

```
192 Объявляет — FAssetData AssetData;
193 Вызывает GetActorAssetData(AssetData)
195 Если (!AssetData.IsValid())
197   Возвращает LOCTEXT("None", "None")
200 Объявляет — const AActor* Actor = Cast<AActor>(AssetData.GetAsset());
201 Если (Actor)
203   Возвращает FText::AsCultureInvariant(Actor->GetActorNameOrLabel())
206 Возвращает FText::AsCultureInvariant(AssetData.AssetName.ToString())
```

<a id="sym-852955"></a>

## SFilterableActorPicker::SetActorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 209 · function

```
void SFilterableActorPicker::SetActorAssetData(const FAssetData & AssetData)
```

AST · строки 209–221

```
215 Вызывает AssetComboButton->SetIsOpen(false)
217 Если (AssetData.IsValid() && Cast<AActor>(AssetData.GetAsset()))
219   Вызывает OnSetObject.ExecuteIfBound(AssetData)
```

<a id="sym-852956"></a>

## SFilterableActorPicker::GetActorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.cpp, строка 223 · function

```
void SFilterableActorPicker::GetActorAssetData(FAssetData & OutAssetData) const
```

AST · строки 223–226

```
225 Записывает в OutAssetData значение ActorAssetData.Get()
```

<a id="sym-852957"></a>

## SFilterableActorPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.h, строка 16 · function

```
SFilterableActorPicker::SLATE_BEGIN_ARGS(SFilterableActorPicker)
```

AST · строки 16–18

```
17 Инициализирует — : _ActorAssetData()
18 Пустое тело функции.
```

<a id="sym-852958"></a>

## SFilterableActorPicker::SLATE_ATTRIBUTE

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.h, строка 20 · prototype

```
SFilterableActorPicker::SLATE_ATTRIBUTE(FAssetData,ActorAssetData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-852959"></a>

## SFilterableActorPicker::OnGetAssetName

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.h, строка 32 · prototype

```
FText SFilterableActorPicker::OnGetAssetName() const
```

[Разбор связанной реализации](symbols-0853.md#sym-852954)

Комментарий исходника

```
** Returns the name of the selected actor, to be displayed in the dropdown */
```

<a id="sym-852960"></a>

## SFilterableActorPicker::SetActorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.h, строка 35 · prototype

```
void SFilterableActorPicker::SetActorAssetData(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0853.md#sym-852955)

Комментарий исходника

```
** Called when the actor has been selected */
```

<a id="sym-852961"></a>

## SFilterableActorPicker::GetActorAssetData

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SFilterableActorPicker.h, строка 38 · prototype

```
void SFilterableActorPicker::GetActorAssetData(FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-0853.md#sym-852956)

Комментарий исходника

```
Fills out the asset data with the current selection
```

<a id="sym-852962"></a>

## SImageTexture::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SImageTexture.cpp, строка 8 · function

```
void SImageTexture::Construct(const FArguments & InArgs,UTexture2D * InTexture)
```

AST · строки 8–44

```
10 Если (!InTexture)
12   Операция — ChildSlot [ SNullWidget::NullWidget ]
17   Завершает вызов без значения
20 Записывает в Texture значение TStrongObjectPtr<UTexture2D>(InTexture)
22 Вызывает Brush.SetResourceObject(InTexture)
23 Записывает в Brush.ImageSize значение FVector2f(Texture->GetSurfaceWidth(), Texture->GetSurfaceHeight())
25 Объявляет — float AspectRatio = 1.0f;
26 Если (!FMath::IsNearlyZero(Texture->GetSurfaceHeight()))
28   Записывает в AspectRatio значение Texture->GetSurfaceWidth() / Texture->GetSurfaceHeight()
31 Операция — ChildSlot [ SNew(SBox) .MinAspectRatio(AspectRatio) .MaxAspectRatio(AspectRatio) .MinDesiredWidth(InArgs._MinDesiredWidth) .MinDesiredHeight(InArgs._MinDesiredHeight) .MaxDesiredWidth(InArgs._MaxDesiredWidth) .MaxDesiredHeight(InArgs._MaxDesiredHeight) [ SNew(SImage).Image(&Brush) ] ]
```

<a id="sym-852963"></a>

## SImageTexture::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SImageTexture.h, строка 18 · function

```
SImageTexture::SLATE_BEGIN_ARGS(SImageTexture)
```

AST · строки 18–23

```
19 Инициализирует — : _MinDesiredWidth(FOptionalSize()) , _MinDesiredHeight(FOptionalSize()) , _MaxDesiredWidth(FOptionalSize()) , _MaxDesiredHeight(FOptionalSize())
23 Пустое тело функции.
```

<a id="sym-852964"></a>

## SImageTexture::Construct

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/Private/UI/SImageTexture.h, строка 33 · prototype

```
void SImageTexture::Construct(const FArguments & InArgs,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0853.md#sym-852962)

<a id="sym-852965"></a>

## UE::TrackingAlignmentFunctionLibrary::ExtractOpenCVTranslationAndRotation

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 26 · function

```
void UE::TrackingAlignmentFunctionLibrary::ExtractOpenCVTranslationAndRotation(const FTransform & InTransform,cv::Mat & OutRot,cv::Mat & OutTra)
```

AST · строки 26–52

```
29 Объявляет — FTransform CvTransform = InTransform;
30 Вызывает FOpenCVHelper::ConvertUnrealToOpenCV(CvTransform)
32 Объявляет — const FMatrix TransformationMatrix = CvTransform.ToMatrixNoScale();
35 Записывает в OutTra значение cv::Mat(3, 1, CV_64FC1)
36 Записывает в OutTra.at<double>(0) значение TransformationMatrix.M[3][0]
37 Записывает в OutTra.at<double>(1) значение TransformationMatrix.M[3][1]
38 Записывает в OutTra.at<double>(2) значение TransformationMatrix.M[3][2]
41 Записывает в OutRot значение cv::Mat(3, 3, CV_64FC1)
42 Цикл — for (int32 Column = 0; Column < 3; ++Column)
44   Объявляет — const FVector ColumnVector = TransformationMatrix.GetColumn(Column);
48   Записывает в OutRot.at<double>(Column, 0) значение ColumnVector.X
49   Записывает в OutRot.at<double>(Column, 1) значение ColumnVector.Y
50   Записывает в OutRot.at<double>(Column, 2) значение ColumnVector.Z
```

<a id="sym-852966"></a>

## UE::TrackingAlignmentFunctionLibrary::ExtractUnrealTransform

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 54 · function

```
void UE::TrackingAlignmentFunctionLibrary::ExtractUnrealTransform(const cv::Mat & InRotation,const cv::Mat & InTranslation,FTransform & OutTransform)
```

AST · строки 54–74

```
56 Объявляет — FMatrix TransformationMatrix = FMatrix::Identity;
60 Цикл — for (int32 Column = 0; Column < 3; ++Column)
62   Вызывает TransformationMatrix.SetColumn(Column, FVector(InRotation.at<double>(Column, 0), InRotation.at<double>(Column, 1), InRotation.at<double>(Column, 2)))
66 Записывает в TransformationMatrix.M[3][0] значение InTranslation.at<double>(0)
67 Записывает в TransformationMatrix.M[3][1] значение InTranslation.at<double>(1)
68 Записывает в TransformationMatrix.M[3][2] значение InTranslation.at<double>(2)
70 Вызывает OutTransform.SetFromMatrix(TransformationMatrix)
73 Вызывает FOpenCVHelper::ConvertOpenCVToUnreal(OutTransform)
```

<a id="sym-852967"></a>

## UE::TrackingAlignmentFunctionLibrary::GetSamplesAsEyeInHandMats

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 76 · function

```
bool UE::TrackingAlignmentFunctionLibrary::GetSamplesAsEyeInHandMats(UTrackingAlignmentCalibrationProfile * InCalibrationProfile,std::vector<cv::Mat> & RGripper2Base,std::vector<cv::Mat> & TGripper2Base,std::vector<cv::Mat> & RTarget2Cam,std::vector<cv::Mat> & TTarget2Cam)
```

AST · строки 76–110

```
84 Если (InCalibrationProfile == nullptr || InCalibrationProfile->Samples.Num() < UTrackingAlignmentFunctionLibrary::GetMinimumRequiredTrackerAligmentSampleCount())
86   Возвращает false
89 Объявляет — const FTrackingAlignmentActors& TrackerAActors = InCalibrationProfile->TrackerAActors;
90 Объявляет — const FTrackingAlignmentActors& TrackerBActors = InCalibrationProfile->TrackerBActors;
92 Перебор — for (const FTrackingAlignmentSample& ThisSample : InCalibrationProfile->Samples)
94   Объявляет — cv::Mat TrackerAOpenCVRotation = cv::Mat(3, 3, CV_64FC1);
95   Объявляет — cv::Mat TrackerAOpenCVTranslation = cv::Mat(3, 1, CV_64FC1);
97   Объявляет — cv::Mat TrackerBOpenCVRotation = cv::Mat(3, 3, CV_64FC1);
98   Объявляет — cv::Mat TrackerBOpenCVTranslation = cv::Mat(3, 1, CV_64FC1);
100   Вызывает ExtractOpenCVTranslationAndRotation(ThisSample.TransformA, TrackerAOpenCVRotation, TrackerAOpenCVTranslation)
101   Вызывает ExtractOpenCVTranslationAndRotation(ThisSample.TransformB, TrackerBOpenCVRotation, TrackerBOpenCVTranslation)
103   Вызывает RGripper2Base.push_back(TrackerBOpenCVRotation)
104   Вызывает TGripper2Base.push_back(TrackerBOpenCVTranslation)
105   Вызывает RTarget2Cam.push_back(TrackerAOpenCVRotation)
106   Вызывает TTarget2Cam.push_back(TrackerAOpenCVTranslation)
109 Возвращает true
```

<a id="sym-852968"></a>

## UE::TrackingAlignmentFunctionLibrary::GetCam2Base

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 112 · function

```
FTransform UE::TrackingAlignmentFunctionLibrary::GetCam2Base(UTrackingAlignmentCalibrationProfile * InCalibrationProfile)
```

AST · строки 112–159

```
122 Объявляет — FTransform Cam2Base = FTransform::Identity;
124 Объявляет — std::vector<cv::Mat> RGripper2Base;
125 Объявляет — std::vector<cv::Mat> TGripper2Base;
126 Объявляет — std::vector<cv::Mat> RTarget2Cam;
127 Объявляет — std::vector<cv::Mat> TTarget2Cam;
129 Если (!GetSamplesAsEyeInHandMats(InCalibrationProfile, RGripper2Base, TGripper2Base, RTarget2Cam, TTarget2Cam))
131   Возвращает FTransform::Identity
135 Объявляет — cv::Mat OutRot = cv::Mat::eye(3, 3, CV_64FC1);
136 Объявляет — cv::Mat OutTra = cv::Mat::zeros(3, 1, CV_64FC1);
138 Объявляет — const cv::HandEyeCalibrationMethod CalibrationMethod = static_cast<cv::HandEyeCalibrationMethod>(HandEyeCalibrationSolveMethod);
141 Объявляет — std::vector<cv::Mat> RBase2Gripper;
142 Объявляет — std::vector<cv::Mat> TBase2Gripper;
143 Цикл — for (int32 SampleIdx = 0; SampleIdx < RGripper2Base.size(); ++SampleIdx)
145   Объявляет — cv::Mat InvertedR;
146   Объявляет — cv::Mat InvertedT;
147   Вызывает cv::transpose(RGripper2Base[SampleIdx], InvertedR)
148   Записывает в InvertedT значение -InvertedR * TGripper2Base[SampleIdx]
150   Вызывает RBase2Gripper.push_back(InvertedR)
151   Вызывает TBase2Gripper.push_back(InvertedT)
154 Вызывает cv::calibrateHandEye(RBase2Gripper, TBase2Gripper, RTarget2Cam, TTarget2Cam, OutRot, OutTra, CalibrationMethod)
156 Вызывает ExtractUnrealTransform(OutRot, OutTra, Cam2Base)
158 Возвращает Cam2Base
```

<a id="sym-852969"></a>

## UTrackingAlignmentFunctionLibrary::GetMinimumRequiredTrackerAligmentSampleCount

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 180 · function

```
int32 UTrackingAlignmentFunctionLibrary::GetMinimumRequiredTrackerAligmentSampleCount()
```

AST · строки 180–183

```
182 Возвращает 5
```

<a id="sym-852970"></a>

## UTrackingAlignmentFunctionLibrary::GetAlignedTrackerBOrigin

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 185 · function

```
FTransform UTrackingAlignmentFunctionLibrary::GetAlignedTrackerBOrigin(UTrackingAlignmentCalibrationProfile * InCalibrationProfile)
```

AST · строки 185–203

```
187 Если (InCalibrationProfile == nullptr)
189   Возвращает FTransform::Identity
192 Объявляет — FTransform Cam2Base = FTransform::Identity;
194 Ветка препроцессора — #if WITH_OPENCV
195   Записывает в Cam2Base значение UE::TrackingAlignmentFunctionLibrary::GetCam2Base(InCalibrationProfile)
196   Если (InCalibrationProfile->TrackerAActors.OriginActor.IsNull())
198     Возвращает Cam2Base.Inverse()
202 Возвращает Cam2Base.Inverse() * InCalibrationProfile->TrackerAActors.OriginActor->GetTransform()
```

<a id="sym-852971"></a>

## UTrackingAlignmentFunctionLibrary::FindAndUpdateOriginActor

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.cpp, строка 205 · function

```
bool UTrackingAlignmentFunctionLibrary::FindAndUpdateOriginActor(FTrackingAlignmentActors & InTrackingActors,AActor * & OutNewParentActor)
```

AST · строки 205–227

```
207 Если (InTrackingActors.SourceActor.IsNull())
209   Возвращает false
212 Объявляет — AActor* SourceActorReal = InTrackingActors.SourceActor.LoadSynchronous();
214 Если (SourceActorReal == nullptr)
216   Возвращает false
219 Если (AActor* AttachParentActor = SourceActorReal->GetAttachParentActor())
221   Записывает в InTrackingActors.OriginActor значение AttachParentActor
222   Записывает в OutNewParentActor значение AttachParentActor
223   Возвращает true
226 Возвращает false
```

<a id="sym-852972"></a>

## UTrackingAlignmentFunctionLibrary::GetMinimumRequiredTrackerAligmentSampleCount

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.h, строка 23 · prototype

```
int32 UTrackingAlignmentFunctionLibrary::GetMinimumRequiredTrackerAligmentSampleCount()
```

[Разбор связанной реализации](symbols-0853.md#sym-852969)

Комментарий исходника

```
Gets the minimum number of require tracker alignment samples to be able to calculate a Cam2Base value.
```

<a id="sym-852973"></a>

## UTrackingAlignmentFunctionLibrary::GetAlignedTrackerBOrigin

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.h, строка 30 · prototype

```
FTransform UTrackingAlignmentFunctionLibrary::GetAlignedTrackerBOrigin(UTrackingAlignmentCalibrationProfile * InCalibrationProfile)
```

[Разбор связанной реализации](symbols-0853.md#sym-852970)

Комментарий исходника

```
Given a UTrackingAlignmentCalibrationProfile, returns the calculated alignment origin for TrackerB space to Tracker A space.
Uses OpenCV to solve the space alignment using Eye-To-Hand calibration with the given calibration method.
```

<a id="sym-852974"></a>

## UTrackingAlignmentFunctionLibrary::FindAndUpdateOriginActor

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentBPLibrary.h, строка 34 · prototype

```
bool UTrackingAlignmentFunctionLibrary::FindAndUpdateOriginActor(FTrackingAlignmentActors & InTrackingActors,AActor * & OutNewParentActor)
```

[Разбор связанной реализации](symbols-0853.md#sym-852971)

Комментарий исходника

```
Given an actor being tracked, find and update its origin actor to the direct parent actor.
```

<a id="sym-852975"></a>

## UTrackingAlignmentCalibrationProfile::CaptureSample

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.cpp, строка 6 · function

```
bool UTrackingAlignmentCalibrationProfile::CaptureSample(FTrackingAlignmentSample & NewSample)
```

AST · строки 6–35

```
8 Если (TrackerAActors.SourceActor.IsNull() || TrackerBActors.SourceActor.IsNull())
10   Возвращает false
13 Объявляет — auto GetCapturedTransform = [](const FTrackingAlignmentActors& InActors) -> FTransform { AActor* SourceActor = InActors.SourceActor.LoadSynchronous(); FTransform OutTransform = SourceActor->GetTransform(); if (!InActors.OriginActor.IsNull()) { const AActor* OriginActor = InActors.OriginActor.LoadSynchronous(); OutTransform = OutTransform.GetRelativeTransform(OriginActor->GetTransform()); } return OutTransform; };
28 Вызывает Modify()
29 Записывает в NewSample.TransformA значение GetCapturedTransform(TrackerAActors)
30 Записывает в NewSample.TransformB значение GetCapturedTransform(TrackerBActors)
32 Вызывает Samples.Add(NewSample)
34 Возвращает true
```

<a id="sym-852976"></a>

## UTrackingAlignmentCalibrationProfile::CaptureSample::__anonf788a01a0102

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.cpp, строка 14 · function

```
FTransform UTrackingAlignmentCalibrationProfile::CaptureSample::__anonf788a01a0102(const FTrackingAlignmentActors& InActors)
```

Лямбда AST · строки 14–26

```
13 Захват лямбды — []
15 Объявляет — AActor* SourceActor = InActors.SourceActor.LoadSynchronous();
17 Объявляет — FTransform OutTransform = SourceActor->GetTransform();
19 Если (!InActors.OriginActor.IsNull())
21   Объявляет — const AActor* OriginActor = InActors.OriginActor.LoadSynchronous();
22   Записывает в OutTransform значение OutTransform.GetRelativeTransform(OriginActor->GetTransform())
25 Возвращает OutTransform
```

<a id="sym-852977"></a>

## UTrackingAlignmentCalibrationProfile::RemoveSample

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.cpp, строка 37 · function

```
bool UTrackingAlignmentCalibrationProfile::RemoveSample(int32 AtIndex)
```

AST · строки 37–47

```
39 Если (AtIndex >= 0 && AtIndex < Samples.Num())
41   Вызывает Modify()
42   Вызывает Samples.RemoveAt(AtIndex)
43   Возвращает true
46 Возвращает false
```

<a id="sym-852978"></a>

## UTrackingAlignmentCalibrationProfile::ClearSamples

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.cpp, строка 49 · function

```
void UTrackingAlignmentCalibrationProfile::ClearSamples()
```

AST · строки 49–53

```
51 Вызывает Modify()
52 Вызывает Samples.Empty()
```

<a id="sym-852979"></a>

## UTrackingAlignmentCalibrationProfile::CaptureSample

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.h, строка 33 · prototype

```
bool UTrackingAlignmentCalibrationProfile::CaptureSample(FTrackingAlignmentSample & NewSample)
```

[Разбор связанной реализации](symbols-0853.md#sym-852975)

Комментарий исходника

```
Capture and add a new sample for TrackerAActors and TrackerBActors, and write it into the out parameter NewSample.
```

<a id="sym-852980"></a>

## UTrackingAlignmentCalibrationProfile::RemoveSample

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.h, строка 37 · prototype

```
bool UTrackingAlignmentCalibrationProfile::RemoveSample(int32 AtIndex)
```

[Разбор связанной реализации](symbols-0853.md#sym-852977)

Комментарий исходника

```
Remove sample at the given index.
```

<a id="sym-852981"></a>

## UTrackingAlignmentCalibrationProfile::ClearSamples

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentCalibrationProfile.h, строка 41 · prototype

```
void UTrackingAlignmentCalibrationProfile::ClearSamples()
```

[Разбор связанной реализации](symbols-0853.md#sym-852978)

Комментарий исходника

```
Clear all current samples.
```

<a id="sym-852982"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/Private/TrackingAlignmentModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,TrackingAlignment)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-852983"></a>

## FTrackingAlignmentEditorModule::StartupModule

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 15 · function

```
void FTrackingAlignmentEditorModule::StartupModule()
```

AST · строки 15–23

```
17 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FTrackingAlignmentEditorModule::RegisterMenus))
19 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TrackerAlignmentPanelTabName, FOnSpawnTab::CreateRaw(this, &FTrackingAlignmentEditorModule::OnSpawnTrackerAlignment)) .SetDisplayName(NSLOCTEXT("TrackerAlignment", "TrackerAlignmentTabTitle", "Tracker Alignment")) .SetTooltipText(NSLOCTEXT("TrackerAlignment", "TrackerAlignmentTooltipText", "Open the Tracker Alignment tool")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-852984"></a>

## FTrackingAlignmentEditorModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 25 · function

```
void FTrackingAlignmentEditorModule::ShutdownModule()
```

AST · строки 25–29

```
28 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TrackerAlignmentPanelTabName)
```

<a id="sym-852985"></a>

## FTrackingAlignmentEditorModule::OnSpawnTrackerAlignment

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 32 · function

```
TSharedRef<class SDockTab> FTrackingAlignmentEditorModule::OnSpawnTrackerAlignment(const class FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 32–36

```
34 Объявляет — UEditorUtilityWidgetBlueprint* TrackerAlignmentEUW = LoadObject<UEditorUtilityWidgetBlueprint>(NULL, TEXT("/CameraCalibration/Widgets/EUW_TrackerAlignment.EUW_TrackerAlignment"), NULL, LOAD_None, NULL);
35 Возвращает TrackerAlignmentEUW->SpawnEditorUITab(SpawnTabArgs)
```

<a id="sym-852986"></a>

## FTrackingAlignmentEditorModule::RegisterMenus

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 38 · function

```
void FTrackingAlignmentEditorModule::RegisterMenus()
```

AST · строки 38–55

```
40 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
43 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window.VirtualProduction");
45 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("VirtualProduction");
46 Вызывает Section.AddMenuEntry( FName("TrackerAlignment"), LOCTEXT("TrackingAlignmentMenuSpawnTrackerAlignment", "Tracker Alignment"), LOCTEXT("TrackingAlignmentMenuSpawnTrackerAlignmentTooltip", "Open the Tracker Alignment tool"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Transform"), FUIAction(FExecuteAction::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(TrackerAlignmentPanelTabName); })) )
```

<a id="sym-852987"></a>

## FTrackingAlignmentEditorModule::RegisterMenus::__anon398f7d150102

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 51 · function

```
FTrackingAlignmentEditorModule::RegisterMenus::__anon398f7d150102()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TrackerAlignmentPanelTabName)
```

<a id="sym-852988"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/Private/TrackingAlignmentEditorModule.cpp, строка 60 · prototype

```
IMPLEMENT_MODULE(FTrackingAlignmentEditorModule,TrackingAlignmentEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-852989"></a>

## AnamorphicDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/AnamorphicDistortion.usf, строка 32 · function

```
float2 AnamorphicDistort(float2 InputUV)
```

AST · строки 32–78

```
36 Объявляет — float r_fb = (0.5) * sqrt(FilmbackSize.x*FilmbackSize.x + FilmbackSize.y*FilmbackSize.y);
38 Объявляет — float phi_mnt_rad = LensRotation * (PI / 180);
39 Объявляет — float cos_phi_mnt = cos(phi_mnt_rad);
40 Объявляет — float sin_phi_mnt = sin(phi_mnt_rad);
43 Объявляет — float x_dn = (InputUV.x - 0.5) * (FilmbackSize.x / r_fb);
44 Объявляет — float y_dn = (InputUV.y - 0.5) * (FilmbackSize.y / r_fb);
47 Записывает в x_dn значение x_dn / PixelAspect
50 Объявляет — float x_dn_rotated = (x_dn * cos_phi_mnt) + (y_dn * sin_phi_mnt);
51 Объявляет — float y_dn_rotated = (y_dn * cos_phi_mnt) - (x_dn * sin_phi_mnt);
54 Объявляет — float r_dn_sq = x_dn_rotated*x_dn_rotated + y_dn_rotated*y_dn_rotated;
55 Объявляет — float r_dn_4th = r_dn_sq * r_dn_sq;
56 Объявляет — float phi = atan2(y_dn_rotated, x_dn_rotated);
58 Объявляет — float x_dn_prime = x_dn_rotated * (1 + (CX02 * r_dn_sq) + (CX04 * r_dn_4th) + (CX22 * r_dn_sq * cos(2 * phi)) + (CX24 * r_dn_4th * cos(2 * phi)) + (CX44 * r_dn_4th * cos(4 * phi)));
59 Объявляет — float y_dn_prime = y_dn_rotated * (1 + (CY02 * r_dn_sq) + (CY04 * r_dn_4th) + (CY22 * r_dn_sq * cos(2 * phi)) + (CY24 * r_dn_4th * cos(2 * phi)) + (CY44 * r_dn_4th * cos(4 * phi)));
62 Записывает в x_dn_prime значение x_dn_prime * PixelAspect * Squeeze.x
63 Записывает в y_dn_prime значение y_dn_prime * Squeeze.y
66 Объявляет — float x_dn_prime_rotated = (x_dn_prime * cos_phi_mnt) - (y_dn_prime * sin_phi_mnt);
67 Объявляет — float y_dn_prime_rotated = (y_dn_prime * cos_phi_mnt) + (x_dn_prime * sin_phi_mnt);
70 Объявляет — float x_unit_prime = ((x_dn_prime_rotated * r_fb) / FilmbackSize.x) + 0.5;
71 Объявляет — float y_unit_prime = ((y_dn_prime_rotated * r_fb) / FilmbackSize.y) + 0.5;
73 Объявляет — float2 output_uv;
74 Записывает в output_uv.x значение x_unit_prime
75 Записывает в output_uv.y значение y_unit_prime
77 Возвращает output_uv
```

<a id="sym-852990"></a>

## Distort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/AnamorphicDistortion.usf, строка 80 · function

```
float2 Distort(float2 InputUV)
```

Возвращает результат AnamorphicDistort с аргументами InputUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает AnamorphicDistort(InputUV)
```

<a id="sym-852991"></a>

## IsDistortionWellOriented

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/AnamorphicDistortion.usf, строка 85 · function

```
bool IsDistortionWellOriented(float2 InputUV,float2 DistortedUV,float2 UVOffset)
```

AST · строки 85–96

```
87 Объявляет — float2 DistortedXOffset = Distort(InputUV + UVOffset * int2(1, 0));
88 Объявляет — float2 DistortedYOffset = Distort(InputUV + UVOffset * int2(0, 1));
90 Объявляет — float2 XOffset = DistortedXOffset - DistortedUV;
91 Объявляет — float2 YOffset = DistortedYOffset - DistortedUV;
93 Объявляет — bool bIsFrontFacing = (XOffset.x * YOffset.y - XOffset.y * YOffset.x) >= 0;
94 Объявляет — bool bIsRightSideUp = (XOffset.x * UVOffset.x) >= 0 && (YOffset.y * UVOffset.y) >= 0;
95 Возвращает bIsFrontFacing && bIsRightSideUp
```

<a id="sym-852992"></a>

## TryDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/AnamorphicDistortion.usf, строка 98 · function

```
float2 TryDistort(float2 InputUV)
```

AST · строки 98–107

```
100 Объявляет — float2 DistortedPosition = Distort(InputUV);
101 Объявляет — float2 UVOffset = 0.5 * ThreadIdToUV;
102 Объявляет — bool bIsOrientedWell = IsDistortionWellOriented(InputUV, DistortedPosition, UVOffset) && IsDistortionWellOriented(InputUV, DistortedPosition, -UVOffset);
106 Возвращает lerp(InputUV, DistortedPosition, bIsOrientedWell)
```

<a id="sym-852993"></a>

## BezierInterp

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BlendDisplacementMaps.usf, строка 28 · function

```
float2 BezierInterp(float2 P0,float2 P1,float2 P2,float2 P3,float Alpha)
```

AST · строки 28–38

```
30 Объявляет — float2 P01 = lerp(P0, P1, Alpha);
31 Объявляет — float2 P12 = lerp(P1, P2, Alpha);
32 Объявляет — float2 P23 = lerp(P2, P3, Alpha);
33 Объявляет — float2 P012 = lerp(P01, P12, Alpha);
34 Объявляет — float2 P123 = lerp(P12, P23, Alpha);
35 Объявляет — float2 P0123 = lerp(P012, P123, Alpha);
37 Возвращает P0123
```

<a id="sym-852994"></a>

## EvalAtTwoPoints

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BlendDisplacementMaps.usf, строка 40 · function

```
float2 EvalAtTwoPoints(float EvalTime,float Time0,float Time1,float2 Value0,float2 Value1,float Tangent0,float Tangent1)
```

AST · строки 40–63

```
42 Если (Time0 == Time1)
44   Возвращает Value0
47 Объявляет — float OneThird = 1.0f / 3.0f;
49 Объявляет — float Diff = Time1 - Time0;
50 Объявляет — float Alpha = (EvalTime - Time0) / Diff;
52 Объявляет — float2 DeltaValue = Value1 - Value0;
53 Объявляет — float2 TangentScale = DeltaValue / Diff;
54 Объявляет — float2 ScaledTangent0 = Tangent0 * TangentScale;
55 Объявляет — float2 ScaledTangent1 = Tangent1 * TangentScale;
57 Объявляет — float2 P0 = Value0;
58 Объявляет — float2 P3 = Value1;
59 Объявляет — float2 P1 = P0 + (ScaledTangent0 * Diff * OneThird);
60 Объявляет — float2 P2 = P3 - (ScaledTangent1 * Diff * OneThird);
62 Возвращает BezierInterp(P0, P1, P2, P3, Alpha)
```

<a id="sym-852995"></a>

## CoonsPatchBlend

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BlendDisplacementMaps.usf, строка 65 · function

```
float2 CoonsPatchBlend(float X,float Y,float2 Values[4])
```

AST · строки 65–89

```
67 Объявляет — float Alpha = 0.0;
68 Если (PatchCorners[0].x != PatchCorners[1].x)
70   Записывает в Alpha значение (X - PatchCorners[0].x) / (PatchCorners[1].x - PatchCorners[0].x)
73 Объявляет — float Beta = 0.0;
74 Если (PatchCorners[0].y != PatchCorners[3].y)
76   Записывает в Beta значение (Y - PatchCorners[0].y) / (PatchCorners[3].y - PatchCorners[0].y)
79 Объявляет — float2 X0Curve = EvalAtTwoPoints(X, PatchCorners[0].x, PatchCorners[1].x, Values[0], Values[1], PatchCorners[0].z, PatchCorners[1].z);
80 Объявляет — float2 X1Curve = EvalAtTwoPoints(X, PatchCorners[3].x, PatchCorners[2].x, Values[3], Values[2], PatchCorners[3].z, PatchCorners[2].z);
81 Объявляет — float2 Y0Curve = EvalAtTwoPoints(Y, PatchCorners[0].y, PatchCorners[3].y, Values[0], Values[3], PatchCorners[0].w, PatchCorners[3].w);
82 Объявляет — float2 Y1Curve = EvalAtTwoPoints(Y, PatchCorners[1].y, PatchCorners[2].y, Values[1], Values[2], PatchCorners[1].w, PatchCorners[2].w);
84 Объявляет — float2 Lx = lerp(X0Curve, X1Curve, Beta);
85 Объявляет — float2 Ly = lerp(Y0Curve, Y1Curve, Alpha);
86 Объявляет — float2 B = lerp(lerp(Values[0], Values[1], Alpha), lerp(Values[3], Values[2], Alpha), Beta);
88 Возвращает Lx + Ly - B
```

<a id="sym-852996"></a>

## BrownConradyUDDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BrownConradyUDDistortion.usf, строка 30 · function

```
float2 BrownConradyUDDistort(float2 InputUV)
```

AST · строки 30–71

```
34 Объявляет — float input_offset_x = bIsUD ? 0.5 : ImageCenter.x;
35 Объявляет — float input_offset_y = bIsUD ? 0.5 : ImageCenter.y;
37 Объявляет — float x_prime = (InputUV.x - input_offset_x) / FocalLength.x;
38 Объявляет — float y_prime = (InputUV.y - input_offset_y) / FocalLength.y;
40 Объявляет — float x_prime2 = x_prime * x_prime;
41 Объявляет — float y_prime2 = y_prime * y_prime;
43 Объявляет — float r2 = x_prime2 + y_prime2;
44 Объявляет — float r4 = r2 * r2;
45 Объявляет — float r6 = r2 * r2 * r2;
48 Объявляет — float dr_numerator = 1 + K1 * r2 + K2 * r4 + K3 * r6;
49 Объявляет — float dr_denominator = 1 + K4 * r2 + K5 * r4 + K6 * r6;
50 Объявляет — float dr = (abs(dr_denominator) < 0.00001) ? dr_numerator : (dr_numerator / dr_denominator);
53 Объявляет — float dtx = 2 * P1 * x_prime * y_prime + P2 * (r2 + 2 * x_prime2);
54 Объявляет — float dty = P1 * (r2 + 2 * y_prime2) + 2 * P2 * x_prime * y_prime;
57 Объявляет — float x_double_prime = (x_prime * dr) + dtx;
58 Объявляет — float y_double_prime = (y_prime * dr) + dty;
60 Объявляет — float output_offset_x = bIsUD ? ImageCenter.x : 0.5;
61 Объявляет — float output_offset_y = bIsUD ? ImageCenter.y : 0.5;
63 Объявляет — float x_undistort = (FocalLength.x * x_double_prime) + output_offset_x;
64 Объявляет — float y_undistort = (FocalLength.y * y_double_prime) + output_offset_y;
66 Объявляет — float2 result;
67 Записывает в result.x значение x_undistort
68 Записывает в result.y значение y_undistort
70 Возвращает result
```

<a id="sym-852997"></a>

## Distort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BrownConradyUDDistortion.usf, строка 73 · function

```
float2 Distort(float2 InputUV)
```

Возвращает результат BrownConradyUDDistort с аргументами InputUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает BrownConradyUDDistort(InputUV)
```

<a id="sym-852998"></a>

## IsDistortionWellOriented

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BrownConradyUDDistortion.usf, строка 78 · function

```
bool IsDistortionWellOriented(float2 InputUV,float2 DistortedUV,float2 UVOffset)
```

AST · строки 78–89

```
80 Объявляет — float2 DistortedXOffset = Distort(InputUV + UVOffset * int2(1, 0));
81 Объявляет — float2 DistortedYOffset = Distort(InputUV + UVOffset * int2(0, 1));
83 Объявляет — float2 XOffset = DistortedXOffset - DistortedUV;
84 Объявляет — float2 YOffset = DistortedYOffset - DistortedUV;
86 Объявляет — bool bIsFrontFacing = (XOffset.x * YOffset.y - XOffset.y * YOffset.x) >= 0;
87 Объявляет — bool bIsRightSideUp = (XOffset.x * UVOffset.x) >= 0 && (YOffset.y * UVOffset.y) >= 0;
88 Возвращает bIsFrontFacing && bIsRightSideUp
```

<a id="sym-852999"></a>

## TryDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/BrownConradyUDDistortion.usf, строка 91 · function

```
float2 TryDistort(float2 InputUV)
```

AST · строки 91–100

```
93 Объявляет — float2 DistortedPosition = Distort(InputUV);
94 Объявляет — float2 UVOffset = 0.5 * ThreadIdToUV;
95 Объявляет — bool bIsOrientedWell = IsDistortionWellOriented(InputUV, DistortedPosition, UVOffset) && IsDistortionWellOriented(InputUV, DistortedPosition, -UVOffset);
99 Возвращает lerp(InputUV, DistortedPosition, bIsOrientedWell)
```

<a id="sym-853000"></a>

## IsEqualCoordinate

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/CrosshairOverlay.usf, строка 24 · function

```
bool IsEqualCoordinate(float A,float B)
```

AST · строки 24–32

```
27 Если (abs(A - B) < 0.5)
29   Возвращает true
31 Возвращает false
```

