# Записи 1090001–1091000

[По модулям](README.md) · [Предыдущий том](symbols-1090.md) · [Следующий том](symbols-1092.md)

<a id="sym-1090001"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 801 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu(FMenuBuilder & MenuBuilder,const TArray<UMovieSceneTrack * > & InTracks)
```

AST · строки 801–833

```
803 Если (InTracks.IsEmpty())
805   Завершает вызов без значения
808 Вызывает MenuBuilder.BeginSection(TEXT("GeneralTrackOptions"), LOCTEXT("TrackNodeGeneralOptions", "Track Options"))
810 Объявляет — UStruct* const EvalOptionsStruct = FMovieSceneTrackEvalOptions::StaticStruct();
812 Объявляет — const FBoolProperty* const NearestSectionProperty = CastField<FBoolProperty>(EvalOptionsStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMovieSceneTrackEvalOptions, bEvalNearestSection)));
813 Объявляет — auto CanEvaluateNearest = [](const UMovieSceneTrack* const InTrack) { return InTrack->EvalOptions.bCanEvaluateNearestSection != 0; };
814 Если (NearestSectionProperty && InTracks.ContainsByPredicate(CanEvaluateNearest))
816   Объявляет — TFunction<bool(UMovieSceneTrack*)> Validator = CanEvaluateNearest;
817   Вызывает AddEvalOptionsPropertyMenuItem(MenuBuilder, NearestSectionProperty, Validator)
820 Объявляет — const FBoolProperty* const PrerollProperty = CastField<FBoolProperty>(EvalOptionsStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMovieSceneTrackEvalOptions, bEvaluateInPreroll)));
821 Если (PrerollProperty)
823   Вызывает AddEvalOptionsPropertyMenuItem(MenuBuilder, PrerollProperty)
826 Объявляет — const FBoolProperty* const PostrollProperty = CastField<FBoolProperty>(EvalOptionsStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMovieSceneTrackEvalOptions, bEvaluateInPostroll)));
827 Если (PostrollProperty)
829   Вызывает AddEvalOptionsPropertyMenuItem(MenuBuilder, PostrollProperty)
832 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090002"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu::__anonbeaca4450e02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 813 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu::__anonbeaca4450e02(const UMovieSceneTrack* const InTrack)
```

Лямбда AST · строки 813–813

```
813 Захват лямбды — []
813 Возвращает InTrack->EvalOptions.bCanEvaluateNearestSection != 0
```

<a id="sym-1090003"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 835 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 835–871

```
838 Объявляет — FViewModel* ViewModel = AsViewModel();
839 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = ViewModel ? ViewModel->FindAncestorOfType<FSequenceModel>() : nullptr;
841 Если (SequenceModel)
843   Если (UMovieScene* MovieScene = SequenceModel->GetMovieScene())
845     Если (!MovieScene->IsConditionClassAllowed(UMovieSceneCondition::StaticClass()))
847       Завершает вызов без значения
852 Объявляет — TArray<TPair<UMovieSceneTrack*, int32>> AllTrackRows = GetSelectedTrackRows();
853 Если (AllTrackRows.IsEmpty())
855   Завершает вызов без значения
859 Если (Algo::AnyOf(AllTrackRows, [](const TPair<UMovieSceneTrack*, int32> TrackRow) { return TrackRow.Key && !TrackRow.Key->SupportsMultipleRows(); }))
863   Завершает вызов без значения
866 Вызывает MenuBuilder.BeginSection(TEXT("TrackRowMetadata"))
870 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090004"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu::__anonbeaca4450f02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 859 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu::__anonbeaca4450f02(const TPair<UMovieSceneTrack*, int32> TrackRow)
```

Лямбда AST · строки 859–861

```
859 Захват лямбды — []
860 Возвращает TrackRow.Key && !TrackRow.Key->SupportsMultipleRows()
```

<a id="sym-1090005"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 873 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 873–882

```
875 Вызывает MenuBuilder.BeginSection(TEXT("Organize"), LOCTEXT("OrganizeContextMenuSectionName", "Organize"))
876 Вызывает BuildOrganizeContextMenu(MenuBuilder)
877 Вызывает MenuBuilder.EndSection()
879 Вызывает BuildTrackOptionsMenu(MenuBuilder, GetSelectedTracks())
880 Вызывает BuildTrackRowOptionsMenu(MenuBuilder)
881 Вызывает BuildDisplayOptionsMenu(MenuBuilder)
```

<a id="sym-1090006"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedSections

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 884 · function

```
TArray<UMovieSceneSection * > UE::Sequencer::FOutlinerItemModelMixin::GetSelectedSections() const
```

AST · строки 884–926

```
886 Объявляет — TArray<UMovieSceneSection*> Sections;
888 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
889 Если (!EditorViewModel.IsValid())
891   Возвращает Sections
894 Объявляет — const TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
895 Если (!Sequencer.IsValid())
897   Возвращает Sections
900 Объявляет — const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection();
901 Если (!Selection.IsValid())
903   Возвращает Sections
906 Перебор — for (const TViewModelPtr<FSectionModel> SectionModel : Selection->Outliner.Filter<FSectionModel>())
908   Если (UMovieSceneSection* const Section = SectionModel->GetSection())
910     Вызывает Sections.Add(Section)
914 Если (Sections.IsEmpty())
916   Перебор — for (const TViewModelPtr<ISectionOwnerExtension> SectionOwner : Selection->Outliner.Filter<ISectionOwnerExtension>())
918     Перебор — for (UMovieSceneSection* const Section : SectionOwner->GetSections())
920       Вызывает Sections.Add(Section)
925 Возвращает Sections
```

<a id="sym-1090007"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTracks

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 928 · function

```
TArray<UMovieSceneTrack * > UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTracks() const
```

AST · строки 928–951

```
930 Объявляет — TArray<UMovieSceneTrack*> AllTracks;
932 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
933 Если (!EditorViewModel.IsValid())
935   Возвращает AllTracks
938 Объявляет — const TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
939 Если (!Sequencer.IsValid())
941   Возвращает AllTracks
944 Объявляет — const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection();
945 Если (!Selection.IsValid())
947   Возвращает AllTracks
950 Возвращает Selection->GetSelectedTracks().Array()
```

<a id="sym-1090008"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTrackRows

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 953 · function

```
TArray<TPair<UMovieSceneTrack *,int32>> UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTrackRows() const
```

AST · строки 953–979

```
955 Объявляет — TArray<TPair<UMovieSceneTrack*, int32>> AllTrackRows;
957 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
958 Если (!EditorViewModel.IsValid())
960   Возвращает AllTrackRows
963 Объявляет — const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection();
964 Если (!Selection.IsValid())
966   Возвращает AllTrackRows
969 Перебор — for (const TViewModelPtr<ITrackRowExtension> TrackRowExtension : Selection->Outliner.Filter<ITrackRowExtension>())
971   Объявляет — UMovieSceneTrack* const Track = TrackRowExtension->GetParentTrack();
972   Если (IsValid(Track))
974     Вызывает AllTrackRows.Add(TPair<UMovieSceneTrack*, int32>(Track, TrackRowExtension->GetRowIndex()))
978 Возвращает AllTrackRows
```

<a id="sym-1090009"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 981 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 981–1093

```
983 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
984 Если (!EditorViewModel.IsValid())
986   Завершает вызов без значения
989 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
990 Если (!Sequencer.IsValid())
992   Завершает вызов без значения
995 Объявляет — const TArray<UMovieSceneSection*> Sections = GetSelectedSections();
996 Если (Sections.IsEmpty())
998   Завершает вызов без значения
1001 Объявляет — const TWeakPtr<FSequencer> WeakSequencer = Sequencer;
1003 Объявляет — FCanExecuteAction CanExecuteAction = FCanExecuteAction::CreateLambda([WeakSequencer] { return WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false; });
1008 Объявляет — const TArray<FColor> SectionColorTints = Sequencer->GetSequencerSettings()->GetSectionColorTints();
1010 Перебор — for (const FColor& SectionColorTint : SectionColorTints)
1012   Объявляет — TSharedPtr<SBox> ColorWidget = SNew(SBox) .WidthOverride(70.f) .HeightOverride(20.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("WhiteBrush"))) .BorderBackgroundColor(FLinearColor::FromSRGBColor(SectionColorTint)) ];
1021   Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateLambda([this, WeakSequencer, SectionColorTint] { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const TArray<UMovieSceneSection*> Sections = GetSelectedSections(); if (Sections.IsEmpty()) { return; } Sequencer->SetSectionColorTint(Sections, SectionColorTint); }), CanExecuteAction), ColorWidget.ToSharedRef())
1043 Вызывает MenuBuilder.AddSeparator()
1046 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearColorTintLabel", "Clear"), LOCTEXT("ClearColorTintTooltip", "Clear any assigned color tints"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakSequencer] { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const TArray<UMovieSceneSection*> Sections = GetSelectedSections(); if (Sections.IsEmpty()) { return; } Sequencer->SetSectionColorTint(Sections, FColor(0, 0, 0, 0)); }), CanExecuteAction))
1070 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditColorTintLabel", "Edit Color Tints..."), LOCTEXT("EditColorTintTooltip", "Edit the custom color tints"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakSequencer] { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const USequencerSettings* SequencerSettings = Sequencer->GetSequencerSettings(); if (!IsValid(SequencerSettings)) { return; } ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings")); SettingsModule.ShowViewer("Editor", "ContentEditors", *SequencerSettings->GetName()); }) ))
```

<a id="sym-1090010"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451002

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1004 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451002
```

Лямбда AST · строки 1004–1006

```
1003 Захват лямбды — [WeakSequencer]
1005 Возвращает WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false
```

<a id="sym-1090011"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451102

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1024 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451102
```

Лямбда AST · строки 1024–1038

```
1023 Захват лямбды — [this, WeakSequencer, SectionColorTint]
1025 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1026 Если (!Sequencer)
1028   Завершает вызов без значения
1031 Объявляет — const TArray<UMovieSceneSection*> Sections = GetSelectedSections();
1032 Если (Sections.IsEmpty())
1034   Завершает вызов без значения
1037 Вызывает Sequencer->SetSectionColorTint(Sections, SectionColorTint)
```

<a id="sym-1090012"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451202

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1052 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451202
```

Лямбда AST · строки 1052–1066

```
1051 Захват лямбды — [this, WeakSequencer]
1053 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1054 Если (!Sequencer)
1056   Завершает вызов без значения
1059 Объявляет — const TArray<UMovieSceneSection*> Sections = GetSelectedSections();
1060 Если (Sections.IsEmpty())
1062   Завершает вызов без значения
1065 Вызывает Sequencer->SetSectionColorTint(Sections, FColor(0, 0, 0, 0))
```

<a id="sym-1090013"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451302

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1076 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu::__anonbeaca4451302
```

Лямбда AST · строки 1076–1091

```
1075 Захват лямбды — [WeakSequencer]
1077 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1078 Если (!Sequencer)
1080   Завершает вызов без значения
1083 Объявляет — const USequencerSettings* SequencerSettings = Sequencer->GetSequencerSettings();
1084 Если (!IsValid(SequencerSettings))
1086   Завершает вызов без значения
1089 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
1090 Вызывает SettingsModule.ShowViewer("Editor", "ContentEditors", *SequencerSettings->GetName())
```

<a id="sym-1090014"></a>

## UE::Sequencer::FOutlinerItemModelMixin::HasCurves

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1095 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::HasCurves() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1095–1098

```
1097 Возвращает false
```

<a id="sym-1090015"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetUniquePathName

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1100 · function

```
TOptional<FString> UE::Sequencer::FOutlinerItemModelMixin::GetUniquePathName() const
```

AST · строки 1100–1107

```
1102 Объявляет — TStringBuilder<256> StringBuilder;
1103 Вызывает IOutlinerExtension::GetPathName(*AsViewModel(), StringBuilder)
1104 Объявляет — FString PathName(StringBuilder.ToString());
1105 Объявляет — TOptional<FString> FullPathName = PathName;
1106 Возвращает FullPathName
```

<a id="sym-1090016"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetCurveEditorTreeItem

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1109 · function

```
TSharedPtr<ICurveEditorTreeItem> UE::Sequencer::FOutlinerItemModelMixin::GetCurveEditorTreeItem() const
```

AST · строки 1109–1113

```
1111 Объявляет — TSharedRef<FViewModel> ThisShared(const_cast<FViewModel*>(AsViewModel())->AsShared());
1112 Возвращает TSharedPtr<ICurveEditorTreeItem>(ThisShared, const_cast<FOutlinerItemModelMixin*>(this))
```

<a id="sym-1090017"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1115 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 1115–1193

```
1117 Объявляет — using namespace UE::Sequencer;
1119 Объявляет — TSharedRef<FOutlinerItemModelMixin> SharedThis(AsViewModel()->AsShared(), this);
1121 Объявляет — auto GetCurveEditorHighlightText = [](TWeakPtr<FCurveEditor> InCurveEditor) -> FText { TSharedPtr<FCurveEditor> PinnedCurveEditor = InCurveEditor.Pin(); if (!PinnedCurveEditor) { return FText::GetEmpty(); } const FCurveEditorTreeFilter* Filter = PinnedCurveEditor->GetTree()->FindFilterByType(ECurveEditorTreeFilterType::Text); if (Filter) { return static_cast<const FCurveEditorTreeTextFilter*>(Filter)->InputText; } return FText::GetEmpty(); };
1138 Если (InColumnName == ColumnNames.Label)
1140   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(SharedThis, &FOutlinerItemModelMixin::GetIconBrush) .ColorAndOpacity(SharedThis, &FOutlinerItemModelMixin::GetIconTint) ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SImage) .Image(SharedThis, &FOutlinerItemModelMixin::GetIconOverlayBrush) ] + SOverlay::Slot() [ SNew(SSpacer) .Visibility(EVisibility::Visible) .ToolTipText(SharedThis, &FOutlinerItemModelMixin::GetIconToolTipText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 4.f, 0.f, 4.f)) [ SNew(STextBlock) .Text(SharedThis, &FOutlinerItemModelMixin::GetLabel) .Font(SharedThis, &FOutlinerItemModelMixin::GetLabelFont) .HighlightText_Static(GetCurveEditorHighlightText, InCurveEditor) .ToolTipText(SharedThis, &FOutlinerItemModelMixin::GetLabelToolTipText) ]
1183 Иначе
1183   Если (InColumnName == ColumnNames.SelectHeader)
1185     Возвращает SNew(SCurveEditorTreeSelect, InCurveEditor, InTreeItemID, TableRow)
1187   Иначе
1187     Если (InColumnName == ColumnNames.PinHeader)
1189       Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
1192 Возвращает nullptr
```

<a id="sym-1090018"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget::__anonbeaca4451402

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1122 · function

```
FText UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget::__anonbeaca4451402(TWeakPtr<FCurveEditor> InCurveEditor)
```

Лямбда AST · строки 1122–1136

```
1121 Захват лямбды — []
1123 Объявляет — TSharedPtr<FCurveEditor> PinnedCurveEditor = InCurveEditor.Pin();
1124 Если (!PinnedCurveEditor)
1126   Возвращает FText::GetEmpty()
1129 Объявляет — const FCurveEditorTreeFilter* Filter = PinnedCurveEditor->GetTree()->FindFilterByType(ECurveEditorTreeFilterType::Text);
1130 Если (Filter)
1132   Возвращает static_cast<const FCurveEditorTreeTextFilter*>(Filter)->InputText
1135 Возвращает FText::GetEmpty()
```

<a id="sym-1090019"></a>

## UE::Sequencer::FOutlinerItemModelMixin::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1195 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 1195–1197

```
1196 Пустое тело функции.
```

<a id="sym-1090020"></a>

## UE::Sequencer::FOutlinerItemModelMixin::PassesFilter

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1199 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

AST · строки 1199–1224

```
1201 Если (InFilter->GetType() == ECurveEditorTreeFilterType::Text)
1203   Объявляет — const FCurveEditorTreeTextFilter* Filter = static_cast<const FCurveEditorTreeTextFilter*>(InFilter);
1205   Объявляет — TViewModelPtr<const IOutlinerExtension> This = AsViewModel()->CastThisShared<IOutlinerExtension>();
1208   Перебор — for (const FCurveEditorTreeTextFilterTerm& Term : Filter->GetTerms())
1210     Если (!NodeMatchesTextFilterTerm(This, Term))
1212       Возвращает false
1216   Возвращает true
1218 Иначе
1218   Если (InFilter->GetType() == ISequencerModule::GetSequencerSelectionFilterType())
1220     Объявляет — const FSequencerSelectionCurveFilter* Filter = static_cast<const FSequencerSelectionCurveFilter*>(InFilter);
1221     Возвращает Filter->Match(AsViewModel()->AsShared())
1223 Возвращает false
```

<a id="sym-1090021"></a>

## UE::Sequencer::FEvaluableOutlinerItemModel::IsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1226 · function

```
bool UE::Sequencer::FEvaluableOutlinerItemModel::IsDeactivated() const
```

AST · строки 1226–1285

```
1228 Объявляет — const TParentFirstChildIterator<ITrackExtension> TrackDescendants = GetDescendantsOfType<ITrackExtension>(true);
1229 Объявляет — const TParentFirstChildIterator<ITrackRowExtension> TrackRowDescendants = GetDescendantsOfType<ITrackRowExtension>(true);
1231 Если (!TrackDescendants && !TrackRowDescendants)
1233   Возвращает false
1238 Объявляет — bool bNoTrackAreaModels = true;
1240 Перебор — for (const TViewModelPtr<ITrackExtension>& TrackNode : TrackDescendants)
1242   Объявляет — const UMovieSceneTrack* const Track = TrackNode->GetTrack();
1243   Если (!IsValid(Track))
1245     Переходит к следующей итерации — continue;
1248   Объявляет — const TViewModelPtr<ITrackAreaExtension> TrackAreaModel = TrackNode.ImplicitCast();
1249   Если (!TrackAreaModel->GetTrackAreaModelList())
1251     Переходит к следующей итерации — continue;
1254   Записывает в bNoTrackAreaModels значение false
1256   Если (!Track->IsEvalDisabled(/*bInCheckLocal=*/false))
1258     Возвращает false
1262 Перебор — for (const TViewModelPtr<ITrackRowExtension>& TrackRowNode : TrackRowDescendants)
1264   Объявляет — const UMovieSceneTrack* const Track = TrackRowNode->GetParentTrack();
1265   Если (!IsValid(Track))
1267     Переходит к следующей итерации — continue;
1270   Объявляет — const TViewModelPtr<ITrackAreaExtension> TrackAreaModel = TrackRowNode.ImplicitCast();
1271   Если (!TrackAreaModel->GetTrackAreaModelList())
1273     Переходит к следующей итерации — continue;
1276   Записывает в bNoTrackAreaModels значение false
1278   Если (!Track->IsRowEvalDisabled(TrackRowNode->GetRowIndex(), /*bInCheckLocal=*/false))
1280     Возвращает false
1284 Возвращает !bNoTrackAreaModels
```

<a id="sym-1090022"></a>

## UE::Sequencer::FEvaluableOutlinerItemModel::SetIsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 1287 · function

```
void UE::Sequencer::FEvaluableOutlinerItemModel::SetIsDeactivated(const bool bInIsDeactivated)
```

AST · строки 1287–1337

```
1289 Объявляет — bool bAnyChanged = false;
1291 Перебор — for (const TViewModelPtr<ITrackExtension>& TrackNode : GetDescendantsOfType<ITrackExtension>(true))
1293   Объявляет — UMovieSceneTrack* const Track = TrackNode->GetTrack();
1294   Если (!IsValid(Track))
1296     Переходит к следующей итерации — continue;
1300   Если (bInIsDeactivated != Track->IsEvalDisabled(/*bInCheckLocal=*/false))
1302     Вызывает Track->Modify()
1303     Вызывает Track->SetEvalDisabled(bInIsDeactivated)
1304     Записывает в bAnyChanged значение true
1308 Перебор — for (const TViewModelPtr<ITrackRowExtension>& TrackRowNode : GetDescendantsOfType<ITrackRowExtension>(true))
1310   Объявляет — UMovieSceneTrack* const Track = TrackRowNode->GetParentTrack();
1311   Если (!IsValid(Track))
1313     Переходит к следующей итерации — continue;
1317   Если (bInIsDeactivated != Track->IsRowEvalDisabled(TrackRowNode->GetRowIndex(), /*bInCheckLocal=*/false))
1319     Вызывает Track->Modify()
1320     Вызывает Track->SetRowEvalDisabled(bInIsDeactivated, TrackRowNode->GetRowIndex())
1321     Записывает в bAnyChanged значение true
1325 Если (bAnyChanged)
1327   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
1328   Если (EditorViewModel)
1330     Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
1331     Если (Sequencer)
1333       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1090023"></a>

## UE::Sequencer::FPossessableModel::FPossessableModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 33 · function

```
UE::Sequencer::FPossessableModel::FPossessableModel(FSequenceModel * InOwnerModel,const FMovieSceneBinding & InBinding,const FMovieScenePossessable & InPossessable)
```

AST · строки 33–37

```
34 Инициализирует — : FObjectBindingModel(InOwnerModel, InBinding)
36 Записывает в ParentObjectBindingID значение InPossessable.GetParent()
```

<a id="sym-1090024"></a>

## UE::Sequencer::FPossessableModel::~FPossessableModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 39 · function

```
UE::Sequencer::FPossessableModel::~FPossessableModel()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1090025"></a>

## UE::Sequencer::FPossessableModel::GetType

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 43 · function

```
EObjectBindingType UE::Sequencer::FPossessableModel::GetType() const
```

AST · строки 43–46

```
45 Возвращает EObjectBindingType::Possessable
```

<a id="sym-1090026"></a>

## UE::Sequencer::FPossessableModel::SupportsRebinding

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 48 · function

```
bool UE::Sequencer::FPossessableModel::SupportsRebinding() const
```

AST · строки 48–56

```
50 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
51 Объявляет — UMovieSceneSequence* Sequence = OwnerModel->GetSequence();
52 Вызывает check(MovieScene && Sequence)
54 Объявляет — const FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID);
55 Возвращает Possessable && Sequence->CanRebindPossessable(*Possessable)
```

<a id="sym-1090027"></a>

## UE::Sequencer::FPossessableModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 58 · function

```
void UE::Sequencer::FPossessableModel::OnConstruct()
```

AST · строки 58–83

```
60 Объявляет — using namespace UE::MovieScene;
62 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
63 Вызывает check(MovieScene)
65 Объявляет — const FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID);
66 Вызывает check(Possessable)
68 Объявляет — FScopedViewModelListHead RecycledHead(AsShared(), EViewModelListType::Recycled);
69 Вызывает GetChildrenForList(&OutlinerChildList).MoveChildrenTo<IRecyclableExtension>(RecycledHead.GetChildren(), IRecyclableExtension::CallOnRecycle)
71 Вызывает FObjectBindingModel::OnConstruct()
75 Объявляет — FViewModelChildren OutlinerChildren = GetChildrenForList(&OutlinerChildList);
76 Перебор — for (TViewModelPtr<FObjectBindingModel> Child : RecycledHead.GetChildren().IterateSubList<FObjectBindingModel>().ToArray())
78   Если (Child)
80     Вызывает OutlinerChildren.AddChild(Child)
```

<a id="sym-1090028"></a>

## UE::Sequencer::FPossessableModel::GetIconToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 85 · function

```
FText UE::Sequencer::FPossessableModel::GetIconToolTipText() const
```

AST · строки 85–121

```
87 Объявляет — TSharedPtr<ISequencer> Sequencer = GetEditor()->GetSequencer();
88 Если (Sequencer)
90   Объявляет — const int32 NumBoundObjects = Sequencer->FindObjectsInCurrentSequence(ObjectBindingID).Num();
91   Если (NumBoundObjects > 1)
93     Возвращает LOCTEXT("MultiplePossessableToolTip", "This item is bound to multiple objects.")
97 Объявляет — UMovieSceneSequence* Sequence = OwnerModel ? OwnerModel->GetSequence() : nullptr;
98 Если (Sequence)
100   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
102     Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBindingID))
104       Если (BindingReference.CustomBinding)
106         Объявляет — FText CustomTooltipText = BindingReference.CustomBinding->GetBindingTrackIconTooltip();
107         Если (CustomTooltipText.IsEmpty())
109           Записывает в CustomTooltipText значение FText::Format(LOCTEXT("DefaultCustomBindingTooltipText", "This is a custom binding of type {0}"), BindingReference.CustomBinding->GetBindingTypePrettyName())
111         Если (!CustomTooltipText.IsEmpty())
113           Возвращает CustomTooltipText
120 Возвращает LOCTEXT("PossessableToolTip", "This item is a possessable reference to an existing object.")
```

<a id="sym-1090029"></a>

## UE::Sequencer::FPossessableModel::GetIconOverlayBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 123 · function

```
const FSlateBrush * UE::Sequencer::FPossessableModel::GetIconOverlayBrush() const
```

AST · строки 123–161

```
125 Объявляет — TSharedPtr<ISequencer> Sequencer = GetEditor()->GetSequencer();
126 Если (Sequencer)
128   Объявляет — const int32 NumBoundObjects = Sequencer->FindObjectsInCurrentSequence(ObjectBindingID).Num();
129   Если (NumBoundObjects > 1)
131     Возвращает FAppStyle::GetBrush("Sequencer.MultipleIconOverlay")
135 Объявляет — UMovieSceneSequence* Sequence = OwnerModel ? OwnerModel->GetSequence() : nullptr;
136 Если (Sequence)
138   Объявляет — const FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(ObjectBindingID);
139   Если (Possessable && Possessable->GetSpawnableObjectBindingID().IsValid())
141     Возвращает FAppStyle::GetBrush("Sequencer.ProxyIconOverlay")
144   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
146     Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBindingID))
148       Если (const FSlateBrush* CustomBrush = BindingReference.CustomBinding ? BindingReference.CustomBinding->GetBindingTrackCustomIconOverlay().GetIcon() : nullptr)
150         Возвращает CustomBrush
154   Иначе
154     Если (const FSlateBrush* CustomBrush = Sequence->GetCustomBrushForBinding(ObjectBindingID))
156       Возвращает CustomBrush
160 Возвращает nullptr
```

<a id="sym-1090030"></a>

## UE::Sequencer::FPossessableModel::FindObjectClass

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 163 · function

```
const UClass * UE::Sequencer::FPossessableModel::FindObjectClass() const
```

AST · строки 163–215

```
165 Объявляет — const UClass* Class = UObject::StaticClass();
166 Если (OwnerModel)
168   Если (UMovieScene* MovieScene = OwnerModel->GetMovieScene())
170     Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID);
171     Если (TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer())
173       Объявляет — UMovieSceneSequence* Sequence = OwnerModel->GetSequence();
174       Объявляет — FGuid BindingID = ObjectBindingID;
175       Объявляет — FMovieSceneSequenceID SequenceID = Sequencer->GetFocusedTemplateID();
177       Операция — using VisitedKeyType = TTuple<UMovieSceneSequence*, FGuid>;
178       Объявляет — TSet<VisitedKeyType, DefaultKeyFuncs<VisitedKeyType>, TInlineSetAllocator<8>> VisitedBindings;
179       Вызывает VisitedBindings.Add(MakeTuple(Sequence, BindingID))
182       Цикл с условием — while (Possessable && Possessable->GetSpawnableObjectBindingID().IsValid())
184         Записывает в SequenceID значение Possessable->GetSpawnableObjectBindingID().ResolveSequenceID(SequenceID, *Sequencer)
185         Записывает в BindingID значение Possessable->GetSpawnableObjectBindingID().GetGuid()
186         Записывает в Sequence значение Sequencer->GetSharedPlaybackState()->GetSequence(SequenceID)
188         Если (!Sequence)
191           Возвращает Class
193         Если (VisitedBindings.Contains(MakeTuple(Sequence, BindingID)))
196           Возвращает nullptr
199         Вызывает VisitedBindings.Add(MakeTuple(Sequence, BindingID))
200         Записывает в Possessable значение Sequence->GetMovieScene()->FindPossessable(BindingID)
203       Если (UObject* Template = MovieSceneHelpers::GetObjectTemplate(Sequence, BindingID, Sequencer->GetSharedPlaybackState()))
205         Записывает в Class значение Template->GetClass()
207       Иначе
207         Если (Possessable && Possessable->GetPossessedObjectClass() != nullptr)
209           Записывает в Class значение Possessable->GetPossessedObjectClass()
214 Возвращает Class
```

<a id="sym-1090031"></a>

## UE::Sequencer::FPossessableModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 217 · function

```
void UE::Sequencer::FPossessableModel::Delete()
```

AST · строки 217–251

```
219 Вызывает FObjectBindingModel::Delete()
221 Объявляет — UMovieSceneSequence* Sequence = OwnerModel ? OwnerModel->GetSequence() : nullptr;
222 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
224 Если (MovieScene)
226   Вызывает MovieScene->Modify()
228   Если (MovieScene->RemovePossessable(ObjectBindingID))
230     Вызывает Sequence->Modify()
231     Если (OwnerModel)
233       Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
235       Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
237         Объявляет — int32 BindingIndex = 0;
238         Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBindingID))
240           Если (BindingReference.CustomBinding && BindingReference.CustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
242             Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(ObjectBindingID, OwnerModel->GetSequenceID(), Sequencer->GetSharedPlaybackState(), BindingIndex)
244           Операция — BindingIndex++
248     Вызывает Sequence->UnbindPossessableObjects(ObjectBindingID)
```

<a id="sym-1090032"></a>

## UE::Sequencer::FPossessableModel::GetInvalidBindingLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/PossessableModel.cpp, строка 253 · function

```
FSlateColor UE::Sequencer::FPossessableModel::GetInvalidBindingLabelColor() const
```

AST · строки 253–286

```
255 Объявляет — UMovieSceneSequence* Sequence = OwnerModel ? OwnerModel->GetSequence() : nullptr;
256 Объявляет — UMovieScene* MovieScene = (OwnerModel && Sequence) ? OwnerModel->GetMovieScene() : nullptr;
257 Объявляет — FMovieScenePossessable* Possessable = MovieScene ? MovieScene->FindPossessable(ObjectBindingID) : nullptr;
258 Если (Possessable)
260   Если (Possessable->GetSpawnableObjectBindingID().IsValid())
262     Возвращает FSlateColor::UseSubduedForeground()
264   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
266     Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBindingID))
268       Если (BindingReference.Locator.IsEmpty())
270         Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
271         Если (BindingReference.CustomBinding == nullptr)
274           Возвращает FLinearColor::Yellow
276         Иначе
276           Если (BindingReference.CustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
278             Возвращает FSlateColor::UseSubduedForeground()
285 Возвращает FLinearColor::Red
```

<a id="sym-1090033"></a>

## UE::Sequencer::FSectionModel_StretchParams::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 25 · prototype

```
UE::Sequencer::FSectionModel_StretchParams::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID(FSectionModel_StretchParams)
```

[Одноимённые определения макроса](macros.md#macro-1978)

<a id="sym-1090034"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 39 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FSectionModel_StretchParams)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1090035"></a>

## UE::Sequencer::FSectionModel::FSectionModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 41 · function

```
UE::Sequencer::FSectionModel::FSectionModel()
```

AST · строки 41–45

```
42 Инициализирует — : ChannelList(FTrackModel::GetTopLevelChannelType() | EViewModelListType::Generic)
44 Вызывает RegisterChildList(&ChannelList)
```

<a id="sym-1090036"></a>

## UE::Sequencer::FSectionModel::~FSectionModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 48 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Sequencer::FSectionModel::~FSectionModel()
```

AST · строки 48–52

```
50 Вызывает SectionInterface.Reset()
51 Вызывает WeakSection.Reset()
```

<a id="sym-1090037"></a>

## UE::Sequencer::FSectionModel::InitializeSection

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 55 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Sequencer::FSectionModel::InitializeSection(TSharedPtr<ISequencerSection> InSectionInterface)
```

Выполняет присваивание SectionInterface из InSectionInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в SectionInterface значение InSectionInterface
```

<a id="sym-1090038"></a>

## UE::Sequencer::FSectionModel::InitializeObject

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 60 · function

```
void UE::Sequencer::FSectionModel::InitializeObject(TWeakObjectPtr<> InWeakObject)
```

AST · строки 60–70

```
62 Объявляет — UMovieSceneSection* Section = CastChecked<UMovieSceneSection>(InWeakObject.Get());
64 Записывает в WeakSection значение Section
66 Вызывает Section->EventHandlers.Link(this)
67 Вызывает Section->UMovieSceneSignedObject::EventHandlers.Link(this)
69 Вызывает UpdateCachedData()
```

<a id="sym-1090039"></a>

## UE::Sequencer::FSectionModel::GetObject

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 72 · function

```
UObject * UE::Sequencer::FSectionModel::GetObject() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает WeakSection.Get()
```

<a id="sym-1090040"></a>

## UE::Sequencer::FSectionModel::GetRange

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 77 · function

```
TRange<FFrameNumber> UE::Sequencer::FSectionModel::GetRange() const
```

AST · строки 77–81

```
79 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
80 Возвращает Section ? Section->GetRange() : TRange<FFrameNumber>::Empty()
```

<a id="sym-1090041"></a>

## UE::Sequencer::FSectionModel::GetSection

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 83 · function

```
UMovieSceneSection * UE::Sequencer::FSectionModel::GetSection() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает WeakSection.Get()
```

<a id="sym-1090042"></a>

## UE::Sequencer::FSectionModel::GetSectionInterface

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 88 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::FSectionModel::GetSectionInterface() const
```

AST · строки 88–91

```
90 Возвращает SectionInterface
```

<a id="sym-1090043"></a>

## UE::Sequencer::FSectionModel::GetParentSectionOwnerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 93 · function

```
TViewModelPtr<ISectionOwnerExtension> UE::Sequencer::FSectionModel::GetParentSectionOwnerModel() const
```

AST · строки 93–96

```
95 Возвращает FindAncestorOfType<ISectionOwnerExtension>()
```

<a id="sym-1090044"></a>

## UE::Sequencer::FSectionModel::GetParentTrackModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 98 · function

```
TViewModelPtr<ITrackExtension> UE::Sequencer::FSectionModel::GetParentTrackModel() const
```

AST · строки 98–101

```
100 Возвращает FindAncestorOfType<ITrackExtension>()
```

<a id="sym-1090045"></a>

## UE::Sequencer::FSectionModel::GetParentTrackExtension

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 103 · function

```
TViewModelPtr<ITrackExtension> UE::Sequencer::FSectionModel::GetParentTrackExtension() const
```

AST · строки 103–106

```
105 Возвращает FindAncestorOfType<ITrackExtension>()
```

<a id="sym-1090046"></a>

## UE::Sequencer::FSectionModel::GetPreRollFrames

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 108 · function

```
int32 UE::Sequencer::FSectionModel::GetPreRollFrames() const
```

AST · строки 108–112

```
110 Объявляет — UMovieSceneSection* Section = GetSection();
111 Возвращает Section ? Section->GetPreRollFrames() : 0
```

<a id="sym-1090047"></a>

## UE::Sequencer::FSectionModel::GetPostRollFrames

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 114 · function

```
int32 UE::Sequencer::FSectionModel::GetPostRollFrames() const
```

AST · строки 114–118

```
116 Объявляет — UMovieSceneSection* Section = GetSection();
117 Возвращает Section ? Section->GetPostRollFrames() : 0
```

<a id="sym-1090048"></a>

## UE::Sequencer::FSectionModel::CreateTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 120 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::FSectionModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

AST · строки 120–130

```
122 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
123 Если (!Section)
125   Возвращает nullptr
128 Объявляет — TSharedPtr<FSequencer> Sequencer = InParams.Editor->CastThisChecked<FSequencerEditorViewModel>()->GetSequencerImpl();
129 Возвращает SNew(SSequencerSection, Sequencer, SharedThis(this), InParams.OwningTrackLane)
```

<a id="sym-1090049"></a>

## UE::Sequencer::FSectionModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 132 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FSectionModel::ArrangeVirtualTrackLaneView() const
```

AST · строки 132–141

```
134 Объявляет — using namespace UE::MovieScene;
137 Объявляет — TSharedPtr<const IViewSpaceClientExtension> ViewSpaceClient = CastThisShared<const IViewSpaceClientExtension>();
139 Объявляет — FGuid ViewSpaceID = ViewSpaceClient ? ViewSpaceClient->GetViewSpaceID() : FGuid();
140 Возвращает FTrackLaneVirtualAlignment::Proportional(SectionRange, 1.f, VAlign_Center, ViewSpaceID)
```

<a id="sym-1090050"></a>

## UE::Sequencer::FSectionModel::GetLayerBarRange

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 143 · function

```
TRange<FFrameNumber> UE::Sequencer::FSectionModel::GetLayerBarRange() const
```

AST · строки 143–146

```
145 Возвращает LayerBarRange
```

<a id="sym-1090051"></a>

## UE::Sequencer::FSectionModel::OffsetLayerBar

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 148 · function

```
void UE::Sequencer::FSectionModel::OffsetLayerBar(FFrameNumber Amount)
```

AST · строки 148–156

```
150 Если (UMovieSceneSection* Section = WeakSection.Get())
152   Вызывает Section->Modify()
153   Вызывает Section->MoveSection(Amount)
154   Вызывает Section->MarkAsChanged()
```

<a id="sym-1090052"></a>

## UE::Sequencer::FSectionModel::OnModifiedDirectly

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 158 · function

```
void UE::Sequencer::FSectionModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

Передаёт управление UpdateCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает UpdateCachedData()
```

<a id="sym-1090053"></a>

## UE::Sequencer::FSectionModel::UpdateCachedData

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 163 · function

```
void UE::Sequencer::FSectionModel::UpdateCachedData()
```

AST · строки 163–210

```
165 Записывает в SectionRange значение TRange<FFrameNumber>::Empty()
166 Записывает в LayerBarRange значение TRange<FFrameNumber>::Empty()
168 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
169 Если (!Section)
171   Завершает вызов без значения
174 Записывает в SectionRange значение Section->GetRange()
177 Объявляет — TRange<FFrameNumber> KeyRangeHull = TRange<FFrameNumber>::Empty();
179 Если (SectionRange.GetLowerBound().IsClosed() && SectionRange.GetUpperBound().IsClosed())
181   Записывает в KeyRangeHull значение SectionRange
183 Иначе
183   Если (SectionRange.GetLowerBound().IsClosed())
185     Записывает в KeyRangeHull значение TRange<FFrameNumber>::Inclusive(SectionRange.GetLowerBoundValue(), SectionRange.GetLowerBoundValue())
187   Иначе
187     Если (SectionRange.GetUpperBound().IsClosed())
189       Записывает в KeyRangeHull значение TRange<FFrameNumber>::Inclusive(SectionRange.GetUpperBoundValue(), SectionRange.GetUpperBoundValue())
193 Объявляет — const FMovieSceneChannelProxy& Proxy = Section->GetChannelProxy();
194 Перебор — for (const FMovieSceneChannelEntry& Entry : Proxy.GetAllEntries())
196   Перебор — for (const FMovieSceneChannel* Channel : Entry.GetChannels())
198     Объявляет — TRange<FFrameNumber> ChannelRange = Channel->ComputeEffectiveRange();
199     Если (!ChannelRange.IsEmpty() && !ChannelRange.GetLowerBound().IsOpen() && !ChannelRange.GetUpperBound().IsOpen())
201       Записывает в KeyRangeHull значение TRange<FFrameNumber>::Hull(ChannelRange, KeyRangeHull)
206 Если (!KeyRangeHull.IsEmpty() && KeyRangeHull.GetLowerBound().IsClosed() && KeyRangeHull.GetUpperBound().IsClosed())
208   Записывает в LayerBarRange значение TRange<FFrameNumber>::Intersection(KeyRangeHull, SectionRange)
```

<a id="sym-1090054"></a>

## UE::Sequencer::FSectionModel::OnRowChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 212 · function

```
void UE::Sequencer::FSectionModel::OnRowChanged(UMovieSceneSection *)
```

AST · строки 212–214

```
213 Пустое тело функции.
```

<a id="sym-1090055"></a>

## UE::Sequencer::FSectionModel::IsSelectable

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 216 · function

```
ESelectionIntent UE::Sequencer::FSectionModel::IsSelectable() const
```

AST · строки 216–224

```
218 Если (GetRange() == TRange<FFrameNumber>::All())
221   Возвращает ESelectionIntent::ContextMenu
223 Возвращает ESelectionIntent::Any
```

<a id="sym-1090056"></a>

## UE::Sequencer::FSectionModel::AddToSnapField

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 226 · function

```
void UE::Sequencer::FSectionModel::AddToSnapField(const ISnapCandidate & Candidate,ISnapField & SnapField) const
```

AST · строки 226–256

```
228 Объявляет — UMovieSceneSection* Section = GetSection();
229 Если (!Section)
231   Завершает вызов без значения
234 Если (Candidate.AreSectionBoundsApplicable(Section))
236   Если (Section->HasStartFrame())
238     Вызывает SnapField.AddSnapPoint(FSnapPoint{ FSnapPoint::SectionBounds, Section->GetInclusiveStartFrame() })
241   Если (Section->HasEndFrame())
243     Вызывает SnapField.AddSnapPoint(FSnapPoint{ FSnapPoint::SectionBounds, Section->GetExclusiveEndFrame() })
247 Если (Candidate.AreSectionCustomSnapsApplicable(Section))
249   Объявляет — TArray<FFrameNumber> CustomSnaps;
250   Вызывает Section->GetSnapTimes(CustomSnaps, false)
251   Перебор — for (FFrameNumber Time : CustomSnaps)
253     Вызывает SnapField.AddSnapPoint(FSnapPoint{ FSnapPoint::CustomSection, Time })
```

<a id="sym-1090057"></a>

## UE::Sequencer::FSectionModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 258 · function

```
bool UE::Sequencer::FSectionModel::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 258–261

```
260 Возвращает true
```

<a id="sym-1090058"></a>

## UE::Sequencer::FSectionModel::OnBeginDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 263 · function

```
void UE::Sequencer::FSectionModel::OnBeginDrag(IDragOperation & DragOperation)
```

AST · строки 263–278

```
265 Если (UMovieSceneSection* Section = GetSection())
267   Вызывает DragOperation.AddModel(SharedThis(this))
269   Если (Section->HasStartFrame())
271     Вызывает DragOperation.AddSnapTime(Section->GetInclusiveStartFrame())
273   Если (Section->HasEndFrame())
275     Вызывает DragOperation.AddSnapTime(Section->GetExclusiveEndFrame())
```

<a id="sym-1090059"></a>

## UE::Sequencer::FSectionModel::OnEndDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 280 · function

```
void UE::Sequencer::FSectionModel::OnEndDrag(IDragOperation & DragOperation)
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-1090060"></a>

## UE::Sequencer::FSectionModel::OnInitiateStretch

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 284 · function

```
void UE::Sequencer::FSectionModel::OnInitiateStretch(IStretchOperation & StretchOperation,EStretchConstraint Constraint,FStretchParameters * InOutGlobalParameters)
```

AST · строки 284–320

```
286 Объявляет — UMovieSceneSection* Section = GetSection();
287 Объявляет — const bool bIsValid = Section && !Section->IsLocked() && !LayerBarRange.IsEmpty();
288 Если (bIsValid)
290   Вызывает StretchOperation.DoNotSnapTo(SharedThis(this))
292   Объявляет — FStretchParameters StrechParams;
294   Если (Constraint == EStretchConstraint::AnchorToStart)
296     Записывает в StrechParams.Anchor значение LayerBarRange.GetLowerBoundValue().Value
297     Записывает в StrechParams.Handle значение LayerBarRange.GetUpperBoundValue().Value
299     Если (InOutGlobalParameters->Anchor > StrechParams.Anchor)
301       Записывает в InOutGlobalParameters->Anchor значение StrechParams.Anchor
304   Иначе
306     Записывает в StrechParams.Anchor значение LayerBarRange.GetUpperBoundValue().Value
307     Записывает в StrechParams.Handle значение LayerBarRange.GetLowerBoundValue().Value
309     Если (InOutGlobalParameters->Anchor < StrechParams.Anchor)
311       Записывает в InOutGlobalParameters->Anchor значение StrechParams.Anchor
315   Объявляет — TSharedPtr<FSectionModel> This = SharedThis(this);
317   Объявляет — const int32 Priority = GetHierarchicalDepth();
318   Вызывает StretchOperation.InitiateStretch(This, This, Priority, StrechParams)
```

<a id="sym-1090061"></a>

## UE::Sequencer::FSectionModel::OnBeginStretch

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 322 · function

```
EStretchResult UE::Sequencer::FSectionModel::OnBeginStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

AST · строки 322–365

```
324 Объявляет — UMovieSceneSection* Section = GetSection();
325 Объявляет — const bool bIsValid = Section && !Section->IsLocked();
326 Если (!bIsValid)
328   Возвращает EStretchResult::Failure
331 Вызывает Section->Modify()
333 Объявляет — FSectionModel_StretchParams& StretchData = AddDynamicExtension<FSectionModel_StretchParams>();
334 Записывает в StretchData.PreStretchSectionRange значение Section->GetRange()
336 Объявляет — const double Anchor = InOutParameters->Anchor;
337 Объявляет — const double StartUnit = InOutParameters->Handle - InOutParameters->Anchor;
339 Объявляет — TArray<FFrameNumber> KeyTimesScratch;
341 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
342 Перебор — for (const FMovieSceneChannelEntry& Entry : ChannelProxy.GetAllEntries())
344   Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
345   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
347     Вызывает KeyTimesScratch.Reset()
349     Объявляет — FSectionModel_StretchParams::FChannelKeys& Keys = StretchData.ChannelKeys.Emplace_GetRef();
350     Записывает в Keys.Channel значение ChannelProxy.MakeHandle(Entry.GetChannelTypeName(), ChannelIndex)
352     Вызывает Channels[ChannelIndex]->GetKeys(TRange<FFrameNumber>::All(), &KeyTimesScratch, &Keys.Handles)
354     Объявляет — const int32 NumKeys = KeyTimesScratch.Num();
355     Вызывает Keys.StretchFactors.SetNumUninitialized(NumKeys)
356     Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
358       Объявляет — const double KeyTimeAsDecimal = KeyTimesScratch[KeyIndex].Value;
359       Записывает в Keys.StretchFactors[KeyIndex] значение (KeyTimeAsDecimal - Anchor) / StartUnit
364 Возвращает EStretchResult::Success
```

<a id="sym-1090062"></a>

## UE::Sequencer::FSectionModel::OnStretch

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 367 · function

```
void UE::Sequencer::FSectionModel::OnStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

AST · строки 367–444

```
369 Объявляет — UMovieSceneSection* Section = GetSection();
370 Объявляет — const bool bIsValid = Section && !Section->IsLocked();
371 Если (!ensure(bIsValid))
373   Завершает вызов без значения
378 Объявляет — FSectionModel_StretchParams* StretchData = CastThis<FSectionModel_StretchParams>();
379 Если (!StretchData)
381   Завершает вызов без значения
384 Объявляет — const double StretchDelta = ScreenParameters.CurrentDragPosition.AsDecimal() - ScreenParameters.DragStartPosition.AsDecimal();
386 Объявляет — const double Anchor = InOutParameters->Anchor;
387 Объявляет — const double StartUnit = InOutParameters->Handle - InOutParameters->Anchor;
388 Объявляет — const double Unit = StartUnit + StretchDelta;
390 Объявляет — TArray<FFrameNumber> NewTimesScratch;
391 Перебор — for (FSectionModel_StretchParams::FChannelKeys& ChannelData : StretchData->ChannelKeys)
393   Объявляет — FMovieSceneChannel* Channel = ChannelData.Channel.Get();
394   Если (!Channel)
396     Переходит к следующей итерации — continue;
400   Объявляет — const int32 NumKeys = ChannelData.StretchFactors.Num();
403   Вызывает NewTimesScratch.SetNumUninitialized(NumKeys)
404   Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
406     Объявляет — const double NewTime = Anchor + Unit * ChannelData.StretchFactors[Index];
407     Записывает в NewTimesScratch[Index] значение FFrameNumber(static_cast<int32>(FMath::RoundToDouble(NewTime)))
410   Вызывает Channel->SetKeyTimes(ChannelData.Handles, NewTimesScratch)
412   Вызывает ChannelData.Channel.Get()
416 Объявляет — TRange<FFrameNumber> NewSectionRange = StretchData->PreStretchSectionRange;
417 Если (NewSectionRange.GetLowerBound().IsClosed())
419   Объявляет — const double BoundAsDecimal = NewSectionRange.GetLowerBoundValue().Value;
420   Объявляет — const double StretchFactor = (BoundAsDecimal - Anchor) / StartUnit;
422   Объявляет — const double NewTime = Anchor + Unit * StretchFactor;
424   Объявляет — FFrameNumber NewBound = FFrameNumber(static_cast<int32>(FMath::RoundToDouble(NewTime)));
425   Вызывает NewSectionRange.SetLowerBoundValue(NewBound)
427 Если (NewSectionRange.GetUpperBound().IsClosed())
429   Объявляет — const double BoundAsDecimal = NewSectionRange.GetUpperBoundValue().Value;
430   Объявляет — const double StretchFactor = (BoundAsDecimal - Anchor) / StartUnit;
432   Объявляет — const double NewTime = Anchor + Unit * StretchFactor;
434   Объявляет — FFrameNumber NewBound = FFrameNumber(static_cast<int32>(FMath::RoundToDouble(NewTime)));
435   Вызывает NewSectionRange.SetUpperBoundValue(NewBound)
438 Если (!NewSectionRange.IsEmpty() && !NewSectionRange.IsDegenerate())
440   Вызывает Section->SetRange(NewSectionRange)
443 Вызывает Section->MarkAsChanged()
```

<a id="sym-1090063"></a>

## UE::Sequencer::FSectionModel::OnEndStretch

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 446 · function

```
void UE::Sequencer::FSectionModel::OnEndStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

AST · строки 446–449

```
447 Пустое тело функции.
```

<a id="sym-1090064"></a>

## UE::Sequencer::FSectionModel::GetUnderlappingSections

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 451 · function

```
TArray<FOverlappingSections> UE::Sequencer::FSectionModel::GetUnderlappingSections()
```

AST · строки 451–507

```
453 Объявляет — UMovieSceneSection* ThisSection = GetSection();
454 Объявляет — TViewModelPtr<ITrackAreaExtension> Parent = CastParent<ITrackAreaExtension>();
455 Если (!Parent || !ThisSection)
457   Возвращает TArray<FOverlappingSections>()
460 Объявляет — TRange<FFrameNumber> ThisSectionRange = ThisSection->GetRange();
462 Объявляет — TMovieSceneEvaluationTree<TSharedPtr<FSectionModel>> OverlapTree;
465 Перебор — for (TSharedPtr<FSectionModel> Sibling : Parent->GetTrackAreaModelListAs<FSectionModel>())
467   Объявляет — UMovieSceneSection* SiblingSection = Sibling->GetSection();
471   Если (!SiblingSection || SiblingSection == ThisSection || SiblingSection->GetOverlapPriority() > ThisSection->GetOverlapPriority())
473     Переходит к следующей итерации — continue;
476   Объявляет — TRange<FFrameNumber> OtherSectionRange = SiblingSection->GetRange();
477   Объявляет — TRange<FFrameNumber> Intersection = TRange<FFrameNumber>::Intersection(OtherSectionRange, ThisSectionRange);
478   Если (!Intersection.IsEmpty())
480     Вызывает OverlapTree.Add(Intersection, Sibling)
484 Объявляет — TArray<FOverlappingSections> Result;
485 Цикл — for (FMovieSceneEvaluationTreeRangeIterator It(OverlapTree); It; ++It)
487   Объявляет — FOverlappingSections NewRange;
489   Записывает в NewRange.Range значение It.Range()
490   Перебор — for (TSharedPtr<FSectionModel> Section : OverlapTree.GetAllData(It.Node()))
492     Вызывает NewRange.Sections.Add(Section)
495   Если (NewRange.Sections.Num())
498     Вызывает Algo::Sort(NewRange.Sections, [](const TWeakPtr<FSectionModel>& A, const TWeakPtr<FSectionModel>& B){ return A.Pin()->GetSection()->GetOverlapPriority() < B.Pin()->GetSection()->GetOverlapPriority(); })
502     Вызывает Result.Add(MoveTemp(NewRange))
506 Возвращает Result
```

<a id="sym-1090065"></a>

## UE::Sequencer::FSectionModel::GetUnderlappingSections::__anon699fb1190102

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 498 · function

```
UE::Sequencer::FSectionModel::GetUnderlappingSections::__anon699fb1190102(const TWeakPtr<FSectionModel>& A, const TWeakPtr<FSectionModel>& B)
```

Лямбда AST · строки 498–500

```
498 Захват лямбды — []
499 Возвращает A.Pin()->GetSection()->GetOverlapPriority() < B.Pin()->GetSection()->GetOverlapPriority()
```

<a id="sym-1090066"></a>

## UE::Sequencer::FSectionModel::GetEasingSegments

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 509 · function

```
TArray<FOverlappingSections> UE::Sequencer::FSectionModel::GetEasingSegments()
```

AST · строки 509–570

```
511 Объявляет — UMovieSceneSection* ThisSection = GetSection();
512 Объявляет — TViewModelPtr<ITrackAreaExtension> Parent = CastParent<ITrackAreaExtension>();
513 Если (!Parent || !ThisSection)
515   Возвращает TArray<FOverlappingSections>()
518 Объявляет — TRange<FFrameNumber> ThisSectionRange = ThisSection->GetRange();
520 Объявляет — TMovieSceneEvaluationTree<TSharedPtr<FSectionModel>> OverlapTree;
523 Перебор — for (TSharedPtr<FSectionModel> Sibling : Parent->GetTrackAreaModelListAs<FSectionModel>())
525   Объявляет — UMovieSceneSection* SiblingSection = Sibling->GetSection();
529   Если (!SiblingSection || !SiblingSection->IsActive() || SiblingSection->GetOverlapPriority() > ThisSection->GetOverlapPriority())
531     Переходит к следующей итерации — continue;
534   Объявляет — TRange<FFrameNumber> Intersection = TRange<FFrameNumber>::Intersection(SiblingSection->GetEaseInRange(), ThisSectionRange);
535   Если (!Intersection.IsEmpty())
537     Вызывает OverlapTree.Add(Intersection, Sibling)
540   Записывает в Intersection значение TRange<FFrameNumber>::Intersection(SiblingSection->GetEaseOutRange(), ThisSectionRange)
541   Если (!Intersection.IsEmpty())
543     Вызывает OverlapTree.Add(Intersection, Sibling)
547 Объявляет — TArray<FOverlappingSections> Result;
548 Цикл — for (FMovieSceneEvaluationTreeRangeIterator It(OverlapTree); It; ++It)
550   Объявляет — FOverlappingSections NewRange;
552   Записывает в NewRange.Range значение It.Range()
553   Перебор — for (TSharedPtr<FSectionModel> Section : OverlapTree.GetAllData(It.Node()))
555     Вызывает NewRange.Sections.Add(Section)
558   Если (NewRange.Sections.Num())
561     Вызывает Algo::Sort(NewRange.Sections, [](const TWeakPtr<FSectionModel>& A, const TWeakPtr<FSectionModel>& B){ return A.Pin()->GetSection()->GetOverlapPriority() < B.Pin()->GetSection()->GetOverlapPriority(); })
565     Вызывает Result.Add(MoveTemp(NewRange))
569 Возвращает Result
```

<a id="sym-1090067"></a>

## UE::Sequencer::FSectionModel::GetEasingSegments::__anon699fb1190202

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 561 · function

```
UE::Sequencer::FSectionModel::GetEasingSegments::__anon699fb1190202(const TWeakPtr<FSectionModel>& A, const TWeakPtr<FSectionModel>& B)
```

Лямбда AST · строки 561–563

```
561 Захват лямбды — []
562 Возвращает A.Pin()->GetSection()->GetOverlapPriority() < B.Pin()->GetSection()->GetOverlapPriority()
```

<a id="sym-1090068"></a>

## UE::Sequencer::FSectionModel::GetCondition

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 572 · function

```
const UMovieSceneCondition * UE::Sequencer::FSectionModel::GetCondition() const
```

AST · строки 572–580

```
574 Объявляет — UMovieSceneSection* Section = GetSection();
575 Если (IsValid(Section))
577   Возвращает Section->ConditionContainer.Condition
579 Возвращает nullptr
```

<a id="sym-1090069"></a>

## UE::Sequencer::FSectionModel::GetConditionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 582 · function

```
EConditionableConditionState UE::Sequencer::FSectionModel::GetConditionState() const
```

AST · строки 582–617

```
584 Объявляет — UMovieSceneSection* Section = GetSection();
585 Если (IsValid(Section))
587   Если (Section->ConditionContainer.Condition)
589     Если (Section->ConditionContainer.Condition->bEditorForceTrue)
591       Возвращает EConditionableConditionState::HasConditionEditorForceTrue
594     Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
595     Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
596     Если (Sequencer)
598       Объявляет — FGuid BindingID;
600       Если (TSharedPtr<IObjectBindingExtension> ParentBinding = FindAncestorOfType<IObjectBindingExtension>())
602         Записывает в BindingID значение ParentBinding->GetObjectGuid()
605       Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), Section->ConditionContainer.Condition, Section, Sequencer->GetSharedPlaybackState()))
607         Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
609       Иначе
611         Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
616 Возвращает EConditionableConditionState::None
```

<a id="sym-1090070"></a>

## UE::Sequencer::FSectionModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionModel.cpp, строка 619 · function

```
void UE::Sequencer::FSectionModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

AST · строки 619–631

```
621 Объявляет — UMovieSceneSection* Section = GetSection();
622 Если (IsValid(Section))
624   Если (Section->ConditionContainer.Condition)
626     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "ConditionEditorForceTrue", "Set Condition Editor Force True"));
627     Вызывает Section->ConditionContainer.Condition->Modify()
628     Записывает в Section->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
```

<a id="sym-1090071"></a>

## UE::Sequencer::__anon2f397a8b0111::ViewModelHasKeyableAreas

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 38 · function

```
bool UE::Sequencer::__anon2f397a8b0111::ViewModelHasKeyableAreas(const FViewModel & ViewModel)
```

AST · строки 38–54

```
40 Перебор — for (TSharedPtr<FChannelGroupModel> ChannelGroup : ViewModel.GetDescendantsOfType<FChannelGroupModel>())
42   Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
44     Если (TViewModelPtr<FChannelModel> Channel = WeakChannel.Pin())
46       Если (Channel->GetKeyArea())
48         Возвращает true
53 Возвращает false
```

<a id="sym-1090072"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 57 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionOutlinerModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1090073"></a>

## UE::Sequencer::FSectionOutlinerModel::FSectionOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 59 · function

```
UE::Sequencer::FSectionOutlinerModel::FSectionOutlinerModel(UMovieSceneSection * InSection,TSharedPtr<FSectionModel> InSectionModel)
```

AST · строки 59–66

```
60 Инициализирует — : TopLevelChannelList(FTrackModel::GetTopLevelChannelGroupType()) , WeakSection(InSection) , WeakSectionModel(InSectionModel)
64 Вызывает RegisterChildList(&TopLevelChannelList)
65 Вызывает RegisterChildList(&SectionModelList)
```

<a id="sym-1090074"></a>

## UE::Sequencer::FSectionOutlinerModel::~FSectionOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 68 · function

```
UE::Sequencer::FSectionOutlinerModel::~FSectionOutlinerModel()
```

AST · строки 68–72

```
70 Вызывает SectionEventHandler.Unlink()
71 Вызывает UE::MovieScene::TIntrusiveEventHandler<UE::MovieScene::ISignedObjectEventHandler>::Unlink()
```

<a id="sym-1090075"></a>

## UE::Sequencer::FSectionOutlinerModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 74 · function

```
void UE::Sequencer::FSectionOutlinerModel::OnConstruct()
```

AST · строки 74–100

```
76 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
77 Если (Section && Section->GetTypedOuter<UMovieSceneTrack>())
79   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
80   Если (SequenceModel)
82     Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
83     Если (Sequencer)
85       Записывает в TrackEditor значение Sequencer->GetTrackEditor(Section->GetTypedOuter<UMovieSceneTrack>())
90   Вызывает SectionEventHandler.Unlink()
91   Вызывает Section->EventHandlers.Link(SectionEventHandler, this)
96   Вызывает UE::MovieScene::TIntrusiveEventHandler<UE::MovieScene::ISignedObjectEventHandler>::Unlink()
97   Вызывает Section->UMovieSceneSignedObject::EventHandlers.Link(this)
```

<a id="sym-1090076"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 102 · function

```
FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetTrackAreaChildren()
```

Возвращает результат GetChildrenForList с аргументами &SectionModelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает GetChildrenForList(&SectionModelList)
```

<a id="sym-1090077"></a>

## UE::Sequencer::FSectionOutlinerModel::GetSectionModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 107 · function

```
TSharedPtr<FSectionModel> UE::Sequencer::FSectionOutlinerModel::GetSectionModel() const
```

Возвращает результат WeakSectionModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает WeakSectionModel.Pin()
```

<a id="sym-1090078"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 112 · function

```
UMovieSceneTrack * UE::Sequencer::FSectionOutlinerModel::GetTrack() const
```

AST · строки 112–119

```
114 Если (UMovieSceneSection* Section = WeakSection.Get())
116   Возвращает Section->GetTypedOuter<UMovieSceneTrack>()
118 Возвращает nullptr
```

<a id="sym-1090079"></a>

## UE::Sequencer::FSectionOutlinerModel::IsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 125 · function

```
bool UE::Sequencer::FSectionOutlinerModel::IsDeactivated() const
```

AST · строки 125–129

```
127 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
128 Возвращает Section && !Section->IsActive()
```

<a id="sym-1090080"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 131 · function

```
void UE::Sequencer::FSectionOutlinerModel::SetIsDeactivated(bool bInIsDeactivated)
```

AST · строки 131–150

```
133 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
134 Если (!Section || Section->IsActive() == !bInIsDeactivated)
136   Завершает вызов без значения
139 Вызывает Section->Modify()
140 Вызывает Section->SetIsActive(!bInIsDeactivated)
142 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
143 Если (EditorViewModel)
145   Если (TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer())
147     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1090081"></a>

## UE::Sequencer::FSectionOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 156 · function

```
void UE::Sequencer::FSectionOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 156–186

```
158 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
159 Если (!EditorViewModel.IsValid())
161   Завершает вызов без значения
164 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
165 Если (!Sequencer.IsValid())
167   Завершает вызов без значения
170 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
171 Если (!IsValid(Section))
173   Завершает вызов без значения
176 Объявляет — TArray<TWeakObjectPtr<>> WeakSections;
177 Вызывает WeakSections.Add(Section)
178 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, WeakSections, MenuBuilder, true)
180 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
182   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
185 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-1090082"></a>

## UE::Sequencer::FSectionOutlinerModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 188 · function

```
void UE::Sequencer::FSectionOutlinerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 188–218

```
190 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
191 Если (!EditorViewModel.IsValid())
193   Завершает вызов без значения
196 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
197 Если (!Sequencer.IsValid())
199   Завершает вызов без значения
202 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
203 Если (!IsValid(Section))
205   Завершает вызов без значения
208 Объявляет — TArray<TWeakObjectPtr<>> WeakSections;
209 Вызывает WeakSections.Add(Section)
210 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, WeakSections, MenuBuilder, false)
212 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
214   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
217 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-1090083"></a>

## UE::Sequencer::FSectionOutlinerModel::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 220 · function

```
void UE::Sequencer::FSectionOutlinerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 220–227

```
222 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast();
223 Если (ChannelGroup)
225   Вызывает ChannelGroup->CreateCurveModels(OutCurveModels)
```

<a id="sym-1090084"></a>

## UE::Sequencer::FSectionOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 233 · function

```
FOutlinerSizing UE::Sequencer::FSectionOutlinerModel::GetOutlinerSizing() const
```

AST · строки 233–250

```
236 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
237 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
238 Объявляет — const float SectionAreaDefaultHeight = 27.0f;
239 Объявляет — float Height = Density.UniformHeight.Get(SectionAreaDefaultHeight);
241 Если (TSharedPtr<FSectionModel> SectionModel = GetSectionModel())
243   Если (TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface())
245     Записывает в Height значение SectionInterface->GetSectionHeight(Density)
249 Возвращает FOutlinerSizing(Height)
```

<a id="sym-1090085"></a>

## UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 252 · function

```
TSharedPtr<SWidget> UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 252–343

```
254 Объявляет — using namespace UE::Sequencer;
256 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = InParams.Editor->CastThisShared<FSequencerEditorViewModel>();
257 Если (!Editor)
259   Возвращает SNullWidget::NullWidget
263 Если (InColumnName == FCommonOutlinerNames::Label)
265   Возвращает SNew(SOutlinerItemViewBase, SharedThis(this), InParams.Editor, InParams.TreeViewRow)
269 Если (InColumnName == FCommonOutlinerNames::KeyFrame)
271   Если (ViewModelHasKeyableAreas(*this))
273     Объявляет — EKeyNavigationButtons Buttons = EKeyNavigationButtons::AddKey;
274     Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
280 Если (InColumnName == FCommonOutlinerNames::Nav)
282   Если (ViewModelHasKeyableAreas(*this))
284     Объявляет — EKeyNavigationButtons Buttons = InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) ? EKeyNavigationButtons::NavOnly : EKeyNavigationButtons::All;
288     Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
294 Если (InColumnName == FCommonOutlinerNames::Edit)
296   Объявляет — TOptional<FViewModelChildren> TopLevelChannels = FindChildList(FTrackModel::GetTopLevelChannelGroupType());
297   Объявляет — TSharedPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannels ? TopLevelChannels->FindFirstChildOfType<FChannelGroupModel>() : nullptr;
298   Если (TopLevelChannel)
300     Возвращает SNew(SKeyAreaEditorSwitcher, TopLevelChannel, Editor)
306 Если (InColumnName == FCommonOutlinerNames::Add)
308   Объявляет — UMovieSceneSection* Section = GetSection();
309   Объявляет — const bool bHasDecorations = Section && SequencerHelpers::HasCompatibleDecorations(Section);
310   Объявляет — const bool bSupportsTimeWarp = Section && Section->GetTimeWarp() != nullptr;
311   Если (bHasDecorations || bSupportsTimeWarp)
313     Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = FindAncestorOfType<IObjectBindingExtension>();
314     Объявляет — FGuid ObjectBindingID = ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid();
316     Объявляет — TWeakObjectPtr<UMovieSceneSection> WeakSectionForMenu = Section;
317     Объявляет — TWeakViewModelPtr<FViewModel> WeakSelfForMenu = SharedThis(this);
318     Объявляет — auto GetMenuContent = [WeakSectionForMenu, Editor, ObjectBindingID, WeakSelfForMenu]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); if (UMovieSceneSection* PinnedSection = WeakSectionForMenu.Get()) { SequencerHelpers::BuildDecorationMenu(MenuBuilder, PinnedSection, ObjectBindingID, Editor->GetSequencer()); if (PinnedSection->GetTimeWarp()) { MenuBuilder.BeginSection(NAME_None, NSLOCTEXT("SectionOutlinerModel", "TimeWarp_Label", "Time Warp")); FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, WeakSelfForMenu); MenuBuilder.EndSection(); } } return MenuBuilder.MakeWidget(); };
335     Возвращает MakeAddButton( NSLOCTEXT("SectionOutlinerModel", "AddModifier", "Modifier"), FOnGetContent::CreateLambda(GetMenuContent), SharedThis(this))
342 Возвращает nullptr
```

<a id="sym-1090086"></a>

## UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn::__anon2f397a8b0202

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 319 · function

```
TSharedRef<SWidget> UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn::__anon2f397a8b0202()
```

Лямбда AST · строки 319–333

```
318 Захват лямбды — [WeakSectionForMenu, Editor, ObjectBindingID, WeakSelfForMenu]
320 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
321 Если (UMovieSceneSection* PinnedSection = WeakSectionForMenu.Get())
323   Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, PinnedSection, ObjectBindingID, Editor->GetSequencer())
325   Если (PinnedSection->GetTimeWarp())
327     Вызывает MenuBuilder.BeginSection(NAME_None, NSLOCTEXT("SectionOutlinerModel", "TimeWarp_Label", "Time Warp"))
328     Вызывает FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, WeakSelfForMenu)
329     Вызывает MenuBuilder.EndSection()
332 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090087"></a>

## UE::Sequencer::FSectionOutlinerModel::SupportsOutlinerColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 345 · function

```
bool UE::Sequencer::FSectionOutlinerModel::SupportsOutlinerColumn(const FName & InColumnName) const
```

AST · строки 345–355

```
347 Если (TSharedPtr<FSectionModel> SectionModel = GetSectionModel())
349   Если (TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface())
351     Возвращает SectionInterface->SupportsOutlinerColumnToggle(InColumnName)
354 Возвращает true
```

<a id="sym-1090088"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 357 · function

```
FText UE::Sequencer::FSectionOutlinerModel::GetLabel() const
```

AST · строки 357–379

```
360 Если (TSharedPtr<FSectionModel> SectionModel = GetSectionModel())
362   Если (TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface())
364     Объявляет — FText SectionTitle = SectionInterface->GetSectionTitle();
365     Если (!SectionTitle.IsEmpty())
367       Возвращает SectionTitle
373 Если (UMovieSceneSection* Section = WeakSection.Get())
375   Возвращает Section->GetClass()->GetDisplayNameText()
378 Возвращает FText::FromString(TEXT("Section"))
```

<a id="sym-1090089"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 381 · function

```
FSlateColor UE::Sequencer::FSectionOutlinerModel::GetLabelColor() const
```

AST · строки 381–417

```
383 Объявляет — UMovieSceneTrack* Track = GetTrack();
384 Если (!Track)
386   Возвращает FSlateColor::UseForeground()
389 Объявляет — FMovieSceneLabelParams LabelParams;
390 Записывает в LabelParams.bIsDimmed значение IsDimmed()
391 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
393   Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
395     Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
396     Записывает в LabelParams.Player значение SequencerModel->GetSequencer().Get()
397     Если (LabelParams.Player)
399       Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
401         Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
406         Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
407         Если (BoundObjects.Num() == 0)
409           Возвращает ObjectBindingModel->GetLabelColor()
416 Возвращает Track->GetLabelColor(LabelParams)
```

<a id="sym-1090090"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabelFont

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 419 · function

```
FSlateFontInfo UE::Sequencer::FSectionOutlinerModel::GetLabelFont() const
```

AST · строки 419–443

```
421 Объявляет — bool bAllAnimated = false;
422 Объявляет — TViewModelPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannelList.GetHead().ImplicitCast();
423 Если (TopLevelChannel)
425   Перебор — for (const TViewModelPtr<FChannelModel>& ChannelModel : TopLevelChannel->GetTrackAreaModelListAs<FChannelModel>())
427     Объявляет — FMovieSceneChannel* Channel = ChannelModel->GetChannel();
428     Если (!Channel || Channel->GetNumKeys() == 0)
430       Возвращает FOutlinerItemModel::GetLabelFont()
432     Иначе
434       Записывает в bAllAnimated значение true
437   Если (bAllAnimated == true)
439     Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont")
442 Возвращает FOutlinerItemModel::GetLabelFont()
```

<a id="sym-1090091"></a>

## UE::Sequencer::FSectionOutlinerModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 445 · function

```
const FSlateBrush * UE::Sequencer::FSectionOutlinerModel::GetIconBrush() const
```

AST · строки 445–459

```
447 Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
449   Если (TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface())
451     Если (const FSlateBrush* Brush = SectionInterface->GetIconBrush())
453       Возвращает Brush
458 Возвращает TrackEditor ? TrackEditor->GetIconBrush() : nullptr
```

<a id="sym-1090092"></a>

## UE::Sequencer::FSectionOutlinerModel::GetSectionModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 464 · function

```
FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetSectionModels()
```

Возвращает результат GetChildrenForList с аргументами &SectionModelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает GetChildrenForList(&SectionModelList)
```

<a id="sym-1090093"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTopLevelChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 473 · function

```
FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetTopLevelChannels()
```

Возвращает результат GetChildrenForList с аргументами &TopLevelChannelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает GetChildrenForList(&TopLevelChannelList)
```

<a id="sym-1090094"></a>

## UE::Sequencer::FSectionOutlinerModel::IsResizable

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 482 · function

```
bool UE::Sequencer::FSectionOutlinerModel::IsResizable() const
```

AST · строки 482–486

```
484 Объявляет — UMovieSceneTrack* Track = GetTrack();
485 Возвращает Track && TrackEditor && TrackEditor->IsResizable(Track)
```

<a id="sym-1090095"></a>

## UE::Sequencer::FSectionOutlinerModel::Resize

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 488 · function

```
void UE::Sequencer::FSectionOutlinerModel::Resize(float NewSize)
```

AST · строки 488–496

```
490 Объявляет — UMovieSceneTrack* Track = GetTrack();
492 Если (Track && TrackEditor && TrackEditor->IsResizable(Track))
494   Вызывает TrackEditor->Resize(NewSize, Track)
```

<a id="sym-1090096"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 502 · function

```
FTrackAreaParameters UE::Sequencer::FSectionOutlinerModel::GetTrackAreaParameters() const
```

AST · строки 502–508

```
504 Объявляет — FTrackAreaParameters Params;
505 Записывает в Params.LaneType значение ETrackAreaLaneType::Nested
506 Записывает в Params.TrackLanePadding.Bottom значение 1.f
507 Возвращает Params
```

<a id="sym-1090097"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 510 · function

```
FViewModelVariantIterator UE::Sequencer::FSectionOutlinerModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к SectionModelList и возвращает результат.

AST · строки 510–514

```
513 Возвращает &SectionModelList
```

<a id="sym-1090098"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 516 · function

```
FViewModelVariantIterator UE::Sequencer::FSectionOutlinerModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к TopLevelChannelList и возвращает результат.

AST · строки 516–520

```
519 Возвращает &TopLevelChannelList
```

<a id="sym-1090099"></a>

## UE::Sequencer::FSectionOutlinerModel::IsDimmed

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 526 · function

```
bool UE::Sequencer::FSectionOutlinerModel::IsDimmed() const
```

AST · строки 526–587

```
528 Объявляет — UMovieSceneTrack* Track = GetTrack();
529 Объявляет — UMovieSceneSection* Section = GetSection();
531 Если (Track && Section)
533   Если (Track->IsRowEvalDisabled(Section->GetRowIndex()))
535     Возвращает true
538   Если (!Section->IsActive())
540     Возвращает true
543   Объявляет — FGuid BindingID;
544   Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
545   Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
547     Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
550   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
552     Записывает в SequenceID значение SequenceModel->GetSequenceID()
554     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
556       Если (Section->ConditionContainer.Condition)
558         Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, Section->ConditionContainer.Condition, Section, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
560           Возвращает true
564       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(Section->GetRowIndex()))
566         Если (TrackRowMetadata->ConditionContainer.Condition)
568           Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, TrackRowMetadata->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
570             Возвращает true
575       Если (Track->ConditionContainer.Condition)
577         Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, Track->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
579           Возвращает true
586 Возвращает FOutlinerItemModel::IsDimmed()
```

<a id="sym-1090100"></a>

## UE::Sequencer::FSectionOutlinerModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 593 · function

```
bool UE::Sequencer::FSectionOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

AST · строки 593–613

```
595 Если (!WeakSection.IsValid())
597   Возвращает false
601 Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
603   Если (TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface())
605     Если (!SectionInterface->IsDeletable())
607       Возвращает false
612 Возвращает true
```

<a id="sym-1090101"></a>

## UE::Sequencer::FSectionOutlinerModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 615 · function

```
void UE::Sequencer::FSectionOutlinerModel::Delete()
```

AST · строки 615–647

```
617 Если (UMovieSceneSection* Section = WeakSection.Get())
621   Объявляет — UObject* Outer = Section->GetOuter();
622   Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Outer))
624     Объявляет — TArrayView<TObjectPtr<UMovieSceneSection>> ProviderSections = SectionProvider->GetSections();
625     Если (ProviderSections.Num() <= 1)
628       Если (UMovieSceneDecorationContainerObject* Container = Cast<UMovieSceneDecorationContainerObject>(Outer->GetOuter()))
630         Вызывает Container->Modify()
631         Вызывает Container->RemoveDecoration(Outer->GetClass())
632         Завершает вызов без значения
637     Завершает вызов без значения
641   Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
643     Вызывает Track->Modify()
644     Вызывает Track->RemoveSection(*Section)
```

<a id="sym-1090102"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLockState

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 653 · function

```
ELockableLockState UE::Sequencer::FSectionOutlinerModel::GetLockState() const
```

AST · строки 653–661

```
655 Если (UMovieSceneSection* Section = WeakSection.Get())
657   Возвращает Section->IsLocked() ? ELockableLockState::Locked : ELockableLockState::None
660 Возвращает ELockableLockState::None
```

<a id="sym-1090103"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsLocked

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 663 · function

```
void UE::Sequencer::FSectionOutlinerModel::SetIsLocked(bool bInIsLocked)
```

AST · строки 663–669

```
665 Если (UMovieSceneSection* Section = WeakSection.Get())
667   Вызывает Section->SetIsLocked(bInIsLocked)
```

<a id="sym-1090104"></a>

## UE::Sequencer::FSectionOutlinerModel::GetCondition

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 675 · function

```
const UMovieSceneCondition * UE::Sequencer::FSectionOutlinerModel::GetCondition() const
```

AST · строки 675–682

```
677 Если (UMovieSceneSection* Section = WeakSection.Get())
679   Возвращает Section->ConditionContainer.Condition
681 Возвращает nullptr
```

<a id="sym-1090105"></a>

## UE::Sequencer::FSectionOutlinerModel::GetConditionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 684 · function

```
EConditionableConditionState UE::Sequencer::FSectionOutlinerModel::GetConditionState() const
```

AST · строки 684–717

```
686 Если (UMovieSceneSection* Section = WeakSection.Get())
688   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
689   Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
690   Если (Sequencer)
692     Объявляет — FGuid BindingID;
694     Если (TSharedPtr<IObjectBindingExtension> ParentBinding = FindAncestorOfType<IObjectBindingExtension>())
696       Записывает в BindingID значение ParentBinding->GetObjectGuid()
698     Если (Section->ConditionContainer.Condition)
700       Если (Section->ConditionContainer.Condition->bEditorForceTrue)
702         Возвращает EConditionableConditionState::HasConditionEditorForceTrue
705       Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), Section->ConditionContainer.Condition, Section, Sequencer->GetSharedPlaybackState()))
707         Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
709       Иначе
711         Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
716 Возвращает EConditionableConditionState::None
```

<a id="sym-1090106"></a>

## UE::Sequencer::FSectionOutlinerModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 719 · function

```
void UE::Sequencer::FSectionOutlinerModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

AST · строки 719–730

```
721 Если (UMovieSceneSection* Section = WeakSection.Get())
723   Если (Section->ConditionContainer.Condition)
725     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "ConditionEditorForceTrue", "Set Condition Editor Force True"));
726     Вызывает Section->ConditionContainer.Condition->Modify()
727     Записывает в Section->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
```

<a id="sym-1090107"></a>

## UE::Sequencer::FSectionOutlinerModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 736 · function

```
bool UE::Sequencer::FSectionOutlinerModel::IsMuted() const
```

AST · строки 736–746

```
738 Если (UMovieSceneSection* Section = WeakSection.Get())
740   Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Section->FindDecoration<UMovieSceneMuteSoloDecoration>())
742     Возвращает MuteSoloDecoration->IsMuted()
745 Возвращает false
```

<a id="sym-1090108"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 748 · function

```
void UE::Sequencer::FSectionOutlinerModel::SetIsMuted(bool bIsMuted)
```

AST · строки 748–760

```
750 Если (UMovieSceneSection* Section = WeakSection.Get())
752   Объявляет — const bool bAlwaysMarkDirty = false;
753   Вызывает Section->Modify(bAlwaysMarkDirty)
755   Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Section->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
757     Вызывает MuteSoloDecoration->SetMuted(bIsMuted)
```

<a id="sym-1090109"></a>

## UE::Sequencer::FSectionOutlinerModel::IsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 762 · function

```
bool UE::Sequencer::FSectionOutlinerModel::IsSolo() const
```

AST · строки 762–772

```
764 Если (UMovieSceneSection* Section = WeakSection.Get())
766   Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Section->FindDecoration<UMovieSceneMuteSoloDecoration>())
768     Возвращает MuteSoloDecoration->IsSoloed()
771 Возвращает false
```

<a id="sym-1090110"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsSoloed

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 774 · function

```
void UE::Sequencer::FSectionOutlinerModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 774–786

```
776 Если (UMovieSceneSection* Section = WeakSection.Get())
778   Объявляет — const bool bAlwaysMarkDirty = false;
779   Вызывает Section->Modify(bAlwaysMarkDirty)
781   Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Section->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
783     Вызывает MuteSoloDecoration->SetSoloed(bIsSoloed)
```

<a id="sym-1090111"></a>

## UE::Sequencer::FSectionOutlinerModel::OnDecorationAdded

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 792 · function

```
void UE::Sequencer::FSectionOutlinerModel::OnDecorationAdded(UObject *)
```

Передаёт управление RefreshDecorations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 792–795

```
794 Вызывает RefreshDecorations()
```

<a id="sym-1090112"></a>

## UE::Sequencer::FSectionOutlinerModel::OnDecorationRemoved

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 797 · function

```
void UE::Sequencer::FSectionOutlinerModel::OnDecorationRemoved(UObject *)
```

Передаёт управление RefreshDecorations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает RefreshDecorations()
```

<a id="sym-1090113"></a>

## UE::Sequencer::FSectionOutlinerModel::OnPostUndo

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 803 · function

```
void UE::Sequencer::FSectionOutlinerModel::OnPostUndo()
```

AST · строки 803–817

```
811 Если (UMovieSceneSection* Section = WeakSection.Get())
813   Вызывает Section->InvalidateChannelProxy()
816 Вызывает RefreshDecorations()
```

<a id="sym-1090114"></a>

## UE::Sequencer::FSectionOutlinerModel::RefreshDecorations

Source/Editor/Sequencer/Private/MVVM/ViewModels/SectionOutlinerModel.cpp, строка 820 · function

```
void UE::Sequencer::FSectionOutlinerModel::RefreshDecorations()
```

AST · строки 820–849

```
822 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
823 Если (!Section)
825   Завершает вызов без значения
828 Объявляет — UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
829 Если (!Track)
831   Завершает вызов без значения
834 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
835 Если (!SequenceModel)
837   Завершает вызов без значения
840 Объявляет — FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>();
841 Если (!DecorationModelStorage)
843   Завершает вызов без значения
846 Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
847 Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
848 Вызывает DecorationModelStorage->SyncDecorationModels(Section, Track, OutlinerChildren, SequencerPtr.Get())
```

<a id="sym-1090115"></a>

## UE::Sequencer::FSequenceModel::FSequenceModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 38 · function

```
UE::Sequencer::FSequenceModel::FSequenceModel(TWeakPtr<FSequencerEditorViewModel> InEditorViewModel)
```

AST · строки 38–49

```
39 Инициализирует — : RootOutlinerItems(EViewModelListType::Outliner) , DecorationModelList(GetDecorationModelListType())
42 Записывает в WeakEditor значение InEditorViewModel
44 Вызывает RegisterChildList(&RootOutlinerItems)
45 Вызывает RegisterChildList(&DecorationModelList)
47 Объявляет — TSharedPtr<FSharedViewModelData> NewSharedData = MakeShared<FEditorSharedViewModelData>(WeakEditor.Pin().ToSharedRef());
48 Вызывает SetSharedDataFromConstructor(NewSharedData)
```

<a id="sym-1090116"></a>

## UE::Sequencer::FSequenceModel::GetDecorationModelListType

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 51 · function

```
EViewModelListType UE::Sequencer::FSequenceModel::GetDecorationModelListType()
```

AST · строки 51–55

```
53 Объявляет — static EViewModelListType DecorationModelList = RegisterCustomModelListType();
54 Возвращает DecorationModelList
```

<a id="sym-1090117"></a>

## UE::Sequencer::FSequenceModel::InitializeExtensions

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 57 · function

```
void UE::Sequencer::FSequenceModel::InitializeExtensions()
```

AST · строки 57–91

```
59 Объявляет — TSharedPtr<FSharedViewModelData> ThisSharedData = GetSharedData();
62 Вызывает ThisSharedData->AddDynamicExtension(FOutlinerCacheExtension::ID)
63 Вызывает ThisSharedData->AddDynamicExtension(FDeactiveStateCacheExtension::ID)
64 Вызывает ThisSharedData->AddDynamicExtension(FMuteStateCacheExtension::ID)
65 Вызывает ThisSharedData->AddDynamicExtension(FSoloStateCacheExtension::ID)
66 Вызывает ThisSharedData->AddDynamicExtension(FLockStateCacheExtension::ID)
67 Вызывает ThisSharedData->AddDynamicExtension(FConditionStateCacheExtension::ID)
70 Объявляет — TSharedPtr<FOutlinerCacheExtension> OutlinerCache = ThisSharedData->CastThisSharedChecked<FOutlinerCacheExtension>();
71 Вызывает OutlinerCache->Initialize(AsShared())
74 Объявляет — FSimpleMulticastDelegate& HierarchyChanged = ThisSharedData->SubscribeToHierarchyChanged(AsShared());
75 Вызывает HierarchyChanged.AddSP(OutlinerCache.ToSharedRef(), &FOutlinerCacheExtension::OnHierarchyUpdated)
81 Записывает в BottomSpacer значение MakeShared<FOutlinerSpacer>(30.f)
82 Вызывает GetChildrenForList(&RootOutlinerItems).AddChild(BottomSpacer)
85 Объявляет — TSharedPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
86 Вызывает check(Editor)
87 Вызывает CreateExtensionsEvent.Broadcast(Editor, SharedThis(this))
90 Вызывает PostInitializeExtensions()
```

<a id="sym-1090118"></a>

## UE::Sequencer::FSequenceModel::OnDecorationAdded

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 93 · function

```
void UE::Sequencer::FSequenceModel::OnDecorationAdded(UObject * AddedDecoration)
```

AST · строки 93–102

```
95 Объявляет — static ISequencerCoreModule& SequencerCore = FModuleManager::Get().LoadModuleChecked<ISequencerCoreModule>("SequencerCore");
97 Объявляет — TSharedPtr<FViewModel> NewModel = SequencerCore.FactoryNewModel(AddedDecoration);
98 Если (NewModel && NewModel->IsA<IObjectModelExtension>())
100   Вызывает GetChildrenForList(&DecorationModelList).AddChild(NewModel)
```

<a id="sym-1090119"></a>

## UE::Sequencer::FSequenceModel::OnDecorationRemoved

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 104 · function

```
void UE::Sequencer::FSequenceModel::OnDecorationRemoved(UObject * RemovedDecoration)
```

AST · строки 104–120

```
106 Объявляет — TViewModelPtr<IObjectModelExtension> ObjectToDetach;
107 Перебор — for (TViewModelPtr<IObjectModelExtension> Object : GetChildrenForList(&DecorationModelList).IterateSubList<IObjectModelExtension>())
109   Если (Object->GetObject() == RemovedDecoration)
111     Записывает в ObjectToDetach значение Object
112     Выходит из ближайшего цикла или switch — break;
116 Если (ObjectToDetach)
118   Вызывает ObjectToDetach.AsModel()->RemoveFromParent()
```

<a id="sym-1090120"></a>

## UE::Sequencer::FSequenceModel::GetSequenceID

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 122 · function

```
FMovieSceneSequenceID UE::Sequencer::FSequenceModel::GetSequenceID() const
```

AST · строки 122–125

```
124 Возвращает SequenceID
```

<a id="sym-1090121"></a>

## UE::Sequencer::FSequenceModel::GetSequence

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 127 · function

```
UMovieSceneSequence * UE::Sequencer::FSequenceModel::GetSequence() const
```

Возвращает результат WeakSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает WeakSequence.Get()
```

<a id="sym-1090122"></a>

## UE::Sequencer::FSequenceModel::GetMovieScene

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 132 · function

```
UMovieScene * UE::Sequencer::FSequenceModel::GetMovieScene() const
```

AST · строки 132–136

```
134 Объявляет — UMovieSceneSequence* Sequence = WeakSequence.Get();
135 Возвращает Sequence ? Sequence->GetMovieScene() : nullptr
```

<a id="sym-1090123"></a>

## UE::Sequencer::FSequenceModel::SetSequence

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 138 · function

```
void UE::Sequencer::FSequenceModel::SetSequence(UMovieSceneSequence * InSequence,FMovieSceneSequenceID InSequenceID)
```

AST · строки 138–176

```
140 Если (WeakSequence.Get() != InSequence || SequenceID != InSequenceID)
142   Объявляет — FViewModelHierarchyOperation HierarchyOperation(GetSharedData());
145   Вызывает DiscardAllChildren()
146   Если (BottomSpacer)
148     Вызывает GetChildrenForList(&RootOutlinerItems).AddChild(BottomSpacer)
151   Записывает в WeakSequence значение InSequence
152   Записывает в SequenceID значение InSequenceID
154   Вызывает SequenceEventHandler.Unlink()
155   Вызывает MovieSceneEventHandler.Unlink()
156   Вызывает MovieSceneDataEventHandler.Unlink()
158   Если (InSequence)
160     Вызывает InSequence->EventHandlers.Link(SequenceEventHandler, this)
161     Вызывает InSequence->GetMovieScene()->UMovieSceneSignedObject::EventHandlers.Link(MovieSceneEventHandler, this)
162     Вызывает InSequence->GetMovieScene()->EventHandlers.Link(MovieSceneDataEventHandler, this)
165   Вызывает ReinitializeExtensions()
167   Вызывает GetChildrenForList(&DecorationModelList).Empty()
168   Если (InSequence)
170     Перебор — for (UObject* Decoration : InSequence->GetMovieScene()->GetDecorations())
172       Вызывает OnDecorationAdded(Decoration)
```

<a id="sym-1090124"></a>

## UE::Sequencer::FSequenceModel::OnPostUndo

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 178 · function

```
void UE::Sequencer::FSequenceModel::OnPostUndo()
```

AST · строки 178–190

```
181 Объявляет — FViewModelHierarchyOperation HierarchyOp(GetSharedData());
183 Перебор — for (TSharedPtr<FViewModel> Child : GetChildren().ToArray())
185   Вызывает Child->RemoveFromParent()
189 Вызывает ReinitializeExtensions()
```

<a id="sym-1090125"></a>

## UE::Sequencer::FSequenceModel::GetEditor

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 192 · function

```
TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::FSequenceModel::GetEditor() const
```

Возвращает результат WeakEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает WeakEditor.Pin()
```

<a id="sym-1090126"></a>

## UE::Sequencer::FSequenceModel::GetSequencer

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 197 · function

```
TSharedPtr<ISequencer> UE::Sequencer::FSequenceModel::GetSequencer() const
```

AST · строки 197–206

```
199 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerEditorViewModel = WeakEditor.Pin();
200 Если (SequencerEditorViewModel)
202   Возвращает SequencerEditorViewModel->GetSequencer()
205 Возвращает nullptr
```

<a id="sym-1090127"></a>

## UE::Sequencer::FSequenceModel::GetSequencerImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 208 · function

```
TSharedPtr<FSequencer> UE::Sequencer::FSequenceModel::GetSequencerImpl() const
```

AST · строки 208–217

```
210 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerEditorViewModel = WeakEditor.Pin();
211 Если (SequencerEditorViewModel)
213   Возвращает SequencerEditorViewModel->GetSequencerImpl()
216 Возвращает nullptr
```

<a id="sym-1090128"></a>

## UE::Sequencer::FSequenceModel::SortChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 219 · function

```
void UE::Sequencer::FSequenceModel::SortChildren()
```

AST · строки 219–222

```
221 Вызывает ISortableExtension::SortChildren(SharedThis(this), ESortingMode::Default)
```

<a id="sym-1090129"></a>

## UE::Sequencer::FSequenceModel::GetSortingKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 224 · function

```
FSortingKey UE::Sequencer::FSequenceModel::GetSortingKey() const
```

Возвращает результат FSortingKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает FSortingKey()
```

<a id="sym-1090130"></a>

## UE::Sequencer::FSequenceModel::SetCustomOrder

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 229 · function

```
void UE::Sequencer::FSequenceModel::SetCustomOrder(int32 InCustomOrder)
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-1090131"></a>

## UE::Sequencer::FSequenceModel::CanAcceptDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 233 · function

```
TOptional<EItemDropZone> UE::Sequencer::FSequenceModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 233–293

```
235 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
236 Если (!DragDropOp)
238   Возвращает TOptional<EItemDropZone>()
241 Вызывает DragDropOp->ResetToDefaultToolTip()
243 Если (TargetModel == BottomSpacer)
246   Возвращает EItemDropZone::AboveItem
249 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : DragDropOp->GetDraggedViewModels())
251   Объявляет — FViewModelPtr Model = WeakModel.Pin();
252   Если (!Model)
255     Переходит к следующей итерации — continue;
257   Если (Model.Get() == this || Model == TargetModel)
260     Возвращает TOptional<EItemDropZone>()
263   Если (Model->IsA<FFolderModel>())
267   Иначе
267     Если (TViewModelPtr<IObjectBindingExtension> Object = Model.ImplicitCast())
269       Если (TViewModelPtr<IObjectBindingExtension> ParentObject = Model->CastParent<IObjectBindingExtension>())
272         Возвращает TOptional<EItemDropZone>()
275     Иначе
275       Если (TViewModelPtr<FTrackModel> Track = Model.ImplicitCast())
277         Если (TViewModelPtr<IObjectBindingExtension> ParentObject = Model->CastParent<IObjectBindingExtension>())
280           Возвращает TOptional<EItemDropZone>()
283       Иначе
287         Возвращает TOptional<EItemDropZone>()
292 Возвращает ItemDropZone
```

<a id="sym-1090132"></a>

## UE::Sequencer::FSequenceModel::PerformDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 295 · function

```
void UE::Sequencer::FSequenceModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 295–425

```
297 Объявляет — FViewModelHierarchyOperation ScopedOperation(GetSharedData());
299 Объявляет — UMovieSceneSequence* Sequence = WeakSequence.Get();
300 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
300 Операция — ;
301 Если (!MovieScene)
303   Завершает вызов без значения
306 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveItems", "Move to Root"));
308 Вызывает MovieScene->SetFlags(RF_Transactional)
309 Вызывает MovieScene->Modify()
311 Объявляет — TSharedPtr<FViewModel> AttachAfter;
312 Если (TargetModel)
314   Если (InItemDropZone == EItemDropZone::AboveItem)
316     Записывает в AttachAfter значение TargetModel->GetPreviousSibling()
318   Иначе
318     Если (InItemDropZone == EItemDropZone::BelowItem)
320       Записывает в AttachAfter значение TargetModel
324 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
328 Если (DragDropOp)
330   Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
332   Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : DragDropOp->GetDraggedViewModels())
334     Объявляет — FViewModelPtr DraggedModel = WeakModel.Pin();
335     Если (!DraggedModel || DraggedModel == AttachAfter)
337       Переходит к следующей итерации — continue;
340     Объявляет — TViewModelPtr<FFolderModel> ExistingParentFolder = DraggedModel->CastParent<FFolderModel>();
341     Объявляет — UMovieSceneFolder* OldFolder = ExistingParentFolder ? ExistingParentFolder->GetFolder() : nullptr;
343     Объявляет — bool bSuccess = false;
347     Если (TSharedPtr<FFolderModel> DraggedFolderModel = DraggedModel.ImplicitCast())
349       Если (UMovieSceneFolder* DraggedFolder = DraggedFolderModel->GetFolder())
351         Если (OldFolder)
353           Вызывает OldFolder->SetFlags(RF_Transactional)
354           Вызывает OldFolder->Modify()
355           Вызывает OldFolder->RemoveChildFolder(DraggedFolder)
359         Объявляет — TArray<UMovieSceneFolder*> ExistingFolders;
360         Вызывает MovieScene->GetRootFolders(ExistingFolders)
361         Вызывает ExistingFolders.Remove(DraggedFolder)
363         Объявляет — FName FolderName = UMovieSceneFolder::MakeUniqueChildFolderName(DraggedFolder->GetFolderName(), ExistingFolders);
364         Если (FolderName != DraggedFolder->GetFolderName())
366           Вызывает DraggedFolder->SetFlags(RF_Transactional)
367           Вызывает DraggedFolder->Modify()
368           Вызывает DraggedFolder->SetFolderName(FolderName)
372         Вызывает MovieScene->AddRootFolder(DraggedFolder)
373         Записывает в bSuccess значение true
376     Иначе
376       Если (TSharedPtr<IObjectBindingExtension> ObjectBinding = DraggedModel.ImplicitCast())
378         Объявляет — TViewModelPtr<IObjectBindingExtension> ParentObject = DraggedModel->CastParent<IObjectBindingExtension>();
380         Если (ParentObject == nullptr)
382           Если (OldFolder)
384             Вызывает OldFolder->SetFlags(RF_Transactional)
385             Вызывает OldFolder->Modify()
386             Вызывает OldFolder->RemoveChildObjectBinding(ObjectBinding->GetObjectGuid())
389           Записывает в bSuccess значение true
392       Иначе
392         Если (TSharedPtr<FTrackModel> TrackModel = DraggedModel.ImplicitCast())
394           Объявляет — UMovieSceneTrack* Track = TrackModel->GetTrack();
395           Объявляет — TViewModelPtr<IObjectBindingExtension> ParentObject = DraggedModel->CastParent<IObjectBindingExtension>();
397           Если (ParentObject == nullptr && Track != nullptr)
399             Если (OldFolder)
401               Вызывает OldFolder->SetFlags(RF_Transactional)
402               Вызывает OldFolder->Modify()
403               Вызывает OldFolder->RemoveChildTrack(Track)
406             Записывает в bSuccess значение true
410     Если (bSuccess)
413       Вызывает OutlinerChildren.InsertChild(DraggedModel, AttachAfter)
419 Объявляет — int32 CustomSort = 0;
420 Перебор — for (const TViewModelPtr<ISortableExtension>& Sortable : GetChildrenOfType<ISortableExtension>())
422   Вызывает Sortable->SetCustomOrder(CustomSort)
423   Операция — ++CustomSort
```

<a id="sym-1090133"></a>

## UE::Sequencer::FSequenceModel::OnModifiedIndirectly

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 427 · function

```
void UE::Sequencer::FSequenceModel::OnModifiedIndirectly(UMovieSceneSignedObject *)
```

AST · строки 427–446

```
429 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerEditorViewModel = WeakEditor.Pin();
430 Если (!SequencerEditorViewModel)
432   Завершает вызов без значения
435 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerEditorViewModel->GetSequencer();
436 Объявляет — const bool bRecording = Sequencer && Sequencer->OnGetIsRecording().IsBound() && Sequencer->OnGetIsRecording().Execute();
439 Если (!bRecording)
441   Если (FOutlinerCacheExtension* OutlinerCache = GetSharedData()->CastThis<FOutlinerCacheExtension>())
443     Вызывает OutlinerCache->UpdateCachedFlags()
```

<a id="sym-1090134"></a>

## UE::Sequencer::FSequenceModel::OnModifiedDirectly

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequenceModel.cpp, строка 448 · function

```
void UE::Sequencer::FSequenceModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

AST · строки 448–467

```
450 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerEditorViewModel = WeakEditor.Pin();
451 Если (!SequencerEditorViewModel)
453   Завершает вызов без значения
456 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerEditorViewModel->GetSequencer();
457 Объявляет — const bool bRecording = Sequencer && Sequencer->OnGetIsRecording().IsBound() && Sequencer->OnGetIsRecording().Execute();
460 Если (!bRecording)
462   Если (FOutlinerCacheExtension* OutlinerCache = GetSharedData()->CastThis<FOutlinerCacheExtension>())
464     Вызывает OutlinerCache->UpdateCachedFlags()
```

<a id="sym-1090135"></a>

## UE::Sequencer::FSequencerEditorViewModel::FSequencerEditorViewModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 20 · function

```
UE::Sequencer::FSequencerEditorViewModel::FSequencerEditorViewModel(TSharedRef<ISequencer> InSequencer,const FSequencerHostCapabilities & InHostCapabilities)
```

AST · строки 20–24

```
21 Инициализирует — : WeakSequencer(InSequencer) , bSupportsCurveEditor(InHostCapabilities.bSupportsCurveEditor)
23 Пустое тело функции.
```

<a id="sym-1090136"></a>

## UE::Sequencer::FSequencerEditorViewModel::PreInitializeEditorImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 26 · function

```
void UE::Sequencer::FSequencerEditorViewModel::PreInitializeEditorImpl()
```

AST · строки 26–34

```
28 Если (bSupportsCurveEditor)
30   Вызывает AddDynamicExtension(FCurveEditorExtension::ID)
33 Вызывает AddDynamicExtension(FPinEditorExtension::ID)
```

<a id="sym-1090137"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateRootModelImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 36 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateRootModelImpl()
```

AST · строки 36–39

```
38 Возвращает MakeShared<FSequenceModel>(SharedThis(this))
```

<a id="sym-1090138"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateOutlinerImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 41 · function

```
TSharedPtr<FOutlinerViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateOutlinerImpl()
```

AST · строки 41–44

```
43 Возвращает MakeShared<FSequencerOutlinerViewModel>()
```

<a id="sym-1090139"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateTrackAreaImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 46 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateTrackAreaImpl()
```

AST · строки 46–54

```
48 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
49 Вызывает check(Sequencer.IsValid())
51 Объявляет — TSharedRef<FSequencerTrackAreaViewModel> NewTrackArea = MakeShared<FSequencerTrackAreaViewModel>(Sequencer.ToSharedRef());
52 Вызывает NewTrackArea->GetOnHotspotChangedDelegate().AddSP(SharedThis(this), &FSequencerEditorViewModel::OnTrackAreaHotspotChanged)
53 Возвращает NewTrackArea
```

<a id="sym-1090140"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateScriptingLayerImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 56 · function

```
USequencerScriptingLayer * UE::Sequencer::FSequencerEditorViewModel::CreateScriptingLayerImpl()
```

AST · строки 56–59

```
58 Возвращает NewObject<USequencerModuleScriptingLayer>()
```

<a id="sym-1090141"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetRootSequenceModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 61 · function

```
TViewModelPtr<FSequenceModel> UE::Sequencer::FSequencerEditorViewModel::GetRootSequenceModel() const
```

AST · строки 61–64

```
63 Возвращает GetRootModel().ImplicitCast()
```

<a id="sym-1090142"></a>

## UE::Sequencer::FSequencerEditorViewModel::InitializeEditorImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 66 · function

```
void UE::Sequencer::FSequencerEditorViewModel::InitializeEditorImpl()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1090143"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateSelectionImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 70 · function

```
TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FSequencerEditorViewModel::CreateSelectionImpl()
```

AST · строки 70–75

```
72 Объявляет — TSharedPtr<FSequencerSelection> SelectionInst = MakeShared<FSequencerSelection>();
73 Вызывает SelectionInst->Initialize(SharedThis(this))
74 Возвращает SelectionInst
```

<a id="sym-1090144"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetPinnedTrackArea

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 77 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FSequencerEditorViewModel::GetPinnedTrackArea() const
```

Возвращает результат GetTrackArea без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает GetTrackArea()
```

<a id="sym-1090145"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencer

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 82 · function

```
TSharedPtr<ISequencer> UE::Sequencer::FSequencerEditorViewModel::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает WeakSequencer.Pin()
```

<a id="sym-1090146"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencerImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 87 · function

```
TSharedPtr<FSequencer> UE::Sequencer::FSequencerEditorViewModel::GetSequencerImpl() const
```

AST · строки 87–91

```
89 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
90 Возвращает StaticCastSharedPtr<FSequencer>(Sequencer)
```

<a id="sym-1090147"></a>

## UE::Sequencer::FSequencerEditorViewModel::SetSequence

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 93 · function

```
void UE::Sequencer::FSequencerEditorViewModel::SetSequence(UMovieSceneSequence * InRootSequence)
```

AST · строки 93–97

```
95 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = GetRootModel().ImplicitCast();
96 Вызывает SequenceModel->SetSequence(InRootSequence, MovieSceneSequenceID::Root)
```

<a id="sym-1090148"></a>

## UE::Sequencer::FSequencerEditorViewModel::IsReadOnly

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 99 · function

```
bool UE::Sequencer::FSequencerEditorViewModel::IsReadOnly() const
```

AST · строки 99–103

```
101 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
102 Возвращает !Sequencer || Sequencer->IsReadOnly()
```

<a id="sym-1090149"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSelection

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 105 · function

```
TSharedPtr<FSequencerSelection> UE::Sequencer::FSequencerEditorViewModel::GetSelection() const
```

AST · строки 105–108

```
107 Возвращает StaticCastSharedPtr<FSequencerSelection>(FEditorViewModel::GetSelection())
```

<a id="sym-1090150"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetHotspot

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 110 · function

```
TSharedPtr<ITrackAreaHotspot> UE::Sequencer::FSequencerEditorViewModel::GetHotspot() const
```

AST · строки 110–113

```
112 Возвращает CurrentHotspot
```

<a id="sym-1090151"></a>

## UE::Sequencer::FSequencerEditorViewModel::OnTrackAreaHotspotChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 115 · function

```
void UE::Sequencer::FSequencerEditorViewModel::OnTrackAreaHotspotChanged(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

Выполняет присваивание CurrentHotspot из NewHotspot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в CurrentHotspot значение NewHotspot
```

<a id="sym-1090152"></a>

## UE::Sequencer::FSequencerEditorViewModel::~FSequencerEditorViewModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 120 · function

```
UE::Sequencer::FSequencerEditorViewModel::~FSequencerEditorViewModel()
```

AST · строки 120–128

```
123 Перебор — for (const TUniquePtr<ISequencerCustomization>& Customization : ActiveCustomizations)
125   Вызывает Customization->UnregisterSequencerCustomization()
127 Вызывает ActiveCustomizations.Reset()
```

<a id="sym-1090153"></a>

## UE::Sequencer::FSequencerEditorViewModel::UpdateSequencerCustomizations

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 130 · function

```
bool UE::Sequencer::FSequencerEditorViewModel::UpdateSequencerCustomizations(const UMovieSceneSequence * PreviousFocusedSequence)
```

AST · строки 130–164

```
132 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
133 Объявляет — TSharedPtr<FSequencerCustomizationManager> Manager = SequencerModule.GetSequencerCustomizationManager();
135 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
136 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
137 Вызывает check(FocusedSequence != nullptr)
140 Если (PreviousFocusedSequence && !Manager->NeedsCustomizationChange(PreviousFocusedSequence, FocusedSequence))
142   Возвращает false
146 Перебор — for (const TUniquePtr<ISequencerCustomization>& Customization : ActiveCustomizations)
148   Вызывает Customization->UnregisterSequencerCustomization()
150 Вызывает ActiveCustomizations.Reset()
153 Вызывает Manager->GetSequencerCustomizations(FocusedSequence, ActiveCustomizations)
156 Объявляет — FSequencerCustomizationBuilder Builder(*Sequencer, *FocusedSequence);
157 Перебор — for (const TUniquePtr<ISequencerCustomization>& Customization : ActiveCustomizations)
159   Вызывает Customization->RegisterSequencerCustomization(Builder)
161 Записывает в ActiveCustomizationInfos значение Builder.GetCustomizations()
163 Возвращает true
```

<a id="sym-1090154"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetActiveCustomizationInfos

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 166 · function

```
TArrayView<const FSequencerCustomizationInfo> UE::Sequencer::FSequencerEditorViewModel::GetActiveCustomizationInfos() const
```

AST · строки 166–169

```
168 Возвращает ActiveCustomizationInfos
```

<a id="sym-1090155"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencerMenuExtender

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModel.cpp, строка 171 · function

```
TSharedPtr<FExtender> UE::Sequencer::FSequencerEditorViewModel::GetSequencerMenuExtender(TSharedPtr<FExtensibilityManager> ExtensibilityManager,const TArray<UObject * > & ContextObjects,TFunctionRef<const FOnGetSequencerMenuExtender & (const FSequencerCustomizationInfo &)> Endpoint,FViewModelPtr InViewModel) const
```

AST · строки 171–199

```
175 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
178 Объявляет — TSharedRef<FUICommandList> CommandList(new FUICommandList);
179 Объявляет — TSharedPtr<FExtender> ManagerExtender = ExtensibilityManager->GetAllExtenders(CommandList, ContextObjects);
180 Если (ManagerExtender)
182   Вызывает Extenders.Add(ManagerExtender)
186 Перебор — for (const FSequencerCustomizationInfo& CustomizationInfo : ActiveCustomizationInfos)
188   Объявляет — const FOnGetSequencerMenuExtender& Delegate = ::Invoke(Endpoint, CustomizationInfo);
189   Если (Delegate.IsBound())
191     Объявляет — TSharedPtr<FExtender> CustomizationExtender = Delegate.Execute(InViewModel);
192     Если (CustomizationExtender)
194       Вызывает Extenders.Add(CustomizationExtender)
198 Возвращает FExtender::Combine(Extenders)
```

<a id="sym-1090156"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::FSequencerEditorViewModelImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.cpp, строка 14 · function

```
UE::Sequencer::FSequencerEditorViewModelImpl::FSequencerEditorViewModelImpl(TSharedRef<ISequencer> InSequencer,const FSequencerHostCapabilities & InHostCapabilities)
```

AST · строки 14–18

```
17 Инициализирует — : FSequencerEditorViewModel(InSequencer, InHostCapabilities)
18 Пустое тело функции.
```

<a id="sym-1090157"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::InitializeEditorImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.cpp, строка 20 · function

```
void UE::Sequencer::FSequencerEditorViewModelImpl::InitializeEditorImpl()
```

AST · строки 20–25

```
22 Вызывает Super::InitializeEditorImpl()
24 Вызывает InitLinkedFiltering()
```

<a id="sym-1090158"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::InitLinkedFiltering

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.cpp, строка 27 · function

```
void UE::Sequencer::FSequencerEditorViewModelImpl::InitLinkedFiltering()
```

AST · строки 27–53

```
29 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencerImpl();
36 Объявляет — const TCHAR* ConfigId = ConfigIds::LinkedConfigSubId;
38 Объявляет — constexpr EFilterFlags LinkedFilterFlags = EFilterFlags::PinnedItemsCanSkipFiltering;
39 Объявляет — FFilterBarInitArgs LinkedFilterBarArgs(*Sequencer, ConfigId, LinkedFilterFlags);
40 Записывает в LinkedFilterBarArgs.FilterAreaConfigId значение ConfigIds::FilterArea_Outliner
41 Объявляет — const TSharedRef<FSequencerFilterBar> LinkedFilterBar = FSequencerFilterBar::Make(LinkedFilterBarArgs);
43 Записывает в LinkedFilterFactory значение MakeShared<FLinkedFilterFactoryViewModel>( *Sequencer, LinkedFilterBar, Sequencer->GetNodeTree()->GetFilterEvaluator() )
48 Объявляет — constexpr EFilterFlags UnlinkedFilterFlags = EFilterFlags::PinnedItemsCanSkipFiltering;
49 Объявляет — FMakeLinkedFilterViewModelArgs OutlinerInstanceArgs(ConfigIds::Sequencer_InstancedConfigSubId, UnlinkedFilterFlags);
50 Записывает в OutlinerInstanceArgs.FilterAreaConfigId значение ConfigIds::FilterArea_Outliner
51 Записывает в SequenceFilterInstanceViewModel значение LinkedFilterFactory->MakeFilteringModelImpl(OutlinerInstanceArgs)
52 Записывает в OutlinerFilterArea значение MakeShared<FOutlinerFilterAreaManager>(Sequencer, SequenceFilterInstanceViewModel.ToSharedRef())
```

<a id="sym-1090159"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::FSequencerEditorViewModelImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 19 · prototype

```
UE::Sequencer::FSequencerEditorViewModelImpl::FSequencerEditorViewModelImpl(TSharedRef<ISequencer> InSequencer,const FSequencerHostCapabilities & InHostCapabilities)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090156)

<a id="sym-1090160"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::GetLinkedFilterViewModelImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 21 · function

```
TSharedPtr<FLinkedFilterViewModel> UE::Sequencer::FSequencerEditorViewModelImpl::GetLinkedFilterViewModelImpl() const
```

AST · строки 21–21

```
21 Возвращает SequenceFilterInstanceViewModel
```

<a id="sym-1090161"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::GetLinkedFilterViewModelFactoryImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 22 · function

```
TSharedPtr<FLinkedFilterFactoryViewModel> UE::Sequencer::FSequencerEditorViewModelImpl::GetLinkedFilterViewModelFactoryImpl() const
```

AST · строки 22–22

```
22 Возвращает LinkedFilterFactory
```

<a id="sym-1090162"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::GetOutlinerFilterArea

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 25 · function

```
TSharedPtr<FOutlinerFilterAreaManager> UE::Sequencer::FSequencerEditorViewModelImpl::GetOutlinerFilterArea() const
```

AST · строки 25–25

```
25 Возвращает OutlinerFilterArea
```

<a id="sym-1090163"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::InitializeEditorImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 30 · prototype

```
void UE::Sequencer::FSequencerEditorViewModelImpl::InitializeEditorImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090157)

Комментарий исходника

```
~ Begin FEditorViewModel Interface
```

<a id="sym-1090164"></a>

## UE::Sequencer::FSequencerEditorViewModelImpl::InitLinkedFiltering

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerEditorViewModelImpl.h, строка 44 · prototype

```
void UE::Sequencer::FSequencerEditorViewModelImpl::InitLinkedFiltering()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090158)

Комментарий исходника

```
Inits the systems relevant for linked filtering.
```

<a id="sym-1090165"></a>

## UE::Sequencer::GetParentTrackNodeAndNamePath

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.cpp, строка 21 · function

```
TViewModelPtr<ITrackExtension> UE::Sequencer::GetParentTrackNodeAndNamePath(const TViewModelPtr<IOutlinerExtension> & Node,TArray<FName> & OutNamePath)
```

AST · строки 21–40

```
23 Объявляет — using namespace UE::Sequencer;
25 Вызывает OutNamePath.Add(Node->GetIdentifier())
27 Перебор — for (const TViewModelPtr<IOutlinerExtension>& Parent : Node.AsModel()->GetAncestorsOfType<IOutlinerExtension>())
29   Если (TViewModelPtr<ITrackExtension> Track = Parent.ImplicitCast())
31     Вызывает Algo::Reverse(OutNamePath)
32     Возвращает Track
35   Вызывает OutNamePath.Add(Parent->GetIdentifier())
38 Вызывает OutNamePath.Empty()
39 Возвращает nullptr
```

<a id="sym-1090166"></a>

## UE::Sequencer::SharedParentDetail::GetAncestorsIncludingThis

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.cpp, строка 44 · function

```
TArray<TViewModelPtr<FViewModel>> UE::Sequencer::SharedParentDetail::GetAncestorsIncludingThis(const FViewModel & InViewModel)
```

AST · строки 44–52

```
46 Объявляет — TArray<TViewModelPtr<FViewModel>> Ancestors;
47 Перебор — for (const TViewModelPtr<FViewModel>& Item : InViewModel.GetAncestors())
49   Вызывает Ancestors.Add(Item)
51 Возвращает Ancestors
```

<a id="sym-1090167"></a>

## UE::Sequencer::FindSharedParent

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.cpp, строка 55 · function

```
TOptional<FSharedParentInfo> UE::Sequencer::FindSharedParent(FViewModel & ViewModelA,FViewModel & ViewModelB)
```

AST · строки 55–85

```
58 Если (ViewModelA.GetParent() == ViewModelB.GetParent())
60   Возвращает FSharedParentInfo{ ViewModelA.GetParent(), FViewModelPtr(&ViewModelA), FViewModelPtr(&ViewModelB) }
63 Объявляет — const TArray<TViewModelPtr<FViewModel>> AncestorsA = SharedParentDetail::GetAncestorsIncludingThis(ViewModelA);
64 Объявляет — const TArray<TViewModelPtr<FViewModel>> AncestorsB = SharedParentDetail::GetAncestorsIncludingThis(ViewModelB);
65 Объявляет — const int32 MinNum = FMath::Min(AncestorsA.Num(), AncestorsB.Num());
66 Цикл — for (int32 Index = 0; Index < MinNum; ++Index)
68   Объявляет — const bool bModelsShareParent = AncestorsA[Index] == AncestorsB[Index];
69   Если (bModelsShareParent)
71     Переходит к следующей итерации — continue;
74   Если (Index == 0)
77     Возвращает {}
80   Объявляет — const TViewModelPtr<FViewModel> LastSharedParent = AncestorsA[Index - 1];
81   Возвращает FSharedParentInfo(LastSharedParent, AncestorsA[Index], AncestorsB[Index])
84 Возвращает {}
```

<a id="sym-1090168"></a>

## UE::Sequencer::ComesFirstInHierarchy

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.cpp, строка 87 · function

```
bool UE::Sequencer::ComesFirstInHierarchy(const FViewModelPtr & ViewModelA,const FViewModelPtr & ViewModelB)
```

AST · строки 87–117

```
89 Объявляет — const TOptional<FSharedParentInfo> ParentInfo = ViewModelA && ViewModelB ? FindSharedParent(*ViewModelA, *ViewModelB) : TOptional<FSharedParentInfo>{};
94 Объявляет — const bool bIsLessByPtr = ViewModelA.Get() < ViewModelB.Get();
95 Если (!ParentInfo)
97   Возвращает bIsLessByPtr
100 Объявляет — const FViewModelPtr& Parent = ParentInfo->Parent;
101 Перебор — for (const FViewModelPtr& Child : Parent->GetChildren())
103   Если (Child == ViewModelA)
106     Возвращает true
109   Если (Child == ViewModelB)
112     Возвращает false
116 Возвращает bIsLessByPtr
```

<a id="sym-1090169"></a>

## UE::Sequencer::GetParentTrackNodeAndNamePath

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.h, строка 23 · prototype

```
TViewModelPtr<ITrackExtension> UE::Sequencer::GetParentTrackNodeAndNamePath(const TViewModelPtr<IOutlinerExtension> & Node,TArray<FName> & OutNamePath)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090165)

Комментарий исходника

```
Takes a display node and traverses it's parents to find the nearest track node if any.  Also collects the names of the nodes which make
up the path from the track node to the display node being checked.  The name path includes the name of the node being checked, but not
the name of the track node.
```

<a id="sym-1090170"></a>

## UE::Sequencer::FindSharedParent

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.h, строка 42 · prototype

```
TOptional<FSharedParentInfo> UE::Sequencer::FindSharedParent(const FViewModel & ViewModelA,const FViewModel & ViewModelB)
```

Комментарий исходника

```
Walks up the hierarchy of both view models and finds the first shared parent. Returns unset if there is no shared parent.
```

<a id="sym-1090171"></a>

## UE::Sequencer::ComesFirstInHierarchy

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerModelUtils.h, строка 48 · prototype

```
bool UE::Sequencer::ComesFirstInHierarchy(const FViewModelPtr & ViewModelA,const FViewModelPtr & ViewModelB)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090168)

Комментарий исходника

```
Utility for implementing ViewModelA < ViewModelB based on whether ViewModelA appears first in the tree hierarchy.
@return Whether ViewModelA comes first in the tree hierarchy.
```

<a id="sym-1090172"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::FSequencerOutlinerViewModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 22 · function

```
UE::Sequencer::FSequencerOutlinerViewModel::FSequencerOutlinerViewModel()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1090173"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::RequestUpdate

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 26 · function

```
void UE::Sequencer::FSequencerOutlinerViewModel::RequestUpdate()
```

AST · строки 26–35

```
28 Объявляет — FSequencerEditorViewModel* EditorViewModel = GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
29 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
31 Если (Sequencer)
33   Вызывает Sequencer->RefreshTree()
```

<a id="sym-1090174"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::CreateContextMenuWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 37 · function

```
TSharedPtr<SWidget> UE::Sequencer::FSequencerOutlinerViewModel::CreateContextMenuWidget()
```

AST · строки 37–57

```
39 Объявляет — FSequencerEditorViewModel* EditorViewModel = GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
40 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
42 Если (Sequencer)
44   Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
45   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Sequencer->GetCommandBindings());
47   Вызывает BuildContextMenu(MenuBuilder)
49   Вызывает MenuBuilder.BeginSection("Edit")
50   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
51   Вызывает MenuBuilder.EndSection()
53   Возвращает MenuBuilder.MakeWidget()
56 Возвращает nullptr
```

<a id="sym-1090175"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 59 · function

```
void UE::Sequencer::FSequencerOutlinerViewModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 59–86

```
61 Объявляет — FSequencerEditorViewModel* EditorViewModel = GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
62 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
65 Вызывает MenuBuilder.BeginSection("MainMenu")
66 Вызывает OnGetAddMenuContent.ExecuteIfBound(MenuBuilder, Sequencer.ToSharedRef())
67 Вызывает MenuBuilder.EndSection()
72 Вызывает MenuBuilder.BeginSection("AAObjectBindings")
73 Если (Sequencer.IsValid())
75   Вызывает Sequencer->BuildAddObjectBindingsMenu(MenuBuilder)
77 Вызывает MenuBuilder.EndSection()
80 Вызывает MenuBuilder.BeginSection("AddTracks")
81 Если (Sequencer.IsValid())
83   Вызывает Sequencer->BuildAddTrackMenu(MenuBuilder)
85 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090176"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::BuildCustomContextMenuForGuid

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 88 · function

```
void UE::Sequencer::FSequencerOutlinerViewModel::BuildCustomContextMenuForGuid(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

Передаёт управление OnBuildCustomContextMenuForGuid.ExecuteIfBound с аргументами MenuBuilder, ObjectBinding. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OnBuildCustomContextMenuForGuid.ExecuteIfBound(MenuBuilder, ObjectBinding)
```

<a id="sym-1090177"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::InitiateDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 93 · function

```
TSharedRef<FDragDropOperation> UE::Sequencer::FSequencerOutlinerViewModel::InitiateDrag(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedModels)
```

AST · строки 93–145

```
96 Объявляет — bool bAllTrackRows = true;
97 Объявляет — TSharedPtr<ITrackExtension> CommonParentTrack;
99 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : InDraggedModels)
101   Объявляет — TViewModelPtr<ITrackRowExtension> RowModel = WeakModel.Pin().ImplicitCast();
102   Если (!RowModel)
104     Записывает в bAllTrackRows значение false
105     Выходит из ближайшего цикла или switch — break;
108   Объявляет — TViewModelPtr<ITrackExtension> ParentTrack = RowModel.AsModel()->FindAncestorOfType<ITrackExtension>();
109   Если (!ParentTrack)
111     Записывает в bAllTrackRows значение false
112     Выходит из ближайшего цикла или switch — break;
116   Если (!CommonParentTrack.IsValid())
118     Записывает в CommonParentTrack значение ParentTrack.ImplicitCast()
120   Иначе
120     Если (TSharedPtr<ITrackExtension> OtherParent = ParentTrack.ImplicitCast())
122       Если (CommonParentTrack != OtherParent)
124         Записывает в bAllTrackRows значение false
125         Выходит из ближайшего цикла или switch — break;
128     Иначе
130       Записывает в bAllTrackRows значение false
131       Выходит из ближайшего цикла или switch — break;
136 Если (bAllTrackRows && CommonParentTrack.IsValid())
138   Объявляет — FText DefaultText = FText::Format(NSLOCTEXT("SequencerOutlinerViewModel", "ReorderTrackRowsFormat", "Reorder {0} track row(s)"), FText::AsNumber(InDraggedModels.Num()));
139   Возвращает FTrackRowReorderDragDropOp::New(MoveTemp(InDraggedModels), DefaultText, nullptr)
143 Объявляет — FText DefaultText = FText::Format( NSLOCTEXT( "SequencerOutlinerViewModel", "DefaultDragDropFormat", "Move {0} item(s)" ), FText::AsNumber( InDraggedModels.Num() ) );
144 Возвращает FSequencerOutlinerDragDropOp::New( MoveTemp(InDraggedModels), DefaultText, nullptr )
```

<a id="sym-1090178"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetNextKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 147 · function

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetNextKey(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,const bool bAllowLoop)
```

Возвращает результат GetNextKeyInternal с аргументами InNodes, FrameNumber, TimeUnit, Range, EFindKeyDirection::Forwards, bAllowLoop. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает GetNextKeyInternal(InNodes, FrameNumber, TimeUnit, Range, EFindKeyDirection::Forwards, bAllowLoop)
```

<a id="sym-1090179"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetPreviousKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 152 · function

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetPreviousKey(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,const bool bAllowLoop)
```

Возвращает результат GetNextKeyInternal с аргументами InNodes, FrameNumber, TimeUnit, Range, EFindKeyDirection::Backwards, bAllowLoop. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает GetNextKeyInternal(InNodes, FrameNumber, TimeUnit, Range, EFindKeyDirection::Backwards, bAllowLoop)
```

<a id="sym-1090180"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetNextKeyInternal

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerOutlinerViewModel.cpp, строка 157 · function

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetNextKeyInternal(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,EFindKeyDirection Direction,const bool bAllowLoop)
```

AST · строки 157–201

```
159 Объявляет — FSequencerEditorViewModel* EditorViewModel = GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
160 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
161 Если (Sequencer.IsValid())
163   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
164   Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
166   Объявляет — FSequencerKeyCollection* KeyCollection = Sequencer->GetKeyCollection();
168   Объявляет — const float DuplicateThresholdSeconds = SMALL_NUMBER;
169   Объявляет — const int64 TotalMaxSeconds = static_cast<int64>(TNumericLimits<int32>::Max() / TickResolution.AsDecimal());
171   Объявляет — FFrameNumber ThresholdFrames = (DuplicateThresholdSeconds * TickResolution).FloorToFrame();
172   Если (ThresholdFrames.Value < -TotalMaxSeconds)
174     Записывает в ThresholdFrames.Value значение TotalMaxSeconds
176   Иначе
176     Если (ThresholdFrames.Value > TotalMaxSeconds)
178       Записывает в ThresholdFrames.Value значение TotalMaxSeconds
181   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
183     Записывает в FrameNumber значение ConvertFrameTime(FrameNumber, DisplayRate, TickResolution).FloorToFrame()
186   Вызывает KeyCollection->Update(FSequencerKeyCollectionSignature::FromNodesRecursive(InNodes, ThresholdFrames))
188   Объявляет — TOptional<FFrameNumber> NextKey = KeyCollection->GetNextKey(FrameNumber, Direction, Range, EFindKeyType::FKT_All, bAllowLoop);
189   Если (NextKey.IsSet())
191     Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
193       Возвращает ConvertFrameTime(NextKey.GetValue(), TickResolution, DisplayRate).FloorToFrame()
196     Возвращает NextKey.GetValue()
200 Возвращает FrameNumber
```

<a id="sym-1090181"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::FSequencerTrackAreaViewModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerTrackAreaViewModel.cpp, строка 20 · function

```
UE::Sequencer::FSequencerTrackAreaViewModel::FSequencerTrackAreaViewModel(TSharedRef<ISequencer> InSequencer)
```

AST · строки 20–23

```
21 Инициализирует — : WeakSequencer(InSequencer)
22 Пустое тело функции.
```

<a id="sym-1090182"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::InitializeDefaultEditTools

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerTrackAreaViewModel.cpp, строка 25 · function

```
void UE::Sequencer::FSequencerTrackAreaViewModel::InitializeDefaultEditTools(UE::Sequencer::STrackAreaView & InTrackArea)
```

AST · строки 25–33

```
27 Объявляет — TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(WeakSequencer.Pin());
28 Если (ensure(Sequencer))
30   Вызывает AddEditTool(MakeShared<FSequencerEditTool_Selection>(*Sequencer, InTrackArea))
31   Вызывает AddEditTool(MakeShared<FSequencerEditTool_Movement>(*Sequencer, InTrackArea))
```

<a id="sym-1090183"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::GetTickResolution

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerTrackAreaViewModel.cpp, строка 35 · function

```
FFrameRate UE::Sequencer::FSequencerTrackAreaViewModel::GetTickResolution() const
```

AST · строки 35–42

```
37 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
39   Возвращает Sequencer->GetFocusedTickResolution()
41 Возвращает FFrameRate()
```

<a id="sym-1090184"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::GetViewRange

Source/Editor/Sequencer/Private/MVVM/ViewModels/SequencerTrackAreaViewModel.cpp, строка 44 · function

```
TRange<double> UE::Sequencer::FSequencerTrackAreaViewModel::GetViewRange() const
```

AST · строки 44–51

```
46 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
48   Возвращает Sequencer->GetViewRange()
50 Возвращает TRange<double>::Empty()
```

<a id="sym-1090185"></a>

## UE::Sequencer::FSpawnableModel::FSpawnableModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 30 · function

```
UE::Sequencer::FSpawnableModel::FSpawnableModel(FSequenceModel * InOwnerModel,const FMovieSceneBinding & InBinding,const FMovieSceneSpawnable & InSpawnable)
```

AST · строки 30–33

```
31 Инициализирует — : FObjectBindingModel(InOwnerModel, InBinding)
32 Пустое тело функции.
```

<a id="sym-1090186"></a>

## UE::Sequencer::FSpawnableModel::~FSpawnableModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 35 · function

```
UE::Sequencer::FSpawnableModel::~FSpawnableModel()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1090187"></a>

## UE::Sequencer::FSpawnableModel::GetType

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 39 · function

```
EObjectBindingType UE::Sequencer::FSpawnableModel::GetType() const
```

AST · строки 39–42

```
41 Возвращает EObjectBindingType::Spawnable
```

<a id="sym-1090188"></a>

## UE::Sequencer::FSpawnableModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 44 · function

```
void UE::Sequencer::FSpawnableModel::OnConstruct()
```

AST · строки 44–67

```
46 Вызывает FObjectBindingModel::OnConstruct()
48 Объявляет — UMovieScene* MovieScene = OwnerModel ? OwnerModel->GetMovieScene() : nullptr;
49 Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene ? MovieScene->FindSpawnable(ObjectBindingID) : nullptr;
51 Если (Spawnable)
53   Объявляет — FObjectBindingModelStorageExtension* ObjectBindingStorage = OwnerModel->CastDynamic<FObjectBindingModelStorageExtension>();
56   Перебор — for (FGuid ChildPossessableGuid : Spawnable->GetChildPossessables())
58     Если (const FMovieSceneBinding* ChildBinding = MovieScene->FindBinding(ChildPossessableGuid))
60       Объявляет — TSharedPtr<FViewModel> ObjectModel = ObjectBindingStorage->GetOrCreateModelForBinding(*ChildBinding);
62       Вызывает GetChildList(EViewModelListType::Outliner) .AddChild(ObjectModel)
```

<a id="sym-1090189"></a>

## UE::Sequencer::FSpawnableModel::FindObjectClass

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 69 · function

```
const UClass * UE::Sequencer::FSpawnableModel::FindObjectClass() const
```

AST · строки 69–80

```
71 Объявляет — UMovieScene* MovieScene = OwnerModel ? OwnerModel->GetMovieScene() : nullptr;
72 Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene ? MovieScene->FindSpawnable(ObjectBindingID) : nullptr;
74 Если (!Spawnable || Spawnable->GetObjectTemplate() == nullptr)
76   Возвращает UObject::StaticClass()
79 Возвращает Spawnable->GetObjectTemplate()->GetClass()
```

<a id="sym-1090190"></a>

## UE::Sequencer::FSpawnableModel::GetIconToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 82 · function

```
FText UE::Sequencer::FSpawnableModel::GetIconToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SpawnableToolTip", "This item is spawned by sequencer according to this object's spawn track.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает LOCTEXT("SpawnableToolTip", "This item is spawned by sequencer according to this object's spawn track.")
```

<a id="sym-1090191"></a>

## UE::Sequencer::FSpawnableModel::GetIconOverlayBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 87 · function

```
const FSlateBrush * UE::Sequencer::FSpawnableModel::GetIconOverlayBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.SpawnableIconOverlay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FAppStyle::GetBrush("Sequencer.SpawnableIconOverlay")
```

<a id="sym-1090192"></a>

## UE::Sequencer::FSpawnableModel::GetTooltipForSingleObjectBinding

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 92 · function

```
FText UE::Sequencer::FSpawnableModel::GetTooltipForSingleObjectBinding() const
```

AST · строки 92–100

```
94 Объявляет — const UClass* ClassForObjectBinding = FindObjectClass();
95 Если (ClassForObjectBinding)
97   Возвращает FText::Format(LOCTEXT("SpawnableBoundObjectToolTip", "Spawnable Class: {0} (BindingID: {1})"), FText::FromName(ClassForObjectBinding->GetFName()), FText::FromString(LexToString(ObjectBindingID)))
99 Возвращает FObjectBindingModel::GetTooltipForSingleObjectBinding()
```

<a id="sym-1090193"></a>

## UE::Sequencer::FSpawnableModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/SpawnableModel.cpp, строка 102 · function

```
void UE::Sequencer::FSpawnableModel::Delete()
```

AST · строки 102–116

```
104 Вызывает FObjectBindingModel::Delete()
106 Если (OwnerModel)
108   Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
109   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
111   Если (MovieScene && MovieScene->RemoveSpawnable(ObjectBindingID))
113     Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(ObjectBindingID, OwnerModel->GetSequenceID(), *Sequencer)
```

<a id="sym-1090194"></a>

## UE::Sequencer::FTrackModel::FTrackModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 50 · function

```
UE::Sequencer::FTrackModel::FTrackModel(UMovieSceneTrack * Track)
```

AST · строки 50–60

```
51 Инициализирует — : SectionList(EViewModelListType::TrackArea) , TopLevelChannelList(GetTopLevelChannelGroupType()) , WeakTrack(Track) , bNeedsUpdate(false)
56 Вызывает RegisterChildList(&SectionList)
57 Вызывает RegisterChildList(&TopLevelChannelList)
59 Вызывает SetIdentifier(Track->GetFName())
```

<a id="sym-1090195"></a>

## UE::Sequencer::FTrackModel::~FTrackModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 62 · function

```
UE::Sequencer::FTrackModel::~FTrackModel()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1090196"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannelType

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 66 · function

```
EViewModelListType UE::Sequencer::FTrackModel::GetTopLevelChannelType()
```

AST · строки 66–70

```
68 Объявляет — static EViewModelListType TopLevelChannel = RegisterCustomModelListType();
69 Возвращает TopLevelChannel
```

<a id="sym-1090197"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannelGroupType

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 72 · function

```
EViewModelListType UE::Sequencer::FTrackModel::GetTopLevelChannelGroupType()
```

AST · строки 72–76

```
74 Объявляет — static EViewModelListType TopLevelChannelGroup = RegisterCustomModelListType();
75 Возвращает TopLevelChannelGroup
```

<a id="sym-1090198"></a>

## UE::Sequencer::FTrackModel::GetSectionModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 78 · function

```
FViewModelChildren UE::Sequencer::FTrackModel::GetSectionModels()
```

Возвращает результат GetChildrenForList с аргументами &SectionList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetChildrenForList(&SectionList)
```

<a id="sym-1090199"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 83 · function

```
FViewModelChildren UE::Sequencer::FTrackModel::GetTopLevelChannels()
```

Возвращает результат GetChildrenForList с аргументами &TopLevelChannelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает GetChildrenForList(&TopLevelChannelList)
```

<a id="sym-1090200"></a>

## UE::Sequencer::FTrackModel::GetTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 88 · function

```
UMovieSceneTrack * UE::Sequencer::FTrackModel::GetTrack() const
```

Возвращает результат WeakTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает WeakTrack.Get()
```

<a id="sym-1090201"></a>

## UE::Sequencer::FTrackModel::GetTrackEditor

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 93 · function

```
TSharedPtr<ISequencerTrackEditor> UE::Sequencer::FTrackModel::GetTrackEditor() const
```

AST · строки 93–96

```
95 Возвращает TrackEditor
```

<a id="sym-1090202"></a>

## UE::Sequencer::FTrackModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 98 · function

```
void UE::Sequencer::FTrackModel::OnConstruct()
```

AST · строки 98–112

```
100 Объявляет — UMovieSceneTrack* Track = GetTrack();
101 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
102 Вызывает check(SequenceModel && Track)
104 Если (!IsLinked())
106   Вызывает Track->EventHandlers.Link(this)
109 Записывает в TrackEditor значение SequenceModel->GetSequencer()->GetTrackEditor(Track)
111 Вызывает ForceUpdate()
```

<a id="sym-1090203"></a>

## UE::Sequencer::FTrackModel::OnModifiedDirectly

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 114 · function

```
void UE::Sequencer::FTrackModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

AST · строки 114–121

```
116 Если (!bNeedsUpdate)
118   Записывает в bNeedsUpdate значение true
119   Вызывает UMovieSceneSignedObject::AddFlushSignal(SharedThis(this))
```

<a id="sym-1090204"></a>

## UE::Sequencer::FTrackModel::OnModifiedIndirectly

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 123 · function

```
void UE::Sequencer::FTrackModel::OnModifiedIndirectly(UMovieSceneSignedObject * InSource)
```

AST · строки 123–130

```
125 Если (!bNeedsUpdate)
127   Записывает в bNeedsUpdate значение true
128   Вызывает UMovieSceneSignedObject::AddFlushSignal(SharedThis(this))
```

<a id="sym-1090205"></a>

## UE::Sequencer::FTrackModel::OnDeferredModifyFlush

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 132 · function

```
void UE::Sequencer::FTrackModel::OnDeferredModifyFlush()
```

AST · строки 132–139

```
134 Если (bNeedsUpdate)
136   Вызывает ForceUpdate()
137   Записывает в bNeedsUpdate значение false
```

<a id="sym-1090206"></a>

## UE::Sequencer::FTrackModel::ForceUpdate

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 141 · function

```
void UE::Sequencer::FTrackModel::ForceUpdate()
```

AST · строки 141–321

```
143 Объявляет — FViewModelHierarchyOperation HierarchyOperation(GetSharedData());
145 Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
146 Объявляет — FViewModelChildren SectionChildren = GetChildList(EViewModelListType::TrackArea);
147 Объявляет — FViewModelChildren TopLevelChannelChildren = GetChildList(GetTopLevelChannelGroupType());
149 Объявляет — UMovieSceneTrack* Track = WeakTrack.Get();
150 Если (!Track)
153   Вызывает OutlinerChildren.Empty()
154   Вызывает SectionChildren.Empty()
155   Вызывает TopLevelChannelChildren.Empty()
156   Завершает вызов без значения
159 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
160 Если (!SequenceModel)
163   Завершает вызов без значения
166 Объявляет — FSectionModelStorageExtension* SectionModelStorage = SequenceModel->CastDynamic<FSectionModelStorageExtension>();
168 Объявляет — FGuid ObjectBinding;
169 Если (TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = FindAncestorOfType<IObjectBindingExtension>())
171   Записывает в ObjectBinding значение ObjectBindingExtension->GetObjectGuid()
174 Объявляет — TBitArray<> PopulatedRows;
176 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
178   Объявляет — const int32 RowIndex = Section->GetRowIndex();
179   Вызывает PopulatedRows.PadToNum(RowIndex + 1, false)
180   Записывает в PopulatedRows[RowIndex] значение true
183 Объявляет — const int32 NumRows = PopulatedRows.CountSetBits();
185 Объявляет — FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>();
187 Если (NumRows == 0)
190   Вызывает SetExpansion(false)
193   Вызывает OutlinerChildren.Empty()
194   Вызывает SectionChildren.Empty()
195   Вызывает TopLevelChannelChildren.Empty()
197 Иначе
197   Если (NumRows == 1)
200     Объявляет — TSharedPtr<FViewModel> SectionsTail;
202     Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
203     Вызывает GetChildrenForList(&SectionList).MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
205     Объявляет — bool bNeedsLayout = NumRows != PreviousLayoutNumRows;
208     Объявляет — TSet<TSharedPtr<FSectionModel>> CollapsedSections;
210     Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
212       Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(Section);
213       Если (!SectionModel && TrackEditor)
215         Объявляет — TSharedRef<ISequencerSection> SectionInterface = TrackEditor->MakeSectionInterface(*Section, *Track, ObjectBinding);
216         Записывает в SectionModel значение SectionModelStorage->CreateModelForSection(Section, SectionInterface)
217         Записывает в bNeedsLayout значение true
219       Иначе
221         Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = SectionModel->FindAncestorOfType<IOutlinerExtension>();
222         Если (Outliner && (Outliner->IsExpanded() == false))
224           Вызывает CollapsedSections.Add(SectionModel)
227       Если (ensure(SectionModel))
229         Обновляет bNeedsLayout операцией |= с SectionModel->NeedsLayout()
232         Вызывает SectionChildren.InsertChild(SectionModel, SectionsTail)
233         Записывает в SectionsTail значение SectionModel
238     Обновляет bNeedsLayout операцией |= с !RecycledModels.GetChildren().IsEmpty()
240     Если (bNeedsLayout)
243       Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
244       Вызывает TopLevelChannelChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
249       Объявляет — FTrackModelLayoutBuilder LayoutBuilder(AsShared());
251       Перебор — for (TSharedPtr<FSectionModel> Section : TViewModelListIterator<FSectionModel>(&SectionList))
253         Вызывает LayoutBuilder.RefreshLayout(Section)
254         Если (CollapsedSections.Contains(Section))
256           Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = Section->FindAncestorOfType<IOutlinerExtension>();
257           Если (Outliner)
259             Вызывает Outliner->SetExpansion(false)
264       Если (OutlinerChildren.IsEmpty())
267         Вызывает SetExpansion(false)
271   Иначе
274     Вызывает SetExpansion(true)
279     Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
280     Вызывает GetChildrenForList(&SectionList).MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
281     Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
282     Вызывает TopLevelChannelChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
285     Объявляет — FTrackRowModelStorageExtension* TrackRowModelStorage = SequenceModel->CastDynamic<FTrackRowModelStorageExtension>();
286     Вызывает check(TrackRowModelStorage)
289     Объявляет — TSharedPtr<FTrackRowModel> LastTrackRowModel;
290     Цикл — for (TConstSetBitIterator<> It(PopulatedRows); It; ++It)
292       Объявляет — const int32 RowIndex = It.GetIndex();
294       Объявляет — bool bNeedsLayout = NumRows != PreviousLayoutNumRows;
296       Объявляет — TSharedPtr<FTrackRowModel> TrackRowModel = TrackRowModelStorage->FindModelForTrackRow(Track, RowIndex);
297       Если (!TrackRowModel)
299         Записывает в TrackRowModel значение TrackRowModelStorage->CreateModelForTrackRow(Track, RowIndex)
300         Записывает в bNeedsLayout значение true
303       Если (ensure(TrackRowModel))
305         Вызывает OutlinerChildren.InsertChild(TrackRowModel, LastTrackRowModel)
306         Записывает в LastTrackRowModel значение TrackRowModel
308         Вызывает TrackRowModel->RefreshLayout(bNeedsLayout)
314 Если (DecorationModelStorage)
316   Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
317   Вызывает DecorationModelStorage->SyncDecorationModels(Track, Track, OutlinerChildren, SequencerPtr.Get())
320 Записывает в PreviousLayoutNumRows значение NumRows
```

<a id="sym-1090207"></a>

## UE::Sequencer::FTrackModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 323 · function

```
FOutlinerSizing UE::Sequencer::FTrackModel::GetOutlinerSizing() const
```

AST · строки 323–335

```
325 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
326 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
328 Объявляет — float Height = Density.UniformHeight.Get(SequencerLayoutConstants::SectionAreaDefaultHeight);
329 Если (auto It = SectionList.Iterate<FSectionModel>(); It)
331   Объявляет — TSharedPtr<FSectionModel> Section = *It;
332   Записывает в Height значение Section->GetSectionInterface()->GetSectionHeight(Density)
334 Возвращает FOutlinerSizing(Height)
```

<a id="sym-1090208"></a>

## UE::Sequencer::FTrackModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 337 · function

```
void UE::Sequencer::FTrackModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

AST · строки 337–340

```
339 Вызывает FOutlinerItemModel::GetIdentifier().ToString(OutString)
```

<a id="sym-1090209"></a>

## UE::Sequencer::FTrackModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 342 · function

```
FTrackAreaParameters UE::Sequencer::FTrackModel::GetTrackAreaParameters() const
```

AST · строки 342–348

```
344 Объявляет — FTrackAreaParameters Params;
345 Записывает в Params.LaneType значение ETrackAreaLaneType::Nested
346 Записывает в Params.TrackLanePadding.Bottom значение 1.f
347 Возвращает Params
```

<a id="sym-1090210"></a>

## UE::Sequencer::FTrackModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 350 · function

```
FViewModelVariantIterator UE::Sequencer::FTrackModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к SectionList и возвращает результат.

AST · строки 350–353

```
352 Возвращает &SectionList
```

<a id="sym-1090211"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 355 · function

```
FViewModelVariantIterator UE::Sequencer::FTrackModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к TopLevelChannelList и возвращает результат.

AST · строки 355–358

```
357 Возвращает &TopLevelChannelList
```

<a id="sym-1090212"></a>

## UE::Sequencer::FTrackModel::CanRename

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 360 · function

```
bool UE::Sequencer::FTrackModel::CanRename() const
```

AST · строки 360–364

```
362 Объявляет — UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(GetTrack());
363 Возвращает NameableTrack && NameableTrack->CanRename()
```

<a id="sym-1090213"></a>

## UE::Sequencer::FTrackModel::Rename

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 366 · function

```
void UE::Sequencer::FTrackModel::Rename(const FText & NewName)
```

AST · строки 366–383

```
368 Объявляет — UMovieSceneNameableTrack* NameableTrack = ::Cast<UMovieSceneNameableTrack>(GetTrack());
370 Если (NameableTrack && !NameableTrack->GetDisplayName().EqualTo(NewName))
372   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "RenameTrack", "Rename Track"));
373   Вызывает NameableTrack->SetDisplayName(NewName)
375   Вызывает SetIdentifier(FName(*NewName.ToString()))
378   Если (TSharedPtr<FSequenceModel> OwnerModel = FindAncestorOfType<FSequenceModel>())
380     Вызывает OwnerModel->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1090214"></a>

## UE::Sequencer::FTrackModel::IsRenameValidImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 385 · function

```
bool UE::Sequencer::FTrackModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

AST · строки 385–393

```
387 Объявляет — UMovieSceneNameableTrack* NameableTrack = ::Cast<UMovieSceneNameableTrack>(GetTrack());
388 Если (NameableTrack)
390   Возвращает NameableTrack->ValidateDisplayName(NewName, OutErrorMessage)
392 Возвращает false
```

<a id="sym-1090215"></a>

## UE::Sequencer::FTrackModel::SortChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 395 · function

```
void UE::Sequencer::FTrackModel::SortChildren()
```

AST · строки 395–398

```
396 Пустое тело функции.
```

<a id="sym-1090216"></a>

## UE::Sequencer::FTrackModel::GetSortingKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 400 · function

```
FSortingKey UE::Sequencer::FTrackModel::GetSortingKey() const
```

AST · строки 400–415

```
402 Объявляет — FSortingKey SortingKey;
404 Если (UMovieSceneTrack* Track = GetTrack())
406   Записывает в SortingKey.DisplayName значение Track->GetDisplayName()
407   Записывает в SortingKey.CustomOrder значение Track->GetSortingOrder()
411 Объявляет — const bool bHasParentObjectBinding = (CastParent<IObjectBindingExtension>() != nullptr);
412 Вызывает SortingKey.PrioritizeBy(bHasParentObjectBinding ? 1 : 2)
414 Возвращает SortingKey
```

<a id="sym-1090217"></a>

## UE::Sequencer::FTrackModel::SetCustomOrder

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 417 · function

```
void UE::Sequencer::FTrackModel::SetCustomOrder(int32 InCustomOrder)
```

AST · строки 417–423

```
419 Если (UMovieSceneTrack* Track = GetTrack())
421   Вызывает Track->SetSortingOrder(InCustomOrder)
```

<a id="sym-1090218"></a>

## UE::Sequencer::FTrackModel::HasCurves

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 425 · function

```
bool UE::Sequencer::FTrackModel::HasCurves() const
```

AST · строки 425–436

```
427 Объявляет — FViewModelChildren TopLevelChannels = const_cast<FTrackModel*>(this)->GetTopLevelChannels();
428 Цикл — for (auto It(TopLevelChannels.IterateSubList<FChannelGroupModel>()); It; ++It)
430   Если (It->HasCurves())
432     Возвращает true
435 Возвращает false
```

<a id="sym-1090219"></a>

## UE::Sequencer::FTrackModel::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 438 · function

```
void UE::Sequencer::FTrackModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 438–445

```
440 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast();
441 Если (ChannelGroup)
443   Вызывает ChannelGroup->CreateCurveModels(OutCurveModels)
```

<a id="sym-1090220"></a>

## UE::Sequencer::FTrackModel::GetDefaultExpansionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 447 · function

```
bool UE::Sequencer::FTrackModel::GetDefaultExpansionState() const
```

AST · строки 447–463

```
449 Объявляет — TViewModelListIterator<ITrackRowExtension> It = GetChildrenOfType<ITrackRowExtension>();
450 Объявляет — const bool bHasTrackRows = (bool)It;
451 Если (bHasTrackRows)
453   Возвращает true
456 Объявляет — UMovieSceneTrack* Track = GetTrack();
457 Если (TrackEditor && Track)
459   Возвращает TrackEditor->GetDefaultExpansionState(Track)
462 Возвращает false
```

<a id="sym-1090221"></a>

## UE::Sequencer::FTrackModel::IsDimmed

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 465 · function

```
bool UE::Sequencer::FTrackModel::IsDimmed() const
```

AST · строки 465–499

```
467 Объявляет — UMovieSceneTrack* Track = GetTrack();
469 Если (Track)
471   Если (Track->IsEvalDisabled())
473     Возвращает true
475   Если (Track->ConditionContainer.Condition)
477     Объявляет — FGuid BindingID;
478     Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
479     Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
481       Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
483     Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
485       Записывает в SequenceID значение SequenceModel->GetSequenceID()
487       Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
489         Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, Track->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
491           Возвращает true
498 Возвращает FOutlinerItemModel::IsDimmed()
```

<a id="sym-1090222"></a>

## UE::Sequencer::FTrackModel::GetLabelFont

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 501 · function

```
FSlateFontInfo UE::Sequencer::FTrackModel::GetLabelFont() const
```

AST · строки 501–525

```
503 Объявляет — bool bAllAnimated = false;
504 Объявляет — TViewModelPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannelList.GetHead().ImplicitCast();
505 Если (TopLevelChannel)
507   Перебор — for (const TViewModelPtr<FChannelModel>& ChannelModel : TopLevelChannel->GetTrackAreaModelListAs<FChannelModel>())
509     Объявляет — FMovieSceneChannel* Channel = ChannelModel->GetChannel();
510     Если (!Channel || Channel->GetNumKeys() == 0)
512       Возвращает FOutlinerItemModel::GetLabelFont()
514     Иначе
516       Записывает в bAllAnimated значение true
519   Если (bAllAnimated == true)
521     Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont")
524 Возвращает FOutlinerItemModel::GetLabelFont()
```

<a id="sym-1090223"></a>

## UE::Sequencer::FTrackModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 527 · function

```
const FSlateBrush * UE::Sequencer::FTrackModel::GetIconBrush() const
```

AST · строки 527–530

```
529 Возвращает TrackEditor ? TrackEditor->GetIconBrush() : nullptr
```

<a id="sym-1090224"></a>

## UE::Sequencer::FTrackModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 532 · function

```
FText UE::Sequencer::FTrackModel::GetLabel() const
```

AST · строки 532–536

```
534 Объявляет — UMovieSceneTrack* Track = GetTrack();
535 Возвращает Track ? Track->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-1090225"></a>

## UE::Sequencer::FTrackModel::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 538 · function

```
FSlateColor UE::Sequencer::FTrackModel::GetLabelColor() const
```

AST · строки 538–574

```
540 Объявляет — UMovieSceneTrack* Track = GetTrack();
541 Если (!Track)
543   Возвращает FSlateColor::UseForeground()
546 Объявляет — FMovieSceneLabelParams LabelParams;
547 Записывает в LabelParams.bIsDimmed значение IsDimmed()
548 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
550   Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
552     Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
553     Записывает в LabelParams.Player значение SequencerModel->GetSequencer().Get()
554     Если (LabelParams.Player)
556       Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
558         Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
563         Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
564         Если (BoundObjects.Num() == 0)
566           Возвращает ObjectBindingModel->GetLabelColor()
573 Возвращает Track->GetLabelColor(LabelParams)
```

<a id="sym-1090226"></a>

## UE::Sequencer::FTrackModel::GetLabelToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 576 · function

```
FText UE::Sequencer::FTrackModel::GetLabelToolTipText() const
```

AST · строки 576–603

```
578 Объявляет — UMovieSceneTrack* Track = GetTrack();
579 Если (!Track)
581   Возвращает FText()
584 Объявляет — FMovieSceneLabelParams LabelParams;
585 Записывает в LabelParams.bIsDimmed значение IsDimmed()
586 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
588   Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
590     Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
591     Записывает в LabelParams.Player значение SequencerModel->GetSequencer().Get()
592     Если (LabelParams.Player)
594       Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
596         Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
598       Возвращает Track->GetDisplayNameToolTipText(LabelParams)
602 Возвращает FText()
```

<a id="sym-1090227"></a>

## UE::Sequencer::FTrackModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 605 · function

```
TSharedPtr<SWidget> UE::Sequencer::FTrackModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 605–616

```
609 Если (!TrackEditor)
611   Возвращает FEvaluableOutlinerItemModel::CreateOutlinerViewForColumn(InParams, InColumnName)
614 Объявляет — FBuildColumnWidgetParams Params(SharedThis(this), InParams);
615 Возвращает TrackEditor->BuildOutlinerColumnWidget(Params, InColumnName)
```

<a id="sym-1090228"></a>

## UE::Sequencer::FTrackModel::IsResizable

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 618 · function

```
bool UE::Sequencer::FTrackModel::IsResizable() const
```

AST · строки 618–622

```
620 Объявляет — UMovieSceneTrack* Track = GetTrack();
621 Возвращает Track && TrackEditor && TrackEditor->IsResizable(Track)
```

<a id="sym-1090229"></a>

## UE::Sequencer::FTrackModel::Resize

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 624 · function

```
void UE::Sequencer::FTrackModel::Resize(float NewSize)
```

AST · строки 624–632

```
626 Объявляет — UMovieSceneTrack* Track = GetTrack();
628 Если (Track && TrackEditor && TrackEditor->IsResizable(Track))
630   Вызывает TrackEditor->Resize(NewSize, Track)
```

<a id="sym-1090230"></a>

## UE::Sequencer::FTrackModel::GetLockState

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 634 · function

```
ELockableLockState UE::Sequencer::FTrackModel::GetLockState() const
```

AST · строки 634–655

```
636 Объявляет — int32 NumSections = 0;
637 Объявляет — int32 NumLockedSections = 0;
639 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
641   Операция — ++NumSections
643   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
644   Если (SectionObject && SectionObject->IsLocked())
646     Операция — ++NumLockedSections
650 Если (NumSections == 0 || NumLockedSections == 0)
652   Возвращает ELockableLockState::None
654 Возвращает NumLockedSections == NumSections ? ELockableLockState::Locked : ELockableLockState::PartiallyLocked
```

<a id="sym-1090231"></a>

## UE::Sequencer::FTrackModel::SetIsLocked

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 657 · function

```
void UE::Sequencer::FTrackModel::SetIsLocked(bool bInIsLocked)
```

AST · строки 657–668

```
659 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
661   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
662   Если (SectionObject)
664     Вызывает SectionObject->Modify()
665     Вызывает SectionObject->SetIsLocked(bInIsLocked)
```

<a id="sym-1090232"></a>

## UE::Sequencer::FTrackModel::GetCondition

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 670 · function

```
const UMovieSceneCondition * UE::Sequencer::FTrackModel::GetCondition() const
```

AST · строки 670–678

```
672 Объявляет — UMovieSceneTrack* const Track = GetTrack();
673 Если (IsValid(Track))
675   Возвращает Track->ConditionContainer.Condition
677 Возвращает nullptr
```

<a id="sym-1090233"></a>

## UE::Sequencer::FTrackModel::GetConditionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 680 · function

```
EConditionableConditionState UE::Sequencer::FTrackModel::GetConditionState() const
```

AST · строки 680–737

```
682 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
683 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
684 Если (Sequencer)
686   Объявляет — FGuid BindingID;
688   Если (TSharedPtr<IObjectBindingExtension> ParentBinding = FindAncestorOfType<IObjectBindingExtension>())
690     Записывает в BindingID значение ParentBinding->GetObjectGuid()
692   Объявляет — UMovieSceneTrack* const Track = GetTrack();
693   Если (IsValid(Track))
695     Если (Track->ConditionContainer.Condition)
697       Если (Track->ConditionContainer.Condition->bEditorForceTrue)
699         Возвращает EConditionableConditionState::HasConditionEditorForceTrue
702       Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), Track->ConditionContainer.Condition, Track, Sequencer->GetSharedPlaybackState()))
704         Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
706       Иначе
708         Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
713     Если (Track->SupportsMultipleRows() && Track->GetMaxRowIndex() == 0)
715       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(0))
717         Если (TrackRowMetadata->ConditionContainer.Condition)
719           Если (TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue)
721             Возвращает EConditionableConditionState::HasConditionEditorForceTrue
723           Иначе
723             Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), TrackRowMetadata->ConditionContainer.Condition, Track, Sequencer->GetSharedPlaybackState()))
725               Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
727             Иначе
729               Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
736 Возвращает EConditionableConditionState::None
```

<a id="sym-1090234"></a>

## UE::Sequencer::FTrackModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 739 · function

```
void UE::Sequencer::FTrackModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

AST · строки 739–751

```
741 Объявляет — UMovieSceneTrack* const Track = GetTrack();
742 Если (IsValid(Track))
744   Если (Track->ConditionContainer.Condition)
746     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "ConditionEditorForceTrue", "Set Condition Editor Force True"));
747     Вызывает Track->ConditionContainer.Condition->Modify()
748     Записывает в Track->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
```

<a id="sym-1090235"></a>

## UE::Sequencer::FTrackModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 753 · function

```
bool UE::Sequencer::FTrackModel::CanDrag() const
```

AST · строки 753–758

```
756 Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = FindAncestorOfType<IObjectBindingExtension>();
757 Возвращает ObjectBindingExtension == nullptr
```

<a id="sym-1090236"></a>

## UE::Sequencer::FTrackModel::CanAcceptDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 760 · function

```
TOptional<EItemDropZone> UE::Sequencer::FTrackModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 760–779

```
763 Объявляет — TSharedPtr<FTrackRowReorderDragDropOp> TrackRowReorderOp = DragDropEvent.GetOperationAs<FTrackRowReorderDragDropOp>();
764 Если (TrackRowReorderOp.IsValid())
767   Объявляет — TSharedPtr<FTrackModel> DraggedParent = TrackRowReorderOp->GetCommonParentTrack();
768   Если (DraggedParent.Get() == this)
771     Если (InItemDropZone == EItemDropZone::AboveItem || InItemDropZone == EItemDropZone::BelowItem)
773       Возвращает InItemDropZone
778 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1090237"></a>

## UE::Sequencer::FTrackModel::PerformDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 781 · function

```
void UE::Sequencer::FTrackModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 781–807

```
783 Объявляет — TSharedPtr<FTrackRowReorderDragDropOp> TrackRowReorderOp = DragDropEvent.GetOperationAs<FTrackRowReorderDragDropOp>();
784 Если (TrackRowReorderOp.IsValid())
787   Объявляет — TSharedPtr<FTrackModel> DraggedParent = TrackRowReorderOp->GetCommonParentTrack();
788   Если (DraggedParent.Get() == this && TargetModel)
791     Объявляет — TViewModelPtr<ITrackRowExtension> TargetTrackRowItem = TargetModel.ImplicitCast();
792     Если (TargetTrackRowItem)
794       Объявляет — int32 TargetRowIndex = TargetTrackRowItem->GetRowIndex();
797       Если (InItemDropZone == EItemDropZone::BelowItem)
799         Операция — TargetRowIndex++
802       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackNode", "ReorderTrackRows", "Reorder Track Rows"));
803       Вызывает TrackRowReorderOp->ExecuteReorder(TargetRowIndex)
```

<a id="sym-1090238"></a>

## UE::Sequencer::FTrackModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 809 · function

```
void UE::Sequencer::FTrackModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 809–854

```
811 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
812 Если (!EditorViewModel.IsValid())
814   Завершает вызов без значения
817 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
818 Если (!Sequencer.IsValid())
820   Завершает вызов без значения
823 Объявляет — UMovieSceneTrack* const Track = GetTrack();
824 Если (!IsValid(Track))
826   Завершает вызов без значения
829 Если (TrackEditor)
831   Вызывает TrackEditor->BuildTrackContextMenu(MenuBuilder, Track)
834 Объявляет — TArray<TWeakObjectPtr<>> WeakTracks;
835 Вызывает WeakTracks.Add(Track)
836 Вызывает SequencerHelpers::BuildEditTrackMenu(Sequencer, WeakTracks, MenuBuilder, true)
838 Если (Track->GetSupportedBlendTypes().Num() > 0)
840   Вызывает SequencerHelpers::BuildNewSectionMenu(Sequencer, 1, GetTrack(), MenuBuilder)
843 Вызывает SequencerHelpers::BuildBlendingMenu(Sequencer, Track, MenuBuilder)
845 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
846 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, true)
848 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
850   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
853 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-1090239"></a>

## UE::Sequencer::FTrackModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 856 · function

```
void UE::Sequencer::FTrackModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 856–902

```
858 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
859 Если (!EditorViewModel.IsValid())
861   Завершает вызов без значения
864 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
865 Если (!Sequencer.IsValid())
867   Завершает вызов без значения
870 Объявляет — UMovieSceneTrack* const Track = GetTrack();
871 Если (!IsValid(Track))
873   Завершает вызов без значения
876 Если (TrackEditor)
878   Вызывает TrackEditor->BuildTrackSidebarMenu(MenuBuilder, Track)
881 Объявляет — TArray<TWeakObjectPtr<>> WeakTracks;
882 Вызывает WeakTracks.Add(Track)
883 Вызывает SequencerHelpers::BuildEditTrackMenu(Sequencer, WeakTracks, MenuBuilder, false)
886 Если (Track->GetSupportedBlendTypes().Num() > 0)
888   Вызывает SequencerHelpers::BuildNewSectionMenu(Sequencer, 1, GetTrack(), MenuBuilder)
891 Вызывает SequencerHelpers::BuildBlendingMenu(Sequencer, Track, MenuBuilder)
893 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
894 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, false)
896 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
898   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
901 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-1090240"></a>

## UE::Sequencer::FTrackModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 904 · function

```
bool UE::Sequencer::FTrackModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 904–907

```
906 Возвращает true
```

<a id="sym-1090241"></a>

## UE::Sequencer::FTrackModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 909 · function

```
void UE::Sequencer::FTrackModel::Delete()
```

AST · строки 909–948

```
911 Объявляет — UMovieSceneTrack* Track = GetTrack();
912 Если (!Track)
914   Завершает вызов без значения
918 Если (TViewModelPtr<FFolderModel> ParentFolder = CastParent<FFolderModel>())
920   Вызывает ParentFolder->GetFolder()->Modify()
921   Вызывает ParentFolder->GetFolder()->RemoveChildTrack(Track)
924 Объявляет — TSharedPtr<FSequenceModel> OwnerModel = FindAncestorOfType<FSequenceModel>();
925 Объявляет — TSharedPtr<IObjectBindingExtension> ParentObjectBinding = FindAncestorOfType<IObjectBindingExtension>();
927 Вызывает check(OwnerModel)
929 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
931 Вызывает MovieScene->Modify()
932 Если (ParentObjectBinding)
934   Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ParentObjectBinding->GetObjectGuid());
935   Если (Binding)
937     Вызывает Binding->RemoveTrack(*Track, MovieScene)
940 Иначе
940   Если (MovieScene->GetCameraCutTrack() == Track)
942     Вызывает MovieScene->RemoveCameraCutTrack()
944   Иначе
946     Вызывает MovieScene->RemoveTrack(*Track)
```

<a id="sym-1090242"></a>

## UE::Sequencer::FTrackModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 950 · function

```
bool UE::Sequencer::FTrackModel::IsMuted() const
```

AST · строки 950–964

```
952 Объявляет — UMovieSceneTrack* Track = GetTrack();
953 Если (!Track)
955   Возвращает false
958 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Track->FindDecoration<UMovieSceneMuteSoloDecoration>())
960   Возвращает MuteSoloDecoration->IsMuted()
963 Возвращает false
```

<a id="sym-1090243"></a>

## UE::Sequencer::FTrackModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 966 · function

```
void UE::Sequencer::FTrackModel::SetIsMuted(bool bIsMuted)
```

AST · строки 966–981

```
968 Объявляет — UMovieSceneTrack* Track = GetTrack();
969 Если (!Track)
971   Завершает вызов без значения
974 Объявляет — const bool bAlwaysMarkDirty = false;
975 Вызывает Track->Modify(bAlwaysMarkDirty)
977 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Track->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
979   Вызывает MuteSoloDecoration->SetMuted(bIsMuted)
```

<a id="sym-1090244"></a>

## UE::Sequencer::FTrackModel::IsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 983 · function

```
bool UE::Sequencer::FTrackModel::IsSolo() const
```

AST · строки 983–997

```
985 Объявляет — UMovieSceneTrack* Track = GetTrack();
986 Если (!Track)
988   Возвращает false
991 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Track->FindDecoration<UMovieSceneMuteSoloDecoration>())
993   Возвращает MuteSoloDecoration->IsSoloed()
996 Возвращает false
```

<a id="sym-1090245"></a>

## UE::Sequencer::FTrackModel::SetIsSoloed

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 999 · function

```
void UE::Sequencer::FTrackModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 999–1014

```
1001 Объявляет — UMovieSceneTrack* Track = GetTrack();
1002 Если (!Track)
1004   Завершает вызов без значения
1007 Объявляет — const bool bAlwaysMarkDirty = false;
1008 Вызывает Track->Modify(bAlwaysMarkDirty)
1010 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Track->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
1012   Вызывает MuteSoloDecoration->SetSoloed(bIsSoloed)
```

<a id="sym-1090246"></a>

## UE::Sequencer::FTrackModel::FindBoundObjects

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1016 · function

```
bool UE::Sequencer::FTrackModel::FindBoundObjects(TArray<UObject * > & OutBoundObjects) const
```

AST · строки 1016–1041

```
1018 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
1019 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
1020 Если (!Sequencer)
1022   Возвращает false
1025 Объявляет — TSharedPtr<IObjectBindingExtension> ParentBinding = FindAncestorOfType<IObjectBindingExtension>();
1026 Если (!ParentBinding)
1028   Возвращает false
1031 Объявляет — TArrayView<TWeakObjectPtr<>> FoundBoundObjects = Sequencer->FindBoundObjects(ParentBinding->GetObjectGuid(), Sequencer->GetFocusedTemplateID());
1032 Вызывает OutBoundObjects.Reserve(OutBoundObjects.Num() + FoundBoundObjects.Num())
1033 Перебор — for (TWeakObjectPtr<> WeakObject : FoundBoundObjects)
1035   Если (UObject* Object = WeakObject.Get())
1037     Вызывает OutBoundObjects.Add(Object)
1040 Возвращает true
```

<a id="sym-1090247"></a>

## UE::Sequencer::FTrackModel::GetMaxRowIndexForSectionDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1043 · function

```
int32 UE::Sequencer::FTrackModel::GetMaxRowIndexForSectionDrag(const TSet<UMovieSceneSection * > & ExcludeSections) const
```

AST · строки 1043–1060

```
1045 Объявляет — int32 MaxRow = INDEX_NONE;
1046 Объявляет — UMovieSceneTrack* Track = GetTrack();
1047 Если (!Track)
1049   Возвращает MaxRow
1052 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
1054   Если (!ExcludeSections.Contains(Section))
1056     Записывает в MaxRow значение FMath::Max(MaxRow, Section->GetRowIndex() + 1)
1059 Возвращает MaxRow
```

<a id="sym-1090248"></a>

## UE::Sequencer::FTrackModel::ShiftRowsDownFromIndex

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1062 · function

```
void UE::Sequencer::FTrackModel::ShiftRowsDownFromIndex(int32 StartIndex,const TSet<UMovieSceneSection * > & ExcludeSections)
```

AST · строки 1062–1081

```
1064 Объявляет — UMovieSceneTrack* Track = GetTrack();
1065 Если (!Track)
1067   Завершает вызов без значения
1070 Вызывает Track->Modify()
1072 Объявляет — const TArray<UMovieSceneSection*>& AllSections = Track->GetAllSections();
1073 Перебор — for (UMovieSceneSection* Section : AllSections)
1075   Если (!ExcludeSections.Contains(Section) && Section->GetRowIndex() >= StartIndex)
1077     Вызывает Section->Modify()
1078     Вызывает Section->SetRowIndex(Section->GetRowIndex() + 1)
```

<a id="sym-1090249"></a>

## UE::Sequencer::FTrackModel::OnSectionVerticalDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1083 · function

```
bool UE::Sequencer::FTrackModel::OnSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

AST · строки 1083–1328

```
1085 Если (!Context.Section || !Context.DraggedSections)
1087   Возвращает false
1090 Объявляет — UMovieSceneTrack* Track = GetTrack();
1091 Если (!Track)
1093   Возвращает false
1097 Если (Context.bSectionsAreOnDifferentRows)
1099   Возвращает false
1102 Объявляет — int32 CurrentRowIndex = Context.Section->GetRowIndex();
1103 Объявляет — int32 TargetRowIndex = CurrentRowIndex;
1104 Объявляет — int32 MaxRowIndex = GetMaxRowIndexForSectionDrag(*Context.DraggedSections);
1108 Объявляет — bool bHasTrackRowChildren = false;
1109 Перебор — for (TSharedPtr<FViewModel> ChildNode : GetChildren())
1111   Если (ChildNode->CastThis<FTrackRowModel>())
1113     Записывает в bHasTrackRowChildren значение true
1114     Выходит из ближайшего цикла или switch — break;
1118 Если (bHasTrackRowChildren)
1125   Объявляет — TSharedPtr<FTrackRowModel> CurrentSectionRow;
1126   Перебор — for (TSharedPtr<FViewModel> ChildNode : GetChildren())
1128     Если (TSharedPtr<FTrackRowModel> TrackRow = ChildNode->CastThisShared<FTrackRowModel>())
1131       Перебор — for (TSharedPtr<FSectionModel> SectionNode : TrackRow->GetTrackAreaModelListAs<FSectionModel>())
1133         Если (SectionNode->GetSection() == Context.Section)
1135           Записывает в CurrentSectionRow значение TrackRow
1136           Выходит из ближайшего цикла или switch — break;
1139       Если (CurrentSectionRow)
1141         Выходит из ближайшего цикла или switch — break;
1146   Объявляет — int32 ChildIndex = 0;
1147   Перебор — for (TSharedPtr<FViewModel> ChildNode : GetChildren())
1149     Объявляет — FVirtualGeometry ChildVirtualGeometry;
1150     Если (IGeometryExtension* ChildGeometryExtension = ChildNode->CastThis<IGeometryExtension>())
1152       Записывает в ChildVirtualGeometry значение ChildGeometryExtension->GetVirtualGeometry()
1155     Объявляет — float VirtualSectionTop = ChildVirtualGeometry.Top;
1156     Объявляет — float VirtualSectionBottom = ChildVirtualGeometry.NestedBottom;
1158     Если (ChildIndex == 0 && (Context.VirtualMousePos.Y <= VirtualSectionTop || Context.LocalMousePos.Y <= 0))
1161       Записывает в TargetRowIndex значение 0
1165       Если (CurrentSectionRow)
1167         Перебор — for (TSharedPtr<FSectionModel> SectionNode : CurrentSectionRow->GetTrackAreaModelListAs<FSectionModel>())
1169           Если (!Context.DraggedSections->Contains(SectionNode->GetSection()))
1171             Записывает в TargetRowIndex значение -1
1172             Выходит из ближайшего цикла или switch — break;
1176       Выходит из ближайшего цикла или switch — break;
1178     Иначе
1178       Если (Context.VirtualMousePos.Y < VirtualSectionBottom)
1180         Записывает в TargetRowIndex значение ChildIndex
1181         Выходит из ближайшего цикла или switch — break;
1183       Иначе
1185         Записывает в TargetRowIndex значение ChildIndex + 1
1188     Операция — ++ChildIndex
1191 Иначе
1194   Объявляет — const int32 NumRows = FMath::Max(CurrentRowIndex + 1, MaxRowIndex);
1195   Объявляет — const FVirtualGeometry TrackVirtualGeometry = GetVirtualGeometry();
1196   Объявляет — const float VirtualSectionHeight = TrackVirtualGeometry.NestedBottom - TrackVirtualGeometry.Top;
1197   Объявляет — const float VirtualRowHeight = VirtualSectionHeight / NumRows;
1199   Объявляет — const int32 NewIndex = FMath::FloorToInt((Context.VirtualMousePos.Y - TrackVirtualGeometry.Top) / VirtualRowHeight);
1200   Записывает в TargetRowIndex значение FMath::Clamp(NewIndex, 0, MaxRowIndex)
1203   Если (Context.VirtualMousePos.Y <= TrackVirtualGeometry.Top || Context.LocalMousePos.Y <= 0)
1205     Записывает в TargetRowIndex значение -1
1210 Если (TargetRowIndex == CurrentRowIndex)
1212   Возвращает false
1216 Объявляет — int32 TargetRowDelta = TargetRowIndex - CurrentRowIndex;
1217 Если (TargetRowDelta != 0 && Context.PrevMousePosY.IsSet())
1219   Объявляет — float MouseDeltaY = Context.LocalMousePos.Y - Context.PrevMousePosY.GetValue();
1221   Если ((TargetRowDelta < 0 && MouseDeltaY > 1.0f) || (TargetRowDelta > 0 && MouseDeltaY < 1.0f))
1226     Возвращает false
1231 Объявляет — TArray<UMovieSceneSection*> NonDraggedSections;
1232 Перебор — for (UMovieSceneSection* TrackSection : Track->GetAllSections())
1234   Если (!Context.DraggedSections->Contains(TrackSection))
1236     Вызывает NonDraggedSections.Add(TrackSection)
1242 Если (!Context.Section->GetBlendType().IsValid() && Context.Section->OverlapsWithSections(NonDraggedSections, TargetRowDelta, 0))
1246   Возвращает false
1249 Объявляет — bool bRowIndexChanged = false;
1252 Если (TargetRowIndex == -1)
1255   Объявляет — bool bSectionsBeingMovedAreAtTop = true;
1256   Перебор — for (const FInitialRowIndex& InitialRowIndex : *Context.InitialSectionRowIndices)
1258     Если (!Context.DraggedSections->Contains(InitialRowIndex.Section))
1260       Если (Context.LowestDraggedRow.IsSet() && InitialRowIndex.RowIndex <= Context.LowestDraggedRow.GetValue())
1262         Записывает в bSectionsBeingMovedAreAtTop значение false
1263         Выходит из ближайшего цикла или switch — break;
1268   Если (!bSectionsBeingMovedAreAtTop)
1270     Перебор — for (const FInitialRowIndex& InitialRowIndex : *Context.InitialSectionRowIndices)
1272       Если (!Context.DraggedSections->Contains(InitialRowIndex.Section))
1274         Вызывает InitialRowIndex.Section->Modify()
1275         Вызывает InitialRowIndex.Section->SetRowIndex(InitialRowIndex.RowIndex + 1)
1276         Записывает в bRowIndexChanged значение true
1281 Иначе
1285   Объявляет — bool bSectionsBeingMovedAreAtBottom = true;
1286   Перебор — for (const FInitialRowIndex& InitialRowIndex : *Context.InitialSectionRowIndices)
1288     Если (!Context.DraggedSections->Contains(InitialRowIndex.Section))
1290       Если (Context.HighestDraggedRow.IsSet() && InitialRowIndex.RowIndex >= Context.HighestDraggedRow.GetValue())
1292         Записывает в bSectionsBeingMovedAreAtBottom значение false
1293         Выходит из ближайшего цикла или switch — break;
1298   Если (!bSectionsBeingMovedAreAtBottom || TargetRowIndex < CurrentRowIndex)
1300     Вызывает Context.Section->Modify()
1301     Вызывает Context.Section->SetRowIndex(TargetRowIndex)
1302     Записывает в bRowIndexChanged значение true
1308 Если (bHasTrackRowChildren)
1310   Если (TargetRowIndex > 0)
1313     Если (!IsExpanded() && !bAutoExpandedDuringDrag)
1315       Вызывает SetExpansion(true)
1316       Записывает в bAutoExpandedDuringDrag значение true
1319   Иначе
1319     Если (bAutoExpandedDuringDrag)
1322       Вызывает SetExpansion(false)
1323       Записывает в bAutoExpandedDuringDrag значение false
1327 Возвращает bRowIndexChanged
```

<a id="sym-1090250"></a>

## UE::Sequencer::FTrackModel::OnBeginSectionVerticalDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1330 · function

```
void UE::Sequencer::FTrackModel::OnBeginSectionVerticalDrag()
```

Выполняет присваивание bAutoExpandedDuringDrag из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1330–1334

```
1333 Записывает в bAutoExpandedDuringDrag значение false
```

<a id="sym-1090251"></a>

## UE::Sequencer::FTrackModel::OnEndSectionVerticalDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModel.cpp, строка 1336 · function

```
void UE::Sequencer::FTrackModel::OnEndSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

AST · строки 1336–1344

```
1339 Если (bAutoExpandedDuringDrag)
1341   Вызывает SetExpansion(false)
1342   Записывает в bAutoExpandedDuringDrag значение false
```

<a id="sym-1090252"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FListData::FListData

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 30 · function

```
UE::Sequencer::FHierarchicalModelListRefresher::FListData::FListData(TSharedPtr<FViewModel> InParent,const FViewModelChildren & InExistingChildren)
```

Границы Ctags · строки 30–34

```
33 Пустое тело функции.
```

<a id="sym-1090253"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 36 · function

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1090254"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 40 · function

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher(TSharedPtr<FViewModel> InRoot,FViewModelChildren InExistingChildren)
```

AST · строки 40–47

```
44 Вызывает ConditionalRecycleChildren(InRoot, InExistingChildren)
46 Вызывает ListData.Add(FListData(InRoot, InExistingChildren))
```

<a id="sym-1090255"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::ConditionalRecycleChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 49 · function

```
void UE::Sequencer::FHierarchicalModelListRefresher::ConditionalRecycleChildren(const TSharedPtr<FViewModel> & InModel,FViewModelChildren InExistingChildren)
```

AST · строки 49–67

```
51 Объявляет — TOptional<FViewModelChildren> RecycledChildren = InModel->FindChildList(EViewModelListType::Recycled);
52 Если (!RecycledChildren)
54   Если (RecycledLists.Num() == 0 || RecycledLists.Last().GetSlack() == 0)
56     Вызывает RecycledLists.Emplace()
57     Вызывает RecycledLists.Last().Reserve(16)
60   Вызывает RecycledLists.Last().Emplace(InModel, EViewModelListType::Recycled)
62   Записывает в RecycledChildren значение InModel->GetChildList(EViewModelListType::Recycled)
64   Вызывает check(RecycledChildren.IsSet())
65   Вызывает InExistingChildren.MoveChildrenTo<IRecyclableExtension>(RecycledChildren.GetValue(), IRecyclableExtension::CallOnRecycle)
```

<a id="sym-1090256"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::IsValid

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 69 · function

```
bool UE::Sequencer::FHierarchicalModelListRefresher::IsValid() const
```

AST · строки 69–72

```
71 Возвращает ListData.Num() > 0
```

<a id="sym-1090257"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Reset

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 74 · function

```
void UE::Sequencer::FHierarchicalModelListRefresher::Reset()
```

AST · строки 74–81

```
76 Вызывает check(ListData.Num() >= 1)
77 Вызывает ListData.RemoveAt(1, ListData.Num() - 1, EAllowShrinking::No)
79 Объявляет — FListData& Last = ListData.Last();
80 Записывает в Last.AttachTail значение nullptr
```

<a id="sym-1090258"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Link

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 83 · function

```
void UE::Sequencer::FHierarchicalModelListRefresher::Link(TSharedPtr<FViewModel> Item)
```

AST · строки 83–93

```
85 Объявляет — FListData& Last = ListData.Last();
87 Если (Item != Last.AttachTail)
90   Вызывает Last.Children.InsertChild(Item, Last.AttachTail)
91   Записывает в Last.AttachTail значение Item
```

<a id="sym-1090259"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::RecurseInto

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 95 · function

```
void UE::Sequencer::FHierarchicalModelListRefresher::RecurseInto(TSharedPtr<FViewModel> Item,FViewModelChildren InExistingChildren)
```

AST · строки 95–107

```
104 Вызывает ConditionalRecycleChildren(Item, InExistingChildren)
106 Вызывает ListData.Add(FListData(Item, InExistingChildren))
```

<a id="sym-1090260"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentParent

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 109 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentParent() const
```

AST · строки 109–116

```
111 Если (ensure(ListData.Num() >= 1))
113   Возвращает ListData.Last().Parent
115 Возвращает nullptr
```

<a id="sym-1090261"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentType

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 118 · function

```
EViewModelListType UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentType() const
```

AST · строки 118–125

```
120 Если (ensure(ListData.Num() >= 1))
122   Возвращает ListData.Last().Children.GetType()
124 Возвращает EViewModelListType::Invalid
```

<a id="sym-1090262"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Pop

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 127 · function

```
void UE::Sequencer::FHierarchicalModelListRefresher::Pop()
```

AST · строки 127–133

```
129 Если (ensure(ListData.Num() > 1))
131   Вызывает ListData.Pop()
```

<a id="sym-1090263"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::FTrackModelLayoutBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 135 · function

```
UE::Sequencer::FTrackModelLayoutBuilder::FTrackModelLayoutBuilder(TSharedPtr<FViewModel> InSharedTreeRoot)
```

AST · строки 135–140

```
136 Инициализирует — : Root(InSharedTreeRoot) , OutlinerList(InSharedTreeRoot, InSharedTreeRoot->GetChildList(EViewModelListType::Outliner)) , Section(nullptr)
139 Пустое тело функции.
```

<a id="sym-1090264"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::~FTrackModelLayoutBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 142 · function

```
UE::Sequencer::FTrackModelLayoutBuilder::~FTrackModelLayoutBuilder()
```

AST · строки 142–153

```
145 Перебор — for (TSharedPtr<ICompoundOutlinerExtension> CompoundItem : Root->GetDescendantsOfType<ICompoundOutlinerExtension>())
147   Вызывает CompoundItem->RecomputeSizing()
149 Перебор — for (TSharedPtr<FChannelGroupOutlinerModel> OutlinerChannelGroup : Root->GetDescendantsOfType<FChannelGroupOutlinerModel>())
151   Вызывает OutlinerChannelGroup->OnUpdated()
```

<a id="sym-1090265"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::RefreshLayout

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 155 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::RefreshLayout(TSharedPtr<FSectionModel> InSection)
```

AST · строки 155–180

```
157 Вызывает InSection->SetLinkedOutlinerItem(CastViewModelChecked<IOutlinerExtension>(Root))
158 Если (UMovieSceneSection* SectionObject = InSection->GetSection())
160   Вызывает InSection->SetLayoutChannelProxy(SectionObject->GetChannelProxy().AsWeak())
161   Вызывает InSection->SetLayoutRowIndex(SectionObject->GetRowIndex())
163 Иначе
165   Вызывает InSection->SetLayoutChannelProxy(nullptr)
166   Вызывает InSection->SetLayoutRowIndex(-1)
170 Вызывает OutlinerList.Reset()
173 Записывает в TrackAreaList значение FHierarchicalModelListRefresher(InSection, InSection->GetChildList(FTrackModel::GetTopLevelChannelType()))
174 Записывает в Section значение InSection
176 Вызывает Section->GetSectionInterface()->GenerateSectionLayout(*this)
178 Записывает в Section значение nullptr
179 Записывает в TrackAreaList значение FHierarchicalModelListRefresher()
```

<a id="sym-1090266"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::PushCategory

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 182 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::PushCategory(FName CategoryName,const FText & DisplayLabel,FGetMovieSceneTooltipText GetGroupTooltipTextDelegate,TFunction<TSharedPtr<FCategoryModel> (FName,const FText &)> OptionalFactory)
```

AST · строки 182–224

```
184 Вызывает check(TrackAreaList.IsValid() && Section)
186 Объявляет — auto CategoryNamePredicate = [CategoryName](const auto& InModel){ return InModel.GetCategoryName() == CategoryName; };
194 Объявляет — TSharedPtr<FCategoryGroupModel> OutlinerModel = OutlinerList.FindItem<FCategoryGroupModel>(CategoryNamePredicate);
195 Если (!OutlinerModel)
197   Записывает в OutlinerModel значение MakeShared<FCategoryGroupModel>(CategoryName, DisplayLabel, GetGroupTooltipTextDelegate)
200 Вызывает OutlinerList.Link(OutlinerModel)
201 Вызывает OutlinerList.RecurseInto(OutlinerModel, OutlinerModel->GetChildList(EViewModelListType::Outliner))
205 Объявляет — TSharedPtr<FCategoryModel> TrackAreaModel = TrackAreaList.FindItem<FCategoryModel>(CategoryNamePredicate);
206 Если (!TrackAreaModel)
208   Если (OptionalFactory)
210     Записывает в TrackAreaModel значение OptionalFactory(CategoryName, DisplayLabel)
213   Если (!TrackAreaModel)
215     Записывает в TrackAreaModel значение MakeShared<FCategoryModel>(CategoryName)
219 Вызывает OutlinerModel->AddCategory(TrackAreaModel)
220 Вызывает TrackAreaModel->SetLinkedOutlinerItem(OutlinerModel)
222 Вызывает TrackAreaList.Link(TrackAreaModel)
223 Вызывает TrackAreaList.RecurseInto(TrackAreaModel, TrackAreaModel->GetChildList(EViewModelListType::Generic))
```

<a id="sym-1090267"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::PushCategory::__anon7f78fe9e0102

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 186 · function

```
UE::Sequencer::FTrackModelLayoutBuilder::PushCategory::__anon7f78fe9e0102(const auto& InModel)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [CategoryName]
186 Возвращает InModel.GetCategoryName() == CategoryName
```

<a id="sym-1090268"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::PopCategory

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 226 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::PopCategory()
```

AST · строки 226–232

```
228 Вызывает check(TrackAreaList.IsValid() && Section)
230 Вызывает TrackAreaList.Pop()
231 Вызывает OutlinerList.Pop()
```

<a id="sym-1090269"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::SetTopLevelChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 234 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::SetTopLevelChannel(const FMovieSceneChannelHandle & Channel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

AST · строки 234–248

```
236 Вызывает ensureAlwaysMsgf( OutlinerList.GetCurrentParent() == Root, TEXT("Attempting to assign a top level channel when a category node is active. Top level key nodes will always be added to the outermost track node."))
240 Объявляет — FViewModelChildren TopLevelGroup = Root->GetChildList(FTrackModel::GetTopLevelChannelGroupType());
242 Объявляет — TSharedPtr<FViewModel> CurrentModel = OutlinerList.GetCurrentParent();
243 Вызывает OutlinerList.RecurseInto(CurrentModel, TopLevelGroup)
245 Вызывает AddChannel(Channel, true, OptionalFactory)
247 Вызывает OutlinerList.Pop()
```

<a id="sym-1090270"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::AddChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 250 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::AddChannel(const FMovieSceneChannelHandle & Channel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

AST · строки 250–262

```
252 Вызывает check(TrackAreaList.IsValid() && Section)
255 Если (TrackAreaList.GetCurrentType() == FTrackModel::GetTopLevelChannelType())
257   Объявляет — TSharedPtr<FViewModel> CurrentModel = TrackAreaList.GetCurrentParent();
258   Вызывает TrackAreaList.RecurseInto(CurrentModel, CurrentModel->GetChildList(EViewModelListType::Generic))
261 Вызывает AddChannel(Channel, false, OptionalFactory)
```

<a id="sym-1090271"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::AddChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 264 · function

```
void UE::Sequencer::FTrackModelLayoutBuilder::AddChannel(const FMovieSceneChannelHandle & Channel,bool bIsTopLevel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

AST · строки 264–347

```
266 Вызывает check(TrackAreaList.IsValid() && Section)
270 Объявляет — const FMovieSceneChannelMetaData* MetaData = Channel.GetMetaData();
271 Если (!ensureAlwaysMsgf(MetaData, TEXT("Attempting to add an expired channel handle to the node tree")))
273   Завершает вызов без значения
276 Объявляет — FName ChannelName = MetaData->Name;
278 Объявляет — auto ChannelNamePredicate = [ChannelName](const auto& InModel){ return InModel.GetChannelName() == ChannelName; };
286 Объявляет — TViewModelPtr<FChannelGroupModel> OutlinerModel;
287 Если (bIsTopLevel)
289   Записывает в OutlinerModel значение OutlinerList.FindItem<FChannelGroupModel>(ChannelNamePredicate)
291 Иначе
293   Записывает в OutlinerModel значение OutlinerList.FindItem<FChannelGroupOutlinerModel>(ChannelNamePredicate)
296 Если (!OutlinerModel)
298   Если (bIsTopLevel)
300     Записывает в OutlinerModel значение MakeShared<FChannelGroupModel>(ChannelName, MetaData->DisplayText, MetaData->GetTooltipTextDelegate)
302   Иначе
304     Записывает в OutlinerModel значение MakeShared<FChannelGroupOutlinerModel>(ChannelName, MetaData->DisplayText, MetaData->GetTooltipTextDelegate)
308 Вызывает OutlinerList.Link(OutlinerModel)
316 Объявляет — TSharedPtr<FChannelModel> TrackAreaModel = TrackAreaList.FindExistingItem<FChannelModel>(ChannelNamePredicate);
317 Если (ensureAlwaysMsgf(TrackAreaModel == nullptr, TEXT("Channel with identifier '%s' has already been added to the list for this section which is not allowed. Please give each channel a unique identifier."), *ChannelName.ToString()))
320   Записывает в TrackAreaModel значение TrackAreaList.FindRecycledItem<FChannelModel>(ChannelNamePredicate)
321   Если (!TrackAreaModel)
323     Если (OptionalFactory)
325       Записывает в TrackAreaModel значение OptionalFactory(ChannelName, *Section, Channel)
328     Если (!TrackAreaModel)
330       Записывает в TrackAreaModel значение MakeShared<FChannelModel>(ChannelName, Section->GetSectionInterface(), Channel)
334   Вызывает OutlinerModel->AddChannel(TrackAreaModel)
335   Если (bIsTopLevel)
337     Вызывает TrackAreaModel->SetLinkedOutlinerItem(OutlinerModel->GetParent().ImplicitCastChecked())
339   Иначе
341     Вызывает TrackAreaModel->SetLinkedOutlinerItem(OutlinerModel.ImplicitCastChecked())
343   Вызывает TrackAreaModel->Initialize(Section->GetSectionInterface(), Channel)
345   Вызывает TrackAreaList.Link(TrackAreaModel)
```

<a id="sym-1090272"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::AddChannel::__anon7f78fe9e0202

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackModelLayoutBuilder.cpp, строка 278 · function

```
UE::Sequencer::FTrackModelLayoutBuilder::AddChannel::__anon7f78fe9e0202(const auto& InModel)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [ChannelName]
278 Возвращает InModel.GetChannelName() == ChannelName
```

<a id="sym-1090273"></a>

## UE::Sequencer::FTrackRowModel::FTrackRowModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 42 · function

```
UE::Sequencer::FTrackRowModel::FTrackRowModel(UMovieSceneTrack * Track,int32 InRowIndex)
```

AST · строки 42–54

```
43 Инициализирует — : SectionList(EViewModelListType::TrackArea) , TopLevelChannelList(FTrackModel::GetTopLevelChannelGroupType()) , WeakTrack(Track) , RowIndex(InRowIndex)
48 Вызывает RegisterChildList(&SectionList)
49 Вызывает RegisterChildList(&TopLevelChannelList)
51 Объявляет — FName Identifier = Track->GetFName();
52 Вызывает Identifier.SetNumber(InRowIndex)
53 Вызывает SetIdentifier(Identifier)
```

<a id="sym-1090274"></a>

## UE::Sequencer::FTrackRowModel::~FTrackRowModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 56 · function

```
UE::Sequencer::FTrackRowModel::~FTrackRowModel()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1090275"></a>

## UE::Sequencer::FTrackRowModel::Initialize

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 60 · function

```
void UE::Sequencer::FTrackRowModel::Initialize()
```

AST · строки 60–76

```
62 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
63 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
64 Если (Track && SequenceModel)
66   Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
67   Если (Sequencer)
69     Записывает в TrackEditor значение Sequencer->GetTrackEditor(Track)
70     Если (ensure(TrackEditor))
72       Вызывает SetExpansion(TrackEditor->GetDefaultExpansionState(Track))
```

<a id="sym-1090276"></a>

## UE::Sequencer::FTrackRowModel::GetTopLevelChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 78 · function

```
FViewModelChildren UE::Sequencer::FTrackRowModel::GetTopLevelChannels()
```

Возвращает результат GetChildrenForList с аргументами &TopLevelChannelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetChildrenForList(&TopLevelChannelList)
```

<a id="sym-1090277"></a>

## UE::Sequencer::FTrackRowModel::GetParentTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 83 · function

```
UMovieSceneTrack * UE::Sequencer::FTrackRowModel::GetParentTrack() const
```

Возвращает результат WeakTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает WeakTrack.Get()
```

<a id="sym-1090278"></a>

## UE::Sequencer::FTrackRowModel::GetRowIndex

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 88 · function

```
int32 UE::Sequencer::FTrackRowModel::GetRowIndex() const
```

AST · строки 88–91

```
90 Возвращает RowIndex
```

<a id="sym-1090279"></a>

## UE::Sequencer::FTrackRowModel::GetSectionModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 93 · function

```
FViewModelChildren UE::Sequencer::FTrackRowModel::GetSectionModels()
```

Возвращает результат GetChildrenForList с аргументами &SectionList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает GetChildrenForList(&SectionList)
```

<a id="sym-1090280"></a>

## UE::Sequencer::FTrackRowModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 98 · function

```
FOutlinerSizing UE::Sequencer::FTrackRowModel::GetOutlinerSizing() const
```

AST · строки 98–110

```
100 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
101 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
103 Объявляет — float Height = Density.UniformHeight.Get(SequencerLayoutConstants::SectionAreaDefaultHeight);
104 Если (auto It = SectionList.Iterate<FSectionModel>(); It)
106   Объявляет — TSharedPtr<FSectionModel> Section = *It;
107   Записывает в Height значение Section->GetSectionInterface()->GetSectionHeight(Density)
109 Возвращает FOutlinerSizing(Height)
```

<a id="sym-1090281"></a>

## UE::Sequencer::FTrackRowModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 112 · function

```
FTrackAreaParameters UE::Sequencer::FTrackRowModel::GetTrackAreaParameters() const
```

AST · строки 112–118

```
114 Объявляет — FTrackAreaParameters Params;
115 Записывает в Params.LaneType значение ETrackAreaLaneType::Nested
116 Записывает в Params.TrackLanePadding.Bottom значение 1.f
117 Возвращает Params
```

<a id="sym-1090282"></a>

## UE::Sequencer::FTrackRowModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 120 · function

```
FViewModelVariantIterator UE::Sequencer::FTrackRowModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к SectionList и возвращает результат.

AST · строки 120–123

```
122 Возвращает &SectionList
```

<a id="sym-1090283"></a>

## UE::Sequencer::FTrackRowModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 125 · function

```
FViewModelVariantIterator UE::Sequencer::FTrackRowModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к TopLevelChannelList и возвращает результат.

AST · строки 125–128

```
127 Возвращает &TopLevelChannelList
```

<a id="sym-1090284"></a>

## UE::Sequencer::FTrackRowModel::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 130 · function

```
void UE::Sequencer::FTrackRowModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 130–137

```
132 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast();
133 Если (ChannelGroup)
135   Вызывает ChannelGroup->CreateCurveModels(OutCurveModels)
```

<a id="sym-1090285"></a>

## UE::Sequencer::FTrackRowModel::IsDimmed

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 139 · function

```
bool UE::Sequencer::FTrackRowModel::IsDimmed() const
```

AST · строки 139–186

```
141 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
143 Если (Track)
145   Если (Track->IsRowEvalDisabled(GetRowIndex()))
147     Возвращает true
150   Объявляет — FGuid BindingID;
151   Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
152   Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
154     Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
157   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
159     Записывает в SequenceID значение SequenceModel->GetSequenceID()
161     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
163       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
165         Если (TrackRowMetadata->ConditionContainer.Condition)
167           Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, TrackRowMetadata->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
169             Возвращает true
174       Если (Track->ConditionContainer.Condition)
176         Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, Track->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
178           Возвращает true
185 Возвращает FOutlinerItemModel::IsDimmed()
```

<a id="sym-1090286"></a>

## UE::Sequencer::FTrackRowModel::GetLockState

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 188 · function

```
ELockableLockState UE::Sequencer::FTrackRowModel::GetLockState() const
```

AST · строки 188–209

```
190 Объявляет — int32 NumSections = 0;
191 Объявляет — int32 NumLockedSections = 0;
193 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
195   Операция — ++NumSections
197   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
198   Если (SectionObject && SectionObject->IsLocked())
200     Операция — ++NumLockedSections
204 Если (NumSections == 0 || NumLockedSections == 0)
206   Возвращает ELockableLockState::None
208 Возвращает NumLockedSections == NumSections ? ELockableLockState::Locked : ELockableLockState::PartiallyLocked
```

<a id="sym-1090287"></a>

## UE::Sequencer::FTrackRowModel::SetIsLocked

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 211 · function

```
void UE::Sequencer::FTrackRowModel::SetIsLocked(bool bInIsLocked)
```

AST · строки 211–222

```
213 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
215   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
216   Если (SectionObject)
218     Вызывает SectionObject->Modify()
219     Вызывает SectionObject->SetIsLocked(bInIsLocked)
```

<a id="sym-1090288"></a>

## UE::Sequencer::FTrackRowModel::GetCondition

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 224 · function

```
const UMovieSceneCondition * UE::Sequencer::FTrackRowModel::GetCondition() const
```

AST · строки 224–237

```
226 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
228 Если (Track)
230   Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
232     Возвращает TrackRowMetadata->ConditionContainer.Condition
236 Возвращает nullptr
```

<a id="sym-1090289"></a>

## UE::Sequencer::FTrackRowModel::GetConditionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 240 · function

```
EConditionableConditionState UE::Sequencer::FTrackRowModel::GetConditionState() const
```

AST · строки 240–281

```
242 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
244 Если (Track)
246   Объявляет — FGuid BindingID;
247   Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
248   Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
250     Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
253   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
255     Записывает в SequenceID значение SequenceModel->GetSequenceID()
257     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
259       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
261         Если (TrackRowMetadata->ConditionContainer.Condition)
263           Если (TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue)
265             Возвращает EConditionableConditionState::HasConditionEditorForceTrue
267           Иначе
267             Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequencerModel->GetSequencer()->GetFocusedTemplateID(), TrackRowMetadata->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
269               Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
271             Иначе
273               Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
280 Возвращает EConditionableConditionState::None
```

<a id="sym-1090290"></a>

## UE::Sequencer::FTrackRowModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 283 · function

```
void UE::Sequencer::FTrackRowModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

AST · строки 283–299

```
285 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
287 Если (Track)
289   Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
291     Если (TrackRowMetadata->ConditionContainer.Condition)
293       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackRowNode", "ConditionEditorForceTrue", "Set Condition Editor Force True"));
294       Вызывает TrackRowMetadata->ConditionContainer.Condition->Modify()
295       Записывает в TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
```

<a id="sym-1090291"></a>

## UE::Sequencer::FTrackRowModel::GetLabelFont

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 301 · function

```
FSlateFontInfo UE::Sequencer::FTrackRowModel::GetLabelFont() const
```

AST · строки 301–325

```
303 Объявляет — bool bAllAnimated = false;
304 Объявляет — TViewModelPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannelList.GetHead().ImplicitCast();
305 Если (TopLevelChannel)
307   Перебор — for (const TViewModelPtr<FChannelModel>& ChannelModel : TopLevelChannel->GetDescendantsOfType<FChannelModel>())
309     Объявляет — FMovieSceneChannel* Channel = ChannelModel->GetChannel();
310     Если (!Channel || Channel->GetNumKeys() == 0)
312       Возвращает FOutlinerItemModel::GetLabelFont()
314     Иначе
316       Записывает в bAllAnimated значение true
319   Если (bAllAnimated == true)
321     Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont")
324 Возвращает FOutlinerItemModel::GetLabelFont()
```

<a id="sym-1090292"></a>

## UE::Sequencer::FTrackRowModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 327 · function

```
const FSlateBrush * UE::Sequencer::FTrackRowModel::GetIconBrush() const
```

AST · строки 327–330

```
329 Возвращает TrackEditor ? TrackEditor->GetIconBrush() : nullptr
```

<a id="sym-1090293"></a>

## UE::Sequencer::FTrackRowModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 332 · function

```
FText UE::Sequencer::FTrackRowModel::GetLabel() const
```

AST · строки 332–336

```
334 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
335 Возвращает Track ? Track->GetTrackRowDisplayName(RowIndex) : FText::GetEmpty()
```

<a id="sym-1090294"></a>

## UE::Sequencer::FTrackRowModel::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 338 · function

```
FSlateColor UE::Sequencer::FTrackRowModel::GetLabelColor() const
```

AST · строки 338–369

```
340 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
341 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
342 Если (!Track || !SequenceModel)
344   Возвращает FSlateColor::UseForeground()
347 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
348 Если (!Sequencer)
350   Возвращает FSlateColor::UseForeground()
352 Объявляет — FMovieSceneLabelParams LabelParams;
353 Записывает в LabelParams.bIsDimmed значение IsDimmed()
354 Записывает в LabelParams.Player значение Sequencer.Get()
355 Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
356 Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
358   Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
362   Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
363   Если (BoundObjects.Num() == 0)
365     Возвращает ObjectBindingModel->GetLabelColor()
368 Возвращает Track->GetLabelColor(LabelParams)
```

<a id="sym-1090295"></a>

## UE::Sequencer::FTrackRowModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 371 · function

```
TSharedPtr<SWidget> UE::Sequencer::FTrackRowModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 371–382

```
375 Если (!TrackEditor)
377   Возвращает FEvaluableOutlinerItemModel::CreateOutlinerViewForColumn(InParams, InColumnName)
380 Объявляет — FBuildColumnWidgetParams Params(SharedThis(this), InParams);
381 Возвращает TrackEditor->BuildOutlinerColumnWidget(Params, InColumnName)
```

<a id="sym-1090296"></a>

## UE::Sequencer::FTrackRowModel::CanRename

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 384 · function

```
bool UE::Sequencer::FTrackRowModel::CanRename() const
```

AST · строки 384–388

```
386 Объявляет — UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(GetParentTrack());
387 Возвращает NameableTrack && NameableTrack->CanRename()
```

<a id="sym-1090297"></a>

## UE::Sequencer::FTrackRowModel::Rename

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 390 · function

```
void UE::Sequencer::FTrackRowModel::Rename(const FText & NewName)
```

AST · строки 390–407

```
392 Объявляет — UMovieSceneNameableTrack* NameableTrack = ::Cast<UMovieSceneNameableTrack>(GetParentTrack());
394 Если (NameableTrack && !NameableTrack->GetTrackRowDisplayName(GetRowIndex()).EqualTo(NewName))
396   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerTrackRowNode", "RenameTrackRow", "Rename Track Row"));
397   Вызывает NameableTrack->SetTrackRowDisplayName(NewName, GetRowIndex())
399   Вызывает SetIdentifier(FName(*NewName.ToString()))
402   Если (TSharedPtr<FSequenceModel> OwnerModel = FindAncestorOfType<FSequenceModel>())
404     Вызывает OwnerModel->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1090298"></a>

## UE::Sequencer::FTrackRowModel::IsRenameValidImpl

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 409 · function

```
bool UE::Sequencer::FTrackRowModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

AST · строки 409–417

```
411 Объявляет — UMovieSceneNameableTrack* NameableTrack = ::Cast<UMovieSceneNameableTrack>(GetParentTrack());
412 Если (NameableTrack)
414   Возвращает NameableTrack->ValidateDisplayName(NewName, OutErrorMessage)
416 Возвращает false
```

<a id="sym-1090299"></a>

## UE::Sequencer::FTrackRowModel::IsResizable

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 419 · function

```
bool UE::Sequencer::FTrackRowModel::IsResizable() const
```

AST · строки 419–424

```
421 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
422 Объявляет — TSharedPtr<ISequencerTrackEditor> TrackEditorPtr = GetTrackEditor();
423 Возвращает Track && TrackEditorPtr && TrackEditorPtr->IsResizable(Track)
```

<a id="sym-1090300"></a>

## UE::Sequencer::FTrackRowModel::Resize

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 426 · function

```
void UE::Sequencer::FTrackRowModel::Resize(float NewSize)
```

AST · строки 426–434

```
428 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
429 Объявляет — TSharedPtr<ISequencerTrackEditor> TrackEditorPtr = GetTrackEditor();
430 Если (Track && TrackEditorPtr && TrackEditorPtr->IsResizable(Track))
432   Вызывает TrackEditorPtr->Resize(NewSize, Track)
```

<a id="sym-1090301"></a>

## UE::Sequencer::FTrackRowModel::RefreshLayout

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 436 · function

```
void UE::Sequencer::FTrackRowModel::RefreshLayout(bool bChildrenNeedLayout)
```

AST · строки 436–499

```
438 Объявляет — TSharedPtr<FViewModel> SectionsTail;
439 Объявляет — TUniquePtr<FScopedViewModelListHead> RecycledModels;
441 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
442 Если (!SequenceModel)
445   Завершает вызов без значения
447 Объявляет — FGuid ObjectBinding;
448 Если (TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = FindAncestorOfType<IObjectBindingExtension>())
450   Записывает в ObjectBinding значение ObjectBindingExtension->GetObjectGuid()
453 Объявляет — FSectionModelStorageExtension* SectionModelStorage = SequenceModel->CastDynamic<FSectionModelStorageExtension>();
455 Записывает в RecycledModels значение MakeUnique<FScopedViewModelListHead>(SharedThis(this), EViewModelListType::Recycled)
456 Объявляет — FViewModelChildren RecycledRowModels = RecycledModels->GetChildren();
458 Вызывает GetSectionModels().MoveChildrenTo<IRecyclableExtension>(RecycledRowModels, IRecyclableExtension::CallOnRecycle)
460 Если (UMovieSceneTrack* Track = WeakTrack.Get())
462   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
464     Если (Section && Section->GetRowIndex() == RowIndex)
466       Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(Section);
467       Если (!SectionModel && TrackEditor)
469         Объявляет — TSharedRef<ISequencerSection> SectionInterface = TrackEditor->MakeSectionInterface(*Section, *Track, ObjectBinding);
470         Записывает в SectionModel значение SectionModelStorage->CreateModelForSection(Section, SectionInterface)
471         Записывает в bChildrenNeedLayout значение true
473       Иначе
473         Если (SectionModel)
475           Обновляет bChildrenNeedLayout операцией |= с SectionModel->NeedsLayout()
478       Если (SectionModel)
480         Вызывает GetSectionModels().InsertChild(SectionModel, SectionsTail)
481         Записывает в SectionsTail значение SectionModel
487 Объявляет — const bool bStillHasRecycledChildren = RecycledModels && !RecycledModels->GetChildren().IsEmpty();
488 Если (bChildrenNeedLayout || bStillHasRecycledChildren)
490   Вызывает GetChildList(EViewModelListType::Outliner).MoveChildrenTo<IRecyclableExtension>(RecycledRowModels, IRecyclableExtension::CallOnRecycle)
491   Вызывает GetTopLevelChannels().MoveChildrenTo<IRecyclableExtension>(RecycledRowModels, IRecyclableExtension::CallOnRecycle)
493   Объявляет — FTrackModelLayoutBuilder LayoutBuilder(AsShared());
494   Перебор — for (TSharedPtr<FSectionModel> Section : GetChildrenOfType<FSectionModel>(EViewModelListType::TrackArea))
496     Вызывает LayoutBuilder.RefreshLayout(Section)
```

<a id="sym-1090302"></a>

## UE::Sequencer::FTrackRowModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 501 · function

```
void UE::Sequencer::FTrackRowModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 501–546

```
503 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
504 Если (!EditorViewModel.IsValid())
506   Завершает вызов без значения
509 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
510 Если (!Sequencer.IsValid())
512   Завершает вызов без значения
515 Объявляет — UMovieSceneTrack* const Track = GetParentTrack();
516 Если (!IsValid(Track))
518   Завершает вызов без значения
521 Если (TrackEditor)
523   Вызывает TrackEditor->BuildTrackContextMenu(MenuBuilder, Track)
526 Если (Track->GetSupportedBlendTypes().Num() > 0)
528   Вызывает SequencerHelpers::BuildNewSectionMenu(Sequencer, GetRowIndex() + 1, GetParentTrack(), MenuBuilder)
531 Вызывает SequencerHelpers::BuildBlendingMenu(Sequencer, Track, MenuBuilder)
533 Объявляет — TArray<TWeakObjectPtr<>> WeakTracks;
534 Вызывает WeakTracks.Add(Track)
535 Вызывает SequencerHelpers::BuildEditTrackMenu(Sequencer, WeakTracks, MenuBuilder, true)
537 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
538 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, true)
540 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
542   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
545 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-1090303"></a>

## UE::Sequencer::FTrackRowModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 548 · function

```
void UE::Sequencer::FTrackRowModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 548–593

```
550 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
551 Если (!EditorViewModel.IsValid())
553   Завершает вызов без значения
556 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
557 Если (!Sequencer.IsValid())
559   Завершает вызов без значения
562 Объявляет — UMovieSceneTrack* const Track = GetParentTrack();
563 Если (!IsValid(Track))
565   Завершает вызов без значения
568 Если (TrackEditor)
570   Вызывает TrackEditor->BuildTrackSidebarMenu(MenuBuilder, Track)
573 Объявляет — TArray<TWeakObjectPtr<>> WeakTracks;
574 Вызывает WeakTracks.Add(Track)
575 Вызывает SequencerHelpers::BuildEditTrackMenu(Sequencer, WeakTracks, MenuBuilder, false)
577 Если (Track->GetSupportedBlendTypes().Num() > 0)
579   Вызывает SequencerHelpers::BuildNewSectionMenu(Sequencer, GetRowIndex() + 1, GetParentTrack(), MenuBuilder)
582 Вызывает SequencerHelpers::BuildBlendingMenu(Sequencer, Track, MenuBuilder)
584 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
585 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, false)
587 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
589   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
592 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-1090304"></a>

## UE::Sequencer::FTrackRowModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 595 · function

```
bool UE::Sequencer::FTrackRowModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 595–598

```
597 Возвращает true
```

<a id="sym-1090305"></a>

## UE::Sequencer::FTrackRowModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 600 · function

```
void UE::Sequencer::FTrackRowModel::Delete()
```

AST · строки 600–630

```
602 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
603 Если (!Track)
605   Завершает вызов без значения
609 Если (TViewModelPtr<FFolderModel> ParentFolder = CastParent<FFolderModel>())
611   Вызывает ParentFolder->GetFolder()->Modify()
612   Вызывает ParentFolder->GetFolder()->RemoveChildTrack(Track)
616 Вызывает Track->Modify()
617 Вызывает Track->SetFlags(RF_Transactional)
619 Перебор — for (TSharedPtr<FSectionModel> SectionModel : SectionList.Iterate<FSectionModel>())
621   Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
622   Если (Section)
624     Вызывает Track->RemoveSection(*Section)
628 Вызывает Track->UpdateEasing()
629 Вызывает Track->FixRowIndices()
```

<a id="sym-1090306"></a>

## UE::Sequencer::FTrackRowModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 631 · function

```
bool UE::Sequencer::FTrackRowModel::IsMuted() const
```

AST · строки 631–645

```
633 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
634 Если (!Track)
636   Возвращает false
639 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Track->FindDecoration<UMovieSceneTrackRowDecoration>())
641   Возвращает TrackRowDecoration->IsMuted(GetRowIndex())
644 Возвращает false
```

<a id="sym-1090307"></a>

## UE::Sequencer::FTrackRowModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 647 · function

```
void UE::Sequencer::FTrackRowModel::SetIsMuted(bool bIsMuted)
```

AST · строки 647–662

```
649 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
650 Если (!Track)
652   Завершает вызов без значения
655 Объявляет — const bool bAlwaysMarkDirty = false;
656 Вызывает Track->Modify(bAlwaysMarkDirty)
658 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Cast<UMovieSceneTrackRowDecoration>(Track->GetOrCreateDecoration(UMovieSceneTrackRowDecoration::StaticClass())))
660   Вызывает TrackRowDecoration->SetMuted(GetRowIndex(), bIsMuted)
```

<a id="sym-1090308"></a>

## UE::Sequencer::FTrackRowModel::IsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 664 · function

```
bool UE::Sequencer::FTrackRowModel::IsSolo() const
```

AST · строки 664–678

```
666 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
667 Если (!Track)
669   Возвращает false
672 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Track->FindDecoration<UMovieSceneTrackRowDecoration>())
674   Возвращает TrackRowDecoration->IsSoloed(GetRowIndex())
677 Возвращает false
```

<a id="sym-1090309"></a>

## UE::Sequencer::FTrackRowModel::SetIsSoloed

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 680 · function

```
void UE::Sequencer::FTrackRowModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 680–695

```
682 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
683 Если (!Track)
685   Завершает вызов без значения
688 Объявляет — const bool bAlwaysMarkDirty = false;
689 Вызывает Track->Modify(bAlwaysMarkDirty)
691 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Cast<UMovieSceneTrackRowDecoration>(Track->GetOrCreateDecoration(UMovieSceneTrackRowDecoration::StaticClass())))
693   Вызывает TrackRowDecoration->SetSoloed(GetRowIndex(), bIsSoloed)
```

<a id="sym-1090310"></a>

## UE::Sequencer::FTrackRowModel::SetRowIndex

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 697 · function

```
bool UE::Sequencer::FTrackRowModel::SetRowIndex(int32 NewRowIndex)
```

AST · строки 697–733

```
699 Если (RowIndex == NewRowIndex)
701   Возвращает false
704 Объявляет — UMovieSceneTrack* Track = GetParentTrack();
705 Если (!Track)
707   Возвращает false
710 Вызывает Track->Modify()
713 Объявляет — bool bAnyChanged = false;
714 Перебор — for (TSharedPtr<FSectionModel> SectionModel : SectionList.Iterate<FSectionModel>())
716   Если (UMovieSceneSection* Section = SectionModel->GetSection())
718     Если (Section->GetRowIndex() == RowIndex)
720       Вызывает Section->SetRowIndex(NewRowIndex)
721       Записывает в bAnyChanged значение true
726 Если (bAnyChanged)
729   Записывает в RowIndex значение NewRowIndex
732 Возвращает bAnyChanged
```

<a id="sym-1090311"></a>

## UE::Sequencer::FTrackRowModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowModel.cpp, строка 735 · function

```
bool UE::Sequencer::FTrackRowModel::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 735–739

```
738 Возвращает false
```

<a id="sym-1090312"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::New

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 14 · function

```
TSharedRef<FTrackRowReorderDragDropOp> UE::Sequencer::FTrackRowReorderDragDropOp::New(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedViewModels,FText InDefaultText,const FSlateBrush * InDefaultIcon)
```

AST · строки 14–28

```
19 Объявляет — TSharedRef<FTrackRowReorderDragDropOp> Operation = MakeShareable(new FTrackRowReorderDragDropOp);
21 Записывает в Operation->WeakViewModels значение MoveTemp(InDraggedViewModels)
22 Записывает в Operation->DefaultHoverText значение Operation->CurrentHoverText = InDefaultText
23 Записывает в Operation->DefaultHoverIcon значение Operation->CurrentIconBrush = InDefaultIcon
25 Вызывает Operation->Construct()
27 Возвращает Operation
```

<a id="sym-1090313"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::GetCommonParentTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 30 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackRowReorderDragDropOp::GetCommonParentTrack() const
```

AST · строки 30–91

```
32 Если (bCommonParentTrackCached)
34   Возвращает CachedCommonParentTrack.Pin().ImplicitCast()
37 Записывает в bCommonParentTrackCached значение true
38 Объявляет — TSharedPtr<FTrackModel> CommonParent;
41 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakViewModel : WeakViewModels)
43   Объявляет — TSharedPtr<FViewModel> ViewModel = WeakViewModel.Pin().AsModel();
44   Если (!ViewModel)
47     Записывает в CachedCommonParentTrack значение nullptr
48     Возвращает nullptr
52   Объявляет — TViewModelPtr<ITrackRowExtension> TrackRowItem = ViewModel->CastThisShared<ITrackRowExtension>();
53   Если (!TrackRowItem)
56     Записывает в CachedCommonParentTrack значение nullptr
57     Возвращает nullptr
61   Объявляет — TViewModelPtr<ITrackExtension> ParentTrack = ViewModel->FindAncestorOfType<ITrackExtension>();
62   Если (!ParentTrack)
64     Записывает в CachedCommonParentTrack значение nullptr
65     Возвращает nullptr
69   Если (!CommonParent.IsValid())
71     Записывает в CommonParent значение ParentTrack.ImplicitCast()
73   Иначе
73     Если (TSharedPtr<ITrackExtension> OtherParent = ParentTrack.ImplicitCast())
75       Если (CommonParent != OtherParent)
78         Записывает в CachedCommonParentTrack значение nullptr
79         Возвращает nullptr
82     Иначе
84       Записывает в CachedCommonParentTrack значение nullptr
85       Возвращает nullptr
89 Записывает в CachedCommonParentTrack значение CommonParent
90 Возвращает CommonParent
```

<a id="sym-1090314"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 93 · function

```
bool UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder(int32 TargetRowIndex)
```

AST · строки 93–204

```
95 Объявляет — TSharedPtr<FTrackModel> ParentTrack = GetCommonParentTrack();
96 Если (!ParentTrack.IsValid())
98   Возвращает false
101 Если (WeakViewModels.IsEmpty())
103   Возвращает false
107 Объявляет — int32 MinDraggedRow = MAX_int32;
108 Объявляет — int32 MaxDraggedRow = -1;
109 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& Item : WeakViewModels)
111   Если (TViewModelPtr<ITrackRowExtension> TrackRow = Item.ImplicitPin())
113     Объявляет — int32 RowIndex = TrackRow->GetRowIndex();
114     Записывает в MinDraggedRow значение FMath::Min(MinDraggedRow, RowIndex)
115     Записывает в MaxDraggedRow значение FMath::Max(MaxDraggedRow, RowIndex)
120 Если (TargetRowIndex == MinDraggedRow)
122   Возвращает false
126 Объявляет — TArray<TViewModelPtr<ITrackRowExtension>> AllItems;
127 Перебор — for (TSharedPtr<FViewModel> Child : ParentTrack->GetChildren())
129   Если (TViewModelPtr<ITrackRowExtension> TrackRowItem = Child->CastThisShared<ITrackRowExtension>())
131     Вызывает AllItems.Add(TrackRowItem)
135 Объявляет — bool bAnyChanged = false;
138 Если (TargetRowIndex < MinDraggedRow)
141   Перебор — for (const TViewModelPtr<ITrackRowExtension>& Item : AllItems)
143     Объявляет — int32 CurrentRow = Item->GetRowIndex();
144     Объявляет — bool bIsDragged = WeakViewModels.ContainsByPredicate([&Item](const TWeakViewModelPtr<IOutlinerExtension>& DraggedItem) { return DraggedItem.Pin() == Item.AsModel(); });
146     Если (!bIsDragged && CurrentRow >= TargetRowIndex && CurrentRow < MinDraggedRow)
149       Если (Item->SetRowIndex(CurrentRow + WeakViewModels.Num()))
151         Записывает в bAnyChanged значение true
157   Объявляет — int32 NewRow = TargetRowIndex;
158   Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& Item : WeakViewModels)
160     Если (TViewModelPtr<ITrackRowExtension> TrackRow = Item.ImplicitPin())
162       Если (TrackRow->SetRowIndex(NewRow))
164         Записывает в bAnyChanged значение true
166       Операция — NewRow++
170 Иначе
170   Если (TargetRowIndex > MaxDraggedRow)
173     Перебор — for (const TViewModelPtr<ITrackRowExtension>& Item : AllItems)
175       Объявляет — int32 CurrentRow = Item->GetRowIndex();
176       Объявляет — bool bIsDragged = WeakViewModels.ContainsByPredicate([&Item](const TWeakViewModelPtr<IOutlinerExtension>& DraggedItem) { return DraggedItem.Pin() == Item.AsModel(); });
178       Если (!bIsDragged && CurrentRow > MaxDraggedRow && CurrentRow < TargetRowIndex)
181         Если (Item->SetRowIndex(CurrentRow - WeakViewModels.Num()))
183           Записывает в bAnyChanged значение true
189     Объявляет — int32 NewRow = TargetRowIndex - WeakViewModels.Num();
190     Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& Item : WeakViewModels)
192       Если (TViewModelPtr<ITrackRowExtension> TrackRow = Item.ImplicitPin())
194         Если (TrackRow->SetRowIndex(NewRow))
196           Записывает в bAnyChanged значение true
198         Операция — NewRow++
203 Возвращает bAnyChanged
```

<a id="sym-1090315"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder::__anon571ecd250102

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 144 · function

```
UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder::__anon571ecd250102(const TWeakViewModelPtr<IOutlinerExtension>& DraggedItem)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&Item]
144 Возвращает DraggedItem.Pin() == Item.AsModel()
```

<a id="sym-1090316"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder::__anon571ecd250202

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 176 · function

```
UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder::__anon571ecd250202(const TWeakViewModelPtr<IOutlinerExtension>& DraggedItem)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [&Item]
176 Возвращает DraggedItem.Pin() == Item.AsModel()
```

<a id="sym-1090317"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::GetTargetAndDropModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/TrackRowReorderDragDropOp.cpp, строка 206 · function

```
void UE::Sequencer::FTrackRowReorderDragDropOp::GetTargetAndDropModel(const FViewModelPtr & CurrentViewModel,EItemDropZone InItemDropZone,FViewModelPtr & DropModel,FViewModelPtr & TargetModel) const
```

AST · строки 206–218

```
209 Вызывает FOutlinerViewModelDragDropOp::GetTargetAndDropModel(CurrentViewModel, InItemDropZone, DropModel, TargetModel)
213 Объявляет — TViewModelPtr<ITrackRowExtension> TrackRow = TargetModel.ImplicitCast();
214 Если (!TrackRow && TargetModel && !TargetModel->GetNextSibling() && InItemDropZone == EItemDropZone::BelowItem)
216   Вызывает GetTargetAndDropModel(TargetModel->GetParent(), InItemDropZone, DropModel, TargetModel)
```

<a id="sym-1090318"></a>

## UE::Sequencer::KeyRendererResultToSelectedKeys

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 38 · function

```
TArray<FSequencerSelectedKey> UE::Sequencer::KeyRendererResultToSelectedKeys(TArrayView<const FKeyRenderer::FKeysForModel> InKeys,UMovieSceneSection * SectionObject)
```

AST · строки 38–54

```
40 Объявляет — TArray<FSequencerSelectedKey> SelectedKeys;
41 Перебор — for (const FKeyRenderer::FKeysForModel& Result : InKeys)
43   Объявляет — TViewModelPtr<FChannelModel> Channel = Result.Model.ImplicitCast();
44   Если (Channel && Result.Keys.Num() > 0)
46     Вызывает SelectedKeys.Reserve(SelectedKeys.Num() + Result.Keys.Num())
47     Перебор — for (FKeyHandle Key : Result.Keys)
49       Вызывает SelectedKeys.Add(FSequencerSelectedKey(*SectionObject, Channel, Key))
53 Возвращает SelectedKeys
```

<a id="sym-1090319"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::FSequencerKeyRendererInterface

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 64 · function

```
UE::Sequencer::FSequencerKeyRendererInterface::FSequencerKeyRendererInterface(FSequencer * Sequencer,TSharedPtr<ITrackAreaHotspot> Hotspot)
```

AST · строки 64–72

```
66 Объявляет — TSharedPtr<FKeyHotspot> KeyHotspot = HotspotCast<FKeyHotspot>(Hotspot);
68 Записывает в SelectedKeys значение &Sequencer->GetViewModel()->GetSelection()->KeySelection.GetSelected()
69 Записывает в SelectionPreview значение &Sequencer->GetSelectionPreview().GetDefinedKeyStates()
70 Записывает в HoveredKeys значение (KeyHotspot.IsValid() && !CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport)) ? &KeyHotspot->RawKeys : nullptr
```

<a id="sym-1090320"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::HasAnySelectedKeys

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 74 · function

```
bool UE::Sequencer::FSequencerKeyRendererInterface::HasAnySelectedKeys() const
```

AST · строки 74–77

```
76 Возвращает SelectedKeys->Num() != 0
```

<a id="sym-1090321"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::HasAnyPreviewSelectedKeys

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 78 · function

```
bool UE::Sequencer::FSequencerKeyRendererInterface::HasAnyPreviewSelectedKeys() const
```

AST · строки 78–81

```
80 Возвращает SelectionPreview->Num() != 0
```

<a id="sym-1090322"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::HasAnyHoveredKeys

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 82 · function

```
bool UE::Sequencer::FSequencerKeyRendererInterface::HasAnyHoveredKeys() const
```

AST · строки 82–85

```
84 Возвращает HoveredKeys && HoveredKeys->Num() != 0
```

<a id="sym-1090323"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::IsKeySelected

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 87 · function

```
bool UE::Sequencer::FSequencerKeyRendererInterface::IsKeySelected(const TViewModelPtr<IKeyExtension> & InOwner,FKeyHandle InKey) const
```

Возвращает результат SelectedKeys->Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает SelectedKeys->Contains(InKey)
```

<a id="sym-1090324"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::IsKeyHovered

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 91 · function

```
bool UE::Sequencer::FSequencerKeyRendererInterface::IsKeyHovered(const TViewModelPtr<IKeyExtension> & InOwner,FKeyHandle InKey) const
```

AST · строки 91–94

```
93 Возвращает HoveredKeys ? HoveredKeys->Contains(InKey) : false
```

<a id="sym-1090325"></a>

## UE::Sequencer::FSequencerKeyRendererInterface::GetPreviewSelectionState

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 95 · function

```
EKeySelectionPreviewState UE::Sequencer::FSequencerKeyRendererInterface::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> & InOwner,FKeyHandle InKey) const
```

AST · строки 95–108

```
97 Если (const ESelectionPreviewState* State = SelectionPreview->Find(InKey))
99   Выбор ветви — switch(*State)
101     Ветка ESelectionPreviewState::Undefined
101       Возвращает EKeySelectionPreviewState::Undefined
102     Ветка ESelectionPreviewState::Selected
102       Возвращает EKeySelectionPreviewState::Selected
103     Ветка ESelectionPreviewState::NotSelected
103       Возвращает EKeySelectionPreviewState::NotSelected
107 Возвращает EKeySelectionPreviewState::Undefined
```

<a id="sym-1090326"></a>

## UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 112 · function

```
UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState()
```

AST · строки 112–124

```
113 Инициализирует — : ValidPlayRangeMin(TNumericLimits<int32>::Lowest()) , ValidPlayRangeMax(TNumericLimits<int32>::Max()) , VisibleRange(0, 1) , KeySizePx(12, 12) , SelectionSerial(0) , SelectionPreviewHash(0) , FilterSerial(0) , bShowCurve(false) , bShowKeyBars(true) , bCollapseChildren(false) , bIsChannelHovered(false)
124 Пустое тело функции.
```

<a id="sym-1090327"></a>

## UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 126 · function

```
UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState(TRange<FFrameTime> InVisibleRange,TSharedPtr<ITrackAreaHotspot> Hotspot,FViewModelPtr Model,FSequencer * Sequencer)
```

AST · строки 126–160

```
130 Объявляет — TRange<FFrameNumber> ValidKeyRange = Sequencer->GetSubSequenceRange().Get(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange());
132 Объявляет — TViewModelPtr<FChannelModel> Channel = Model.ImplicitCast();
133 Если (!Channel)
135   Объявляет — TOptional<FViewModelChildren> TopLevelChannels = Model->FindChildList(FTrackModel::GetTopLevelChannelType());
136   Если (TopLevelChannels.IsSet())
138     Записывает в Channel значение TopLevelChannels->FindFirstChildOfType<FChannelModel>()
141 Объявляет — TViewModelPtr<FLinkedOutlinerExtension> Outliner = Model.ImplicitCast();
143 Записывает в ValidPlayRangeMin значение UE::MovieScene::DiscreteInclusiveLower(ValidKeyRange)
144 Записывает в ValidPlayRangeMax значение UE::MovieScene::DiscreteExclusiveUpper(ValidKeyRange)
145 Записывает в VisibleRange значение InVisibleRange
146 Записывает в KeySizePx значение FVector2D(12, 12)
147 Записывает в SelectionSerial значение Sequencer->GetViewModel()->GetSelection()->GetSerialNumber()
148 Записывает в SelectionPreviewHash значение Sequencer->GetSelectionPreview().GetSelectionHash()
149 Объявляет — const TSharedPtr<FLinkedFilterViewModel> LinkedFilterViewModel = Sequencer->GetViewModelImpl()->GetLinkedFilterViewModelImpl();
150 Записывает в FilterSerial значение LinkedFilterViewModel ? LinkedFilterViewModel->GetActiveFilterBarImpl()->GetFilterSerial() : 0
151 Записывает в bShowCurve значение Channel && Channel->GetKeyArea()->ShouldShowCurve()
152 Записывает в bShowKeyBars значение Sequencer->GetSequencerSettings()->GetShowKeyBars()
153 Записывает в bCollapseChildren значение Outliner && Outliner->GetLinkedOutlinerItem() && Outliner->GetLinkedOutlinerItem()->IsExpanded() == false
154 Записывает в bIsChannelHovered значение false
155 Если (!Hotspot || Hotspot->CastThis<FKeyHotspot>() || Hotspot->CastThis<FKeyBarHotspot>())
157   Записывает в WeakHotspot значение Hotspot
158   Записывает в RawHotspotDoNotUse значение Hotspot.Get()
```

<a id="sym-1090328"></a>

## UE::Sequencer::FChannelViewKeyCachedState::CompareTo

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 162 · function

```
EViewDependentCacheFlags UE::Sequencer::FChannelViewKeyCachedState::CompareTo(const FChannelViewKeyCachedState & Other) const
```

AST · строки 162–243

```
164 Объявляет — EViewDependentCacheFlags Flags = EViewDependentCacheFlags::None;
166 Если (bIsChannelHovered || bIsChannelHovered != Other.bIsChannelHovered)
169   Если ( (WeakHotspot.Pin() == nullptr && RawHotspotDoNotUse != nullptr) || (Other.WeakHotspot.Pin() == nullptr && Other.RawHotspotDoNotUse != nullptr) )
172     Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
177   Если (WeakHotspot != Other.WeakHotspot)
180     Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
184 Если (Other.NonLinearTransform.Pin() != NonLinearTransform.Pin())
186   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged
189 Если (ValidPlayRangeMin != Other.ValidPlayRangeMin || ValidPlayRangeMax != Other.ValidPlayRangeMax)
192   Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
195 Если (SelectionSerial != Other.SelectionSerial || SelectionPreviewHash != Other.SelectionPreviewHash)
198   Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
201 Если (FilterSerial != Other.FilterSerial)
206   Обновляет Flags операцией |= с EViewDependentCacheFlags::DataChanged
209 Если (VisibleRange != Other.VisibleRange)
211   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged
213   Объявляет — const double RangeSize = VisibleRange.Size<FFrameTime>().AsDecimal();
214   Объявляет — const double OtherRangeSize = Other.VisibleRange.Size<FFrameTime>().AsDecimal();
216   Если (!FMath::IsNearlyEqual(RangeSize, OtherRangeSize, RangeSize * 0.001))
218     Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewZoomed
222 Если (bShowCurve != Other.bShowCurve)
224   Обновляет Flags операцией |= с EViewDependentCacheFlags::DataChanged
227 Если (bShowKeyBars != Other.bShowKeyBars)
229   Обновляет Flags операцией |= с EViewDependentCacheFlags::DataChanged
232 Если (bCollapseChildren != Other.bCollapseChildren)
234   Обновляет Flags операцией |= с EViewDependentCacheFlags::DataChanged
237 Если (KeySizePx != Other.KeySizePx)
239   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged | EViewDependentCacheFlags::ViewZoomed
242 Возвращает Flags
```

<a id="sym-1090329"></a>

## UE::Sequencer::SChannelView::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 245 · function

```
void UE::Sequencer::SChannelView::Construct(const FArguments & InArgs,const FViewModelPtr & InViewModel,TSharedPtr<STrackAreaView> InTrackAreaView)
```

AST · строки 245–257

```
247 Вызывает STrackAreaLaneView::Construct( STrackAreaLaneView::FArguments() [ InArgs._Content.Widget ] , InViewModel, InTrackAreaView)
254 Записывает в KeyBarColor значение InArgs._KeyBarColor
256 Вызывает KeyRenderer.Initialize(InViewModel)
```

<a id="sym-1090330"></a>

## UE::Sequencer::SChannelView::OnMouseButtonDown

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 259 · function

```
FReply UE::Sequencer::SChannelView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 259–309

```
261 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
262 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = TrackAreaView ? TrackAreaView->GetViewModel() : nullptr;
263 Если (!TrackArea)
265   Возвращает FReply::Unhandled()
268 Объявляет — TSet<FSequencerSelectedKey> HoveredKeys;
271 Если (TSharedPtr<FKeyHotspot> KeyHotspot = HotspotCast<FKeyHotspot>(TrackArea->GetHotspot()))
273   Записывает в HoveredKeys значение KeyHotspot->Keys
277 Если (!MouseEvent.GetModifierKeys().AnyModifiersDown() && MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
279   Вызывает GEditor->BeginTransaction(LOCTEXT("CreateKey_Transaction", "Create Key"))
280   Записывает в bCreateKeyTransactionActive значение true
283   Объявляет — TArray<FSequencerSelectedKey> NewKeys;
284   Вызывает CreateKeysUnderMouse(MouseEvent.GetScreenSpacePosition(), MyGeometry, HoveredKeys, NewKeys)
286   Если (NewKeys.Num())
288     Объявляет — TSharedPtr<FSequencer> Sequencer = LegacyGetSequencer();
289     Объявляет — FKeySelection& KeySelection = Sequencer->GetViewModel()->GetSelection()->KeySelection;
291     Вызывает KeySelection.Empty()
292     Перебор — for (const FSequencerSelectedKey& NewKey : NewKeys)
294       Если (TSharedPtr<FChannelModel> Channel = NewKey.WeakChannel.Pin())
296         Вызывает KeySelection.Select(Channel, NewKey.KeyHandle)
301     Вызывает TrackArea->SetHotspot(MakeShared<FKeyHotspot>(MoveTemp(NewKeys), Sequencer))
304     Возвращает FReply::Unhandled()
308 Возвращает FReply::Unhandled()
```

<a id="sym-1090331"></a>

## UE::Sequencer::SChannelView::OnMouseMove

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 311 · function

```
FReply UE::Sequencer::SChannelView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 311–411

```
313 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
314 Объявляет — TViewModelPtr<FSectionModel> Section = GetSection();
315 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = TrackAreaView ? TrackAreaView->GetViewModel() : nullptr;
316 Если (!TrackArea || !Section)
318   Возвращает FReply::Unhandled()
321 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
323   Вызывает TrackArea->SetHotspot(nullptr)
324   Возвращает FReply::Unhandled()
327 Объявляет — TSharedPtr<FSequencer> Sequencer = LegacyGetSequencer();
331 Объявляет — const ISequencerEditTool* EditTool = TrackArea->GetEditTool();
332 Если (EditTool && EditTool->GetDragHotspot())
334   Возвращает FReply::Unhandled()
338 Объявляет — TSharedPtr<FKeyHotspot> KeyHotspot = HotspotCast<FKeyHotspot>(TrackArea->GetHotspot());
339 Объявляет — TSharedPtr<FKeyBarHotspot> KeyBarHotspot = HotspotCast<FKeyBarHotspot>(TrackArea->GetHotspot());
341 Объявляет — const FTimeToPixel RelativeTimeToPixel = GetRelativeTimeToPixel();
342 Объявляет — const FVector2D MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
343 Объявляет — const float HalfHeightPx = MyGeometry.GetLocalSize().Y*.5f;
349 Если (KeyRendererCache.IsSet())
351   Если (KeyHotspot)
353     Объявляет — const FFrameTime KeyTime = KeyHotspot->GetTime().Get(0);
354     Объявляет — const FVector2D HalfKeySizePx = KeyRendererCache->KeySizePx * .5f;
355     Объявляет — const float KeyPixel = RelativeTimeToPixel.FrameToPixel(KeyTime);
357     Если (FMath::Abs(MousePixel.Y - HalfHeightPx) <= HalfKeySizePx.Y && FMath::Abs(MousePixel.X - KeyPixel) <= HalfKeySizePx.X)
361       Возвращает FReply::Handled()
364   Иначе
364     Если (KeyBarHotspot)
366       Если (FMath::Abs(MousePixel.Y - HalfHeightPx) <= 4.f && KeyBarHotspot->Range.Contains(RelativeTimeToPixel.PixelToFrame(MousePixel.X)))
370         Возвращает FReply::Handled()
375 Объявляет — TArray<FSequencerSelectedKey> KeysUnderMouse;
376 Вызывает GetKeysUnderMouse(MouseEvent.GetScreenSpacePosition(), MyGeometry, KeysUnderMouse)
379 Если (KeysUnderMouse.Num())
381   Вызывает TrackArea->SetHotspot(MakeShared<FKeyHotspot>(MoveTemp(KeysUnderMouse), Sequencer))
382   Возвращает FReply::Handled()
388 Если (FMath::Abs(MousePixel.Y - HalfHeightPx) <= 4.f)
390   Объявляет — FKeyRenderer::FKeyBar KeyBar;
391   Если (KeyRenderer.HitTestKeyBar(RelativeTimeToPixel.PixelToFrame(MousePixel.X), KeyBar))
393     Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
394     Вызывает TrackArea->SetHotspot(MakeShared<FKeyBarHotspot>( KeyBar.Range, KeyRendererResultToSelectedKeys(KeyBar.LeadingKeys, SectionObject), KeyRendererResultToSelectedKeys(KeyBar.TrailingKeys, SectionObject), Sequencer) )
401     Возвращает FReply::Handled()
406 Если (KeyHotspot || KeyBarHotspot)
408   Вызывает TrackArea->SetHotspot(nullptr)
410 Возвращает FReply::Unhandled()
```

<a id="sym-1090332"></a>

## UE::Sequencer::SChannelView::OnMouseButtonUp

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 413 · function

```
FReply UE::Sequencer::SChannelView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 413–420

```
416 Вызывает EndCreateKeyTransactionIfActive()
419 Возвращает FReply::Unhandled()
```

<a id="sym-1090333"></a>

## UE::Sequencer::SChannelView::OnMouseLeave

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 422 · function

```
void UE::Sequencer::SChannelView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 422–434

```
424 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
426 Вызывает EndCreateKeyTransactionIfActive()
428 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
429 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = TrackAreaView ? TrackAreaView->GetViewModel() : nullptr;
430 Если (TrackArea)
432   Вызывает TrackArea->SetHotspot(nullptr)
```

<a id="sym-1090334"></a>

## UE::Sequencer::SChannelView::EndCreateKeyTransactionIfActive

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 436 · function

```
void UE::Sequencer::SChannelView::EndCreateKeyTransactionIfActive()
```

AST · строки 436–466

```
438 Если (!bCreateKeyTransactionActive)
440   Завершает вызов без значения
443 Записывает в bCreateKeyTransactionActive значение false
445 Объявляет — TSharedPtr<FSequencer> Sequencer = LegacyGetSequencer();
449 Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
451   Вызывает Sequencer->SnapToFrame()
453   Объявляет — FSequencerSelection& Selection = *Sequencer->GetViewModel()->GetSelection();
454   Перебор — for (FKeyHandle Key : Selection.KeySelection)
456     Объявляет — TSharedPtr<FChannelModel> Channel = Selection.KeySelection.GetModelForKey(Key);
457     Если (Channel)
459       Объявляет — const FFrameNumber CurrentTime = Channel->GetKeyArea()->GetKeyTime(Key);
460       Вызывает Sequencer->SetLocalTime(CurrentTime, ESnapTimeMode::STM_Interval)
461       Выходит из ближайшего цикла или switch — break;
465 Вызывает GEditor->EndTransaction()
```

<a id="sym-1090335"></a>

## UE::Sequencer::SChannelView::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 468 · function

```
FReply UE::Sequencer::SChannelView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 468–493

```
470 Объявляет — TSharedPtr<FSectionModel> Section = GetSection();
471 Если (!Section)
473   Возвращает FReply::Handled()
476 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
478   Объявляет — TArray<FSequencerSelectedKey> Keys;
479   Вызывает GetKeysUnderMouse(MouseEvent.GetScreenSpacePosition(), MyGeometry, Keys)
480   Объявляет — TArray<FKeyHandle> KeyHandles;
481   Перебор — for (FSequencerSelectedKey Key : Keys)
483     Вызывает KeyHandles.Add(Key.KeyHandle)
485   Если (KeyHandles.Num() > 0)
487     Объявляет — FReply Reply = Section->GetSectionInterface()->OnKeyDoubleClicked(KeyHandles);
488     Возвращает Reply.Handled()
492 Возвращает FReply::Unhandled()
```

<a id="sym-1090336"></a>

## UE::Sequencer::SChannelView::OnPaint

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 495 · function

```
int32 UE::Sequencer::SChannelView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 495–611

```
497 Объявляет — static const FName SelectionColorName("SelectionColor");
500 Объявляет — TSharedPtr<FSequencer> Sequencer = LegacyGetSequencer();
501 Если (!Sequencer.IsValid())
503   Возвращает LayerId
506 Объявляет — FViewModelPtr Model = WeakModel.Pin();
507 Если (!Model)
509   Возвращает LayerId
513 Объявляет — IMutableExtension* Mutable = Model->CastThis<IMutableExtension>();
514 Записывает в bParentEnabled значение bParentEnabled && (!Mutable || !Mutable->IsMuted())
517 Записывает в LayerId значение DrawLane(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
519 Объявляет — const bool bIncludeThis = true;
521 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
522 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = TrackAreaView ? TrackAreaView->GetViewModel() : nullptr;
523 Объявляет — TViewModelPtr<FSectionModel> Section = Model->FindAncestorOfType<FSectionModel>(bIncludeThis);
524 Объявляет — TViewModelPtr<FSequenceModel> Sequence = Model->FindAncestorOfType<FSequenceModel>();
526 Объявляет — UMovieSceneSection* SectionObject = Section ? Section->GetSection() : nullptr;
527 Если (!Section || !Sequence || !SectionObject || !TrackArea)
529   Возвращает LayerId
533 Объявляет — FTimeToPixel RelativeTimeToPixel = GetRelativeTimeToPixel();
535 Объявляет — FVector2D TopLeft = AllottedGeometry.AbsoluteToLocal(MyCullingRect.GetTopLeft());
536 Объявляет — FVector2D BottomRight = AllottedGeometry.AbsoluteToLocal(MyCullingRect.GetBottomRight());
538 Объявляет — TRange<FFrameTime> VisibleRange = TRange<FFrameTime>( RelativeTimeToPixel.PixelToFrame(TopLeft.X), RelativeTimeToPixel.PixelToFrame(BottomRight.X) );
543 Объявляет — TViewModelPtr<FChannelModel> Channel = Model.ImplicitCast();
544 Если (!Channel)
546   Объявляет — TOptional<FViewModelChildren> TopLevelChannels = Model->FindChildList(FTrackModel::GetTopLevelChannelType());
547   Если (TopLevelChannels.IsSet())
549     Записывает в Channel значение TopLevelChannels->FindFirstChildOfType<FChannelModel>()
552 Если (Channel)
554   Объявляет — FSequencerChannelPaintArgs ChannelPaintArgs = { OutDrawElements, Args, AllottedGeometry, MyCullingRect, InWidgetStyle, RelativeTimeToPixel, bParentEnabled };
563   Записывает в LayerId значение Channel->CustomPaint(ChannelPaintArgs, LayerId)
566 Объявляет — TSharedPtr<ISequencerSection> SectionInterface = Section->GetSectionInterface();
568 Объявляет — FSequencerKeyRendererInterface KeyRenderInterface(Sequencer.Get(), TrackArea->GetHotspot());
569 Объявляет — FChannelViewKeyCachedState NewCachedState(VisibleRange, TrackArea->GetHotspot(), Model, Sequencer.Get());
570 Записывает в NewCachedState.bIsChannelHovered значение IsHovered()
571 Записывает в NewCachedState.KeySizePx значение SectionInterface ? SectionInterface->GetKeySize() : FVector2D(1.0, 1.0)
572 Записывает в NewCachedState.NonLinearTransform значение RelativeTimeToPixel.NonLinearTransform
574 Объявляет — FKeyBatchParameters Params(RelativeTimeToPixel);
575 Записывает в Params.CacheState значение KeyRendererCache.IsSet() ? NewCachedState.CompareTo(KeyRendererCache.GetValue()) : EViewDependentCacheFlags::All
576 Записывает в Params.VisibleRange значение VisibleRange
577 Записывает в Params.ValidPlayRangeMin значение NewCachedState.ValidPlayRangeMin
578 Записывает в Params.ValidPlayRangeMax значение NewCachedState.ValidPlayRangeMax
579 Записывает в Params.bShowCurve значение NewCachedState.bShowCurve
580 Записывает в Params.bShowKeyBars значение NewCachedState.bShowKeyBars
581 Записывает в Params.bCollapseChildren значение NewCachedState.bCollapseChildren
582 Записывает в Params.ClientInterface значение &KeyRenderInterface
584 Объявляет — FKeyRendererPaintArgs PaintArgs;
585 Записывает в PaintArgs.DrawElements значение &OutDrawElements
586 Записывает в PaintArgs.KeyThrobValue значение SSequencerSection::GetKeySelectionThrobValue()
587 Записывает в PaintArgs.DrawEffects значение bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect
588 Записывает в PaintArgs.KeySelectionFillColor значение FAppStyle::GetSlateColor(SelectionColorName).GetColor(InWidgetStyle)
589 Если (KeyBarColor.IsSet())
591   Записывает в PaintArgs.KeyBarColor значение KeyBarColor.Get()
594 Объявляет — USequencerSettings* SequencerSettings = Sequencer->GetSequencerSettings();
595 Если (SequencerSettings && SequencerSettings->GetShowChannelColors() && Channel)
597   Если (TOptional<FLinearColor> ChannelColor = Channel->GetKeyArea()->GetColor())
599     Записывает в PaintArgs.CurveColor значение ChannelColor.GetValue()
604 Вызывает KeyRenderer.Update(Params, AllottedGeometry)
605 Записывает в LayerId значение KeyRenderer.DrawCurve(Params, AllottedGeometry, MyCullingRect, PaintArgs, LayerId)
606 Записывает в LayerId значение KeyRenderer.Draw(Params, AllottedGeometry, MyCullingRect, PaintArgs, LayerId + 10)
608 Записывает в KeyRendererCache значение NewCachedState
610 Возвращает LayerId
```

<a id="sym-1090337"></a>

## UE::Sequencer::SChannelView::DrawLane

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 613 · function

```
int32 UE::Sequencer::SChannelView::DrawLane(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 613–686

```
615 Объявляет — FViewModelPtr Model = WeakModel.Pin();
616 Объявляет — TViewModelPtr<FSequenceModel> Sequence = Model ? Model->FindAncestorOfType<FSequenceModel>() : nullptr;
617 Объявляет — TViewModelPtr<FLinkedOutlinerExtension> Outliner = WeakModel.ImplicitPin();
618 Если (!Sequence || !Outliner)
620   Возвращает LayerId
623 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Outliner->GetLinkedOutlinerItem();
624 Если (!OutlinerItem)
626   Возвращает LayerId
629 Объявляет — FSequencer* Sequencer = Sequence->GetSequencerImpl().Get();
630 Объявляет — FSequencerSelection& Selection = Sequencer->GetSelection();
632 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
636 Объявляет — FLinearColor HighlightColor;
637 Объявляет — bool bDrawHighlight = false;
638 Если (Sequencer->GetSelection().NodeHasSelectedKeysOrSections(OutlinerItem))
640   Записывает в bDrawHighlight значение true
641   Записывает в HighlightColor значение FLinearColor(1.0f, 1.0f, 1.0f, 0.15f)
643 Иначе
643   Если (TViewModelPtr<IHoveredExtension> Hovered = OutlinerItem.ImplicitCast())
645     Если (Hovered->IsHovered())
647       Записывает в bDrawHighlight значение true
648       Записывает в HighlightColor значение FLinearColor(1.0f, 1.0f, 1.0f, 0.05f)
654 Если (bDrawHighlight)
656   Объявляет — static const FName HighlightBrushName("Sequencer.AnimationOutliner.DefaultBorder");
658   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(HighlightBrushName), DrawEffects, HighlightColor )
670 Если (Selection.Outliner.IsSelected(OutlinerItem))
672   Объявляет — static const FName SelectionColorName("SelectionColor");
673   Объявляет — static const FName HighlightBrushName("Sequencer.AnimationOutliner.DefaultBorder");
675   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(HighlightBrushName), DrawEffects, FAppStyle::GetSlateColor(SelectionColorName).GetColor(InWidgetStyle).CopyWithNewOpacity(0.2f) )
685 Возвращает LayerId
```

<a id="sym-1090338"></a>

## UE::Sequencer::SChannelView::GetSection

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 688 · function

```
TViewModelPtr<FSectionModel> UE::Sequencer::SChannelView::GetSection() const
```

AST · строки 688–697

```
690 Объявляет — FViewModelPtr Model = WeakModel.Pin();
691 Если (Model)
693   Объявляет — constexpr bool bIncludeThis = true;
694   Возвращает Model->FindAncestorOfType<FSectionModel>(bIncludeThis)
696 Возвращает nullptr
```

<a id="sym-1090339"></a>

## UE::Sequencer::SChannelView::LegacyGetSequencer

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 699 · function

```
TSharedPtr<FSequencer> UE::Sequencer::SChannelView::LegacyGetSequencer() const
```

AST · строки 699–712

```
701 Объявляет — FViewModelPtr Model = WeakModel.Pin();
702 Если (Model)
704   Объявляет — TViewModelPtr<FSequenceModel> Sequence = Model->FindAncestorOfType<FSequenceModel>();
705   Если (Sequence)
707     Возвращает Sequence->GetSequencerImpl()
710 Вызывает ensureMsgf(false, TEXT("No valid Sequencer exists"))
711 Возвращает nullptr
```

<a id="sym-1090340"></a>

## UE::Sequencer::SChannelView::GetKeysUnderMouse

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 714 · function

```
void UE::Sequencer::SChannelView::GetKeysUnderMouse(const FVector2D & MousePosition,const FGeometry & AllottedGeometry,TArray<FSequencerSelectedKey> & OutKeys) const
```

AST · строки 714–730

```
716 Объявляет — TViewModelPtr<FSectionModel> Section = GetSection();
717 Если (!Section || !KeyRendererCache.IsSet())
719   Завершает вызов без значения
722 Объявляет — const float HalfHeightPx = AllottedGeometry.GetLocalSize().Y*.5f;
723 Объявляет — const FVector2D MousePixel = AllottedGeometry.AbsoluteToLocal(MousePosition);
726 Если (FMath::Abs(MousePixel.Y - HalfHeightPx) <= KeyRendererCache->KeySizePx.Y*.5f)
728   Вызывает GetKeysAtPixelX(MousePixel.X, OutKeys)
```

<a id="sym-1090341"></a>

## UE::Sequencer::SChannelView::GetKeysAtPixelX

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 732 · function

```
void UE::Sequencer::SChannelView::GetKeysAtPixelX(float LocalMousePixelX,TArray<FSequencerSelectedKey> & OutKeys) const
```

AST · строки 732–748

```
734 Объявляет — TViewModelPtr<FSectionModel> Section = GetSection();
735 Объявляет — UMovieSceneSection* SectionObject = Section ? Section->GetSection() : nullptr;
737 Если (!SectionObject)
739   Завершает вызов без значения
743 Объявляет — FTimeToPixel RelativeTimeToPixel = GetRelativeTimeToPixel();
745 Объявляет — TArray<FKeyRenderer::FKeysForModel> Results;
746 Вызывает KeyRenderer.HitTestKeys(RelativeTimeToPixel.PixelToFrame(LocalMousePixelX), Results)
747 Записывает в OutKeys значение KeyRendererResultToSelectedKeys(Results, SectionObject)
```

<a id="sym-1090342"></a>

## UE::Sequencer::SChannelView::CreateKeysUnderMouse

Source/Editor/Sequencer/Private/MVVM/Views/SChannelView.cpp, строка 750 · function

```
void UE::Sequencer::SChannelView::CreateKeysUnderMouse(const FVector2D & MousePosition,const FGeometry & AllottedGeometry,const TSet<FSequencerSelectedKey> & InPressedKeys,TArray<FSequencerSelectedKey> & OutKeys)
```

AST · строки 750–819

```
752 Объявляет — FViewModelPtr Model = WeakModel.Pin();
753 Объявляет — TViewModelPtr<FSectionModel> Section = GetSection();
754 Если (!Section || !Model)
756   Завершает вызов без значения
759 Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
760 Если (!SectionObject)
762   Завершает вызов без значения
765 Если (SectionObject->IsReadOnly())
767   Завершает вызов без значения
770 Объявляет — FTimeToPixel RelativeTimeToPixel = GetRelativeTimeToPixel();
773 Если (InPressedKeys.Num())
775   Вызывает SectionObject->Modify()
778   Объявляет — const FFrameTime TimeFuzz = RelativeTimeToPixel.PixelDeltaToFrame(1.f);
780   Перебор — for (const FSequencerSelectedKey& PressedKey : InPressedKeys)
782     Объявляет — const FFrameNumber CurrentTime = PressedKey.WeakChannel.Pin()->GetKeyArea()->GetKeyTime(PressedKey.KeyHandle);
783     Объявляет — const FKeyHandle NewHandle = PressedKey.WeakChannel.Pin()->GetKeyArea()->DuplicateKey(PressedKey.KeyHandle);
785     Вызывает PressedKey.WeakChannel.Pin()->GetKeyArea()->SetKeyTime(NewHandle, CurrentTime + TimeFuzz.FrameNumber)
786     Вызывает OutKeys.Add(FSequencerSelectedKey(*SectionObject, PressedKey.WeakChannel, NewHandle))
789 Иначе
791   Объявляет — TViewModelPtr<ITrackExtension> TrackModel = Section->FindAncestorOfType<ITrackExtension>();
792   Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = Section->FindAncestorOfType<IObjectBindingExtension>();
794   Объявляет — FVector2D LocalSpaceMousePosition = AllottedGeometry.AbsoluteToLocal(MousePosition);
795   Объявляет — const FFrameTime CurrentTime = RelativeTimeToPixel.PixelToFrame(LocalSpaceMousePosition.X);
797   Объявляет — TArray<TSharedRef<IKeyArea>> ValidKeyAreasUnderCursor;
798   Перебор — for (TViewModelPtr<FChannelModel> Channel : Model->GetDescendantsOfType<FChannelModel>(true))
800     Вызывает ValidKeyAreasUnderCursor.Add(Channel->GetKeyArea().ToSharedRef())
803   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateKeysUnderMouse", "Create keys under mouse"));
804   Объявляет — TArray<FAddKeyResult> Results;
805   Вызывает FAddKeyOperation::FromKeyAreas(TrackModel->GetTrackEditor().Get(), ValidKeyAreasUnderCursor).Commit(CurrentTime.FrameNumber, *LegacyGetSequencer(), &Results)
807   Перебор — for (FAddKeyResult& Result : Results)
809     Перебор — for (TViewModelPtr<FChannelModel> Channel : Model->GetDescendantsOfType<FChannelModel>(true))
811       Если (Channel->GetChannel() == Result.KeyArea->GetChannel().Get())
813         Вызывает OutKeys.Add(FSequencerSelectedKey(*SectionObject, Channel, Result.KeyHandle))
814         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1090343"></a>

## UE::Sequencer::SOutlinerObjectBindingView::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerObjectBindingView.cpp, строка 32 · function

```
void UE::Sequencer::SOutlinerObjectBindingView::Construct(const FArguments & InArgs,TSharedPtr<FObjectBindingModel> InModel,TSharedPtr<FSequencerEditorViewModel> InEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

AST · строки 32–39

```
38 Вызывает SOutlinerItemViewBase::Construct(InArgs, TWeakViewModelPtr<IOutlinerExtension>(InModel), InEditor, InTableRow)
```

<a id="sym-1090344"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 28 · function

```
void UE::Sequencer::SOutlinerTrackColorPicker::Construct(const FArguments & InArgs,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,const TSharedPtr<FEditorViewModel> & EditorViewModel)
```

AST · строки 28–60

```
30 Объявляет — TAttribute<bool> IsEnabled = MakeAttributeLambda( [WeakEditor = TWeakPtr<FEditorViewModel>(EditorViewModel)] { TSharedPtr<FEditorViewModel> EditorPinned = WeakEditor.Pin(); return EditorPinned && !EditorPinned->IsReadOnly(); } );
38 Записывает в WeakOutlinerExtension значение InWeakOutlinerExtension
40 Операция — ChildSlot [ SNew(SButton) .ContentPadding(0) .VAlign(VAlign_Fill) .IsFocusable(false) // Intentionally false so that it's easier to tab to the next numeric input .IsEnabled(IsEnabled) .ButtonStyle(FAppStyle::Get(), "Sequencer.AnimationOutliner.ColorStrip") .OnClicked(this, &SOutlinerTrackColorPicker::OnSetTrackColor) .Content() [ SNew(SBox) .WidthOverride(6.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("WhiteBrush")) .ColorAndOpacity(this, &SOutlinerTrackColorPicker::GetTrackColorTint) ] ] ]
```

<a id="sym-1090345"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::Construct::__anon7fa112190102

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 32 · function

```
UE::Sequencer::SOutlinerTrackColorPicker::Construct::__anon7fa112190102
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — [WeakEditor = TWeakPtr<FEditorViewModel>(EditorViewModel)]
33 Объявляет — TSharedPtr<FEditorViewModel> EditorPinned = WeakEditor.Pin();
34 Возвращает EditorPinned && !EditorPinned->IsReadOnly()
```

<a id="sym-1090346"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnSetTrackColor

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 69 · function

```
FReply UE::Sequencer::SOutlinerTrackColorPicker::OnSetTrackColor()
```

AST · строки 69–85

```
71 Записывает в AnimationOutlinerTreeNode::InitialTrackColor значение GetTrackColorTint().GetSpecifiedColor()
72 Записывает в AnimationOutlinerTreeNode::bFolderPickerWasCancelled значение false
74 Объявляет — FColorPickerArgs PickerArgs;
75 Записывает в PickerArgs.bUseAlpha значение false
76 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
77 Записывает в PickerArgs.InitialColor значение AnimationOutlinerTreeNode::InitialTrackColor
78 Записывает в PickerArgs.ParentWidget значение GetParentWidget()
79 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SOutlinerTrackColorPicker::OnColorPickerPicked)
80 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SOutlinerTrackColorPicker::OnColorPickerClosed)
81 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SOutlinerTrackColorPicker::OnColorPickerCancelled)
83 Вызывает OpenColorPicker(PickerArgs)
84 Возвращает FReply::Handled()
```

<a id="sym-1090347"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerPicked

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 87 · function

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerPicked(FLinearColor NewFolderColor)
```

AST · строки 87–96

```
89 Объявляет — UMovieSceneTrack* Track = GetTrackFromNode();
90 Если (Track)
94   Вызывает Track->SetColorTint(NewFolderColor.ToFColor(true))
```

<a id="sym-1090348"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerClosed

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 98 · function

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 98–115

```
103 Если (!AnimationOutlinerTreeNode::bFolderPickerWasCancelled)
105   Объявляет — UMovieSceneTrack* Track = GetTrackFromNode();
106   Если (Track)
108     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetTrackColor", "Set Track Color"));
109     Объявляет — FSlateColor CurrentColor = GetTrackColorTint();
110     Вызывает Track->SetColorTint(AnimationOutlinerTreeNode::InitialTrackColor.ToFColor(true))
111     Вызывает Track->Modify()
112     Вызывает Track->SetColorTint(CurrentColor.GetSpecifiedColor().ToFColor(true))
```

<a id="sym-1090349"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerCancelled

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 117 · function

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerCancelled(FLinearColor NewFolderColor)
```

AST · строки 117–127

```
119 Записывает в AnimationOutlinerTreeNode::bFolderPickerWasCancelled значение true
122 Объявляет — UMovieSceneTrack* Track = GetTrackFromNode();
123 Если (Track)
125   Вызывает Track->SetColorTint(AnimationOutlinerTreeNode::InitialTrackColor.ToFColor(true))
```

<a id="sym-1090350"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::GetTrackFromNode

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 129 · function

```
UMovieSceneTrack * UE::Sequencer::SOutlinerTrackColorPicker::GetTrackFromNode() const
```

AST · строки 129–145

```
131 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
132 Если (Outliner)
134   Объявляет — constexpr bool bIncludeThis = true;
135   Перебор — for (TSharedPtr<ITrackExtension> TrackExtension : Outliner.AsModel()->GetAncestorsOfType<ITrackExtension>(bIncludeThis))
137     Если (UMovieSceneTrack* Track = TrackExtension->GetTrack())
139       Возвращает Track
144 Возвращает nullptr
```

<a id="sym-1090351"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::GetTrackColorTint

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackColorPicker.cpp, строка 147 · function

```
FSlateColor UE::Sequencer::SOutlinerTrackColorPicker::GetTrackColorTint() const
```

AST · строки 147–156

```
149 Объявляет — UMovieSceneTrack* Track = GetTrackFromNode();
150 Если (Track)
152   Возвращает STrackAreaView::BlendDefaultTrackColor(Track->GetColorTint())
155 Возвращает FLinearColor::Transparent
```

<a id="sym-1090352"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 29 · function

```
void UE::Sequencer::SOutlinerTrackPreserveRatio::Construct(const FArguments & InArgs,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,const TSharedPtr<FEditorViewModel> & EditorViewModel)
```

AST · строки 29–62

```
31 Записывает в WeakOutlinerExtension значение InWeakOutlinerExtension
33 Объявляет — bool bPreserveRatio = false;
34 Вызывает GConfig->GetBool(TEXT("SelectionDetails"), TEXT("PreserveScaleRatio"), bPreserveRatio, GEditorPerProjectIni)
36 Вызывает SetPreserveRatio(bPreserveRatio)
38 Объявляет — TAttribute<bool> IsEnabled = MakeAttributeLambda( [WeakEditor = TWeakPtr<FEditorViewModel>(EditorViewModel)] { TSharedPtr<FEditorViewModel> EditorPinned = WeakEditor.Pin(); return EditorPinned && !EditorPinned->IsReadOnly(); } );
46 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Left) .Visibility(CanPreserveRatio() ? EVisibility::Visible : EVisibility::Hidden) [ SNew(SOutlinerColumnButton) .IsFocusable(false) .IsEnabled(IsEnabled) .IsChecked(this, &SOutlinerTrackPreserveRatio::OnGetPreserveRatio) .ToolTipText(LOCTEXT("PreserveRatioTooltip", "When enabled, all axis values scale together so the object maintains its proportions in all directions.")) .Image(FAppStyle::GetBrush("Icons.Lock")) .UncheckedImage(FAppStyle::GetBrush("Icons.Unlock")) .OnClicked(this, &SOutlinerTrackPreserveRatio::OnSetPreserveRatio) ] ]
```

<a id="sym-1090353"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::Construct::__anon554f56c70102

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 40 · function

```
UE::Sequencer::SOutlinerTrackPreserveRatio::Construct::__anon554f56c70102
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [WeakEditor = TWeakPtr<FEditorViewModel>(EditorViewModel)]
41 Объявляет — TSharedPtr<FEditorViewModel> EditorPinned = WeakEditor.Pin();
42 Возвращает EditorPinned && !EditorPinned->IsReadOnly()
```

<a id="sym-1090354"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::OnGetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 64 · function

```
bool UE::Sequencer::SOutlinerTrackPreserveRatio::OnGetPreserveRatio() const
```

AST · строки 64–84

```
66 Объявляет — bool bPreserveRatio = true;
68 Объявляет — int32 Count = 0;
69 Перебор — for (const FMovieSceneChannelMetaData* ChannelMetaData : GetMetaData())
71   Операция — Count++
72   Если (ChannelMetaData && ChannelMetaData->bPreserveRatio != bPreserveRatio)
74     Записывает в bPreserveRatio значение false
75     Выходит из ближайшего цикла или switch — break;
79 Если (Count > 0)
81   Возвращает bPreserveRatio
83 Возвращает false
```

<a id="sym-1090355"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::OnSetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 86 · function

```
FReply UE::Sequencer::SOutlinerTrackPreserveRatio::OnSetPreserveRatio()
```

AST · строки 86–94

```
88 Объявляет — const bool bPreserveRatio = !OnGetPreserveRatio();
89 Вызывает GConfig->SetBool(TEXT("SelectionDetails"), TEXT("PreserveScaleRatio"), bPreserveRatio, GEditorPerProjectIni)
91 Вызывает SetPreserveRatio(bPreserveRatio)
93 Возвращает FReply::Handled()
```

<a id="sym-1090356"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::GetMetaData

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 96 · function

```
TArray<const FMovieSceneChannelMetaData * > UE::Sequencer::SOutlinerTrackPreserveRatio::GetMetaData() const
```

AST · строки 96–129

```
98 Объявляет — TArray<const FMovieSceneChannelMetaData*> AllChannelMetaData;
100 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = WeakOutlinerExtension.Pin();
101 Если (!Outliner)
103   Возвращает AllChannelMetaData
106 Объявляет — TViewModelPtr<ITrackAreaExtension> TrackArea = Outliner.ImplicitCast();
107 Если (!TrackArea)
109   Возвращает AllChannelMetaData
112 Перебор — for (const FViewModelPtr& TrackAreaModel : TrackArea->GetTrackAreaModelList())
114   Перебор — for (TSharedPtr<FChannelModel> ChannelModel : TrackAreaModel->GetDescendantsOfType<FChannelModel>())
116     Если (TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea())
118       Объявляет — const FMovieSceneChannelHandle& ChannelHandle = KeyArea->GetChannel();
119       Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = ChannelHandle.GetMetaData();
120       Если (ChannelMetaData)
122         Вызывает AllChannelMetaData.Add(ChannelMetaData)
128 Возвращает AllChannelMetaData
```

<a id="sym-1090357"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::SetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 131 · function

```
void UE::Sequencer::SOutlinerTrackPreserveRatio::SetPreserveRatio(bool bInPreserveRatio)
```

AST · строки 131–140

```
133 Перебор — for (const FMovieSceneChannelMetaData* ChannelMetaData : GetMetaData())
135   Если (ChannelMetaData)
137     Записывает в ChannelMetaData->bPreserveRatio значение bInPreserveRatio
```

<a id="sym-1090358"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::CanPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.cpp, строка 142 · function

```
bool UE::Sequencer::SOutlinerTrackPreserveRatio::CanPreserveRatio() const
```

AST · строки 142–152

```
144 Перебор — for (const FMovieSceneChannelMetaData* ChannelMetaData : GetMetaData())
146   Если (ChannelMetaData && ChannelMetaData->bCanPreserveRatio)
148     Возвращает true
151 Возвращает false
```

<a id="sym-1090359"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 21 · function

```
UE::Sequencer::SOutlinerTrackPreserveRatio::SLATE_BEGIN_ARGS(SOutlinerTrackPreserveRatio)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1090360"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::SLATE_END_ARGS

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 22 · prototype

```
UE::Sequencer::SOutlinerTrackPreserveRatio::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1090361"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::OnGetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 29 · prototype

```
bool UE::Sequencer::SOutlinerTrackPreserveRatio::OnGetPreserveRatio() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090354)

Комментарий исходника

```
Whether this button is seto to preserve ratio
```

<a id="sym-1090362"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::OnSetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 32 · prototype

```
FReply UE::Sequencer::SOutlinerTrackPreserveRatio::OnSetPreserveRatio()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090355)

Комментарий исходника

```
Called when the user clicks on the preserve ratio button
```

<a id="sym-1090363"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::GetMetaData

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 35 · prototype

```
TArray<const FMovieSceneChannelMetaData * > UE::Sequencer::SOutlinerTrackPreserveRatio::GetMetaData() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090356)

Комментарий исходника

```
Retrieve the channel metadata for this channel group
```

<a id="sym-1090364"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::SetPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 38 · prototype

```
void UE::Sequencer::SOutlinerTrackPreserveRatio::SetPreserveRatio(bool bInPreserveRatio)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090357)

Комментарий исходника

```
Set the channel meta data to enable/disable preserve ratio
```

<a id="sym-1090365"></a>

## UE::Sequencer::SOutlinerTrackPreserveRatio::CanPreserveRatio

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackPreserveRatio.h, строка 41 · prototype

```
bool UE::Sequencer::SOutlinerTrackPreserveRatio::CanPreserveRatio() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090358)

Комментарий исходника

```
Gets whether any of the channels can preserve ratio
```

<a id="sym-1090366"></a>

## UE::Sequencer::SOutlinerTrackView::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SOutlinerTrackView.cpp, строка 9 · function

```
void UE::Sequencer::SOutlinerTrackView::Construct(const FArguments & InArgs,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,TWeakPtr<FSequencerEditorViewModel> InWeakEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

Передаёт управление SOutlinerItemViewBase::Construct с аргументами InArgs, InWeakOutlinerExtension, InWeakEditor, InTableRow. Сам вызов записан как отдельная инструкция.

AST · строки 9–16

```
15 Вызывает SOutlinerItemViewBase::Construct(InArgs, InWeakOutlinerExtension, InWeakEditor, InTableRow)
```

<a id="sym-1090367"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 33 · function

```
UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_BEGIN_ARGS(SSequencerKeyNavigationButtons)
```

AST · строки 33–33

```
33 Инициализирует — : _Buttons(EKeyNavigationButtons::All)
33 Пустое тело функции.
```

<a id="sym-1090368"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 34 · function

```
UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_ARGUMENT(EKeyNavigationButtons,Buttons)
```

Границы Ctags · строки 34–58

```
39 Записывает в WeakModel значение InModel
40 Записывает в WeakSequencer значение InSequencer
42 Объявляет — ITimeDomainExtension* TimeDomain = InModel->CastThis<ITimeDomainExtension>();
43 Записывает в Domain значение TimeDomain ? TimeDomain->GetDomain() : ETimeDomain::Warped
45 Операция — ChildSlot [ SNew(SKeyNavigationButtons, InModel) .Buttons(InArgs._Buttons) .AddKeyToolTip(FText::Format(LOCTEXT("AddKeyButton", "Add a new key at the current time ({0})"), FSequencerCommands::Get().SetKey->GetInputText())) .PreviousKeyToolTip(FText::Format(LOCTEXT("PreviousKeyButton", "Set the time to the previous key ({0})"), FSequencerCommands::Get().StepToPreviousKey->GetInputText())) .NextKeyToolTip(FText::Format(LOCTEXT("NextKeyButton", "Set the time to the next key ({0})"), FSequencerCommands::Get().StepToNextKey->GetInputText())) .GetNavigatableTimes(this, &SSequencerKeyNavigationButtons::GetNavigatableTimes) .Time(this, &SSequencerKeyNavigationButtons::GetTime) .OnSetTime(this, &SSequencerKeyNavigationButtons::SetTime) .OnAddKey(this, &SSequencerKeyNavigationButtons::HandleAddKey) .IsEnabled_Lambda([this] () { return WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false; }) ]
```

<a id="sym-1090369"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_ARGUMENT::__anonfb89e14d0102

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 56 · function

```
UE::Sequencer::SSequencerKeyNavigationButtons::SLATE_ARGUMENT::__anonfb89e14d0102()
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Возвращает WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false
```

<a id="sym-1090370"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::GetNavigatableTimes

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 60 · function

```
void UE::Sequencer::SSequencerKeyNavigationButtons::GetNavigatableTimes(TArray<FFrameNumber> & NavigatableTimes)
```

AST · строки 60–85

```
62 Объявляет — TSharedPtr<FViewModel> DataModel = WeakModel.Pin();
63 Если (!DataModel)
65   Завершает вызов без значения
68 Объявляет — TSet<TSharedPtr<IKeyArea>> KeyAreas;
69 Вызывает SequencerHelpers::GetAllKeyAreas( DataModel, KeyAreas )
71 Перебор — for ( TSharedPtr<IKeyArea> Keyarea : KeyAreas )
73   Вызывает Keyarea->GetKeyTimes(NavigatableTimes)
76 Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection> > Sections;
77 Вызывает SequencerHelpers::GetAllSections( DataModel, Sections )
78 Перебор — for ( TWeakObjectPtr<UMovieSceneSection> Section : Sections )
80   Если (Section.IsValid())
82     Вызывает Section->GetSnapTimes(NavigatableTimes, true)
```

<a id="sym-1090371"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::GetTime

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 87 · function

```
FFrameTime UE::Sequencer::SSequencerKeyNavigationButtons::GetTime() const
```

AST · строки 87–92

```
89 Возвращает Domain == ETimeDomain::Warped ? WeakSequencer.Pin()->GetLocalTime().Time : WeakSequencer.Pin()->GetUnwarpedLocalTime().Time
```

<a id="sym-1090372"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::SetTime

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 94 · function

```
void UE::Sequencer::SSequencerKeyNavigationButtons::SetTime(FFrameTime InTime)
```

AST · строки 94–101

```
96 Если (Domain == ETimeDomain::Unwarped)
98   Записывает в InTime значение WeakSequencer.Pin()->GetLocalTimeWarpTransform().TransformTime(InTime)
100 Вызывает WeakSequencer.Pin()->SetLocalTime(InTime)
```

<a id="sym-1090373"></a>

## UE::Sequencer::SSequencerKeyNavigationButtons::HandleAddKey

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerKeyNavigationButtons.h, строка 103 · function

```
void UE::Sequencer::SSequencerKeyNavigationButtons::HandleAddKey(FFrameTime Time,TSharedPtr<FViewModel> InModel)
```

AST · строки 103–111

```
105 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
106 Если (InModel && Sequencer)
108   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddKeys", "Add Keys at Current Time"));
109   Вызывает FAddKeyOperation::FromNode(InModel).Commit(Time.RoundToFrame(), *Sequencer)
```

<a id="sym-1090374"></a>

## UE::Sequencer::SSequencerOutlinerViewRow::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerOutlinerView.cpp, строка 20 · function

```
void UE::Sequencer::SSequencerOutlinerViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TWeakViewModelPtr<IOutlinerExtension> InWeakModel,TWeakPtr<FOutlinerViewModel> InWeakOutliner)
```

AST · строки 20–25

```
22 Записывает в WeakOutliner значение InWeakOutliner
24 Вызывает SOutlinerViewRow::Construct(InArgs, OwnerTableView, InWeakModel)
```

<a id="sym-1090375"></a>

## UE::Sequencer::SSequencerOutlinerViewRow::GetBorder

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerOutlinerView.cpp, строка 27 · function

```
const FSlateBrush * UE::Sequencer::SSequencerOutlinerViewRow::GetBorder() const
```

AST · строки 27–69

```
29 Объявляет — const bool bEvenEntryIndex = (IndexInList % 2 == 0);
31 Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = WeakOutliner.Pin();
32 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakModel.Pin();
34 Если (!Outliner || !OutlinerItem)
36   Возвращает SOutlinerViewRow::GetBorder()
40 Если (IsSelected() || IsHighlighted())
42   Возвращает SOutlinerViewRow::GetBorder()
45 Объявляет — EOutlinerSelectionState SelectionState = OutlinerItem->GetSelectionState();
47 Если (EnumHasAnyFlags(SelectionState, EOutlinerSelectionState::SelectedDirectly))
49   Возвращает &Style->ActiveBrush
53 Если (EnumHasAnyFlags(SelectionState, EOutlinerSelectionState::HasSelectedKeys | EOutlinerSelectionState::HasSelectedTrackAreaItems | EOutlinerSelectionState::DescendentHasSelectedTrackAreaItems | EOutlinerSelectionState::DescendentHasSelectedKeys))
55   Возвращает IsHovered() ? (bEvenEntryIndex ? &Style->EvenRowBackgroundHoveredBrush : &Style->OddRowBackgroundHoveredBrush) : &Style->ActiveHighlightedBrush
61 Если (GetIndentLevel() == 0 && !OutlinerItem.AsModel()->IsA<FOutlinerSpacer>())
63   Возвращает IsHovered() ? &Style->ParentRowBackgroundHoveredBrush : &Style->ParentRowBackgroundBrush
68 Возвращает SOutlinerViewRow::GetBorder()
```

<a id="sym-1090376"></a>

## UE::Sequencer::SSequencerOutlinerView::OnGenerateRow

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerOutlinerView.cpp, строка 76 · function

```
TSharedRef<ITableRow> UE::Sequencer::SSequencerOutlinerView::OnGenerateRow(TWeakViewModelPtr<IOutlinerExtension> InWeakModel,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 76–90

```
78 Объявляет — TSharedRef<SOutlinerViewRow> Row = SNew(SSequencerOutlinerViewRow, OwnerTable, InWeakModel, WeakOutliner) .OnDetectDrag(this, &SSequencerOutlinerView::OnDragRow) .OnGetColumnVisibility(this, &SSequencerOutlinerView::IsColumnVisible) .OnGenerateWidgetForColumn(this, &SSequencerOutlinerView::GenerateWidgetForColumn);
84 Если (TViewModelPtr<IOutlinerExtension> ViewModel = InWeakModel.Pin())
86   Вызывает CreateTrackLanesForRow(Row, ViewModel)
89 Возвращает Row
```

<a id="sym-1090377"></a>

## UE::Sequencer::SSequencerOutlinerView::OnGenerateRow

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerOutlinerView.h, строка 14 · prototype

```
TSharedRef<ITableRow> UE::Sequencer::SSequencerOutlinerView::OnGenerateRow(TWeakViewModelPtr<IOutlinerExtension> InWeakModel,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090376)

<a id="sym-1090378"></a>

## UE::Sequencer::SSequencerTrackAreaView::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 26 · function

```
void UE::Sequencer::SSequencerTrackAreaView::Construct(const FArguments & InArgs,TWeakPtr<FTrackAreaViewModel> InWeakViewModel,TSharedRef<ITimeSliderController> InTimeSliderController)
```

AST · строки 26–34

```
28 Записывает в TimeSliderController значение InTimeSliderController
30 Вызывает STrackAreaView::Construct(InArgs, InWeakViewModel)
33 Вызывает InputStack.AddHandler(TimeSliderController.Get())
```

<a id="sym-1090379"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnPaint

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 36 · function

```
int32 UE::Sequencer::SSequencerTrackAreaView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат STrackAreaView::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает STrackAreaView::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1090380"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonDown

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 41 · function

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 41–51

```
43 Объявляет — const TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
44 Если (ViewModel.IsValid() && CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
46   Вызывает ViewModel->SetHotspot(nullptr)
47   Вызывает ViewModel->AttemptToActivateTool(FSequencerEditTool_Selection::Identifier)
50 Возвращает STrackAreaView::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1090381"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonUp

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 53 · function

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат STrackAreaView::OnMouseButtonUp с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает STrackAreaView::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1090382"></a>

## UE::Sequencer::SSequencerTrackAreaView::UpdateHoverStates

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 59 · function

```
void UE::Sequencer::SSequencerTrackAreaView::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 59–78

```
61 Объявляет — const TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
63 Если (ViewModel.IsValid() && CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
65   Вызывает ViewModel->SetHotspot(nullptr)
66   Вызывает ViewModel->AttemptToActivateTool(FSequencerEditTool_Selection::Identifier)
67   Завершает вызов без значения
70 Вызывает STrackAreaView::UpdateHoverStates(MyGeometry, MouseEvent)
72 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = ViewModel ? ViewModel->GetHotspot() : nullptr;
73 Если (!Hotspot && ViewModel)
76   Вызывает ViewModel->AttemptToActivateTool(FSequencerEditTool_Selection::Identifier)
```

<a id="sym-1090383"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnResized

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 80 · function

```
void UE::Sequencer::SSequencerTrackAreaView::OnResized(const FVector2D & OldSize,const FVector2D & NewSize)
```

AST · строки 80–103

```
83 Объявляет — const float Difference = OldSize.X - SizeLastFrame->X;
84 Объявляет — TRange<double> OldRange = TimeSliderController->GetViewRange().GetAnimationTarget();
86 Объявляет — double NewRangeMin = OldRange.GetLowerBoundValue();
87 Объявляет — double NewRangeMax = OldRange.GetUpperBoundValue() + (Difference * OldRange.Size<double>() / SizeLastFrame->X);
89 Объявляет — TRange<double> ClampRange = TimeSliderController->GetClampRange();
91 Если (NewRangeMin < ClampRange.GetLowerBoundValue() || NewRangeMax > ClampRange.GetUpperBoundValue())
93   Объявляет — double NewClampRangeMin = NewRangeMin < ClampRange.GetLowerBoundValue() ? NewRangeMin : ClampRange.GetLowerBoundValue();
94   Объявляет — double NewClampRangeMax = NewRangeMax > ClampRange.GetUpperBoundValue() ? NewRangeMax : ClampRange.GetUpperBoundValue();
96   Вызывает TimeSliderController->SetClampRange(NewClampRangeMin, NewClampRangeMax)
99 Вызывает TimeSliderController->SetViewRange( NewRangeMin, NewRangeMax, EViewRangeInterpolation::Immediate )
```

<a id="sym-1090384"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnDragOver

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 105 · function

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 105–169

```
107 Объявляет — using namespace UE::Sequencer;
109 Объявляет — TSharedPtr<SOutlinerView> Outliner = WeakOutliner.Pin();
111 Объявляет — TViewModelPtr<IOutlinerExtension> DroppedItem = Outliner->HitTestNode(MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()).Y);
112 Если (DroppedItem && DroppedItem.AsModel()->IsA<FOutlinerSpacer>())
114   Записывает в DroppedItem значение nullptr
117 Записывает в WeakDroppedItem значение DroppedItem
119 Записывает в bAllowDrop значение false
120 Вызывает DropFrameRange.Reset()
122 Объявляет — TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
123 Объявляет — FSequencerEditorViewModel* EditorViewModel = ViewModel->GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
124 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
126 Если (Sequencer && DroppedItem)
128   Объявляет — TSharedPtr<ITrackExtension> TrackDestination = DroppedItem.ImplicitCast();
129   Объявляет — TSharedPtr<ITrackRowExtension> TrackRowDestination = DroppedItem.ImplicitCast();
130   Если (TrackDestination || TrackRowDestination)
132     Объявляет — UMovieSceneTrack* Track = TrackDestination ? TrackDestination->GetTrack() : TrackRowDestination->GetParentTrack();
133     Объявляет — const int32 TrackRow = TrackRowDestination ? TrackRowDestination->GetRowIndex() : 0;
135     Объявляет — TSharedPtr<IObjectBindingExtension> BindingExtension = DroppedItem.AsModel()->FindAncestorOfType<IObjectBindingExtension>();
136     Объявляет — FGuid ObjectBinding = BindingExtension ? BindingExtension->GetObjectGuid() : FGuid();
139     Объявляет — const TArray<TSharedPtr<ISequencerTrackEditor>>& TrackEditors = Sequencer->GetTrackEditors();
141     Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
142     Объявляет — FFrameNumber DropFrameNumber = TimeToPixel->PixelToFrame(LocalPos.X).FrameNumber;
143     Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
145       Записывает в DropFrameNumber значение FFrameRate::Snap(DropFrameNumber, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate()).FrameNumber
149     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
151       Записывает в DropFrameNumber значение Sequencer->GetLocalTime().Time.FrameNumber
154     Объявляет — FSequencerDragDropParams DragDropParams(Track, TrackRow, ObjectBinding, DropFrameNumber, TRange<FFrameNumber>());
156     Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : TrackEditors)
158       Если (TrackEditor->OnAllowDrop(DragDropEvent, DragDropParams))
160         Записывает в bAllowDrop значение true
161         Записывает в DropFrameRange значение DragDropParams.FrameRange
162         Возвращает FReply::Handled()
168 Возвращает SPanel::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1090385"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnDrop

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.cpp, строка 171 · function

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 171–225

```
173 Записывает в WeakDroppedItem значение WeakOutliner.Pin()->HitTestNode(MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()).Y)
174 Объявляет — TSharedPtr<FViewModel> DroppedItem = WeakDroppedItem.Pin();
176 Объявляет — TSharedPtr<FTrackAreaViewModel> ViewModel = WeakViewModel.Pin();
177 Объявляет — FSequencerEditorViewModel* EditorViewModel = ViewModel->GetEditor()->CastThisChecked<FSequencerEditorViewModel>();
178 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
180 Если (Sequencer && DroppedItem)
182   Объявляет — ITrackExtension* TrackDestination = DroppedItem->CastThis<ITrackExtension>();
183   Объявляет — ITrackRowExtension* TrackRowDestination = DroppedItem->CastThis<ITrackRowExtension>();
184   Если (TrackDestination || TrackRowDestination)
186     Объявляет — UMovieSceneTrack* Track = TrackDestination ? TrackDestination->GetTrack() : TrackRowDestination->GetParentTrack();
187     Объявляет — const int32 TrackRow = TrackRowDestination ? TrackRowDestination->GetRowIndex() : 0;
189     Объявляет — TSharedPtr<IObjectBindingExtension> BindingExtension = DroppedItem->FindAncestorOfType<IObjectBindingExtension>();
190     Объявляет — FGuid ObjectBinding = BindingExtension ? BindingExtension->GetObjectGuid() : FGuid();
193     Объявляет — const TArray<TSharedPtr<ISequencerTrackEditor>>& TrackEditors = Sequencer->GetTrackEditors();
195     Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
196     Объявляет — FFrameNumber DropFrameNumber = TimeToPixel->PixelToFrame(LocalPos.X).FrameNumber;
197     Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
199       Записывает в DropFrameNumber значение FFrameRate::Snap(DropFrameNumber, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate()).FrameNumber
203     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
205       Записывает в DropFrameNumber значение Sequencer->GetLocalTime().Time.FrameNumber
208     Объявляет — FSequencerDragDropParams DragDropParams(Track, TrackRow, ObjectBinding, DropFrameNumber, TRange<FFrameNumber>());
210     Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : TrackEditors)
212       Если (TrackEditor->OnAllowDrop(DragDropEvent, DragDropParams))
214         Записывает в WeakDroppedItem значение nullptr
216         Возвращает TrackEditor->OnDrop(DragDropEvent, DragDropParams)
222 Записывает в WeakDroppedItem значение nullptr
224 Возвращает SPanel::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-1090386"></a>

## UE::Sequencer::SSequencerTrackAreaView::Construct

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 20 · prototype

```
void UE::Sequencer::SSequencerTrackAreaView::Construct(const FArguments & InArgs,TWeakPtr<FTrackAreaViewModel> InWeakViewModel,TSharedRef<ITimeSliderController> InTimeSliderController)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090378)

<a id="sym-1090387"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnPaint

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 23 · prototype

```
int32 UE::Sequencer::SSequencerTrackAreaView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090379)

Комментарий исходника

```
~ SWidget
```

<a id="sym-1090388"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonDown

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 24 · prototype

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090380)

<a id="sym-1090389"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonUp

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 25 · prototype

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090381)

<a id="sym-1090390"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnDragOver

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 26 · prototype

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090384)

<a id="sym-1090391"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnDrop

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 27 · prototype

```
FReply UE::Sequencer::SSequencerTrackAreaView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090385)

<a id="sym-1090392"></a>

## UE::Sequencer::SSequencerTrackAreaView::OnResized

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 30 · prototype

```
void UE::Sequencer::SSequencerTrackAreaView::OnResized(const FVector2D & OldSize,const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090383)

Комментарий исходника

```
~ STrackAreaView
```

<a id="sym-1090393"></a>

## UE::Sequencer::SSequencerTrackAreaView::UpdateHoverStates

Source/Editor/Sequencer/Private/MVVM/Views/SSequencerTrackAreaView.h, строка 31 · prototype

```
void UE::Sequencer::SSequencerTrackAreaView::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090382)

<a id="sym-1090394"></a>

## FCurveChannelSectionSidebarExtension::FCurveChannelSectionSidebarExtension

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 34 · function

```
FCurveChannelSectionSidebarExtension::FCurveChannelSectionSidebarExtension(const TWeakPtr<ISequencer> & InWeakSequencer)
```

AST · строки 34–37

```
35 Инициализирует — : WeakSequencer(InWeakSequencer)
36 Пустое тело функции.
```

<a id="sym-1090395"></a>

## FCurveChannelSectionSidebarExtension::AddSections

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 39 · function

```
void FCurveChannelSectionSidebarExtension::AddSections(const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

AST · строки 39–42

```
41 Записывает в WeakSections значение TSet(InWeakSections)
```

<a id="sym-1090396"></a>

## FCurveChannelSectionSidebarExtension::ExtendMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 44 · function

```
TSharedPtr<ISidebarChannelExtension> FCurveChannelSectionSidebarExtension::ExtendMenu(FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает SharedThis(this)
```

<a id="sym-1090397"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 49 · function

```
void FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 49–181

```
51 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
52 Если (!Sequencer)
54   Завершает вызов без значения
57 Вызывает MenuBuilder.BeginSection(TEXT("DisplayOptions"), LOCTEXT("DisplayOptionsTooltip", "Display Options"))
59 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleShowCurve", "Show Curve"), LOCTEXT("ToggleShowCurveTooltip", "Toggle showing the curve in the track area"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FCurveChannelSectionSidebarExtension::ToggleShowCurve), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FCurveChannelSectionSidebarExtension::IsShowCurve) ), NAME_None, EUserInterfaceActionType::ToggleButton )
72 Объявляет — FString KeyAreaName;
73 Объявляет — TArray<const IKeyArea*> SelectedKeyAreas;
74 Вызывает Sequencer->GetSelectedKeyAreas(SelectedKeyAreas)
75 Перебор — for (const IKeyArea* KeyArea : SelectedKeyAreas)
77   Если (KeyArea)
79     Записывает в KeyAreaName значение KeyArea->GetName().ToString()
80     Выходит из ближайшего цикла или switch — break;
84 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleKeyAreaCurveNormalized", "Key Area Curve Normalized"), LOCTEXT("ToggleKeyAreaCurveNormalizedTooltip", "Toggle showing the curve in the track area as normalized"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FCurveChannelSectionSidebarExtension::OnKeyAreaCurveNormalized, KeyAreaName), FCanExecuteAction::CreateSP(this, &FCurveChannelSectionSidebarExtension::IsAnyShowCurve), FIsActionChecked::CreateSP(this, &FCurveChannelSectionSidebarExtension::GetKeyAreaCurveNormalized, KeyAreaName) ), NAME_None, EUserInterfaceActionType::ToggleButton)
96 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) .IsEnabled_Lambda([this, KeyAreaName]() { if (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { return IsAnyShowCurve() && Sequencer->GetSequencerSettings()->HasKeyAreaCurveExtents(KeyAreaName); } return false; }) [ SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>(TEXT("Sequencer.HyperlinkSpinBox"))) .Value(this, &FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMin, KeyAreaName) .OnValueChanged(this, &FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMinChanged, KeyAreaName) .OnValueCommitted_Lambda([this, KeyAreaName](const double InNewValue, const ETextCommit::Type InCommitType) { OnKeyAreaCurveMinChanged(InNewValue, KeyAreaName); }) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) .IsEnabled_Lambda([this, KeyAreaName]() { if (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { return IsAnyShowCurve() && Sequencer->GetSequencerSettings()->HasKeyAreaCurveExtents(KeyAreaName); } return false; }) [ SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>(TEXT("Sequencer.HyperlinkSpinBox"))) .Value(this, &FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMax, KeyAreaName) .OnValueChanged(this, &FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMaxChanged, KeyAreaName) .OnValueCommitted_Lambda([this, KeyAreaName](const double InNewValue, const ETextCommit::Type InCommitType) { OnKeyAreaCurveMaxChanged(InNewValue, KeyAreaName); }) ] ], LOCTEXT("KeyAreaCurveRangeText", "Key Area Curve Range") )
153 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<int32>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>(TEXT("Sequencer.HyperlinkSpinBox"))) .MinValue(15) .MaxValue(300) .Value(this, &FCurveChannelSectionSidebarExtension::GetKeyAreaHeight) .OnValueChanged(this, &FCurveChannelSectionSidebarExtension::OnKeyAreaHeightChanged) .OnValueCommitted_Lambda([this](const int32 InValue, const ETextCommit::Type InCommitType) { OnKeyAreaHeightChanged(InValue); }) ] ], LOCTEXT("KeyAreaHeightText", "Key Area Height") )
180 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090398"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910102

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 108 · function

```
FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910102()
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [this, KeyAreaName]
109 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
111   Возвращает IsAnyShowCurve() && Sequencer->GetSequencerSettings()->HasKeyAreaCurveExtents(KeyAreaName)
113 Возвращает false
```

<a id="sym-1090399"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910202

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 121 · function

```
FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910202(const double InNewValue, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [this, KeyAreaName]
122 Вызывает OnKeyAreaCurveMinChanged(InNewValue, KeyAreaName)
```

<a id="sym-1090400"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910302

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 132 · function

```
FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910302()
```

Лямбда AST · строки 132–138

```
131 Захват лямбды — [this, KeyAreaName]
133 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
135   Возвращает IsAnyShowCurve() && Sequencer->GetSequencerSettings()->HasKeyAreaCurveExtents(KeyAreaName)
137 Возвращает false
```

<a id="sym-1090401"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910402

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 145 · function

```
FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910402(const double InNewValue, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this, KeyAreaName]
146 Вызывает OnKeyAreaCurveMaxChanged(InNewValue, KeyAreaName)
```

<a id="sym-1090402"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910502

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 172 · function

```
FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu::__anon4c1746910502(const int32 InValue, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Вызывает OnKeyAreaHeightChanged(InValue)
```

<a id="sym-1090403"></a>

## FCurveChannelSectionSidebarExtension::AddExtrapolationMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 183 · function

```
void FCurveChannelSectionSidebarExtension::AddExtrapolationMenu(FMenuBuilder & MenuBuilder,const bool bInPreInfinity)
```

AST · строки 183–244

```
185 Объявляет — auto CreateUIAction = [this, bInPreInfinity](const ERichCurveExtrapolation InExtrapolation) { return FUIAction( FExecuteAction::CreateSP(this, &FCurveChannelSectionSidebarExtension::SetExtrapolationMode, InExtrapolation, bInPreInfinity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected, InExtrapolation, bInPreInfinity) ); };
194 Если (bInPreInfinity)
196   Вызывает MenuBuilder.BeginSection(TEXT("PreInfinityExtrapolation"), LOCTEXT("SetPreInfinityExtrapolation", "Pre-Infinity"))
198 Иначе
200   Вызывает MenuBuilder.BeginSection(TEXT("PostInfinityExtrapolation"), LOCTEXT("SetPostInfinityExtrapolation", "Post-Infinity"))
203 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapConstant", "Constant"), LOCTEXT("SetExtrapConstantTooltip", "Set extrapolation constant"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor.SetPreInfinityExtrapConstant")), CreateUIAction(RCCE_Constant), NAME_None, EUserInterfaceActionType::RadioButton)
211 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapCycle", "Cycle"), LOCTEXT("SetExtrapCycleTooltip", "Set extrapolation cycle"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor.SetPreInfinityExtrapCycle")), CreateUIAction(RCCE_Cycle), NAME_None, EUserInterfaceActionType::RadioButton)
219 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapCycleWithOffset", "Cycle with Offset"), LOCTEXT("SetExtrapCycleWithOffsetTooltip", "Set extrapolation cycle with offset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor.SetPreInfinityExtrapCycleWithOffset")), CreateUIAction(RCCE_CycleWithOffset), NAME_None, EUserInterfaceActionType::RadioButton)
227 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapLinear", "Linear"), LOCTEXT("SetExtrapLinearTooltip", "Set extrapolation linear"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor.SetPreInfinityExtrapLinear")), CreateUIAction(RCCE_Linear), NAME_None, EUserInterfaceActionType::RadioButton)
235 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapOscillate", "Oscillate"), LOCTEXT("SetExtrapOscillateTooltip", "Set extrapolation oscillate"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCurveEditor.SetPreInfinityExtrapOscillate")), CreateUIAction(RCCE_Oscillate), NAME_None, EUserInterfaceActionType::RadioButton)
243 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090404"></a>

## FCurveChannelSectionSidebarExtension::AddExtrapolationMenu::__anon4c1746910602

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 186 · function

```
FCurveChannelSectionSidebarExtension::AddExtrapolationMenu::__anon4c1746910602(const ERichCurveExtrapolation InExtrapolation)
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — [this, bInPreInfinity]
187 Возвращает FUIAction( FExecuteAction::CreateSP(this, &FCurveChannelSectionSidebarExtension::SetExtrapolationMode, InExtrapolation, bInPreInfinity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected, InExtrapolation, bInPreInfinity) )
```

<a id="sym-1090405"></a>

## FCurveChannelSectionSidebarExtension::GetChannels

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 246 · function

```
void FCurveChannelSectionSidebarExtension::GetChannels(TArray<FMovieSceneFloatChannel * > & FloatChannels,TArray<FMovieSceneDoubleChannel * > & DoubleChannels,TArray<FMovieSceneIntegerChannel * > & IntegerChannels,TArray<FMovieSceneBoolChannel * > & BoolChannels,TArray<FMovieSceneByteChannel * > & ByteChannels) const
```

AST · строки 246–320

```
250 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
251 Если (!Sequencer)
253   Завершает вызов без значения
257 Объявляет — TArray<const IKeyArea*> KeyAreas;
258 Вызывает Sequencer->GetSelectedKeyAreas(KeyAreas)
259 Перебор — for (const IKeyArea* const KeyArea : KeyAreas)
261   Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
262   Если (Handle.GetChannelTypeName() == FMovieSceneFloatChannel::StaticStruct()->GetFName())
264     Объявляет — FMovieSceneFloatChannel* const Channel = static_cast<FMovieSceneFloatChannel*>(Handle.Get());
265     Вызывает FloatChannels.Add(Channel)
267   Иначе
267     Если (Handle.GetChannelTypeName() == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
269       Объявляет — FMovieSceneDoubleChannel* const Channel = static_cast<FMovieSceneDoubleChannel*>(Handle.Get());
270       Вызывает DoubleChannels.Add(Channel)
272     Иначе
272       Если (Handle.GetChannelTypeName() == FMovieSceneIntegerChannel::StaticStruct()->GetFName())
274         Объявляет — FMovieSceneIntegerChannel* const Channel = static_cast<FMovieSceneIntegerChannel*>(Handle.Get());
275         Вызывает IntegerChannels.Add(Channel)
277       Иначе
277         Если (Handle.GetChannelTypeName() == FMovieSceneBoolChannel::StaticStruct()->GetFName())
279           Объявляет — FMovieSceneBoolChannel* const Channel = static_cast<FMovieSceneBoolChannel*>(Handle.Get());
280           Вызывает BoolChannels.Add(Channel)
282         Иначе
282           Если (Handle.GetChannelTypeName() == FMovieSceneByteChannel::StaticStruct()->GetFName())
284             Объявляет — FMovieSceneByteChannel* const Channel = static_cast<FMovieSceneByteChannel*>(Handle.Get());
285             Вызывает ByteChannels.Add(Channel)
290 Если (FloatChannels.Num() + DoubleChannels.Num() + IntegerChannels.Num() + BoolChannels.Num() + ByteChannels.Num() == 0)
292   Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
294     Если (const UMovieSceneSection* const Section = WeakSection.Get())
296       Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
297       Перебор — for (FMovieSceneFloatChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
299         Вызывает FloatChannels.Add(Channel)
301       Перебор — for (FMovieSceneDoubleChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
303         Вызывает DoubleChannels.Add(Channel)
305       Перебор — for (FMovieSceneIntegerChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneIntegerChannel>())
307         Вызывает IntegerChannels.Add(Channel)
309       Перебор — for (FMovieSceneBoolChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneBoolChannel>())
311         Вызывает BoolChannels.Add(Channel)
313       Перебор — for (FMovieSceneByteChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneByteChannel>())
315         Вызывает ByteChannels.Add(Channel)
```

<a id="sym-1090406"></a>

## FCurveChannelSectionSidebarExtension::SetExtrapolationMode

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 322 · function

```
void FCurveChannelSectionSidebarExtension::SetExtrapolationMode(const ERichCurveExtrapolation InExtrapolation,const bool bInPreInfinity)
```

AST · строки 322–394

```
324 Объявляет — TArray<FMovieSceneFloatChannel*> FloatChannels;
325 Объявляет — TArray<FMovieSceneDoubleChannel*> DoubleChannels;
326 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
327 Объявляет — TArray<FMovieSceneBoolChannel*> BoolChannels;
328 Объявляет — TArray<FMovieSceneByteChannel*> ByteChannels;
330 Вызывает GetChannels(FloatChannels, DoubleChannels, IntegerChannels, BoolChannels, ByteChannels)
332 Если (FloatChannels.Num() + DoubleChannels.Num() + IntegerChannels.Num() + BoolChannels.Num() + ByteChannels.Num() == 0)
334   Завершает вызов без значения
337 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetExtrapolationMode_Transaction", "Set Extrapolation Mode"));
339 Объявляет — bool bAnythingChanged = false;
342 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
344   Объявляет — UMovieSceneSection* const Section = WeakSection.Get();
345   Если (IsValid(Section))
347     Вызывает Section->Modify()
352 Перебор — for (FMovieSceneFloatChannel* const Channel : FloatChannels)
354   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
355   Записывает в DestExtrap значение InExtrapolation
356   Записывает в bAnythingChanged значение true
358 Перебор — for (FMovieSceneDoubleChannel* const Channel : DoubleChannels)
360   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
361   Записывает в DestExtrap значение InExtrapolation
362   Записывает в bAnythingChanged значение true
364 Перебор — for (FMovieSceneIntegerChannel* const Channel : IntegerChannels)
366   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
367   Записывает в DestExtrap значение InExtrapolation
368   Записывает в bAnythingChanged значение true
370 Перебор — for (FMovieSceneBoolChannel* const Channel : BoolChannels)
372   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
373   Записывает в DestExtrap значение InExtrapolation
374   Записывает в bAnythingChanged значение true
376 Перебор — for (FMovieSceneByteChannel* const Channel : ByteChannels)
378   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
379   Записывает в DestExtrap значение InExtrapolation
380   Записывает в bAnythingChanged значение true
383 Если (bAnythingChanged)
385   Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
387     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
390 Иначе
392   Вызывает Transaction.Cancel()
```

<a id="sym-1090407"></a>

## FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 396 · function

```
bool FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected(const ERichCurveExtrapolation InExtrapolation,const bool bInPreInfinity) const
```

AST · строки 396–448

```
398 Объявляет — TArray<FMovieSceneFloatChannel*> FloatChannels;
399 Объявляет — TArray<FMovieSceneDoubleChannel*> DoubleChannels;
400 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
401 Объявляет — TArray<FMovieSceneBoolChannel*> BoolChannels;
402 Объявляет — TArray<FMovieSceneByteChannel*> ByteChannels;
404 Вызывает GetChannels(FloatChannels, DoubleChannels, IntegerChannels, BoolChannels, ByteChannels)
406 Перебор — for (FMovieSceneFloatChannel* const Channel : FloatChannels)
408   Объявляет — const ERichCurveExtrapolation SourceExtrapolation = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
409   Если (SourceExtrapolation != InExtrapolation)
411     Возвращает false
414 Перебор — for (FMovieSceneDoubleChannel* const Channel : DoubleChannels)
416   Объявляет — const ERichCurveExtrapolation SourceExtrapolation = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
417   Если (SourceExtrapolation != InExtrapolation)
419     Возвращает false
422 Перебор — for (FMovieSceneIntegerChannel* const Channel : IntegerChannels)
424   Объявляет — const ERichCurveExtrapolation SourceExtrapolation = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
425   Если (SourceExtrapolation != InExtrapolation)
427     Возвращает false
430 Перебор — for (FMovieSceneBoolChannel* const Channel : BoolChannels)
432   Объявляет — const ERichCurveExtrapolation SourceExtrapolation = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
433   Если (SourceExtrapolation != InExtrapolation)
435     Возвращает false
438 Перебор — for (FMovieSceneByteChannel* const Channel : ByteChannels)
440   Объявляет — const ERichCurveExtrapolation SourceExtrapolation = bInPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
441   Если (SourceExtrapolation != InExtrapolation)
443     Возвращает false
447 Возвращает true
```

<a id="sym-1090408"></a>

## FCurveChannelSectionSidebarExtension::ToggleShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 450 · function

```
void FCurveChannelSectionSidebarExtension::ToggleShowCurve()
```

AST · строки 450–500

```
452 Объявляет — const ECheckBoxState CurrentState = IsShowCurve();
453 Объявляет — const bool bShowCurve = (CurrentState != ECheckBoxState::Checked);
455 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleShowCurve_Transaction", "Toggle Show Curve"));
457 Объявляет — bool bAnythingChanged = false;
460 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
462   Объявляет — UMovieSceneSection* const Section = WeakSection.Get();
463   Если (IsValid(Section))
465     Вызывает Section->Modify()
470 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
472   Если (const UMovieSceneSection* const Section = WeakSection.Get())
474     Объявляет — const FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
476     Перебор — for (FMovieSceneFloatChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
478       Если (Channel)
480         Вызывает Channel->SetShowCurve(bShowCurve)
481         Записывает в bAnythingChanged значение true
485     Перебор — for (FMovieSceneDoubleChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
487       Если (Channel)
489         Вызывает Channel->SetShowCurve(bShowCurve)
490         Записывает в bAnythingChanged значение true
496 Если (!bAnythingChanged)
498   Вызывает Transaction.Cancel()
```

<a id="sym-1090409"></a>

## FCurveChannelSectionSidebarExtension::IsShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 502 · function

```
ECheckBoxState FCurveChannelSectionSidebarExtension::IsShowCurve() const
```

AST · строки 502–538

```
504 Объявляет — int32 NumShowedAndHidden[2] = { 0, 0 };
505 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
507   Если (const UMovieSceneSection* const Section = WeakSection.Get())
509     Объявляет — const FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
511     Перебор — for (FMovieSceneFloatChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
513       Если (Channel)
515         Операция — NumShowedAndHidden[Channel->GetShowCurve() ? 0 : 1]++
519     Перебор — for (FMovieSceneDoubleChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
521       Если (Channel)
523         Операция — NumShowedAndHidden[Channel->GetShowCurve() ? 0 : 1]++
529 Если (NumShowedAndHidden[0] == 0 && NumShowedAndHidden[1] > 0)
531   Возвращает ECheckBoxState::Unchecked
533 Иначе
533   Если (NumShowedAndHidden[0] > 0 && NumShowedAndHidden[1] == 0)
535     Возвращает ECheckBoxState::Checked
537 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1090410"></a>

## FCurveChannelSectionSidebarExtension::IsAnyShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 540 · function

```
bool FCurveChannelSectionSidebarExtension::IsAnyShowCurve() const
```

AST · строки 540–568

```
542 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
544   Объявляет — const UMovieSceneSection* const Section = WeakSection.Get();
545   Если (IsValid(Section))
547     Объявляет — const FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
549     Перебор — for (const FMovieSceneFloatChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
551       Если (Channel && Channel->GetShowCurve())
553         Возвращает true
557     Перебор — for (const FMovieSceneDoubleChannel* const Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
559       Если (Channel && Channel->GetShowCurve())
561         Возвращает true
567 Возвращает false
```

<a id="sym-1090411"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaHeight

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 570 · function

```
int32 FCurveChannelSectionSidebarExtension::GetKeyAreaHeight() const
```

AST · строки 570–577

```
572 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
574   Возвращает (int32)Sequencer->GetSequencerSettings()->GetKeyAreaHeightWithCurves()
576 Возвращает 0
```

<a id="sym-1090412"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaHeightChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 579 · function

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaHeightChanged(const int32 InNewValue)
```

AST · строки 579–586

```
581 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
582 Если (IsValid(SequencerSettings))
584   Вызывает SequencerSettings->SetKeyAreaHeightWithCurves((float)InNewValue)
```

<a id="sym-1090413"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveNormalized

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 588 · function

```
bool FCurveChannelSectionSidebarExtension::GetKeyAreaCurveNormalized(const FString InKeyAreaName) const
```

AST · строки 588–596

```
590 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
591 Если (!IsValid(SequencerSettings))
593   Возвращает !SequencerSettings->HasKeyAreaCurveExtents(InKeyAreaName)
595 Возвращает false
```

<a id="sym-1090414"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveNormalized

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 598 · function

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveNormalized(const FString InKeyAreaName)
```

AST · строки 598–615

```
600 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
601 Если (!IsValid(SequencerSettings))
603   Завершает вызов без значения
606 Если (SequencerSettings->HasKeyAreaCurveExtents(InKeyAreaName))
608   Вызывает SequencerSettings->RemoveKeyAreaCurveExtents(InKeyAreaName)
610 Иначе
613   Вызывает SequencerSettings->SetKeyAreaCurveExtents(InKeyAreaName, 0.f, 6.f)
```

<a id="sym-1090415"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMin

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 617 · function

```
double FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMin(const FString InKeyAreaName) const
```

AST · строки 617–630

```
619 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
620 Если (!IsValid(SequencerSettings))
622   Возвращает 0.0
625 Объявляет — double CurveMin = 0.f;
626 Объявляет — double CurveMax = 0.f;
627 Вызывает SequencerSettings->GetKeyAreaCurveExtents(InKeyAreaName, CurveMin, CurveMax)
629 Возвращает CurveMin
```

<a id="sym-1090416"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMinChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 632 · function

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMinChanged(const double InNewValue,const FString InKeyAreaName)
```

AST · строки 632–645

```
634 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
635 Если (!IsValid(SequencerSettings))
637   Завершает вызов без значения
640 Объявляет — double CurveMin = 0.f;
641 Объявляет — double CurveMax = 0.f;
642 Вызывает SequencerSettings->GetKeyAreaCurveExtents(InKeyAreaName, CurveMin, CurveMax)
644 Вызывает SequencerSettings->SetKeyAreaCurveExtents(InKeyAreaName, InNewValue, CurveMax)
```

<a id="sym-1090417"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMax

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 647 · function

```
double FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMax(const FString InKeyAreaName) const
```

AST · строки 647–660

```
649 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
650 Если (!IsValid(SequencerSettings))
652   Возвращает 0.0
655 Объявляет — double CurveMin = 0.f;
656 Объявляет — double CurveMax = 0.f;
657 Вызывает SequencerSettings->GetKeyAreaCurveExtents(InKeyAreaName, CurveMin, CurveMax)
659 Возвращает CurveMax
```

<a id="sym-1090418"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMaxChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 662 · function

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMaxChanged(const double InNewValue,const FString InKeyAreaName)
```

AST · строки 662–675

```
664 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
665 Если (!IsValid(SequencerSettings))
667   Завершает вызов без значения
670 Объявляет — double CurveMin = 0.f;
671 Объявляет — double CurveMax = 0.f;
672 Вызывает SequencerSettings->GetKeyAreaCurveExtents(InKeyAreaName, CurveMin, CurveMax)
674 Вызывает SequencerSettings->SetKeyAreaCurveExtents(InKeyAreaName, CurveMin, InNewValue)
```

<a id="sym-1090419"></a>

## FCurveChannelSectionSidebarExtension::GetSequencerSettings

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.cpp, строка 677 · function

```
USequencerSettings * FCurveChannelSectionSidebarExtension::GetSequencerSettings() const
```

AST · строки 677–684

```
679 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
681   Возвращает Sequencer->GetSequencerSettings()
683 Возвращает nullptr
```

<a id="sym-1090420"></a>

## FCurveChannelSectionSidebarExtension::FCurveChannelSectionSidebarExtension

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 18 · prototype

```
FCurveChannelSectionSidebarExtension::FCurveChannelSectionSidebarExtension(const TWeakPtr<ISequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090394)

<a id="sym-1090421"></a>

## FCurveChannelSectionSidebarExtension::~FCurveChannelSectionSidebarExtension

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 19 · prototype

```
FCurveChannelSectionSidebarExtension::~FCurveChannelSectionSidebarExtension()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1090422"></a>

## FCurveChannelSectionSidebarExtension::AddSections

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 21 · prototype

```
void FCurveChannelSectionSidebarExtension::AddSections(const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090395)

<a id="sym-1090423"></a>

## FCurveChannelSectionSidebarExtension::ExtendMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 23 · prototype

```
TSharedPtr<ISidebarChannelExtension> FCurveChannelSectionSidebarExtension::ExtendMenu(FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090396)

<a id="sym-1090424"></a>

## FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 26 · prototype

```
void FCurveChannelSectionSidebarExtension::AddDisplayOptionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090397)

<a id="sym-1090425"></a>

## FCurveChannelSectionSidebarExtension::AddExtrapolationMenu

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 27 · prototype

```
void FCurveChannelSectionSidebarExtension::AddExtrapolationMenu(FMenuBuilder & MenuBuilder,const bool bInPreInfinity)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090403)

<a id="sym-1090426"></a>

## FCurveChannelSectionSidebarExtension::GetChannels

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 29 · prototype

```
void FCurveChannelSectionSidebarExtension::GetChannels(TArray<FMovieSceneFloatChannel * > & FloatChannels,TArray<FMovieSceneDoubleChannel * > & DoubleChannels,TArray<FMovieSceneIntegerChannel * > & IntegerChannels,TArray<FMovieSceneBoolChannel * > & BoolChannels,TArray<FMovieSceneByteChannel * > & ByteChannels) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090405)

<a id="sym-1090427"></a>

## FCurveChannelSectionSidebarExtension::SetExtrapolationMode

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 33 · prototype

```
void FCurveChannelSectionSidebarExtension::SetExtrapolationMode(const ERichCurveExtrapolation InExtrapolation,const bool bInPreInfinity)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090406)

<a id="sym-1090428"></a>

## FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 34 · prototype

```
bool FCurveChannelSectionSidebarExtension::IsExtrapolationModeSelected(const ERichCurveExtrapolation InExtrapolation,const bool bInPreInfinity) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090407)

<a id="sym-1090429"></a>

## FCurveChannelSectionSidebarExtension::ToggleShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 36 · prototype

```
void FCurveChannelSectionSidebarExtension::ToggleShowCurve()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090408)

<a id="sym-1090430"></a>

## FCurveChannelSectionSidebarExtension::IsShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 37 · prototype

```
ECheckBoxState FCurveChannelSectionSidebarExtension::IsShowCurve() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090409)

<a id="sym-1090431"></a>

## FCurveChannelSectionSidebarExtension::IsAnyShowCurve

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 38 · prototype

```
bool FCurveChannelSectionSidebarExtension::IsAnyShowCurve() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090410)

<a id="sym-1090432"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaHeight

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 40 · prototype

```
int32 FCurveChannelSectionSidebarExtension::GetKeyAreaHeight() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090411)

<a id="sym-1090433"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaHeightChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 41 · prototype

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaHeightChanged(const int32 InNewValue)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090412)

<a id="sym-1090434"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveNormalized

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 43 · prototype

```
bool FCurveChannelSectionSidebarExtension::GetKeyAreaCurveNormalized(const FString InKeyAreaName) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090413)

<a id="sym-1090435"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveNormalized

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 44 · prototype

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveNormalized(const FString InKeyAreaName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090414)

<a id="sym-1090436"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMin

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 46 · prototype

```
double FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMin(const FString InKeyAreaName) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090415)

<a id="sym-1090437"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMinChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 47 · prototype

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMinChanged(const double InNewValue,const FString InKeyAreaName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090416)

<a id="sym-1090438"></a>

## FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMax

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 49 · prototype

```
double FCurveChannelSectionSidebarExtension::GetKeyAreaCurveMax(const FString InKeyAreaName) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090417)

<a id="sym-1090439"></a>

## FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMaxChanged

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 50 · prototype

```
void FCurveChannelSectionSidebarExtension::OnKeyAreaCurveMaxChanged(const double InNewValue,const FString InKeyAreaName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090418)

<a id="sym-1090440"></a>

## FCurveChannelSectionSidebarExtension::GetSequencerSettings

Source/Editor/Sequencer/Private/Menus/CurveChannelSectionSidebarExtension.h, строка 52 · prototype

```
USequencerSettings * FCurveChannelSectionSidebarExtension::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090419)

<a id="sym-1090441"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu(const TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 23–112

```
25 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
26 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InWeakSequencer.Pin()->GetCommandBindings());
28 Если (InWeakSequencer.Pin()->IsLevelEditorSequencer())
30   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetKeyAll)
31   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetKeyGroup)
32   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetKeyChanged)
36 Вызывает MenuBuilder.BeginSection("SequencerInterpolation", LOCTEXT("KeyInterpolationMenu", "Initial Key Interpolation"))
38 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationSmartAuto", "Cubic (Smart Auto)"), LOCTEXT("SetKeyInterpolationSmartAutoTooltip", "Set key interpolation to smart auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeySmartAuto"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::SmartAuto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::SmartAuto; })), NAME_None, EUserInterfaceActionType::RadioButton )
49 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationAuto", "Cubic (Auto)"), LOCTEXT("SetKeyInterpolationAutoTooltip", "Set key interpolation to auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyAuto"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Auto; })), NAME_None, EUserInterfaceActionType::RadioButton )
61 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationUser", "Cubic (User)"), LOCTEXT("SetKeyInterpolationUserTooltip", "Set key interpolation to user"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyUser"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::User); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::User; })), NAME_None, EUserInterfaceActionType::RadioButton )
73 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationBreak", "Cubic (Break)"), LOCTEXT("SetKeyInterpolationBreakTooltip", "Set key interpolation to break"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyBreak"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Break); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Break; })), NAME_None, EUserInterfaceActionType::RadioButton )
85 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationLinear", "Linear"), LOCTEXT("SetKeyInterpolationLinearTooltip", "Set key interpolation to linear"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyLinear"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Linear); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Linear; })), NAME_None, EUserInterfaceActionType::RadioButton )
97 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationConstant", "Constant"), LOCTEXT("SetKeyInterpolationConstantTooltip", "Set key interpolation to constant"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyConstant"), FUIAction( FExecuteAction::CreateLambda([InWeakSequencer] { InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Constant); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InWeakSequencer] { return InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Constant; })), NAME_None, EUserInterfaceActionType::RadioButton )
109 Вызывает MenuBuilder.EndSection()
111 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090442"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60102

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 43 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60102
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [InWeakSequencer]
43 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::SmartAuto)
```

<a id="sym-1090443"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60202

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 45 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60202
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [InWeakSequencer]
45 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::SmartAuto
```

<a id="sym-1090444"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60302

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 54 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60302
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [InWeakSequencer]
54 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-1090445"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60402

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 56 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60402
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [InWeakSequencer]
56 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Auto
```

<a id="sym-1090446"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60502

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 66 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60502
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [InWeakSequencer]
66 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::User)
```

<a id="sym-1090447"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60602

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 68 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60602
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [InWeakSequencer]
68 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::User
```

<a id="sym-1090448"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60702

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 78 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60702
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [InWeakSequencer]
78 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Break)
```

<a id="sym-1090449"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60802

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 80 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60802
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [InWeakSequencer]
80 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Break
```

<a id="sym-1090450"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60902

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 90 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60902
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [InWeakSequencer]
90 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Linear)
```

<a id="sym-1090451"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60a02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 92 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60a02
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [InWeakSequencer]
92 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Linear
```

<a id="sym-1090452"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60b02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 102 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60b02
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [InWeakSequencer]
102 Вызывает InWeakSequencer.Pin()->SetKeyInterpolation(EMovieSceneKeyInterpolation::Constant)
```

<a id="sym-1090453"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60c02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 104 · function

```
UE::Sequencer::ToolbarUtilsDetail::MakeKeyGroupMenu::__anon22f035b60c02
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [InWeakSequencer]
104 Возвращает InWeakSequencer.Pin()->GetKeyInterpolation() == EMovieSceneKeyInterpolation::Constant
```

<a id="sym-1090454"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 115 · function

```
void UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs(const TWeakPtr<FSequencer> & InWeakSequencer,TCallback && InConsumer)
```

AST · строки 115–149

```
117 Объявляет — TAttribute<FSlateIcon> KeyGroupModeIcon;
118 Вызывает KeyGroupModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([InWeakSequencer] { switch (InWeakSequencer.Pin()->GetKeyGroupMode()) { case EKeyGroupMode::KeyAll: return FSequencerCommands::Get().SetKeyAll->GetIcon(); case EKeyGroupMode::KeyGroup: return FSequencerCommands::Get().SetKeyGroup->GetIcon(); default: // EKeyGroupMode::KeyChanged return FSequencerCommands::Get().SetKeyChanged->GetIcon(); } }))
131 Объявляет — TAttribute<FText> KeyGroupModeToolTip;
132 Вызывает KeyGroupModeToolTip.Bind(TAttribute<FText>::FGetter::CreateLambda([InWeakSequencer] { switch (InWeakSequencer.Pin()->GetKeyGroupMode()) { case EKeyGroupMode::KeyAll: return FSequencerCommands::Get().SetKeyAll->GetDescription(); case EKeyGroupMode::KeyGroup: return FSequencerCommands::Get().SetKeyGroup->GetDescription(); default: // EKeyGroupMode::KeyChanged return FSequencerCommands::Get().SetKeyChanged->GetDescription(); } }))
145 Вызывает InConsumer( "KeyGroup", FUIAction(), FOnGetContent::CreateStatic(&MakeKeyGroupMenu, InWeakSequencer), LOCTEXT("KeyGroup", "Key All"), KeyGroupModeToolTip, KeyGroupModeIcon )
```

<a id="sym-1090455"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs::__anon22f035b60d02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 119 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs::__anon22f035b60d02
```

Лямбда AST · строки 119–129

```
118 Захват лямбды — [InWeakSequencer]
120 Выбор ветви — switch (InWeakSequencer.Pin()->GetKeyGroupMode())
122   Ветка EKeyGroupMode::KeyAll
123     Возвращает FSequencerCommands::Get().SetKeyAll->GetIcon()
124   Ветка EKeyGroupMode::KeyGroup
125     Возвращает FSequencerCommands::Get().SetKeyGroup->GetIcon()
126   Ветка default
127     Возвращает FSequencerCommands::Get().SetKeyChanged->GetIcon()
```

<a id="sym-1090456"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs::__anon22f035b60e02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 133 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs::__anon22f035b60e02
```

Лямбда AST · строки 133–143

```
132 Захват лямбды — [InWeakSequencer]
134 Выбор ветви — switch (InWeakSequencer.Pin()->GetKeyGroupMode())
136   Ветка EKeyGroupMode::KeyAll
137     Возвращает FSequencerCommands::Get().SetKeyAll->GetDescription()
138   Ветка EKeyGroupMode::KeyGroup
139     Возвращает FSequencerCommands::Get().SetKeyGroup->GetDescription()
140   Ветка default
141     Возвращает FSequencerCommands::Get().SetKeyChanged->GetDescription()
```

<a id="sym-1090457"></a>

## UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 152 · function

```
FToolMenuEntry UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus(const TWeakPtr<FSequencer> & InWeakSequencer)
```

AST · строки 152–165

```
154 Объявляет — FToolMenuEntry KeyGroupEntry;
155 Вызывает ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs(InWeakSequencer, [&KeyGroupEntry](const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { KeyGroupEntry = FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr ); KeyGroupEntry.StyleNameOverride = GSequencerToolbarStyleName; })
164 Возвращает KeyGroupEntry
```

<a id="sym-1090458"></a>

## UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus::__anon22f035b60f02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 158 · function

```
UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus::__anon22f035b60f02(const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 158–163

```
156 Захват лямбды — [&KeyGroupEntry]
159 Записывает в KeyGroupEntry значение FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr )
162 Записывает в KeyGroupEntry.StyleNameOverride значение GSequencerToolbarStyleName
```

<a id="sym-1090459"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeAutoChangeMenu

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 169 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolbarUtilsDetail::MakeAutoChangeMenu(const TWeakPtr<FSequencer> InWeakSequencer)
```

AST с фрагментами · строки 169–191

```
171 Объявляет — FMenuBuilder MenuBuilder(false, InWeakSequencer.Pin()->GetCommandBindings());
173 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetAutoKey)
175 Если (InWeakSequencer.Pin()->IsLevelEditorSequencer())
177   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetAutoTrack)
180 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (IVREditorModule::Get().IsVREditorModeActive() PRAGMA_ENABLE_DEPRECATION_WARNINGS || (InWeakSequencer.Pin()->IsLevelEditorSequencer() && !ExactCast<ULevelSequence>(InWeakSequencer.Pin()->GetFocusedMovieSceneSequence())))
185 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetAutoChangeAll)
188 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetAutoChangeNone)
190 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090460"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 194 · function

```
void UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs(const TSharedPtr<FSequencer> & InSequencer,TCallback && InConsumer,TCallback2 && InConsumer2)
```

AST с фрагментами · строки 194–243

```
196 Объявляет — const TWeakPtr<FSequencer> WeakSequencer = InSequencer.ToWeakPtr();
197 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (IVREditorModule::Get().IsVREditorModeActive() PRAGMA_ENABLE_DEPRECATION_WARNINGS || (InSequencer->IsLevelEditorSequencer() && ExactCast<ULevelSequence>(InSequencer->GetFocusedMovieSceneSequence()) == nullptr))
202 Объявляет — TAttribute<FSlateIcon> AutoChangeModeIcon;
203 Вызывает AutoChangeModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([WeakSequencer] { switch ( WeakSequencer.Pin()->GetAutoChangeMode() ) { case EAutoChangeMode::AutoKey: return FSequencerCommands::Get().SetAutoKey->GetIcon(); case EAutoChangeMode::AutoTrack: return FSequencerCommands::Get().SetAutoTrack->GetIcon(); case EAutoChangeMode::All: return FSequencerCommands::Get().SetAutoChangeAll->GetIcon(); default: // EAutoChangeMode::None return FSequencerCommands::Get().SetAutoChangeNone->GetIcon(); } } ) )
218 Объявляет — TAttribute<FText> AutoChangeModeToolTip;
219 Вызывает AutoChangeModeToolTip.Bind( TAttribute<FText>::FGetter::CreateLambda([WeakSequencer] { switch ( WeakSequencer.Pin()->GetAutoChangeMode() ) { case EAutoChangeMode::AutoKey: return FSequencerCommands::Get().SetAutoKey->GetDescription(); case EAutoChangeMode::AutoTrack: return FSequencerCommands::Get().SetAutoTrack->GetDescription(); case EAutoChangeMode::All: return FSequencerCommands::Get().SetAutoChangeAll->GetDescription(); default: // EAutoChangeMode::None return FSequencerCommands::Get().SetAutoChangeNone->GetDescription(); } } ) )
234 Вызывает InConsumer( "AutoChange", FUIAction(), FOnGetContent::CreateStatic(&ToolbarUtilsDetail::MakeAutoChangeMenu, WeakSequencer), LOCTEXT("AutoChangeMode", "Auto-Change Mode"), AutoChangeModeToolTip, AutoChangeModeIcon )
239 Операция — else { InConsumer2(FSequencerCommands::Get().ToggleAutoKeyEnabled); }
```

<a id="sym-1090461"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs::__anon22f035b61002

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 204 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs::__anon22f035b61002
```

Лямбда AST · строки 204–216

```
203 Захват лямбды — [WeakSequencer]
205 Выбор ветви — switch ( WeakSequencer.Pin()->GetAutoChangeMode() )
207   Ветка EAutoChangeMode::AutoKey
208     Возвращает FSequencerCommands::Get().SetAutoKey->GetIcon()
209   Ветка EAutoChangeMode::AutoTrack
210     Возвращает FSequencerCommands::Get().SetAutoTrack->GetIcon()
211   Ветка EAutoChangeMode::All
212     Возвращает FSequencerCommands::Get().SetAutoChangeAll->GetIcon()
213   Ветка default
214     Возвращает FSequencerCommands::Get().SetAutoChangeNone->GetIcon()
```

<a id="sym-1090462"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs::__anon22f035b61102

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 220 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs::__anon22f035b61102
```

Лямбда AST · строки 220–232

```
219 Захват лямбды — [WeakSequencer]
221 Выбор ветви — switch ( WeakSequencer.Pin()->GetAutoChangeMode() )
223   Ветка EAutoChangeMode::AutoKey
224     Возвращает FSequencerCommands::Get().SetAutoKey->GetDescription()
225   Ветка EAutoChangeMode::AutoTrack
226     Возвращает FSequencerCommands::Get().SetAutoTrack->GetDescription()
227   Ветка EAutoChangeMode::All
228     Возвращает FSequencerCommands::Get().SetAutoChangeAll->GetDescription()
229   Ветка default
230     Возвращает FSequencerCommands::Get().SetAutoChangeNone->GetDescription()
```

<a id="sym-1090463"></a>

## UE::Sequencer::MakeAutoKeyMenuEntry

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 246 · function

```
FToolMenuEntry UE::Sequencer::MakeAutoKeyMenuEntry(const TSharedPtr<FSequencer> & InSequencer)
```

AST · строки 246–264

```
248 Объявляет — FToolMenuEntry KeyGroupEntry;
249 Вызывает ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs(InSequencer, [&KeyGroupEntry](const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { KeyGroupEntry = FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr ); KeyGroupEntry.StyleNameOverride = GSequencerToolbarStyleName; }, [&KeyGroupEntry](TSharedPtr<FUICommandInfo> ToggleAutoKeyEnabled) { KeyGroupEntry = FToolMenuEntry::InitMenuEntry(ToggleAutoKeyEnabled); })
262 Записывает в KeyGroupEntry.StyleNameOverride значение GSequencerToolbarStyleName
263 Возвращает KeyGroupEntry
```

<a id="sym-1090464"></a>

## UE::Sequencer::MakeAutoKeyMenuEntry::__anon22f035b61202

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 252 · function

```
UE::Sequencer::MakeAutoKeyMenuEntry::__anon22f035b61202(const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 252–257

```
250 Захват лямбды — [&KeyGroupEntry]
253 Записывает в KeyGroupEntry значение FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr )
256 Записывает в KeyGroupEntry.StyleNameOverride значение GSequencerToolbarStyleName
```

<a id="sym-1090465"></a>

## UE::Sequencer::MakeAutoKeyMenuEntry::__anon22f035b61302

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 259 · function

```
UE::Sequencer::MakeAutoKeyMenuEntry::__anon22f035b61302(TSharedPtr<FUICommandInfo> ToggleAutoKeyEnabled)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&KeyGroupEntry]
260 Записывает в KeyGroupEntry значение FToolMenuEntry::InitMenuEntry(ToggleAutoKeyEnabled)
```

<a id="sym-1090466"></a>

## UE::Sequencer::ToolbarUtilsDetail::MakeAllowEditsMenu

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 268 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolbarUtilsDetail::MakeAllowEditsMenu(const TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 268–278

```
270 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
271 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InWeakSequencer.Pin()->GetCommandBindings());
273 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().AllowAllEdits)
274 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().AllowSequencerEditsOnly)
275 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().AllowLevelEditsOnly)
277 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090467"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 281 · function

```
bool UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs(const TSharedPtr<FSequencer> & InSequencer,TCallback && InConsumer)
```

AST · строки 281–325

```
283 Объявляет — const TWeakPtr<FSequencer> WeakSequencer = InSequencer.ToWeakPtr();
284 Если (InSequencer->IsLevelEditorSequencer())
286   Объявляет — TAttribute<FSlateIcon> AllowEditsModeIcon;
287   Вызывает AllowEditsModeIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([WeakSequencer] { switch ( WeakSequencer.Pin()->GetAllowEditsMode() ) { case EAllowEditsMode::AllEdits: return FSequencerCommands::Get().AllowAllEdits->GetIcon(); case EAllowEditsMode::AllowSequencerEditsOnly: return FSequencerCommands::Get().AllowSequencerEditsOnly->GetIcon(); default: // EAllowEditsMode::AllowLevelEditsOnly return FSequencerCommands::Get().AllowLevelEditsOnly->GetIcon(); } } ) )
300   Объявляет — TAttribute<FText> AllowEditsModeToolTip;
301   Вызывает AllowEditsModeToolTip.Bind( TAttribute<FText>::FGetter::CreateLambda([WeakSequencer] { switch ( WeakSequencer.Pin()->GetAllowEditsMode() ) { case EAllowEditsMode::AllEdits: return FSequencerCommands::Get().AllowAllEdits->GetDescription(); case EAllowEditsMode::AllowSequencerEditsOnly: return FSequencerCommands::Get().AllowSequencerEditsOnly->GetDescription(); default: // EAllowEditsMode::AllowLevelEditsOnly return FSequencerCommands::Get().AllowLevelEditsOnly->GetDescription(); } } ) )
314   Вызывает InConsumer( "AllowEditsMode", FUIAction(), FOnGetContent::CreateStatic(&ToolbarUtilsDetail::MakeAllowEditsMenu, WeakSequencer), LOCTEXT("AllowEditsMode", "Allow Edits"), AllowEditsModeToolTip, AllowEditsModeIcon )
322   Возвращает true
324 Возвращает false
```

<a id="sym-1090468"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs::__anon22f035b61402

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 288 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs::__anon22f035b61402
```

Лямбда AST · строки 288–298

```
287 Захват лямбды — [WeakSequencer]
289 Выбор ветви — switch ( WeakSequencer.Pin()->GetAllowEditsMode() )
291   Ветка EAllowEditsMode::AllEdits
292     Возвращает FSequencerCommands::Get().AllowAllEdits->GetIcon()
293   Ветка EAllowEditsMode::AllowSequencerEditsOnly
294     Возвращает FSequencerCommands::Get().AllowSequencerEditsOnly->GetIcon()
295   Ветка default
296     Возвращает FSequencerCommands::Get().AllowLevelEditsOnly->GetIcon()
```

<a id="sym-1090469"></a>

## UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs::__anon22f035b61502

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 302 · function

```
UE::Sequencer::ToolbarUtilsDetail::GetAllowEditsModeMenuArgs::__anon22f035b61502
```

Лямбда AST · строки 302–312

```
301 Захват лямбды — [WeakSequencer]
303 Выбор ветви — switch ( WeakSequencer.Pin()->GetAllowEditsMode() )
305   Ветка EAllowEditsMode::AllEdits
306     Возвращает FSequencerCommands::Get().AllowAllEdits->GetDescription()
307   Ветка EAllowEditsMode::AllowSequencerEditsOnly
308     Возвращает FSequencerCommands::Get().AllowSequencerEditsOnly->GetDescription()
309   Ветка default
310     Возвращает FSequencerCommands::Get().AllowLevelEditsOnly->GetDescription()
```

<a id="sym-1090470"></a>

## UE::Sequencer::MakeAllowEditsModeMenuEntry

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 328 · function

```
TOptional<FToolMenuEntry> UE::Sequencer::MakeAllowEditsModeMenuEntry(const TSharedPtr<FSequencer> & InSequencer)
```

AST · строки 328–345

```
330 Объявляет — FToolMenuEntry KeyGroupEntry;
331 Объявляет — const bool bMade = ToolbarUtilsDetail::GetAllowEditsModeMenuArgs(InSequencer, [&KeyGroupEntry](const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { KeyGroupEntry = FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr ); KeyGroupEntry.StyleNameOverride = GSequencerToolbarStyleName; });
340 Если (bMade)
342   Возвращает KeyGroupEntry
344 Возвращает {}
```

<a id="sym-1090471"></a>

## UE::Sequencer::MakeAllowEditsModeMenuEntry::__anon22f035b61602

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 334 · function

```
UE::Sequencer::MakeAllowEditsModeMenuEntry::__anon22f035b61602(const FName InName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 334–339

```
332 Захват лямбды — [&KeyGroupEntry]
335 Записывает в KeyGroupEntry значение FToolMenuEntry::InitComboButton( InName, InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr )
338 Записывает в KeyGroupEntry.StyleNameOverride значение GSequencerToolbarStyleName
```

<a id="sym-1090472"></a>

## UE::Sequencer::AppendSequencerToolbarEntries

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 347 · function

```
void UE::Sequencer::AppendSequencerToolbarEntries(const TSharedPtr<FSequencer> & InSequencer,FToolBarBuilder & InToolbarBuilder,const EToolbarItemFlags InFlags)
```

AST · строки 347–388

```
349 Объявляет — const TWeakPtr<FSequencer> WeakSequencer = InSequencer.ToWeakPtr();
351 Вызывает InToolbarBuilder.BeginStyleOverride(GSequencerToolbarStyleName)
353 Если (EnumHasAnyFlags(InFlags, EToolbarItemFlags::KeyGroup))
355   Вызывает ToolbarUtilsDetail::GetKeyGroupMenuEntryArgs(WeakSequencer, [&InToolbarBuilder](const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr); })
363 Если (EnumHasAnyFlags(InFlags, EToolbarItemFlags::AutoKey))
365   Вызывает ToolbarUtilsDetail::GetAutoKeyMenuEntryArgs(InSequencer, [&InToolbarBuilder](const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr); }, [&InToolbarBuilder](TSharedPtr<FUICommandInfo> ToggleAutoKeyEnabled) { InToolbarBuilder.AddToolBarButton(ToggleAutoKeyEnabled); })
377 Если (EnumHasAnyFlags(InFlags, EToolbarItemFlags::AllowEditsMode))
379   Вызывает ToolbarUtilsDetail::GetAllowEditsModeMenuArgs(InSequencer, [&InToolbarBuilder](const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr) { InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr); })
387 Вызывает InToolbarBuilder.EndStyleOverride()
```

<a id="sym-1090473"></a>

## UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61702

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 358 · function

```
UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61702(const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 358–360

```
356 Захват лямбды — [&InToolbarBuilder]
359 Вызывает InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr)
```

<a id="sym-1090474"></a>

## UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61802

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 368 · function

```
UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61802(const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 368–370

```
366 Захват лямбды — [&InToolbarBuilder]
369 Вызывает InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr)
```

<a id="sym-1090475"></a>

## UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61902

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 372 · function

```
UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61902(TSharedPtr<FUICommandInfo> ToggleAutoKeyEnabled)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [&InToolbarBuilder]
373 Вызывает InToolbarBuilder.AddToolBarButton(ToggleAutoKeyEnabled)
```

<a id="sym-1090476"></a>

## UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61a02

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.cpp, строка 382 · function

```
UE::Sequencer::AppendSequencerToolbarEntries::__anon22f035b61a02(const FName, const FUIAction& InAction, const FOnGetContent& InMenuContentGenerator, const TAttribute<FText>& InLabelOverride, const TAttribute<FText>& ToolTipAttr, const TAttribute<FSlateIcon>& IconAttr)
```

Лямбда AST · строки 382–384

```
380 Захват лямбды — [&InToolbarBuilder]
383 Вызывает InToolbarBuilder.AddComboButton(InAction, InMenuContentGenerator, InLabelOverride, ToolTipAttr, IconAttr)
```

<a id="sym-1090477"></a>

## UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.h, строка 21 · prototype

```
FToolMenuEntry UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus(const TWeakPtr<FSequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090457)

Комментарий исходника

```
Makes the combo button for changing the key group settings.
```

<a id="sym-1090478"></a>

## UE::Sequencer::MakeAutoKeyMenuEntry

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.h, строка 24 · prototype

```
FToolMenuEntry UE::Sequencer::MakeAutoKeyMenuEntry(const TSharedPtr<FSequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090463)

Комментарий исходника

```
Makes the button for toggling auto keying.
```

<a id="sym-1090479"></a>

## UE::Sequencer::MakeAllowEditsModeMenuEntry

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.h, строка 27 · prototype

```
TOptional<FToolMenuEntry> UE::Sequencer::MakeAllowEditsModeMenuEntry(const TSharedPtr<FSequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090470)

Комментарий исходника

```
Makes the combo button for changing the types of edits driving auto keying.
```

<a id="sym-1090480"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.h, строка 39 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EToolbarItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1090481"></a>

## UE::Sequencer::AppendSequencerToolbarEntries

Source/Editor/Sequencer/Private/Menus/SequencerToolbarUtils.h, строка 44 · prototype

```
void UE::Sequencer::AppendSequencerToolbarEntries(const TSharedPtr<FSequencer> & InSequencer,FToolBarBuilder & InToolbarBuilder,const EToolbarItemFlags InFlags=EToolbarItemFlags::All)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090472)

Комментарий исходника

```
Appends the flagged items to InToolbarBuilder.
This function is effectively an adapter for converting the UToolMenus API to FToolBarBuilder. It can e.g. be used to inject items to CurveEditor.
```

<a id="sym-1090482"></a>

## UE::Sequencer::FScopedSuspension::FScopedSuspension

Source/Editor/Sequencer/Private/Misc/Counter/ScopedSuspension.h, строка 15 · function

```
UE::Sequencer::FScopedSuspension::FScopedSuspension(FSuspendCounter & InCounter UE_LIFETIMEBOUND)
```

AST · строки 15–19

```
16 Инициализирует — : Counter(&InCounter)
18 Вызывает Counter->Increment()
```

<a id="sym-1090483"></a>

## UE::Sequencer::FScopedSuspension::FScopedSuspension

Source/Editor/Sequencer/Private/Misc/Counter/ScopedSuspension.h, строка 21 · function

```
UE::Sequencer::FScopedSuspension::FScopedSuspension(FScopedSuspension && InOther)
```

AST · строки 21–25

```
22 Инициализирует — : Counter(InOther.Counter)
24 Записывает в InOther.Counter значение nullptr
```

<a id="sym-1090484"></a>

## UE::Sequencer::FScopedSuspension::~FScopedSuspension

Source/Editor/Sequencer/Private/Misc/Counter/ScopedSuspension.h, строка 27 · function

```
UE::Sequencer::FScopedSuspension::~FScopedSuspension()
```

AST · строки 27–33

```
29 Если (Counter)
31   Вызывает Counter->Decrement()
```

<a id="sym-1090485"></a>

## UE::Sequencer::FSuspendCounter::Increment

Source/Editor/Sequencer/Private/Misc/Counter/SuspendCounter.h, строка 19 · function

```
void UE::Sequencer::FSuspendCounter::Increment()
```

AST · строки 19–19

```
19 Операция — ++Counter
```

<a id="sym-1090486"></a>

## UE::Sequencer::FSuspendCounter::Decrement

Source/Editor/Sequencer/Private/Misc/Counter/SuspendCounter.h, строка 21 · function

```
void UE::Sequencer::FSuspendCounter::Decrement()
```

AST · строки 21–21

```
21 Записывает в Counter значение FMath::Max(0, Counter - 1)
```

<a id="sym-1090487"></a>

## UE::Sequencer::FSuspendCounter::IsSuspended

Source/Editor/Sequencer/Private/Misc/Counter/SuspendCounter.h, строка 24 · function

```
bool UE::Sequencer::FSuspendCounter::IsSuspended() const
```

Результат определяет оператор > для левого операнда Counter и правого операнда 0.

AST · строки 24–24

```
24 Возвращает Counter > 0
```

<a id="sym-1090488"></a>

## UE::Sequencer::KeyHelperUtils::HasKeysAtTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 25 · function

```
bool UE::Sequencer::KeyHelperUtils::HasKeysAtTime(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,const FFrameNumber InTime)
```

AST · строки 25–62

```
27 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InChannelModels)
29   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
30   Если (!ChannelModel.IsValid())
32     Переходит к следующей итерации — continue;
35   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
36   Если (!KeyArea.IsValid())
38     Переходит к следующей итерации — continue;
41   Объявляет — TArray<FKeyHandle> KeyHandles;
42   Вызывает KeyArea->GetKeyHandles(KeyHandles)
43   Если (KeyHandles.IsEmpty())
45     Переходит к следующей итерации — continue;
48   Объявляет — TArray<FFrameNumber> KeyTimes;
49   Вызывает KeyTimes.SetNumUninitialized(KeyHandles.Num())
50   Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
52   Перебор — for (const FFrameNumber KeyTime : KeyTimes)
54     Если (KeyTime == InTime)
56       Возвращает true
61 Возвращает false
```

<a id="sym-1090489"></a>

## UE::Sequencer::KeyHelperUtils::DeleteKeysAtTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 64 · function

```
bool UE::Sequencer::KeyHelperUtils::DeleteKeysAtTime(ISequencer & InSequencer,const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,const FFrameNumber InTime)
```

AST · строки 64–122

```
66 Объявляет — bool bChanged = false;
68 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InChannelModels)
70   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
71   Если (!ChannelModel.IsValid())
73     Переходит к следующей итерации — continue;
76   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
77   Если (!KeyArea.IsValid())
79     Переходит к следующей итерации — continue;
82   Объявляет — TArray<FKeyHandle> KeyHandles;
83   Вызывает KeyArea->GetKeyHandles(KeyHandles)
84   Если (KeyHandles.IsEmpty())
86     Переходит к следующей итерации — continue;
89   Объявляет — TArray<FFrameNumber> KeyTimes;
90   Вызывает KeyTimes.SetNumUninitialized(KeyHandles.Num())
91   Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
93   Объявляет — TArray<FKeyHandle> MatchingKeyHandles;
94   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyHandles.Num(); ++KeyIndex)
96     Если (KeyTimes[KeyIndex] == InTime)
98       Вызывает MatchingKeyHandles.Add(KeyHandles[KeyIndex])
102   Если (MatchingKeyHandles.IsEmpty())
104     Переходит к следующей итерации — continue;
107   Если (UMovieSceneSection* Section = ChannelModel->GetSection())
109     Вызывает Section->Modify()
112   Вызывает KeyArea->DeleteKeys(MatchingKeyHandles, InTime)
113   Записывает в bChanged значение true
116 Если (bChanged)
118   Вызывает InSequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
121 Возвращает bChanged
```

<a id="sym-1090490"></a>

## UE::Sequencer::KeyHelperUtils::HasKeyableChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 124 · function

```
bool UE::Sequencer::KeyHelperUtils::HasKeyableChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels)
```

AST · строки 124–135

```
126 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InChannelModels)
128   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
129   Если (ChannelModel.IsValid() && ChannelModel->GetKeyArea().IsValid())
131     Возвращает true
134 Возвращает false
```

<a id="sym-1090491"></a>

## UE::Sequencer::KeyHelperUtils::DoesChannelNameMatchTransformMask

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 137 · function

```
bool UE::Sequencer::KeyHelperUtils::DoesChannelNameMatchTransformMask(const FName InChannelName,const EMovieSceneTransformChannel InChannel)
```

AST · строки 137–175

```
139 Если (InChannel == EMovieSceneTransformChannel::All || InChannel == EMovieSceneTransformChannel::AllTransform)
141   Возвращает true
144 Объявляет — const FString ChannelName = InChannelName.ToString();
146 Объявляет — auto HasAnyFlagsAndMatchesAnySuffix = [InChannel, &ChannelName] (const EMovieSceneTransformChannel InFlags, const TSet<FString>& InSuffixes) { if (!EnumHasAnyFlags(InChannel, InFlags)) { return false; } for (const FString& Suffix : InSuffixes) { if (ChannelName == Suffix || ChannelName.EndsWith(Suffix)) { return true; } } return false; };
165 Возвращает HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::TranslationX, { TEXT("Location.X"), TEXT("Translation.X") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::TranslationY, { TEXT("Location.Y"), TEXT("Translation.Y") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::TranslationZ, { TEXT("Location.Z"), TEXT("Translation.Z") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::RotationX, { TEXT("Rotation.X"), TEXT("Rotation.Roll") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::RotationY, { TEXT("Rotation.Y"), TEXT("Rotation.Pitch") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::RotationZ, { TEXT("Rotation.Z"), TEXT("Rotation.Yaw") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::ScaleX, { TEXT("Scale.X") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::ScaleY, { TEXT("Scale.Y") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::ScaleZ, { TEXT("Scale.Z") }) || HasAnyFlagsAndMatchesAnySuffix(EMovieSceneTransformChannel::Weight, { TEXT("Weight") })
```

<a id="sym-1090492"></a>

## UE::Sequencer::KeyHelperUtils::DoesChannelNameMatchTransformMask::__anon60d371c50102

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 148 · function

```
UE::Sequencer::KeyHelperUtils::DoesChannelNameMatchTransformMask::__anon60d371c50102(const EMovieSceneTransformChannel InFlags, const TSet<FString>& InSuffixes)
```

Лямбда AST · строки 148–163

```
146 Захват лямбды — [InChannel, &ChannelName]
149 Если (!EnumHasAnyFlags(InChannel, InFlags))
151   Возвращает false
154 Перебор — for (const FString& Suffix : InSuffixes)
156   Если (ChannelName == Suffix || ChannelName.EndsWith(Suffix))
158     Возвращает true
162 Возвращает false
```

<a id="sym-1090493"></a>

## UE::Sequencer::KeyHelperUtils::GetTransformChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 177 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::KeyHelperUtils::GetTransformChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,const EMovieSceneTransformChannel InChannel)
```

AST · строки 177–207

```
180 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutChannelModels;
182 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InChannelModels)
184   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
185   Если (!ChannelModel.IsValid())
187     Переходит к следующей итерации — continue;
190   Объявляет — const TViewModelPtr<ITrackExtension> TrackModel = ChannelModel->FindAncestorOfType<ITrackExtension>(/*bIncludeThis=*/true);
191   Если (!TrackModel.IsValid())
193     Переходит к следующей итерации — continue;
196   Объявляет — const TSharedPtr<ISequencerTrackEditor> TrackEditor = TrackModel->GetTrackEditor();
197   Если (TrackEditor.IsValid() && TrackEditor->HasTransformKeyBindings() && ChannelModel->GetKeyArea().IsValid() && DoesChannelNameMatchTransformMask(ChannelModel->GetChannelName(), InChannel))
202     Вызывает OutChannelModels.Add(WeakChannelModel)
206 Возвращает OutChannelModels
```

<a id="sym-1090494"></a>

## UE::Sequencer::KeyHelperUtils::GetKeyableChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 209 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::KeyHelperUtils::GetKeyableChannelModels(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InNodes)
```

AST · строки 209–242

```
211 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutChannelModels;
213 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakNode : InNodes)
215   Объявляет — const TViewModelPtr<IOutlinerExtension> Node = WeakNode.Pin();
216   Если (!Node.IsValid())
218     Переходит к следующей итерации — continue;
221   Объявляет — TSet<TSharedPtr<FChannelModel>> Channels;
222   Вызывает SequencerHelpers::GetAllChannels(Node.AsModel(), Channels)
224   Перебор — for (const TSharedPtr<FChannelModel>& Channel : Channels)
226     Если (!Channel.IsValid() || !Channel->GetKeyArea().IsValid())
228       Переходит к следующей итерации — continue;
231     Объявляет — const TViewModelPtr<IOutlinerExtension> LinkedOutlinerItem = Channel->GetLinkedOutlinerItem();
232     Если (LinkedOutlinerItem.IsValid() && LinkedOutlinerItem->IsFilteredOut())
234       Переходит к следующей итерации — continue;
237     Вызывает OutChannelModels.Add(Channel)
241 Возвращает OutChannelModels
```

<a id="sym-1090495"></a>

## UE::Sequencer::KeyHelperUtils::CollectKeysRelativeToTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 244 · function

```
void UE::Sequencer::KeyHelperUtils::CollectKeysRelativeToTime(const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakChannelModels,const TRange<FFrameNumber> & InRange,TSet<FSequencerSelectedKey> & OutSelectedKeys)
```

AST · строки 244–282

```
247 Объявляет — TArray<FKeyHandle> KeyHandles;
249 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InWeakChannelModels)
251   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
252   Если (!ChannelModel)
254     Переходит к следующей итерации — continue;
257   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
258   Если (!KeyArea)
260     Переходит к следующей итерации — continue;
263   Вызывает KeyHandles.Reset()
264   Вызывает KeyArea->GetKeyHandles(KeyHandles, InRange)
266   Если (KeyHandles.IsEmpty())
268     Переходит к следующей итерации — continue;
271   Объявляет — UMovieSceneSection* const Section = KeyArea->GetOwningSection();
272   Если (!Section)
274     Переходит к следующей итерации — continue;
277   Перебор — for (const FKeyHandle KeyHandle : KeyHandles)
279     Вызывает OutSelectedKeys.Add(FSequencerSelectedKey(*Section, ChannelModel, KeyHandle))
```

<a id="sym-1090496"></a>

## UE::Sequencer::KeyHelperUtils::TransformKeySelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 284 · function

```
bool UE::Sequencer::KeyHelperUtils::TransformKeySelection(ISequencer & InSequencer,const TSet<FSequencerSelectedKey> & InKeys,const FFrameTime & InDeltaTime,const float InScale,const bool bInTransact)
```

AST · строки 284–452

```
290 Объявляет — using namespace UE::Sequencer;
292 Если (InKeys.IsEmpty())
294   Возвращает false
297 Объявляет — bool bAnythingChanged = false;
299 Объявляет — const FFrameTime OriginTime = InSequencer.GetLocalTime().Time;
300 Объявляет — const bool bApplyScale = (InScale != 0.f);
302 Объявляет — TArray<FSequencerSelectedKey> SelectedKeys;
303 Вызывает SelectedKeys.Reserve(InKeys.Num())
304 Вызывает SelectedKeys.Append(InKeys.Array())
305 Если (SelectedKeys.IsEmpty())
307   Возвращает false
310 Объявляет — FSelectedKeysByChannel KeysByChannel(MakeArrayView(SelectedKeys));
312 Если (KeysByChannel.SelectedChannels.IsEmpty())
314   Возвращает false
317 Объявляет — TMap<UMovieSceneSection*, TRange<FFrameNumber>> SectionToNewBounds;
318 Объявляет — TArray<TPair<FSelectedChannelInfo*, TArray<FFrameNumber>>> DeferredNewTimesByChannel;
320 Вызывает SectionToNewBounds.Reserve(KeysByChannel.SelectedChannels.Num())
321 Если (bApplyScale)
323   Вызывает DeferredNewTimesByChannel.Reserve(KeysByChannel.SelectedChannels.Num())
326 Объявляет — auto UpdateSectionBounds = [&SectionToNewBounds] (UMovieSceneSection* InSection, FFrameTime InLowestFrameTime, FFrameTime InHighestFrameTime) { TRange<FFrameNumber>* NewSectionBounds = SectionToNewBounds.Find(InSection); if (!NewSectionBounds) { InSection->Modify(); NewSectionBounds = &SectionToNewBounds.Add(InSection, InSection->GetRange()); } *NewSectionBounds = TRange<FFrameNumber>::Hull( *NewSectionBounds, TRange<FFrameNumber>(InLowestFrameTime.GetFrame(), InHighestFrameTime.GetFrame() + 1) ); };
341 Объявляет — auto TransformTimesAndComputeBounds = [OriginTime, InDeltaTime, InScale, bApplyScale] (TArray<FFrameNumber>& InOutTimes) -> TPair<FFrameTime, FFrameTime> { check(!InOutTimes.IsEmpty()); FFrameTime LowestFrameTime = InOutTimes[0]; FFrameTime HighestFrameTime = InOutTimes[0]; for (FFrameNumber& Time : InOutTimes) { const FFrameTime KeyTime = Time; Time = bApplyScale ? (OriginTime + InDeltaTime + (KeyTime - OriginTime) * InScale).FloorToFrame() : (KeyTime + InDeltaTime).FloorToFrame(); if (Time < LowestFrameTime) { LowestFrameTime = Time; } if (Time > HighestFrameTime) { HighestFrameTime = Time; } } return TPair<FFrameTime, FFrameTime>(LowestFrameTime, HighestFrameTime); };
370 Объявляет — const FScopedTransaction TransformSelectionTransaction(LOCTEXT("TransformSelection_Transaction", "Transform Selection"), bInTransact);
372 Перебор — for (FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
374   Если (!ChannelInfo.OwningSection || ChannelInfo.KeyHandles.IsEmpty())
376     Переходит к следующей итерации — continue;
379   Объявляет — UMovieSceneSection* const Section = ChannelInfo.OwningSection;
380   Если (Section->IsLocked() || Section->IsReadOnly())
382     Переходит к следующей итерации — continue;
385   Объявляет — FMovieSceneChannel* const Channel = ChannelInfo.Channel.Get();
386   Если (!Channel)
388     Переходит к следующей итерации — continue;
391   Объявляет — TArray<FFrameNumber> ImmediateNewTimes;
392   Объявляет — TArray<FFrameNumber>* NewTimes = &ImmediateNewTimes;
393   Если (bApplyScale)
395     Вызывает DeferredNewTimesByChannel.Add(TPair<FSelectedChannelInfo*, TArray<FFrameNumber>>(&ChannelInfo, TArray<FFrameNumber>()))
396     Записывает в NewTimes значение &DeferredNewTimesByChannel.Last().Value
399   Вызывает NewTimes->SetNum(ChannelInfo.KeyHandles.Num())
400   Вызывает Channel->GetKeyTimes(ChannelInfo.KeyHandles, *NewTimes)
402   Объявляет — const TPair<FFrameTime, FFrameTime> Bounds = TransformTimesAndComputeBounds(*NewTimes);
404   Вызывает UpdateSectionBounds(Section, Bounds.Key, Bounds.Value)
405   Записывает в bAnythingChanged значение true
407   Если (!bApplyScale)
409     Вызывает Channel->SetKeyTimes(ChannelInfo.KeyHandles, *NewTimes)
413 Если (bApplyScale)
415   Перебор — for (TPair<FSelectedChannelInfo*, TArray<FFrameNumber>>& Pair : DeferredNewTimesByChannel)
417     Объявляет — FSelectedChannelInfo* const ChannelInfo = Pair.Key;
418     Если (!ChannelInfo || ChannelInfo->KeyHandles.IsEmpty())
420       Переходит к следующей итерации — continue;
423     Объявляет — FMovieSceneChannel* const Channel = ChannelInfo->Channel.Get();
424     Если (!Channel)
426       Переходит к следующей итерации — continue;
429     Вызывает Channel->SetKeyTimes(ChannelInfo->KeyHandles, Pair.Value)
433 Перебор — for (TPair<UMovieSceneSection*, TRange<FFrameNumber>>& Pair : SectionToNewBounds)
435   Вызывает Pair.Key->SetRange(Pair.Value)
438 Перебор — for (TPair<UMovieSceneSection*, TRange<FFrameNumber>>& Pair : SectionToNewBounds)
440   Если (UMovieSceneTrack* Track = Pair.Key->GetTypedOuter<UMovieSceneTrack>())
442     Вызывает Track->OnSectionMoved(*Pair.Key, FMovieSceneSectionMovedParams(EPropertyChangeType::ValueSet))
446 Если (bAnythingChanged)
448   Вызывает InSequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
451 Возвращает bAnythingChanged
```

<a id="sym-1090497"></a>

## UE::Sequencer::KeyHelperUtils::TransformKeySelection::__anon60d371c50202

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 328 · function

```
UE::Sequencer::KeyHelperUtils::TransformKeySelection::__anon60d371c50202(UMovieSceneSection* InSection, FFrameTime InLowestFrameTime, FFrameTime InHighestFrameTime)
```

Лямбда AST · строки 328–339

```
326 Захват лямбды — [&SectionToNewBounds]
329 Объявляет — TRange<FFrameNumber>* NewSectionBounds = SectionToNewBounds.Find(InSection);
330 Если (!NewSectionBounds)
332   Вызывает InSection->Modify()
333   Записывает в NewSectionBounds значение &SectionToNewBounds.Add(InSection, InSection->GetRange())
335 Записывает в *NewSectionBounds значение TRange<FFrameNumber>::Hull( *NewSectionBounds, TRange<FFrameNumber>(InLowestFrameTime.GetFrame(), InHighestFrameTime.GetFrame() + 1) )
```

<a id="sym-1090498"></a>

## UE::Sequencer::KeyHelperUtils::TransformKeySelection::__anon60d371c50302

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 343 · function

```
TPair<FFrameTime,FFrameTime> UE::Sequencer::KeyHelperUtils::TransformKeySelection::__anon60d371c50302(TArray<FFrameNumber>& InOutTimes)
```

Лямбда AST · строки 343–368

```
341 Захват лямбды — [OriginTime, InDeltaTime, InScale, bApplyScale]
344 Вызывает check(!InOutTimes.IsEmpty())
346 Объявляет — FFrameTime LowestFrameTime = InOutTimes[0];
347 Объявляет — FFrameTime HighestFrameTime = InOutTimes[0];
349 Перебор — for (FFrameNumber& Time : InOutTimes)
351   Объявляет — const FFrameTime KeyTime = Time;
353   Записывает в Time значение bApplyScale ? (OriginTime + InDeltaTime + (KeyTime - OriginTime) * InScale).FloorToFrame() : (KeyTime + InDeltaTime).FloorToFrame()
357   Если (Time < LowestFrameTime)
359     Записывает в LowestFrameTime значение Time
361   Если (Time > HighestFrameTime)
363     Записывает в HighestFrameTime значение Time
367 Возвращает TPair<FFrameTime, FFrameTime>(LowestFrameTime, HighestFrameTime)
```

<a id="sym-1090499"></a>

## UE::Sequencer::KeyHelperUtils::TransformSelectedOrRelativeKeys

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 454 · function

```
bool UE::Sequencer::KeyHelperUtils::TransformSelectedOrRelativeKeys(ISequencer & InSequencer,const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakChannels,const TSet<FSequencerSelectedKey> & InSelectedKeys,const FFrameTime InDeltaTime,const float InScale,const bool bInTransact)
```

AST · строки 454–480

```
461 Объявляет — TSet<FSequencerSelectedKey> KeysToTransform = InSelectedKeys;
463 Если (KeysToTransform.IsEmpty())
465   Объявляет — const FFrameNumber ScrubFrame = InSequencer.GetLocalTime().Time.FloorToFrame();
466   Объявляет — const TRange<FFrameNumber> Range( TRangeBound<FFrameNumber>::Exclusive(ScrubFrame), TRangeBound<FFrameNumber>::Open() );
471   Вызывает CollectKeysRelativeToTime(InWeakChannels, Range, KeysToTransform)
474 Если (KeysToTransform.IsEmpty())
476   Возвращает false
479 Возвращает TransformKeySelection(InSequencer, KeysToTransform, InDeltaTime, InScale, bInTransact)
```

<a id="sym-1090500"></a>

## UE::Sequencer::KeyHelperUtils::TransformMarkedFrameSelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 482 · function

```
bool UE::Sequencer::KeyHelperUtils::TransformMarkedFrameSelection(FSequencer & InSequencer,const TSet<int32> & InMarkedFrames,const FFrameTime InDeltaTime,const float InScale)
```

AST · строки 482–527

```
487 Если (InMarkedFrames.IsEmpty())
489   Возвращает false
492 Объявляет — UMovieSceneSequence* const FocusedMovieSequence = InSequencer.GetFocusedMovieSceneSequence();
493 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence ? FocusedMovieSequence->GetMovieScene() : nullptr;
494 Если (!FocusedMovieScene || FocusedMovieScene->AreMarkedFramesLocked() || FocusedMovieScene->IsReadOnly())
496   Возвращает false
499 Объявляет — const FFrameTime OriginTime = InSequencer.GetLocalTime().Time;
500 Объявляет — const bool bApplyScale = (InScale != 0.f);
501 Объявляет — const TArray<FMovieSceneMarkedFrame>& AllMarkedFrames = FocusedMovieScene->GetMarkedFrames();
503 Вызывает FocusedMovieScene->Modify()
505 Объявляет — bool bAnythingChanged = false;
507 Перебор — for (const int32 MarkIndex : InMarkedFrames)
509   Если (!AllMarkedFrames.IsValidIndex(MarkIndex))
511     Переходит к следующей итерации — continue;
514   Объявляет — const FFrameTime MarkTime = AllMarkedFrames[MarkIndex].FrameNumber;
515   Объявляет — const FFrameNumber NewMarkTime = bApplyScale ? (OriginTime + InDeltaTime + (MarkTime - OriginTime) * InScale).FloorToFrame() : (MarkTime + InDeltaTime).FloorToFrame();
519   Если (AllMarkedFrames[MarkIndex].FrameNumber != NewMarkTime)
521     Вызывает FocusedMovieScene->SetMarkedFrame(MarkIndex, NewMarkTime)
522     Записывает в bAnythingChanged значение true
526 Возвращает bAnythingChanged
```

<a id="sym-1090501"></a>

## UE::Sequencer::KeyHelperUtils::TransformSectionSelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 529 · function

```
bool UE::Sequencer::KeyHelperUtils::TransformSectionSelection(ISequencer & InSequencer,const TSet<UMovieSceneSection * > & InSections,const FFrameTime InDeltaTime,const float InScale,const bool bInTransact)
```

AST · строки 529–713

```
535 Если (InSections.IsEmpty())
537   Возвращает false
540 Объявляет — TSet<UMovieSceneSection*> SectionsToTransform;
541 Вызывает SectionsToTransform.Reserve(InSections.Num())
543 Объявляет — auto AddSection = [&SectionsToTransform](UMovieSceneSection* InSection) { if (InSection && !InSection->IsLocked() && !InSection->IsReadOnly()) { SectionsToTransform.Add(InSection); } };
551 Перебор — for (UMovieSceneSection* const Section : InSections)
553   Вызывает AddSection(Section)
555   Если (const UMovieScene* const MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr)
557     Если (const FMovieSceneSectionGroup* const SectionGroup = MovieScene->GetSectionGroup(*Section))
559       Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakGroupedSection : *SectionGroup)
561         Вызывает AddSection(WeakGroupedSection.Get())
567 Если (SectionsToTransform.IsEmpty())
569   Возвращает false
572 Объявляет — const FScopedTransaction TransformSelectionTransaction(LOCTEXT("TransformSelection_Transaction", "Transform Selection"), bInTransact);
573 Объявляет — const FFrameTime OriginTime = InSequencer.GetLocalTime().Time;
574 Объявляет — const bool bScaleSection = !FMath::IsNearlyEqual(InScale, 1.f);
576 Объявляет — auto TransformFrame = [OriginTime, InDeltaTime, InScale](FFrameTime InTime) -> FFrameNumber { return (OriginTime + InDeltaTime + (InTime - OriginTime) * InScale).FloorToFrame(); };
581 Объявляет — bool bAnythingChanged = false;
582 Объявляет — EMovieSceneSectionMovedResult SectionMovedResult = EMovieSceneSectionMovedResult::None;
583 Объявляет — TSet<UMovieSceneTrack*> Tracks;
585 Перебор — for (UMovieSceneSection* Section : SectionsToTransform)
587   Если (!Section)
589     Переходит к следующей итерации — continue;
592   Объявляет — const TRange<FFrameNumber> InitialRange = Section->GetRange();
593   Объявляет — bool bSectionChanged = false;
595   Если (!bScaleSection)
597     Объявляет — const FFrameNumber DeltaFrame = InDeltaTime.FloorToFrame();
598     Если (DeltaFrame != 0)
600       Вызывает Section->MoveSection(DeltaFrame)
603     Записывает в bSectionChanged значение Section->GetRange() != InitialRange
605   Иначе
607     Объявляет — TOptional<FFrameNumber> NewStartFrame;
608     Объявляет — TOptional<FFrameNumber> NewEndFrame;
610     Если (InitialRange.GetLowerBound().IsClosed())
612       Записывает в NewStartFrame значение TransformFrame(InitialRange.GetLowerBoundValue())
614     Если (InitialRange.GetUpperBound().IsClosed())
616       Записывает в NewEndFrame значение TransformFrame(InitialRange.GetUpperBoundValue())
619     Объявляет — TRange<FFrameNumber> NewRange = InitialRange;
621     Если (NewStartFrame.IsSet())
623       Вызывает NewRange.SetLowerBoundValue(NewStartFrame.GetValue())
625     Если (NewEndFrame.IsSet())
627       Вызывает NewRange.SetUpperBoundValue(NewEndFrame.GetValue())
630     Если (NewRange.IsEmpty() || NewRange.IsDegenerate())
632       Переходит к следующей итерации — continue;
635     Вызывает Section->Modify()
637     Объявляет — const FFrameNumber OldStartFrame = Section->HasStartFrame() ? Section->GetInclusiveStartFrame() : 0;
639     Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
640     Перебор — for (const FMovieSceneChannelEntry& Entry : ChannelProxy.GetAllEntries())
642       Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
643       Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry.GetMetaData();
645       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
647         Объявляет — FMovieSceneChannel* const Channel = Channels[ChannelIndex];
648         Если (!Channel)
650           Переходит к следующей итерации — continue;
653         Объявляет — TArray<FKeyHandle> KeyHandles;
654         Объявляет — TArray<FFrameNumber> KeyTimes;
655         Вызывает Channel->GetKeys(TRange<FFrameNumber>::All(), &KeyTimes, &KeyHandles)
656         Если (KeyHandles.IsEmpty())
658           Переходит к следующей итерации — continue;
661         Объявляет — const bool bRelativeToSection = Section->HasStartFrame() && MetaData.IsValidIndex(ChannelIndex) && MetaData[ChannelIndex].bRelativeToSection;
662         Объявляет — const FFrameNumber NewStartFrameValue = NewStartFrame.Get(OldStartFrame);
663         Объявляет — TArray<FFrameNumber> NewKeyTimes = KeyTimes;
665         Перебор — for (FFrameNumber& KeyTime : NewKeyTimes)
667           Объявляет — const FFrameNumber AbsoluteKeyTime = bRelativeToSection ? OldStartFrame + KeyTime : KeyTime;
668           Объявляет — const FFrameNumber NewAbsoluteKeyTime = TransformFrame(AbsoluteKeyTime);
669           Записывает в KeyTime значение bRelativeToSection ? NewAbsoluteKeyTime - NewStartFrameValue : NewAbsoluteKeyTime
672         Если (NewKeyTimes != KeyTimes)
674           Вызывает Channel->SetKeyTimes(KeyHandles, NewKeyTimes)
675           Записывает в bSectionChanged значение true
680     Если (NewRange != InitialRange)
682       Вызывает Section->SetRange(NewRange)
683       Записывает в bSectionChanged значение true
687   Обновляет bAnythingChanged операцией |= с bSectionChanged
689   Если (bSectionChanged)
691     Если (UMovieSceneTrack* const Track = Section->GetTypedOuter<UMovieSceneTrack>())
693       Обновляет SectionMovedResult операцией |= с Track->OnSectionMoved(*Section, FMovieSceneSectionMovedParams(EPropertyChangeType::ValueSet))
694       Вызывает Tracks.Add(Track)
699 Перебор — for (UMovieSceneTrack* const Track : Tracks)
701   Вызывает Track->UpdateEasing()
704 Если (bAnythingChanged)
706   Объявляет — const EMovieSceneDataChangeType DataChangeType = EnumHasAnyFlags(SectionMovedResult, EMovieSceneSectionMovedResult::SectionsChanged) ? EMovieSceneDataChangeType::MovieSceneStructureItemsChanged : EMovieSceneDataChangeType::TrackValueChanged;
709   Вызывает InSequencer.NotifyMovieSceneDataChanged(DataChangeType)
712 Возвращает bAnythingChanged
```

<a id="sym-1090502"></a>

## UE::Sequencer::KeyHelperUtils::TransformSectionSelection::__anon60d371c50402

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 544 · function

```
UE::Sequencer::KeyHelperUtils::TransformSectionSelection::__anon60d371c50402(UMovieSceneSection* InSection)
```

Лямбда AST · строки 544–549

```
543 Захват лямбды — [&SectionsToTransform]
545 Если (InSection && !InSection->IsLocked() && !InSection->IsReadOnly())
547   Вызывает SectionsToTransform.Add(InSection)
```

<a id="sym-1090503"></a>

## UE::Sequencer::KeyHelperUtils::TransformSectionSelection::__anon60d371c50502

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.cpp, строка 577 · function

```
FFrameNumber UE::Sequencer::KeyHelperUtils::TransformSectionSelection::__anon60d371c50502(FFrameTime InTime)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [OriginTime, InDeltaTime, InScale]
578 Возвращает (OriginTime + InDeltaTime + (InTime - OriginTime) * InScale).FloorToFrame()
```

<a id="sym-1090504"></a>

## UE::Sequencer::KeyHelperUtils::HasKeysAtTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 27 · prototype

```
bool UE::Sequencer::KeyHelperUtils::HasKeysAtTime(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,FFrameNumber InTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090488)

<a id="sym-1090505"></a>

## UE::Sequencer::KeyHelperUtils::DeleteKeysAtTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 30 · prototype

```
bool UE::Sequencer::KeyHelperUtils::DeleteKeysAtTime(ISequencer & InSequencer,const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,FFrameNumber InTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090489)

<a id="sym-1090506"></a>

## UE::Sequencer::KeyHelperUtils::HasKeyableChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 39 · prototype

```
bool UE::Sequencer::KeyHelperUtils::HasKeyableChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090490)

Комментарий исходника

```
Determines if there are any keyable channel models in the provided set of channel models.

@param InChannelModels The set of weak pointers to channel models to evaluate for keyability.

@return True if at least one channel model in the set is keyable, otherwise false.
```

<a id="sym-1090507"></a>

## UE::Sequencer::KeyHelperUtils::GetTransformChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 44 · prototype

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::KeyHelperUtils::GetTransformChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels,EMovieSceneTransformChannel InChannel)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090493)

Комментарий исходника

```
Filters the provided set of channel models to those that match the specified transform channel mask.
```

<a id="sym-1090508"></a>

## UE::Sequencer::KeyHelperUtils::GetKeyableChannelModels

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 50 · prototype

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::KeyHelperUtils::GetKeyableChannelModels(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InNodes)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090494)

Комментарий исходника

```
Gathers all keyable channel models underneath the specified outliner nodes.
```

<a id="sym-1090509"></a>

## UE::Sequencer::KeyHelperUtils::CollectKeysRelativeToTime

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 60 · prototype

```
void UE::Sequencer::KeyHelperUtils::CollectKeysRelativeToTime(const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakChannelModels,const TRange<FFrameNumber> & InRange,TSet<FSequencerSelectedKey> & OutSelectedKeys)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090495)

Комментарий исходника

```
Collects sequencer keys within the specified time range from the given channel models
and adds them to the output set of selected keys.

@param InWeakChannelModels The set of weak pointers to channel models from which keys will be collected.
@param InRange The range of time used to filter the keys for collection.
@param OutSelectedKeys The set where the collected keys will be stored.
```

<a id="sym-1090510"></a>

## UE::Sequencer::KeyHelperUtils::TransformKeySelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 75 · prototype

```
bool UE::Sequencer::KeyHelperUtils::TransformKeySelection(ISequencer & InSequencer,const TSet<FSequencerSelectedKey> & InKeys,const FFrameTime & InDeltaTime,const float InScale,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090496)

Комментарий исходника

```
Transforms the selected keys by applying a time delta and an optional scaling factor.
Updates the affected sections' bounds and notifies the sequencer of changes.

@param InSequencer The sequencer instance used to transform the keys.
@param InKeys The set of selected keys to transform.
@param InDeltaTime The time delta used for translating the keys.
@param InScale The scaling factor applied to the keys.
@param bInTransact Whether to create a transaction for the transform.

@return True if any keys were changed, false otherwise.
```

<a id="sym-1090511"></a>

## UE::Sequencer::KeyHelperUtils::TransformSelectedOrRelativeKeys

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 94 · prototype

```
bool UE::Sequencer::KeyHelperUtils::TransformSelectedOrRelativeKeys(ISequencer & InSequencer,const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakChannels,const TSet<FSequencerSelectedKey> & InSelectedKeys,const FFrameTime InDeltaTime,const float InScale,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090499)

Комментарий исходника

```
Transforms either the selected keys or a relative set of keys based on a time delta and scaling factor.
If no selected keys are provided, keys relative to the specified time range will be collected and transformed.

@param InSequencer The sequencer instance used to transform the keys.
@param InWeakChannels A set of weak pointers to channel models that define the scope for collecting keys.
@param InSelectedKeys A set of keys explicitly selected for transformation.
@param InDeltaTime The time delta used for translating the keys.
@param InScale The scaling factor applied to the keys.
@param bInTransact Whether to create a transaction for the transform.

@return True if any keys were changed, false otherwise.
```

<a id="sym-1090512"></a>

## UE::Sequencer::KeyHelperUtils::TransformMarkedFrameSelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 111 · prototype

```
bool UE::Sequencer::KeyHelperUtils::TransformMarkedFrameSelection(FSequencer & InSequencer,const TSet<int32> & InMarkedFrames,const FFrameTime InDeltaTime,const float InScale)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090500)

Комментарий исходника

```
Transforms the selected marked frames by applying a time delta and an optional scaling factor.

@param InSequencer The sequencer instance used to transform the marked frames.
@param InMarkedFrames The selected marked frame indices to transform.
@param InDeltaTime The time delta used for translating the marked frames.
@param InScale The scaling factor applied to the marked frames.

@return True if any marked frames were changed, false otherwise.
```

<a id="sym-1090513"></a>

## UE::Sequencer::KeyHelperUtils::TransformSectionSelection

Source/Editor/Sequencer/Private/Misc/KeyHelperUtils.h, строка 127 · prototype

```
bool UE::Sequencer::KeyHelperUtils::TransformSectionSelection(ISequencer & InSequencer,const TSet<UMovieSceneSection * > & InSections,const FFrameTime InDeltaTime,const float InScale,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090501)

Комментарий исходника

```
Transforms the selected sections by applying a time delta and an optional scaling factor.

@param InSequencer The sequencer instance used to transform the sections.
@param InSections The selected sections to transform.
@param InDeltaTime The time delta used for translating the sections.
@param InScale The scaling factor applied to the sections.
@param bInTransact Whether to create a transaction for the transform.

@return True if any sections were changed, false otherwise.
```

<a id="sym-1090514"></a>

## FSequencerObjectBindingHelper::GetKeyablePropertyPaths

Source/Editor/Sequencer/Private/Misc/SequencerObjectBindingHelper.cpp, строка 9 · function

```
void FSequencerObjectBindingHelper::GetKeyablePropertyPaths(const UObject * Object,TSharedRef<ISequencer> Sequencer,TArray<FPropertyPath> & KeyablePropertyPaths)
```

AST · строки 9–13

```
11 Объявляет — FPropertyPath PropertyPath;
12 Вызывает GetKeyablePropertyPaths(Object->GetClass(), Object, Object->GetClass(), PropertyPath, Sequencer, KeyablePropertyPaths)
```

<a id="sym-1090515"></a>

## FSequencerObjectBindingHelper::GetKeyablePropertyPaths

Source/Editor/Sequencer/Private/Misc/SequencerObjectBindingHelper.cpp, строка 15 · function

```
void FSequencerObjectBindingHelper::GetKeyablePropertyPaths(const UClass * Class,const void * ValuePtr,const UStruct * PropertySource,FPropertyPath PropertyPath,TSharedRef<ISequencer> Sequencer,TArray<FPropertyPath> & KeyablePropertyPaths)
```

AST · строки 15–84

```
17 Цикл — for (TFieldIterator<FProperty> PropertyIterator(PropertySource); PropertyIterator; ++PropertyIterator)
19   Объявляет — FProperty* Property = *PropertyIterator;
21   Если (Property && !Property->HasAnyPropertyFlags(CPF_Deprecated) && !Property->GetBoolMetaData(TEXT("SequencerHideProperty")))
23     Вызывает PropertyPath.AddProperty(FPropertyInfo(Property))
25     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
30       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ValuePtr));
31       Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
33         Вызывает PropertyPath.AddProperty(FPropertyInfo(ArrayProperty->Inner, Index))
35         Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(Class, PropertyPath)))
37           Вызывает KeyablePropertyPaths.Add(PropertyPath)
39         Иначе
39           Если (FStructProperty* StructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
41             Вызывает GetKeyablePropertyPaths(Class, ArrayHelper.GetRawPtr(Index), StructProperty->Struct, PropertyPath, Sequencer, KeyablePropertyPaths)
44         Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
47     Иначе
47       Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(Class, PropertyPath)))
52         Вызывает KeyablePropertyPaths.Add(PropertyPath)
54       Иначе
54         Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
56           Если (StructProperty->Struct == FInstancedPropertyBag::StaticStruct() && StructProperty->GetBoolMetaData(TEXT("InterpBagProperties")))
60             Объявляет — const FInstancedPropertyBag* PropertyBag = StructProperty->ContainerPtrToValuePtr<FInstancedPropertyBag>(ValuePtr);
61             Объявляет — FStructProperty* PropertyBagValueProperty = CastFieldChecked<FStructProperty>(StructProperty->Struct->FindPropertyByName(TEXT("Value")));
62             Вызывает PropertyPath.AddProperty(FPropertyInfo(PropertyBagValueProperty))
63             Объявляет — const UPropertyBag* PropertyBagStruct = PropertyBag->GetPropertyBagStruct();
64             Вызывает GetKeyablePropertyPaths(Class, PropertyBag, const_cast<UPropertyBag*>(PropertyBagStruct), PropertyPath, Sequencer, KeyablePropertyPaths)
66           Иначе
66             Если (StructProperty->Struct == FInstancedStruct::StaticStruct() && StructProperty->GetBoolMetaData(TEXT("InterpStructProperties")))
69               Объявляет — const FInstancedStruct* InstancedStruct = StructProperty->ContainerPtrToValuePtr<FInstancedStruct>(ValuePtr);
70               Объявляет — const UScriptStruct* InstancedStructType = InstancedStruct->GetScriptStruct();
71               Вызывает GetKeyablePropertyPaths(Class, InstancedStruct, const_cast<UScriptStruct*>(InstancedStructType), PropertyPath, Sequencer, KeyablePropertyPaths)
73             Иначе
77               Вызывает GetKeyablePropertyPaths(Class, StructProperty->ContainerPtrToValuePtr<void>(ValuePtr), StructProperty->Struct, PropertyPath, Sequencer, KeyablePropertyPaths)
81     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
```

<a id="sym-1090516"></a>

## UE::Sequencer::GetFrameByRule

Source/Editor/Sequencer/Private/Misc/SequencerThumbnailCaptureSettings.cpp, строка 13 · function

```
FFrameNumber UE::Sequencer::GetFrameByRule(const ISequencer & Sequencer,ESequencerThumbnailCaptureTimeLocation Rule)
```

AST · строки 13–35

```
15 Выбор ветви — switch (Rule)
17   Ветка ESequencerThumbnailCaptureTimeLocation::FirstFrame
18     Возвращает Sequencer.GetRootMovieSceneSequence()->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue()
19   Ветка ESequencerThumbnailCaptureTimeLocation::MiddleFrame
21     Объявляет — const FFrameNumber FirstFrame = GetFrameByRule(Sequencer, ESequencerThumbnailCaptureTimeLocation::FirstFrame);
22     Объявляет — const FFrameNumber LastFrame = GetFrameByRule(Sequencer, ESequencerThumbnailCaptureTimeLocation::LastFrame);
23     Возвращает FirstFrame + (LastFrame - FirstFrame) / 2
25   Ветка ESequencerThumbnailCaptureTimeLocation::LastFrame
26     Возвращает Sequencer.GetRootMovieSceneSequence()->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue()
28   Ветка ESequencerThumbnailCaptureTimeLocation::CurrentFrame
29     Возвращает Sequencer.GetGlobalTime().Time.FrameNumber
31   Ветка default
32     Вызывает checkNoEntry()
33     Возвращает GetFrameByRule(Sequencer, ESequencerThumbnailCaptureTimeLocation::CurrentFrame)
```

<a id="sym-1090517"></a>

## UE::Sequencer::CaptureThumbnailForAssetBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.cpp, строка 16 · function

```
void UE::Sequencer::CaptureThumbnailForAssetBlocking(UObject & Asset,FSequencer & Sequencer,const FSequencerThumbnailCaptureSettings & Settings)
```

AST · строки 16–23

```
18 Если (!CVarEnableRelevantThumbnails.GetValueOnGameThread() || !CaptureThumbnailFromCameraCutBlocking(Asset, Sequencer, Settings))
21   Вызывает CaptureThumbnailFromViewportBlocking(Asset)
```

<a id="sym-1090518"></a>

## UE::Sequencer::SetAssetThumbnail

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.cpp, строка 25 · function

```
void UE::Sequencer::SetAssetThumbnail(UObject & Asset,const TArrayView64<FColor> & Bitmap)
```

AST · строки 25–52

```
27 Объявляет — const int32 ThumbnailSize = ThumbnailTools::DefaultThumbnailSize;
28 Объявляет — const int32 NumPixels = ThumbnailSize * ThumbnailSize;
29 Вызывает check(Bitmap.Num() == NumPixels)
31 Объявляет — FObjectThumbnail TempThumbnail;
32 Вызывает TempThumbnail.SetImageSize(ThumbnailSize, ThumbnailSize)
33 Объявляет — TArray<uint8>& ThumbnailByteArray = TempThumbnail.AccessImageData();
34 Объявляет — constexpr int32 MemorySize = NumPixels * sizeof(FColor);
35 Вызывает ThumbnailByteArray.AddUninitialized(MemorySize)
36 Вызывает FMemory::Memcpy(&ThumbnailByteArray[0], &Bitmap[0], MemorySize)
38 Объявляет — const FString ObjectFullName = FAssetData(&Asset).GetFullName();
39 Объявляет — UPackage* Package = Asset.GetPackage();
40 Объявляет — FObjectThumbnail* NewThumbnail = ThumbnailTools::CacheThumbnail(ObjectFullName, &TempThumbnail, Package);
41 Если (ensure(NewThumbnail))
44   Вызывает Package->MarkPackageDirty()
46   Вызывает NewThumbnail->MarkAsDirty()
48   Вызывает Asset.PostEditChange()
50   Вызывает NewThumbnail->SetCreatedAfterCustomThumbsEnabled()
```

<a id="sym-1090519"></a>

## UE::Sequencer::CaptureThumbnailForAssetBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.h, строка 35 · prototype

```
void UE::Sequencer::CaptureThumbnailForAssetBlocking(UObject & Asset,FSequencer & Sequencer,const FSequencerThumbnailCaptureSettings & Settings)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090517)

Комментарий исходника

```
Tries to capture a relevant thumbnail and saves it into Asset.
This function may block the game thread.

The order of evaluation is as follows:
1. If sequence has a camera cut, determine a suitable frame using Settings, and capture.
2. If sequence has a camera track, determine a suitable frame using Settings, and capture
3. Try steps 1-2 recursively on sub-sequences.
4. Fall back to capturing the viewport content.

Post-call: The sequencer's focus state is the same as before the call.

@param Asset The asset into which the thumbnail is supposed to be saved.
@param RootMovieScene The root movie scene of Asset.
@param Sequencer Used to animate all objects for capturing the thumbnail
@param Settings The settings to use for capturing the thumbnail
```

<a id="sym-1090520"></a>

## UE::Sequencer::CaptureThumbnailFromCameraCutBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.h, строка 54 · prototype

```
bool UE::Sequencer::CaptureThumbnailFromCameraCutBlocking(UObject & Asset,FSequencer & Sequencer,const FSequencerThumbnailCaptureSettings & Settings)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090524)

Комментарий исходника

```
Attempts to locate a camera from any camera cut track within the specified movie scene and invokes 
CaptureFrameCallback with the identified camera and the corresponding frame based on the provided Settings.

@param Asset The asset into which the thumbnail is supposed to be saved.
@param Sequencer The sequencer used to animate objects during the thumbnail capture process.
@param Settings The configuration settings to be used for capturing the thumbnail.

Pre-call: The sequencer's focus state is focused on MovieScene.
Post-call: The sequencer's focus state is focused on MovieScene.

@return True if CaptureFrameCallback was invoked; otherwise, false.
```

<a id="sym-1090521"></a>

## UE::Sequencer::CaptureThumbnailFromViewportBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.h, строка 61 · prototype

```
void UE::Sequencer::CaptureThumbnailFromViewportBlocking(UObject & Asset)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090526)

Комментарий исходника

```
Captures the first active viewport as thumbnail for Asset.
```

<a id="sym-1090522"></a>

## UE::Sequencer::SetAssetThumbnail

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils.h, строка 64 · prototype

```
void UE::Sequencer::SetAssetThumbnail(UObject & Asset,const TArrayView64<FColor> & Bitmap)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090518)

Комментарий исходника

```
Saves Bitmap as thumbnail of Asset.
```

<a id="sym-1090523"></a>

## UE::Sequencer::Private::CaptureThumbnail

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils_CameraCuts.cpp, строка 21 · function

```
UTextureRenderTarget2D * UE::Sequencer::Private::CaptureThumbnail(FSequencer & Sequencer,const FFrameNumber & Frame)
```

AST с фрагментами · строки 21–73

```
26 Объявляет — constexpr int32 ThumbnailSize = ThumbnailTools::DefaultThumbnailSize;
30 Объявляет — const FQualifiedFrameTime RestoreTime = Sequencer.GetGlobalTime();
32 Вызывает MoveSceneTools::PreDrawThumbnailSetupSequencer(Sequencer, Frame)
33 Операция — ON_SCOPE_EXIT { // It's important to reset the time after the GPU has captured the texture, or we'll simply be capturing the current frame! if (RestoreTime.Time != Sequencer.GetGlobalTime().Time) { Sequencer.SetGlobalTime(RestoreTime.Time); } MoveSceneTools::PostDrawThumbnailCleanupSequencer(Sequencer); }
44 Объявляет — UCameraComponent* Component = Sequencer.GetLastEvaluatedCameraCut().Get();
45 Если (!Component)
47   Возвращает nullptr
51 Объявляет — FMinimalViewInfo ViewInfo;
52 Вызывает Component->GetCameraView(FApp::GetDeltaTime(), ViewInfo)
54 Записывает в ViewInfo.AspectRatio значение 1.0f
56 Объявляет — UTextureRenderTarget2D* RenderTarget2D = UKismetRenderingLibrary::CreateRenderTarget2D( Component, ThumbnailSize, ThumbnailSize, RTF_RGBA8_SRGB );
59 Объявляет — FTextureRenderTargetResource* RenderTarget = RenderTarget2D->GameThread_GetRenderTargetResource();
62 Вызывает MoveSceneTools::DrawViewportThumbnail( *RenderTarget, { ThumbnailSize, ThumbnailSize }, *GWorld->Scene, ViewInfo, EThumbnailQuality::Best, &Component->PostProcessSettings )
68 Объявляет — FRenderCommandFence Fence;
69 Вызывает Fence.BeginFence()
70 Вызывает Fence.Wait()
72 Возвращает RenderTarget2D
```

<a id="sym-1090524"></a>

## UE::Sequencer::CaptureThumbnailFromCameraCutBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils_CameraCuts.cpp, строка 78 · function

```
bool UE::Sequencer::CaptureThumbnailFromCameraCutBlocking(UObject & Asset,FSequencer & Sequencer,const FSequencerThumbnailCaptureSettings & Settings)
```

AST с фрагментами · строки 78–97

```
84 Объявляет — const FFrameNumber Frame = GetFrameByRule(Sequencer, Settings.CaptureFrameLocationRule);
85 Если (UTextureRenderTarget2D* RenderTarget2D = Private::CaptureThumbnail(Sequencer, Frame))
87   Операция — ON_SCOPE_EXIT{ RenderTarget2D->ReleaseResource(); }
88   Объявляет — FTextureRenderTargetResource* RenderTarget = RenderTarget2D->GameThread_GetRenderTargetResource();
90   Объявляет — TArray<FColor> Color;
91   Вызывает RenderTarget->ReadPixels(Color)
92   Вызывает SetAssetThumbnail(Asset, Color)
93   Возвращает true
96 Возвращает false
```

<a id="sym-1090525"></a>

## UE::Sequencer::PrivateThumbnailCapture::FindActiveViewportThenAnyWithCinematicPreview

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils_Viewport.cpp, строка 16 · function

```
FViewport * UE::Sequencer::PrivateThumbnailCapture::FindActiveViewportThenAnyWithCinematicPreview()
```

AST · строки 16–34

```
18 Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
19 Если (Viewport)
21   Возвращает Viewport
25 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
27   Если (LevelVC && LevelVC->AllowsCinematicControl() && LevelVC->Viewport)
29     Возвращает LevelVC->Viewport
33 Возвращает nullptr
```

<a id="sym-1090526"></a>

## UE::Sequencer::CaptureThumbnailFromViewportBlocking

Source/Editor/Sequencer/Private/Misc/Thumbnail/ThumbnailCaptureUtils_Viewport.cpp, строка 39 · function

```
void UE::Sequencer::CaptureThumbnailFromViewportBlocking(UObject & Asset)
```

AST с фрагментами · строки 39–78

```
41 Если (!GCurrentLevelEditingViewportClient)
43   Завершает вызов без значения
45 Объявляет — FViewport* Viewport = PrivateThumbnailCapture::FindActiveViewportThenAnyWithCinematicPreview();
46 Если (!Viewport)
48   Завершает вызов без значения
51 Объявляет — const bool bIsInGameView = GCurrentLevelEditingViewportClient->IsInGameView();
52 Объявляет — FLevelEditorViewportClient* const OldViewportClient = GCurrentLevelEditingViewportClient;
54 Вызывает GCurrentLevelEditingViewportClient->SetGameView(true)
56 Записывает в GCurrentLevelEditingViewportClient значение nullptr
57 Операция — ON_SCOPE_EXIT { // Redraw viewport to have the yellow highlight again GCurrentLevelEditingViewportClient = OldViewportClient
61 Вызывает GCurrentLevelEditingViewportClient->SetGameView(bIsInGameView)
64 Если (!bIsInGameView )
66   Вызывает GCurrentLevelEditingViewportClient->ShowWidget(true)
69 Вызывает Viewport->Draw()
```

<a id="sym-1090527"></a>

## UE::Sequencer::MakePopoutTransportControls

Source/Editor/Sequencer/Private/Misc/TransportControlsHelper.cpp, строка 17 · function

```
TSharedRef<SPopoutTabInlineContent> UE::Sequencer::MakePopoutTransportControls(const TSharedRef<ISequencer> & InSequencer,const TSharedPtr<FTabManager> & InTabManager,const TSharedPtr<SWidget> & InOverriddenContent)
```

AST · строки 17–68

```
20 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer->GetSequencerSettings();
21 Вызывает check(SequencerSettings)
23 Объявляет — const FName TabId = FName(*FString::Printf(TEXT("Sequencer.TransportControls.%s"), *SequencerSettings->GetName()));
24 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = InSequencer;
25 Объявляет — const TSharedPtr<SWidget> Content = InOverriddenContent.IsValid() ? InOverriddenContent : InSequencer->MakeTransportControls(true);
28 Возвращает SNew(SPopoutTabInlineContent) .TabManager(InTabManager) .TabRole(ETabRole::PanelTab) .TabId(TabId) .TabDisplayName(LOCTEXT("TransportControlsTabName", "Transport")) .TabIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Transport.Looping"))) .TabGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .AutosizeWhenFloating(true) .HideDockTabStackTab(true) .ContentHAlign(HAlign_Fill) .InitiallyPoppedOut(SequencerSettings->ShouldRestoreTransportControlsPoppedOut()) .OnPopoutStateChanged_Lambda([WeakSequencer](const bool bInPoppedOut) { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); USequencerSettings* const SequencerSettings = Sequencer.IsValid() ? Sequencer->GetSequencerSettings() : nullptr; if (!SequencerSettings) { return; } // Live current state SequencerSettings->SetTransportControlsPoppedOut(bInPoppedOut); // Only update the restore preference when transport controls are actually being shown. // If they are being hidden, the popout is closed as a side effect and should not erase // the user's preferred popped-out mode. if (SequencerSettings->ShouldShowTransportControls()) { SequencerSettings->SetRestoreTransportControlsPoppedOut(bInPoppedOut); } }) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Content.ToSharedRef() ] ]
```

<a id="sym-1090528"></a>

## UE::Sequencer::MakePopoutTransportControls::__anon297e2a0c0102

Source/Editor/Sequencer/Private/Misc/TransportControlsHelper.cpp, строка 40 · function

```
UE::Sequencer::MakePopoutTransportControls::__anon297e2a0c0102(const bool bInPoppedOut)
```

Лямбда AST · строки 40–59

```
39 Захват лямбды — [WeakSequencer]
41 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
42 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.IsValid() ? Sequencer->GetSequencerSettings() : nullptr;
44 Если (!SequencerSettings)
46   Завершает вызов без значения
50 Вызывает SequencerSettings->SetTransportControlsPoppedOut(bInPoppedOut)
55 Если (SequencerSettings->ShouldShowTransportControls())
57   Вызывает SequencerSettings->SetRestoreTransportControlsPoppedOut(bInPoppedOut)
```

<a id="sym-1090529"></a>

## UE::Sequencer::IsPopoutTransportControlsVisible

Source/Editor/Sequencer/Private/Misc/TransportControlsHelper.cpp, строка 70 · function

```
bool UE::Sequencer::IsPopoutTransportControlsVisible(const TSharedRef<ISequencer> & InSequencer,const bool bWantsToShowTransportControls)
```

AST · строки 70–90

```
74 Объявляет — const UMovieSceneSequence* const RootSequence = InSequencer->GetRootMovieSceneSequence();
75 Если (!RootSequence || !RootSequence->IsA<ULevelSequence>())
77   Возвращает true
81 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer->GetSequencerSettings();
82 Если (!SequencerSettings || !SequencerSettings->ShouldShowTransportControls() || SequencerSettings->ShouldRestoreTransportControlsPoppedOut())
86   Возвращает false
89 Возвращает bWantsToShowTransportControls
```

<a id="sym-1090530"></a>

## UE::Sequencer::MakePopoutTransportControls

Source/Editor/Sequencer/Private/Misc/TransportControlsHelper.h, строка 20 · prototype

```
TSharedRef<SPopoutTabInlineContent> UE::Sequencer::MakePopoutTransportControls(const TSharedRef<ISequencer> & InSequencer,const TSharedPtr<FTabManager> & InTabManager,const TSharedPtr<SWidget> & InOverriddenContent=nullptr)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090527)

Комментарий исходника

```
Create a transport controls panel that can be popped out.
This ensures the Sequencer and Curve Editor use the same example popout widget settings.
```

<a id="sym-1090531"></a>

## UE::Sequencer::IsPopoutTransportControlsVisible

Source/Editor/Sequencer/Private/Misc/TransportControlsHelper.h, строка 30 · prototype

```
bool UE::Sequencer::IsPopoutTransportControlsVisible(const TSharedRef<ISequencer> & InSequencer,const bool bWantsToShowTransportControls)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090529)

Комментарий исходника

```
Determines if a transport control that can be popped out is visible in its inline content, or hidden 
due to being popped out or bWantsToShowTransportControls is false. This function is set up like this to
enable its use with other systems that want a transport control that can be popped out with its own
visibility for the transport controls. The popped out state overrides visibility everywhere, but when not
popped out, visibility should be taken from the system that defines the inline content.
```

<a id="sym-1090532"></a>

## FMovieSceneSequenceEditor::Find

Source/Editor/Sequencer/Private/MovieSceneSequenceEditor.cpp, строка 9 · function

```
FMovieSceneSequenceEditor * FMovieSceneSequenceEditor::Find(UMovieSceneSequence * InSequence)
```

AST · строки 9–13

```
11 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
12 Возвращает InSequence ? SequencerModule.FindSequenceEditor(InSequence->GetClass()) : nullptr
```

<a id="sym-1090533"></a>

## FMovieSceneSequenceEditor::SupportsEvents

Source/Editor/Sequencer/Private/MovieSceneSequenceEditor.cpp, строка 15 · function

```
bool FMovieSceneSequenceEditor::SupportsEvents(UMovieSceneSequence * InSequence) const
```

Возвращает результат CanCreateEvents с аргументами InSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CanCreateEvents(InSequence)
```

<a id="sym-1090534"></a>

## FMovieSceneSequenceEditor::SupportsDirectorBlueprint

Source/Editor/Sequencer/Private/MovieSceneSequenceEditor.cpp, строка 20 · function

```
bool FMovieSceneSequenceEditor::SupportsDirectorBlueprint(UMovieSceneSequence * InSequence) const
```

Возвращает результат CanCreateDirectorBlueprint с аргументами InSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает CanCreateDirectorBlueprint(InSequence)
```

<a id="sym-1090535"></a>

## FMovieSceneSequenceEditor::FindDirectorBlueprint

Source/Editor/Sequencer/Private/MovieSceneSequenceEditor.cpp, строка 25 · function

```
UBlueprint * FMovieSceneSequenceEditor::FindDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

Возвращает результат GetBlueprintForSequence с аргументами Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetBlueprintForSequence(Sequence)
```

<a id="sym-1090536"></a>

## FMovieSceneSequenceEditor::GetOrCreateDirectorBlueprint

Source/Editor/Sequencer/Private/MovieSceneSequenceEditor.cpp, строка 30 · function

```
UBlueprint * FMovieSceneSequenceEditor::GetOrCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 30–59

```
32 Если (!SupportsDirectorBlueprint(Sequence))
34   Возвращает nullptr
37 Объявляет — UBlueprint* Blueprint = GetBlueprintForSequence(Sequence);
38 Если (!Blueprint)
40   Записывает в Blueprint значение CreateBlueprintForSequence(Sequence)
43   Объявляет — UObject* AssetObject = Sequence;
44   Цикл с условием — while (AssetObject)
46     Если (AssetObject->IsAsset())
48       Выходит из ближайшего цикла или switch — break;
50     Записывает в AssetObject значение AssetObject->GetOuter()
53   Если (AssetObject)
55     Вызывает FBlueprintActionDatabase::Get().RefreshAssetActions(AssetObject)
58 Возвращает Blueprint
```

<a id="sym-1090537"></a>

## UE::Sequencer::HasKeyableAreas

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 29 · function

```
bool UE::Sequencer::HasKeyableAreas(const FViewModel & ViewModel)
```

AST · строки 29–46

```
31 Перебор — for (TSharedPtr<FChannelGroupModel> ChannelGroup : ViewModel.GetDescendantsOfType<FChannelGroupModel>())
33   Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
35     Если (TViewModelPtr<FChannelModel> Channel = WeakChannel.Pin())
37       Если (Channel->GetKeyArea())
39         Возвращает true
45 Возвращает false
```

<a id="sym-1090538"></a>

## FMovieSceneTrackEditor::FMovieSceneTrackEditor

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 49 · function

```
FMovieSceneTrackEditor::FMovieSceneTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 49–52

```
50 Инициализирует — : WeakSequencerPtr(InSequencer)
51 Пустое тело функции.
```

<a id="sym-1090539"></a>

## FMovieSceneTrackEditor::~FMovieSceneTrackEditor

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 54 · function

```
FMovieSceneTrackEditor::~FMovieSceneTrackEditor()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1090540"></a>

## FMovieSceneTrackEditor::GetMovieSceneSequence

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 58 · function

```
UMovieSceneSequence * FMovieSceneTrackEditor::GetMovieSceneSequence() const
```

AST · строки 58–61

```
60 Возвращает WeakSequencerPtr.Pin()->GetFocusedMovieSceneSequence()
```

<a id="sym-1090541"></a>

## FMovieSceneTrackEditor::GetTimeForKey

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 66 · function

```
FFrameNumber FMovieSceneTrackEditor::GetTimeForKey()
```

AST · строки 66–76

```
68 Если (bKeying && NextKeyTime.IsSet())
70   Возвращает NextKeyTime.GetValue()
74 Объявляет — TSharedPtr<ISequencer> SequencerPin = WeakSequencerPtr.Pin();
75 Возвращает SequencerPin.IsValid() ? SequencerPin->GetLocalTime().Time.FrameNumber : FFrameNumber(0)
```

<a id="sym-1090542"></a>

## FMovieSceneTrackEditor::BeginKeying

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 78 · function

```
void FMovieSceneTrackEditor::BeginKeying(FFrameNumber InFrameNumber)
```

AST · строки 78–82

```
80 Записывает в bKeying значение true
81 Записывает в NextKeyTime значение InFrameNumber
```

<a id="sym-1090543"></a>

## FMovieSceneTrackEditor::EndKeying

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 84 · function

```
void FMovieSceneTrackEditor::EndKeying()
```

AST · строки 84–88

```
86 Записывает в bKeying значение false
87 Вызывает NextKeyTime.Reset()
```

<a id="sym-1090544"></a>

## FMovieSceneTrackEditor::UpdatePlaybackRange

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 90 · function

```
void FMovieSceneTrackEditor::UpdatePlaybackRange()
```

AST · строки 90–97

```
92 Объявляет — TSharedPtr<ISequencer> SequencerPin = WeakSequencerPtr.Pin();
93 Если ( SequencerPin.IsValid() )
95   Вызывает SequencerPin->UpdatePlaybackRange()
```

<a id="sym-1090545"></a>

## FMovieSceneTrackEditor::MakeSectionInterface

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 99 · function

```
TSharedRef<ISequencerSection> FMovieSceneTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 99–102

```
101 Возвращает MakeShared<FSequencerSection>(SectionObject)
```

<a id="sym-1090546"></a>

## FMovieSceneTrackEditor::AnimatablePropertyChanged

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 104 · function

```
void FMovieSceneTrackEditor::AnimatablePropertyChanged(FOnKeyProperty OnKeyProperty)
```

AST · строки 104–170

```
106 Вызывает check(OnKeyProperty.IsBound())
109 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetMovieSceneSequence();
110 Если (MovieSceneSequence)
112   Объявляет — FFrameNumber KeyTime = GetTimeForKey();
115   Вызывает MovieSceneSequence->SetFlags(RF_Transactional)
118   Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
119   Объявляет — FScopedTransaction AutoKeyTransaction( NSLOCTEXT("AnimatablePropertyTool", "PropertyChanged", "Animatable Property Changed"), bShouldActuallyTransact );
121   Объявляет — FKeyPropertyResult KeyPropertyResult = OnKeyProperty.Execute( KeyTime );
124   Объявляет — const bool bInProperSlateThread = (IsInGameThread() || IsInSlateThread() || IsInAsyncLoadingThread());
125   Если (bInProperSlateThread && FSlateApplication::Get().GetModifierKeys().IsShiftDown())
127     Перебор — for (TWeakObjectPtr<UMovieSceneSection> NewSection : KeyPropertyResult.SectionsCreated)
129       Если (NewSection.IsValid() && NewSection.Get()->HasEndFrame())
131         Записывает в NextKeyTime значение NewSection.Get()->GetExclusiveEndFrame()
132         Выходит из ближайшего цикла или switch — break;
137   Если (KeyPropertyResult.bTrackCreated)
140     Вызывает WeakSequencerPtr.Pin()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::RefreshAllImmediately )
142   Иначе
142     Если (KeyPropertyResult.bTrackModified)
144       Вызывает WeakSequencerPtr.Pin()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
146     Иначе
146       Если (KeyPropertyResult.bKeyCreated)
148         Вызывает WeakSequencerPtr.Pin()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
150       Иначе
155         Объявляет — UMovieSceneSequence* FocusedSequence = WeakSequencerPtr.Pin()->GetFocusedMovieSceneSequence();
156         Если (FocusedSequence)
158           Вызывает WeakSequencerPtr.Pin()->SuppressAutoEvaluation(FocusedSequence, FocusedSequence->GetSignature())
163   Если (KeyPropertyResult.bHandleCreated)
165     Вызывает WeakSequencerPtr.Pin()->ExternalSelectionHasChanged()
168   Вызывает UpdatePlaybackRange()
```

<a id="sym-1090547"></a>

## FMovieSceneTrackEditor::FindOrCreateHandleToObject

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 173 · function

```
FMovieSceneTrackEditor::FFindOrCreateHandleResult FMovieSceneTrackEditor::FindOrCreateHandleToObject(UObject * Object,bool bCreateHandleIfMissing,const FName & CreatedFolderName)
```

AST · строки 173–185

```
175 Объявляет — FGuid ObjectBindingID = GetSequencer()->GetHandleToObject(Object, false);
176 Если (ObjectBindingID.IsValid() || !bCreateHandleIfMissing)
178   Возвращает FFindOrCreateHandleResult{ ObjectBindingID, false }
181 Объявляет — FFindOrCreateHandleResult Result;
182 Записывает в Result.Handle значение GetSequencer()->GetHandleToObject(Object, true, CreatedFolderName)
183 Записывает в Result.bWasCreated значение Result.Handle.IsValid()
184 Возвращает Result
```

<a id="sym-1090548"></a>

## FMovieSceneTrackEditor::FindOrCreateTrackForObject

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 188 · function

```
FMovieSceneTrackEditor::FFindOrCreateTrackResult FMovieSceneTrackEditor::FindOrCreateTrackForObject(const FGuid & ObjectHandle,TSubclassOf<UMovieSceneTrack> TrackClass,FName PropertyName,bool bCreateTrackIfMissing)
```

AST · строки 188–205

```
190 Объявляет — FFindOrCreateTrackResult Result;
191 Объявляет — bool bTrackExisted;
193 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
194 Записывает в Result.Track значение MovieScene->FindTrack( TrackClass, ObjectHandle, PropertyName )
195 Записывает в bTrackExisted значение Result.Track != nullptr
197 Если (!Result.Track && bCreateTrackIfMissing)
199   Записывает в Result.Track значение AddTrack(MovieScene, ObjectHandle, TrackClass, PropertyName)
202 Записывает в Result.bWasCreated значение bTrackExisted == false && Result.Track != nullptr
204 Возвращает Result
```

<a id="sym-1090549"></a>

## FMovieSceneTrackEditor::GetSequencer

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 207 · function

```
TSharedPtr<ISequencer> FMovieSceneTrackEditor::GetSequencer() const
```

AST · строки 207–210

```
209 Возвращает WeakSequencerPtr.IsValid() ? WeakSequencerPtr.Pin() : nullptr
```

<a id="sym-1090550"></a>

## FMovieSceneTrackEditor::GetDisplayName

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 212 · function

```
FText FMovieSceneTrackEditor::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FText::GetEmpty()
```

<a id="sym-1090551"></a>

## FMovieSceneTrackEditor::AddTrack

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 217 · function

```
UMovieSceneTrack * FMovieSceneTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

Возвращает результат FocusedMovieScene->AddTrack с аргументами TrackClass, ObjectHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FocusedMovieScene->AddTrack(TrackClass, ObjectHandle)
```

<a id="sym-1090552"></a>

## FMovieSceneTrackEditor::BindCommands

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 222 · function

```
void FMovieSceneTrackEditor::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-1090553"></a>

## FMovieSceneTrackEditor::BuildPinnedAddTrackMenu

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 226 · function

```
void FMovieSceneTrackEditor::BuildPinnedAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-1090554"></a>

## FMovieSceneTrackEditor::BuildAddTrackMenu

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 230 · function

```
void FMovieSceneTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1090555"></a>

## FMovieSceneTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 234 · function

```
void FMovieSceneTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-1090556"></a>

## FMovieSceneTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 238 · function

```
void FMovieSceneTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 238–240

```
239 Пустое тело функции.
```

<a id="sym-1090557"></a>

## FMovieSceneTrackEditor::BuildOutlinerColumnWidget

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 242 · function

```
TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 242–342

```
244 Объявляет — using namespace UE::Sequencer;
246 Объявляет — TViewModelPtr<ITrackExtension> TrackModel = Params.ViewModel->FindAncestorOfType<ITrackExtension>(true);
247 Объявляет — TViewModelPtr<ITrackRowExtension> TrackRowModel = Params.ViewModel.ImplicitCast();
248 Объявляет — UMovieSceneTrack* Track = TrackModel ? TrackModel->GetTrack() : nullptr;
250 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = Params.Editor->CastThisShared<FSequencerEditorViewModel>();
251 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Params.ViewModel.ImplicitCast();
252 Если (!Track || !Editor || !OutlinerItem)
254   Возвращает SNullWidget::NullWidget
257 Если (ColumnName == FCommonOutlinerNames::Label)
259   Возвращает SNew(SOutlinerItemViewBase, OutlinerItem, Params.Editor, Params.TreeViewRow)
262 Если (ColumnName == FCommonOutlinerNames::Edit)
264   Объявляет — TOptional<FViewModelChildren> TopLevelChannels = Params.ViewModel->FindChildList(FTrackModel::GetTopLevelChannelGroupType());
265   Объявляет — TSharedPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannels ? TopLevelChannels->FindFirstChildOfType<FChannelGroupModel>() : nullptr;
266   Если (TopLevelChannel)
268     Возвращает SNew(SKeyAreaEditorSwitcher, TopLevelChannel, Editor)
271   Объявляет — TAttribute<bool> IsHovered = MakeAttributeSP(Params.TreeViewRow, &ISequencerTreeViewRow::IsHovered);
273   Объявляет — FBuildEditWidgetParams EditWidgetParams(Params);
274   Записывает в EditWidgetParams.NodeIsHovered значение IsHovered
275   Записывает в EditWidgetParams.RowIndex значение TrackRowModel ? TrackRowModel->GetRowIndex() : 0
276   Если (Params.ViewModel->FindAncestorOfType<ITrackExtension>())
278     Записывает в EditWidgetParams.TrackInsertRowIndex значение TrackRowModel ? TrackRowModel->GetRowIndex() : 0
280   Иначе
280     Если (Track && Track->SupportsMultipleRows())
282       Записывает в EditWidgetParams.TrackInsertRowIndex значение Track->GetMaxRowIndex() + 1
284   Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = Params.ViewModel->FindAncestorOfType<IObjectBindingExtension>();
285   Возвращает BuildOutlinerEditColumnWidget(ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid(), Track, EditWidgetParams)
288 Если (ColumnName == FCommonOutlinerNames::Add)
290   Объявляет — TAttribute<bool> IsHovered = MakeAttributeSP(Params.TreeViewRow, &ISequencerTreeViewRow::IsHovered);
293   Объявляет — FBuildEditWidgetParams EditWidgetParams(Params);
294   Записывает в EditWidgetParams.NodeIsHovered значение IsHovered
295   Записывает в EditWidgetParams.RowIndex значение TrackRowModel ? TrackRowModel->GetRowIndex() : 0
296   Если (Params.ViewModel->FindAncestorOfType<ITrackExtension>())
298     Записывает в EditWidgetParams.TrackInsertRowIndex значение TrackRowModel ? TrackRowModel->GetRowIndex() : 0
300   Иначе
300     Если (Track && Track->SupportsMultipleRows())
302       Записывает в EditWidgetParams.TrackInsertRowIndex значение Track->GetMaxRowIndex() + 1
304   Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = Params.ViewModel->FindAncestorOfType<IObjectBindingExtension>();
305   Возвращает BuildOutlinerEditWidget(ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid(), Track, EditWidgetParams)
308 Если (ColumnName == FCommonOutlinerNames::KeyFrame)
310   Если (HasKeyableAreas(*Params.ViewModel))
312     Объявляет — EKeyNavigationButtons Buttons = EKeyNavigationButtons::AddKey;
314     Возвращает SNew(SSequencerKeyNavigationButtons, Params.ViewModel, Editor->GetSequencer()) .Buttons(Buttons)
318   Возвращает nullptr
321 Если (ColumnName == FCommonOutlinerNames::Nav)
323   Если (HasKeyableAreas(*Params.ViewModel))
325     Объявляет — EKeyNavigationButtons Buttons = Params.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) ? EKeyNavigationButtons::NavOnly : EKeyNavigationButtons::All;
329     Возвращает SNew(SSequencerKeyNavigationButtons, Params.ViewModel, Editor->GetSequencer()) .Buttons(Buttons)
333   Возвращает nullptr
336 Если (ColumnName == FCommonOutlinerNames::ColorPicker)
338   Возвращает SNew(SOutlinerTrackColorPicker, Params.ViewModel.ImplicitCast(), Params.Editor)
341 Возвращает nullptr
```

<a id="sym-1090558"></a>

## FMovieSceneTrackEditor::BuildOutlinerEditWidget

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 344 · function

```
TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 344–379

```
346 Объявляет — const bool bHasSections = Track && Track->GetSupportedBlendTypes().Num() > 0;
347 Объявляет — const bool bHasDecorations = SequencerHelpers::HasCompatibleDecorations(Track);
349 Если (bHasSections || bHasDecorations)
351   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
353   Объявляет — const int32 RowIndex = Params.TrackInsertRowIndex;
354   Объявляет — auto SubMenuCallback = [=, this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); // Add section creation entries if track supports sections if (bHasSections) { FSequencerUtilities::PopulateMenu_CreateNewSection(MenuBuilder, RowIndex, Track, WeakSequencer); } // Add decoration entries if track supports decorations if (bHasDecorations) { SequencerHelpers::BuildDecorationMenu(MenuBuilder, Track, Track->FindObjectBindingGuid(), WeakSequencer); } return MenuBuilder.MakeWidget(); };
373   Возвращает UE::Sequencer::MakeAddButton(NSLOCTEXT("MovieSceneTrackEditor", "AddSection", "Section"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
375 Иначе
377   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1090559"></a>

## FMovieSceneTrackEditor::BuildOutlinerEditWidget::__anonaee024ba0102

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 355 · function

```
TSharedRef<SWidget> FMovieSceneTrackEditor::BuildOutlinerEditWidget::__anonaee024ba0102()
```

Лямбда AST · строки 355–371

```
354 Захват лямбды — [=, this]
356 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
359 Если (bHasSections)
361   Вызывает FSequencerUtilities::PopulateMenu_CreateNewSection(MenuBuilder, RowIndex, Track, WeakSequencer)
365 Если (bHasDecorations)
367   Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Track, Track->FindObjectBindingGuid(), WeakSequencer)
370 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090560"></a>

## FMovieSceneTrackEditor::BuildOutlinerEditColumnWidget

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 381 · function

```
TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerEditColumnWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 381–384

```
383 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1090561"></a>

## FMovieSceneTrackEditor::BuildTrackContextMenu

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 386 · function

```
void FMovieSceneTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 386–388

```
387 Пустое тело функции.
```

<a id="sym-1090562"></a>

## FMovieSceneTrackEditor::BuildTrackSidebarMenu

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 390 · function

```
void FMovieSceneTrackEditor::BuildTrackSidebarMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

Передаёт управление BuildTrackContextMenu с аргументами MenuBuilder, Track. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает BuildTrackContextMenu(MenuBuilder, Track)
```

<a id="sym-1090563"></a>

## FMovieSceneTrackEditor::HandleAssetAdded

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 395 · function

```
bool FMovieSceneTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 395–398

```
397 Возвращает false
```

<a id="sym-1090564"></a>

## FMovieSceneTrackEditor::OnAllowDrop

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 400 · function

```
bool FMovieSceneTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 400–403

```
402 Возвращает false
```

<a id="sym-1090565"></a>

## FMovieSceneTrackEditor::OnDrop

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 405 · function

```
FReply FMovieSceneTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает FReply::Unhandled()
```

<a id="sym-1090566"></a>

## FMovieSceneTrackEditor::OnInitialize

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 410 · function

```
void FMovieSceneTrackEditor::OnInitialize()
```

AST · строки 410–412

```
411 Пустое тело функции.
```

<a id="sym-1090567"></a>

## FMovieSceneTrackEditor::OnRelease

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 414 · function

```
void FMovieSceneTrackEditor::OnRelease()
```

AST · строки 414–416

```
415 Пустое тело функции.
```

<a id="sym-1090568"></a>

## FMovieSceneTrackEditor::Tick

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 418 · function

```
void FMovieSceneTrackEditor::Tick(float DeltaTime)
```

AST · строки 418–420

```
419 Пустое тело функции.
```

<a id="sym-1090569"></a>

## FMovieSceneTrackEditor::GetFocusedMovieScene

Source/Editor/Sequencer/Private/MovieSceneTrackEditor.cpp, строка 422 · function

```
UMovieScene * FMovieSceneTrackEditor::GetFocusedMovieScene() const
```

AST · строки 422–426

```
424 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
425 Возвращает FocusedSequence->GetMovieScene()
```

<a id="sym-1090570"></a>

## SExposeBindingWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 13 · function

```
SExposeBindingWidget::SLATE_BEGIN_ARGS(SExposeBindingWidget)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1090571"></a>

## SExposeBindingWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 14 · prototype

```
SExposeBindingWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1090572"></a>

## SExposeBindingWidget::Reconstruct

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 21 · prototype

```
void SExposeBindingWidget::Reconstruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1090573"></a>

## SExposeBindingWidget::OnNewTextCommitted

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 23 · prototype

```
void SExposeBindingWidget::OnNewTextCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1090574"></a>

## SExposeBindingWidget::ExposeAsName

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 25 · prototype

```
void SExposeBindingWidget::ExposeAsName(FName InNewName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1090575"></a>

## SExposeBindingWidget::RemoveFromExposedName

Source/Editor/Sequencer/Private/SExposeBindingWidget.h, строка 27 · prototype

```
FReply SExposeBindingWidget::RemoveFromExposedName(FName InNameToRemove)
```

Реализация для этой записи пока не установлена.

<a id="sym-1090576"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::Construct

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.cpp, строка 18 · function

```
void UE::Sequencer::SKeyAreaEditorSwitcher::Construct(const FArguments & InArgs,TSharedPtr<FChannelGroupModel> InModel,TWeakPtr<FSequencerEditorViewModel> InWeakEditorModel)
```

AST · строки 18–25

```
20 Записывает в WeakModel значение InModel
21 Записывает в WeakEditorModel значение InWeakEditorModel
22 Записывает в CachedChannelsSerialNumber значение 0
24 Вызывает SetVisibility(MakeAttributeSP(this, &SKeyAreaEditorSwitcher::ComputeVisibility))
```

<a id="sym-1090577"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::GetWidgetIndex

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.cpp, строка 27 · function

```
int32 UE::Sequencer::SKeyAreaEditorSwitcher::GetWidgetIndex() const
```

AST · строки 27–30

```
29 Возвращает VisibleIndex
```

<a id="sym-1090578"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::ComputeVisibility

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.cpp, строка 32 · function

```
EVisibility UE::Sequencer::SKeyAreaEditorSwitcher::ComputeVisibility() const
```

AST · строки 32–37

```
34 Возвращает VisibleIndex != INDEX_NONE ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090579"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::Rebuild

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.cpp, строка 39 · function

```
void UE::Sequencer::SKeyAreaEditorSwitcher::Rebuild()
```

AST · строки 39–78

```
41 Объявляет — TSharedPtr<FChannelGroupModel> Model = WeakModel.Pin();
42 Объявляет — TSharedPtr<FSequencerEditorViewModel> Editor = WeakEditorModel.Pin();
43 Если (!Model || !Editor)
46   Вызывает CachedKeyAreas.Empty()
49   Операция — ChildSlot [ SNullWidget::NullWidget ]
53   Завершает вызов без значения
56 Вызывает SetEnabled(MakeAttributeSP(Editor.ToSharedRef(), &FEditorViewModel::IsEditable))
57 Записывает в VisibleIndex значение INDEX_NONE
59 Объявляет — TSharedRef<SWidgetSwitcher> Switcher = SNew(SWidgetSwitcher) .WidgetIndex(this, &SKeyAreaEditorSwitcher::GetWidgetIndex);
62 Объявляет — TSharedPtr<IObjectBindingExtension> ParentObjectBinding = Model->FindAncestorOfType<IObjectBindingExtension>();
63 Объявляет — FGuid ObjectBindingID = ParentObjectBinding.IsValid() ? ParentObjectBinding->GetObjectGuid() : FGuid();
65 Перебор — for (TSharedRef<IKeyArea> KeyArea : CachedKeyAreas)
67   Операция — Switcher->AddSlot() .HAlign(HAlign_Left) [ KeyArea->CreateKeyEditor(Editor->GetSequencer(), ObjectBindingID) ]
74 Операция — ChildSlot [ Switcher ]
```

<a id="sym-1090580"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::Tick

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.cpp, строка 80 · function

```
void UE::Sequencer::SKeyAreaEditorSwitcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 80–122

```
82 Объявляет — TSharedPtr<FChannelGroupModel> Model = WeakModel.Pin();
83 Объявляет — TSharedPtr<FSequencerEditorViewModel> Editor = WeakEditorModel.Pin();
84 Если (!Model || !Editor)
86   Если (CachedKeyAreas.Num() != 0)
88     Вызывает CachedKeyAreas.Empty()
91     Вызывает Rebuild()
93   Завершает вызов без значения
95 Иначе
97   Объявляет — const uint32 NewChannelsSerialNumber = Model->GetChannelsSerialNumber();
98   Объявляет — const bool bRebuild = (NewChannelsSerialNumber != CachedChannelsSerialNumber);
99   Если (bRebuild)
101     Записывает в CachedChannelsSerialNumber значение NewChannelsSerialNumber
102     Записывает в CachedKeyAreas значение Model->GetAllKeyAreas()
103     Цикл — for (int32 Index = CachedKeyAreas.Num()-1; Index >= 0; --Index)
105       Если (!CachedKeyAreas[Index]->CanCreateKeyEditor())
107         Вызывает CachedKeyAreas.RemoveAtSwap(Index)
110     Вызывает Rebuild()
114   Объявляет — TArray<UMovieSceneSection*> AllSections;
115   Перебор — for (const TSharedRef<IKeyArea>& KeyArea : CachedKeyAreas)
117     Вызывает AllSections.Add(KeyArea->GetOwningSection())
120   Записывает в VisibleIndex значение SequencerHelpers::GetSectionFromTime(AllSections, Editor->GetSequencer()->GetLocalTime().Time.FrameNumber)
```

<a id="sym-1090581"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 23 · function

```
UE::Sequencer::SKeyAreaEditorSwitcher::SLATE_BEGIN_ARGS(SKeyAreaEditorSwitcher)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1090582"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 24 · prototype

```
UE::Sequencer::SKeyAreaEditorSwitcher::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1090583"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::Rebuild

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 30 · prototype

```
void UE::Sequencer::SKeyAreaEditorSwitcher::Rebuild()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090579)

Комментарий исходника

```
Rebuild this widget from its cached key area node
```

<a id="sym-1090584"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::Tick

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 35 · prototype

```
void UE::Sequencer::SKeyAreaEditorSwitcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090580)

Комментарий исходника

```
Tick this widget. Updates the currently visible key editor
```

<a id="sym-1090585"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::GetWidgetIndex

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 37 · prototype

```
int32 UE::Sequencer::SKeyAreaEditorSwitcher::GetWidgetIndex() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090577)

<a id="sym-1090586"></a>

## UE::Sequencer::SKeyAreaEditorSwitcher::ComputeVisibility

Source/Editor/Sequencer/Private/SKeyAreaEditorSwitcher.h, строка 39 · prototype

```
EVisibility UE::Sequencer::SKeyAreaEditorSwitcher::ComputeVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090578)

<a id="sym-1090587"></a>

## SSequenceBindingNodeRow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 40 · function

```
SSequenceBindingNodeRow::SLATE_BEGIN_ARGS(SSequenceBindingNodeRow)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1090588"></a>

## SSequenceBindingNodeRow::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 41 · prototype

```
SSequenceBindingNodeRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1090589"></a>

## SSequenceBindingNodeRow::Construct

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 48 · function

```
void SSequenceBindingNodeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<FSequenceBindingNode> InBindingNode,TWeakPtr<SObjectBindingTagManager> InWeakTabManager)
```

AST · строки 48–55

```
50 Записывает в WeakBindingNode значение InBindingNode
51 Записывает в WeakTabManager значение InWeakTabManager
53 Вызывает SMultiColumnTableRow<TSharedRef<FSequenceBindingNode>> ::Construct(FSuperRowType::FArguments().Padding(5.f), InOwnerTableView)
```

<a id="sym-1090590"></a>

## SSequenceBindingNodeRow::GenerateWidgetForColumn

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 59 · function

```
TSharedRef<SWidget> SSequenceBindingNodeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 59–87

```
61 Объявляет — TSharedPtr<FSequenceBindingNode> BindingNode = WeakBindingNode.Pin();
62 Если (!BindingNode)
64   Возвращает SNullWidget::NullWidget
67 Если (ColumnName == Column_Label)
69   Возвращает GenerateLabelContent(BindingNode)
71 Иначе
71   Если (ColumnName == Column_Tags)
73     Объявляет — TSharedRef<SWidget> TagContent = SNullWidget::NullWidget;
74     Если (BindingNode->BindingID.Guid.IsValid())
76       Записывает в TagContent значение GenerateTagsContent(BindingNode)
79     Возвращает SNew(SBox) .HeightOverride(24.f) [ TagContent ]
86 Возвращает SNullWidget::NullWidget
```

<a id="sym-1090591"></a>

## SSequenceBindingNodeRow::GenerateTagsContent

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 89 · function

```
TSharedRef<SWidget> SSequenceBindingNodeRow::GenerateTagsContent(TSharedPtr<FSequenceBindingNode> BindingNode)
```

AST · строки 89–140

```
91 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakTabManager.Pin()->GetSequencer();
92 Если (!Sequencer)
94   Возвращает SNullWidget::NullWidget
97 Объявляет — FObjectBindingTagCache* BindingCache = Sequencer->GetObjectBindingTagCache();
99 Объявляет — TArray<FName, TInlineAllocator<4>> AllTags;
101 Цикл — for (auto It = BindingCache->IterateTags(BindingNode->BindingID); It; ++It)
103   Вызывает AllTags.Add(It.Value())
106 Если (AllTags.Num() == 0)
108   Возвращает SNullWidget::NullWidget
111 Вызывает Algo::Sort(AllTags, [](const FName& A, const FName& B) { return A.Compare(B) < 0; })
113 Объявляет — TSharedRef<SHorizontalBox> PillBox = SNew(SHorizontalBox);
115 Объявляет — FMargin Padding(0.f, 0.f, 4.f, 0.f);
117 Объявляет — bool bReadOnly = Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->IsReadOnly();
118 Перебор — for (FName TagName : AllTags)
120   Объявляет — FSimpleDelegate OnDeleted;
121   Если (!bReadOnly)
123     Записывает в OnDeleted значение FSimpleDelegate::CreateSP(this, &SSequenceBindingNodeRow::HandleDeleteClicked, TagName)
126   Операция — PillBox->AddSlot() .AutoWidth() .Padding(Padding) [ SNew(SObjectBindingTag) .ColorTint(BindingCache->GetTagColor(TagName)) .Text(FText::FromName(TagName)) .OnDeleted(OnDeleted) ]
136   Записывает в Padding значение FMargin(4.f, 0.f)
139 Возвращает PillBox
```

<a id="sym-1090592"></a>

## SSequenceBindingNodeRow::GenerateTagsContent::__anonae78848c0102

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 111 · function

```
SSequenceBindingNodeRow::GenerateTagsContent::__anonae78848c0102(const FName& A, const FName& B)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает A.Compare(B) < 0
```

<a id="sym-1090593"></a>

## SSequenceBindingNodeRow::GenerateLabelContent

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 143 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSequenceBindingNodeRow::GenerateLabelContent(TSharedPtr<FSequenceBindingNode> BindingNode)
```

AST · строки 143–183

```
145 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 5.f, 0.f)) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(BindingNode->Icon.GetIcon()) ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SImage) .Visibility(BindingNode->bIsSpawnable ? EVisibility::Visible : EVisibility::Collapsed) .Image(FAppStyle::GetBrush("Sequencer.SpawnableIconOverlay")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(BindingNode->DisplayString) ]
```

<a id="sym-1090594"></a>

## SSequenceBindingNodeRow::HandleDeleteClicked

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 186 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSequenceBindingNodeRow::HandleDeleteClicked(FName TagName)
```

AST · строки 186–193

```
188 Объявляет — TSharedPtr<SObjectBindingTagManager> TabManager = WeakTabManager.Pin();
189 Если (TabManager)
191   Вызывает TabManager->UntagSelection(TagName, WeakBindingNode.Pin())
```

<a id="sym-1090595"></a>

## SObjectBindingTagManager::Construct

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 205 · function

```
void SObjectBindingTagManager::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 205–277

```
207 Записывает в WeakSequencer значение InWeakSequencer
209 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
210 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
211 Если (!ensure(Sequence))
213   Завершает вызов без значения
216 Записывает в BindingTree значение MakeShared<FSequenceBindingTree>()
217 Вызывает BindingTree->ForceRebuild(Sequence, Sequence, MovieSceneSequenceID::Root)
219 Объявляет — TWeakPtr<SObjectBindingTagManager> WeakTabManager = SharedThis(this);
220 Объявляет — auto HandleGenerateRow = [WeakTabManager](TSharedRef<FSequenceBindingNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView) -> TSharedRef<ITableRow> { return SNew(SSequenceBindingNodeRow, InOwnerTableView, InNode, WeakTabManager); };
225 Объявляет — auto HandleGetChildren = [](TSharedRef<FSequenceBindingNode> InParent, TArray<TSharedRef<FSequenceBindingNode>>& OutChildren) { OutChildren.Append(InParent->Children); };
230 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(SSequenceBindingNodeRow::Column_Label) .DefaultLabel(LOCTEXT("HeaderLabel_Text", "Object Binding")) .VAlignHeader(VAlign_Center) .FillWidth(0.4) + SHeaderRow::Column(SSequenceBindingNodeRow::Column_Tags) .DefaultLabel(LOCTEXT("HeaderTags_Text", "Tags")) .VAlignHeader(VAlign_Center) .FillWidth(0.6);
241 Записывает в TreeView значение SNew(STreeView<TSharedRef<FSequenceBindingNode>>) .OnGenerateRow_Lambda(HandleGenerateRow) .OnGetChildren_Lambda(HandleGetChildren) .TreeItemsSource(&BindingTree->GetRootNode()->Children) .OnContextMenuOpening( this, &SObjectBindingTagManager::OnContextMenuOpening) .HeaderRow(HeaderRow)
248 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(10.f)) [ SAssignNew(Tags, SHorizontalBox) ] ] ]
272 Объявляет — FObjectBindingTagCache* BindingCache = Sequencer->GetObjectBindingTagCache();
273 Вызывает BindingCache->OnUpdatedEvent.AddSP(this, &SObjectBindingTagManager::OnBindingCacheUpdated)
274 Вызывает OnBindingCacheUpdated(BindingCache)
276 Вызывает ExpandAllItems()
```

<a id="sym-1090596"></a>

## SObjectBindingTagManager::Construct::__anonae78848c0202

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 221 · function

```
TSharedRef<ITableRow> SObjectBindingTagManager::Construct::__anonae78848c0202(TSharedRef<FSequenceBindingNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [WeakTabManager]
222 Возвращает SNew(SSequenceBindingNodeRow, InOwnerTableView, InNode, WeakTabManager)
```

<a id="sym-1090597"></a>

## SObjectBindingTagManager::Construct::__anonae78848c0302

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 226 · function

```
SObjectBindingTagManager::Construct::__anonae78848c0302(TSharedRef<FSequenceBindingNode> InParent, TArray<TSharedRef<FSequenceBindingNode>>& OutChildren)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Вызывает OutChildren.Append(InParent->Children)
```

<a id="sym-1090598"></a>

## SObjectBindingTagManager::OnBindingCacheUpdated

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 280 · function

```
void SObjectBindingTagManager::OnBindingCacheUpdated(const FObjectBindingTagCache * BindingCache)
```

AST · строки 280–308

```
282 Вызывает Tags->ClearChildren()
285 Объявляет — UMovieSceneSequence* Sequence = WeakSequencer.Pin()->GetRootMovieSceneSequence();
286 Если (!Sequence)
288   Завершает вызов без значения
291 Объявляет — float LeftPadding = 0.f;
292 Перебор — for (const TTuple<FName, FMovieSceneObjectBindingIDs>& Pair : Sequence->GetMovieScene()->AllTaggedBindings())
294   Объявляет — FName TagName = Pair.Key;
296   Операция — Tags->AddSlot() .Padding(FMargin(LeftPadding, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(SObjectBindingTag) .OnDeleted(this, &SObjectBindingTagManager::RemoveTag, TagName) .ColorTint(BindingCache->GetTagColor(TagName)) .Text(FText::FromName(TagName)) ]
306   Записывает в LeftPadding значение 5.f
```

<a id="sym-1090599"></a>

## SObjectBindingTagManager::ExpandAllItems

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 310 · function

```
void SObjectBindingTagManager::ExpandAllItems()
```

AST · строки 310–324

```
312 Операция — struct FInternal { static void ExpandAll(TSharedRef<FSequenceBindingNode> Node, STreeView<TSharedRef<FSequenceBindingNode>>* InTreeView) { InTreeView->SetItemExpansion(Node, true); for (TSharedRef<FSequenceBindingNode> Child : Node->Children) { ExpandAll(Child, InTreeView); } } }
323 Вызывает FInternal::ExpandAll(BindingTree->GetRootNode(), TreeView.Get())
```

<a id="sym-1090600"></a>

## SObjectBindingTagManager::ExpandAllItems::FInternal::ExpandAll

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 314 · function

```
void SObjectBindingTagManager::ExpandAllItems::FInternal::ExpandAll(TSharedRef<FSequenceBindingNode> Node,STreeView<TSharedRef<FSequenceBindingNode>> * InTreeView)
```

AST · строки 314–321

```
316 Вызывает InTreeView->SetItemExpansion(Node, true)
317 Перебор — for (TSharedRef<FSequenceBindingNode> Child : Node->Children)
319   Вызывает ExpandAll(Child, InTreeView)
```

<a id="sym-1090601"></a>

## SObjectBindingTagManager::Tick

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 326 · function

```
void SObjectBindingTagManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 326–340

```
328 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
329 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
330 Если (Sequence)
332   Объявляет — const bool bRebuilt = BindingTree->ConditionalRebuild(Sequence, Sequence, MovieSceneSequenceID::Root);
333   Если (bRebuilt)
335     Вызывает ExpandAllItems()
336     Вызывает TreeView->SetTreeItemsSource(&BindingTree->GetRootNode()->Children)
337     Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1090602"></a>

## SObjectBindingTagManager::OnContextMenuOpening

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 342 · function

```
TSharedPtr<SWidget> SObjectBindingTagManager::OnContextMenuOpening()
```

AST · строки 342–363

```
344 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
346 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddNewHeader", "Add Tag"))
348 Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(7.f, 2.f)) [ SNew(SObjectBindingTag) .ToolTipText(LOCTEXT("AddNew_Tooltip", "Adds a new persistent tag to the selected bindings")) .OnCreateNew(this, &SObjectBindingTagManager::TagSelectionAs) ] , FText() , true )
360 Вызывает MenuBuilder.EndSection()
362 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090603"></a>

## SObjectBindingTagManager::TagSelectionAs

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 365 · function

```
void SObjectBindingTagManager::TagSelectionAs(FName NewName)
```

AST · строки 365–401

```
367 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
368 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
369 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
371 Если (!MovieScene)
373   Завершает вызов без значения
375 Иначе
375   Если (MovieScene->IsReadOnly())
377     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("SequenceLocked", "Unable to change bindings while the sequence is locked."));
378     Записывает в NotificationInfo.ExpireDuration значение 4.0f
379     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
380     Завершает вызов без значения
383 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("TagBinding", "Tag binding(s) as {0}"), FText::FromName(NewName)));
385 Объявляет — bool bMadeAnyChanges = false;
387 Вызывает MovieScene->Modify()
388 Перебор — for (TSharedRef<FSequenceBindingNode> SelectedItem : TreeView->GetSelectedItems())
390   Если (SelectedItem->BindingID.Guid.IsValid())
392     Записывает в bMadeAnyChanges значение true
393     Вызывает MovieScene->TagBinding(NewName, SelectedItem->BindingID)
397 Если (!bMadeAnyChanges)
399   Вызывает Transaction.Cancel()
```

<a id="sym-1090604"></a>

## SObjectBindingTagManager::UntagSelection

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 403 · function

```
void SObjectBindingTagManager::UntagSelection(FName TagName,TSharedPtr<FSequenceBindingNode> InstigatorNode)
```

AST · строки 403–447

```
405 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
406 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
407 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
409 Если (!MovieScene)
411   Завершает вызов без значения
413 Иначе
413   Если (MovieScene->IsReadOnly())
415     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("SequenceLocked", "Unable to change bindings while the sequence is locked."));
416     Записывает в NotificationInfo.ExpireDuration значение 4.0f
417     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
418     Завершает вызов без значения
421 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("UntagBinding", "Untag {0} from binding(s)"), FText::FromName(TagName)));
423 Объявляет — bool bMadeAnyChanges = false;
425 Вызывает MovieScene->Modify()
426 Перебор — for (TSharedRef<FSequenceBindingNode> SelectedItem : TreeView->GetSelectedItems())
428   Если (SelectedItem->BindingID.Guid.IsValid())
430     Записывает в bMadeAnyChanges значение true
431     Вызывает MovieScene->UntagBinding(TagName, SelectedItem->BindingID)
434 Если (InstigatorNode && !TreeView->IsItemSelected(InstigatorNode.ToSharedRef()))
436   Если (InstigatorNode->BindingID.Guid.IsValid())
438     Записывает в bMadeAnyChanges значение true
439     Вызывает MovieScene->UntagBinding(TagName, InstigatorNode->BindingID)
443 Если (!bMadeAnyChanges)
445   Вызывает Transaction.Cancel()
```

<a id="sym-1090605"></a>

## SObjectBindingTagManager::RemoveTag

Source/Editor/Sequencer/Private/SObjectBindingTagManager.cpp, строка 449 · function

```
void SObjectBindingTagManager::RemoveTag(FName TagName)
```

AST · строки 449–472

```
451 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
452 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
453 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
455 Если (!MovieScene)
457   Завершает вызов без значения
459 Иначе
459   Если (MovieScene->IsReadOnly())
461     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("SequenceLocked", "Unable to change bindings while the sequence is locked."));
462     Записывает в NotificationInfo.ExpireDuration значение 4.0f
463     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
465   Иначе
467     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveTag", "Remove tag {0}"), FText::FromName(TagName)));
469     Вызывает MovieScene->Modify()
470     Вызывает MovieScene->RemoveTag(TagName)
```

<a id="sym-1090606"></a>

## SObjectBindingTagManager::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 21 · function

```
SObjectBindingTagManager::SLATE_BEGIN_ARGS(SObjectBindingTagManager)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1090607"></a>

## SObjectBindingTagManager::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 22 · prototype

```
SObjectBindingTagManager::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1090608"></a>

## SObjectBindingTagManager::GetSequencer

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 26 · function

```
TSharedPtr<FSequencer> SObjectBindingTagManager::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WeakSequencer.Pin()
```

<a id="sym-1090609"></a>

## SObjectBindingTagManager::TagSelectionAs

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 31 · prototype

```
void SObjectBindingTagManager::TagSelectionAs(FName NewName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090603)

<a id="sym-1090610"></a>

## SObjectBindingTagManager::UntagSelection

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 33 · prototype

```
void SObjectBindingTagManager::UntagSelection(FName TagName,TSharedPtr<FSequenceBindingNode> InstigatorNode)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090604)

<a id="sym-1090611"></a>

## SObjectBindingTagManager::RemoveTag

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 35 · prototype

```
void SObjectBindingTagManager::RemoveTag(FName TagName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090605)

<a id="sym-1090612"></a>

## SObjectBindingTagManager::Tick

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 39 · prototype

```
void SObjectBindingTagManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090601)

<a id="sym-1090613"></a>

## SObjectBindingTagManager::OnBindingCacheUpdated

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 41 · prototype

```
void SObjectBindingTagManager::OnBindingCacheUpdated(const FObjectBindingTagCache * BindingCache)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090598)

<a id="sym-1090614"></a>

## SObjectBindingTagManager::ExpandAllItems

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 43 · prototype

```
void SObjectBindingTagManager::ExpandAllItems()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090599)

<a id="sym-1090615"></a>

## SObjectBindingTagManager::OnContextMenuOpening

Source/Editor/Sequencer/Private/SObjectBindingTagManager.h, строка 45 · prototype

```
TSharedPtr<SWidget> SObjectBindingTagManager::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090602)

<a id="sym-1090616"></a>

## FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 177 · function

```
FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility(TSharedPtr<UE::Sequencer::IOutlinerColumn> InColumn)
```

AST · строки 177–180

```
178 Инициализирует — : Column(InColumn) , bIsColumnVisible(InColumn->IsColumnVisibleByDefault())
180 Пустое тело функции.
```

<a id="sym-1090617"></a>

## FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 182 · function

```
FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility(TSharedPtr<UE::Sequencer::IOutlinerColumn> InColumn,bool bInIsColumnVisible)
```

AST · строки 182–185

```
183 Инициализирует — : Column(InColumn) , bIsColumnVisible(bInIsColumnVisible)
185 Пустое тело функции.
```

<a id="sym-1090618"></a>

## FSequencerOutlinerColumnVisibility::operator ==

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 187 · function

```
bool FSequencerOutlinerColumnVisibility::operator ==(const FSequencerOutlinerColumnVisibility & InOther) const
```

AST · строки 187–190

```
189 Возвращает Column->GetColumnName() == InOther.Column->GetColumnName()
```

<a id="sym-1090619"></a>

## SSequencer::Construct

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 195 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void SSequencer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

AST · строки 195–451

```
197 Объявляет — using namespace UE::Sequencer;
199 Записывает в SequencerPtr значение InSequencer
200 Записывает в bIsActiveTimerRegistered значение false
201 Записывает в CachedClampRange значение TRange<double>::Empty()
202 Записывает в CachedViewRange значение TRange<double>::Empty()
203 Записывает в PendingFocus значение FPendingWidgetFocus::MakeNoTextEdit()
205 Записывает в OnPlaybackRangeBeginDrag значение InArgs._OnPlaybackRangeBeginDrag
206 Записывает в OnPlaybackRangeEndDrag значение InArgs._OnPlaybackRangeEndDrag
207 Записывает в OnSelectionRangeBeginDrag значение InArgs._OnSelectionRangeBeginDrag
208 Записывает в OnSelectionRangeEndDrag значение InArgs._OnSelectionRangeEndDrag
209 Записывает в OnMarkBeginDrag значение InArgs._OnMarkBeginDrag
210 Записывает в OnMarkEndDrag значение InArgs._OnMarkEndDrag
212 Записывает в OnReceivedFocus значение InArgs._OnReceivedFocus
213 Записывает в OnInitToolMenuContext значение InArgs._OnInitToolMenuContext
215 Записывает в RootCustomization.OnReceivedDragOver значение InArgs._OnReceivedDragOver
216 Записывает в RootCustomization.OnReceivedDrop значение InArgs._OnReceivedDrop
217 Записывает в RootCustomization.OnAssetsDrop значение InArgs._OnAssetsDrop
218 Записывает в RootCustomization.OnClassesDrop значение InArgs._OnClassesDrop
219 Записывает в RootCustomization.OnActorsDrop значение InArgs._OnActorsDrop
220 Записывает в RootCustomization.OnFoldersDrop значение InArgs._OnFoldersDrop
222 Объявляет — TWeakPtr<SSequencer> WeakSelf = StaticCastSharedRef<SSequencer>(AsShared());
224 Объявляет — TAttribute<EFrameNumberDisplayFormats> GetDisplayFormatAttr = MakeAttributeLambda( [WeakSelf] { if(TSharedPtr<SSequencer> Target = WeakSelf.Pin()) { if (USequencerSettings* Settings = Target->GetSequencerSettings()) { return Settings->GetTimeDisplayFormat(); } } return EFrameNumberDisplayFormats::Frames; } );
239 Объявляет — TAttribute<uint8> GetZeroPadFramesAttr = MakeAttributeLambda( [WeakSelf]()->uint8 { if(TSharedPtr<SSequencer> Target = WeakSelf.Pin()) { if (USequencerSettings* Settings = Target->GetSequencerSettings()) { return Settings->GetZeroPadFrames(); } } return 0; } );
253 Объявляет — FTimeSliderArgs TimeSliderArgs;
255 Записывает в TimeSliderArgs.ViewRange значение InArgs._ViewRange
256 Записывает в TimeSliderArgs.ClampRange значение InArgs._ClampRange
257 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeSP(this, &SSequencer::GetViewSpacePlaybackRange, InArgs._PlaybackRange)
258 Записывает в TimeSliderArgs.TimeBounds значение InArgs._TimeBounds
259 Записывает в TimeSliderArgs.DisplayRate значение TAttribute<FFrameRate>(InSequencer, &FSequencer::GetFocusedDisplayRate)
260 Записывает в TimeSliderArgs.TickResolution значение TAttribute<FFrameRate>(InSequencer, &FSequencer::GetFocusedTickResolution)
261 Записывает в TimeSliderArgs.SelectionRange значение InArgs._SelectionRange
262 Записывает в TimeSliderArgs.OnPlaybackRangeChanged значение FOnFrameRangeChanged::CreateSP(this, &SSequencer::OnViewSpacePlaybackRangeChanged, InArgs._OnPlaybackRangeChanged)
263 Записывает в TimeSliderArgs.OnPlaybackRangeBeginDrag значение OnPlaybackRangeBeginDrag
264 Записывает в TimeSliderArgs.OnPlaybackRangeEndDrag значение OnPlaybackRangeEndDrag
265 Записывает в TimeSliderArgs.OnSelectionRangeChanged значение InArgs._OnSelectionRangeChanged
266 Записывает в TimeSliderArgs.OnSelectionRangeBeginDrag значение OnSelectionRangeBeginDrag
267 Записывает в TimeSliderArgs.OnSelectionRangeEndDrag значение OnSelectionRangeEndDrag
268 Записывает в TimeSliderArgs.OnMarkBeginDrag значение OnMarkBeginDrag
269 Записывает в TimeSliderArgs.OnMarkEndDrag значение OnMarkEndDrag
270 Записывает в TimeSliderArgs.OnViewRangeChanged значение InArgs._OnViewRangeChanged
271 Записывает в TimeSliderArgs.OnClampRangeChanged значение InArgs._OnClampRangeChanged
272 Записывает в TimeSliderArgs.OnGetNearestKey значение InArgs._OnGetNearestKey
273 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение InArgs._IsPlaybackRangeLocked
274 Записывает в TimeSliderArgs.OnTogglePlaybackRangeLocked значение InArgs._OnTogglePlaybackRangeLocked
275 Записывает в TimeSliderArgs.ScrubPosition значение InArgs._ScrubPosition
276 Записывает в TimeSliderArgs.ScrubPositionText значение InArgs._ScrubPositionText
277 Записывает в TimeSliderArgs.ScrubPositionParent значение InArgs._ScrubPositionParent
278 Записывает в TimeSliderArgs.ScrubPositionParentChain значение InArgs._ScrubPositionParentChain
279 Записывает в TimeSliderArgs.OnScrubPositionParentChanged значение InArgs._OnScrubPositionParentChanged
280 Записывает в TimeSliderArgs.OnBeginScrubberMovement значение InArgs._OnBeginScrubbing
281 Записывает в TimeSliderArgs.OnEndScrubberMovement значение InArgs._OnEndScrubbing
282 Записывает в TimeSliderArgs.OnScrubPositionChanged значение InArgs._OnScrubPositionChanged
283 Записывает в TimeSliderArgs.PlaybackStatus значение InArgs._PlaybackStatus
284 Записывает в TimeSliderArgs.SubSequenceRange значение InArgs._SubSequenceRange
285 Записывает в TimeSliderArgs.VerticalFrames значение InArgs._VerticalFrames
286 Записывает в TimeSliderArgs.MarkedFrames значение InArgs._MarkedFrames
287 Записывает в TimeSliderArgs.GlobalMarkedFrames значение InArgs._GlobalMarkedFrames
288 Записывает в TimeSliderArgs.OnSetMarkedFrame значение InArgs._OnSetMarkedFrame
289 Записывает в TimeSliderArgs.OnAddMarkedFrame значение InArgs._OnAddMarkedFrame
290 Записывает в TimeSliderArgs.OnDeleteAllMarkedFrames значение InArgs._OnDeleteAllMarkedFrames
291 Записывает в TimeSliderArgs.AreMarkedFramesLocked значение InArgs._AreMarkedFramesLocked
292 Записывает в TimeSliderArgs.OnToggleMarkedFramesLocked значение InArgs._OnToggleMarkedFramesLocked
295 Записывает в OnGetPlaybackSpeeds значение InArgs._OnGetPlaybackSpeeds
297 Записывает в RootCustomization.AddMenuExtender значение InArgs._AddMenuExtender
298 Записывает в RootCustomization.ToolbarExtender значение InArgs._ToolbarExtender
300 Записывает в PlayTimeDisplay значение SequencerPtr.Pin()->MakePlayTimeDisplay()
302 Вызывает check(SequencerPtr.IsValid())
303 Объявляет — const TSharedRef<FSequencer> SequencerRef = SequencerPtr.Pin().ToSharedRef();
305 Записывает в TimeSliderController значение MakeShared<FSequencerTimeSliderController>(TimeSliderArgs, SequencerPtr)
306 Объявляет — TSharedRef<FSequencerTimeSliderController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
308 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>(TEXT("SequencerWidgets"));
310 Записывает в ScrollBar значение SNew(SScrollBar) .Thickness(FVector2D(9.f, 9.f))
313 Записывает в PinnedAreaScrollBar значение SNew(SScrollBar) .Thickness(FVector2D(9.f, 9.f))
316 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = SequencerRef->GetViewModel()->CastThisShared<FSequencerEditorViewModel>();
317 Вызывает SAssignNew(PinnedTrackArea, SSequencerTrackAreaView, SequencerViewModel->GetTrackArea(), TimeSliderControllerRef)
318 Вызывает SAssignNew(PinnedTreeView, SSequencerOutlinerView, SequencerViewModel->GetOutliner(), PinnedTrackArea.ToSharedRef()) .Selection(SequencerRef->GetViewModel()->GetSelection()) .ExternalScrollbar(PinnedAreaScrollBar) .Clipping(EWidgetClipping::ClipToBounds)
323 Вызывает PinnedTrackArea->SetOutliner(PinnedTreeView)
324 Вызывает PinnedTrackArea->SetShowPinned(true)
325 Вызывает PinnedTrackArea->SetIsPinned(true)
326 Вызывает PinnedTreeView->SetShowPinned(true)
328 Вызывает SAssignNew(TrackArea, SSequencerTrackAreaView, SequencerViewModel->GetTrackArea(), TimeSliderControllerRef)
329 Вызывает SAssignNew(TreeView, SSequencerOutlinerView, SequencerViewModel->GetOutliner(), TrackArea.ToSharedRef()) .Selection(SequencerRef->GetViewModel()->GetSelection()) .ExternalScrollbar(ScrollBar) .Clipping(EWidgetClipping::ClipToBounds)
334 Вызывает TrackArea->SetOutliner(TreeView)
336 Вызывает TreeView->AddPinnedTreeView(PinnedTreeView)
338 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
340 Если (SequencerSettings)
342   Вызывает InitializeOutlinerColumns()
344   Вызывает SequencerViewModel->SetViewDensity(SequencerSettings->GetViewDensity())
347 Вызывает SequencerViewModel->GetTrackArea()->CastThisChecked<FSequencerTrackAreaViewModel>()->InitializeDefaultEditTools(*TrackArea)
350 Объявляет — bool bMirrorLabels = false;
351 Записывает в TopTimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, bMirrorLabels)
352 Записывает в bMirrorLabels значение true
353 Записывает в BottomTimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, TAttribute<EVisibility>(this, &SSequencer::GetBottomTimeSliderVisibility), bMirrorLabels)
356 Объявляет — EShowRange Ranges = EShowRange(EShowRange::WorkingRange | EShowRange::ViewRange);
357 Если (InArgs._ShowPlaybackRangeInTimeSlider)
359   Обновляет Ranges операцией |= с EShowRange::PlaybackRange
362 Объявляет — const FTimeRangeArgs BottomTimeRangeArgs = FTimeRangeArgs( Ranges, TimeSliderControllerRef, TAttribute<EVisibility>(this, &SSequencer::GetTimeRangeVisibility), MakeAttributeSP(SequencerRef, &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Position), GetSequencerSettings()->GetPlaybackRangeStartColor(), GetSequencerSettings()->GetPlaybackRangeEndColor() );
371 Записывает в BottomTimeRange значение SequencerWidgets.CreateTimeRange( BottomTimeRangeArgs, SequencerWidgets.CreateTimeRangeSlider(TimeSliderControllerRef) )
376 Записывает в OutlinerAndTrackAreaContent значение ConstructOutlinerAndTrackArea(InArgs, TimeSliderArgs)
378 Объявляет — const TSharedRef<FSequencerEditorViewModelImpl> RootViewModel = SequencerRef->GetViewModelImpl();
379 Объявляет — const auto IsLinkedToggleButtonVisible = [WeakRootViewModel = RootViewModel.ToWeakPtr()]() { // The linked filtering toggle button should only be displayed if there is another UI system that can link... if not, the feature is pointless const TSharedPtr<FSequencerEditorViewModelImpl> RootViewModel = WeakRootViewModel.Pin(); const TSharedPtr<FLinkedFilterFactoryViewModel> Factory = RootViewModel ? RootViewModel->GetLinkedFilterViewModelFactoryImpl() : nullptr; // Check for more than 1 because Sequencer's instance counts as a user (@see FSequencerEditorViewModelImpl::SequenceFilterInstanceViewModel) const bool bIsAnySystemUsingLinkedFiltering = Factory && Factory->GetFilterFeatureUseCount() > 1; const bool bShouldBeVisible = bIsAnySystemUsingLinkedFiltering; return bShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed; };
391 Записывает в FilterRow значение SNew(SSequencerSearchAndFilterRow) .ExtenderForAddMenu_Lambda([this]{ return FExtender::Combine(AddMenuExtenders); }) .FilterViewModel(RootViewModel->GetLinkedFilterViewModelImpl()) .FilterToggleButtonVisibility_Lambda(IsLinkedToggleButtonVisible) .Sequencer(SequencerPtr)
397 Если (SequencerRef->GetHostCapabilities().bSupportsSimpleView)
399   Записывает в SimpleViewTimeline значение ToolableTimeline::FToolableTimeline::MakeInstance<SimpleView::FSimpleViewTimeline>( SequencerRef, TimeSliderArgs, BottomTimeRangeArgs )
404 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() [ ConstructToolBar() ] // Main content body + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(MainContentContainer, SBox) ] ]
423 Вызывает RebuildMainContent()
425 Если (InSequencer->GetHostCapabilities().bSupportsCurveEditor)
427   Объявляет — FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamicChecked<FCurveEditorExtension>();
428   Вызывает CurveEditorExtension->CreateCurveEditor(TimeSliderArgs)
431 Вызывает ApplySequencerCustomization(RootCustomization)
433 Вызывает InSequencer->GetViewModel()->GetSelection()->KeySelection.OnChanged.AddSP(this, &SSequencer::HandleKeySelectionChanged)
434 Вызывает InSequencer->GetViewModel()->GetSelection()->Outliner.OnChanged.AddSP(this, &SSequencer::HandleOutlinerNodeSelectionChanged)
436 Вызывает ResetBreadcrumbs()
440 Если (GEditor)
442   Объявляет — const TWeakPtr<SSequencer> ThisWeak = SharedThis(this);
443   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([ThisWeak]() { if (const TSharedPtr<SSequencer> This = ThisWeak.Pin()) { This->EnableSimpleView(This->IsSimpleView()); } })
```

<a id="sym-1090620"></a>

## SSequencer::Construct::__anonb353776e0102

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 226 · function

```
SSequencer::Construct::__anonb353776e0102
```

Лямбда AST · строки 226–235

```
225 Захват лямбды — [WeakSelf]
227 Если (TSharedPtr<SSequencer> Target = WeakSelf.Pin())
229   Если (USequencerSettings* Settings = Target->GetSequencerSettings())
231     Возвращает Settings->GetTimeDisplayFormat()
234 Возвращает EFrameNumberDisplayFormats::Frames
```

<a id="sym-1090621"></a>

## SSequencer::Construct::__anonb353776e0202

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 241 · function

```
uint8 SSequencer::Construct::__anonb353776e0202()
```

Лямбда AST · строки 241–250

```
240 Захват лямбды — [WeakSelf]
242 Если (TSharedPtr<SSequencer> Target = WeakSelf.Pin())
244   Если (USequencerSettings* Settings = Target->GetSequencerSettings())
246     Возвращает Settings->GetZeroPadFrames()
249 Возвращает 0
```

<a id="sym-1090622"></a>

## SSequencer::Construct::__anonb353776e0302

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 380 · function

```
SSequencer::Construct::__anonb353776e0302()
```

Лямбда AST · строки 380–389

```
379 Захват лямбды — [WeakRootViewModel = RootViewModel.ToWeakPtr()]
382 Объявляет — const TSharedPtr<FSequencerEditorViewModelImpl> RootViewModel = WeakRootViewModel.Pin();
383 Объявляет — const TSharedPtr<FLinkedFilterFactoryViewModel> Factory = RootViewModel ? RootViewModel->GetLinkedFilterViewModelFactoryImpl() : nullptr;
385 Объявляет — const bool bIsAnySystemUsingLinkedFiltering = Factory && Factory->GetFilterFeatureUseCount() > 1;
387 Объявляет — const bool bShouldBeVisible = bIsAnySystemUsingLinkedFiltering;
388 Возвращает bShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090623"></a>

## SSequencer::Construct::__anonb353776e0402

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 392 · function

```
SSequencer::Construct::__anonb353776e0402
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [this]
392 Возвращает FExtender::Combine(AddMenuExtenders)
```

<a id="sym-1090624"></a>

## SSequencer::Construct::__anonb353776e0502

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 444 · function

```
SSequencer::Construct::__anonb353776e0502()
```

Лямбда AST · строки 444–449

```
443 Захват лямбды — [ThisWeak]
445 Если (const TSharedPtr<SSequencer> This = ThisWeak.Pin())
447   Вызывает This->EnableSimpleView(This->IsSimpleView())
```

<a id="sym-1090625"></a>

## SSequencer::RebuildMainContent

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 453 · function

```
void SSequencer::RebuildMainContent()
```

AST · строки 453–489

```
455 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
456 Вызывает check(Sequencer.IsValid())
458 Объявляет — TSharedPtr<SWidget> MainContent;
460 Если (Sequencer->GetHostCapabilities().bSupportsSimpleView)
462   Записывает в MainContent значение SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return GetSequencerSettings()->IsSimpleView() ? 1 : 0; }) + SWidgetSwitcher::Slot() .VAlign(VAlign_Fill) [ ConstructSidebarContent() ] + SWidgetSwitcher::Slot() .VAlign(VAlign_Top) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SimpleViewTimeline->GenerateWidget() ] ]
483 Иначе
485   Записывает в MainContent значение ConstructSidebarContent()
488 Вызывает MainContentContainer->SetContent(MainContent.ToSharedRef())
```

<a id="sym-1090626"></a>

## SSequencer::RebuildMainContent::__anonb353776e0602

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 464 · function

```
SSequencer::RebuildMainContent::__anonb353776e0602()
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [this]
465 Возвращает GetSequencerSettings()->IsSimpleView() ? 1 : 0
```

<a id="sym-1090627"></a>

## SSequencer::ConstructToolBar

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 491 · function

```
TSharedRef<SWidget> SSequencer::ConstructToolBar()
```

AST · строки 491–698

```
493 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
495 Объявляет — const TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox) // Right Aligned Breadcrumbs + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SSpacer) ] // History Back Button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SButton) .Visibility(this, &SSequencer::GetBreadcrumbNavigateVisibility) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Lambda([this] { return SequencerPtr.Pin()->GetNavigateBackwardTooltip(); }) .ContentPadding(FMargin(1, 0)) .OnClicked_Lambda([this] { return SequencerPtr.Pin()->NavigateBackward(); }) .IsEnabled_Lambda([this] { return SequencerPtr.Pin()->CanNavigateBackward(); }) [ SNew(SBox) // scale up since the default icons are 16x16 .WidthOverride(20) .HeightOverride(20) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.ArrowLeft")) ] ] ] ] // History Forward Button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SButton) .Visibility(this, &SSequencer::GetBreadcrumbNavigateVisibility) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Lambda([this] { return SequencerPtr.Pin()->GetNavigateForwardTooltip(); }) .ContentPadding(FMargin(1, 0)) .OnClicked_Lambda([this] { return SequencerPtr.Pin()->NavigateForward(); }) .IsEnabled_Lambda([this] { return SequencerPtr.Pin()->CanNavigateForward(); }) [ SNew(SBox) // scale up since the default icons are 16x16 .WidthOverride(20) .HeightOverride(20) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // Separator + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0) [ SNew(SSeparator) .Visibility(this, &SSequencer::GetBreadcrumbNavigateVisibility) .Orientation(Orient_Vertical) ] // Breadcrumb Picker + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(BreadcrumbPickerButton, SComboButton) .Visibility(this, &SSequencer::GetBreadcrumbNavigateVisibility) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent_Lambda([this] { return SNew(SSequencerHierarchyBrowser, SequencerPtr); }) .HasDownArrow(false) .ContentPadding(FMargin(3, 3)) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.FolderOpen")) ] ] // Right Aligned Breadcrumbs + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<FSequencerBreadcrumb>) .Visibility(this, &SSequencer::GetBreadcrumbTrailVisibility) .OnCrumbClicked(this, &SSequencer::OnCrumbClicked) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .DelimiterImage(FAppStyle::Get().GetBrush("Sequencer.BreadcrumbIcon")) .TextStyle(FAppStyle::Get(), "Sequencer.BreadcrumbText") ] // Sequence Locking symbol + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 6, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(),"ToggleButtonCheckBoxAlt") .ForegroundColor_Lambda([this]() { return IsReadOnly() ? FStyleColors::AccentRed : FStyleColors::Foreground; }) .Type(ESlateCheckBoxType::CheckBox) // Use CheckBox instead of ToggleType since we're not putting ohter widget inside .Padding(FMargin(0.f)) .IsFocusable(false) .IsChecked_Lambda([this] { return IsReadOnly() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState InNewState) { SetReadOnly(InNewState == ECheckBoxState::Checked); }) .ToolTipText_Lambda([this] { return IsReadOnly() ? LOCTEXT("UnlockSequence", "Unlock the animation so that it is editable") : LOCTEXT("LockSequence", "Lock the animation so that it is not editable"); }) .CheckedImage(FAppStyle::Get().GetBrush("Icons.Lock")) .CheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Lock")) .CheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Lock")) .UncheckedImage(FAppStyle::Get().GetBrush("Icons.Unlock")) .UncheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Unlock")) .UncheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Unlock")) ] ];
655 Если (SimpleViewTimeline.IsValid())
657   Операция — Content->AddSlot() .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(3, 0, 6, 0) [ UE::Sequencer::SimpleView::Utils::CreateToggleButton(SimpleViewTimeline) ] ]
679 Возвращает SNew(SBox) .Visibility(this, &SSequencer::GetShowSequencerToolbar) .Padding(FMargin(CommonPadding,0.0f,0.0f,0.f)) [ SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(5, 0)) + SWrapBox::Slot() .FillEmptySpace(true) .FillLineWhenSizeLessThan(600) [ SAssignNew(ToolbarContainer, SBox) ] + SWrapBox::Slot() .FillEmptySpace(true) [ Content ] ]
```

<a id="sym-1090628"></a>

## SSequencer::ConstructToolBar::__anonb353776e0702

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 518 · function

```
SSequencer::ConstructToolBar::__anonb353776e0702
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [this]
518 Возвращает SequencerPtr.Pin()->GetNavigateBackwardTooltip()
```

<a id="sym-1090629"></a>

## SSequencer::ConstructToolBar::__anonb353776e0802

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 520 · function

```
SSequencer::ConstructToolBar::__anonb353776e0802
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [this]
520 Возвращает SequencerPtr.Pin()->NavigateBackward()
```

<a id="sym-1090630"></a>

## SSequencer::ConstructToolBar::__anonb353776e0902

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 521 · function

```
SSequencer::ConstructToolBar::__anonb353776e0902
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [this]
521 Возвращает SequencerPtr.Pin()->CanNavigateBackward()
```

<a id="sym-1090631"></a>

## SSequencer::ConstructToolBar::__anonb353776e0a02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 549 · function

```
SSequencer::ConstructToolBar::__anonb353776e0a02
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [this]
549 Возвращает SequencerPtr.Pin()->GetNavigateForwardTooltip()
```

<a id="sym-1090632"></a>

## SSequencer::ConstructToolBar::__anonb353776e0b02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 551 · function

```
SSequencer::ConstructToolBar::__anonb353776e0b02
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [this]
551 Возвращает SequencerPtr.Pin()->NavigateForward()
```

<a id="sym-1090633"></a>

## SSequencer::ConstructToolBar::__anonb353776e0c02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 552 · function

```
SSequencer::ConstructToolBar::__anonb353776e0c02
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [this]
552 Возвращает SequencerPtr.Pin()->CanNavigateForward()
```

<a id="sym-1090634"></a>

## SSequencer::ConstructToolBar::__anonb353776e0d02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 590 · function

```
SSequencer::ConstructToolBar::__anonb353776e0d02
```

Лямбда AST · строки 590–592

```
589 Захват лямбды — [this]
591 Возвращает SNew(SSequencerHierarchyBrowser, SequencerPtr)
```

<a id="sym-1090635"></a>

## SSequencer::ConstructToolBar::__anonb353776e0e02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 625 · function

```
SSequencer::ConstructToolBar::__anonb353776e0e02()
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [this]
626 Возвращает IsReadOnly() ? FStyleColors::AccentRed : FStyleColors::Foreground
```

<a id="sym-1090636"></a>

## SSequencer::ConstructToolBar::__anonb353776e0f02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 632 · function

```
SSequencer::ConstructToolBar::__anonb353776e0f02
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [this]
633 Возвращает IsReadOnly() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1090637"></a>

## SSequencer::ConstructToolBar::__anonb353776e1002

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 636 · function

```
SSequencer::ConstructToolBar::__anonb353776e1002(const ECheckBoxState InNewState)
```

Лямбда AST · строки 636–638

```
635 Захват лямбды — [this]
637 Вызывает SetReadOnly(InNewState == ECheckBoxState::Checked)
```

<a id="sym-1090638"></a>

## SSequencer::ConstructToolBar::__anonb353776e1102

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 640 · function

```
SSequencer::ConstructToolBar::__anonb353776e1102
```

Лямбда AST · строки 640–644

```
639 Захват лямбды — [this]
641 Возвращает IsReadOnly() ? LOCTEXT("UnlockSequence", "Unlock the animation so that it is editable") : LOCTEXT("LockSequence", "Lock the animation so that it is not editable")
```

<a id="sym-1090639"></a>

## SSequencer::ConstructSidebarContent

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 700 · function

```
TSharedRef<SWidget> SSequencer::ConstructSidebarContent()
```

AST · строки 700–755

```
702 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
703 Вызывает check(Sequencer.IsValid())
704 Объявляет — const bool bSupportsSidebar = Sequencer->GetHostCapabilities().bSupportsSidebar;
706 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
707 Вызывает check(SequencerSettings)
708 Объявляет — const FSidebarState& SidebarState = SequencerSettings->GetSidebarState();
710 Объявляет — TSharedPtr<SWidget> OutWidget;
712 Записывает в FilterBarSplitterContainer значение SNew(SBox)
715 Если (bSupportsSidebar)
717   Если (!DetailsSidebar.IsValid())
719     Записывает в SidebarContainer значение SNew(SSidebarContainer)
721     Записывает в DetailsSidebar значение SNew(SSidebar, SidebarContainer.ToSharedRef()) .Visibility(EVisibility::SelfHitTestInvisible) .TabLocation(ESidebarTabLocation::Right) .InitialDrawerSize(SidebarState.GetDrawerSize()) .OnStateChanged(this, &SSequencer::OnSidebarStateChanged) .OnGetContent(FOnGetContent::CreateLambda([this]() { return FilterBarSplitterContainer.ToSharedRef(); }))
731     Записывает в SelectionDetailsDrawer значение MakeShared<FSequencerSelectionDrawer>(GetSequencer())
734   Вызывает SidebarContainer->RebuildSidebar(DetailsSidebar.ToSharedRef(), SidebarState)
736 Иначе
738   Вызывает DetailsSidebar.Reset()
739   Вызывает SidebarContainer.Reset()
740   Вызывает SelectionDetailsDrawer.Reset()
743 Вызывает RebuildFilterBarContent()
745 Если (SidebarState.IsHidden() || !bSupportsSidebar)
747   Записывает в OutWidget значение FilterBarSplitterContainer.ToSharedRef()
749 Иначе
749   Если (SidebarState.IsVisible())
751     Записывает в OutWidget значение SidebarContainer.ToSharedRef()
754 Возвращает OutWidget.ToSharedRef()
```

<a id="sym-1090640"></a>

## SSequencer::ConstructSidebarContent::__anonb353776e1202

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 727 · function

```
SSequencer::ConstructSidebarContent::__anonb353776e1202()
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — [this]
728 Возвращает FilterBarSplitterContainer.ToSharedRef()
```

<a id="sym-1090641"></a>

## SSequencer::RebuildFilterBarContent

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 757 · function

```
void SSequencer::RebuildFilterBarContent()
```

AST · строки 757–760

```
759 Вызывает FilterBarSplitterContainer->SetContent(ConstructFilterBarContent())
```

<a id="sym-1090642"></a>

## SSequencer::ConstructFilterBarContent

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 762 · function

```
TSharedRef<SWidget> SSequencer::ConstructFilterBarContent()
```

AST · строки 762–766

```
764 Вызывает RebuildSearchAndFilterRow()
765 Возвращает OutlinerAndTrackAreaContent.ToSharedRef()
```

<a id="sym-1090643"></a>

## SSequencer::ConstructOutlinerAndTrackArea

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 768 · function

```
TSharedRef<SSplitter> SSequencer::ConstructOutlinerAndTrackArea(const FArguments & InArgs,const FTimeSliderArgs & InTimeSliderArgs)
```

AST · строки 768–1029

```
770 Объявляет — using namespace UE::Sequencer;
773 Объявляет — const FMargin ResizeBarPadding(1.f, 0, 0, 0);
775 Объявляет — const TSharedRef<FSequencer> SequencerRef = SequencerPtr.Pin().ToSharedRef();
776 Объявляет — const TSharedRef<FSequencerTimeSliderController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
777 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
779 Записывает в TreeViewWidth значение SequencerSettings->GetTreeViewWidth()
781 Возвращает SNew(SSplitter) .OnSplitterFinishedResizing_Lambda([this]() { GetSequencerSettings()->SetTreeViewWidth(TreeViewWidth); }) + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::SizeToContent) .OnSlotResized_Lambda([this](const float InSlotSize) { TreeViewWidth = InSlotSize; }) [ SNew(SBox) .MinDesiredWidth(MinOutlinerWidth) .WidthOverride(this, &SSequencer::GetOutlinerWidth) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(OutlinerSearchAndFilterSlot) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .Padding(FAppStyle::GetMargin(TEXT("Sequencer.FilterAreaMargin"))) .Clipping(EWidgetClipping::ClipToBounds) [ SAssignNew(SearchAndFilterRow, SVerticalBox) ] ] + SVerticalBox::Slot() [ ConstructMainTreeView(SequencerRef) ] + SVerticalBox::Slot() .AutoHeight() [ ConstructTransportPanel(SequencerRef) ] ] ] + SSplitter::Slot() [ SNew(SBox) .MinDesiredWidth(MinOutlinerWidth) .Padding(ResizeBarPadding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride_Lambda([this]() { return OutlinerSearchAndFilterSlot ? OutlinerSearchAndFilterSlot->GetWidget()->GetCachedGeometry().GetLocalSize().Y : 0.; }) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .BorderBackgroundColor(FLinearColor(.5f, .5f, .5f, 1.f)) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SOverlay) + SOverlay::Slot().ZOrder(1) [ SNew(STopSliderAreaOverlay, SequencerRef->GetViewModel()) ] + SOverlay::Slot().ZOrder(2) [ TopTimeSlider.ToSharedRef() ] ] ] ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .ZOrder(0) [ SNew(SSequencerSectionOverlay, TimeSliderControllerRef) .Visibility(this, &SSequencer::GetShowTickLines) .DisplayScrubPosition(false) .DisplayTickLines(true) .Clipping(EWidgetClipping::ClipToBounds) ] + SOverlay::Slot() .ZOrder(10) [ SNew(SVerticalBox) // Pinned Track Area + SVerticalBox::Slot() .AutoHeight() .MaxHeight(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SSequencer::GetPinnedAreaMaxHeight))) [ SNew(SBox) .HeightOverride_Lambda([this]() { return OutlinerPinnedSlot ? OutlinerPinnedSlot->GetWidget()->GetCachedGeometry().GetLocalSize().Y : 0.; }) [ SNew(SOverlay) .Visibility(this, &SSequencer::GetPinnedAreaVisibility) + SOverlay::Slot() [ SNew(SScrollBorder, PinnedTreeView.ToSharedRef()) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) [ PinnedTrackArea.ToSharedRef() ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ PinnedAreaScrollBar.ToSharedRef() ] ] ] // Track Area + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) [ TrackArea.ToSharedRef() ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar.ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SequencerTreeFilterStatusBar, SSequencerTreeFilterStatusBar, SequencerRef) .Visibility(EVisibility::Hidden) // Initially hidden, visible on hover of the info button ] ] ] ] // Overlay that allows drawing over the (unpinned) track area + SOverlay::Slot() .ZOrder(15) [ SNew(STrackAreaOverlay, SequencerRef->GetViewModel()) ] // Overlay that draws the scrub position + SOverlay::Slot() .ZOrder(20) [ SNew(SSequencerSectionOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(true) .DisplayTickLines(false) .DisplayMarkedFrames(true) .PaintPlaybackRangeArgs(this, &SSequencer::GetSectionPlaybackRangeArgs) .Clipping(EWidgetClipping::ClipToBounds) ] + SOverlay::Slot() .ZOrder(30) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ // Transform box SAssignNew(TransformBox, SSequencerTransformBox, SequencerRef, *SequencerSettings, SequencerRef->GetNumericTypeInterface().ToSharedRef()) ] + SOverlay::Slot() .ZOrder(40) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ // Stretch box SAssignNew(StretchBox, SSequencerStretchBox, SequencerRef, *SequencerSettings, SequencerRef->GetNumericTypeInterface().ToSharedRef()) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSequencerDebugVisualizer, SequencerRef) .ViewRange(FAnimatedRange::WrapAttribute(InArgs._ViewRange)) .Visibility(this, &SSequencer::GetDebugVisualizerVisibility) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .BorderBackgroundColor(FLinearColor(.5f, .5f, .5f, 1.f)) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .Visibility_Lambda([this]() { if (const USequencerSettings* const SequencerSettings = GetSequencerSettings()) { return SequencerSettings->GetShowBottomTimeSlider() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ BottomTimeSlider.ToSharedRef() ] ] + SOverlay::Slot() [ BottomTimeRange.ToSharedRef() ] ] ] ] ]
```

<a id="sym-1090644"></a>

## SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1302

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 783 · function

```
SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1302()
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — [this]
784 Вызывает GetSequencerSettings()->SetTreeViewWidth(TreeViewWidth)
```

<a id="sym-1090645"></a>

## SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1402

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 790 · function

```
SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1402(const float InSlotSize)
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — [this]
791 Записывает в TreeViewWidth значение InSlotSize
```

<a id="sym-1090646"></a>

## SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1502

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 834 · function

```
SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1502()
```

Лямбда AST · строки 834–838

```
833 Захват лямбды — [this]
835 Возвращает OutlinerSearchAndFilterSlot ? OutlinerSearchAndFilterSlot->GetWidget()->GetCachedGeometry().GetLocalSize().Y : 0.
```

<a id="sym-1090647"></a>

## SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1602

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 878 · function

```
SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1602()
```

Лямбда AST · строки 878–882

```
877 Захват лямбды — [this]
879 Возвращает OutlinerPinnedSlot ? OutlinerPinnedSlot->GetWidget()->GetCachedGeometry().GetLocalSize().Y : 0.
```

<a id="sym-1090648"></a>

## SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1702

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1009 · function

```
SSequencer::ConstructOutlinerAndTrackArea::__anonb353776e1702()
```

Лямбда AST · строки 1009–1016

```
1008 Захват лямбды — [this]
1010 Если (const USequencerSettings* const SequencerSettings = GetSequencerSettings())
1012   Возвращает SequencerSettings->GetShowBottomTimeSlider() ? EVisibility::Visible : EVisibility::Collapsed
1015 Возвращает EVisibility::Collapsed
```

<a id="sym-1090649"></a>

## SSequencer::ConstructMainTreeView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1031 · function

```
TSharedRef<SWidget> SSequencer::ConstructMainTreeView(const TSharedRef<FSequencer> & InSequencer)
```

AST · строки 1031–1075

```
1033 Возвращает SAssignNew(MainSequencerArea, SVerticalBox) // Pinned Tree View + SVerticalBox::Slot() .Expose(OutlinerPinnedSlot) .AutoHeight() .MaxHeight(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SSequencer::GetPinnedAreaMaxHeight))) .Padding(FMargin(0.f, 0.f, 0.f, CommonPadding)) [ SNew(SScrollBorder, PinnedTreeView.ToSharedRef()) .Visibility(this, &SSequencer::GetPinnedAreaVisibility) [ PinnedTreeView.ToSharedRef() ] ] // Tree View + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] + SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SequencerTreeFilterStatusBar, SSequencerTreeFilterStatusBar, InSequencer) .Visibility(EVisibility::Hidden) // Initially hidden, visible on hover of the info button ] ] ]
```

<a id="sym-1090650"></a>

## SSequencer::ConstructTransportPanel

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1077 · function

```
TSharedRef<SWidget> SSequencer::ConstructTransportPanel(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 1077–1157

```
1079 Объявляет — const USequencerSettings* const SequencerSettings = GetSequencerSettings();
1080 Если (!ensure(SequencerSettings))
1082   Возвращает SNullWidget::NullWidget
1085 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .Clipping(EWidgetClipping::ClipToBounds) .Visibility(this, &SSequencer::GetPopoutTransportControlsVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText_Lambda([this] { return LOCTEXT("ShowStatus", "Show Status"); }) .ContentPadding(FMargin(1, 0)) .Visibility(this, &SSequencer::GetInfoButtonVisibility) .OnHovered_Lambda([this] { SequencerTreeFilterStatusBar->ShowStatusBar(); }) .OnUnhovered_Lambda([this] { SequencerTreeFilterStatusBar->FadeOutStatusBar(); }) .OnClicked_Lambda([this] { SequencerTreeFilterStatusBar->HideStatusBar(); return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Info.Small"))) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ ConstructTransportControls(InSequencer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) .ContentPadding(FMargin(1, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(CommonPadding, 0.f, 0.f, 0.f)) [ PlayTimeDisplay.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(CommonPadding, 0.f, 0.f, 0.f)) [ // Current loop index, if any SAssignNew(LoopIndexDisplay, STextBlock) .Font(FCoreStyle::GetDefaultFontStyle(TEXT("Regular"), 8)) .Text_Lambda([this]() -> FText { TOptional<int32> LoopIndex = SequencerPtr.Pin()->GetLocalLoopIndex(); return LoopIndex ? FText::AsNumber(LoopIndex.GetValue()) : FText(); }) ] ] ] ]
```

<a id="sym-1090651"></a>

## SSequencer::ConstructTransportPanel::__anonb353776e1802

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1100 · function

```
SSequencer::ConstructTransportPanel::__anonb353776e1802
```

Лямбда AST · строки 1100–1100

```
1100 Захват лямбды — [this]
1100 Возвращает LOCTEXT("ShowStatus", "Show Status")
```

<a id="sym-1090652"></a>

## SSequencer::ConstructTransportPanel::__anonb353776e1902

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1103 · function

```
SSequencer::ConstructTransportPanel::__anonb353776e1902
```

Лямбда AST · строки 1103–1103

```
1103 Захват лямбды — [this]
1103 Вызывает SequencerTreeFilterStatusBar->ShowStatusBar()
```

<a id="sym-1090653"></a>

## SSequencer::ConstructTransportPanel::__anonb353776e1a02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1104 · function

```
SSequencer::ConstructTransportPanel::__anonb353776e1a02
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — [this]
1104 Вызывает SequencerTreeFilterStatusBar->FadeOutStatusBar()
```

<a id="sym-1090654"></a>

## SSequencer::ConstructTransportPanel::__anonb353776e1b02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1105 · function

```
SSequencer::ConstructTransportPanel::__anonb353776e1b02
```

Лямбда AST · строки 1105–1105

```
1105 Захват лямбды — [this]
1105 Вызывает SequencerTreeFilterStatusBar->HideStatusBar()
1105 Возвращает FReply::Handled()
```

<a id="sym-1090655"></a>

## SSequencer::ConstructTransportPanel::__anonb353776e1c02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1149 · function

```
FText SSequencer::ConstructTransportPanel::__anonb353776e1c02()
```

Лямбда AST · строки 1149–1152

```
1149 Захват лямбды — [this]
1150 Объявляет — TOptional<int32> LoopIndex = SequencerPtr.Pin()->GetLocalLoopIndex();
1151 Возвращает LoopIndex ? FText::AsNumber(LoopIndex.GetValue()) : FText()
```

<a id="sym-1090656"></a>

## SSequencer::ConstructTransportControls

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1159 · function

```
TSharedRef<SWidget> SSequencer::ConstructTransportControls(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 1159–1224

```
1161 Объявляет — const USequencerSettings* const SequencerSettings = GetSequencerSettings();
1162 Если (!ensure(SequencerSettings))
1164   Возвращает SNullWidget::NullWidget
1167 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
1168 Объявляет — const TSharedPtr<FUICommandList> CommandBindings = InSequencer->GetCommandBindings();
1170 Объявляет — static const FName TransportControlsLeft("Sequencer.TransportControls.Left");
1171 Объявляет — static const FName TransportControlsRight("Sequencer.TransportControls.Right");
1172 Если (!UToolMenus::Get()->IsMenuRegistered(TransportControlsLeft))
1174   Вызывает UToolMenus::Get()->RegisterMenu(TransportControlsLeft, NAME_None, EMultiBoxType::ToolBar)
1175   Вызывает UToolMenus::Get()->RegisterMenu(TransportControlsRight, NAME_None, EMultiBoxType::ToolBar)
1178 Объявляет — USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>();
1179 Записывает в ContextObject->WeakSequencer значение SequencerPtr
1181 Объявляет — const TSharedRef<SScrollBox> TransportControlsWidget = SNew(SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarAlwaysVisible(false) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .HAlign(HAlign_Fill) .FillContentSize(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(CommonPadding, 0.f, 0.f, 0.f)) [ UToolMenus::Get()->GenerateWidget(TransportControlsLeft , FToolMenuContext(CommandBindings, nullptr, ContextObject)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) [ InSequencer->MakeTransportControls(/*bExtended*/true) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(CommonPadding, 0.f, 0.f, 0.f)) [ UToolMenus::Get()->GenerateWidget(TransportControlsRight , FToolMenuContext(CommandBindings, nullptr, ContextObject)) ] ];
1215 Объявляет — const UMovieSceneSequence* const RootSequence = InSequencer->GetRootMovieSceneSequence();
1216 Если (!RootSequence || !RootSequence->IsA<ULevelSequence>())
1218   Возвращает TransportControlsWidget
1221 Записывает в TransportControlsPopoutTab значение UE::Sequencer::MakePopoutTransportControls(InSequencer, TabManager, TransportControlsWidget)
1223 Возвращает TransportControlsPopoutTab.ToSharedRef()
```

<a id="sym-1090657"></a>

## SSequencer::BindCommands

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1227 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void SSequencer::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

AST · строки 1227–1320

```
1229 Объявляет — auto CanPasteFromHistory = [this]{ if (!HasFocusedDescendants() && !HasKeyboardFocus()) { return false; } return SequencerPtr.Pin()->GetClipboardStack().Num() != 0; };
1238 Объявляет — auto CanOpenDirectorBlueprint = [this]{ UMovieSceneSequence* RootSequence = SequencerPtr.Pin()->GetRootMovieSceneSequence(); if (RootSequence && RootSequence->GetTypedOuter<UBlueprint>() == nullptr && UMovieScene::IsTrackClassAllowed(UMovieSceneEventTrack::StaticClass())) { return true; } return false; };
1247 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().AddSelectionFromContentBrowser, FExecuteAction::CreateSP(this, &SSequencer::AddFromContentBrowser), FCanExecuteAction::CreateSP(this, &SSequencer::CanAddFromContentBrowser) )
1253 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SSequencer::OnPaste), FCanExecuteAction::CreateSP(this, &SSequencer::CanPaste) )
1259 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().PasteFromHistory, FExecuteAction::CreateSP(this, &SSequencer::PasteFromHistory), FCanExecuteAction::CreateLambda(CanPasteFromHistory) )
1265 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ToggleShowGotoBox, FExecuteAction::CreateLambda([this] { PlayTimeDisplay->Setup(); FSlateApplication::Get().SetKeyboardFocus(PlayTimeDisplay, EFocusCause::SetDirectly); }) )
1270 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ToggleShowTransformBox, FExecuteAction::CreateLambda([this] { TransformBox->ToggleVisibility(); }) )
1276 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().QuickTreeSearch, FExecuteAction::CreateLambda([this] { FSlateApplication::Get().SetKeyboardFocus(FilterRow->GetActiveSearchBox(), EFocusCause::SetDirectly); }) )
1281 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ToggleShowStretchBox, FExecuteAction::CreateLambda([this] { StretchBox->ToggleVisibility(); }) )
1286 Объявляет — auto OpenDirectorBlueprint = [WeakSequencer = SequencerPtr] { UMovieSceneSequence* Sequence = WeakSequencer.Pin()->GetFocusedMovieSceneSequence(); FMovieSceneSequenceEditor* SequenceEditor = Sequence ? FMovieSceneSequenceEditor::Find(Sequence) : nullptr; if (SequenceEditor) { UBlueprint* DirectorBP = SequenceEditor->GetOrCreateDirectorBlueprint(Sequence); if (DirectorBP) { FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(DirectorBP); } } };
1300 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().OpenDirectorBlueprint, FExecuteAction::CreateLambda(OpenDirectorBlueprint), FCanExecuteAction::CreateLambda(CanOpenDirectorBlueprint) )
1306 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().OpenTaggedBindingManager, FExecuteAction::CreateSP(this, &SSequencer::OpenTaggedBindingManager) )
1311 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().OpenNodeGroupsManager, FExecuteAction::CreateSP(this, &SSequencer::OpenNodeGroupsManager) )
1316 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ToggleToolBarVisible, FExecuteAction::CreateSP(this, &SSequencer::ToggleToolBarVisible) )
```

<a id="sym-1090658"></a>

## SSequencer::BindCommands::__anonb353776e1d02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1229 · function

```
SSequencer::BindCommands::__anonb353776e1d02
```

Лямбда AST · строки 1229–1236

```
1229 Захват лямбды — [this]
1230 Если (!HasFocusedDescendants() && !HasKeyboardFocus())
1232   Возвращает false
1235 Возвращает SequencerPtr.Pin()->GetClipboardStack().Num() != 0
```

<a id="sym-1090659"></a>

## SSequencer::BindCommands::__anonb353776e1e02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1238 · function

```
SSequencer::BindCommands::__anonb353776e1e02
```

Лямбда AST · строки 1238–1245

```
1238 Захват лямбды — [this]
1239 Объявляет — UMovieSceneSequence* RootSequence = SequencerPtr.Pin()->GetRootMovieSceneSequence();
1240 Если (RootSequence && RootSequence->GetTypedOuter<UBlueprint>() == nullptr && UMovieScene::IsTrackClassAllowed(UMovieSceneEventTrack::StaticClass()))
1242   Возвращает true
1244 Возвращает false
```

<a id="sym-1090660"></a>

## SSequencer::BindCommands::__anonb353776e1f02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1267 · function

```
SSequencer::BindCommands::__anonb353776e1f02
```

Лямбда AST · строки 1267–1267

```
1267 Захват лямбды — [this]
1267 Вызывает PlayTimeDisplay->Setup()
1267 Вызывает FSlateApplication::Get().SetKeyboardFocus(PlayTimeDisplay, EFocusCause::SetDirectly)
```

<a id="sym-1090661"></a>

## SSequencer::BindCommands::__anonb353776e2002

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1272 · function

```
SSequencer::BindCommands::__anonb353776e2002
```

Лямбда AST · строки 1272–1272

```
1272 Захват лямбды — [this]
1272 Вызывает TransformBox->ToggleVisibility()
```

<a id="sym-1090662"></a>

## SSequencer::BindCommands::__anonb353776e2102

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1278 · function

```
SSequencer::BindCommands::__anonb353776e2102
```

Лямбда AST · строки 1278–1278

```
1278 Захват лямбды — [this]
1278 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterRow->GetActiveSearchBox(), EFocusCause::SetDirectly)
```

<a id="sym-1090663"></a>

## SSequencer::BindCommands::__anonb353776e2202

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1283 · function

```
SSequencer::BindCommands::__anonb353776e2202
```

Лямбда AST · строки 1283–1283

```
1283 Захват лямбды — [this]
1283 Вызывает StretchBox->ToggleVisibility()
```

<a id="sym-1090664"></a>

## SSequencer::BindCommands::__anonb353776e2302

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1287 · function

```
SSequencer::BindCommands::__anonb353776e2302
```

Лямбда AST · строки 1287–1298

```
1286 Захват лямбды — [WeakSequencer = SequencerPtr]
1288 Объявляет — UMovieSceneSequence* Sequence = WeakSequencer.Pin()->GetFocusedMovieSceneSequence();
1289 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = Sequence ? FMovieSceneSequenceEditor::Find(Sequence) : nullptr;
1290 Если (SequenceEditor)
1292   Объявляет — UBlueprint* DirectorBP = SequenceEditor->GetOrCreateDirectorBlueprint(Sequence);
1293   Если (DirectorBP)
1295     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(DirectorBP)
```

<a id="sym-1090665"></a>

## SSequencer::OpenTickResolutionOptions

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1322 · function

```
void SSequencer::OpenTickResolutionOptions()
```

AST · строки 1322–1350

```
1324 Если (TSharedPtr<SWindow> Window = WeakTickResolutionOptionsWindow.Pin())
1326   Вызывает Window->DrawAttention(FWindowDrawAttentionParameters())
1327   Завершает вызов без значения
1330 Объявляет — TSharedRef<SWindow> TickResolutionOptionsWindow = SNew(SWindow) .Title(LOCTEXT("TickResolutionOptions_Title", "Advanced Time Properties")) .SupportsMaximize(false) .ClientSize(FVector2D(600.f, 510.f)) .Content() [ SNew(SSequencerTimePanel, SequencerPtr) ];
1339 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1340 Если (ParentWindow)
1342   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(TickResolutionOptionsWindow, ParentWindow.ToSharedRef())
1344 Иначе
1346   Вызывает FSlateApplication::Get().AddWindow(TickResolutionOptionsWindow)
1349 Записывает в WeakTickResolutionOptionsWindow значение TickResolutionOptionsWindow
```

<a id="sym-1090666"></a>

## SSequencer::NotifyPostChange

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1352 · function

```
void SSequencer::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

AST · строки 1352–1355

```
1353 Пустое тело функции.
```

<a id="sym-1090667"></a>

## SSequencer::GetViewSpacePlaybackRange

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1361 · function

```
TRange<FFrameNumber> SSequencer::GetViewSpacePlaybackRange(TAttribute<TRange<FFrameNumber>> RangeAttribute) const
```

AST · строки 1361–1374

```
1363 Объявляет — TRange<FFrameNumber> Range = RangeAttribute.Get();
1365 Объявляет — TSharedPtr<FTimeToPixel> TimeToPixel = TrackArea->GetTimeToPixel();
1366 Если (TimeToPixel->NonLinearTransform)
1368   Объявляет — double EndSeconds = Range.GetUpperBoundValue() / TimeToPixel->GetTickResolution();
1369   Объявляет — FFrameNumber EndFrame = (TimeToPixel->NonLinearTransform->SourceToView(EndSeconds) * TimeToPixel->GetTickResolution()).RoundToFrame();
1370   Вызывает Range.SetUpperBoundValue(EndFrame)
1373 Возвращает Range
```

<a id="sym-1090668"></a>

## SSequencer::OnViewSpacePlaybackRangeChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1376 · function

```
void SSequencer::OnViewSpacePlaybackRangeChanged(TRange<FFrameNumber> NewRange,FOnFrameRangeChanged OnPlaybackRangeChanged)
```

AST · строки 1376–1387

```
1378 Объявляет — TSharedPtr<FTimeToPixel> TimeToPixel = TrackArea->GetTimeToPixel();
1379 Если (TimeToPixel->NonLinearTransform)
1381   Объявляет — double EndSeconds = NewRange.GetUpperBoundValue() / TimeToPixel->GetTickResolution();
1382   Объявляет — FFrameNumber EndFrame = (TimeToPixel->NonLinearTransform->ViewToSource(EndSeconds) * TimeToPixel->GetTickResolution()).RoundToFrame();
1383   Вызывает NewRange.SetUpperBoundValue(EndFrame)
1386 Вызывает OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
```

<a id="sym-1090669"></a>

## SSequencer::UpdateOutlinerViewColumns

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1389 · function

```
void SSequencer::UpdateOutlinerViewColumns()
```

AST · строки 1389–1416

```
1391 Объявляет — using namespace UE::Sequencer;
1394 Объявляет — TArray<FColumnVisibilitySetting> ColumnVisibilitySettings;
1396 Перебор — for (FSequencerOutlinerColumnVisibility ColumnVisibility : OutlinerColumnVisibilities)
1398   Вызывает ColumnVisibilitySettings.AddUnique(FColumnVisibilitySetting(ColumnVisibility.Column->GetColumnName(), ColumnVisibility.bIsColumnVisible))
1401 Вызывает GetSequencerSettings()->SetOutlinerColumnVisibility(ColumnVisibilitySettings)
1404 Объявляет — TArray<TSharedPtr<IOutlinerColumn>> VisibleColumns;
1405 Перебор — for (FSequencerOutlinerColumnVisibility ColumnVisibility : OutlinerColumnVisibilities)
1407   Если (ColumnVisibility.bIsColumnVisible)
1409     Вызывает VisibleColumns.Add(ColumnVisibility.Column)
1414 Вызывает PinnedTreeView->SetOutlinerColumns(VisibleColumns)
1415 Вызывает TreeView->SetOutlinerColumns(VisibleColumns)
```

<a id="sym-1090670"></a>

## SSequencer::InitializeOutlinerColumns

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1418 · function

```
void SSequencer::InitializeOutlinerColumns()
```

AST · строки 1418–1461

```
1420 Объявляет — using namespace UE::Sequencer;
1422 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1423 Если (!Sequencer.IsValid())
1425   Завершает вызов без значения
1428 Вызывает OutlinerColumnVisibilities.Reset()
1430 Объявляет — const TMap<FName, TSharedPtr<IOutlinerColumn>>& RegisteredColumns = Sequencer->GetOutlinerColumns();
1433 Объявляет — TArray<FColumnVisibilitySetting> ColumnSettings = GetSequencerSettings()->GetOutlinerColumnSettings();
1434 Объявляет — TSet<FName> ColumnNamesFoundInSettings;
1437 Перебор — for (const FColumnVisibilitySetting& ColumnVisibility : ColumnSettings)
1439   Объявляет — const TSharedPtr<IOutlinerColumn>* OutlinerColumn = RegisteredColumns.Find(ColumnVisibility.ColumnName);
1440   Если (OutlinerColumn)
1442     Вызывает ColumnNamesFoundInSettings.Add(ColumnVisibility.ColumnName)
1443     Вызывает OutlinerColumnVisibilities.AddUnique(FSequencerOutlinerColumnVisibility(*OutlinerColumn, ColumnVisibility.bIsVisible))
1448 Перебор — for (const TTuple<FName, TSharedPtr<IOutlinerColumn>>& RegisteredColumn : RegisteredColumns)
1450   Если (!ColumnNamesFoundInSettings.Contains(RegisteredColumn.Key))
1452     Вызывает OutlinerColumnVisibilities.AddUnique(FSequencerOutlinerColumnVisibility(RegisteredColumn.Value))
1456 Вызывает Algo::Sort(OutlinerColumnVisibilities, [](const FSequencerOutlinerColumnVisibility& A, const FSequencerOutlinerColumnVisibility& B){ return A.Column->GetPosition() < B.Column->GetPosition(); })
1460 Вызывает UpdateOutlinerViewColumns()
```

<a id="sym-1090671"></a>

## SSequencer::InitializeOutlinerColumns::__anonb353776e2402

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1456 · function

```
SSequencer::InitializeOutlinerColumns::__anonb353776e2402(const FSequencerOutlinerColumnVisibility& A, const FSequencerOutlinerColumnVisibility& B)
```

Лямбда AST · строки 1456–1458

```
1456 Захват лямбды — []
1457 Возвращает A.Column->GetPosition() < B.Column->GetPosition()
```

<a id="sym-1090672"></a>

## SSequencer::HandleKeySelectionChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1466 · function

```
void SSequencer::HandleKeySelectionChanged()
```

AST · строки 1466–1468

```
1467 Пустое тело функции.
```

<a id="sym-1090673"></a>

## SSequencer::HandleOutlinerNodeSelectionChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1471 · function

```
void SSequencer::HandleOutlinerNodeSelectionChanged()
```

AST · строки 1471–1482

```
1473 Если (NodeGroupManager.IsValid())
1475   Вызывает NodeGroupManager->SelectItemsSelectedInSequencer()
1478 Если (SequencerTreeFilterStatusBar.IsValid())
1480   Вызывает SequencerTreeFilterStatusBar->UpdateText()
```

<a id="sym-1090674"></a>

## SSequencer::MakeToolBar

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1490 · function

```
TSharedRef<SWidget> SSequencer::MakeToolBar()
```

AST · строки 1490–1527

```
1492 Объявляет — using namespace UE::Sequencer::ToolMenus;
1494 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarMenuName))
1496   Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu(ToolbarMenuName, NAME_None, EMultiBoxType::ToolBar);
1497   Вызывает Toolbar->AddDynamicSection("PopulateToolBar", FNewToolMenuDelegate::CreateStatic(&SSequencer::PopulateToolBar))
1500 Вызывает RegisterViewOptionsToolMenu()
1502 Объявляет — TArray<TSharedPtr<FExtender>> AllExtenders;
1503 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
1504 Вызывает AllExtenders.Add(SequencerModule.GetToolBarExtensibilityManager()->GetAllExtenders())
1505 Вызывает AllExtenders.Append(ToolbarExtenders)
1507 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(AllExtenders);
1509 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1511 Объявляет — USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>();
1512 Записывает в ContextObject->WeakSequencer значение SequencerPtr
1514 Объявляет — FToolMenuContext Context(SequencerPtr.Pin()->GetCommandBindings(), Extender, ContextObject);
1516 Если (Sequencer.IsValid() && Sequencer->GetHostCapabilities().bSupportsSimpleView)
1518   Объявляет — UToolableTimelineMenuContext* const SimpleViewContext = NewObject<UToolableTimelineMenuContext>();
1519   Записывает в SimpleViewContext->WeakTimeline значение SimpleViewTimeline
1520   Вызывает Context.AddObject(SimpleViewContext)
1524 Вызывает OnInitToolMenuContext.ExecuteIfBound(Context)
1526 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarMenuName, Context)
```

<a id="sym-1090675"></a>

## SSequencer::PopulateToolBar

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1529 · function

```
void SSequencer::PopulateToolBar(UToolMenu * InMenu)
```

AST · строки 1529–1728

```
1531 Объявляет — const FName SequencerToolbarStyleName = UE::Sequencer::GSequencerToolbarStyleName;
1533 Объявляет — USequencerToolMenuContext* ContextObject = InMenu->FindContext<USequencerToolMenuContext>();
1534 Если (!ContextObject)
1536   Завершает вызов без значения
1539 Объявляет — TWeakPtr<FSequencer> WeakSequencer = StaticCastWeakPtr<FSequencer>(ContextObject->WeakSequencer);
1540 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1541 Если (!Sequencer)
1543   Завершает вызов без значения
1546 Объявляет — const TSharedRef<SSequencer> SequencerWidget = Sequencer->GetUnderlyingSequencerWidget();
1548 Объявляет — const TAttribute<EVisibility> FullViewVisibility = TAttribute<EVisibility>::CreateLambda([WeakSequencer]() { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); return (Sequencer.IsValid() && !Sequencer->IsSimpleView()) ? EVisibility::Visible : EVisibility::Collapsed; });
1555 Объявляет — FToolMenuSection& Section = InMenu->AddSection("BaseCommands");
1557 Если (Sequencer->IsLevelEditorSequencer())
1559   Объявляет — TAttribute<FSlateIcon> SaveIcon;
1560   Вызывает SaveIcon.Bind(TAttribute<FSlateIcon>::FGetter::CreateLambda([WeakSequencer] { if (WeakSequencer.IsValid()) { TArray<UMovieScene*> MovieScenesToSave; MovieSceneHelpers::GetDescendantMovieScenes(WeakSequencer.Pin()->GetRootMovieSceneSequence(), MovieScenesToSave); for (UMovieScene* MovieSceneToSave : MovieScenesToSave) { UPackage* MovieScenePackageToSave = MovieSceneToSave->GetOuter()->GetOutermost(); if (MovieScenePackageToSave->IsDirty()) { return FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SaveChanged"); } } } return FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save"); }))
1578   Если (Sequencer->GetHostCapabilities().bSupportsSaveMovieSceneAsset)
1580     Объявляет — FToolMenuEntry SaveEntry = FToolMenuEntry::InitToolBarButton( "Save", FUIAction(FExecuteAction::CreateSP(SequencerWidget, &SSequencer::OnSaveMovieSceneClicked)), LOCTEXT("SaveDirtyPackages", "Save"), LOCTEXT("SaveDirtyPackagesTooltip", "Saves the current sequence and any subsequences"), SaveIcon );
1587     Записывает в SaveEntry.StyleNameOverride значение SequencerToolbarStyleName
1588     Вызывает Section.AddEntry(SaveEntry)
1591   Объявляет — FToolMenuEntry FindInContentBrowserEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().FindInContentBrowser, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "SystemWideCommands.FindInContentBrowser"));
1592   Записывает в FindInContentBrowserEntry.StyleNameOverride значение SequencerToolbarStyleName
1593   Записывает в FindInContentBrowserEntry.Visibility значение FullViewVisibility
1594   Вызывает Section.AddEntry(FindInContentBrowserEntry)
1596   Объявляет — FToolMenuEntry CreateCameraEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().CreateCamera);
1597   Записывает в CreateCameraEntry.StyleNameOverride значение SequencerToolbarStyleName
1598   Записывает в CreateCameraEntry.Visibility значение FullViewVisibility
1599   Вызывает Section.AddEntry(CreateCameraEntry)
1601   Если (Sequencer->GetHostCapabilities().bSupportsRenderMovie)
1603     Объявляет — FToolMenuEntry RenderMovieEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().RenderMovie, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.OpenCinematic"));
1604     Записывает в RenderMovieEntry.StyleNameOverride значение SequencerToolbarStyleName
1605     Записывает в RenderMovieEntry.Visibility значение FullViewVisibility
1606     Вызывает Section.AddEntry(RenderMovieEntry)
1608     Объявляет — FToolMenuEntry RenderMovieOptionsEntry = FToolMenuEntry::InitComboButton( "RenderMovieOptions", FUIAction(), FOnGetContent::CreateSP(SequencerWidget, &SSequencer::MakeRenderMovieMenu), LOCTEXT("RenderMovieOptions", "Render Movie Options"), LOCTEXT("RenderMovieOptionsToolTip", "Render Movie Options"), TAttribute<FSlateIcon>(), true );
1617     Записывает в RenderMovieOptionsEntry.StyleNameOverride значение SequencerToolbarStyleName
1618     Записывает в RenderMovieOptionsEntry.Visibility значение FullViewVisibility
1619     Вызывает Section.AddEntry(RenderMovieOptionsEntry)
1622   Объявляет — UMovieSceneSequence* RootSequence = Sequencer->GetRootMovieSceneSequence();
1623   Если (RootSequence->GetTypedOuter<UBlueprint>() == nullptr && UMovieScene::IsTrackClassAllowed(UMovieSceneEventTrack::StaticClass()))
1626     Объявляет — FToolMenuEntry OpenDirectorBlueprintEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().OpenDirectorBlueprint, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenLevelBlueprint"));
1627     Записывает в OpenDirectorBlueprintEntry.StyleNameOverride значение SequencerToolbarStyleName
1628     Записывает в OpenDirectorBlueprintEntry.Visibility значение FullViewVisibility
1629     Вызывает Section.AddEntry(OpenDirectorBlueprintEntry)
1632   Вызывает Section.AddSeparator(NAME_None)
1635 Объявляет — FToolMenuEntry ActionsEntry = FToolMenuEntry::InitComboButton( "Actions", FUIAction(), FOnGetContent::CreateSP(SequencerWidget, &SSequencer::MakeActionsMenu), LOCTEXT("Actions", "Actions"), LOCTEXT("ActionsToolTip", "Actions"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Actions") );
1643 Записывает в ActionsEntry.StyleNameOverride значение SequencerToolbarStyleName
1644 Записывает в ActionsEntry.Visibility значение FullViewVisibility
1645 Вызывает Section.AddEntry(ActionsEntry)
1647 Объявляет — FToolMenuEntry ViewOptionsEntry = FToolMenuEntry::InitComboButton( "ViewOptions", FUIAction(), FNewToolMenuWidget::CreateSP(SequencerWidget, &SSequencer::MakeViewMenu), LOCTEXT("ViewOptions", "View Options"), LOCTEXT("ViewOptionsToolTip", "View Options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visibility") );
1655 Записывает в ViewOptionsEntry.StyleNameOverride значение SequencerToolbarStyleName
1656 Вызывает Section.AddEntry(ViewOptionsEntry)
1658 Объявляет — FToolMenuEntry PlaybackOptionsEntry = FToolMenuEntry::InitComboButton( "PlaybackOptions", FUIAction(), FOnGetContent::CreateSP(SequencerWidget, &SSequencer::MakePlaybackMenu), LOCTEXT("PlaybackOptions", "Playback Options"), LOCTEXT("PlaybackOptionsToolTip", "Playback Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.PlaybackOptions") );
1666 Записывает в PlaybackOptionsEntry.StyleNameOverride значение SequencerToolbarStyleName
1667 Вызывает Section.AddEntry(PlaybackOptionsEntry)
1669 Вызывает Section.AddSeparator(NAME_None)
1671 Вызывает Section.AddEntry(UE::Sequencer::MakeKeyGroupMenuEntry_ToolMenus(WeakSequencer))
1672 Вызывает Section.AddEntry(UE::Sequencer::MakeAutoKeyMenuEntry(Sequencer))
1673 Если (TOptional<FToolMenuEntry> AllowEditsEntry = UE::Sequencer::MakeAllowEditsModeMenuEntry(Sequencer))
1675   Записывает в AllowEditsEntry->Visibility значение FullViewVisibility
1676   Вызывает Section.AddEntry(*AllowEditsEntry)
1679 Вызывает Section.AddSeparator(NAME_None)
1683 Объявляет — FToolMenuSection& SnappingSection = InMenu->AddSection("Snapping");
1685 Объявляет — FToolMenuEntry ToggleIsSnapEnabledEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().ToggleIsSnapEnabled, TAttribute<FText>(FText::GetEmpty()));
1686 Записывает в ToggleIsSnapEnabledEntry.StyleNameOverride значение SequencerToolbarStyleName
1687 Вызывает SnappingSection.AddEntry(ToggleIsSnapEnabledEntry)
1689 Объявляет — FToolMenuEntry SnapOptionsEntry = FToolMenuEntry::InitComboButton( "SnapOptions", FUIAction(), FOnGetContent::CreateSP(SequencerWidget, &SSequencer::MakeSnapMenu), LOCTEXT("SnapOptions", "Options"), LOCTEXT("SnapOptionsToolTip", "Snapping Options"), TAttribute<FSlateIcon>(), true );
1698 Записывает в SnapOptionsEntry.StyleNameOverride значение SequencerToolbarStyleName
1699 Вызывает SnappingSection.AddEntry(SnapOptionsEntry)
1701 Объявляет — FToolMenuEntry ToggleWholeFramesEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().ToggleForceWholeFrames);
1703 Записывает в ToggleWholeFramesEntry.StyleNameOverride значение SequencerToolbarStyleName
1704 Вызывает SnappingSection.AddEntry(ToggleWholeFramesEntry)
1706 Вызывает SnappingSection.AddSeparator("PlayRate")
1708 Объявляет — FToolMenuEntry PlayRateEntry = FToolMenuEntry::InitWidget( "PlayRate", SNew(SSequencerPlayRateCombo, Sequencer, SequencerWidget) .Visibility(Sequencer.Get(), &FSequencer::GetPlayRateComboVisibility), LOCTEXT("PlayRate", "PlayRate"));
1713 Записывает в PlayRateEntry.StyleNameOverride значение SequencerToolbarStyleName
1714 Вызывает SnappingSection.AddEntry(PlayRateEntry)
1718 Объявляет — FToolMenuSection& CurveEditorSection = InMenu->AddSection("CurveEditor");
1721 Если (Sequencer->GetHostCapabilities().bSupportsCurveEditor)
1723   Объявляет — FToolMenuEntry ShowCurveEditorEntry = FToolMenuEntry::InitToolBarButton(FSequencerCommands::Get().ToggleShowCurveEditor, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor"));
1724   Записывает в ShowCurveEditorEntry.StyleNameOverride значение SequencerToolbarStyleName
1725   Вызывает CurveEditorSection.AddEntry(ShowCurveEditorEntry)
```

<a id="sym-1090676"></a>

## SSequencer::PopulateToolBar::__anonb353776e2502

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1549 · function

```
SSequencer::PopulateToolBar::__anonb353776e2502()
```

Лямбда AST · строки 1549–1552

```
1548 Захват лямбды — [WeakSequencer]
1550 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1551 Возвращает (Sequencer.IsValid() && !Sequencer->IsSimpleView()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090677"></a>

## SSequencer::PopulateToolBar::__anonb353776e2602

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1561 · function

```
SSequencer::PopulateToolBar::__anonb353776e2602
```

Лямбда AST · строки 1561–1576

```
1560 Захват лямбды — [WeakSequencer]
1562 Если (WeakSequencer.IsValid())
1564   Объявляет — TArray<UMovieScene*> MovieScenesToSave;
1565   Вызывает MovieSceneHelpers::GetDescendantMovieScenes(WeakSequencer.Pin()->GetRootMovieSceneSequence(), MovieScenesToSave)
1566   Перебор — for (UMovieScene* MovieSceneToSave : MovieScenesToSave)
1568     Объявляет — UPackage* MovieScenePackageToSave = MovieSceneToSave->GetOuter()->GetOutermost();
1569     Если (MovieScenePackageToSave->IsDirty())
1571       Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SaveChanged")
1575 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save")
```

<a id="sym-1090678"></a>

## SSequencer::RegisterViewOptionsToolMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1730 · function

```
void SSequencer::RegisterViewOptionsToolMenu()
```

AST · строки 1730–1748

```
1732 Объявляет — using namespace UE::Sequencer::ToolMenus;
1734 Если (!UToolMenus::Get()->IsMenuRegistered(ViewOptionsMenuName))
1736   Объявляет — UToolMenu* ViewOptions = UToolMenus::Get()->RegisterMenu(ViewOptionsMenuName, NAME_None, EMultiBoxType::Menu);
1737   Вызывает ViewOptions->AddDynamicSection("Sequencer", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { USequencerToolMenuContext* Context = Menu->FindContext<USequencerToolMenuContext>(); const TSharedPtr<ISequencer> SequencerPin = Context ? Context->WeakSequencer.Pin() : nullptr; if (SequencerPin) { const TSharedRef<SSequencer> SequencerWidget = StaticCastSharedPtr<FSequencer>(SequencerPin)->GetUnderlyingSequencerWidget(); SequencerWidget->PopulateViewOptionMenu(Menu); } }))
```

<a id="sym-1090679"></a>

## SSequencer::RegisterViewOptionsToolMenu::__anonb353776e2702

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1738 · function

```
SSequencer::RegisterViewOptionsToolMenu::__anonb353776e2702(UToolMenu* Menu)
```

Лямбда AST · строки 1738–1746

```
1737 Захват лямбды — []
1739 Объявляет — USequencerToolMenuContext* Context = Menu->FindContext<USequencerToolMenuContext>();
1740 Объявляет — const TSharedPtr<ISequencer> SequencerPin = Context ? Context->WeakSequencer.Pin() : nullptr;
1741 Если (SequencerPin)
1743   Объявляет — const TSharedRef<SSequencer> SequencerWidget = StaticCastSharedPtr<FSequencer>(SequencerPin)->GetUnderlyingSequencerWidget();
1744   Вызывает SequencerWidget->PopulateViewOptionMenu(Menu)
```

<a id="sym-1090680"></a>

## SSequencer::MakeAddMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1750 · function

```
TSharedRef<SWidget> SSequencer::MakeAddMenu()
```

AST · строки 1750–1769

```
1752 Объявляет — using namespace UE::Sequencer;
1754 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1756 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(AddMenuExtenders);
1757 Объявляет — FMenuBuilder MenuBuilder(true, Sequencer->GetCommandBindings(), Extender);
1759 Если (SequencerPtr.Pin()->GetHostCapabilities().bSupportsAddFromContentBrowser)
1761   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().AddSelectionFromContentBrowser, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Use"))
1765 Вызывает Sequencer->GetViewModel()->GetOutliner()->CastThisChecked<FSequencerOutlinerViewModel>()->BuildContextMenu(MenuBuilder)
1768 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090681"></a>

## SSequencer::MakeActionsMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1771 · function

```
TSharedRef<SWidget> SSequencer::MakeActionsMenu()
```

AST · строки 1771–1840

```
1773 Объявляет — using namespace UE::Sequencer;
1775 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1776 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
1778 Объявляет — TArray<TSharedPtr<FExtender>> AllExtenders;
1779 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
1780 Вызывает AllExtenders.Add(SequencerModule.GetActionsMenuExtensibilityManager()->GetAllExtenders())
1781 Вызывает AllExtenders.Append(ActionsMenuExtenders)
1783 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(AllExtenders);
1784 Объявляет — FMenuBuilder MenuBuilder(true, Sequencer->GetCommandBindings(), Extender);
1786 Если (Sequencer->GetHostCapabilities().bSupportsSaveMovieSceneAsset)
1788   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAs", "Save As..."), LOCTEXT("SaveAsTooltip", "Saves the current sequence under a different name"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save"), FUIAction(FExecuteAction::CreateRaw(this, &SSequencer::OnSaveMovieSceneAsClicked)))
1795 Вызывает MenuBuilder.BeginSection("SequenceOptions", LOCTEXT("SequenceOptionsHeader", "Sequence"))
1797 Объявляет — UMovieSceneSequence* RootSequence = Sequencer->GetRootMovieSceneSequence();
1798 Если (RootSequence->GetTypedOuter<UBlueprint>() == nullptr)
1801   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().OpenDirectorBlueprint, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenLevelBlueprint"))
1804 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().OpenTaggedBindingManager)
1805 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().OpenNodeGroupsManager)
1807 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().RestoreAnimatedState)
1809 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AdvancedHeader", "Advanced"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SSequencer::FillAdvancedMenu))
1811 Вызывает MenuBuilder.EndSection()
1814 Вызывает MenuBuilder.BeginSection("Transform", LOCTEXT("TransformHeader", "Transform"))
1816 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().ToggleShowTransformBox)
1817 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().ToggleShowStretchBox)
1818 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().TranslateLeft)
1819 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().TranslateRight)
1820 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().TrimOrExtendSectionLeft)
1821 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().TrimOrExtendSectionRight)
1822 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().AlignSelectionToPlayhead)
1824 Вызывает MenuBuilder.EndSection()
1827 Вызывает MenuBuilder.BeginSection("SelectionRange", LOCTEXT("SelectionRangeHeader", "Selection Range"))
1829 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetSelectionRangeStart)
1830 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetSelectionRangeEnd)
1831 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().ClearSelectionRange)
1832 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SelectKeysInSelectionRange)
1833 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SelectSectionsInSelectionRange)
1834 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SelectMarkersInSelectionRange)
1835 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SelectAllInSelectionRange)
1837 Вызывает MenuBuilder.EndSection()
1839 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090682"></a>

## SSequencer::FillAdvancedMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1842 · function

```
void SSequencer::FillAdvancedMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1842–1963

```
1844 Если (SequencerPtr.Pin()->IsLevelEditorSequencer())
1846   Вызывает MenuBuilder.BeginSection("Bindings", LOCTEXT("BindingsMenuHeader", "Bindings"))
1848   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().RebindPossessableReferences)
1849   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().FixPossessableObjectClass)
1851   Вызывает MenuBuilder.EndSection()
1854 Вызывает MenuBuilder.BeginSection( "NetworkingOptions", LOCTEXT( "NetworkingOptionsHeader", "Networking" ) )
1856 Объявляет — auto SetNetworkMode = [WeakSequencer = SequencerPtr](EMovieSceneServerClientMask InMode) { TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); if (SequencerPin) { // When changing the enumlated network mode, we have to re-initialize and re-compile the // sequence data to ensure that the emulation is reading the correct client/server/all data FMovieSceneRootEvaluationTemplateInstance& Template = SequencerPin->GetEvaluationTemplate(); UMovieSceneSequence* RootSequence = Template.GetRootSequence(); // Set the new emulation mode Template.SetEmulatedNetworkMask(InMode); // Since sequencer owns its own compiled data manager, it's ok to override the mask here and reset everything Template.GetCompiledDataManager()->SetEmulatedNetworkMask(InMode); // Reinitialize the template again Template.Initialize(*RootSequence, *SequencerPin, Template.GetCompiledDataManager()); } };
1875 Объявляет — auto IsNetworkModeChecked = [WeakSequencer = SequencerPtr](EMovieSceneServerClientMask InMode) { TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); if (SequencerPin) { return InMode == SequencerPin->GetEvaluationTemplate().GetEmulatedNetworkMask(); } return false; };
1885 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NetworkEmulationAllLabel", "Do not emulate (default)"), LOCTEXT("NetworkEmulationAllTooltip", "Play this sequence with all sub sequences, regardless of their network mask."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetNetworkMode, EMovieSceneServerClientMask::All), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsNetworkModeChecked, EMovieSceneServerClientMask::All) ), NAME_None, EUserInterfaceActionType::RadioButton)
1897 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NetworkEmulationClientLabel", "Emulate as Client"), LOCTEXT("NetworkEmulationClientTooltip", "Plays this sequence as if it were being played on a client (excludes server only cinematics)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetNetworkMode, EMovieSceneServerClientMask::Client), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsNetworkModeChecked, EMovieSceneServerClientMask::Client) ), NAME_None, EUserInterfaceActionType::RadioButton)
1909 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NetworkEmulationServerLabel", "Emulate as Server"), LOCTEXT("NetworkEmulationServerTooltip", "Plays this sequence as if it were being played on a server (excludes client only cinematics)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetNetworkMode, EMovieSceneServerClientMask::Server), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsNetworkModeChecked, EMovieSceneServerClientMask::Server) ), NAME_None, EUserInterfaceActionType::RadioButton)
1921 Вызывает MenuBuilder.EndSection()
1923 Вызывает MenuBuilder.BeginSection( "VolatilityOptions", LOCTEXT( "VolatilityOptionsHeader", "Volatility" ) )
1925 Объявляет — auto ToggleVolatility = [WeakSequencer = SequencerPtr](EMovieSceneSequenceFlags InFlags) { TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); if (SequencerPin) { const FScopedTransaction Transaction(LOCTEXT("ToggleVolatility", "Toggle Volatility")); UMovieSceneSequence* RootSequence = SequencerPin->GetRootMovieSceneSequence(); RootSequence->Modify(); RootSequence->SetSequenceFlags(RootSequence->GetFlags() ^ InFlags); } };
1939 Объявляет — auto IsVolatilityChecked = [WeakSequencer = SequencerPtr](EMovieSceneSequenceFlags InFlags) { TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); if (SequencerPin) { UMovieSceneSequence* RootSequence = SequencerPin->GetRootMovieSceneSequence(); return ((uint8)RootSequence->GetFlags() & (uint8)InFlags) != 0; } return false; };
1950 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("VolatilityVolatileLabel", "Volatile"), LOCTEXT("VolatilityVolatileTooltip", "Flag signifying that this sequence can change dynamically at runtime or during the game so the template must be checked for validity and recompiled as necessary before each evaluation.  The absence of this flag will result in the same compiled data being used for the duration of the program, as well as being pre-built during cook. As such, any dynamic changes to the sequence will not be reflected in the evaluation itself. This flag *must* be set if *any* procedural changes will be made to the source sequence data in-game."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleVolatility, EMovieSceneSequenceFlags::Volatile), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsVolatilityChecked, EMovieSceneSequenceFlags::Volatile) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1962 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090683"></a>

## SSequencer::FillAdvancedMenu::__anonb353776e2802

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1857 · function

```
SSequencer::FillAdvancedMenu::__anonb353776e2802(EMovieSceneServerClientMask InMode)
```

Лямбда AST · строки 1857–1874

```
1856 Захват лямбды — [WeakSequencer = SequencerPtr]
1858 Объявляет — TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
1859 Если (SequencerPin)
1863   Объявляет — FMovieSceneRootEvaluationTemplateInstance& Template = SequencerPin->GetEvaluationTemplate();
1865   Объявляет — UMovieSceneSequence* RootSequence = Template.GetRootSequence();
1868   Вызывает Template.SetEmulatedNetworkMask(InMode)
1870   Вызывает Template.GetCompiledDataManager()->SetEmulatedNetworkMask(InMode)
1872   Вызывает Template.Initialize(*RootSequence, *SequencerPin, Template.GetCompiledDataManager())
```

<a id="sym-1090684"></a>

## SSequencer::FillAdvancedMenu::__anonb353776e2902

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1876 · function

```
SSequencer::FillAdvancedMenu::__anonb353776e2902(EMovieSceneServerClientMask InMode)
```

Лямбда AST · строки 1876–1883

```
1875 Захват лямбды — [WeakSequencer = SequencerPtr]
1877 Объявляет — TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
1878 Если (SequencerPin)
1880   Возвращает InMode == SequencerPin->GetEvaluationTemplate().GetEmulatedNetworkMask()
1882 Возвращает false
```

<a id="sym-1090685"></a>

## SSequencer::FillAdvancedMenu::__anonb353776e2a02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1926 · function

```
SSequencer::FillAdvancedMenu::__anonb353776e2a02(EMovieSceneSequenceFlags InFlags)
```

Лямбда AST · строки 1926–1938

```
1925 Захват лямбды — [WeakSequencer = SequencerPtr]
1927 Объявляет — TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
1928 Если (SequencerPin)
1930   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleVolatility", "Toggle Volatility"));
1932   Объявляет — UMovieSceneSequence* RootSequence = SequencerPin->GetRootMovieSceneSequence();
1934   Вызывает RootSequence->Modify()
1936   Вызывает RootSequence->SetSequenceFlags(RootSequence->GetFlags() ^ InFlags)
```

<a id="sym-1090686"></a>

## SSequencer::FillAdvancedMenu::__anonb353776e2b02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1940 · function

```
SSequencer::FillAdvancedMenu::__anonb353776e2b02(EMovieSceneSequenceFlags InFlags)
```

Лямбда AST · строки 1940–1948

```
1939 Захват лямбды — [WeakSequencer = SequencerPtr]
1941 Объявляет — TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
1942 Если (SequencerPin)
1944   Объявляет — UMovieSceneSequence* RootSequence = SequencerPin->GetRootMovieSceneSequence();
1945   Возвращает ((uint8)RootSequence->GetFlags() & (uint8)InFlags) != 0
1947 Возвращает false
```

<a id="sym-1090687"></a>

## SSequencer::MakeViewMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1965 · function

```
TSharedRef<SWidget> SSequencer::MakeViewMenu(const FToolMenuContext & InContext)
```

AST · строки 1965–1983

```
1968 Объявляет — USequencerToolMenuContext* RootContextObject = InContext.FindContext<USequencerToolMenuContext>();
1971 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1972 Объявляет — FToolMenuContext Context(Sequencer->GetCommandBindings());
1973 Вызывает Context.AddObject(RootContextObject)
1976 Объявляет — TArray<TSharedPtr<FExtender>> AllExtenders;
1977 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
1978 Вызывает AllExtenders.Add(SequencerModule.GetViewMenuExtensibilityManager()->GetAllExtenders())
1979 Вызывает AllExtenders.Append(ViewMenuExtenders)
1980 Вызывает Context.AddExtender(FExtender::Combine(AllExtenders))
1982 Возвращает UToolMenus::Get()->GenerateWidget(UE::Sequencer::ToolMenus::ViewOptionsMenuName, Context)
```

<a id="sym-1090688"></a>

## SSequencer::PopulateViewOptionMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 1985 · function

```
void SSequencer::PopulateViewOptionMenu(UToolMenu * InToolMenu)
```

AST · строки 1985–2062

```
1987 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
1988 Если (!Sequencer.IsValid())
1990   Завершает вызов без значения
1993 Если (Sequencer->GetHostCapabilities().bSupportsSidebar)
1995   Вызывает InToolMenu->AddMenuEntry(TEXT("SidebarVisible"), FToolMenuEntry::InitMenuEntry(FSequencerCommands::Get().ToggleSidebarVisible))
1996   Вызывает InToolMenu->AddMenuEntry(TEXT("SelectionDetailsPoppedOut"), FToolMenuEntry::InitMenuEntry(FSequencerCommands::Get().ToggleSelectionDetailsPoppedOut))
1999 Если (Sequencer->IsLevelEditorSequencer())
2001   Объявляет — FToolMenuSection& PilotCameraSection = InToolMenu->AddSection("PilotCamera", LOCTEXT("PilotCamera", "Pilot Camera"));
2002   Вызывает PilotCameraSection.AddMenuEntry(FSequencerCommands::Get().TogglePilotCamera)
2003   Вызывает PilotCameraSection.AddMenuEntry(FSequencerCommands::Get().ToggleRestoreOriginalViewportOnCameraCutUnlock)
2004   Вызывает PilotCameraSection.AddMenuEntry(FSequencerCommands::Get().TogglePreviewCameraCutsInSimulate)
2007 Объявляет — FToolMenuSection& SequencerSettingsSection = InToolMenu->AddSection("SequencerSettings", LOCTEXT("SequencerSettings", "Sequencer Settings"));
2009 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleAutoScroll )
2010 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleShowTransportControl )
2011 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleTransportControlsPoppedOut )
2012 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleShowRangeSlider )
2013 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleShowBottomTimeSlider )
2014 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleLayerBars )
2015 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleKeyBars )
2016 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleChannelColors )
2017 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleShowInfoButton )
2018 Вызывает SequencerSettingsSection.AddMenuEntry( FSequencerCommands::Get().ToggleShowPreAndPostRoll )
2020 Вызывает SequencerSettingsSection.AddSubMenu("ViewDensityMenu", LOCTEXT("ViewDensityMenuLabel", "View Density"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SSequencer::FillViewDensityMenu))
2023 Если (OutlinerColumnVisibilities.Num() > 0)
2025   Вызывает SequencerSettingsSection.AddSubMenu("ColumnVisibility", LOCTEXT("ColumnVisibilityHeader", "Columns"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SSequencer::FillColumnVisibilityMenu))
2029 Объявляет — const auto OnZeroPadChanged = [this](uint8 NewValue) { GetSequencerSettings()->SetZeroPadFrames(NewValue); };
2032 Объявляет — const TSharedRef<SWidget> ZeroPaddingWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<uint8>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](uint8 Value, ETextCommit::Type) { OnZeroPadChanged(Value); }) .OnValueChanged_Lambda(OnZeroPadChanged) .MinValue(0) .MaxValue(8) .Value_Lambda([this]() -> uint8 { return GetSequencerSettings()->GetZeroPadFrames(); }) ];
2051 Вызывает SequencerSettingsSection.AddEntry( FToolMenuEntry::InitWidget("ZeroPadding", ZeroPaddingWidget, LOCTEXT("ZeroPaddingText", "Zero Pad Frame Numbers")) )
2056 Объявляет — FToolMenuSection& MarkedFramesSection = InToolMenu->AddSection("MarkedFrames", LOCTEXT("MarkedFramesHeader", "Marked Frames"));
2058 Вызывает MarkedFramesSection.AddMenuEntry(FSequencerCommands::Get().ToggleShowMarkedFrames)
2059 Вызывает MarkedFramesSection.AddMenuEntry(FSequencerCommands::Get().ToggleShowMarkedFramesGlobally)
2060 Вызывает MarkedFramesSection.AddMenuEntry(FSequencerCommands::Get().ClearGlobalMarkedFrames)
```

<a id="sym-1090689"></a>

## SSequencer::PopulateViewOptionMenu::__anonb353776e2c02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2029 · function

```
SSequencer::PopulateViewOptionMenu::__anonb353776e2c02(uint8 NewValue)
```

Лямбда AST · строки 2029–2031

```
2029 Захват лямбды — [this]
2030 Вызывает GetSequencerSettings()->SetZeroPadFrames(NewValue)
```

<a id="sym-1090690"></a>

## SSequencer::PopulateViewOptionMenu::__anonb353776e2d02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2043 · function

```
SSequencer::PopulateViewOptionMenu::__anonb353776e2d02(uint8 Value, ETextCommit::Type)
```

Лямбда AST · строки 2043–2043

```
2043 Захват лямбды — [=]
2043 Вызывает OnZeroPadChanged(Value)
```

<a id="sym-1090691"></a>

## SSequencer::PopulateViewOptionMenu::__anonb353776e2e02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2047 · function

```
uint8 SSequencer::PopulateViewOptionMenu::__anonb353776e2e02()
```

Лямбда AST · строки 2047–2049

```
2047 Захват лямбды — [this]
2048 Возвращает GetSequencerSettings()->GetZeroPadFrames()
```

<a id="sym-1090692"></a>

## SSequencer::OpenTaggedBindingManager

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2064 · function

```
void SSequencer::OpenTaggedBindingManager()
```

AST · строки 2064–2092

```
2066 Если (TSharedPtr<SWindow> Window = WeakExposedBindingsWindow.Pin())
2068   Вызывает Window->DrawAttention(FWindowDrawAttentionParameters())
2069   Завершает вызов без значения
2072 Объявляет — TSharedRef<SWindow> ExposedBindingsWindow = SNew(SWindow) .Title(FText::Format(LOCTEXT("ExposedBindings_Title", "Bindings Exposed in {0}"), FText::FromName(SequencerPtr.Pin()->GetRootMovieSceneSequence()->GetFName()))) .SupportsMaximize(false) .ClientSize(FVector2D(600.f, 500.f)) .Content() [ SNew(SObjectBindingTagManager, SequencerPtr) ];
2081 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
2082 Если (ParentWindow)
2084   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExposedBindingsWindow, ParentWindow.ToSharedRef())
2086 Иначе
2088   Вызывает FSlateApplication::Get().AddWindow(ExposedBindingsWindow)
2091 Записывает в WeakExposedBindingsWindow значение ExposedBindingsWindow
```

<a id="sym-1090693"></a>

## SSequencer::OpenNodeGroupsManager

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2094 · function

```
void SSequencer::OpenNodeGroupsManager()
```

AST · строки 2094–2122

```
2096 Если (TSharedPtr<SWindow> Window = WeakNodeGroupWindow.Pin())
2098   Вызывает Window->DrawAttention(FWindowDrawAttentionParameters())
2099   Завершает вызов без значения
2102 Объявляет — TSharedRef<SWindow> NodeGroupManagerWindow = SNew(SWindow) .Title(FText::Format(LOCTEXT("NodeGroup_Title", "Groups in {0}"), FText::FromName(SequencerPtr.Pin()->GetRootMovieSceneSequence()->GetFName()))) .SupportsMaximize(false) .ClientSize(FVector2D(600.f, 500.f)) .Content() [ SAssignNew(NodeGroupManager, SSequencerGroupManager, SequencerPtr) ];
2111 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
2112 Если (ParentWindow)
2114   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NodeGroupManagerWindow, ParentWindow.ToSharedRef())
2116 Иначе
2118   Вызывает FSlateApplication::Get().AddWindow(NodeGroupManagerWindow)
2121 Записывает в WeakNodeGroupWindow значение NodeGroupManagerWindow
```

<a id="sym-1090694"></a>

## SSequencer::FillPlaybackSpeedMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2124 · function

```
void SSequencer::FillPlaybackSpeedMenu(FMenuBuilder & InMenuBarBuilder)
```

AST · строки 2124–2147

```
2126 Объявляет — TArray<float> PlaybackSpeeds = OnGetPlaybackSpeeds.Execute();
2128 Вызывает InMenuBarBuilder.BeginSection("PlaybackSpeed")
2129 Цикл — for( int32 PlaybackSpeedIndex = 0; PlaybackSpeedIndex < PlaybackSpeeds.Num(); ++PlaybackSpeedIndex )
2131   Объявляет — float PlaybackSpeed = PlaybackSpeeds[PlaybackSpeedIndex];
2132   Объявляет — const FText MenuStr = FText::Format( LOCTEXT("PlaybackSpeedStr", "{0}"), FText::AsNumber( PlaybackSpeed ) );
2133   Вызывает InMenuBarBuilder.AddMenuEntry(MenuStr, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, PlaybackSpeed] { SequencerPtr.Pin()->SetPlaybackSpeed(PlaybackSpeed); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda( [this, PlaybackSpeed]{ return SequencerPtr.Pin()->GetPlaybackSpeed() == PlaybackSpeed; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2146 Вызывает InMenuBarBuilder.EndSection()
```

<a id="sym-1090695"></a>

## SSequencer::FillPlaybackSpeedMenu::__anonb353776e2f02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2136 · function

```
SSequencer::FillPlaybackSpeedMenu::__anonb353776e2f02
```

Лямбда AST · строки 2136–2138

```
2135 Захват лямбды — [this, PlaybackSpeed]
2137 Вызывает SequencerPtr.Pin()->SetPlaybackSpeed(PlaybackSpeed)
```

<a id="sym-1090696"></a>

## SSequencer::FillPlaybackSpeedMenu::__anonb353776e3002

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2139 · function

```
SSequencer::FillPlaybackSpeedMenu::__anonb353776e3002
```

Лямбда AST · строки 2139–2139

```
2139 Захват лямбды — []
2139 Возвращает true
```

<a id="sym-1090697"></a>

## SSequencer::FillPlaybackSpeedMenu::__anonb353776e3102

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2140 · function

```
SSequencer::FillPlaybackSpeedMenu::__anonb353776e3102
```

Лямбда AST · строки 2140–2140

```
2140 Захват лямбды — [this, PlaybackSpeed]
2140 Возвращает SequencerPtr.Pin()->GetPlaybackSpeed() == PlaybackSpeed
```

<a id="sym-1090698"></a>

## SSequencer::FillViewDensityMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2149 · function

```
void SSequencer::FillViewDensityMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 2149–2216

```
2151 Объявляет — using namespace UE::Sequencer;
2153 Объявляет — auto SetViewDensity = [this](EViewDensity InViewDensity){ TSharedPtr<FEditorViewModel> Editor = this->SequencerPtr.Pin()->GetViewModel(); Editor->SetViewDensity(InViewDensity); if (USequencerSettings* Settings = this->GetSequencerSettings()) { if (InViewDensity == EViewDensity::Compact) { Settings->SetViewDensity("Compact"); } else if (InViewDensity == EViewDensity::Relaxed) { Settings->SetViewDensity("Relaxed"); } else { Settings->SetViewDensity("Variable"); } } };
2173 Объявляет — auto IsCurrentViewDensity = [this](EViewDensity InViewDensity){ TSharedPtr<FEditorViewModel> Editor = this->SequencerPtr.Pin()->GetViewModel(); return Editor->GetViewDensity().Density == InViewDensity; };
2178 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("VariableViewDensity_Label", "Variable"), LOCTEXT("VariableViewDensity_Tooltip", "Change Sequencer to use a variable height view mode withe inner items displaying more condensed than outer items"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetViewDensity, EViewDensity::Variable), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsCurrentViewDensity, EViewDensity::Variable) ), NAME_None, EUserInterfaceActionType::RadioButton )
2191 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CompactViewDensity_Label", "Compact"), LOCTEXT("CompactViewDensity_Tooltip", "Change Sequencer to use a compact view mode with uniform track heights"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetViewDensity, EViewDensity::Compact), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsCurrentViewDensity, EViewDensity::Compact) ), NAME_None, EUserInterfaceActionType::RadioButton )
2204 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("RelaxedViewDensity_Label", "Relaxed"), LOCTEXT("RelaxedViewDensity_Tooltip", "Change Sequencer to use a relaxed view mode with larger uniform track heights"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetViewDensity, EViewDensity::Relaxed), FCanExecuteAction(), FIsActionChecked::CreateLambda(IsCurrentViewDensity, EViewDensity::Relaxed) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1090699"></a>

## SSequencer::FillViewDensityMenu::__anonb353776e3202

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2153 · function

```
SSequencer::FillViewDensityMenu::__anonb353776e3202(EViewDensity InViewDensity)
```

Лямбда AST · строки 2153–2172

```
2153 Захват лямбды — [this]
2154 Объявляет — TSharedPtr<FEditorViewModel> Editor = this->SequencerPtr.Pin()->GetViewModel();
2155 Вызывает Editor->SetViewDensity(InViewDensity)
2157 Если (USequencerSettings* Settings = this->GetSequencerSettings())
2159   Если (InViewDensity == EViewDensity::Compact)
2161     Вызывает Settings->SetViewDensity("Compact")
2163   Иначе
2163     Если (InViewDensity == EViewDensity::Relaxed)
2165       Вызывает Settings->SetViewDensity("Relaxed")
2167     Иначе
2169       Вызывает Settings->SetViewDensity("Variable")
```

<a id="sym-1090700"></a>

## SSequencer::FillViewDensityMenu::__anonb353776e3302

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2173 · function

```
SSequencer::FillViewDensityMenu::__anonb353776e3302(EViewDensity InViewDensity)
```

Лямбда AST · строки 2173–2176

```
2173 Захват лямбды — [this]
2174 Объявляет — TSharedPtr<FEditorViewModel> Editor = this->SequencerPtr.Pin()->GetViewModel();
2175 Возвращает Editor->GetViewDensity().Density == InViewDensity
```

<a id="sym-1090701"></a>

## SSequencer::FillColumnVisibilityMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2218 · function

```
void SSequencer::FillColumnVisibilityMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 2218–2275

```
2220 Объявляет — using namespace UE::Sequencer;
2222 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
2224 Перебор — for (FSequencerOutlinerColumnVisibility& ColumnVisibility : OutlinerColumnVisibilities)
2226   Если (EnumHasAnyFlags(ColumnVisibility.Column->GetLayout().Flags, EOutlinerColumnFlags::Hidden))
2228     Переходит к следующей итерации — continue;
2231   Объявляет — auto ToggleVisibility = [this, &ColumnVisibility] { ColumnVisibility.bIsColumnVisible = !ColumnVisibility.bIsColumnVisible; if(ColumnVisibility.bIsColumnVisible) { FName ColumnName = ColumnVisibility.Column->GetColumnName(); FSequencerOutlinerColumnVisibility* AutoDisable = nullptr; // Auto disable mutually exclusive columns if (ColumnName == FCommonOutlinerNames::Nav) { AutoDisable = Algo::FindBy(this->OutlinerColumnVisibilities, FCommonOutlinerNames::KeyFrame, [](const FSequencerOutlinerColumnVisibility& In) { return In.Column->GetColumnName(); }); } else if (ColumnName == FCommonOutlinerNames::KeyFrame) { AutoDisable = Algo::FindBy(this->OutlinerColumnVisibilities, FCommonOutlinerNames::Nav, [](const FSequencerOutlinerColumnVisibility& In) { return In.Column->GetColumnName(); }); } if (AutoDisable) { AutoDisable->bIsColumnVisible = false; } } this->UpdateOutlinerViewColumns(); };
2259   Вызывает InMenuBuilder.AddMenuEntry( ColumnVisibility.Column->GetColumnLabel(), LOCTEXT("SetColumnVisibilityTooltip", "Enable or disable this outliner column"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleVisibility), FCanExecuteAction(), FIsActionChecked::CreateLambda([&ColumnVisibility] { // Capture by ref here since the array itself cannot be re-allocated while this menu is open return ColumnVisibility.bIsColumnVisible; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1090702"></a>

## SSequencer::FillColumnVisibilityMenu::__anonb353776e3402

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2232 · function

```
SSequencer::FillColumnVisibilityMenu::__anonb353776e3402
```

Лямбда AST · строки 2232–2256

```
2231 Захват лямбды — [this, &ColumnVisibility]
2233 Записывает в ColumnVisibility.bIsColumnVisible значение !ColumnVisibility.bIsColumnVisible
2234 Если (ColumnVisibility.bIsColumnVisible)
2236   Объявляет — FName ColumnName = ColumnVisibility.Column->GetColumnName();
2237   Объявляет — FSequencerOutlinerColumnVisibility* AutoDisable = nullptr;
2240   Если (ColumnName == FCommonOutlinerNames::Nav)
2242     Записывает в AutoDisable значение Algo::FindBy(this->OutlinerColumnVisibilities, FCommonOutlinerNames::KeyFrame, [](const FSequencerOutlinerColumnVisibility& In) { return In.Column->GetColumnName(); })
2244   Иначе
2244     Если (ColumnName == FCommonOutlinerNames::KeyFrame)
2246       Записывает в AutoDisable значение Algo::FindBy(this->OutlinerColumnVisibilities, FCommonOutlinerNames::Nav, [](const FSequencerOutlinerColumnVisibility& In) { return In.Column->GetColumnName(); })
2249   Если (AutoDisable)
2251     Записывает в AutoDisable->bIsColumnVisible значение false
2255 Вызывает this->UpdateOutlinerViewColumns()
```

<a id="sym-1090703"></a>

## SSequencer::FillColumnVisibilityMenu::__anonb353776e3402::__anonb353776e3502

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2242 · function

```
SSequencer::FillColumnVisibilityMenu::__anonb353776e3402::__anonb353776e3502(const FSequencerOutlinerColumnVisibility& In)
```

Лямбда AST · строки 2242–2242

```
2242 Захват лямбды — []
2242 Возвращает In.Column->GetColumnName()
```

<a id="sym-1090704"></a>

## SSequencer::FillColumnVisibilityMenu::__anonb353776e3402::__anonb353776e3602

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2246 · function

```
SSequencer::FillColumnVisibilityMenu::__anonb353776e3402::__anonb353776e3602(const FSequencerOutlinerColumnVisibility& In)
```

Лямбда AST · строки 2246–2246

```
2246 Захват лямбды — []
2246 Возвращает In.Column->GetColumnName()
```

<a id="sym-1090705"></a>

## SSequencer::FillColumnVisibilityMenu::__anonb353776e3702

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2266 · function

```
SSequencer::FillColumnVisibilityMenu::__anonb353776e3702
```

Лямбда AST · строки 2266–2269

```
2266 Захват лямбды — [&ColumnVisibility]
2268 Возвращает ColumnVisibility.bIsColumnVisible
```

<a id="sym-1090706"></a>

## SSequencer::FillPlayheadScrubbingLimitMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2277 · function

```
void SSequencer::FillPlayheadScrubbingLimitMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 2277–2282

```
2279 Вызывает InMenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetPlayheadScrubbingLimitNone)
2280 Вызывает InMenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetPlayheadScrubbingLimitPlaybackRange)
2281 Вызывает InMenuBuilder.AddMenuEntry(FSequencerCommands::Get().SetPlayheadScrubbingLimitSelectionRange)
```

<a id="sym-1090707"></a>

## SSequencer::FillTimeDisplayFormatMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2284 · function

```
void SSequencer::FillTimeDisplayFormatMenu(UToolMenu * InMenu)
```

AST · строки 2284–2342

```
2286 Объявляет — USequencerToolMenuContext* ContextObject = InMenu->FindContext<USequencerToolMenuContext>();
2287 Если (!ContextObject)
2289   Завершает вызов без значения
2292 Объявляет — TWeakPtr<FSequencer> WeakSequencer = StaticCastWeakPtr<FSequencer>(ContextObject->WeakSequencer);
2293 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
2294 Если (!Sequencer)
2296   Завершает вызов без значения
2299 Объявляет — bool bShouldDisplayDropFormat = FTimecode::UseDropFormatTimecode(Sequencer->GetFocusedDisplayRate());
2301 Объявляет — const UEnum* FrameNumberDisplayEnum = StaticEnum<EFrameNumberDisplayFormats>();
2302 Вызывает check(FrameNumberDisplayEnum)
2304 Если (USequencerSettings* Settings = Sequencer->GetSequencerSettings())
2306   Цикл — for (int32 Index = 0; Index < FrameNumberDisplayEnum->NumEnums() - 1; Index++)
2308     Если (!FrameNumberDisplayEnum->HasMetaData(TEXT("Hidden"), Index))
2310       Объявляет — EFrameNumberDisplayFormats Value = (EFrameNumberDisplayFormats)FrameNumberDisplayEnum->GetValueByIndex(Index);
2313       Если (Value == EFrameNumberDisplayFormats::NonDropFrameTimecode && bShouldDisplayDropFormat)
2315         Переходит к следующей итерации — continue;
2319       Если (Value == EFrameNumberDisplayFormats::DropFrameTimecode && !bShouldDisplayDropFormat)
2321         Переходит к следующей итерации — continue;
2324       Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FrameNumberDisplayEnum->GetNameByIndex(Index), FrameNumberDisplayEnum->GetDisplayNameTextByIndex(Index), FrameNumberDisplayEnum->GetToolTipTextByIndex(Index), FSlateIcon(), FToolUIActionChoice( FUIAction( FExecuteAction::CreateUObject(Settings, &USequencerSettings::SetTimeDisplayFormat, Value), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings, Value] { return Settings->GetTimeDisplayFormat() == Value; }) ) ), EUserInterfaceActionType::RadioButton );
2338       Вызывает InMenu->AddMenuEntry(NAME_None, Entry)
```

<a id="sym-1090708"></a>

## SSequencer::FillTimeDisplayFormatMenu::__anonb353776e3802

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2333 · function

```
SSequencer::FillTimeDisplayFormatMenu::__anonb353776e3802
```

Лямбда AST · строки 2333–2333

```
2333 Захват лямбды — [Settings, Value]
2333 Возвращает Settings->GetTimeDisplayFormat() == Value
```

<a id="sym-1090709"></a>

## SSequencer::MakePlaybackMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2344 · function

```
TSharedRef<SWidget> SSequencer::MakePlaybackMenu()
```

AST · строки 2344–2546

```
2346 Объявляет — FMenuBuilder MenuBuilder( true, SequencerPtr.Pin()->GetCommandBindings() );
2349 Вызывает MenuBuilder.BeginSection("PlaybackThisSequence", LOCTEXT("PlaybackThisSequenceHeader", "Playback - This Sequence"))
2352 Объявляет — auto OnStartChanged = [this](double NewValue){ FFrameNumber ValueAsFrame = FFrameTime::FromDecimal(NewValue).GetFrame(); FFrameNumber PlayStart = ValueAsFrame; FFrameNumber PlayEnd = UE::MovieScene::DiscreteExclusiveUpper(SequencerPtr.Pin()->GetPlaybackRange()); if (PlayStart >= PlayEnd) { FFrameNumber Duration = PlayEnd - UE::MovieScene::DiscreteInclusiveLower(SequencerPtr.Pin()->GetPlaybackRange()); PlayEnd = PlayStart + Duration; } SequencerPtr.Pin()->SetPlaybackRange(TRange<FFrameNumber>(PlayStart, PlayEnd)); TRange<double> PlayRangeSeconds = SequencerPtr.Pin()->GetPlaybackRange() / SequencerPtr.Pin()->GetFocusedTickResolution(); const double AdditionalRange = (PlayRangeSeconds.GetUpperBoundValue() - PlayRangeSeconds.GetLowerBoundValue()) * 0.1; TRange<double> NewClampRange = SequencerPtr.Pin()->GetClampRange(); NewClampRange.SetLowerBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() - AdditionalRange); if (SequencerPtr.Pin()->GetClampRange().GetLowerBoundValue() > NewClampRange.GetLowerBoundValue()) { SequencerPtr.Pin()->SetClampRange(NewClampRange); } TRange<double> NewViewRange = SequencerPtr.Pin()->GetViewRange(); NewViewRange.SetLowerBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() - AdditionalRange); if (SequencerPtr.Pin()->GetViewRange().GetLowerBoundValue() > NewViewRange.GetLowerBoundValue()) { SequencerPtr.Pin()->SetViewRange(NewViewRange); } };
2383 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<double>) .TypeInterface(SequencerPtr.Pin().Get(), &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Position) .IsEnabled_Lambda([this]() { return !SequencerPtr.Pin()->IsPlaybackRangeLocked(); }) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](double Value, ETextCommit::Type){ OnStartChanged(Value); }) .OnValueChanged_Lambda([=](double Value) { OnStartChanged(Value); }) .OnBeginSliderMovement(OnPlaybackRangeBeginDrag) .OnEndSliderMovement_Lambda([=, this](double Value){ OnStartChanged(Value); OnPlaybackRangeEndDrag.ExecuteIfBound(); }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Value_Lambda([this]() -> double { return SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue().Value; }) .Delta(this, &SSequencer::GetSpinboxDelta) .LinearDeltaSensitivity(25) ], LOCTEXT("PlaybackStartLabel", "Start"))
2413 Объявляет — auto OnEndChanged = [this](double NewValue) { FFrameNumber ValueAsFrame = FFrameTime::FromDecimal(NewValue).GetFrame(); FFrameNumber PlayStart = UE::MovieScene::DiscreteInclusiveLower(SequencerPtr.Pin()->GetPlaybackRange()); FFrameNumber PlayEnd = ValueAsFrame; if (PlayEnd <= PlayStart) { FFrameNumber Duration = UE::MovieScene::DiscreteExclusiveUpper(SequencerPtr.Pin()->GetPlaybackRange()) - PlayStart; PlayStart = PlayEnd - Duration; } SequencerPtr.Pin()->SetPlaybackRange(TRange<FFrameNumber>(PlayStart, PlayEnd)); TRange<double> PlayRangeSeconds = SequencerPtr.Pin()->GetPlaybackRange() / SequencerPtr.Pin()->GetFocusedTickResolution(); const double AdditionalRange = (PlayRangeSeconds.GetUpperBoundValue() - PlayRangeSeconds.GetLowerBoundValue()) * 0.1; TRange<double> NewClampRange = SequencerPtr.Pin()->GetClampRange(); NewClampRange.SetUpperBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() + AdditionalRange); if (SequencerPtr.Pin()->GetClampRange().GetUpperBoundValue() < NewClampRange.GetUpperBoundValue()) { SequencerPtr.Pin()->SetClampRange(NewClampRange); } TRange<double> NewViewRange = SequencerPtr.Pin()->GetViewRange(); NewViewRange.SetUpperBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() + AdditionalRange); if (SequencerPtr.Pin()->GetViewRange().GetUpperBoundValue() < NewViewRange.GetUpperBoundValue()) { SequencerPtr.Pin()->SetViewRange(NewViewRange); } };
2444 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<double>) .TypeInterface(SequencerPtr.Pin().Get(), &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Position) .IsEnabled_Lambda([this]() { return !SequencerPtr.Pin()->IsPlaybackRangeLocked(); }) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](double Value, ETextCommit::Type){ OnEndChanged(Value); }) .OnValueChanged_Lambda([=](double Value) { OnEndChanged(Value); }) .OnBeginSliderMovement(OnPlaybackRangeBeginDrag) .OnEndSliderMovement_Lambda([=, this](double Value){ OnEndChanged(Value); OnPlaybackRangeEndDrag.ExecuteIfBound(); }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Value_Lambda([this]() -> double { return SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue().Value; }) .Delta(this, &SSequencer::GetSpinboxDelta) .LinearDeltaSensitivity(25) ], LOCTEXT("PlaybackStartEnd", "End"))
2474 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("PlaybackSpeedHeader", "Playback Speed"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SSequencer::FillPlaybackSpeedMenu))
2476 Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().TogglePlaybackRangeLocked )
2478 Если (SequencerPtr.Pin()->IsLevelEditorSequencer())
2480   Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleCleanPlaybackMode )
2481   Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleRerunConstructionScripts )
2484 Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleAsyncEvaluation )
2485 Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleDynamicWeighting )
2486 Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleLoopCuts )
2488 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("PlayheadScrubbingLimit", "Playhead Scrubbing Limit"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SSequencer::FillPlayheadScrubbingLimitMenu))
2490 Вызывает MenuBuilder.EndSection()
2492 Вызывает MenuBuilder.BeginSection( "PlaybackAllSequences", LOCTEXT( "PlaybackRangeAllSequencesHeader", "Playback Range - All Sequences" ) )
2494 Если (SequencerPtr.Pin()->IsLevelEditorSequencer())
2496   Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleEvaluateSubSequencesInIsolation )
2497   Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().ToggleResetPlayheadWhenNavigating )
2500 Если (!SequencerPtr.Pin()->IsLevelEditorSequencer())
2502   Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().ToggleKeepPlaybackRangeInSectionBounds)
2505 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().ToggleLinkCurveEditorTimeRange)
2507 Вызывает MenuBuilder.EndSection()
2510 Объявляет — auto OnJumpFrameIncrementChanged = [this](double NewValue) { FFrameRate TickResolution = SequencerPtr.Pin()->GetFocusedTickResolution(); FFrameRate DisplayRate = SequencerPtr.Pin()->GetFocusedDisplayRate(); FFrameNumber JumpFrameIncrement = FFrameRate::TransformTime(FFrameTime::FromDecimal(NewValue), TickResolution, DisplayRate).CeilToFrame(); SequencerPtr.Pin()->GetSequencerSettings()->SetJumpFrameIncrement(JumpFrameIncrement); };
2517 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<double>) .TypeInterface(SequencerPtr.Pin().Get(), &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Duration) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](double Value, ETextCommit::Type){ OnJumpFrameIncrementChanged(Value); }) .OnValueChanged_Lambda([=](double Value) { OnJumpFrameIncrementChanged(Value); }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Value_Lambda([this]() -> double { FFrameNumber JumpFrameIncrement = SequencerPtr.Pin()->GetSequencerSettings()->GetJumpFrameIncrement(); FFrameRate TickResolution = SequencerPtr.Pin()->GetFocusedTickResolution(); FFrameRate DisplayRate = SequencerPtr.Pin()->GetFocusedDisplayRate(); int32 ConvertedValue = FFrameRate::TransformTime(JumpFrameIncrement, DisplayRate, TickResolution).CeilToFrame().Value; return ConvertedValue; }) .Delta(this, &SSequencer::GetSpinboxDelta) .LinearDeltaSensitivity(25) ], LOCTEXT("JumpFrameIncrement", "Jump Frame Increment"))
2545 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090710"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3902

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2352 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3902(double NewValue)
```

Лямбда AST · строки 2352–2381

```
2352 Захват лямбды — [this]
2354 Объявляет — FFrameNumber ValueAsFrame = FFrameTime::FromDecimal(NewValue).GetFrame();
2355 Объявляет — FFrameNumber PlayStart = ValueAsFrame;
2356 Объявляет — FFrameNumber PlayEnd = UE::MovieScene::DiscreteExclusiveUpper(SequencerPtr.Pin()->GetPlaybackRange());
2357 Если (PlayStart >= PlayEnd)
2359   Объявляет — FFrameNumber Duration = PlayEnd - UE::MovieScene::DiscreteInclusiveLower(SequencerPtr.Pin()->GetPlaybackRange());
2360   Записывает в PlayEnd значение PlayStart + Duration
2363 Вызывает SequencerPtr.Pin()->SetPlaybackRange(TRange<FFrameNumber>(PlayStart, PlayEnd))
2365 Объявляет — TRange<double> PlayRangeSeconds = SequencerPtr.Pin()->GetPlaybackRange() / SequencerPtr.Pin()->GetFocusedTickResolution();
2366 Объявляет — const double AdditionalRange = (PlayRangeSeconds.GetUpperBoundValue() - PlayRangeSeconds.GetLowerBoundValue()) * 0.1;
2368 Объявляет — TRange<double> NewClampRange = SequencerPtr.Pin()->GetClampRange();
2369 Вызывает NewClampRange.SetLowerBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() - AdditionalRange)
2370 Если (SequencerPtr.Pin()->GetClampRange().GetLowerBoundValue() > NewClampRange.GetLowerBoundValue())
2372   Вызывает SequencerPtr.Pin()->SetClampRange(NewClampRange)
2375 Объявляет — TRange<double> NewViewRange = SequencerPtr.Pin()->GetViewRange();
2376 Вызывает NewViewRange.SetLowerBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() - AdditionalRange)
2377 Если (SequencerPtr.Pin()->GetViewRange().GetLowerBoundValue() > NewViewRange.GetLowerBoundValue())
2379   Вызывает SequencerPtr.Pin()->SetViewRange(NewViewRange)
```

<a id="sym-1090711"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3a02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2394 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3a02()
```

Лямбда AST · строки 2394–2396

```
2394 Захват лямбды — [this]
2395 Возвращает !SequencerPtr.Pin()->IsPlaybackRangeLocked()
```

<a id="sym-1090712"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3b02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2398 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3b02(double Value, ETextCommit::Type)
```

Лямбда AST · строки 2398–2398

```
2398 Захват лямбды — [=]
2398 Вызывает OnStartChanged(Value)
```

<a id="sym-1090713"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3c02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2399 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3c02(double Value)
```

Лямбда AST · строки 2399–2399

```
2399 Захват лямбды — [=]
2399 Вызывает OnStartChanged(Value)
```

<a id="sym-1090714"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3d02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2401 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3d02(double Value)
```

Лямбда AST · строки 2401–2401

```
2401 Захват лямбды — [=, this]
2401 Вызывает OnStartChanged(Value)
2401 Вызывает OnPlaybackRangeEndDrag.ExecuteIfBound()
```

<a id="sym-1090715"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3e02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2404 · function

```
double SSequencer::MakePlaybackMenu::__anonb353776e3e02()
```

Лямбда AST · строки 2404–2406

```
2404 Захват лямбды — [this]
2405 Возвращает SequencerPtr.Pin()->GetPlaybackRange().GetLowerBoundValue().Value
```

<a id="sym-1090716"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e3f02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2413 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e3f02(double NewValue)
```

Лямбда AST · строки 2413–2442

```
2413 Захват лямбды — [this]
2415 Объявляет — FFrameNumber ValueAsFrame = FFrameTime::FromDecimal(NewValue).GetFrame();
2416 Объявляет — FFrameNumber PlayStart = UE::MovieScene::DiscreteInclusiveLower(SequencerPtr.Pin()->GetPlaybackRange());
2417 Объявляет — FFrameNumber PlayEnd = ValueAsFrame;
2418 Если (PlayEnd <= PlayStart)
2420   Объявляет — FFrameNumber Duration = UE::MovieScene::DiscreteExclusiveUpper(SequencerPtr.Pin()->GetPlaybackRange()) - PlayStart;
2421   Записывает в PlayStart значение PlayEnd - Duration
2424 Вызывает SequencerPtr.Pin()->SetPlaybackRange(TRange<FFrameNumber>(PlayStart, PlayEnd))
2426 Объявляет — TRange<double> PlayRangeSeconds = SequencerPtr.Pin()->GetPlaybackRange() / SequencerPtr.Pin()->GetFocusedTickResolution();
2427 Объявляет — const double AdditionalRange = (PlayRangeSeconds.GetUpperBoundValue() - PlayRangeSeconds.GetLowerBoundValue()) * 0.1;
2429 Объявляет — TRange<double> NewClampRange = SequencerPtr.Pin()->GetClampRange();
2430 Вызывает NewClampRange.SetUpperBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() + AdditionalRange)
2431 Если (SequencerPtr.Pin()->GetClampRange().GetUpperBoundValue() < NewClampRange.GetUpperBoundValue())
2433   Вызывает SequencerPtr.Pin()->SetClampRange(NewClampRange)
2436 Объявляет — TRange<double> NewViewRange = SequencerPtr.Pin()->GetViewRange();
2437 Вызывает NewViewRange.SetUpperBoundValue(SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue() / SequencerPtr.Pin()->GetFocusedTickResolution() + AdditionalRange)
2438 Если (SequencerPtr.Pin()->GetViewRange().GetUpperBoundValue() < NewViewRange.GetUpperBoundValue())
2440   Вызывает SequencerPtr.Pin()->SetViewRange(NewViewRange)
```

<a id="sym-1090717"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4002

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2455 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4002()
```

Лямбда AST · строки 2455–2457

```
2455 Захват лямбды — [this]
2456 Возвращает !SequencerPtr.Pin()->IsPlaybackRangeLocked()
```

<a id="sym-1090718"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4102

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2459 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4102(double Value, ETextCommit::Type)
```

Лямбда AST · строки 2459–2459

```
2459 Захват лямбды — [=]
2459 Вызывает OnEndChanged(Value)
```

<a id="sym-1090719"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4202

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2460 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4202(double Value)
```

Лямбда AST · строки 2460–2460

```
2460 Захват лямбды — [=]
2460 Вызывает OnEndChanged(Value)
```

<a id="sym-1090720"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4302

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2462 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4302(double Value)
```

Лямбда AST · строки 2462–2462

```
2462 Захват лямбды — [=, this]
2462 Вызывает OnEndChanged(Value)
2462 Вызывает OnPlaybackRangeEndDrag.ExecuteIfBound()
```

<a id="sym-1090721"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4402

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2465 · function

```
double SSequencer::MakePlaybackMenu::__anonb353776e4402()
```

Лямбда AST · строки 2465–2467

```
2465 Захват лямбды — [this]
2466 Возвращает SequencerPtr.Pin()->GetPlaybackRange().GetUpperBoundValue().Value
```

<a id="sym-1090722"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4502

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2510 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4502(double NewValue)
```

Лямбда AST · строки 2510–2515

```
2510 Захват лямбды — [this]
2511 Объявляет — FFrameRate TickResolution = SequencerPtr.Pin()->GetFocusedTickResolution();
2512 Объявляет — FFrameRate DisplayRate = SequencerPtr.Pin()->GetFocusedDisplayRate();
2513 Объявляет — FFrameNumber JumpFrameIncrement = FFrameRate::TransformTime(FFrameTime::FromDecimal(NewValue), TickResolution, DisplayRate).CeilToFrame();
2514 Вызывает SequencerPtr.Pin()->GetSequencerSettings()->SetJumpFrameIncrement(JumpFrameIncrement)
```

<a id="sym-1090723"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4602

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2529 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4602(double Value, ETextCommit::Type)
```

Лямбда AST · строки 2529–2529

```
2529 Захват лямбды — [=]
2529 Вызывает OnJumpFrameIncrementChanged(Value)
```

<a id="sym-1090724"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4702

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2530 · function

```
SSequencer::MakePlaybackMenu::__anonb353776e4702(double Value)
```

Лямбда AST · строки 2530–2530

```
2530 Захват лямбды — [=]
2530 Вызывает OnJumpFrameIncrementChanged(Value)
```

<a id="sym-1090725"></a>

## SSequencer::MakePlaybackMenu::__anonb353776e4802

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2533 · function

```
double SSequencer::MakePlaybackMenu::__anonb353776e4802()
```

Лямбда AST · строки 2533–2539

```
2533 Захват лямбды — [this]
2534 Объявляет — FFrameNumber JumpFrameIncrement = SequencerPtr.Pin()->GetSequencerSettings()->GetJumpFrameIncrement();
2535 Объявляет — FFrameRate TickResolution = SequencerPtr.Pin()->GetFocusedTickResolution();
2536 Объявляет — FFrameRate DisplayRate = SequencerPtr.Pin()->GetFocusedDisplayRate();
2537 Объявляет — int32 ConvertedValue = FFrameRate::TransformTime(JumpFrameIncrement, DisplayRate, TickResolution).CeilToFrame().Value;
2538 Возвращает ConvertedValue
```

<a id="sym-1090726"></a>

## SSequencer::MakeRenderMovieMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2548 · function

```
TSharedRef<SWidget> SSequencer::MakeRenderMovieMenu()
```

AST · строки 2548–2594

```
2550 Объявляет — FMenuBuilder MenuBuilder( false, SequencerPtr.Pin()->GetCommandBindings() );
2552 Вызывает MenuBuilder.BeginSection( "RenderMovie", LOCTEXT( "RenderMovieMenuHeader", "Render Movie" ) )
2554 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
2555 Объявляет — TArray<FString> MovieRendererNames = SequencerModule.GetMovieRendererNames();
2557 Перебор — for (FString MovieRendererName : MovieRendererNames)
2559   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(MovieRendererName), FText::FromString(MovieRendererName), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MovieRendererName] { SequencerPtr.Pin()->GetSequencerSettings()->SetMovieRendererName(MovieRendererName); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MovieRendererName] { return MovieRendererName == SequencerPtr.Pin()->GetMovieRendererName(); })), NAME_None, EUserInterfaceActionType::RadioButton )
2575 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenderMovieLegacy", "Movie Scene Capture (Legacy)"), LOCTEXT("RenderMovieTooltip", "Movie Scene Capture (Legacy)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SequencerPtr.Pin()->GetSequencerSettings()->SetMovieRendererName(TEXT("MovieSceneCapture")); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return SequencerPtr.Pin()->GetMovieRendererName() == TEXT("MovieSceneCapture"); })), NAME_None, EUserInterfaceActionType::RadioButton )
2591 Вызывает MenuBuilder.EndSection()
2593 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1090727"></a>

## SSequencer::MakeRenderMovieMenu::__anonb353776e4902

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2564 · function

```
SSequencer::MakeRenderMovieMenu::__anonb353776e4902
```

Лямбда AST · строки 2564–2564

```
2564 Захват лямбды — [this, MovieRendererName]
2564 Вызывает SequencerPtr.Pin()->GetSequencerSettings()->SetMovieRendererName(MovieRendererName)
```

<a id="sym-1090728"></a>

## SSequencer::MakeRenderMovieMenu::__anonb353776e4a02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2567 · function

```
SSequencer::MakeRenderMovieMenu::__anonb353776e4a02
```

Лямбда AST · строки 2567–2569

```
2566 Захват лямбды — [this, MovieRendererName]
2568 Возвращает MovieRendererName == SequencerPtr.Pin()->GetMovieRendererName()
```

<a id="sym-1090729"></a>

## SSequencer::MakeRenderMovieMenu::__anonb353776e4b02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2580 · function

```
SSequencer::MakeRenderMovieMenu::__anonb353776e4b02
```

Лямбда AST · строки 2580–2580

```
2580 Захват лямбды — [this]
2580 Вызывает SequencerPtr.Pin()->GetSequencerSettings()->SetMovieRendererName(TEXT("MovieSceneCapture"))
```

<a id="sym-1090730"></a>

## SSequencer::MakeRenderMovieMenu::__anonb353776e4c02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2583 · function

```
SSequencer::MakeRenderMovieMenu::__anonb353776e4c02
```

Лямбда AST · строки 2583–2585

```
2582 Захват лямбды — [this]
2584 Возвращает SequencerPtr.Pin()->GetMovieRendererName() == TEXT("MovieSceneCapture")
```

<a id="sym-1090731"></a>

## SSequencer::MakeSnapMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2596 · function

```
TSharedRef<SWidget> SSequencer::MakeSnapMenu()
```

AST · строки 2596–2629

```
2598 Объявляет — static const FName MenuName("Sequencer.SnapOptions");
2599 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
2601   Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
2602   Записывает в Toolbar->bSearchable значение false
2604   Объявляет — FToolMenuSection& Section = Toolbar->AddSection( "KeyAndSectionsSnapping", LOCTEXT( "SnappingMenuKeyAndSectionsHeader", "Key and Sections Snapping" ) );
2605   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapKeyTimesToElements )
2606   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapSectionTimesToElements)
2610   Объявляет — FToolMenuSection& Section = Toolbar->AddSection( "PlayHeadSnapping", LOCTEXT( "SnappingMenuPlayHeadHeader", "Play Head Snapping" ) );
2611   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapPlayTimeToKeys )
2612   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapPlayTimeToSections )
2613   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapPlayTimeToMarkers )
2614   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapPlayTimeToPressedKey )
2615   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapPlayTimeToDraggedKey )
2619   Объявляет — FToolMenuSection& Section = Toolbar->AddSection( "CurveSnapping", LOCTEXT( "SnappingMenuCurveHeader", "Curve Snapping" ) );
2620   Вызывает Section.AddMenuEntry( FSequencerCommands::Get().ToggleSnapCurveValueToInterval )
2624 Объявляет — USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>();
2625 Записывает в ContextObject->WeakSequencer значение SequencerPtr
2626 Объявляет — FToolMenuContext Context(SequencerPtr.Pin()->GetCommandBindings(), nullptr, ContextObject);
2628 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Context)
```

<a id="sym-1090732"></a>

## SSequencer::MakeTimeRange

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2631 · function

```
TSharedRef<SWidget> SSequencer::MakeTimeRange(const TSharedRef<SWidget> & InnerContent,bool bShowWorkingRange,bool bShowViewRange,bool bShowPlaybackRange)
```

AST · строки 2631–2657

```
2633 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>( "SequencerWidgets" );
2635 Объявляет — EShowRange ShowRange = EShowRange::None;
2636 Если (bShowWorkingRange)
2638   Обновляет ShowRange операцией |= с EShowRange::WorkingRange
2640 Если (bShowViewRange)
2642   Обновляет ShowRange операцией |= с EShowRange::ViewRange
2644 Если (bShowPlaybackRange)
2646   Обновляет ShowRange операцией |= с EShowRange::PlaybackRange
2649 Объявляет — FTimeRangeArgs Args( ShowRange, TimeSliderController.ToSharedRef(), EVisibility::Visible, MakeAttributeSP(SequencerPtr.Pin().Get(), &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Position), GetSequencerSettings()->GetPlaybackRangeStartColor(), GetSequencerSettings()->GetPlaybackRangeEndColor());
2656 Возвращает SequencerWidgets.CreateTimeRange(Args, InnerContent)
```

<a id="sym-1090733"></a>

## SSequencer::GetTopTimeSliderWidget

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2659 · function

```
TSharedPtr<ITimeSlider> SSequencer::GetTopTimeSliderWidget() const
```

AST · строки 2659–2662

```
2661 Возвращает TopTimeSlider
```

<a id="sym-1090734"></a>

## SSequencer::~SSequencer

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2664 · function

```
SSequencer::~SSequencer()
```

AST · строки 2664–2704

```
2666 Объявляет — using namespace UE::Sequencer;
2668 Если (SimpleViewTimeline.IsValid())
2670   Вызывает SimpleViewTimeline->Shutdown()
2671   Вызывает SimpleViewTimeline.Reset()
2674 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
2676 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
2677 Если (Sequencer && Sequencer->GetToolkitHost() && Sequencer->GetToolkitHost()->GetTabManager())
2679   Если (Sequencer->GetHostCapabilities().bSupportsCurveEditor)
2681     Объявляет — TSharedPtr<FEditorViewModel> RootModel = Sequencer->GetViewModel();
2682     Объявляет — FCurveEditorExtension* CurveEditorExtension = RootModel->CastDynamicChecked<FCurveEditorExtension>();
2683     Вызывает CurveEditorExtension->CloseCurveEditor()
2687 Если (TSharedPtr<SWindow> Window = WeakExposedBindingsWindow.Pin())
2689   Вызывает Window->DestroyWindowImmediately()
2692 Если (TSharedPtr<SWindow> Window = WeakNodeGroupWindow.Pin())
2694   Вызывает Window->DestroyWindowImmediately()
2695   Вызывает NodeGroupManager.Reset()
2699 Вызывает FilterBarSplitterContainer->SetContent(SNullWidget::NullWidget)
2701 Вызывает CloseSelectionDetailsTab()
2703 Вызывает UnregisterSelectionDetailsTab()
```

<a id="sym-1090735"></a>

## SSequencer::RegisterActiveTimerForPlayback

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2706 · function

```
void SSequencer::RegisterActiveTimerForPlayback()
```

AST · строки 2706–2713

```
2708 Если (!bIsActiveTimerRegistered)
2710   Записывает в bIsActiveTimerRegistered значение true
2711   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSequencer::EnsureSlateTickDuringPlayback))
```

<a id="sym-1090736"></a>

## SSequencer::EnsureSlateTickDuringPlayback

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2716 · function

```
EActiveTimerReturnType SSequencer::EnsureSlateTickDuringPlayback(double InCurrentTime,float InDeltaTime)
```

AST · строки 2716–2729

```
2718 Если (SequencerPtr.IsValid())
2720   Объявляет — auto PlaybackStatus = SequencerPtr.Pin()->GetPlaybackStatus();
2721   Если (PlaybackStatus == EMovieScenePlayerStatus::Playing || PlaybackStatus == EMovieScenePlayerStatus::Scrubbing)
2723     Возвращает EActiveTimerReturnType::Continue
2727 Записывает в bIsActiveTimerRegistered значение false
2728 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1090737"></a>

## SSequencer::UpdateLayoutTree

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2731 · function

```
void SSequencer::UpdateLayoutTree()
```

AST · строки 2731–2942

```
2733 Объявляет — using namespace UE::Sequencer;
2735 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
2736 Если ( Sequencer.IsValid() )
2739   Вызывает Sequencer->GetNodeTree()->Update()
2746   Вызывает TreeView->Refresh()
2748   Если (!NodePathToRename.IsEmpty())
2750     Объявляет — TArray<TSharedPtr<FViewModel>> AllNodes;
2751     Вызывает Sequencer->GetNodeTree()->GetAllNodes(AllNodes)
2752     Перебор — for (TSharedPtr<FViewModel> Node : AllNodes)
2754       Объявляет — const FString CurNodePath = IOutlinerExtension::GetPathName(Node);
2755       Если (CurNodePath == NodePathToRename)
2757         Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([Node] { if (IRenameableExtension* Rename = Node->CastThis<IRenameableExtension>()) { Rename->OnRenameRequested().Broadcast(); } })
2764         Выходит из ближайшего цикла или switch — break;
2767     Вызывает NodePathToRename.Empty()
2771   Если (!NewNodePathsToIsolate.IsEmpty())
2773     Перебор — for (const TViewModelPtr<IOutlinerExtension>& OutlinerItem : Sequencer->GetNodeTree()->GetRootNode()->GetDescendantsOfType<IOutlinerExtension>())
2775       Объявляет — const FString ItemPath = IOutlinerExtension::GetPathName(OutlinerItem);
2776       Если (NewNodePathsToIsolate.Contains(ItemPath))
2778         Вызывает Sequencer->GetFilterBar()->IsolateTracks({ OutlinerItem }, true)
2779         Вызывает NewNodePathsToIsolate.Remove(ItemPath)
2782     Вызывает NewNodePathsToIsolate.Empty()
2786   Если (Sequencer->GetFocusedMovieSceneSequence())
2788     Объявляет — TSharedPtr<FSharedViewModelData> SharedData = Sequencer->GetViewModel()->GetRootModel()->GetSharedData();
2789     Объявляет — FOutlinerCacheExtension* OutlinerCache = SharedData->CastThis<FOutlinerCacheExtension>();
2790     Объявляет — FDeactiveStateCacheExtension* DeactiveState = SharedData->CastThis<FDeactiveStateCacheExtension>();
2791     Объявляет — FMuteStateCacheExtension* MuteState = SharedData->CastThis<FMuteStateCacheExtension>();
2792     Объявляет — FSoloStateCacheExtension* SoloState = SharedData->CastThis<FSoloStateCacheExtension>();
2794     Вызывает check(OutlinerCache && DeactiveState && MuteState && SoloState)
2798     Вызывает OutlinerCache->UpdateCachedFlags()
2800     Объявляет — const bool bAnySoloNodes = EnumHasAnyFlags(SoloState->GetRootFlags(), ECachedSoloState::Soloed | ECachedSoloState::PartiallySoloedChildren);
2802     Объявляет — bool bAnyChanged = false;
2804     Перебор — for (TViewModelPtr<ITrackExtension> TrackNode : Sequencer->GetNodeTree()->GetRootNode()->GetDescendantsOfType<ITrackExtension>())
2811       Если (TrackNode.AsModel()->IsA<ITrackRowExtension>())
2813         Переходит к следующей итерации — continue;
2816       Объявляет — UMovieSceneTrack* const Track = TrackNode->GetTrack();
2817       Если (!IsValid(Track))
2819         Переходит к следующей итерации — continue;
2822       Объявляет — const ECachedMuteState MuteFlags = MuteState->GetCachedFlags(TrackNode);
2823       Объявляет — const ECachedSoloState SoloFlags = SoloState->GetCachedFlags(TrackNode);
2825       Объявляет — const bool bIsMuted = EnumHasAnyFlags(MuteFlags, ECachedMuteState::Muted | ECachedMuteState::ImplicitlyMutedByParent);
2826       Объявляет — const bool bIsSoloed = EnumHasAnyFlags(SoloFlags, ECachedSoloState::Soloed | ECachedSoloState::ImplicitlySoloedByParent);
2828       Объявляет — const bool bLocalEvalDisabled = bIsSoloed ? false : (bIsMuted || (bAnySoloNodes && !bIsSoloed));
2830       Объявляет — const bool bCurrentLocalEvalDisabled = Track->IsLocalEvalDisabled();
2832       Если (bLocalEvalDisabled != bCurrentLocalEvalDisabled)
2834         Вызывает Track->MarkAsChanged()
2835         Вызывает Track->SetLocalEvalDisabled(bLocalEvalDisabled)
2837         Записывает в bAnyChanged значение true
2841     Перебор — for (TViewModelPtr<ITrackRowExtension> TrackRowNode : Sequencer->GetNodeTree()->GetRootNode()->GetDescendantsOfType<ITrackRowExtension>())
2843       Объявляет — UMovieSceneTrack* const Track = TrackRowNode->GetParentTrack();
2844       Если (!IsValid(Track))
2846         Переходит к следующей итерации — continue;
2849       Объявляет — const ECachedMuteState MuteFlags = MuteState->GetCachedFlags(TrackRowNode);
2850       Объявляет — const ECachedSoloState SoloFlags = SoloState->GetCachedFlags(TrackRowNode);
2852       Объявляет — const bool bIsMuted = EnumHasAnyFlags(MuteFlags, ECachedMuteState::Muted | ECachedMuteState::ImplicitlyMutedByParent);
2853       Объявляет — const bool bIsSoloed = EnumHasAnyFlags(SoloFlags, ECachedSoloState::Soloed | ECachedSoloState::ImplicitlySoloedByParent);
2855       Объявляет — const bool bLocalEvalDisabled = bIsSoloed ? false : (bIsMuted || (bAnySoloNodes && !bIsSoloed));
2857       Объявляет — const int32 TrackRowIndex = TrackRowNode->GetRowIndex();
2858       Объявляет — const bool bCurrentLocalRowEvalDisabled = Track->IsLocalRowEvalDisabled(TrackRowIndex);
2860       Если (bLocalEvalDisabled != bCurrentLocalRowEvalDisabled || (bIsSoloed && (bIsSoloed != bLocalEvalDisabled)))
2863         Вызывает Track->MarkAsChanged()
2864         Если (!bLocalEvalDisabled)
2866           Вызывает Track->SetLocalEvalDisabled(false)
2868         Вызывает Track->SetLocalRowEvalDisabled(bLocalEvalDisabled, TrackRowIndex)
2870         Записывает в bAnyChanged значение true
2878       Объявляет — TViewModelPtr<ITrackExtension> TrackExtension = TrackRowNode.ImplicitCast();
2879       Если (TrackExtension)
2881         Объявляет — UMovieSceneTrack* NestedTrack = TrackExtension->GetTrack();
2882         Если (IsValid(NestedTrack) && NestedTrack != Track)
2884           Если (bLocalEvalDisabled != NestedTrack->IsLocalEvalDisabled())
2886             Вызывает NestedTrack->MarkAsChanged()
2887             Вызывает NestedTrack->SetLocalEvalDisabled(bLocalEvalDisabled)
2888             Записывает в bAnyChanged значение true
2898     Перебор — for (TViewModelPtr<ISectionOwnerExtension> SectionOwner : Sequencer->GetNodeTree()->GetRootNode()->GetDescendantsOfType<ISectionOwnerExtension>())
2901       Если (SectionOwner.AsModel()->IsA<ITrackExtension>() || SectionOwner.AsModel()->IsA<ITrackRowExtension>())
2903         Переходит к следующей итерации — continue;
2906       Объявляет — const ECachedMuteState MuteFlags = MuteState->GetCachedFlags(SectionOwner);
2907       Объявляет — const ECachedSoloState SoloFlags = SoloState->GetCachedFlags(SectionOwner);
2909       Объявляет — const bool bIsOwnMuted = EnumHasAnyFlags(MuteFlags, ECachedMuteState::Muted);
2910       Объявляет — const bool bIsOwnSoloed = EnumHasAnyFlags(SoloFlags, ECachedSoloState::Soloed);
2912       Объявляет — const bool bLocalEvalDisabled = bIsOwnSoloed ? false : (bIsOwnMuted || (bAnySoloNodes && !bIsOwnSoloed));
2914       Перебор — for (UMovieSceneSection* Section : SectionOwner->GetSections())
2916         Если (Section && bLocalEvalDisabled != Section->IsLocalEvalDisabled())
2918           Вызывает Section->SetLocalEvalDisabled(bLocalEvalDisabled)
2919           Вызывает Section->MarkAsChanged()
2920           Записывает в bAnyChanged значение true
2925     Если (bAnyChanged)
2927       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
2931   Если (NodeGroupManager.IsValid())
2933     Вызывает NodeGroupManager->RefreshNodeGroups()
2936   Если (SequencerTreeFilterStatusBar.IsValid())
2938     Вызывает SequencerTreeFilterStatusBar->UpdateText()
```

<a id="sym-1090738"></a>

## SSequencer::UpdateLayoutTree::__anonb353776e4d02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2758 · function

```
SSequencer::UpdateLayoutTree::__anonb353776e4d02
```

Лямбда AST · строки 2758–2763

```
2757 Захват лямбды — [Node]
2759 Если (IRenameableExtension* Rename = Node->CastThis<IRenameableExtension>())
2761   Вызывает Rename->OnRenameRequested().Broadcast()
```

<a id="sym-1090739"></a>

## SSequencer::UpdateBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2944 · function

```
void SSequencer::UpdateBreadcrumbs()
```

AST · строки 2944–2970

```
2946 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
2947 Если (!Sequencer.IsValid())
2949   Завершает вызов без значения
2952 Вызывает BreadcrumbTrail->ClearCrumbs()
2954 Перебор — for (FMovieSceneSequenceID SequenceID : Sequencer->GetSubSequenceHierarchy())
2956   Объявляет — TAttribute<FText> CrumbNameAttribute;
2958   Если (SequenceID == MovieSceneSequenceID::Root)
2960     Записывает в CrumbNameAttribute значение MakeAttributeSP(this, &SSequencer::GetBreadcrumbTextForSequence, MakeWeakObjectPtr(SequencerPtr.Pin()->GetRootMovieSceneSequence()), true)
2962   Иначе
2964     Объявляет — TWeakObjectPtr<UMovieSceneSubSection> SubSection = Sequencer->FindSubSection(SequenceID);
2965     Записывает в CrumbNameAttribute значение MakeAttributeSP(this, &SSequencer::GetBreadcrumbTextForSection, SubSection)
2968   Вызывает BreadcrumbTrail->PushCrumb( CrumbNameAttribute, FSequencerBreadcrumb( SequenceID, CrumbNameAttribute.Get()) )
```

<a id="sym-1090740"></a>

## SSequencer::ResetBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2972 · function

```
void SSequencer::ResetBreadcrumbs()
```

AST · строки 2972–2978

```
2974 Вызывает BreadcrumbTrail->ClearCrumbs()
2976 Объявляет — TAttribute<FText> CrumbNameAttribute = MakeAttributeSP(this, &SSequencer::GetBreadcrumbTextForSequence, MakeWeakObjectPtr(SequencerPtr.Pin()->GetRootMovieSceneSequence()), true);
2977 Вызывает BreadcrumbTrail->PushCrumb(CrumbNameAttribute, FSequencerBreadcrumb(MovieSceneSequenceID::Root, CrumbNameAttribute.Get()))
```

<a id="sym-1090741"></a>

## SSequencer::PopBreadcrumb

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2980 · function

```
void SSequencer::PopBreadcrumb()
```

Передаёт управление BreadcrumbTrail->PopCrumb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2980–2983

```
2982 Вызывает BreadcrumbTrail->PopCrumb()
```

<a id="sym-1090742"></a>

## SSequencer::OnDragEnter

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2985 · function

```
void SSequencer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2985–2988

```
2986 Пустое тело функции.
```

<a id="sym-1090743"></a>

## SSequencer::OnDragLeave

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2991 · function

```
void SSequencer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 2991–2994

```
2992 Пустое тело функции.
```

<a id="sym-1090744"></a>

## SSequencer::OnDragOver

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 2997 · function

```
FReply SSequencer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2997–3024

```
2999 Перебор — for (FOptionalOnDragDrop Delegate : OnReceivedDragOver)
3001   Если (Delegate.IsBound())
3003     Объявляет — FReply DelegateReply = FReply::Unhandled();
3004     Если (Delegate.Execute(MyGeometry, DragDropEvent, DelegateReply))
3006       Возвращает DelegateReply
3011 Объявляет — bool bIsDragSupported = false;
3013 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3014 Если (Operation.IsValid() && ( Operation->IsOfType<FAssetDragDropOp>() || Operation->IsOfType<FClassDragDropOp>() || Operation->IsOfType<FActorDragDropOp>() || Operation->IsOfType<FFolderDragDropOp>() ) )
3020   Записывает в bIsDragSupported значение true
3023 Возвращает bIsDragSupported ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1090745"></a>

## SSequencer::OnDrop

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3027 · function

```
FReply SSequencer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3027–3111

```
3029 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3032 Если (!Sequencer->GetHostCapabilities().bSupportsDragAndDrop)
3034   Возвращает FReply::Unhandled()
3037 Перебор — for (FOptionalOnDragDrop Delegate : OnReceivedDrop)
3039   Если (Delegate.IsBound())
3041     Объявляет — FReply DelegateReply = FReply::Unhandled();
3042     Если (Delegate.Execute(MyGeometry, DragDropEvent, DelegateReply))
3044       Возвращает DelegateReply
3049 Объявляет — bool bWasDropHandled = false;
3062 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3064 Если (Operation.IsValid() )
3066   Если ( Operation->IsOfType<FAssetDragDropOp>() )
3068     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
3070     Вызывает OnAssetsDropped( DragDropOp )
3071     Записывает в bWasDropHandled значение true
3073   Иначе
3073     Если ( Operation->IsOfType<FClassDragDropOp>() )
3075       Объявляет — TSharedPtr<FClassDragDropOp> DragDropOp = StaticCastSharedPtr<FClassDragDropOp>(Operation);
3077       Вызывает OnClassesDropped( DragDropOp )
3078       Записывает в bWasDropHandled значение true
3080     Иначе
3080       Если ( Operation->IsOfType<FActorDragDropOp>() )
3082         Объявляет — TSharedPtr<FActorDragDropOp> DragDropOp = StaticCastSharedPtr<FActorDragDropOp>(Operation);
3084         Вызывает OnActorsDropped( DragDropOp )
3085         Записывает в bWasDropHandled значение true
3087       Иначе
3087         Если (Operation->IsOfType<FFolderDragDropOp>())
3089           Объявляет — TSharedPtr<FFolderDragDropOp> DragDropOp = StaticCastSharedPtr<FFolderDragDropOp>(Operation);
3091           Вызывает OnFolderDropped(DragDropOp)
3092           Записывает в bWasDropHandled значение true
3094         Иначе
3094           Если (Operation->IsOfType<FCompositeDragDropOp>())
3096             Объявляет — const TSharedPtr<FCompositeDragDropOp> CompositeOp = StaticCastSharedPtr<FCompositeDragDropOp>(Operation);
3097             Если (const TSharedPtr<FActorDragDropOp> ActorDragDropOp = CompositeOp->GetSubOp<FActorDragDropOp>())
3099               Вызывает OnActorsDropped(ActorDragDropOp)
3100               Записывает в bWasDropHandled значение true
3102             Если (const TSharedPtr<FFolderDragDropOp> FolderDragDropOp = CompositeOp->GetSubOp<FFolderDragDropOp>())
3104               Вызывает OnFolderDropped(FolderDragDropOp)
3105               Записывает в bWasDropHandled значение true
3110 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1090746"></a>

## SSequencer::OnKeyDown

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3113 · function

```
FReply SSequencer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 3113–3136

```
3116 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3117 Если (!Sequencer.IsValid())
3119   Возвращает FReply::Unhandled()
3123 Если (SimpleViewTimeline.IsValid() && SimpleViewTimeline->IsInSimpleView() && SimpleViewTimeline->GetCommandList()->ProcessCommandBindings(InKeyEvent))
3127   Возвращает FReply::Handled()
3130 Если (Sequencer->GetCommandBindings()->ProcessCommandBindings(InKeyEvent))
3132   Возвращает FReply::Handled()
3135 Возвращает FReply::Unhandled()
```

<a id="sym-1090747"></a>

## SSequencer::OnFocusChanging

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3138 · function

```
void SSequencer::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 3138–3144

```
3140 Если (NewWidgetPath.ContainsWidget(this))
3142   Вызывает OnReceivedFocus.ExecuteIfBound()
```

<a id="sym-1090748"></a>

## SSequencer::OnMouseButtonDown

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3146 · function

```
FReply SSequencer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3146–3159

```
3149 Объявляет — TSharedPtr<FSequencer> SequencerPin = SequencerPtr.Pin();
3150 Если (SequencerPin.IsValid())
3152   Если (SequencerPin->GetCommandBindings()->ProcessCommandBindings(MouseEvent))
3154     Возвращает FReply::Handled()
3158 Возвращает FReply::Unhandled()
```

<a id="sym-1090749"></a>

## SSequencer::OnMouseEnter

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3161 · function

```
void SSequencer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3161–3165

```
3163 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
3164 Вызывает PendingFocus.SetPendingFocusIfNeeded(AsWeak())
```

<a id="sym-1090750"></a>

## SSequencer::OnMouseLeave

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3167 · function

```
void SSequencer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 3167–3171

```
3169 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
3170 Вызывает PendingFocus.ResetPendingFocus()
```

<a id="sym-1090751"></a>

## SSequencer::AddFromContentBrowser

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3173 · function

```
void SSequencer::AddFromContentBrowser()
```

AST · строки 3173–3181

```
3175 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
3176 Объявляет — TArray<FAssetData> SelectedAssets;
3177 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
3179 Объявляет — TSharedRef<FAssetDragDropOp> DragDropOp = FAssetDragDropOp::New(SelectedAssets);
3180 Вызывает OnAssetsDropped(DragDropOp.ToSharedPtr())
```

<a id="sym-1090752"></a>

## SSequencer::CanAddFromContentBrowser

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3183 · function

```
bool SSequencer::CanAddFromContentBrowser() const
```

AST · строки 3183–3197

```
3185 Объявляет — FSequencer& SequencerRef = *SequencerPtr.Pin();
3186 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
3187 Объявляет — TArray<FAssetData> SelectedAssets;
3188 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
3189 Перебор — for (const FAssetData& AssetData : SelectedAssets)
3191   Если (MovieSceneToolHelpers::IsValidAsset(SequencerRef.GetFocusedMovieSceneSequence(), AssetData))
3193     Возвращает true
3196 Возвращает false
```

<a id="sym-1090753"></a>

## SSequencer::OnAssetsDropped

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3199 · function

```
void SSequencer::OnAssetsDropped(TSharedPtr<FAssetDragDropOp> DragDropOp)
```

AST · строки 3199–3329

```
3201 Объявляет — using namespace UE::Sequencer;
3203 Объявляет — FSequencer& SequencerRef = *SequencerPtr.Pin();
3205 Объявляет — TArray< UObject* > DroppedObjects;
3206 Объявляет — bool bAllAssetsWereLoaded = true;
3207 Объявляет — bool bNeedsLoad = false;
3209 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
3211   Если (!AssetData.IsAssetLoaded())
3213     Записывает в bNeedsLoad значение true
3214     Выходит из ближайшего цикла или switch — break;
3218 Если (bNeedsLoad)
3220   Вызывает GWarn->BeginSlowTask(LOCTEXT("OnDrop_FullyLoadPackage", "Fully Loading Package For Drop"), true, false)
3223 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
3225   Если (!MovieSceneToolHelpers::IsValidAsset(SequencerRef.GetFocusedMovieSceneSequence(), AssetData))
3227     Переходит к следующей итерации — continue;
3230   Объявляет — UObject* Object = AssetData.GetAsset();
3232   Если ( Object != nullptr )
3234     Вызывает DroppedObjects.Add( Object )
3236   Иначе
3238     Записывает в bAllAssetsWereLoaded значение false
3242 Если (bNeedsLoad)
3244   Вызывает GWarn->EndSlowTask()
3247 Объявляет — FGuid TargetObjectGuid;
3249 Если (SequencerPtr.Pin()->GetViewModel()->GetSelection()->Outliner.Num() == 1)
3251   Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : SequencerPtr.Pin()->GetViewModel()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
3253     Записывает в TargetObjectGuid значение ObjectBindingNode->GetObjectGuid()
3257 Объявляет — ESequencerDropResult DropResult = ESequencerDropResult::Unhandled;
3259 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAssets", "Drop Assets"));
3262 Перебор — for (FOnAssetsDrop Delegate : OnAssetsDrop)
3264   Если (Delegate.IsBound())
3266     Записывает в DropResult значение Delegate.Execute(DroppedObjects, *DragDropOp)
3267     Если (DropResult != ESequencerDropResult::Unhandled)
3269       Выходит из ближайшего цикла или switch — break;
3275 Если (DropResult == ESequencerDropResult::Unhandled)
3277   Вызывает FMovieSceneTrackEditor::BeginKeying(SequencerPtr.Pin()->GetLocalTime().Time.FrameNumber)
3279   Объявляет — TArray<UMovieSceneFolder*> Folders;
3280   Вызывает SequencerRef.GetSelectedFolders(Folders)
3282   Цикл — for (TArray<UObject*>::TConstIterator CurObjectIter = DroppedObjects.CreateConstIterator(); CurObjectIter; ++CurObjectIter)
3284     Объявляет — UObject* CurObject = *CurObjectIter;
3286     Если (!SequencerRef.OnHandleAssetDropped(CurObject, TargetObjectGuid))
3289       Если (CurObject->IsA<ULevelSequence>())
3291         Вызывает UE_LOGF(LogSequencer, Warning, "Can't add '%ls' as a spawnable", *CurObject->GetName())
3292         Переходит к следующей итерации — continue;
3295       Объявляет — bool bPreferenceReplaceable = FSlateApplication::Get().GetModifierKeys().IsAltDown();
3297       Объявляет — UE::Sequencer::FCreateBindingParams Params;
3298       Записывает в Params.BindingNameOverride значение CurObject->GetName()
3299       Записывает в Params.bSpawnable значение bPreferenceReplaceable ? false : true
3300       Записывает в Params.bReplaceable значение true
3301       Записывает в Params.ActorFactory значение DragDropOp->GetActorFactory()
3303       Объявляет — FGuid Guid = SequencerRef.CreateBinding(*CurObject, Params);
3304       Если (Guid.IsValid())
3306         Записывает в DropResult значение ESequencerDropResult::DropHandled
3308         Если (Folders.Num() > 0)
3310           Вызывает Folders[0]->AddChildObjectBinding(Guid)
3316   Вызывает FMovieSceneTrackEditor::EndKeying()
3319 Если (DropResult == ESequencerDropResult::DropHandled)
3322   Вызывает SequencerRef.NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
3325   Вызывает UpdateLayoutTree()
3327   Вызывает SequencerRef.SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1090754"></a>

## SSequencer::OnClassesDropped

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3332 · function

```
void SSequencer::OnClassesDropped(TSharedPtr<FClassDragDropOp> DragDropOp)
```

AST · строки 3332–3368

```
3334 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropClasses", "Drop Classes"));
3336 Объявляет — ESequencerDropResult DropResult = ESequencerDropResult::Unhandled;
3338 Перебор — for (FOnClassesDrop Delegate : OnClassesDrop)
3340   Если (Delegate.IsBound())
3342     Записывает в DropResult значение Delegate.Execute(DragDropOp->ClassesToDrop, *DragDropOp)
3343     Если (DropResult != ESequencerDropResult::Unhandled)
3345       Выходит из ближайшего цикла или switch — break;
3350 Если (DropResult == ESequencerDropResult::Unhandled)
3352   Объявляет — FSequencer& SequencerRef = *SequencerPtr.Pin();
3354   Цикл — for (auto ClassIter = DragDropOp->ClassesToDrop.CreateConstIterator(); ClassIter; ++ClassIter)
3356     Объявляет — UClass* Class = (*ClassIter).Get();
3357     Если (Class != nullptr)
3359       Объявляет — UObject* Object = Class->GetDefaultObject();
3361       Объявляет — UE::Sequencer::FCreateBindingParams Params;
3362       Записывает в Params.bSpawnable значение true
3364       Вызывает SequencerRef.CreateBinding(*Object, Params)
```

<a id="sym-1090755"></a>

## SSequencer::OnActorsDropped

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3370 · function

```
void SSequencer::OnActorsDropped(TSharedPtr<FActorDragDropOp> DragDropOp)
```

AST · строки 3370–3392

```
3372 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropActors", "Drop Actors"));
3374 Объявляет — ESequencerDropResult DropResult = ESequencerDropResult::Unhandled;
3376 Перебор — for (FOnActorsDrop Delegate : OnActorsDrop)
3378   Если (Delegate.IsBound())
3380     Записывает в DropResult значение Delegate.Execute(DragDropOp->Actors, *DragDropOp)
3381     Если (DropResult != ESequencerDropResult::Unhandled)
3383       Выходит из ближайшего цикла или switch — break;
3388 Если (DropResult == ESequencerDropResult::Unhandled)
3390   Вызывает SequencerPtr.Pin()->OnActorsDropped(DragDropOp->Actors)
```

<a id="sym-1090756"></a>

## SSequencer::OnFolderDropped

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3394 · function

```
void SSequencer::OnFolderDropped(TSharedPtr<FFolderDragDropOp> DragDropOp)
```

AST · строки 3394–3434

```
3397 Если (!FFolder::IsRootObjectPersistentLevel(DragDropOp->RootObject))
3399   Завершает вызов без значения
3402 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropActors", "Drop Actors"));
3404 Объявляет — ESequencerDropResult DropResult = ESequencerDropResult::Unhandled;
3406 Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors;
3410 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3411 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
3412 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
3413 Если (World)
3415   Вызывает FActorFolders::GetWeakActorsFromFolders(*World, DragDropOp->Folders, DraggedActors)
3418 Перебор — for (FOnFoldersDrop Delegate : OnFoldersDrop)
3420   Если (Delegate.IsBound())
3422     Записывает в DropResult значение Delegate.Execute(DragDropOp->Folders, *DragDropOp)
3423     Если (DropResult != ESequencerDropResult::Unhandled)
3425       Выходит из ближайшего цикла или switch — break;
3430 Если (DropResult == ESequencerDropResult::Unhandled)
3432   Вызывает SequencerPtr.Pin()->OnActorsDropped(DraggedActors)
```

<a id="sym-1090757"></a>

## SSequencer::OnCrumbClicked

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3436 · function

```
void SSequencer::OnCrumbClicked(const FSequencerBreadcrumb & Item)
```

AST · строки 3436–3442

```
3438 Если ( SequencerPtr.Pin()->GetFocusedTemplateID() != Item.SequenceID )
3440   Вызывает SequencerPtr.Pin()->PopToSequenceInstance( Item.SequenceID )
```

<a id="sym-1090758"></a>

## SSequencer::GetRootAnimationName

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3445 · function

```
FText SSequencer::GetRootAnimationName() const
```

AST · строки 3445–3448

```
3447 Возвращает SequencerPtr.Pin()->GetRootMovieSceneSequence()->GetDisplayName()
```

<a id="sym-1090759"></a>

## SSequencer::GetTreeView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3451 · function

```
TSharedPtr<UE::Sequencer::SOutlinerView> SSequencer::GetTreeView() const
```

AST · строки 3451–3454

```
3453 Возвращает TreeView
```

<a id="sym-1090760"></a>

## SSequencer::GetPinnedTreeView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3457 · function

```
TSharedPtr<UE::Sequencer::SOutlinerView> SSequencer::GetPinnedTreeView() const
```

AST · строки 3457–3460

```
3459 Возвращает PinnedTreeView
```

<a id="sym-1090761"></a>

## SSequencer::OnSaveMovieSceneClicked

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3463 · function

```
void SSequencer::OnSaveMovieSceneClicked()
```

AST · строки 3463–3466

```
3465 Вызывает SequencerPtr.Pin()->SaveCurrentMovieScene()
```

<a id="sym-1090762"></a>

## SSequencer::OnSaveMovieSceneAsClicked

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3468 · function

```
void SSequencer::OnSaveMovieSceneAsClicked()
```

AST · строки 3468–3471

```
3470 Вызывает SequencerPtr.Pin()->SaveCurrentMovieSceneAs()
```

<a id="sym-1090763"></a>

## SSequencer::GetPinnedAreaMaxHeight

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3473 · function

```
float SSequencer::GetPinnedAreaMaxHeight() const
```

AST · строки 3473–3482

```
3475 Если (!MainSequencerArea.IsValid())
3477   Возвращает 0.0f
3481 Возвращает MainSequencerArea->GetCachedGeometry().GetLocalSize().Y * 0.666f
```

<a id="sym-1090764"></a>

## SSequencer::GetPinnedAreaVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3484 · function

```
EVisibility SSequencer::GetPinnedAreaVisibility() const
```

AST · строки 3484–3487

```
3486 Возвращает PinnedTreeView->GetNumRootNodes() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090765"></a>

## SSequencer::GetBreadcrumbTextForSection

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3489 · function

```
FText SSequencer::GetBreadcrumbTextForSection(TWeakObjectPtr<UMovieSceneSubSection> SubSection) const
```

AST · строки 3489–3493

```
3491 Объявляет — UMovieSceneSubSection* SubSectionPtr = SubSection.Get();
3492 Возвращает SubSectionPtr ? GetBreadcrumbTextForSequence(SubSectionPtr->GetSequence(), SubSectionPtr->IsActive()) : FText()
```

<a id="sym-1090766"></a>

## SSequencer::GetBreadcrumbTextForSequence

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3496 · function

```
FText SSequencer::GetBreadcrumbTextForSequence(TWeakObjectPtr<UMovieSceneSequence> Sequence,bool bIsActive) const
```

AST · строки 3496–3529

```
3498 Объявляет — UMovieSceneSequence* SequencePtr = Sequence.Get();
3500 Объявляет — bool bIsDirty = SequencePtr->GetMovieScene()->GetOuter()->GetPackage()->IsDirty();
3502 Если (bIsActive)
3504   Если (bIsDirty)
3506     Возвращает FText::Format(LOCTEXT("DirtySequenceBreadcrumbFormat", "{0}*"), SequencePtr->GetDisplayName())
3508   Иначе
3510     Возвращает SequencePtr->GetDisplayName()
3513 Иначе
3515   Если (bIsDirty)
3517     Возвращает FText::Format(LOCTEXT("DirtyInactiveSequenceBreadcrumbFormat", "{0}* [{1}]"), SequencePtr->GetDisplayName(), LOCTEXT("InactiveSequenceBreadcrumb", "Inactive"))
3522   Иначе
3524     Возвращает FText::Format(LOCTEXT("InactiveSequenceBreadcrumbFormat", "{0} [{1}]"), SequencePtr->GetDisplayName(), LOCTEXT("InactiveSequenceBreadcrumb", "Inactive"))
```

<a id="sym-1090767"></a>

## SSequencer::GetBreadcrumbNavigateVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3531 · function

```
EVisibility SSequencer::GetBreadcrumbNavigateVisibility() const
```

AST · строки 3531–3534

```
3533 Возвращает CanNavigateBreadcrumbs() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090768"></a>

## SSequencer::GetBreadcrumbTrailVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3536 · function

```
EVisibility SSequencer::GetBreadcrumbTrailVisibility() const
```

AST · строки 3536–3539

```
3538 Возвращает SequencerPtr.Pin()->IsLevelEditorSequencer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090769"></a>

## SSequencer::CanNavigateBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3541 · function

```
bool SSequencer::CanNavigateBreadcrumbs() const
```

AST · строки 3541–3560

```
3543 Если (SequencerPtr.Pin()->IsLevelEditorSequencer())
3545   Объявляет — UMovieSceneSequence* RootSequence = SequencerPtr.Pin()->GetRootMovieSceneSequence();
3546   Объявляет — UMovieScene* MovieScene = RootSequence ? RootSequence->GetMovieScene() : nullptr;
3547   Если (RootSequence)
3549     Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
3551       Если (Track && Track->IsA<UMovieSceneSubTrack>())
3553         Возвращает true
3559 Возвращает false
```

<a id="sym-1090770"></a>

## SSequencer::GetBottomTimeSliderVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3563 · function

```
EVisibility SSequencer::GetBottomTimeSliderVisibility() const
```

AST · строки 3563–3566

```
3565 Возвращает GetSequencerSettings()->GetShowRangeSlider() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1090771"></a>

## SSequencer::GetTimeRangeVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3569 · function

```
EVisibility SSequencer::GetTimeRangeVisibility() const
```

AST · строки 3569–3572

```
3571 Возвращает GetSequencerSettings()->GetShowRangeSlider() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090772"></a>

## SSequencer::GetInfoButtonVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3574 · function

```
EVisibility SSequencer::GetInfoButtonVisibility() const
```

AST · строки 3574–3577

```
3576 Возвращает GetSequencerSettings()->GetShowInfoButton() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

<a id="sym-1090773"></a>

## SSequencer::GetShowTickLines

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3579 · function

```
EVisibility SSequencer::GetShowTickLines() const
```

AST · строки 3579–3582

```
3581 Возвращает GetSequencerSettings()->GetShowTickLines() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

<a id="sym-1090774"></a>

## SSequencer::GetShowSequencerToolbar

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3584 · function

```
EVisibility SSequencer::GetShowSequencerToolbar() const
```

AST · строки 3584–3595

```
3586 Если (SimpleViewTimeline.IsValid() && IsSimpleView())
3588   Объявляет — const USequencerSimpleViewSettings* const SimpleViewSettings = GetDefault<USequencerSimpleViewSettings>();
3589   Объявляет — const bool bShowToolbar = SimpleViewSettings->bShowToolBar;
3590   Возвращает bShowToolbar ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
3593 Возвращает GetSequencerSettings()->GetShowSequencerToolbar() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1090775"></a>

## SSequencer::GetTimeDisplayFormat

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3597 · function

```
EFrameNumberDisplayFormats SSequencer::GetTimeDisplayFormat() const
```

AST · строки 3597–3600

```
3599 Возвращает GetSequencerSettings()->GetTimeDisplayFormat()
```

<a id="sym-1090776"></a>

## SSequencer::OnCurveEditorVisibilityChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3602 · function

```
void SSequencer::OnCurveEditorVisibilityChanged(bool bShouldBeVisible)
```

AST · строки 3602–3625

```
3604 Объявляет — using namespace UE::Sequencer;
3606 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3609 Если (!Sequencer->GetHostCapabilities().bSupportsCurveEditor)
3611   Завершает вызов без значения
3614 Объявляет — TSharedPtr<FEditorViewModel> RootModel = Sequencer->GetViewModel();
3615 Объявляет — FCurveEditorExtension* CurveEditorExtension = RootModel->CastDynamicChecked<FCurveEditorExtension>();
3617 Если (bShouldBeVisible)
3619   Вызывает CurveEditorExtension->OpenCurveEditor()
3621 Иначе
3623   Вызывает CurveEditorExtension->CloseCurveEditor()
```

<a id="sym-1090777"></a>

## SSequencer::OnTimeSnapIntervalChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3628 · function

```
void SSequencer::OnTimeSnapIntervalChanged(float InInterval)
```

AST · строки 3628–3646

```
3629 Пустое тело функции.
```

<a id="sym-1090778"></a>

## SSequencer::GetSectionPlaybackRangeArgs

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3649 · function

```
FPaintPlaybackRangeArgs SSequencer::GetSectionPlaybackRangeArgs() const
```

AST · строки 3649–3661

```
3651 Если (GetBottomTimeSliderVisibility() == EVisibility::Visible)
3653   Объявляет — static FPaintPlaybackRangeArgs Args(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.f);
3654   Возвращает Args
3656 Иначе
3658   Объявляет — static FPaintPlaybackRangeArgs Args(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R"), 6.f);
3659   Возвращает Args
```

<a id="sym-1090779"></a>

## SSequencer::GetVirtualTrackArea

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3664 · function

```
UE::Sequencer::FVirtualTrackArea SSequencer::GetVirtualTrackArea(const UE::Sequencer::STrackAreaView * InTrackArea) const
```

AST · строки 3664–3680

```
3666 Объявляет — using namespace UE::Sequencer;
3668 Объявляет — const STrackAreaView* TargetTrackArea = TrackArea.Get();
3669 Объявляет — TSharedPtr<SOutlinerView> TargetTreeView = TreeView;
3671 Если (InTrackArea != nullptr)
3673   Записывает в TargetTrackArea значение InTrackArea
3674   Записывает в TargetTreeView значение TargetTrackArea->GetOutliner().Pin()
3677 Объявляет — TSharedPtr<FTrackAreaViewModel> TargetTrackAreaViewModel = TargetTrackArea->GetViewModel();
3679 Возвращает FVirtualTrackArea(*TargetTrackAreaViewModel, *TargetTreeView.Get(), TargetTrackArea->GetCachedGeometry())
```

<a id="sym-1090780"></a>

## SSequencer::GeneratePasteArgs

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3682 · function

```
FPasteContextMenuArgs SSequencer::GeneratePasteArgs(FFrameNumber PasteAtTime,TSharedPtr<FMovieSceneClipboard> Clipboard)
```

AST · строки 3682–3754

```
3684 Объявляет — using namespace UE::Sequencer;
3686 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3687 Если (GetSequencerSettings()->GetForceWholeFrames())
3689   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
3690   Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
3692   Записывает в PasteAtTime значение ConvertFrameTime(PasteAtTime, TickResolution, DisplayRate).RoundToFrame()
3693   Записывает в PasteAtTime значение ConvertFrameTime(PasteAtTime, DisplayRate, TickResolution).FrameNumber
3697 Объявляет — FSlateApplication& Application = FSlateApplication::Get();
3698 Объявляет — FVector2D LocalMousePosition = TrackArea->GetCachedGeometry().AbsoluteToLocal(Application.GetCursorPos());
3700 Объявляет — FVirtualTrackArea VirtualTrackArea = GetVirtualTrackArea();
3703 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> PasteIntoNodes;
3705 Объявляет — TSharedPtr<FSequencerSelection> Selection = Sequencer->GetViewModel()->GetSelection();
3707 Объявляет — TSet<UMovieSceneSection*> Sections = Selection->GetSelectedSections();
3709 Перебор — for (FKeyHandle Key : Selection->KeySelection)
3711   Объявляет — TSharedPtr<FChannelModel> Channel = Selection->KeySelection.GetModelForKey(Key);
3712   Объявляет — UMovieSceneSection* Section = Channel ? Channel->GetSection() : nullptr;
3713   Если (Channel)
3715     Вызывает Sections.Add(Section)
3719 Перебор — for (UMovieSceneSection* Section : Sections)
3721   Если (TSharedPtr<FSectionModel> Handle = Sequencer->GetNodeTree()->GetSectionModel(Section))
3723     Объявляет — TViewModelPtr<IOutlinerExtension> TrackModel = Handle->GetParentSectionOwnerModel().ImplicitCast();
3724     Если (TrackModel)
3726       Вызывает PasteIntoNodes.Add(TrackModel)
3731 Перебор — for (FViewModelPtr SelectedNode : Sequencer->GetViewModel()->GetSelection()->Outliner)
3733   Если (SelectedNode->IsA<FCategoryGroupModel>() || SelectedNode->IsA<ITrackExtension>() || SelectedNode->IsA<ITrackRowExtension>() || SelectedNode->IsA<FChannelGroupModel>())
3735     Объявляет — TViewModelPtr<IOutlinerExtension> TrackModel = CastViewModelChecked<IOutlinerExtension>(SelectedNode);
3736     Если (TrackModel)
3738       Вызывает PasteIntoNodes.Add(TrackModel)
3744 Если (PasteIntoNodes.Num() == 0)
3746   Объявляет — TSharedPtr<FViewModel> Node = VirtualTrackArea.HitTestNode(LocalMousePosition.Y);
3747   Если (Node.IsValid())
3749     Вызывает PasteIntoNodes.Add(FViewModelPtr(Node).ImplicitCast())
3753 Возвращает FPasteContextMenuArgs::PasteInto(MoveTemp(PasteIntoNodes), PasteAtTime, Clipboard)
```

<a id="sym-1090781"></a>

## SSequencer::OnPaste

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3756 · function

```
void SSequencer::OnPaste()
```

AST · строки 3756–3775

```
3758 Объявляет — using namespace UE::Sequencer;
3760 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3761 Если (Sequencer->GetViewModel()->GetSelection()->Outliner.Num() == 0)
3763   Если (!OpenPasteMenu())
3765     Вызывает DoPaste()
3768 Иначе
3770   Если (!DoPaste())
3772     Вызывает OpenPasteMenu()
```

<a id="sym-1090782"></a>

## SSequencer::CanPaste

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3777 · function

```
bool SSequencer::CanPaste()
```

AST · строки 3777–3791

```
3779 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3781 Объявляет — FString TextToImport;
3782 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
3785 Если (Sequencer->CanPaste(TextToImport))
3787   Возвращает true
3790 Возвращает SequencerPtr.Pin()->GetClipboardStack().Num() != 0
```

<a id="sym-1090783"></a>

## SSequencer::DoPaste

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3793 · function

```
bool SSequencer::DoPaste()
```

AST · строки 3793–3798

```
3795 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3797 Возвращает Sequencer->DoPaste()
```

<a id="sym-1090784"></a>

## SSequencer::OpenPasteMenu

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3800 · function

```
bool SSequencer::OpenPasteMenu()
```

AST · строки 3800–3838

```
3802 Объявляет — TSharedPtr<FPasteContextMenu> ContextMenu;
3804 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3805 Если (Sequencer->GetClipboardStack().Num() != 0)
3807   Объявляет — FPasteContextMenuArgs Args = GeneratePasteArgs(Sequencer->GetLocalTime().Time.FrameNumber, Sequencer->GetClipboardStack().Last());
3808   Записывает в ContextMenu значение FPasteContextMenu::CreateMenu(SequencerPtr, Args)
3811 Если (!ContextMenu.IsValid() || !ContextMenu->IsValidPaste())
3813   Возвращает false
3815 Иначе
3815   Если (ContextMenu->AutoPaste())
3817     Возвращает true
3820 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3821 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShared<FExtender>();
3822 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, SequencerPtr.Pin()->GetCommandBindings(), MenuExtender);
3824 Вызывает ContextMenu->PopulateMenu(MenuBuilder, MenuExtender)
3826 Объявляет — FWidgetPath Path;
3827 Вызывает FSlateApplication::Get().FindPathToWidget(AsShared(), Path)
3829 Вызывает FSlateApplication::Get().PushMenu( AsShared(), Path, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
3837 Возвращает true
```

<a id="sym-1090785"></a>

## SSequencer::PasteFromHistory

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3840 · function

```
void SSequencer::PasteFromHistory()
```

AST · строки 3840–3870

```
3842 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3843 Если (Sequencer->GetClipboardStack().Num() == 0)
3845   Завершает вызов без значения
3848 Объявляет — FPasteContextMenuArgs Args = GeneratePasteArgs(Sequencer->GetLocalTime().Time.FrameNumber);
3849 Объявляет — TSharedPtr<FPasteFromHistoryContextMenu> ContextMenu = FPasteFromHistoryContextMenu::CreateMenu(SequencerPtr, Args);
3851 Если (ContextMenu.IsValid())
3853   Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3854   Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShared<FExtender>();
3855   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Sequencer->GetCommandBindings(), MenuExtender);
3857   Вызывает ContextMenu->PopulateMenu(MenuBuilder, MenuExtender)
3859   Объявляет — FWidgetPath Path;
3860   Вызывает FSlateApplication::Get().FindPathToWidget(AsShared(), Path)
3862   Вызывает FSlateApplication::Get().PushMenu( AsShared(), Path, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1090786"></a>

## SSequencer::GetDebugVisualizerVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3872 · function

```
EVisibility SSequencer::GetDebugVisualizerVisibility() const
```

AST · строки 3872–3875

```
3874 Возвращает GetSequencerSettings()->ShouldShowDebugVisualization() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090787"></a>

## SSequencer::GetSpinboxDelta

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3877 · function

```
double SSequencer::GetSpinboxDelta() const
```

AST · строки 3877–3881

```
3879 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3880 Возвращает Sequencer->GetDisplayRateDeltaFrameCount()
```

<a id="sym-1090788"></a>

## SSequencer::IsReadOnly

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3883 · function

```
bool SSequencer::IsReadOnly() const
```

AST · строки 3883–3887

```
3885 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3886 Возвращает Sequencer.IsValid() ? Sequencer->IsReadOnly() : false
```

<a id="sym-1090789"></a>

## SSequencer::SetReadOnly

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3889 · function

```
void SSequencer::SetReadOnly(const bool bInReadOnly)
```

AST · строки 3889–3918

```
3891 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3893 Если (Sequencer->GetFocusedMovieSceneSequence())
3895   Объявляет — const FText TransactionText = bInReadOnly ? LOCTEXT("LockMovieScene", "Lock Movie Scene") : LOCTEXT("UnlockMovieScene", "Unlock Movie Scene");
3898   Объявляет — const FScopedTransaction Transaction(TransactionText);
3900   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
3901   Вызывает MovieScene->Modify()
3902   Вызывает MovieScene->SetReadOnly(bInReadOnly)
3904   Объявляет — TArray<UMovieScene*> DescendantMovieScenes;
3905   Вызывает MovieSceneHelpers::GetDescendantMovieScenes(Sequencer->GetFocusedMovieSceneSequence(), DescendantMovieScenes)
3907   Перебор — for (UMovieScene* DescendantMovieScene : DescendantMovieScenes)
3909     Если (DescendantMovieScene && bInReadOnly != DescendantMovieScene->IsReadOnly())
3911       Вызывает DescendantMovieScene->Modify()
3912       Вызывает DescendantMovieScene->SetReadOnly(bInReadOnly)
3916   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
```

<a id="sym-1090790"></a>

## SSequencer::SetPlayTimeClampedByWorkingRange

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3920 · function

```
void SSequencer::SetPlayTimeClampedByWorkingRange(double Frame)
```

AST · строки 3920–3936

```
3922 Если (SequencerPtr.IsValid())
3924   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3927   Объявляет — FFrameRate PlayRate = Sequencer->GetLocalTime().Rate;
3928   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
3929   Объявляет — double StartInSeconds = MovieScene->GetEditorData().WorkStart;
3930   Объявляет — double EndInSeconds = MovieScene->GetEditorData().WorkEnd;
3932   Записывает в Frame значение FMath::Clamp(Frame, (double)(StartInSeconds*PlayRate).GetFrame().Value, (double)(EndInSeconds*PlayRate).GetFrame().Value)
3934   Вызывает Sequencer->SetLocalTime(FFrameTime::FromDecimal(Frame))
```

<a id="sym-1090791"></a>

## SSequencer::SetPlayTime

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3938 · function

```
void SSequencer::SetPlayTime(double Frame)
```

AST · строки 3938–3984

```
3940 Если (SequencerPtr.IsValid())
3942   Объявляет — FFrameTime NewFrame = FFrameTime::FromDecimal(Frame);
3944   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
3945   Объявляет — FFrameRate PlayRate = Sequencer->GetLocalTime().Rate;
3946   Объявляет — double FrameInSeconds = PlayRate.AsSeconds(NewFrame);
3948   Объявляет — TRange<double> NewWorkingRange = Sequencer->GetClampRange();
3949   Если (FrameInSeconds < NewWorkingRange.GetLowerBoundValue())
3951     Вызывает NewWorkingRange.SetLowerBoundValue(FrameInSeconds)
3952     Вызывает NewWorkingRange.SetLowerBoundValue(UE::MovieScene::ExpandRange(NewWorkingRange, NewWorkingRange.Size<double>() * 0.1f).GetLowerBoundValue())
3954   Если (FrameInSeconds > NewWorkingRange.GetUpperBoundValue())
3956     Вызывает NewWorkingRange.SetUpperBoundValue(FrameInSeconds)
3957     Вызывает NewWorkingRange.SetUpperBoundValue(UE::MovieScene::ExpandRange(NewWorkingRange, NewWorkingRange.Size<double>() * 0.1f).GetUpperBoundValue())
3960   Объявляет — TRange<double> NewViewRange = Sequencer->GetViewRange();
3961   Если (FrameInSeconds < NewViewRange.GetLowerBoundValue())
3963     Вызывает NewViewRange.SetLowerBoundValue(FrameInSeconds)
3964     Вызывает NewViewRange.SetLowerBoundValue(UE::MovieScene::ExpandRange(NewViewRange, NewViewRange.Size<double>() * 0.1f).GetLowerBoundValue())
3966   Если (FrameInSeconds > NewViewRange.GetUpperBoundValue())
3968     Вызывает NewViewRange.SetUpperBoundValue(FrameInSeconds)
3969     Вызывает NewViewRange.SetUpperBoundValue(UE::MovieScene::ExpandRange(NewViewRange, NewViewRange.Size<double>() * 0.1f).GetUpperBoundValue())
3972   Вызывает Sequencer->SetClampRange(NewWorkingRange)
3974   Вызывает Sequencer->SetViewRange(NewViewRange)
3976   Вызывает Sequencer->SetLocalTime(NewFrame)
3979   Если (PlayTimeDisplay)
3981     Вызывает PlayTimeDisplay->Refocus()
```

<a id="sym-1090792"></a>

## SSequencer::ApplySequencerCustomizations

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 3986 · function

```
void SSequencer::ApplySequencerCustomizations(const TArrayView<const FSequencerCustomizationInfo> Customizations)
```

AST · строки 3986–4007

```
3988 Вызывает AddMenuExtenders.Reset()
3989 Вызывает ToolbarExtenders.Reset()
3990 Вызывает ActionsMenuExtenders.Reset()
3991 Вызывает ViewMenuExtenders.Reset()
3993 Вызывает OnReceivedDragOver.Reset()
3994 Вызывает OnReceivedDrop.Reset()
3995 Вызывает OnAssetsDrop.Reset()
3996 Вызывает OnActorsDrop.Reset()
3997 Вызывает OnClassesDrop.Reset()
3998 Вызывает OnFoldersDrop.Reset()
4000 Вызывает ApplySequencerCustomization(RootCustomization)
4001 Перебор — for (const FSequencerCustomizationInfo& Info : Customizations)
4003   Вызывает ApplySequencerCustomization(Info)
4006 Вызывает ToolbarContainer->SetContent(MakeToolBar())
```

<a id="sym-1090793"></a>

## SSequencer::ApplySequencerCustomization

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4009 · function

```
void SSequencer::ApplySequencerCustomization(const FSequencerCustomizationInfo & Customization)
```

AST · строки 4009–4052

```
4011 Если (Customization.AddMenuExtender != nullptr)
4013   Вызывает AddMenuExtenders.Add(Customization.AddMenuExtender)
4015 Если (Customization.ToolbarExtender != nullptr)
4017   Вызывает ToolbarExtenders.Add(Customization.ToolbarExtender)
4019 Если (Customization.ActionsMenuExtender != nullptr)
4021   Вызывает ActionsMenuExtenders.Add(Customization.ActionsMenuExtender)
4023 Если (Customization.ViewMenuExtender != nullptr)
4025   Вызывает ViewMenuExtenders.Add(Customization.ViewMenuExtender)
4028 Если (Customization.OnReceivedDragOver.IsBound())
4030   Вызывает OnReceivedDragOver.Add(Customization.OnReceivedDragOver)
4032 Если (Customization.OnReceivedDrop.IsBound())
4034   Вызывает OnReceivedDrop.Add(Customization.OnReceivedDrop)
4036 Если (Customization.OnAssetsDrop.IsBound())
4038   Вызывает OnAssetsDrop.Add(Customization.OnAssetsDrop)
4040 Если (Customization.OnActorsDrop.IsBound())
4042   Вызывает OnActorsDrop.Add(Customization.OnActorsDrop)
4044 Если (Customization.OnClassesDrop.IsBound())
4046   Вызывает OnClassesDrop.Add(Customization.OnClassesDrop)
4048 Если (Customization.OnFoldersDrop.IsBound())
4050   Вызывает OnFoldersDrop.Add(Customization.OnFoldersDrop)
```

<a id="sym-1090794"></a>

## SSequencer::GetSequencerSettings

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4054 · function

```
USequencerSettings * SSequencer::GetSequencerSettings() const
```

AST · строки 4054–4061

```
4056 Если (SequencerPtr.IsValid())
4058   Возвращает SequencerPtr.Pin()->GetSequencerSettings()
4060 Возвращает nullptr
```

<a id="sym-1090795"></a>

## SSequencer::RegisterDrawer

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4064 · function

```
bool SSequencer::RegisterDrawer(FSidebarDrawerConfig && InDrawerConfig)
```

AST · строки 4064–4071

```
4066 Если (DetailsSidebar.IsValid())
4068   Возвращает DetailsSidebar->RegisterDrawer(MoveTemp(InDrawerConfig))
4070 Возвращает false
```

<a id="sym-1090796"></a>

## SSequencer::UnregisterDrawer

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4073 · function

```
bool SSequencer::UnregisterDrawer(const FName InDrawerId)
```

AST · строки 4073–4080

```
4075 Если (DetailsSidebar.IsValid())
4077   Возвращает DetailsSidebar->UnregisterDrawer(InDrawerId)
4079 Возвращает false
```

<a id="sym-1090797"></a>

## SSequencer::RegisterDrawerSection

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4082 · function

```
bool SSequencer::RegisterDrawerSection(const FName InDrawerId,const TSharedPtr<ISidebarDrawerContent> & InSection)
```

AST · строки 4082–4089

```
4084 Если (DetailsSidebar.IsValid())
4086   Возвращает DetailsSidebar->RegisterDrawerSection(InDrawerId, InSection)
4088 Возвращает false
```

<a id="sym-1090798"></a>

## SSequencer::UnregisterDrawerSection

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4091 · function

```
bool SSequencer::UnregisterDrawerSection(const FName InDrawerId,const FName InSectionId)
```

AST · строки 4091–4098

```
4093 Если (DetailsSidebar.IsValid())
4095   Возвращает DetailsSidebar->UnregisterDrawerSection(InDrawerId, InSectionId)
4097 Возвращает false
```

<a id="sym-1090799"></a>

## SSequencer::OnSidebarStateChanged

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4100 · function

```
void SSequencer::OnSidebarStateChanged(const FSidebarState & InNewState)
```

AST · строки 4100–4106

```
4102 Если (USequencerSettings* const SequencerSettings = GetSequencerSettings())
4104   Вызывает SequencerSettings->SetSidebarState(InNewState)
```

<a id="sym-1090800"></a>

## SSequencer::IsSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4108 · function

```
bool SSequencer::IsSidebarVisible() const
```

AST · строки 4108–4115

```
4110 Если (USequencerSettings* const SequencerSettings = GetSequencerSettings())
4112   Возвращает SequencerSettings->GetSidebarState().IsVisible()
4114 Возвращает false
```

<a id="sym-1090801"></a>

## SSequencer::SetSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4117 · function

```
void SSequencer::SetSidebarVisible(const bool bInVisible)
```

AST · строки 4117–4130

```
4119 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
4120 Если (!SequencerSettings)
4122   Завершает вызов без значения
4125 Объявляет — FSidebarState SidebarState = SequencerSettings->GetSidebarState();
4126 Вызывает SidebarState.SetVisible(bInVisible)
4127 Вызывает SequencerSettings->SetSidebarState(SidebarState)
4129 Вызывает RebuildMainContent()
```

<a id="sym-1090802"></a>

## SSequencer::ToggleSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4132 · function

```
void SSequencer::ToggleSidebarVisible()
```

AST · строки 4132–4135

```
4134 Вызывает SetSidebarVisible(!IsSidebarVisible())
```

<a id="sym-1090803"></a>

## SSequencer::IsSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4137 · function

```
bool SSequencer::IsSelectionDetailsPoppedOut() const
```

AST · строки 4137–4144

```
4139 Если (USequencerSettings* const SequencerSettings = GetSequencerSettings())
4141   Возвращает SequencerSettings->IsSelectionDetailsPoppedOut()
4143 Возвращает false
```

<a id="sym-1090804"></a>

## SSequencer::SetSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4146 · function

```
void SSequencer::SetSelectionDetailsPoppedOut(const bool bInPoppedOut)
```

AST · строки 4146–4193

```
4148 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
4149 Если (!TabManager.IsValid())
4151   Завершает вызов без значения
4154 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
4155 Если (!SequencerSettings)
4157   Завершает вызов без значения
4160 Вызывает SequencerSettings->SetSelectionDetailsPoppedOut(bInPoppedOut)
4162 Если (bInPoppedOut)
4164   Вызывает RegisterSelectionDetailsTab()
4167   Если (TabManager->TryInvokeTab(FSequencer::SelectionDetailsTabId).IsValid())
4169     Вызывает SequencerSettings->SetSelectionDetailsPoppedOut(true)
4171     Если (DetailsSidebar.IsValid() && DetailsSidebar->IsDrawerDocked(FSequencer::SelectionDrawerId))
4173       Вызывает DetailsSidebar->SetDrawerDocked(FSequencer::SelectionDrawerId, false)
4176     Вызывает UnregisterDrawerSection(FSequencer::SelectionDrawerId, FSequencerSelectionDrawer::UniqueId)
4179 Иначе
4181   Если (const TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FSequencer::SelectionDetailsTabId))
4183     Вызывает ExistingTab->RequestCloseTab()
4186   Вызывает UnregisterSelectionDetailsTab()
4188   Если (SelectionDetailsDrawer.IsValid())
4190     Вызывает RegisterDrawerSection(FSequencer::SelectionDrawerId, SelectionDetailsDrawer)
```

<a id="sym-1090805"></a>

## SSequencer::ToggleSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4195 · function

```
void SSequencer::ToggleSelectionDetailsPoppedOut()
```

AST · строки 4195–4198

```
4197 Вызывает SetSelectionDetailsPoppedOut(!IsSelectionDetailsPoppedOut())
```

<a id="sym-1090806"></a>

## SSequencer::ToggleSidebarSelectionDrawerOpen

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4200 · function

```
void SSequencer::ToggleSidebarSelectionDrawerOpen()
```

AST · строки 4200–4219

```
4202 Если (!DetailsSidebar.IsValid())
4204   Завершает вызов без значения
4207 Если (DetailsSidebar->IsDrawerDocked(FSequencer::SelectionDrawerId))
4209   Вызывает DetailsSidebar->UndockAllDrawers()
4211 Иначе
4211   Если (DetailsSidebar->IsDrawerOpened(FSequencer::SelectionDrawerId))
4213     Вызывает DetailsSidebar->CloseAllDrawers()
4215   Иначе
4217     Вызывает DetailsSidebar->TryOpenDrawer(FSequencer::SelectionDrawerId)
```

<a id="sym-1090807"></a>

## SSequencer::ToggleSidebarDrawerDock

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4221 · function

```
void SSequencer::ToggleSidebarDrawerDock()
```

AST · строки 4221–4238

```
4223 Если (!DetailsSidebar.IsValid())
4225   Завершает вызов без значения
4228 Объявляет — const FName OpenedDrawerId = DetailsSidebar->GetOpenedDrawerId();
4229 Если (!OpenedDrawerId.IsNone())
4231   Вызывает DetailsSidebar->SetDrawerDocked(OpenedDrawerId, true)
4232   Вызывает DetailsSidebar->CloseAllDrawers()
4234 Иначе
4234   Если (DetailsSidebar->HasDrawerDocked())
4236     Вызывает DetailsSidebar->UndockAllDrawers()
```

<a id="sym-1090808"></a>

## SSequencer::EnablePendingFocusOnHovering

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4240 · function

```
void SSequencer::EnablePendingFocusOnHovering(const bool InEnabled)
```

AST · строки 4240–4244

```
4242 Вызывает PendingFocus.Enable(InEnabled)
4243 Вызывает EnableCurveEditorPendingFocusOnHovering(InEnabled)
```

<a id="sym-1090809"></a>

## SSequencer::EnableCurveEditorPendingFocusOnHovering

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4246 · function

```
void SSequencer::EnableCurveEditorPendingFocusOnHovering(const bool InEnabled) const
```

AST · строки 4246–4270

```
4248 Объявляет — using namespace UE::Sequencer;
4250 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
4251 Если (!Sequencer.IsValid())
4253   Завершает вызов без значения
4256 Если (!Sequencer->GetHostCapabilities().bSupportsCurveEditor)
4258   Завершает вызов без значения
4261 Объявляет — const FCurveEditorExtension* CurveEditorExtension = Sequencer->GetViewModel()->CastDynamic<FCurveEditorExtension>();
4262 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension ? CurveEditorExtension->GetCurveEditor() : nullptr;
4263 Объявляет — const TSharedPtr<SCurveEditorPanel> CurveEditorPanel = CurveEditor.IsValid() ? CurveEditor->GetPanel() : nullptr;
4264 Если (!CurveEditorPanel)
4266   Завершает вызов без значения
4269 Вызывает CurveEditorPanel->EnablePendingFocusOnHovering(InEnabled)
```

<a id="sym-1090810"></a>

## SSequencer::GetFilterBar

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4272 · function

```
TSharedPtr<FSequencerFilterBar> SSequencer::GetFilterBar() const
```

AST · строки 4272–4279

```
4274 Если (const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin())
4276   Возвращает Sequencer->GetFilterBar()
4278 Возвращает nullptr
```

<a id="sym-1090811"></a>

## SSequencer::RebuildSearchAndFilterRow

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4281 · function

```
void SSequencer::RebuildSearchAndFilterRow()
```

AST · строки 4281–4314

```
4283 Объявляет — using namespace UE::Sequencer;
4285 Вызывает SearchAndFilterRow->ClearChildren()
4286 Операция — SearchAndFilterRow->AddSlot() .AutoHeight() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarAlwaysVisible(false) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .HAlign(HAlign_Fill) .FillContentSize(1.f) [ FilterRow.ToSharedRef() ] ]
4301 Объявляет — const TSharedPtr<FSequencer> SequencerPin = SequencerPtr.Pin();
4302 Вызывает check(SequencerPin)
4304 Операция — SearchAndFilterRow->AddSlot() .AutoHeight() .Padding(0) [ SNew(SFilterBarSwitcher) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SequencerTrackFilters"))) .Sequencer(SequencerPin) .FilterAreaConfigId(ConfigIds::FilterArea_Outliner) .LinkedFilterViewModel(SequencerPin->GetViewModelImpl()->GetLinkedFilterViewModelImpl()) ]
```

<a id="sym-1090812"></a>

## SSequencer::GetTabManager

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4316 · function

```
TSharedPtr<FTabManager> SSequencer::GetTabManager() const
```

AST · строки 4316–4326

```
4318 Если (const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin())
4320   Если (const TSharedPtr<IToolkitHost> ToolkitHost = Sequencer->GetToolkitHost())
4322     Возвращает ToolkitHost->GetTabManager()
4325 Возвращает nullptr
```

<a id="sym-1090813"></a>

## SSequencer::RegisterSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4328 · function

```
void SSequencer::RegisterSelectionDetailsTab()
```

AST · строки 4328–4341

```
4330 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
4331 Если (!TabManager.IsValid() || TabManager->HasTabSpawner(FSequencer::SelectionDetailsTabId))
4333   Завершает вызов без значения
4336 Вызывает TabManager->RegisterTabSpawner(FSequencer::SelectionDetailsTabId , FOnSpawnTab::CreateSP(this, &SSequencer::SpawnSelectionDetailsTab)) .SetDisplayName(LOCTEXT("SequencerSelectionDetailsDisplayName", "Sequencer Details")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Details"))) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory())
```

<a id="sym-1090814"></a>

## SSequencer::UnregisterSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4343 · function

```
void SSequencer::UnregisterSelectionDetailsTab()
```

AST · строки 4343–4349

```
4345 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
4347   Вызывает TabManager->UnregisterTabSpawner(FSequencer::SelectionDetailsTabId)
```

<a id="sym-1090815"></a>

## SSequencer::SpawnSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4351 · function

```
TSharedRef<SDockTab> SSequencer::SpawnSelectionDetailsTab(const FSpawnTabArgs & InArgs)
```

AST · строки 4351–4383

```
4353 Объявляет — const TWeakPtr<SSequencer> WeakSequencerWidget = SharedThis(this);
4355 Объявляет — const TSharedRef<SDockTab> ToolTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .ShouldAutosize(false) .OnTabClosed_Lambda([WeakSequencerWidget](const TSharedRef<SDockTab> InDockTab) { const TSharedPtr<SSequencer> SequencerWidget = WeakSequencerWidget.Pin(); if (!SequencerWidget.IsValid()) { return; } if (USequencerSettings* const SequencerSettings = SequencerWidget->GetSequencerSettings()) { SequencerSettings->SetSelectionDetailsPoppedOut(false); } SequencerWidget->UnregisterSelectionDetailsTab(); if (ensure(SequencerWidget->SelectionDetailsDrawer.IsValid())) { SequencerWidget->RegisterDrawerSection(FSequencer::SelectionDrawerId, SequencerWidget->SelectionDetailsDrawer); } }) [ SelectionDetailsDrawer.IsValid() ? SelectionDetailsDrawer->CreateContentWidget() : SNullWidget::NullWidget ];
4382 Возвращает ToolTab
```

<a id="sym-1090816"></a>

## SSequencer::SpawnSelectionDetailsTab::__anonb353776e4e02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4359 · function

```
SSequencer::SpawnSelectionDetailsTab::__anonb353776e4e02(const TSharedRef<SDockTab> InDockTab)
```

Лямбда AST · строки 4359–4377

```
4358 Захват лямбды — [WeakSequencerWidget]
4360 Объявляет — const TSharedPtr<SSequencer> SequencerWidget = WeakSequencerWidget.Pin();
4361 Если (!SequencerWidget.IsValid())
4363   Завершает вызов без значения
4366 Если (USequencerSettings* const SequencerSettings = SequencerWidget->GetSequencerSettings())
4368   Вызывает SequencerSettings->SetSelectionDetailsPoppedOut(false)
4371 Вызывает SequencerWidget->UnregisterSelectionDetailsTab()
4373 Если (ensure(SequencerWidget->SelectionDetailsDrawer.IsValid()))
4375   Вызывает SequencerWidget->RegisterDrawerSection(FSequencer::SelectionDrawerId, SequencerWidget->SelectionDetailsDrawer)
```

<a id="sym-1090817"></a>

## SSequencer::CloseSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4385 · function

```
void SSequencer::CloseSelectionDetailsTab()
```

AST · строки 4385–4394

```
4387 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
4389   Если (const TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FSequencer::SelectionDetailsTabId))
4391     Вызывает ExistingTab->RequestCloseTab()
```

<a id="sym-1090818"></a>

## SSequencer::GetSidebarSelectionDrawerToolTipText

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4396 · function

```
FText SSequencer::GetSidebarSelectionDrawerToolTipText() const
```

AST · строки 4396–4425

```
4398 Объявляет — const TSharedRef<const FInputChord> DrawerOpenActiveChord = FSequencerCommands::Get().ToggleSidebarSelectionDrawerOpen->GetFirstValidChord();
4399 Объявляет — const TSharedRef<const FInputChord> DrawerDockActiveChord = FSequencerCommands::Get().ToggleSidebarDrawerDock->GetFirstValidChord();
4401 Объявляет — FText ToolTipText = LOCTEXT("SelectionDetailsPanelTooltip", "Open Sequencer selection details panel.");
4403 Если (DrawerOpenActiveChord->IsValidChord() || DrawerDockActiveChord->IsValidChord())
4405   Записывает в ToolTipText значение FText::Format(LOCTEXT("ExtendedSelectionDetailsPanelTooltip", "{0}\n"), ToolTipText)
4408 Если (DrawerOpenActiveChord->IsValidChord())
4410   Записывает в ToolTipText значение FText::Format(LOCTEXT("ExtendedSelectionDrawerOpenDetailsPanelTooltip", "{0}\n" "{1} to toggle the drawer open or closed") , ToolTipText , DrawerOpenActiveChord->GetInputText(true))
4416 Если (DrawerDockActiveChord->IsValidChord())
4418   Записывает в ToolTipText значение FText::Format(LOCTEXT("ExtendedSelectionDrawerDockDetailsPanelTooltip", "{0}\n" "{1} to toggle the drawer docked or undocked") , ToolTipText , DrawerDockActiveChord->GetInputText(true))
4424 Возвращает ToolTipText
```

<a id="sym-1090819"></a>

## SSequencer::GetOutlinerWidth

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4427 · function

```
FOptionalSize SSequencer::GetOutlinerWidth() const
```

AST · строки 4427–4453

```
4430 Объявляет — auto GetCachedLocalSize = [this](FVector2D& OutSize) -> bool { if (OutlinerAndTrackAreaContent.IsValid()) { OutSize = OutlinerAndTrackAreaContent->GetCachedGeometry().GetLocalSize(); return OutSize.X > 0 || OutSize.Y > 0; } return false; };
4440 Объявляет — FVector2D LocalSize = FVector2D::ZeroVector;
4441 Если (GetCachedLocalSize(LocalSize))
4445   Объявляет — const float WorkingWidth = FMath::Max(0.f, TreeViewWidth);
4446   Объявляет — const bool bIsPercent = WorkingWidth > 0.f && WorkingWidth < 1.f;
4447   Объявляет — const float PixelWidth = (LocalSize.X > 0.f && bIsPercent) ? WorkingWidth * LocalSize.X : WorkingWidth;
4448   Возвращает FMath::Clamp<float>(PixelWidth, MinOutlinerWidth, LocalSize.X)
4452 Возвращает FMath::Max<float>(TreeViewWidth, MinOutlinerWidth)
```

<a id="sym-1090820"></a>

## SSequencer::GetOutlinerWidth::__anonb353776e4f02

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4431 · function

```
bool SSequencer::GetOutlinerWidth::__anonb353776e4f02(FVector2D& OutSize)
```

Лямбда AST · строки 4431–4438

```
4430 Захват лямбды — [this]
4432 Если (OutlinerAndTrackAreaContent.IsValid())
4434   Записывает в OutSize значение OutlinerAndTrackAreaContent->GetCachedGeometry().GetLocalSize()
4435   Возвращает OutSize.X > 0 || OutSize.Y > 0
4437 Возвращает false
```

<a id="sym-1090821"></a>

## SSequencer::IsTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4455 · function

```
bool SSequencer::IsTransportControlsVisible() const
```

AST · строки 4455–4459

```
4457 Объявляет — const USequencerSettings* const SequencerSettings = GetSequencerSettings();
4458 Возвращает SequencerSettings && SequencerSettings->ShouldShowTransportControls()
```

<a id="sym-1090822"></a>

## SSequencer::SetTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4461 · function

```
void SSequencer::SetTransportControlsVisible(const bool bInVisible)
```

AST · строки 4461–4496

```
4463 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
4464 Если (!SequencerSettings || SequencerSettings->ShouldShowTransportControls() == bInVisible)
4466   Завершает вызов без значения
4469 Вызывает SequencerSettings->SetShowTransportControls(bInVisible)
4471 Если (bInVisible)
4473   Объявляет — const bool bShouldRestorePoppedOut = SequencerSettings->ShouldRestoreTransportControlsPoppedOut();
4476   Вызывает SequencerSettings->SetTransportControlsPoppedOut(bShouldRestorePoppedOut)
4478   Если (TransportControlsPopoutTab.IsValid())
4480     Вызывает TransportControlsPopoutTab->Popout(bShouldRestorePoppedOut)
4483 Иначе
4486   Если (TransportControlsPopoutTab.IsValid())
4488     Вызывает TransportControlsPopoutTab->Popout(false)
4492   Вызывает SequencerSettings->SetTransportControlsPoppedOut(false)
4495 Вызывает RebuildMainContent()
```

<a id="sym-1090823"></a>

## SSequencer::ToggleTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4498 · function

```
void SSequencer::ToggleTransportControlsVisible()
```

AST · строки 4498–4501

```
4500 Вызывает SetTransportControlsVisible(!IsTransportControlsVisible())
```

<a id="sym-1090824"></a>

## SSequencer::IsTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4503 · function

```
bool SSequencer::IsTransportControlsPoppedOut() const
```

AST · строки 4503–4506

```
4505 Возвращает TransportControlsPopoutTab.IsValid() ? TransportControlsPopoutTab->IsPoppedOut() : false
```

<a id="sym-1090825"></a>

## SSequencer::SetTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4508 · function

```
void SSequencer::SetTransportControlsPoppedOut(const bool bInPoppedOut)
```

AST · строки 4508–4543

```
4510 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
4511 Если (!SequencerSettings)
4513   Завершает вызов без значения
4516 Объявляет — const bool bWasTransportControlsPoppedOut = IsTransportControlsPoppedOut();
4519 Вызывает SequencerSettings->SetTransportControlsPoppedOut(bInPoppedOut)
4520 Вызывает SequencerSettings->SetRestoreTransportControlsPoppedOut(bInPoppedOut)
4522 Если (SequencerSettings->ShouldShowTransportControls() && TransportControlsPopoutTab.IsValid())
4524   Вызывает TransportControlsPopoutTab->Popout(bInPoppedOut)
4527 Если (bInPoppedOut)
4529   Если (!bWasTransportControlsPoppedOut)
4531     Вызывает SetSelectionDetailsPoppedOut(true)
4534 Иначе
4536   Если (bWasTransportControlsPoppedOut)
4538     Вызывает SetSelectionDetailsPoppedOut(false)
4542 Вызывает RebuildMainContent()
```

<a id="sym-1090826"></a>

## SSequencer::ToggleTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4545 · function

```
void SSequencer::ToggleTransportControlsPoppedOut()
```

AST · строки 4545–4551

```
4547 Если (const USequencerSettings* const SequencerSettings = GetSequencerSettings())
4549   Вызывает SetTransportControlsPoppedOut(!SequencerSettings->ShouldRestoreTransportControlsPoppedOut())
```

<a id="sym-1090827"></a>

## SSequencer::GetPopoutTransportControlsVisibility

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4553 · function

```
EVisibility SSequencer::GetPopoutTransportControlsVisibility() const
```

AST · строки 4553–4571

```
4555 Объявляет — const TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
4556 Если (!Sequencer.IsValid())
4558   Возвращает EVisibility::Collapsed
4561 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
4562 Если (!SequencerSettings)
4564   Возвращает EVisibility::Visible
4567 Объявляет — const bool ShowTransportControls = SequencerSettings->ShouldShowTransportControls();
4569 Возвращает UE::Sequencer::IsPopoutTransportControlsVisible(Sequencer.ToSharedRef(), ShowTransportControls) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090828"></a>

## SSequencer::GetSimpleViewTimeline

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4573 · function

```
TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> SSequencer::GetSimpleViewTimeline() const
```

AST · строки 4573–4576

```
4575 Возвращает SimpleViewTimeline
```

<a id="sym-1090829"></a>

## SSequencer::IsSimpleView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4578 · function

```
bool SSequencer::IsSimpleView() const
```

AST · строки 4578–4581

```
4580 Возвращает SimpleViewTimeline.IsValid() ? SimpleViewTimeline->IsInSimpleView() : false
```

<a id="sym-1090830"></a>

## SSequencer::EnableSimpleView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4583 · function

```
void SSequencer::EnableSimpleView(const bool bInEnable)
```

AST · строки 4583–4591

```
4585 Если (SimpleViewTimeline.IsValid())
4587   Вызывает SimpleViewTimeline->EnableSimpleView(bInEnable)
4589   Вызывает RebuildMainContent()
```

<a id="sym-1090831"></a>

## SSequencer::ToggleSimpleView

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4593 · function

```
void SSequencer::ToggleSimpleView()
```

AST · строки 4593–4596

```
4595 Вызывает EnableSimpleView(!IsSimpleView())
```

<a id="sym-1090832"></a>

## SSequencer::ToggleToolBarVisible

Source/Editor/Sequencer/Private/SSequencer.cpp, строка 4598 · function

```
void SSequencer::ToggleToolBarVisible()
```

AST · строки 4598–4606

```
4600 Объявляет — const TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
4601 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.IsValid() ? Sequencer->GetSequencerSettings() : nullptr;
4602 Если (SequencerSettings)
4604   Вызывает SequencerSettings->SetShowSequencerToolbar(!SequencerSettings->GetShowSequencerToolbar())
```

<a id="sym-1090833"></a>

## FSequencerBreadcrumb::FSequencerBreadcrumb

Source/Editor/Sequencer/Private/SSequencer.h, строка 114 · function

```
FSequencerBreadcrumb::FSequencerBreadcrumb(FMovieSceneSequenceIDRef InSequenceID,FText CrumbName)
```

AST · строки 114–117

```
115 Инициализирует — : SequenceID(InSequenceID) , BreadcrumbName(CrumbName)
117 Пустое тело функции.
```

<a id="sym-1090834"></a>

## FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 129 · prototype

```
FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility(TSharedPtr<UE::Sequencer::IOutlinerColumn> InColumn)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090616)

<a id="sym-1090835"></a>

## FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 130 · prototype

```
FSequencerOutlinerColumnVisibility::FSequencerOutlinerColumnVisibility(TSharedPtr<UE::Sequencer::IOutlinerColumn> InColumn,bool bInIsColumnVisible)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090617)

<a id="sym-1090836"></a>

## FSequencerOutlinerColumnVisibility::operator ==

Source/Editor/Sequencer/Private/SSequencer.h, строка 132 · prototype

```
bool FSequencerOutlinerColumnVisibility::operator ==(const FSequencerOutlinerColumnVisibility & InOther) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090618)

<a id="sym-1090837"></a>

## SSequencer::DECLARE_DELEGATE_OneParam

Source/Editor/Sequencer/Private/SSequencer.h, строка 150 · function

```
SSequencer::DECLARE_DELEGATE_OneParam(FOnToggleBoolOption,bool)
```

Границы Ctags · строки 150–152

```
152 Пустое тело функции.
```

<a id="sym-1090838"></a>

## SSequencer::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencer.h, строка 154 · prototype

```
SSequencer::SLATE_ATTRIBUTE(FAnimatedRange,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current view range (seconds)
```

<a id="sym-1090839"></a>

## SSequencer::BindCommands

Source/Editor/Sequencer/Private/SSequencer.h, строка 302 · prototype

```
void SSequencer::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1090840"></a>

## SSequencer::~SSequencer

Source/Editor/Sequencer/Private/SSequencer.h, строка 304 · prototype

```
SSequencer::~SSequencer()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090734)

<a id="sym-1090841"></a>

## SSequencer::AddReferencedObjects

Source/Editor/Sequencer/Private/SSequencer.h, строка 306 · function

```
void SSequencer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1090842"></a>

## SSequencer::GetReferencerName

Source/Editor/Sequencer/Private/SSequencer.h, строка 307 · function

```
FString SSequencer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SSequencer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает TEXT("SSequencer")
```

<a id="sym-1090843"></a>

## SSequencer::SupportsKeyboardFocus

Source/Editor/Sequencer/Private/SSequencer.h, строка 312 · function

```
bool SSequencer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 312–315

```
314 Возвращает true
```

<a id="sym-1090844"></a>

## SSequencer::UpdateLayoutTree

Source/Editor/Sequencer/Private/SSequencer.h, строка 318 · prototype

```
void SSequencer::UpdateLayoutTree()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090737)

Комментарий исходника

```
Updates the layout node tree from movie scene data
```

<a id="sym-1090845"></a>

## SSequencer::RegisterActiveTimerForPlayback

Source/Editor/Sequencer/Private/SSequencer.h, строка 321 · prototype

```
void SSequencer::RegisterActiveTimerForPlayback()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090735)

Комментарий исходника

```
Causes the widget to register an empty active timer that persists until Sequencer playback stops
```

<a id="sym-1090846"></a>

## SSequencer::UpdateBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.h, строка 324 · prototype

```
void SSequencer::UpdateBreadcrumbs()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090739)

Комментарий исходника

```
Updates the breadcrumbs from a change in the shot filter state.
```

<a id="sym-1090847"></a>

## SSequencer::ResetBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.h, строка 325 · prototype

```
void SSequencer::ResetBreadcrumbs()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090740)

<a id="sym-1090848"></a>

## SSequencer::PopBreadcrumb

Source/Editor/Sequencer/Private/SSequencer.h, строка 326 · prototype

```
void SSequencer::PopBreadcrumb()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090741)

<a id="sym-1090849"></a>

## SSequencer::OnSaveMovieSceneClicked

Source/Editor/Sequencer/Private/SSequencer.h, строка 329 · prototype

```
void SSequencer::OnSaveMovieSceneClicked()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090761)

Комментарий исходника

```
Called when the save button is clicked
```

<a id="sym-1090850"></a>

## SSequencer::OnSaveMovieSceneAsClicked

Source/Editor/Sequencer/Private/SSequencer.h, строка 330 · prototype

```
void SSequencer::OnSaveMovieSceneAsClicked()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090762)

<a id="sym-1090851"></a>

## SSequencer::OnCurveEditorVisibilityChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 333 · prototype

```
void SSequencer::OnCurveEditorVisibilityChanged(bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090776)

Комментарий исходника

```
Called when the curve editor is shown or hidden
```

<a id="sym-1090852"></a>

## SSequencer::GetTreeView

Source/Editor/Sequencer/Private/SSequencer.h, строка 336 · prototype

```
TSharedPtr<UE::Sequencer::SOutlinerView> SSequencer::GetTreeView() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090759)

Комментарий исходника

```
Access the tree view for this sequencer
```

<a id="sym-1090853"></a>

## SSequencer::GetPinnedTreeView

Source/Editor/Sequencer/Private/SSequencer.h, строка 339 · prototype

```
TSharedPtr<UE::Sequencer::SOutlinerView> SSequencer::GetPinnedTreeView() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090760)

Комментарий исходника

```
Access the pinned tree view for this sequencer
```

<a id="sym-1090854"></a>

## SSequencer::GetVirtualTrackArea

Source/Editor/Sequencer/Private/SSequencer.h, строка 346 · prototype

```
UE::Sequencer::FVirtualTrackArea SSequencer::GetVirtualTrackArea(const UE::Sequencer::STrackAreaView * InTrackArea=nullptr) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090779)

Комментарий исходника

```
Generate a helper structure that can be used to transform between phsyical space and virtual space in the track area

@param InTrackArea	(optional) The track area to generate helper structure for, if not specified the main track area will be used.
```

<a id="sym-1090855"></a>

## SSequencer::GetTrackAreaWidget

Source/Editor/Sequencer/Private/SSequencer.h, строка 349 · function

```
TSharedPtr<UE::Sequencer::STrackAreaView> SSequencer::GetTrackAreaWidget() const
```

AST · строки 349–349

```
349 Возвращает TrackArea
```

<a id="sym-1090856"></a>

## SSequencer::OpenTickResolutionOptions

Source/Editor/Sequencer/Private/SSequencer.h, строка 351 · prototype

```
void SSequencer::OpenTickResolutionOptions()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090665)

<a id="sym-1090857"></a>

## SSequencer::SetPlayTimeClampedByWorkingRange

Source/Editor/Sequencer/Private/SSequencer.h, строка 354 · prototype

```
void SSequencer::SetPlayTimeClampedByWorkingRange(double Frame)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090790)

Комментарий исходника

```
Sets the play time for the sequence but clamped by the working range. This is useful for cases where we can't clamp via the UI control.
```

<a id="sym-1090858"></a>

## SSequencer::SetPlayTime

Source/Editor/Sequencer/Private/SSequencer.h, строка 357 · prototype

```
void SSequencer::SetPlayTime(double Frame)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090791)

Комментарий исходника

```
Sets the play time for the sequence. Will extend the working range if out of bounds.
```

<a id="sym-1090859"></a>

## SSequencer::NotifyPostChange

Source/Editor/Sequencer/Private/SSequencer.h, строка 363 · prototype

```
void SSequencer::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090666)

<a id="sym-1090860"></a>

## SSequencer::OnDragEnter

Source/Editor/Sequencer/Private/SSequencer.h, строка 370 · prototype

```
void SSequencer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090742)

Комментарий исходника

```
@todo Sequencer Basic drag and drop support. Doesn't belong here most likely.
```

<a id="sym-1090861"></a>

## SSequencer::OnDragLeave

Source/Editor/Sequencer/Private/SSequencer.h, строка 371 · prototype

```
void SSequencer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090743)

<a id="sym-1090862"></a>

## SSequencer::OnDragOver

Source/Editor/Sequencer/Private/SSequencer.h, строка 372 · prototype

```
FReply SSequencer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090744)

<a id="sym-1090863"></a>

## SSequencer::OnDrop

Source/Editor/Sequencer/Private/SSequencer.h, строка 373 · prototype

```
FReply SSequencer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090745)

<a id="sym-1090864"></a>

## SSequencer::OnKeyDown

Source/Editor/Sequencer/Private/SSequencer.h, строка 374 · prototype

```
FReply SSequencer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090746)

<a id="sym-1090865"></a>

## SSequencer::OnFocusChanging

Source/Editor/Sequencer/Private/SSequencer.h, строка 375 · prototype

```
void SSequencer::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090747)

<a id="sym-1090866"></a>

## SSequencer::OnMouseButtonDown

Source/Editor/Sequencer/Private/SSequencer.h, строка 376 · prototype

```
FReply SSequencer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090748)

<a id="sym-1090867"></a>

## SSequencer::OnMouseEnter

Source/Editor/Sequencer/Private/SSequencer.h, строка 377 · prototype

```
void SSequencer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090749)

<a id="sym-1090868"></a>

## SSequencer::OnMouseLeave

Source/Editor/Sequencer/Private/SSequencer.h, строка 378 · prototype

```
void SSequencer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090750)

<a id="sym-1090869"></a>

## SSequencer::ConstructToolBar

Source/Editor/Sequencer/Private/SSequencer.h, строка 384 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructToolBar()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090627)

<a id="sym-1090870"></a>

## SSequencer::ConstructSidebarContent

Source/Editor/Sequencer/Private/SSequencer.h, строка 385 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructSidebarContent()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090639)

<a id="sym-1090871"></a>

## SSequencer::ConstructFilterBarContent

Source/Editor/Sequencer/Private/SSequencer.h, строка 386 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructFilterBarContent()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090642)

<a id="sym-1090872"></a>

## SSequencer::ConstructOutlinerAndTrackArea

Source/Editor/Sequencer/Private/SSequencer.h, строка 387 · prototype

```
TSharedRef<SSplitter> SSequencer::ConstructOutlinerAndTrackArea(const FArguments & InArgs,const FTimeSliderArgs & InTimeSliderArgs)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090643)

<a id="sym-1090873"></a>

## SSequencer::ConstructMainTreeView

Source/Editor/Sequencer/Private/SSequencer.h, строка 388 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructMainTreeView(const TSharedRef<FSequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090649)

<a id="sym-1090874"></a>

## SSequencer::ConstructTransportPanel

Source/Editor/Sequencer/Private/SSequencer.h, строка 389 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructTransportPanel(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090650)

<a id="sym-1090875"></a>

## SSequencer::ConstructTransportControls

Source/Editor/Sequencer/Private/SSequencer.h, строка 390 · prototype

```
TSharedRef<SWidget> SSequencer::ConstructTransportControls(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090656)

<a id="sym-1090876"></a>

## SSequencer::RebuildMainContent

Source/Editor/Sequencer/Private/SSequencer.h, строка 394 · prototype

```
void SSequencer::RebuildMainContent()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090625)

Комментарий исходника

```
Can be called anytime after Construct() to rebuild most of the main content (except for the toolbar).
If the sidebar visibility, sidebar layout orientation, or host capabilities for simple view change, this function must be called.
```

<a id="sym-1090877"></a>

## SSequencer::RebuildFilterBarContent

Source/Editor/Sequencer/Private/SSequencer.h, строка 397 · prototype

```
void SSequencer::RebuildFilterBarContent()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090641)

Комментарий исходника

```
Can be called anytime after Construct() to rebuild most of the main content
```

<a id="sym-1090878"></a>

## SSequencer::RebuildSearchAndFilterRow

Source/Editor/Sequencer/Private/SSequencer.h, строка 398 · prototype

```
void SSequencer::RebuildSearchAndFilterRow()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090811)

<a id="sym-1090879"></a>

## SSequencer::InitializeOutlinerColumns

Source/Editor/Sequencer/Private/SSequencer.h, строка 401 · prototype

```
void SSequencer::InitializeOutlinerColumns()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090670)

Комментарий исходника

```
Initializes outliner column list from settings and SequencerCore
```

<a id="sym-1090880"></a>

## SSequencer::HandleKeySelectionChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 404 · prototype

```
void SSequencer::HandleKeySelectionChanged()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090672)

Комментарий исходника

```
Handles key selection changes.
```

<a id="sym-1090881"></a>

## SSequencer::HandleOutlinerNodeSelectionChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 407 · prototype

```
void SSequencer::HandleOutlinerNodeSelectionChanged()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090673)

Комментарий исходника

```
Handles changes to the selected outliner nodes.
```

<a id="sym-1090882"></a>

## SSequencer::EnsureSlateTickDuringPlayback

Source/Editor/Sequencer/Private/SSequencer.h, строка 410 · prototype

```
EActiveTimerReturnType SSequencer::EnsureSlateTickDuringPlayback(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090736)

Комментарий исходника

```
Empty active timer to ensure Slate ticks during Sequencer playback
```

<a id="sym-1090883"></a>

## SSequencer::GetSequencer

Source/Editor/Sequencer/Private/SSequencer.h, строка 412 · function

```
TWeakPtr<FSequencer> SSequencer::GetSequencer()
```

AST · строки 412–412

```
412 Возвращает SequencerPtr
```

<a id="sym-1090884"></a>

## SSequencer::PopulateToolBar

Source/Editor/Sequencer/Private/SSequencer.h, строка 415 · prototype

```
void SSequencer::PopulateToolBar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090675)

Комментарий исходника

```
Builds the base UToolMenu for Sequencer's toolbar.
```

<a id="sym-1090885"></a>

## SSequencer::RegisterViewOptionsToolMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 418 · prototype

```
void SSequencer::RegisterViewOptionsToolMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090678)

Комментарий исходника

```
Registers the tool menu for Sequencer.MainToolBar.ViewOptions.
```

<a id="sym-1090886"></a>

## SSequencer::MakeToolBar

Source/Editor/Sequencer/Private/SSequencer.h, строка 421 · prototype

```
TSharedRef<SWidget> SSequencer::MakeToolBar()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090674)

Комментарий исходника

```
Makes the toolbar.
```

<a id="sym-1090887"></a>

## SSequencer::MakeAddMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 424 · prototype

```
TSharedRef<SWidget> SSequencer::MakeAddMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090680)

Комментарий исходника

```
Makes the add menu for the toolbar.
```

<a id="sym-1090888"></a>

## SSequencer::MakeActionsMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 427 · prototype

```
TSharedRef<SWidget> SSequencer::MakeActionsMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090681)

Комментарий исходника

```
Makes the actions menu for the toolbar.
```

<a id="sym-1090889"></a>

## SSequencer::MakeViewMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 430 · prototype

```
TSharedRef<SWidget> SSequencer::MakeViewMenu(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090687)

Комментарий исходника

```
Makes the view menu for the toolbar.
```

<a id="sym-1090890"></a>

## SSequencer::PopulateViewOptionMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 433 · prototype

```
void SSequencer::PopulateViewOptionMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090688)

Комментарий исходника

```
Populates the view options menu with the default sequencer entries.
```

<a id="sym-1090891"></a>

## SSequencer::MakePlaybackMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 436 · prototype

```
TSharedRef<SWidget> SSequencer::MakePlaybackMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090709)

Комментарий исходника

```
Makes the plabacky menu for the toolbar.
```

<a id="sym-1090892"></a>

## SSequencer::MakeRenderMovieMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 439 · prototype

```
TSharedRef<SWidget> SSequencer::MakeRenderMovieMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090726)

Комментарий исходника

```
Makes the render movie menu for the toolbar.
```

<a id="sym-1090893"></a>

## SSequencer::MakeSnapMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 442 · prototype

```
TSharedRef<SWidget> SSequencer::MakeSnapMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090731)

Комментарий исходника

```
Makes the snapping menu for the toolbar.
```

<a id="sym-1090894"></a>

## SSequencer::OpenTaggedBindingManager

Source/Editor/Sequencer/Private/SSequencer.h, строка 444 · prototype

```
void SSequencer::OpenTaggedBindingManager()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090692)

<a id="sym-1090895"></a>

## SSequencer::FillAdvancedMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 447 · prototype

```
void SSequencer::FillAdvancedMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090682)

Комментарий исходника

```
Makes the advanced menu for the toolbar.
```

<a id="sym-1090896"></a>

## SSequencer::FillPlaybackSpeedMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 450 · prototype

```
void SSequencer::FillPlaybackSpeedMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090694)

Комментарий исходника

```
Makes the playback speed menu for the toolbar.
```

<a id="sym-1090897"></a>

## SSequencer::FillViewDensityMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 453 · prototype

```
void SSequencer::FillViewDensityMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090698)

Комментарий исходника

```
Makes the view density menu for the toolbar.
```

<a id="sym-1090898"></a>

## SSequencer::FillColumnVisibilityMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 456 · prototype

```
void SSequencer::FillColumnVisibilityMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090701)

Комментарий исходника

```
Makes the column visibility menu for the toolbar.
```

<a id="sym-1090899"></a>

## SSequencer::FillPlayheadScrubbingLimitMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 459 · prototype

```
void SSequencer::FillPlayheadScrubbingLimitMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090706)

Комментарий исходника

```
Makes the playhead scrubbing limit menu for the toolbar.
```

<a id="sym-1090900"></a>

## SSequencer::GetSequencerSettings

Source/Editor/Sequencer/Private/SSequencer.h, строка 462 · prototype

```
USequencerSettings * SSequencer::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090794)

Комментарий исходника

```
Return the current sequencer settings
```

<a id="sym-1090901"></a>

## SSequencer::FillTimeDisplayFormatMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 466 · prototype

```
void SSequencer::FillTimeDisplayFormatMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090707)

Комментарий исходника

```
Makes the time display format menu for the toolbar and the play rate menu.
```

<a id="sym-1090902"></a>

## SSequencer::OpenNodeGroupsManager

Source/Editor/Sequencer/Private/SSequencer.h, строка 468 · prototype

```
void SSequencer::OpenNodeGroupsManager()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090693)

<a id="sym-1090903"></a>

## SSequencer::GetNodeGroupsManager

Source/Editor/Sequencer/Private/SSequencer.h, строка 470 · function

```
TSharedPtr<SSequencerGroupManager> SSequencer::GetNodeGroupsManager() const
```

AST · строки 470–470

```
470 Возвращает NodeGroupManager
```

<a id="sym-1090904"></a>

## SSequencer::MakeTimeRange

Source/Editor/Sequencer/Private/SSequencer.h, строка 474 · prototype

```
TSharedRef<SWidget> SSequencer::MakeTimeRange(const TSharedRef<SWidget> & InnerContent,bool bShowWorkingRange,bool bShowViewRange,bool bShowPlaybackRange)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090732)

Комментарий исходника

```
Makes a time range widget with the specified inner content
```

<a id="sym-1090905"></a>

## SSequencer::GetTopTimeSliderWidget

Source/Editor/Sequencer/Private/SSequencer.h, строка 477 · prototype

```
TSharedPtr<ITimeSlider> SSequencer::GetTopTimeSliderWidget() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090733)

Комментарий исходника

```
Gets the top time sliders widget.
```

<a id="sym-1090906"></a>

## SSequencer::IsReadOnly

Source/Editor/Sequencer/Private/SSequencer.h, строка 479 · prototype

```
bool SSequencer::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090788)

<a id="sym-1090907"></a>

## SSequencer::SetReadOnly

Source/Editor/Sequencer/Private/SSequencer.h, строка 480 · prototype

```
void SSequencer::SetReadOnly(const bool bInReadOnly)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090789)

<a id="sym-1090908"></a>

## SSequencer::GetViewSpacePlaybackRange

Source/Editor/Sequencer/Private/SSequencer.h, строка 484 · prototype

```
TRange<FFrameNumber> SSequencer::GetViewSpacePlaybackRange(TAttribute<TRange<FFrameNumber>> Range) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090667)

<a id="sym-1090909"></a>

## SSequencer::OnViewSpacePlaybackRangeChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 485 · prototype

```
void SSequencer::OnViewSpacePlaybackRangeChanged(TRange<FFrameNumber> NewRange,FOnFrameRangeChanged OnPlaybackRangeChanged)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090668)

<a id="sym-1090910"></a>

## SSequencer::UpdateOutlinerViewColumns

Source/Editor/Sequencer/Private/SSequencer.h, строка 491 · prototype

```
void SSequencer::UpdateOutlinerViewColumns()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090669)

Комментарий исходника

```
Called when any outliner column's visibily is modified.
Updates SequencerSettings and visible outliner columns in Outliner View.
```

<a id="sym-1090911"></a>

## SSequencer::OnTimeSnapIntervalChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 498 · prototype

```
void SSequencer::OnTimeSnapIntervalChanged(float InInterval)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090777)

Комментарий исходника

```
Called when the time snap interval changes.

@param InInterval	The new time snap interval
```

<a id="sym-1090912"></a>

## SSequencer::OnGetValueSnapInterval

Source/Editor/Sequencer/Private/SSequencer.h, строка 503 · prototype

```
float SSequencer::OnGetValueSnapInterval() const
```

Комментарий исходника

```
@return The value of the current value snap interval.
```

<a id="sym-1090913"></a>

## SSequencer::OnValueSnapIntervalChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 510 · prototype

```
void SSequencer::OnValueSnapIntervalChanged(float InInterval)
```

Комментарий исходника

```
Called when the value snap interval changes.

@param InInterval	The new value snap interval
```

<a id="sym-1090914"></a>

## SSequencer::AddFromContentBrowser

Source/Editor/Sequencer/Private/SSequencer.h, строка 512 · prototype

```
void SSequencer::AddFromContentBrowser()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090751)

<a id="sym-1090915"></a>

## SSequencer::CanAddFromContentBrowser

Source/Editor/Sequencer/Private/SSequencer.h, строка 513 · prototype

```
bool SSequencer::CanAddFromContentBrowser() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090752)

<a id="sym-1090916"></a>

## SSequencer::OnAssetsDropped

Source/Editor/Sequencer/Private/SSequencer.h, строка 520 · prototype

```
void SSequencer::OnAssetsDropped(TSharedPtr<FAssetDragDropOp> DragDropOp)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090753)

Комментарий исходника

```
Called when one or more assets are dropped into the widget

@param	DragDropOp	Information about the asset(s) that were dropped
```

<a id="sym-1090917"></a>

## SSequencer::OnClassesDropped

Source/Editor/Sequencer/Private/SSequencer.h, строка 527 · prototype

```
void SSequencer::OnClassesDropped(TSharedPtr<FClassDragDropOp> DragDropOp)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090754)

Комментарий исходника

```
Called when one or more classes are dropped into the widget

@param	DragDropOp	Information about the class(es) that were dropped
```

<a id="sym-1090918"></a>

## SSequencer::OnActorsDropped

Source/Editor/Sequencer/Private/SSequencer.h, строка 534 · prototype

```
void SSequencer::OnActorsDropped(TSharedPtr<FActorDragDropOp> DragDropOp)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090755)

Комментарий исходника

```
Called when one or more actors are dropped into the widget

@param	DragDropOp	Information about the actor(s) that was dropped
```

<a id="sym-1090919"></a>

## SSequencer::OnFolderDropped

Source/Editor/Sequencer/Private/SSequencer.h, строка 541 · prototype

```
void SSequencer::OnFolderDropped(TSharedPtr<FFolderDragDropOp> DragDropOp)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090756)

Комментарий исходника

```
Called when one or more folders are dropped into the widget

@param	DragDropOp	Information about the objects(s) that was dropped
```

<a id="sym-1090920"></a>

## SSequencer::OnCrumbClicked

Source/Editor/Sequencer/Private/SSequencer.h, строка 544 · prototype

```
void SSequencer::OnCrumbClicked(const FSequencerBreadcrumb & Item)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090757)

Комментарий исходника

```
Called when a breadcrumb is clicked on in the sequencer
```

<a id="sym-1090921"></a>

## SSequencer::GetRootAnimationName

Source/Editor/Sequencer/Private/SSequencer.h, строка 547 · prototype

```
FText SSequencer::GetRootAnimationName() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090758)

Комментарий исходника

```
Gets the root movie scene name
```

<a id="sym-1090922"></a>

## SSequencer::GetPinnedAreaMaxHeight

Source/Editor/Sequencer/Private/SSequencer.h, строка 550 · prototype

```
float SSequencer::GetPinnedAreaMaxHeight() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090763)

Комментарий исходника

```
Get the maximum height the pinned track area should be allowed to be..
```

<a id="sym-1090923"></a>

## SSequencer::GetPinnedAreaVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 553 · prototype

```
EVisibility SSequencer::GetPinnedAreaVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090764)

Комментарий исходника

```
Gets whether or not the Pinned track area should be visible.
```

<a id="sym-1090924"></a>

## SSequencer::GetBreadcrumbTextForSection

Source/Editor/Sequencer/Private/SSequencer.h, строка 555 · prototype

```
FText SSequencer::GetBreadcrumbTextForSection(TWeakObjectPtr<UMovieSceneSubSection> SubSection) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090765)

<a id="sym-1090925"></a>

## SSequencer::GetBreadcrumbTextForSequence

Source/Editor/Sequencer/Private/SSequencer.h, строка 556 · prototype

```
FText SSequencer::GetBreadcrumbTextForSequence(TWeakObjectPtr<UMovieSceneSequence> Sequence,bool bIsActive) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090766)

<a id="sym-1090926"></a>

## SSequencer::GetBreadcrumbNavigateVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 559 · prototype

```
EVisibility SSequencer::GetBreadcrumbNavigateVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090767)

Комментарий исходника

```
@return Visibility of the breadcrumb navigation widgets
```

<a id="sym-1090927"></a>

## SSequencer::GetBreadcrumbTrailVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 562 · prototype

```
EVisibility SSequencer::GetBreadcrumbTrailVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090768)

Комментарий исходника

```
Gets whether or not the breadcrumb trail should be visible.
```

<a id="sym-1090928"></a>

## SSequencer::CanNavigateBreadcrumbs

Source/Editor/Sequencer/Private/SSequencer.h, строка 566 · prototype

```
bool SSequencer::CanNavigateBreadcrumbs() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090769)

Комментарий исходника

```
Return whether there are breadcrumbs to navigate.
```

<a id="sym-1090929"></a>

## SSequencer::GetBottomTimeSliderVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 570 · prototype

```
EVisibility SSequencer::GetBottomTimeSliderVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090770)

Комментарий исходника

```
Gets whether or not the bottom time slider should be visible.
```

<a id="sym-1090930"></a>

## SSequencer::GetTimeRangeVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 573 · prototype

```
EVisibility SSequencer::GetTimeRangeVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090771)

Комментарий исходника

```
Gets whether or not the time range should be visible.
```

<a id="sym-1090931"></a>

## SSequencer::GetInfoButtonVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 576 · prototype

```
EVisibility SSequencer::GetInfoButtonVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090772)

Комментарий исходника

```
Gets whether the info button in the playback controls should be visible.
```

<a id="sym-1090932"></a>

## SSequencer::GetShowTickLines

Source/Editor/Sequencer/Private/SSequencer.h, строка 579 · prototype

```
EVisibility SSequencer::GetShowTickLines() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090773)

Комментарий исходника

```
Gets whether the tick lines should be drawn.
```

<a id="sym-1090933"></a>

## SSequencer::GetShowSequencerToolbar

Source/Editor/Sequencer/Private/SSequencer.h, строка 582 · prototype

```
EVisibility SSequencer::GetShowSequencerToolbar() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090774)

Комментарий исходника

```
Gets whether the sequencer toolbar should be displayed
```

<a id="sym-1090934"></a>

## SSequencer::GetTimeDisplayFormat

Source/Editor/Sequencer/Private/SSequencer.h, строка 585 · prototype

```
EFrameNumberDisplayFormats SSequencer::GetTimeDisplayFormat() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090775)

Комментарий исходника

```
What is the preferred display format for time values.
```

<a id="sym-1090935"></a>

## SSequencer::GetSectionPlaybackRangeArgs

Source/Editor/Sequencer/Private/SSequencer.h, строка 588 · prototype

```
FPaintPlaybackRangeArgs SSequencer::GetSectionPlaybackRangeArgs() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090778)

Комментарий исходника

```
Gets paint options for painting the playback range on sequencer
```

<a id="sym-1090936"></a>

## SSequencer::GetDebugVisualizerVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 590 · prototype

```
EVisibility SSequencer::GetDebugVisualizerVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090786)

<a id="sym-1090937"></a>

## SSequencer::GetSpinboxDelta

Source/Editor/Sequencer/Private/SSequencer.h, строка 593 · prototype

```
double SSequencer::GetSpinboxDelta() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090787)

Комментарий исходника

```
Controls how fast Spinboxes change values.
```

<a id="sym-1090938"></a>

## SSequencer::GetIsCurveEditorEnabled

Source/Editor/Sequencer/Private/SSequencer.h, строка 596 · function

```
bool SSequencer::GetIsCurveEditorEnabled() const
```

AST · строки 596–596

```
596 Возвращает !IsReadOnly()
```

<a id="sym-1090939"></a>

## SSequencer::OnPaste

Source/Editor/Sequencer/Private/SSequencer.h, строка 600 · prototype

```
void SSequencer::OnPaste()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090781)

Комментарий исходника

```
On Paste Command
```

<a id="sym-1090940"></a>

## SSequencer::CanPaste

Source/Editor/Sequencer/Private/SSequencer.h, строка 601 · prototype

```
bool SSequencer::CanPaste()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090782)

<a id="sym-1090941"></a>

## SSequencer::DoPaste

Source/Editor/Sequencer/Private/SSequencer.h, строка 607 · prototype

```
bool SSequencer::DoPaste()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090783)

Комментарий исходника

```
Handle Track Paste
@return Whether the paste event was handled
```

<a id="sym-1090942"></a>

## SSequencer::OpenPasteMenu

Source/Editor/Sequencer/Private/SSequencer.h, строка 610 · prototype

```
bool SSequencer::OpenPasteMenu()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090784)

Комментарий исходника

```
Open the paste menu
```

<a id="sym-1090943"></a>

## SSequencer::PasteFromHistory

Source/Editor/Sequencer/Private/SSequencer.h, строка 613 · prototype

```
void SSequencer::PasteFromHistory()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090785)

Комментарий исходника

```
Open the paste from history menu
```

<a id="sym-1090944"></a>

## SSequencer::GeneratePasteArgs

Source/Editor/Sequencer/Private/SSequencer.h, строка 616 · prototype

```
struct:FPasteContextMenuArgs SSequencer::GeneratePasteArgs(FFrameNumber PasteAtTime,TSharedPtr<FMovieSceneClipboard> Clipboard=nullptr)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090780)

Комментарий исходника

```
Generate a paste menu args structure
```

<a id="sym-1090945"></a>

## SSequencer::AddAdditionalPathToSelectionSet

Source/Editor/Sequencer/Private/SSequencer.h, строка 619 · function

```
void SSequencer::AddAdditionalPathToSelectionSet(const FString & Path)
```

Передаёт управление AdditionalSelectionsToAdd.Add с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 619–619

```
619 Вызывает AdditionalSelectionsToAdd.Add(Path)
```

<a id="sym-1090946"></a>

## SSequencer::AddNewNodePathsToIsolate

Source/Editor/Sequencer/Private/SSequencer.h, строка 622 · function

```
void SSequencer::AddNewNodePathsToIsolate(const TSet<FString> & InPaths)
```

Передаёт управление NewNodePathsToIsolate.Append с аргументами InPaths. Сам вызов записан как отдельная инструкция.

AST · строки 622–622

```
622 Вызывает NewNodePathsToIsolate.Append(InPaths)
```

<a id="sym-1090947"></a>

## SSequencer::RequestRenameNode

Source/Editor/Sequencer/Private/SSequencer.h, строка 625 · function

```
void SSequencer::RequestRenameNode(const FString & Path)
```

Выполняет присваивание NodePathToRename из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 625–625

```
625 Записывает в NodePathToRename значение Path
```

<a id="sym-1090948"></a>

## SSequencer::ApplySequencerCustomizations

Source/Editor/Sequencer/Private/SSequencer.h, строка 628 · prototype

```
void SSequencer::ApplySequencerCustomizations(const TArrayView<const FSequencerCustomizationInfo> Customizations)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090792)

Комментарий исходника

```
Applies dynamic sequencer customizations to this editor.
```

<a id="sym-1090949"></a>

## SSequencer::RegisterDrawer

Source/Editor/Sequencer/Private/SSequencer.h, строка 637 · prototype

```
bool SSequencer::RegisterDrawer(FSidebarDrawerConfig && InDrawerConfig)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090795)

Комментарий исходника

```
Registers and displays a new drawer in the sidebar.

@param InDrawerConfig Configuration info for the new drawer

@return True if the new drawer registration was successful.
```

<a id="sym-1090950"></a>

## SSequencer::UnregisterDrawer

Source/Editor/Sequencer/Private/SSequencer.h, строка 646 · prototype

```
bool SSequencer::UnregisterDrawer(const FName InDrawerId)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090796)

Комментарий исходника

```
Unregisters and removes a drawer from the sidebar.

@param InDrawerId Unique drawer Id to unregister

@return True if the drawer removal was successful.
```

<a id="sym-1090951"></a>

## SSequencer::RegisterDrawerSection

Source/Editor/Sequencer/Private/SSequencer.h, строка 656 · prototype

```
bool SSequencer::RegisterDrawerSection(const FName InDrawerId,const TSharedPtr<ISidebarDrawerContent> & InSection)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090797)

Комментарий исходника

```
Registers and displays a new drawer section in the sidebar.

@param InDrawerId Unique drawer Id to register
@param InSection Drawer content interface for the section

@return True if the new drawer section registration was successful.
```

<a id="sym-1090952"></a>

## SSequencer::UnregisterDrawerSection

Source/Editor/Sequencer/Private/SSequencer.h, строка 666 · prototype

```
bool SSequencer::UnregisterDrawerSection(const FName InDrawerId,const FName InSectionId)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090798)

Комментарий исходника

```
Unregisters and removes a drawer section from the sidebar.

@param InDrawerId Unique drawer Id that contains the section to unregister
@param InSectionId Unique drawer section Id to unregister

@return True if the drawer removal was successful.
```

<a id="sym-1090953"></a>

## SSequencer::IsSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 669 · prototype

```
bool SSequencer::IsSidebarVisible() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090800)

Комментарий исходника

```
@return True if the sidebar is being displayed.
```

<a id="sym-1090954"></a>

## SSequencer::SetSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 672 · prototype

```
void SSequencer::SetSidebarVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090801)

Комментарий исходника

```
Set the visibility of the sidebar
```

<a id="sym-1090955"></a>

## SSequencer::ToggleSidebarVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 675 · prototype

```
void SSequencer::ToggleSidebarVisible()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090802)

Комментарий исходника

```
Toggle the visibility of the sidebar.
```

<a id="sym-1090956"></a>

## SSequencer::IsSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 678 · prototype

```
bool SSequencer::IsSelectionDetailsPoppedOut() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090803)

Комментарий исходника

```
@return True if the selection details are popped out of the Sequencer tab to its own tab window.
```

<a id="sym-1090957"></a>

## SSequencer::SetSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 681 · prototype

```
void SSequencer::SetSelectionDetailsPoppedOut(const bool bInPoppedOut)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090804)

Комментарий исходника

```
Set the popped out state of the selection details in the Sequencer tab.
```

<a id="sym-1090958"></a>

## SSequencer::ToggleSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 684 · prototype

```
void SSequencer::ToggleSelectionDetailsPoppedOut()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090805)

Комментарий исходника

```
Toggle the popped out state of the selection details in the Sequencer tab.
```

<a id="sym-1090959"></a>

## SSequencer::ToggleSidebarSelectionDrawerOpen

Source/Editor/Sequencer/Private/SSequencer.h, строка 687 · prototype

```
void SSequencer::ToggleSidebarSelectionDrawerOpen()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090806)

Комментарий исходника

```
Toggles the sidebar "Selection" drawer open or closed.
```

<a id="sym-1090960"></a>

## SSequencer::ToggleSidebarDrawerDock

Source/Editor/Sequencer/Private/SSequencer.h, строка 690 · prototype

```
void SSequencer::ToggleSidebarDrawerDock()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090807)

Комментарий исходника

```
Undocks the docked sidebar drawer if docked or docks the sidebar drawer if there is one open and no currently docked drawer.
```

<a id="sym-1090961"></a>

## SSequencer::EnablePendingFocusOnHovering

Source/Editor/Sequencer/Private/SSequencer.h, строка 693 · prototype

```
void SSequencer::EnablePendingFocusOnHovering(const bool InEnabled)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090808)

Комментарий исходника

```
Enable/disable pending focus in sequencer
```

<a id="sym-1090962"></a>

## SSequencer::GetFilterBar

Source/Editor/Sequencer/Private/SSequencer.h, строка 695 · prototype

```
TSharedPtr<FSequencerFilterBar> SSequencer::GetFilterBar() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090810)

<a id="sym-1090963"></a>

## SSequencer::IsTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 697 · prototype

```
bool SSequencer::IsTransportControlsVisible() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090821)

<a id="sym-1090964"></a>

## SSequencer::SetTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 698 · prototype

```
void SSequencer::SetTransportControlsVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090822)

<a id="sym-1090965"></a>

## SSequencer::ToggleTransportControlsVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 699 · prototype

```
void SSequencer::ToggleTransportControlsVisible()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090823)

<a id="sym-1090966"></a>

## SSequencer::IsTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 701 · prototype

```
bool SSequencer::IsTransportControlsPoppedOut() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090824)

<a id="sym-1090967"></a>

## SSequencer::SetTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 702 · prototype

```
void SSequencer::SetTransportControlsPoppedOut(const bool bInPoppedOut)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090825)

<a id="sym-1090968"></a>

## SSequencer::ToggleTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SSequencer.h, строка 703 · prototype

```
void SSequencer::ToggleTransportControlsPoppedOut()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090826)

<a id="sym-1090969"></a>

## SSequencer::GetTabManager

Source/Editor/Sequencer/Private/SSequencer.h, строка 705 · prototype

```
TSharedPtr<FTabManager> SSequencer::GetTabManager() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090812)

<a id="sym-1090970"></a>

## SSequencer::GetSimpleViewTimeline

Source/Editor/Sequencer/Private/SSequencer.h, строка 707 · prototype

```
TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> SSequencer::GetSimpleViewTimeline() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090828)

<a id="sym-1090971"></a>

## SSequencer::IsSimpleView

Source/Editor/Sequencer/Private/SSequencer.h, строка 708 · prototype

```
bool SSequencer::IsSimpleView() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090829)

<a id="sym-1090972"></a>

## SSequencer::EnableSimpleView

Source/Editor/Sequencer/Private/SSequencer.h, строка 709 · prototype

```
void SSequencer::EnableSimpleView(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090830)

<a id="sym-1090973"></a>

## SSequencer::ToggleSimpleView

Source/Editor/Sequencer/Private/SSequencer.h, строка 710 · prototype

```
void SSequencer::ToggleSimpleView()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090831)

<a id="sym-1090974"></a>

## SSequencer::ToggleToolBarVisible

Source/Editor/Sequencer/Private/SSequencer.h, строка 712 · prototype

```
void SSequencer::ToggleToolBarVisible()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090832)

<a id="sym-1090975"></a>

## SSequencer::EnableCurveEditorPendingFocusOnHovering

Source/Editor/Sequencer/Private/SSequencer.h, строка 720 · prototype

```
void SSequencer::EnableCurveEditorPendingFocusOnHovering(const bool InEnabled) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090809)

Комментарий исходника

```
Enable/disable pending focus in the curve editor
```

<a id="sym-1090976"></a>

## SSequencer::ApplySequencerCustomization

Source/Editor/Sequencer/Private/SSequencer.h, строка 723 · prototype

```
void SSequencer::ApplySequencerCustomization(const FSequencerCustomizationInfo & Customization)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090793)

Комментарий исходника

```
Applies a single customization.
```

<a id="sym-1090977"></a>

## SSequencer::OnSidebarStateChanged

Source/Editor/Sequencer/Private/SSequencer.h, строка 725 · prototype

```
void SSequencer::OnSidebarStateChanged(const FSidebarState & InNewState)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090799)

<a id="sym-1090978"></a>

## SSequencer::RegisterSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.h, строка 727 · prototype

```
void SSequencer::RegisterSelectionDetailsTab()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090813)

<a id="sym-1090979"></a>

## SSequencer::UnregisterSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.h, строка 728 · prototype

```
void SSequencer::UnregisterSelectionDetailsTab()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090814)

<a id="sym-1090980"></a>

## SSequencer::SpawnSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.h, строка 730 · prototype

```
TSharedRef<SDockTab> SSequencer::SpawnSelectionDetailsTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090815)

<a id="sym-1090981"></a>

## SSequencer::CloseSelectionDetailsTab

Source/Editor/Sequencer/Private/SSequencer.h, строка 731 · prototype

```
void SSequencer::CloseSelectionDetailsTab()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090817)

<a id="sym-1090982"></a>

## SSequencer::GetSidebarSelectionDrawerToolTipText

Source/Editor/Sequencer/Private/SSequencer.h, строка 733 · prototype

```
FText SSequencer::GetSidebarSelectionDrawerToolTipText() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090818)

<a id="sym-1090983"></a>

## SSequencer::GetOutlinerWidth

Source/Editor/Sequencer/Private/SSequencer.h, строка 735 · prototype

```
FOptionalSize SSequencer::GetOutlinerWidth() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090819)

<a id="sym-1090984"></a>

## SSequencer::GetPopoutTransportControlsVisibility

Source/Editor/Sequencer/Private/SSequencer.h, строка 737 · prototype

```
EVisibility SSequencer::GetPopoutTransportControlsVisibility() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090827)

<a id="sym-1090985"></a>

## SSequencerDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 25 · function

```
void SSequencerDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

AST · строки 25–39

```
27 Операция — AddSlot() .AutoHeight() [ SNew(SSequencerEvaluationTemplateDebugVisualizer, InSequencer) .ViewRange(InArgs._ViewRange) ]
33 Операция — AddSlot() .AutoHeight() [ SNew(SSequencerEntityComponentSystemDebugVisualizer, InSequencer) .ViewRange(InArgs._ViewRange) ]
```

<a id="sym-1090986"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 43 · function

```
void SSequencerEvaluationTemplateDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

AST · строки 43–49

```
45 Записывает в WeakSequencer значение InSequencer
46 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
47 Записывает в ViewRange значение InArgs._ViewRange
48 Вызывает Refresh()
```

<a id="sym-1090987"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetEvaluationField

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 51 · function

```
const FMovieSceneEvaluationField * SSequencerEvaluationTemplateDebugVisualizer::GetEvaluationField() const
```

AST · строки 51–69

```
53 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
54 Если (!Sequencer.IsValid())
56   Возвращает nullptr
59 Объявляет — UMovieSceneSequence* ActiveSequence = Sequencer->GetFocusedMovieSceneSequence();
60 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = Sequencer->GetEvaluationTemplate().GetCompiledDataManager();
61 Если (ActiveSequence == nullptr || CompiledDataManager == nullptr)
63   Возвращает nullptr
66 Объявляет — const FMovieSceneCompiledDataID FocusedSequenceDataID = CompiledDataManager->GetDataID(ActiveSequence);
67 Объявляет — const FMovieSceneEvaluationField* EvaluationField = CompiledDataManager->FindTrackTemplateField(FocusedSequenceDataID);
68 Возвращает EvaluationField
```

<a id="sym-1090988"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 71 · function

```
void SSequencerEvaluationTemplateDebugVisualizer::Refresh()
```

AST · строки 71–154

```
73 Вызывает Children.Empty()
75 Объявляет — const FMovieSceneEvaluationField* EvaluationField = GetEvaluationField();
76 Если (EvaluationField == nullptr)
78   Завершает вызов без значения
81 Записывает в CachedSignature значение EvaluationField->GetSignature()
83 Объявляет — TArray<int32> SegmentComplexity;
84 Вызывает SegmentComplexity.Reserve(EvaluationField->Size())
87 Объявляет — float AverageComplexity = 0;
88 Объявляет — int32 MaxComplexity = 0;
90 Цикл — for (int32 Index = 0; Index < EvaluationField->Size(); ++Index)
92   Объявляет — const FMovieSceneEvaluationGroup& Group = EvaluationField->GetGroup(Index);
94   Объявляет — int32 Complexity = 0;
95   Перебор — for (const FMovieSceneEvaluationGroupLUTIndex& LUTIndex : Group.LUTIndices)
98     Обновляет Complexity операцией += с 1
100     Обновляет Complexity операцией += с LUTIndex.NumInitPtrs + LUTIndex.NumEvalPtrs
103   Вызывает SegmentComplexity.Add(Complexity)
104   Записывает в MaxComplexity значение FMath::Max(MaxComplexity, Complexity)
105   Обновляет AverageComplexity операцией += с Complexity
108 Обновляет AverageComplexity операцией /= с SegmentComplexity.Num()
110 Объявляет — static const FSlateBrush* SectionBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background");
111 Объявляет — static const FSlateBrush* SectionBackgroundTintBrush = FAppStyle::GetBrush("Sequencer.Section.BackgroundTint");
113 Объявляет — UMovieSceneSequence* ActiveSequence = WeakSequencer.Pin()->GetFocusedMovieSceneSequence();
114 Объявляет — const FFrameRate SequenceResolution = ActiveSequence->GetMovieScene()->GetTickResolution();
116 Цикл — for (int32 Index = 0; Index < EvaluationField->Size(); ++Index)
118   Объявляет — TRange<FFrameNumber> Range = EvaluationField->GetRange(Index);
120   Объявляет — const float Complexity = SegmentComplexity[Index];
122   Объявляет — float Lerp = FMath::Clamp((Complexity - AverageComplexity) / (MaxComplexity - AverageComplexity), 0.f, 1.f) * 0.5f + FMath::Clamp(Complexity / AverageComplexity, 0.f, 1.f) * 0.5f;
126   Объявляет — FLinearColor ComplexityColor = FLinearColor(FMath::Lerp(240.f, 0.f, FMath::Clamp(Lerp, 0.f, 1.f)), 1.f, 1.f, 0.5f).HSVToLinearRGB();
128   Вызывает Children.Add( SNew(SSequencerEvaluationTemplateDebugSlot, Index) .Visibility(this, &SSequencerEvaluationTemplateDebugVisualizer::GetSegmentVisibility, Range / SequenceResolution) .ToolTip( SNew(SToolTip) [ GetTooltipForSegment(Index) ] ) [ SNew(SBorder) .BorderImage(SectionBackgroundBrush) .Padding(FMargin(1.f)) [ SNew(SBorder) .BorderImage(SectionBackgroundTintBrush) .BorderBackgroundColor(ComplexityColor) .ForegroundColor(FLinearColor::Black) [ SNew(STextBlock) .Text(FText::AsNumber(Index)) ] ] ] )
```

<a id="sym-1090989"></a>

## SSequencerEvaluationTemplateDebugVisualizer::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 156 · function

```
FVector2D SSequencerEvaluationTemplateDebugVisualizer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100, 20.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–160

```
159 Возвращает FVector2D(100, 20.f)
```

<a id="sym-1090990"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetSegmentGeometry

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 162 · function

```
FGeometry SSequencerEvaluationTemplateDebugVisualizer::GetSegmentGeometry(const FGeometry & AllottedGeometry,const SSequencerEvaluationTemplateDebugSlot & Slot,const FTimeToPixel & TimeToPixelConverter) const
```

AST · строки 162–182

```
164 Объявляет — const FMovieSceneEvaluationField* EvaluationField = GetEvaluationField();
165 Если (EvaluationField == nullptr || EvaluationField->GetSignature() != CachedSignature)
167   Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform())
170 Объявляет — TRange<FFrameNumber> SegmentRange = EvaluationField->GetRange(Slot.GetSegmentIndex());
172 Объявляет — float PixelStartX = SegmentRange.GetLowerBound().IsOpen() ? 0.f : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteInclusiveLower(SegmentRange));
173 Объявляет — float PixelEndX = SegmentRange.GetUpperBound().IsOpen() ? AllottedGeometry.GetLocalSize().X : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteExclusiveUpper(SegmentRange));
175 Объявляет — const float MinSectionWidth = 0.f;
176 Объявляет — float SectionLength = FMath::Max(MinSectionWidth, PixelEndX - PixelStartX);
178 Возвращает AllottedGeometry.MakeChild( FVector2D(SectionLength, FMath::Max(Slot.GetDesiredSize().Y, 20.f)), FSlateLayoutTransform(FVector2D(PixelStartX, 0)) )
```

<a id="sym-1090991"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetSegmentVisibility

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 184 · function

```
EVisibility SSequencerEvaluationTemplateDebugVisualizer::GetSegmentVisibility(TRange<double> Range) const
```

AST · строки 184–187

```
186 Возвращает ViewRange.Get().Overlaps(Range) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1090992"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetTooltipForSegment

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 189 · function

```
TSharedRef<SWidget> SSequencerEvaluationTemplateDebugVisualizer::GetTooltipForSegment(int32 SegmentIndex) const
```

AST · строки 189–229

```
191 Объявляет — const FMovieSceneEvaluationField* EvaluationField = GetEvaluationField();
192 Если (EvaluationField == nullptr)
194   Возвращает SNullWidget::NullWidget
197 Объявляет — const FMovieSceneEvaluationGroup& Group = EvaluationField->GetGroup(SegmentIndex);
199 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
201 Объявляет — int32 NumInitEntities = 0;
202 Цикл — for (int32 Index = 0; Index < Group.LUTIndices.Num(); ++Index)
204   Операция — VerticalBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("EvalGroupFormat", "Evaluation Group {0}:"), Index)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("EvalTrackFormat", "{0} initialization steps, {1} evaluation steps"), FText::AsNumber(Group.LUTIndices[Index].NumInitPtrs), FText::AsNumber(Group.LUTIndices[Index].NumEvalPtrs) )) ] ]
228 Возвращает VerticalBox
```

<a id="sym-1090993"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Tick

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 231 · function

```
void SSequencerEvaluationTemplateDebugVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 231–244

```
233 Вызывает SPanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
235 Объявляет — const FMovieSceneEvaluationField* EvaluationField = GetEvaluationField();
236 Если (EvaluationField == nullptr)
238   Вызывает Children.Empty()
240 Иначе
240   Если (EvaluationField->GetSignature() != CachedSignature)
242     Вызывает Refresh()
```

<a id="sym-1090994"></a>

## SSequencerEvaluationTemplateDebugVisualizer::OnArrangeChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 246 · function

```
void SSequencerEvaluationTemplateDebugVisualizer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 246–275

```
248 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
249 Объявляет — const UMovieSceneSequence* ActiveSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
251 Если (!ActiveSequence)
253   Завершает вызов без значения
256 Объявляет — FTimeToPixel TimeToPixelConverter = FTimeToPixel(AllottedGeometry, ViewRange.Get(), ActiveSequence->GetMovieScene()->GetTickResolution());
258 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
260   Объявляет — const TSharedRef<SSequencerEvaluationTemplateDebugSlot>& Child = Children[WidgetIndex];
262   Объявляет — EVisibility WidgetVisibility = Child->GetVisibility();
263   Если ( ArrangedChildren.Accepts( WidgetVisibility ) )
265     Объявляет — FGeometry SegmentGeometry = GetSegmentGeometry(AllottedGeometry, *Child, TimeToPixelConverter);
266     Если (SegmentGeometry.GetLocalSize().X >= 1)
268       Вызывает ArrangedChildren.AddWidget( WidgetVisibility, AllottedGeometry.MakeChild(Child, FVector2D(SegmentGeometry.Position), SegmentGeometry.GetLocalSize()) )
```

<a id="sym-1090995"></a>

## GetComponentColor

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 279 · function

```
FLinearColor GetComponentColor(int32 ComponentBitIndex)
```

AST · строки 279–300

```
281 Объявляет — static TArray<FLinearColor> NiceColors;
283 Если (NiceColors.Num() == 0)
285   Объявляет — const int32 MaxComponentTypes = 512;
286   Объявляет — const float OneOverGoldenRatio = 2.f / (1.f + FMath::Sqrt(5.f));
288   Вызывает NiceColors.SetNum(MaxComponentTypes)
289   Объявляет — float CurHue = 0.f;
290   Цикл — for (int32 Idx = 0; Idx < MaxComponentTypes; ++Idx)
292     Записывает в CurHue значение FMath::Fmod(CurHue + OneOverGoldenRatio, 1.f)
293     Объявляет — FLinearColor HSVColor(CurHue * 360.f, 0.8f, 1.f);
294     Записывает в NiceColors[Idx] значение HSVColor.HSVToLinearRGB()
298 Записывает в ComponentBitIndex значение ComponentBitIndex % NiceColors.Num()
299 Возвращает NiceColors[ComponentBitIndex]
```

<a id="sym-1090996"></a>

## SSequencerDebugComponentSlot::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 304 · function

```
SSequencerDebugComponentSlot::SLATE_BEGIN_ARGS(SSequencerDebugComponentSlot)
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-1090997"></a>

## SSequencerDebugComponentSlot::SLATE_DEFAULT_SLOT

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 305 · function

```
SSequencerDebugComponentSlot::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 305–326

```
310 Объявляет — static const FSlateBrush* SectionBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background");
312 Записывает в ComponentBitIndex значение InComponentBitIndex
314 Вызывает SetVAlign(EVerticalAlignment::VAlign_Center)
315 Вызывает SetHAlign(EHorizontalAlignment::HAlign_Center)
316 Вызывает SetBorderImage(SectionBackgroundBrush)
317 Вызывает SetBorderBackgroundColor(GetComponentColor(InComponentBitIndex))
318 Вызывает SetColorAndOpacity(GetComponentColor(InComponentBitIndex))
320 Операция — ChildSlot [ SNew(STextBlock) .Margin(FMargin(2.f, 4.f)) .Text(InComponentName) ]
```

<a id="sym-1090998"></a>

## SSequencerDebugComponentSlot::GetComponentBitIndex

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 328 · function

```
int32 SSequencerDebugComponentSlot::GetComponentBitIndex() const
```

AST · строки 328–328

```
328 Возвращает ComponentBitIndex
```

<a id="sym-1090999"></a>

## SSequencerEntityComponentSystemDebugSlot::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 334 · function

```
void SSequencerEntityComponentSystemDebugSlot::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InWeakSequencer,UMovieSceneSection * InSection)
```

AST · строки 334–359

```
336 Объявляет — static const FSlateBrush* SectionBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background");
338 Записывает в WeakSequencer значение InWeakSequencer
339 Записывает в Section значение InSection
341 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
342 Вызывает SetBorderImage(SectionBackgroundBrush)
344 Объявляет — TSharedRef<SWrapBox> Container = SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() [ SNew(SBorder) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(this, &SSequencerEntityComponentSystemDebugSlot::GetEntityIDText) ] ];
356 Вызывает ChildSlot.AttachWidget(Container)
358 Вызывает Refresh()
```

<a id="sym-1091000"></a>

## SSequencerEntityComponentSystemDebugSlot::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 361 · function

```
void SSequencerEntityComponentSystemDebugSlot::Refresh()
```

AST · строки 361–425

```
363 Объявляет — using namespace UE::MovieScene;
365 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
366 Если (!Sequencer)
368   Завершает вызов без значения
371 Объявляет — TSharedRef<SWrapBox> Container = StaticCastSharedRef<SWrapBox>(ChildSlot.GetWidget());
372 Объявляет — FChildren* ContainerChildren = Container->GetChildren();
374 Записывает в CachedEntityID значение Sequencer->GetEvaluationTemplate().FindEntityFromOwner(Section, 0, Sequencer->GetFocusedTemplateID())
376 Объявляет — UMovieSceneEntitySystemLinker* Linker = Sequencer->GetEvaluationTemplate().GetEntitySystemLinker();
377 Если (CachedEntityID.IsValid())
380   Объявляет — TMap<int32, TSharedRef<SWidget>> PreviousComponentWidgets;
381   Цикл — for (int32 Idx = 1; Idx < ContainerChildren->Num(); ++Idx)
383     Объявляет — TSharedRef<SSequencerDebugComponentSlot> Child = StaticCastSharedRef<SSequencerDebugComponentSlot>(ContainerChildren->GetChildAt(Idx));
384     Вызывает PreviousComponentWidgets.Add(Child->GetComponentBitIndex(), Child)
387   Объявляет — FEntityInfo EntityInfo = Linker->EntityManager.GetEntity(CachedEntityID);
388   Перебор — for (const FComponentHeader& ComponentHeader : EntityInfo.Data.Allocation->GetComponentHeaders())
390     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = Linker->GetComponents()->GetComponentTypeChecked(ComponentHeader.ComponentType);
391     Объявляет — const int32 ComponentBitIndex = ComponentHeader.ComponentType.BitIndex();
393     Если (!PreviousComponentWidgets.Contains(ComponentBitIndex))
395       Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
397         Операция — Container->AddSlot() [ SNew(SSequencerDebugComponentSlot, ComponentBitIndex, FText::FromString(ComponentTypeInfo.DebugInfo->DebugName)) ]
404     Иначе
407       Вызывает PreviousComponentWidgets.Remove(ComponentBitIndex)
412   Перебор — for (auto It : PreviousComponentWidgets)
414     Вызывает Container->RemoveSlot(It.Value)
417 Иначе
420   Цикл с условием — while (ContainerChildren->Num() > 1)
422     Вызывает Container->RemoveSlot(ContainerChildren->GetChildAt(1))
```

