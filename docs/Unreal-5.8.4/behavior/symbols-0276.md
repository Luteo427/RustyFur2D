# Записи 275001–276000

[По модулям](README.md) · [Предыдущий том](symbols-0275.md) · [Следующий том](symbols-0277.md)

<a id="sym-275001"></a>

## UAnimationMixerTrackEditMode::ShouldDrawWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 122 · prototype

```
bool UAnimationMixerTrackEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274952)

<a id="sym-275002"></a>

## UAnimationMixerTrackEditMode::GetWidgetAxisToDraw

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 123 · prototype

```
EAxisList::Type UAnimationMixerTrackEditMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274953)

<a id="sym-275003"></a>

## UAnimationMixerTrackEditMode::GetCustomDrawingCoordinateSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 124 · prototype

```
bool UAnimationMixerTrackEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0275.md#sym-274954)

<a id="sym-275004"></a>

## UAnimationMixerTrackEditMode::GetCustomInputCoordinateSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 125 · prototype

```
bool UAnimationMixerTrackEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0275.md#sym-274955)

<a id="sym-275005"></a>

## UAnimationMixerTrackEditMode::SetSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 127 · prototype

```
void UAnimationMixerTrackEditMode::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274940)

<a id="sym-275006"></a>

## UAnimationMixerTrackEditMode::SetTrailHierarchy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 128 · function

```
void UAnimationMixerTrackEditMode::SetTrailHierarchy(const TSharedPtr<UE::Sequencer::FAnimMixerTrailHierarchy> & InHierarchy)
```

Выполняет присваивание WeakTrailHierarchy из InHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в WeakTrailHierarchy значение InHierarchy
```

<a id="sym-275007"></a>

## UAnimationMixerTrackEditMode::InvalidateAllCachedPoses

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 129 · prototype

```
void UAnimationMixerTrackEditMode::InvalidateAllCachedPoses()
```

[Разбор связанной реализации](symbols-0275.md#sym-274971)

<a id="sym-275008"></a>

## UAnimationMixerTrackEditMode::KeyOffsetChannels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 134 · prototype

```
void UAnimationMixerTrackEditMode::KeyOffsetChannels(UMovieSceneRootMotionSettingsDecoration * Decoration,const FVector & LocationOffset,const FRotator & RotationOffset,FFrameNumber KeyTime,const bool bShouldAutoKey)
```

[Разбор связанной реализации](symbols-0275.md#sym-274967)

Комментарий исходника

```
Key the Location/Rotation channels on the decoration at a specific frame time.
Static so it can be called from trail key editing as well.
```

<a id="sym-275009"></a>

## UAnimationMixerTrackEditMode::GetCachedAnimSpaceAccumulatedRotation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 144 · prototype

```
FQuat UAnimationMixerTrackEditMode::GetCachedAnimSpaceAccumulatedRotation(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274969)

Комментарий исходника

```
Rotation of the accumulated/initial-root transform the section's offset is keyed
relative to, from the last cached pose evaluation. Identity if the section has no
cached pose. Used to map a world drag to the offset.
```

<a id="sym-275010"></a>

## UAnimationMixerTrackEditMode::IsSomethingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 147 · prototype

```
bool UAnimationMixerTrackEditMode::IsSomethingSelected() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274947)

<a id="sym-275011"></a>

## UAnimationMixerTrackEditMode::IsTrailKeySelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 148 · prototype

```
bool UAnimationMixerTrackEditMode::IsTrailKeySelected() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274948)

<a id="sym-275012"></a>

## UAnimationMixerTrackEditMode::BeginDragInternal

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 149 · prototype

```
bool UAnimationMixerTrackEditMode::BeginDragInternal()
```

[Разбор связанной реализации](symbols-0275.md#sym-274957)

<a id="sym-275013"></a>

## UAnimationMixerTrackEditMode::EndDragInternal

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 150 · prototype

```
bool UAnimationMixerTrackEditMode::EndDragInternal()
```

[Разбор связанной реализации](symbols-0275.md#sym-274958)

<a id="sym-275014"></a>

## UAnimationMixerTrackEditMode::InvalidateOffsetCacheForSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 151 · prototype

```
void UAnimationMixerTrackEditMode::InvalidateOffsetCacheForSelection()
```

[Разбор связанной реализации](symbols-0275.md#sym-274959)

<a id="sym-275015"></a>

## UAnimationMixerTrackEditMode::OnSequencerSectionSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 155 · prototype

```
void UAnimationMixerTrackEditMode::OnSequencerSectionSelectionChanged(TArray<UMovieSceneSection * > SelectedSections)
```

[Разбор связанной реализации](symbols-0275.md#sym-274966)

Комментарий исходника

```
Respond to sequencer section selection changes by auto-selecting roots
for sections that have a root motion settings decoration
```

<a id="sym-275016"></a>

## UAnimationMixerTrackEditMode::OnMovieSceneDataChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 157 · prototype

```
void UAnimationMixerTrackEditMode::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-0275.md#sym-274972)

<a id="sym-275017"></a>

## UAnimationMixerTrackEditMode::OnEditorModeIDChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 158 · prototype

```
void UAnimationMixerTrackEditMode::OnEditorModeIDChanged(const FEditorModeID & ModeID,bool bIsEnteringMode)
```

[Разбор связанной реализации](symbols-0275.md#sym-274973)

<a id="sym-275018"></a>

## UAnimationMixerTrackEditMode::EnsureWidgetPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 162 · prototype

```
void UAnimationMixerTrackEditMode::EnsureWidgetPriority()
```

[Разбор связанной реализации](symbols-0275.md#sym-274974)

Комментарий исходника

```
Moves this mode to the end of the active mode list so its widget-location
query is selected first by FEditorModeTools::GetWidgetLocation.
```

<a id="sym-275019"></a>

## UAnimationMixerTrackEditMode::FindSkelMeshForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 165 · prototype

```
USkeletalMeshComponent * UAnimationMixerTrackEditMode::FindSkelMeshForSection(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274965)

Комментарий исходника

```
Find the skeletal mesh component bound to a section's track in the sequencer
```

<a id="sym-275020"></a>

## UAnimationMixerTrackEditMode::GetOrEvaluateSectionPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 181 · prototype

```
FCachedSectionPose & UAnimationMixerTrackEditMode::GetOrEvaluateSectionPose(UMovieSceneSection * Section,UMovieSceneAnimationMixerTrack * MixerTrack,USkeletalMeshComponent * SkelMeshComp,FFrameNumber CurrentFrame)
```

[Разбор связанной реализации](symbols-0275.md#sym-274970)

Комментарий исходника

```
Evaluate or retrieve the cached skeleton pose for a section
```

<a id="sym-275021"></a>

## UE::Sequencer::FLayerWeightDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationEditor.cpp, строка 9 · function

```
UClass * UE::Sequencer::FLayerWeightDecorationEditor::GetDecorationClass() const
```

Возвращает результат UMovieSceneLayerWeightDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UMovieSceneLayerWeightDecoration::StaticClass()
```

<a id="sym-275022"></a>

## UE::Sequencer::FLayerWeightDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationEditor.cpp, строка 14 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::FLayerWeightDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

AST · строки 14–17

```
16 Возвращает MakeShared<FSequencerSection>(Section)
```

<a id="sym-275023"></a>

## UE::Sequencer::FLayerWeightDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationEditor.h, строка 13 · prototype

```
UClass * UE::Sequencer::FLayerWeightDecorationEditor::GetDecorationClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275021)

<a id="sym-275024"></a>

## UE::Sequencer::FLayerWeightDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationEditor.h, строка 15 · prototype

```
TSharedPtr<ISequencerSection> UE::Sequencer::FLayerWeightDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275022)

<a id="sym-275025"></a>

## FLayerWeightDecorationMenuProvider::GetHandledDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.cpp, строка 15 · function

```
UClass * FLayerWeightDecorationMenuProvider::GetHandledDecorationClass() const
```

Возвращает результат UMovieSceneLayerWeightDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UMovieSceneLayerWeightDecoration::StaticClass()
```

<a id="sym-275026"></a>

## FLayerWeightDecorationMenuProvider::PopulateAddDecorationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.cpp, строка 20 · function

```
void FLayerWeightDecorationMenuProvider::PopulateAddDecorationMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 20–29

```
23 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LayerWeightDecoration", "Layer Weight"), LOCTEXT("LayerWeightDecorationTooltip", "Add a keyframeable weight channel to this layer."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Weight"), FUIAction(FExecuteAction::CreateRaw(this, &FLayerWeightDecorationMenuProvider::OnAddLayerWeight, DecorationContainer, InSequencer)) )
```

<a id="sym-275027"></a>

## FLayerWeightDecorationMenuProvider::OnAddLayerWeight

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.cpp, строка 31 · function

```
void FLayerWeightDecorationMenuProvider::OnAddLayerWeight(UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> WeakSequencer)
```

AST · строки 31–65

```
33 Если (!DecorationContainer)
35   Завершает вызов без значения
38 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
39 Если (!Sequencer)
41   Завершает вызов без значения
44 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddLayerWeight", "Add Layer Weight"));
46 Вызывает DecorationContainer->Modify()
48 Объявляет — UMovieSceneLayerWeightDecoration* Decoration = DecorationContainer->GetOrCreateDecoration<UMovieSceneLayerWeightDecoration>();
49 Если (!Decoration)
51   Завершает вызов без значения
54 Вызывает Decoration->Modify()
56 Объявляет — UMovieSceneSection* NewSection = Decoration->CreateNewSection();
57 Если (!NewSection)
59   Завершает вызов без значения
62 Вызывает Decoration->AddSection(NewSection)
64 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275028"></a>

## FLayerWeightDecorationMenuProvider::GetHandledDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.h, строка 14 · prototype

```
UClass * FLayerWeightDecorationMenuProvider::GetHandledDecorationClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275025)

<a id="sym-275029"></a>

## FLayerWeightDecorationMenuProvider::PopulateAddDecorationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.h, строка 15 · prototype

```
void FLayerWeightDecorationMenuProvider::PopulateAddDecorationMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275026)

<a id="sym-275030"></a>

## FLayerWeightDecorationMenuProvider::GetDecorationMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.h, строка 16 · function

```
int32 FLayerWeightDecorationMenuProvider::GetDecorationMenuPriority() const
```

AST · строки 16–16

```
16 Возвращает 50
```

<a id="sym-275031"></a>

## FLayerWeightDecorationMenuProvider::OnAddLayerWeight

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/LayerWeightDecorationMenuProvider.h, строка 20 · prototype

```
void FLayerWeightDecorationMenuProvider::OnAddLayerWeight(UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> WeakSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275027)

<a id="sym-275032"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 59 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FAnimationMixerLayerModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-275033"></a>

## UE::Sequencer::SortSectionsForDisplay

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 65 · function

```
void UE::Sequencer::SortSectionsForDisplay(TArray<UMovieSceneSection * > & Sections)
```

AST · строки 65–124

```
68 Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> Transitions;
69 Объявляет — TArray<UMovieSceneSection*> RegularSections;
71 Перебор — for (UMovieSceneSection* Section : Sections)
73   Если (UMovieSceneAnimTransitionSectionBase* Transition = Cast<UMovieSceneAnimTransitionSectionBase>(Section))
75     Вызывает Transitions.Add(Transition)
77   Иначе
77     Если (Section)
79       Вызывает RegularSections.Add(Section)
84 Вызывает RegularSections.Sort([](const UMovieSceneSection& A, const UMovieSceneSection& B) { if (!A.HasStartFrame() && !B.HasStartFrame()) { return false; } if (!A.HasStartFrame()) { return true; } if (!B.HasStartFrame()) { return false; } return A.GetInclusiveStartFrame() < B.GetInclusiveStartFrame(); })
102 Вызывает Sections.Empty(RegularSections.Num() + Transitions.Num())
104 Перебор — for (UMovieSceneSection* Section : RegularSections)
106   Вызывает Sections.Add(Section)
109   Цикл — for (int32 i = Transitions.Num() - 1; i >= 0; --i)
111     Если (Transitions[i]->FromSection == Section)
113       Вызывает Sections.Add(Transitions[i])
114       Вызывает Transitions.RemoveAt(i)
120 Перебор — for (UMovieSceneAnimTransitionSectionBase* Transition : Transitions)
122   Вызывает Sections.Add(Transition)
```

<a id="sym-275034"></a>

## UE::Sequencer::SortSectionsForDisplay::__anon0c9ef7eb0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 85 · function

```
UE::Sequencer::SortSectionsForDisplay::__anon0c9ef7eb0102(const UMovieSceneSection& A, const UMovieSceneSection& B)
```

Лямбда AST · строки 85–99

```
84 Захват лямбды — []
86 Если (!A.HasStartFrame() && !B.HasStartFrame())
88   Возвращает false
90 Если (!A.HasStartFrame())
92   Возвращает true
94 Если (!B.HasStartFrame())
96   Возвращает false
98 Возвращает A.GetInclusiveStartFrame() < B.GetInclusiveStartFrame()
```

<a id="sym-275035"></a>

## UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 126 · function

```
UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel(UMovieSceneAnimationMixerTrack * InParentTrack,UMovieSceneAnimationMixerLayer * InLayer)
```

AST · строки 126–132

```
127 Инициализирует — : WeakParentTrack(InParentTrack) , WeakLayer(InLayer)
130 Вызывает RegisterChildList(&SectionList)
131 Вызывает RegisterChildList(&TopLevelChannelList)
```

<a id="sym-275036"></a>

## UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 134 · function

```
UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel(UMovieSceneAnimationMixerTrack * InParentTrack,UMovieSceneAnimationMixerLayer * InLayer,UMovieSceneTrack * InChildTrack)
```

AST · строки 134–141

```
135 Инициализирует — : WeakParentTrack(InParentTrack) , WeakLayer(InLayer) , WeakChildTrack(InChildTrack)
139 Вызывает RegisterChildList(&SectionList)
140 Вызывает RegisterChildList(&TopLevelChannelList)
```

<a id="sym-275037"></a>

## UE::Sequencer::FAnimationMixerLayerModel::~FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 143 · function

```
UE::Sequencer::FAnimationMixerLayerModel::~FAnimationMixerLayerModel()
```

AST · строки 143–154

```
145 Если (ChildTrackChangedHandle.IsValid() && WeakChildTrack.IsValid())
147   Вызывает WeakChildTrack.Get()->OnSignatureChanged().Remove(ChildTrackChangedHandle)
150 Если (LayerChangedHandle.IsValid() && WeakLayer.IsValid())
152   Вызывает WeakLayer.Get()->OnSignatureChanged().Remove(LayerChangedHandle)
```

<a id="sym-275038"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnChildTrackChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 156 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::OnChildTrackChanged()
```

AST · строки 156–184

```
158 Объявляет — UMovieSceneTrack* ChildTrack = WeakChildTrack.Get();
159 Если (!ChildTrack)
161   Завершает вызов без значения
164 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
165 Если (!SequenceModel)
167   Завершает вызов без значения
170 Если (FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>())
172   Объявляет — UMovieSceneAnimationMixerTrack* ParentTrack = WeakParentTrack.Get();
173   Если (ParentTrack)
175     Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
176     Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
177     Вызывает DecorationModelStorage->SyncDecorationModels(ChildTrack, ParentTrack, OutlinerChildren, SequencerPtr.Get())
183 Вызывает RefreshLayout(false)
```

<a id="sym-275039"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnLayerChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 186 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::OnLayerChanged()
```

Передаёт управление RefreshLayout с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 186–192

```
191 Вызывает RefreshLayout(false)
```

<a id="sym-275040"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnConstruct

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 194 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::OnConstruct()
```

AST · строки 194–227

```
197 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
198 Если (SequenceModel)
200   Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
201   Если (Sequencer)
203     Если (WeakChildTrack.IsValid())
205       Записывает в TrackEditor значение Sequencer->GetTrackEditor(WeakChildTrack.Get())
209       Объявляет — UMovieSceneTrack* ChildTrack = WeakChildTrack.Get();
210       Записывает в ChildTrackChangedHandle значение ChildTrack->OnSignatureChanged().AddSP( this, &FAnimationMixerLayerModel::OnChildTrackChanged)
213     Иначе
213       Если (WeakParentTrack.IsValid())
215         Записывает в TrackEditor значение Sequencer->GetTrackEditor(WeakParentTrack.Get())
220     Если (UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get())
222       Записывает в LayerChangedHandle значение Layer->OnSignatureChanged().AddSP( this, &FAnimationMixerLayerModel::OnLayerChanged)
```

<a id="sym-275041"></a>

## UE::Sequencer::FAnimationMixerLayerModel::RefreshLayout

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 229 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::RefreshLayout(bool bChildrenNeedLayout)
```

AST · строки 229–441

```
231 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
232 Если (!SequenceModel)
234   Завершает вызов без значения
237 Объявляет — FGuid ObjectBinding;
238 Если (TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = FindAncestorOfType<IObjectBindingExtension>())
240   Записывает в ObjectBinding значение ObjectBindingExtension->GetObjectGuid()
243 Объявляет — UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get();
244 Если (!Layer)
246   Завершает вызов без значения
249 Объявляет — FSectionModelStorageExtension* SectionModelStorage = SequenceModel->CastDynamic<FSectionModelStorageExtension>();
250 Если (!SectionModelStorage)
252   Завершает вызов без значения
256 Если (WeakChildTrack.IsValid())
258   Объявляет — UMovieSceneTrack* ChildTrack = WeakChildTrack.Get();
259   Если (!ChildTrack)
261     Завершает вызов без значения
265   Объявляет — FTrackModelStorageExtension* TrackModelStorage = SequenceModel->CastDynamic<FTrackModelStorageExtension>();
266   Если (TrackModelStorage)
268     Объявляет — TViewModelPtr<ITrackExtension> TrackExtension = CastViewModel<ITrackExtension>(AsShared());
269     Вызывает TrackModelStorage->RegisterTrackExtensionForTrack(ChildTrack, TrackExtension)
273   Объявляет — TBitArray<> PopulatedRows;
275   Перебор — for (UMovieSceneSection* Section : ChildTrack->GetAllSections())
277     Если (Section)
279       Объявляет — const int32 RowIndex = Section->GetRowIndex();
280       Вызывает PopulatedRows.PadToNum(RowIndex + 1, false)
281       Записывает в PopulatedRows[RowIndex] значение true
285   Объявляет — const int32 NumRows = PopulatedRows.CountSetBits();
288   Если (PreviousLayoutNumRows.IsSet() && PreviousLayoutNumRows.GetValue() != NumRows)
290     Записывает в bChildrenNeedLayout значение true
292   Записывает в PreviousLayoutNumRows значение NumRows
294   Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
295   Объявляет — FViewModelChildren SectionChildren = GetChildrenForList(&SectionList);
296   Объявляет — FViewModelChildren TopLevelChannelChildren = GetTopLevelChannels();
298   Если (NumRows == 0)
301     Вызывает OutlinerChildren.Empty()
302     Вызывает SectionChildren.Empty()
303     Вызывает TopLevelChannelChildren.Empty()
304     Записывает в PreviousLayoutNumSections значение 0
305     Завершает вызов без значения
307   Иначе
307     Если (NumRows == 1)
310       Объявляет — TArray<UMovieSceneSection*> AllSections = ChildTrack->GetAllSections();
313       Объявляет — bool bCreateOutliners = GetSavedExpansionState();
316       Если (bChildrenNeedLayout)
318         Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
319         Вызывает GetTopLevelChannels().MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
322       Вызывает AnimationMixerHelpers::LayoutSections( AllSections, ChildTrack, AsShared(), OutlinerChildren, SectionChildren, SectionModelStorage, TrackEditor, ObjectBinding, bCreateOutliners, bChildrenNeedLayout, PreviousLayoutNumSections)
335       Записывает в PreviousLayoutNumSections значение AllSections.Num()
337     Иначе
340       Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
341       Вызывает SectionChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
342       Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
343       Вызывает TopLevelChannelChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
345       Объявляет — FTrackRowModelStorageExtension* TrackRowModelStorage = SequenceModel->CastDynamic<FTrackRowModelStorageExtension>();
346       Если (!TrackRowModelStorage)
348         Завершает вызов без значения
352       Объявляет — TSharedPtr<FTrackRowModel> LastTrackRowModel;
353       Цикл — for (TConstSetBitIterator<> It(PopulatedRows); It; ++It)
355         Объявляет — const int32 RowIndex = It.GetIndex();
356         Объявляет — bool bRowNeedsLayout = bChildrenNeedLayout;
358         Объявляет — TSharedPtr<FTrackRowModel> TrackRowModel = TrackRowModelStorage->FindModelForTrackRow(ChildTrack, RowIndex);
359         Если (!TrackRowModel)
361           Записывает в TrackRowModel значение TrackRowModelStorage->CreateModelForTrackRow(ChildTrack, RowIndex, AsShared())
362           Записывает в bRowNeedsLayout значение true
365         Если (ensure(TrackRowModel))
367           Вызывает OutlinerChildren.InsertChild(TrackRowModel, LastTrackRowModel)
368           Записывает в LastTrackRowModel значение TrackRowModel
369           Вызывает TrackRowModel->RefreshLayout(bRowNeedsLayout)
374       Записывает в PreviousLayoutNumSections значение ChildTrack->GetAllSections().Num()
380   Если (FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>())
382     Объявляет — UMovieSceneAnimationMixerTrack* ParentTrack = WeakParentTrack.Get();
383     Если (ParentTrack)
385       Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
386       Вызывает DecorationModelStorage->SyncDecorationModels(ChildTrack, ParentTrack, OutlinerChildren, SequencerPtr.Get())
387       Вызывает DecorationModelStorage->SyncDecorationModels(Layer, ParentTrack, OutlinerChildren, SequencerPtr.Get())
392 Иначе
394   Объявляет — UMovieSceneAnimationMixerTrack* ParentTrack = WeakParentTrack.Get();
395   Если (ParentTrack)
398     Объявляет — TArray<UMovieSceneSection*> LayerSections = Layer->GetSections();
401     Вызывает SortSectionsForDisplay(LayerSections)
405     Объявляет — bool bCreateOutliners = GetSavedExpansionState();
408     Если (bChildrenNeedLayout)
410       Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
411       Вызывает GetTopLevelChannels().MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
414     Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
415     Объявляет — FViewModelChildren SectionChildren = GetChildrenForList(&SectionList);
417     Вызывает AnimationMixerHelpers::LayoutSections( LayerSections, ParentTrack, AsShared(), OutlinerChildren, SectionChildren, SectionModelStorage, TrackEditor, ObjectBinding, bCreateOutliners, bChildrenNeedLayout, PreviousLayoutNumSections)
430     Записывает в PreviousLayoutNumSections значение LayerSections.Num()
434     Если (FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>())
436       Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
437       Вызывает DecorationModelStorage->SyncDecorationModels(Layer, ParentTrack, OutlinerChildren, SequencerPtr.Get())
```

<a id="sym-275042"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 447 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::GetTrack() const
```

AST · строки 447–451

```
450 Возвращает WeakChildTrack.IsValid() ? WeakChildTrack.Get() : GetParentTrack()
```

<a id="sym-275043"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 453 · function

```
TSharedPtr<ISequencerTrackEditor> UE::Sequencer::FAnimationMixerLayerModel::GetTrackEditor() const
```

AST · строки 453–456

```
455 Возвращает TrackEditor
```

<a id="sym-275044"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 461 · function

```
int32 UE::Sequencer::FAnimationMixerLayerModel::GetRowIndex() const
```

AST · строки 461–473

```
463 Объявляет — UMovieSceneAnimationMixerTrack* ParentTrack = WeakParentTrack.Get();
464 Объявляет — UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get();
466 Если (ParentTrack && Layer)
468   Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = ParentTrack->GetLayers();
469   Возвращает Layers.IndexOfByKey(Layer)
472 Возвращает 0
```

<a id="sym-275045"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 475 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::SetRowIndex(int32 InRowIndex)
```

AST · строки 475–559

```
477 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = GetParentMixerTrack();
478 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetLayer();
479 Если (!MixerTrack || !Layer)
481   Возвращает false
484 Объявляет — TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = const_cast<TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>&>(MixerTrack->GetLayers());
487 Объявляет — int32 CurrentIndex = Layers.IndexOfByKey(Layer);
488 Если (CurrentIndex == INDEX_NONE || CurrentIndex == InRowIndex)
490   Возвращает false
494 Если (InRowIndex < 0 || InRowIndex >= Layers.Num())
496   Возвращает false
499 Вызывает MixerTrack->Modify()
503 Объявляет — TArray<int32> OldIndices;
504 Вызывает OldIndices.SetNum(Layers.Num())
505 Цикл — for (int32 Index = 0; Index < Layers.Num(); ++Index)
507   Записывает в OldIndices[Index] значение Index
511 Вызывает Layers.RemoveAt(CurrentIndex)
512 Вызывает Layers.Insert(Layer, InRowIndex)
515 Вызывает OldIndices.RemoveAt(CurrentIndex)
516 Вызывает OldIndices.Insert(CurrentIndex, InRowIndex)
519 Объявляет — TMap<int32, int32> NewToOldRowIndices;
520 Цикл — for (int32 NewIndex = 0; NewIndex < OldIndices.Num(); ++NewIndex)
522   Вызывает NewToOldRowIndices.Add(NewIndex, OldIndices[NewIndex])
526 Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
528   Объявляет — UMovieSceneAnimationMixerLayer* LayerToUpdate = Layers[LayerIndex];
529   Если (!LayerToUpdate)
531     Переходит к следующей итерации — continue;
535   Если (LayerToUpdate->HasChildTrack())
537     Объявляет — UMovieSceneTrack* ChildTrack = LayerToUpdate->GetChildTrack();
538     Если (ChildTrack)
540       Вызывает MixerTrack->SetChildTrackRow(ChildTrack, LayerIndex)
545   Перебор — for (UMovieSceneSection* Section : LayerToUpdate->GetSections())
547     Если (Section)
549       Вызывает Section->Modify()
550       Вызывает Section->SetRowIndex(LayerIndex)
556 Вызывает MixerTrack->OnRowIndicesChanged(NewToOldRowIndices)
558 Возвращает true
```

<a id="sym-275046"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetParentTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 561 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::GetParentTrack() const
```

Возвращает результат WeakParentTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает WeakParentTrack.Get()
```

<a id="sym-275047"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSectionModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 570 · function

```
FViewModelChildren UE::Sequencer::FAnimationMixerLayerModel::GetSectionModels()
```

Возвращает результат GetChildrenForList с аргументами &SectionList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает GetChildrenForList(&SectionList)
```

<a id="sym-275048"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChannels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 579 · function

```
FViewModelChildren UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChannels()
```

Возвращает результат GetChildrenForList с аргументами &TopLevelChannelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает GetChildrenForList(&TopLevelChannelList)
```

<a id="sym-275049"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetOutlinerSizing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 588 · function

```
FOutlinerSizing UE::Sequencer::FAnimationMixerLayerModel::GetOutlinerSizing() const
```

AST · строки 588–600

```
590 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
591 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
592 Объявляет — const float SectionAreaDefaultHeight = 27.0f;
593 Объявляет — float Height = Density.UniformHeight.Get(SectionAreaDefaultHeight);
594 Если (auto It = SectionList.Iterate<FSectionModel>(); It)
596   Объявляет — TSharedPtr<FSectionModel> Section = *It;
597   Записывает в Height значение Section->GetSectionInterface()->GetSectionHeight(Density)
599 Возвращает FOutlinerSizing(Height)
```

<a id="sym-275050"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CreateOutlinerViewForColumn

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 602 · function

```
TSharedPtr<SWidget> UE::Sequencer::FAnimationMixerLayerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 602–627

```
604 Если (TrackEditor)
608   Если (InColumnName == FCommonOutlinerNames::Add && WeakChildTrack.IsValid() && WeakParentTrack.IsValid())
610     Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
611     Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
612     Если (Sequencer)
614       Объявляет — TSharedPtr<ISequencerTrackEditor> MixerTrackEditor = Sequencer->GetTrackEditor(WeakParentTrack.Get());
615       Если (MixerTrackEditor)
617         Объявляет — FBuildColumnWidgetParams Params(SharedThis(this), InParams);
618         Возвращает MixerTrackEditor->BuildOutlinerColumnWidget(Params, InColumnName)
623   Объявляет — FBuildColumnWidgetParams Params(SharedThis(this), InParams);
624   Возвращает TrackEditor->BuildOutlinerColumnWidget(Params, InColumnName)
626 Возвращает nullptr
```

<a id="sym-275051"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelFont

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 629 · function

```
FSlateFontInfo UE::Sequencer::FAnimationMixerLayerModel::GetLabelFont() const
```

AST · строки 629–653

```
631 Объявляет — bool bAllAnimated = false;
632 Объявляет — TViewModelPtr<FChannelGroupModel> TopLevelChannel = TopLevelChannelList.GetHead().ImplicitCast();
633 Если (TopLevelChannel)
635   Перебор — for (const TViewModelPtr<FChannelModel>& ChannelModel : TopLevelChannel->GetDescendantsOfType<FChannelModel>())
637     Объявляет — FMovieSceneChannel* Channel = ChannelModel->GetChannel();
638     Если (!Channel || Channel->GetNumKeys() == 0)
640       Возвращает FOutlinerItemModel::GetLabelFont()
642     Иначе
644       Записывает в bAllAnimated значение true
647   Если (bAllAnimated == true)
649     Возвращает FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont")
652 Возвращает FOutlinerItemModel::GetLabelFont()
```

<a id="sym-275052"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 655 · function

```
const FSlateBrush * UE::Sequencer::FAnimationMixerLayerModel::GetIconBrush() const
```

AST · строки 655–658

```
657 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.MixLayer")
```

<a id="sym-275053"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 660 · function

```
FText UE::Sequencer::FAnimationMixerLayerModel::GetLabel() const
```

AST · строки 660–667

```
662 Если (UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get())
664   Возвращает Layer->GetDisplayName()
666 Возвращает FText::GetEmpty()
```

<a id="sym-275054"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelColor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 669 · function

```
FSlateColor UE::Sequencer::FAnimationMixerLayerModel::GetLabelColor() const
```

AST · строки 669–700

```
671 Объявляет — UMovieSceneTrack* Track = GetTrack();
672 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
673 Если (!Track || !SequenceModel)
675   Возвращает FSlateColor::UseForeground()
678 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
679 Если (!Sequencer)
681   Возвращает FSlateColor::UseForeground()
683 Объявляет — FMovieSceneLabelParams LabelParams;
684 Записывает в LabelParams.bIsDimmed значение IsDimmed()
685 Записывает в LabelParams.Player значение Sequencer.Get()
686 Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
687 Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
689   Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
693   Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
694   Если (BoundObjects.Num() == 0)
696     Возвращает ObjectBindingModel->GetLabelColor()
699 Возвращает Track->GetLabelColor(LabelParams)
```

<a id="sym-275055"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelToolTipText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 702 · function

```
FText UE::Sequencer::FAnimationMixerLayerModel::GetLabelToolTipText() const
```

AST · строки 702–729

```
704 Объявляет — UMovieSceneTrack* Track = GetTrack();
705 Если (!Track)
707   Возвращает FText()
710 Объявляет — FMovieSceneLabelParams LabelParams;
711 Записывает в LabelParams.bIsDimmed значение IsDimmed()
712 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
714   Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
716     Записывает в LabelParams.SequenceID значение SequenceModel->GetSequenceID()
717     Записывает в LabelParams.Player значение SequencerModel->GetSequencer().Get()
718     Если (LabelParams.Player)
720       Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
722         Записывает в LabelParams.BindingID значение ObjectBindingModel->GetObjectGuid()
724       Возвращает Track->GetDisplayNameToolTipText(LabelParams)
728 Возвращает FText()
```

<a id="sym-275056"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsDimmed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 731 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsDimmed() const
```

AST · строки 731–778

```
733 Объявляет — UMovieSceneTrack* Track = GetTrack();
735 Если (Track)
737   Если (Track->IsRowEvalDisabled(GetRowIndex()))
739     Возвращает true
742   Объявляет — FGuid BindingID;
743   Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
744   Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
746     Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
749   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
751     Записывает в SequenceID значение SequenceModel->GetSequenceID()
753     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
755       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
757         Если (TrackRowMetadata->ConditionContainer.Condition)
759           Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, TrackRowMetadata->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
761             Возвращает true
766       Если (Track->ConditionContainer.Condition)
768         Если (!MovieSceneHelpers::EvaluateSequenceCondition(BindingID, SequenceID, Track->ConditionContainer.Condition, Track, SequencerModel->GetSequencer()->GetSharedPlaybackState()))
770           Возвращает true
777 Возвращает FOutlinerItemModel::IsDimmed()
```

<a id="sym-275057"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsResizable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 784 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsResizable() const
```

AST · строки 784–788

```
786 Объявляет — UMovieSceneTrack* Track = GetTrack();
787 Возвращает Track && TrackEditor->IsResizable(Track)
```

<a id="sym-275058"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Resize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 790 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::Resize(float NewSize)
```

AST · строки 790–798

```
792 Объявляет — UMovieSceneTrack* Track = GetTrack();
794 Если (Track && TrackEditor->IsResizable(Track))
796   Вызывает TrackEditor->Resize(NewSize, Track)
```

<a id="sym-275059"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLockState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 804 · function

```
ELockableLockState UE::Sequencer::FAnimationMixerLayerModel::GetLockState() const
```

AST · строки 804–825

```
806 Объявляет — int32 NumSections = 0;
807 Объявляет — int32 NumLockedSections = 0;
809 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
811   Операция — ++NumSections
813   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
814   Если (SectionObject && SectionObject->IsLocked())
816     Операция — ++NumLockedSections
820 Если (NumSections == 0 || NumLockedSections == 0)
822   Возвращает ELockableLockState::None
824 Возвращает NumLockedSections == NumSections ? ELockableLockState::Locked : ELockableLockState::PartiallyLocked
```

<a id="sym-275060"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsLocked

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 827 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsLocked(bool bInIsLocked)
```

AST · строки 827–838

```
829 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionList.Iterate<FSectionModel>())
831   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
832   Если (SectionObject)
834     Вызывает SectionObject->Modify()
835     Вызывает SectionObject->SetIsLocked(bInIsLocked)
```

<a id="sym-275061"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetCondition

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 844 · function

```
const UMovieSceneCondition * UE::Sequencer::FAnimationMixerLayerModel::GetCondition() const
```

AST · строки 844–875

```
846 Если (UMovieSceneTrack* ChildTrack = GetChildTrack())
849   Если (ChildTrack->ConditionContainer.Condition)
851     Возвращает ChildTrack->ConditionContainer.Condition
854   Если (ChildTrack->SupportsMultipleRows() && ChildTrack->GetMaxRowIndex() == 0)
856     Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = ChildTrack->FindTrackRowMetadata(0))
858       Если (TrackRowMetadata->ConditionContainer.Condition)
860         Возвращает TrackRowMetadata->ConditionContainer.Condition
866 Если (UMovieSceneTrack* Track = GetTrack())
868   Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
870     Возвращает TrackRowMetadata->ConditionContainer.Condition
874 Возвращает nullptr
```

<a id="sym-275062"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetConditionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 877 · function

```
EConditionableConditionState UE::Sequencer::FAnimationMixerLayerModel::GetConditionState() const
```

AST · строки 877–964

```
879 Объявляет — UMovieSceneTrack* ParentTrack = GetParentTrack();
880 Объявляет — UMovieSceneTrack* ChildTrack = GetChildTrack();
882 Если (ParentTrack)
884   Объявляет — FGuid BindingID;
885   Объявляет — FMovieSceneSequenceID SequenceID = MovieSceneSequenceID::Root;
886   Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
888     Записывает в BindingID значение ObjectBindingModel->GetObjectGuid()
891   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
893     Записывает в SequenceID значение SequenceModel->GetSequenceID()
894     Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
895     Если (Sequencer)
898       Если (ChildTrack)
900         Если (ChildTrack->ConditionContainer.Condition)
902           Если (ChildTrack->ConditionContainer.Condition->bEditorForceTrue)
904             Возвращает EConditionableConditionState::HasConditionEditorForceTrue
907           Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), ChildTrack->ConditionContainer.Condition, ChildTrack, Sequencer->GetSharedPlaybackState()))
909             Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
911           Иначе
913             Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
918         Если (ChildTrack->SupportsMultipleRows() && ChildTrack->GetMaxRowIndex() == 0)
920           Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = ChildTrack->FindTrackRowMetadata(0))
922             Если (TrackRowMetadata->ConditionContainer.Condition)
924               Если (TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue)
926                 Возвращает EConditionableConditionState::HasConditionEditorForceTrue
928               Иначе
928                 Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), TrackRowMetadata->ConditionContainer.Condition, ChildTrack, Sequencer->GetSharedPlaybackState()))
930                   Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
932                 Иначе
934                   Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
942       Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = ParentTrack->FindTrackRowMetadata(GetRowIndex()))
944         Если (TrackRowMetadata->ConditionContainer.Condition)
946           Если (TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue)
948             Возвращает EConditionableConditionState::HasConditionEditorForceTrue
950           Иначе
950             Если (MovieSceneHelpers::EvaluateSequenceCondition(BindingID, Sequencer->GetFocusedTemplateID(), TrackRowMetadata->ConditionContainer.Condition, ParentTrack, Sequencer->GetSharedPlaybackState()))
952               Возвращает EConditionableConditionState::HasConditionEvaluatingTrue
954             Иначе
956               Возвращает EConditionableConditionState::HasConditionEvaluatingFalse
963 Возвращает EConditionableConditionState::None
```

<a id="sym-275063"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetConditionEditorForceTrue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 966 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

AST · строки 966–1001

```
968 Если (UMovieSceneTrack* ChildTrack = GetChildTrack())
971   Если (ChildTrack->ConditionContainer.Condition)
973     Вызывает ChildTrack->ConditionContainer.Condition->Modify()
974     Записывает в ChildTrack->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
975     Завершает вызов без значения
978   Если (ChildTrack->SupportsMultipleRows() && ChildTrack->GetMaxRowIndex() == 0)
980     Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = ChildTrack->FindTrackRowMetadata(0))
982       Если (TrackRowMetadata->ConditionContainer.Condition)
984         Вызывает TrackRowMetadata->ConditionContainer.Condition->Modify()
985         Записывает в TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
986         Завершает вызов без значения
992 Если (UMovieSceneTrack* Track = GetTrack())
994   Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(GetRowIndex()))
996     Вызывает TrackRowMetadata->ConditionContainer.Condition->Modify()
997     Записывает в TrackRowMetadata->ConditionContainer.Condition->bEditorForceTrue значение bEditorForceTrue
998     Завершает вызов без значения
```

<a id="sym-275064"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaParameters

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1007 · function

```
FTrackAreaParameters UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaParameters() const
```

AST · строки 1007–1013

```
1009 Объявляет — FTrackAreaParameters Params;
1010 Записывает в Params.LaneType значение ETrackAreaLaneType::Nested
1011 Записывает в Params.TrackLanePadding.Bottom значение 1.f
1012 Возвращает Params
```

<a id="sym-275065"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaModelList

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1015 · function

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к SectionList и возвращает результат.

AST · строки 1015–1018

```
1017 Возвращает &SectionList
```

<a id="sym-275066"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChildTrackAreaModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1020 · function

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к TopLevelChannelList и возвращает результат.

AST · строки 1020–1023

```
1022 Возвращает &TopLevelChannelList
```

<a id="sym-275067"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CreateCurveModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1029 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 1029–1036

```
1031 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast();
1032 Если (ChannelGroup)
1034   Вызывает ChannelGroup->CreateCurveModels(OutCurveModels)
```

<a id="sym-275068"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetIdentifierForGrouping

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1042 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

AST · строки 1042–1049

```
1044 Если (UMovieSceneAnimationMixerTrack* ParentTrack = WeakParentTrack.Get())
1046   Вызывает OutString.Append(ParentTrack->GetPathName())
1047   Вызывает OutString.Appendf(TEXT("_Layer%d"), GetRowIndex())
```

<a id="sym-275069"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanRename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1055 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanRename() const
```

AST · строки 1055–1059

```
1057 Объявляет — UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(GetTrack());
1058 Возвращает NameableTrack && NameableTrack->CanRename()
```

<a id="sym-275070"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Rename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1061 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::Rename(const FText & NewName)
```

AST · строки 1061–1068

```
1063 Если (UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get())
1065   Вызывает Layer->Modify()
1066   Вызывает Layer->SetDisplayName(NewName)
```

<a id="sym-275071"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsRenameValidImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1070 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

AST · строки 1070–1078

```
1072 Объявляет — UMovieSceneNameableTrack* NameableTrack = ::Cast<UMovieSceneNameableTrack>(GetTrack());
1073 Если (NameableTrack)
1075   Возвращает NameableTrack->ValidateDisplayName(NewName, OutErrorMessage)
1077 Возвращает false
```

<a id="sym-275072"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SortChildren

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1084 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SortChildren()
```

AST · строки 1084–1086

```
1085 Пустое тело функции.
```

<a id="sym-275073"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSortingKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1088 · function

```
FSortingKey UE::Sequencer::FAnimationMixerLayerModel::GetSortingKey() const
```

AST · строки 1088–1094

```
1091 Объявляет — FSortingKey SortingKey;
1092 Записывает в SortingKey.CustomOrder значение GetRowIndex()
1093 Возвращает SortingKey
```

<a id="sym-275074"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetCustomOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1096 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetCustomOrder(int32 InCustomOrder)
```

AST · строки 1096–1099

```
1097 Пустое тело функции.
```

<a id="sym-275075"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1105 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1105–1108

```
1107 Возвращает true
```

<a id="sym-275076"></a>

## UE::Sequencer::FAnimationMixerLayerModel::HasCurves

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1114 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::HasCurves() const
```

AST · строки 1114–1125

```
1116 Объявляет — FViewModelChildren TopLevelChannels = const_cast<FAnimationMixerLayerModel*>(this)->GetTopLevelChannels();
1117 Цикл — for (auto It(TopLevelChannels.IterateSubList<FChannelGroupModel>()); It; ++It)
1119   Если (It->HasCurves())
1121     Возвращает true
1124 Возвращает false
```

<a id="sym-275077"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1127 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1127–1347

```
1129 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
1130 Если (!EditorViewModel.IsValid())
1132   Завершает вызов без значения
1135 Объявляет — const TSharedPtr<FSequencer> SequencerImpl = EditorViewModel->GetSequencerImpl();
1136 Если (!SequencerImpl.IsValid())
1138   Завершает вызов без значения
1141 Объявляет — UMovieSceneTrack* const Track = GetTrack();
1142 Если (!IsValid(Track))
1144   Завершает вызов без значения
1148 Если (WeakChildTrack.IsValid() && TrackEditor.IsValid())
1150   Вызывает TrackEditor->BuildTrackContextMenu(MenuBuilder, Track)
1154 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
1155 Вызывает SequencerHelpers::BuildEditSectionMenu(SequencerImpl, TrackAreaModels, MenuBuilder, true)
1158 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
1160   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
1167 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(WeakParentTrack.Get());
1168 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
1170 Если (Sequencer.IsValid() && MixerTrack)
1172   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence() ? Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene() : nullptr;
1173   Объявляет — FGuid ObjectBinding;
1174   Если (MovieScene && MovieScene->FindTrackBinding(*MixerTrack, ObjectBinding))
1176     Объявляет — USkeletalMeshComponent* SkelMeshComp = FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, Sequencer);
1177     Объявляет — USkeleton* Skeleton = (SkelMeshComp && SkelMeshComp->GetSkeletalMeshAsset()) ? SkelMeshComp->GetSkeletalMeshAsset()->GetSkeleton() : nullptr;
1178     Объявляет — UObject* BoundObject = Sequencer->FindSpawnedObjectOrTemplate(ObjectBinding);
1180     Если (SkelMeshComp && Skeleton)
1182       Объявляет — const int32 ClickedRow = GetRowIndex();
1183       Объявляет — TSharedPtr<ISequencer> SequencerShared = Sequencer;
1189       Объявляет — TSharedPtr<ISequencerTrackEditor> MixerTrackEditor = Sequencer->GetTrackEditor(MixerTrack);
1190       Объявляет — FAnimationMixerTrackEditor* TypedEditor = nullptr;
1191       Если (MixerTrackEditor && MixerTrackEditor->SupportsType(UMovieSceneAnimationMixerTrack::StaticClass()))
1193         Записывает в TypedEditor значение static_cast<FAnimationMixerTrackEditor*>(MixerTrackEditor.Get())
1195       Если (!TypedEditor)
1195         Завершает вызов без значения
1196       Объявляет — bool& FilterBySkeletonRef = TypedEditor->bFilterAssetBySkeleton;
1201       Объявляет — TArray<TSharedPtr<FAnimationMixerLayerModel>> SelectedLayers;
1202       Если (const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection())
1204         Перебор — for (TViewModelPtr<FAnimationMixerLayerModel> TypedItem : Selection->Outliner.Filter<FAnimationMixerLayerModel>())
1206           Если (TypedItem)
1208             Вызывает SelectedLayers.AddUnique(TSharedPtr<FAnimationMixerLayerModel>(TypedItem))
1212       Объявляет — const bool bClickedIsSelected = SelectedLayers.ContainsByPredicate( [this](const TSharedPtr<FAnimationMixerLayerModel>& L) { return L.Get() == this; });
1218       Объявляет — auto MuteSourceLayer = [](UMovieSceneAnimationMixerTrack* InMixer, const TSharedPtr<FAnimationMixerLayerModel>& L) { UMovieSceneAnimationMixerLayer* LayerPtr = L ? L->GetLayer() : nullptr; UMovieSceneTrack* ChildTrack = LayerPtr ? LayerPtr->GetChildTrack() : nullptr; if (ChildTrack) { MovieSceneHelpers::DisableTrack(ChildTrack); } else if (InMixer && L) { InMixer->SetRowEvalDisabled(true, L->GetRowIndex()); } };
1234       Объявляет — UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter LayerFilter;
1235       Записывает в LayerFilter.MinPriority значение ClickedRow
1236       Записывает в LayerFilter.MaxPriority значение ClickedRow
1237       Записывает в LayerFilter.bSkipRootMotionConversion значение false
1239       Объявляет — TSharedPtr<FAnimationMixerLayerModel> SelfLayer = StaticCastSharedRef<FAnimationMixerLayerModel>(AsShared());
1241       Вызывает MenuBuilder.BeginSection("AnimMixerLayerBake_Single", LOCTEXT("BakeLayerSection", "Bake Layer"))
1242       Вызывает UE::Sequencer::AnimMixerBake::BuildBakeMenuSection( MenuBuilder, SequencerShared, MixerTrack, SkelMeshComp, Skeleton, ObjectBinding, BoundObject, FilterBySkeletonRef, LayerFilter, [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding, ClickedRow] (UMovieScene*, TSubclassOf<UMovieSceneTrack> TrackClass) -> UMovieSceneTrack* { UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return nullptr; } MixerTrack->Modify(); MixerTrack->InsertLayer(ClickedRow + 1); return MixerTrack->AddChildTrack(ObjectBinding, TrackClass, ClickedRow + 1); }, [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), SelfLayer, SequencerShared, MuteSourceLayer] (UMovieSceneTrack*, UObject*, bool bSuccess) { if (!bSuccess) { return; } UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return; } MixerTrack->Modify(); MuteSourceLayer(MixerTrack, SelfLayer); SequencerShared->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }, LOCTEXT("BakeLayerVerb", "Bake Layer"))
1265       Вызывает MenuBuilder.EndSection()
1269       Если (bClickedIsSelected && SelectedLayers.Num() > 1)
1271         Объявляет — int32 MinRow = MAX_int32;
1272         Объявляет — int32 MaxRow = MIN_int32;
1273         Объявляет — TArray<int32> Rows;
1274         Вызывает Rows.Reserve(SelectedLayers.Num())
1275         Перебор — for (const TSharedPtr<FAnimationMixerLayerModel>& L : SelectedLayers)
1277           Объявляет — const int32 R = L->GetRowIndex();
1278           Записывает в MinRow значение FMath::Min(MinRow, R)
1279           Записывает в MaxRow значение FMath::Max(MaxRow, R)
1280           Вызывает Rows.Add(R)
1282         Объявляет — const bool bContiguous = (MaxRow - MinRow + 1) == SelectedLayers.Num();
1284         Объявляет — UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter GroupFilter;
1285         Записывает в GroupFilter.MinPriority значение MinRow
1286         Записывает в GroupFilter.MaxPriority значение MaxRow
1287         Записывает в GroupFilter.bSkipRootMotionConversion значение false
1289         Объявляет — const FText SectionLabel = FText::Format( LOCTEXT("BakeSelectedLayersSectionFmt", "Bake Selected Layers ({0})"), FText::AsNumber(SelectedLayers.Num()));
1293         Объявляет — FText DisabledTooltip;
1294         Если (!bContiguous)
1296           Вызывает Rows.Sort()
1297           Записывает в DisabledTooltip значение FText::Format( LOCTEXT("BakeSelectedNotContiguousTooltip", "Selected layers must be contiguous to bake as a group. Current rows: {0}."), FText::FromString(FString::JoinBy(Rows, TEXT(", "), [](int32 R) { return FString::FromInt(R); })))
1305         Объявляет — TArray<TSharedPtr<FAnimationMixerLayerModel>> SortedSources = SelectedLayers;
1306         Вызывает SortedSources.Sort([](const TSharedPtr<FAnimationMixerLayerModel>& A, const TSharedPtr<FAnimationMixerLayerModel>& B) { return A->GetRowIndex() < B->GetRowIndex(); })
1311         Вызывает MenuBuilder.BeginSection("AnimMixerLayerBake_Selected", SectionLabel)
1312         Вызывает UE::Sequencer::AnimMixerBake::BuildBakeMenuSection( MenuBuilder, SequencerShared, MixerTrack, SkelMeshComp, Skeleton, ObjectBinding, BoundObject, FilterBySkeletonRef, GroupFilter, [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding, MaxRow] (UMovieScene*, TSubclassOf<UMovieSceneTrack> TrackClass) -> UMovieSceneTrack* { UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return nullptr; } MixerTrack->Modify(); MixerTrack->InsertLayer(MaxRow + 1); return MixerTrack->AddChildTrack(ObjectBinding, TrackClass, MaxRow + 1); }, [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), SortedSources, SequencerShared, MuteSourceLayer] (UMovieSceneTrack*, UObject*, bool bSuccess) { if (!bSuccess) { return; } UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return; } MixerTrack->Modify(); for (const TSharedPtr<FAnimationMixerLayerModel>& L : SortedSources) { MuteSourceLayer(MixerTrack, L); } SequencerShared->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }, LOCTEXT("BakeSelectedLayersVerb", "Bake Selected Layers"), FCanExecuteAction::CreateLambda([bContiguous]() { return bContiguous; }), DisabledTooltip)
1340         Вызывает MenuBuilder.EndSection()
1346 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-275078"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1213 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0202(const TSharedPtr<FAnimationMixerLayerModel>& L)
```

Лямбда AST · строки 1213–1213

```
1213 Захват лямбды — [this]
1213 Возвращает L.Get() == this
```

<a id="sym-275079"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1219 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0302(UMovieSceneAnimationMixerTrack* InMixer, const TSharedPtr<FAnimationMixerLayerModel>& L)
```

Лямбда AST · строки 1219–1230

```
1218 Захват лямбды — []
1220 Объявляет — UMovieSceneAnimationMixerLayer* LayerPtr = L ? L->GetLayer() : nullptr;
1221 Объявляет — UMovieSceneTrack* ChildTrack = LayerPtr ? LayerPtr->GetChildTrack() : nullptr;
1222 Если (ChildTrack)
1224   Вызывает MovieSceneHelpers::DisableTrack(ChildTrack)
1226 Иначе
1226   Если (InMixer && L)
1228     Вызывает InMixer->SetRowEvalDisabled(true, L->GetRowIndex())
```

<a id="sym-275080"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1247 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0402(UMovieScene*, TSubclassOf<UMovieSceneTrack> TrackClass)
```

Лямбда AST · строки 1247–1253

```
1245 Захват лямбды — [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding, ClickedRow]
1248 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1249 Если (!MixerTrack)
1249   Возвращает nullptr
1250 Вызывает MixerTrack->Modify()
1251 Вызывает MixerTrack->InsertLayer(ClickedRow + 1)
1252 Возвращает MixerTrack->AddChildTrack(ObjectBinding, TrackClass, ClickedRow + 1)
```

<a id="sym-275081"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1256 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0502(UMovieSceneTrack*, UObject*, bool bSuccess)
```

Лямбда AST · строки 1256–1263

```
1254 Захват лямбды — [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), SelfLayer, SequencerShared, MuteSourceLayer]
1257 Если (!bSuccess)
1257   Завершает вызов без значения
1258 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1259 Если (!MixerTrack)
1259   Завершает вызов без значения
1260 Вызывает MixerTrack->Modify()
1261 Вызывает MuteSourceLayer(MixerTrack, SelfLayer)
1262 Вызывает SequencerShared->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275082"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1300 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0602(int32 R)
```

Лямбда AST · строки 1300–1300

```
1300 Захват лямбды — []
1300 Возвращает FString::FromInt(R)
```

<a id="sym-275083"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1307 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0702(const TSharedPtr<FAnimationMixerLayerModel>& A, const TSharedPtr<FAnimationMixerLayerModel>& B)
```

Лямбда AST · строки 1307–1309

```
1306 Захват лямбды — []
1308 Возвращает A->GetRowIndex() < B->GetRowIndex()
```

<a id="sym-275084"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1317 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0802(UMovieScene*, TSubclassOf<UMovieSceneTrack> TrackClass)
```

Лямбда AST · строки 1317–1323

```
1315 Захват лямбды — [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding, MaxRow]
1318 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1319 Если (!MixerTrack)
1319   Возвращает nullptr
1320 Вызывает MixerTrack->Modify()
1321 Вызывает MixerTrack->InsertLayer(MaxRow + 1)
1322 Возвращает MixerTrack->AddChildTrack(ObjectBinding, TrackClass, MaxRow + 1)
```

<a id="sym-275085"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1326 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0902(UMovieSceneTrack*, UObject*, bool bSuccess)
```

Лямбда AST · строки 1326–1336

```
1324 Захват лямбды — [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), SortedSources, SequencerShared, MuteSourceLayer]
1327 Если (!bSuccess)
1327   Завершает вызов без значения
1328 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1329 Если (!MixerTrack)
1329   Завершает вызов без значения
1330 Вызывает MixerTrack->Modify()
1331 Перебор — for (const TSharedPtr<FAnimationMixerLayerModel>& L : SortedSources)
1333   Вызывает MuteSourceLayer(MixerTrack, L)
1335 Вызывает SequencerShared->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275086"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1338 · function

```
UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu::__anon0c9ef7eb0a02()
```

Лямбда AST · строки 1338–1338

```
1338 Захват лямбды — [bContiguous]
1338 Возвращает bContiguous
```

<a id="sym-275087"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetDefaultExpansionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1349 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::GetDefaultExpansionState() const
```

AST · строки 1349–1358

```
1351 Объявляет — UMovieSceneTrack* Track = GetTrack();
1352 Если (TrackEditor && Track)
1354   Возвращает TrackEditor->GetDefaultExpansionState(Track)
1357 Возвращает false
```

<a id="sym-275088"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildSidebarMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1360 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1360–1397

```
1362 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
1363 Если (!EditorViewModel.IsValid())
1365   Завершает вызов без значения
1368 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
1369 Если (!Sequencer.IsValid())
1371   Завершает вызов без значения
1374 Объявляет — UMovieSceneTrack* const Track = GetTrack();
1375 Если (!IsValid(Track))
1377   Завершает вызов без значения
1381 Если (WeakChildTrack.IsValid() && TrackEditor.IsValid())
1383   Вызывает TrackEditor->BuildTrackSidebarMenu(MenuBuilder, Track)
1387 Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
1388 Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, false)
1391 Если (const TViewModelPtr<FChannelGroupModel> ChannelGroup = TopLevelChannelList.GetHead().ImplicitCast())
1393   Вызывает ChannelGroup->BuildChannelOverrideMenu(MenuBuilder)
1396 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-275089"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetExpansion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1399 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetExpansion(bool bInIsExpanded)
```

AST · строки 1399–1409

```
1401 Вызывает FEvaluableOutlinerItemModel::SetExpansion(bInIsExpanded)
1406 Вызывает PreviousLayoutNumSections.Reset()
1408 Вызывает RefreshLayout(true)
```

<a id="sym-275090"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1420 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsDeactivated() const
```

AST · строки 1420–1434

```
1423 Если (UMovieSceneTrack* ChildTrack = WeakChildTrack.Get())
1425   Возвращает ChildTrack->IsEvalDisabled(/*bInCheckLocal=*/false)
1429 Если (UMovieSceneTrack* ParentTrack = WeakParentTrack.Get())
1431   Возвращает ParentTrack->IsRowEvalDisabled(GetRowIndex(), /*bInCheckLocal=*/false)
1433 Возвращает false
```

<a id="sym-275091"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1436 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsDeactivated(bool bInIsDeactivated)
```

AST · строки 1436–1474

```
1438 Объявляет — bool bChanged = false;
1441 Если (UMovieSceneTrack* ChildTrack = WeakChildTrack.Get())
1443   Если (bInIsDeactivated != ChildTrack->IsEvalDisabled(/*bInCheckLocal=*/false))
1445     Вызывает ChildTrack->Modify()
1446     Вызывает ChildTrack->SetEvalDisabled(bInIsDeactivated)
1447     Записывает в bChanged значение true
1450 Иначе
1453   Объявляет — UMovieSceneTrack* ParentTrack = WeakParentTrack.Get();
1454   Если (ParentTrack && bInIsDeactivated != ParentTrack->IsRowEvalDisabled(GetRowIndex(), /*bInCheckLocal=*/false))
1456     Вызывает ParentTrack->Modify()
1457     Вызывает ParentTrack->SetRowEvalDisabled(bInIsDeactivated, GetRowIndex())
1458     Записывает в bChanged значение true
1462 Если (bChanged)
1464   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
1465   Если (EditorViewModel)
1467     Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
1468     Если (Sequencer)
1470       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275092"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanDelete

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1480 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1480–1483

```
1482 Возвращает true
```

<a id="sym-275093"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Delete

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1485 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::Delete()
```

AST · строки 1485–1544

```
1487 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakParentTrack.Get();
1488 Объявляет — UMovieSceneAnimationMixerLayer* Layer = WeakLayer.Get();
1490 Если (!MixerTrack || !Layer)
1492   Завершает вызов без значения
1496 Вызывает MixerTrack->Modify()
1497 Вызывает Layer->Modify()
1500 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& ConstLayers = MixerTrack->GetLayers();
1501 Объявляет — int32 LayerIndex = ConstLayers.IndexOfByKey(Layer);
1502 Если (LayerIndex == INDEX_NONE)
1504   Завершает вызов без значения
1508 Если (Layer->HasChildTrack())
1510   Объявляет — UMovieSceneTrack* ChildTrack = Layer->GetChildTrack();
1511   Если (ChildTrack)
1514     Вызывает MixerTrack->RemoveChildTrack(ChildTrack)
1516   Вызывает Layer->SetChildTrack(nullptr)
1520 Объявляет — TArray<UMovieSceneSection*> SectionsToRemove = Layer->GetSections();
1521 Перебор — for (UMovieSceneSection* Section : SectionsToRemove)
1523   Если (Section)
1525     Вызывает Section->Modify()
1527     Вызывает MixerTrack->RemoveSection(*Section)
1532 Объявляет — TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = const_cast<TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>&>(MixerTrack->GetLayers());
1533 Вызывает Layers.RemoveAt(LayerIndex)
1536 Цикл — for (int32 UpdateIndex = LayerIndex; UpdateIndex < Layers.Num(); ++UpdateIndex)
1538   Объявляет — UMovieSceneAnimationMixerLayer* LayerToUpdate = Layers[UpdateIndex];
1539   Если (LayerToUpdate)
1541     Вызывает AnimationMixerHelpers::UpdateLayerRowIndices(LayerToUpdate, MixerTrack, UpdateIndex)
```

<a id="sym-275094"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsMuted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1550 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsMuted() const
```

AST · строки 1550–1564

```
1552 Объявляет — UMovieSceneTrack* Track = GetTrack();
1553 Если (!Track)
1555   Возвращает false
1558 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Track->FindDecoration<UMovieSceneTrackRowDecoration>())
1560   Возвращает TrackRowDecoration->IsMuted(GetRowIndex())
1563 Возвращает false
```

<a id="sym-275095"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsMuted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1566 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsMuted(bool bIsMuted)
```

AST · строки 1566–1581

```
1568 Объявляет — UMovieSceneTrack* Track = GetTrack();
1569 Если (!Track)
1571   Завершает вызов без значения
1574 Объявляет — const bool bAlwaysMarkDirty = false;
1575 Вызывает Track->Modify(bAlwaysMarkDirty)
1577 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Cast<UMovieSceneTrackRowDecoration>(Track->GetOrCreateDecoration(UMovieSceneTrackRowDecoration::StaticClass())))
1579   Вызывает TrackRowDecoration->SetMuted(GetRowIndex(), bIsMuted)
```

<a id="sym-275096"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsSolo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1583 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsSolo() const
```

AST · строки 1583–1597

```
1585 Объявляет — UMovieSceneTrack* Track = GetTrack();
1586 Если (!Track)
1588   Возвращает false
1591 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Track->FindDecoration<UMovieSceneTrackRowDecoration>())
1593   Возвращает TrackRowDecoration->IsSoloed(GetRowIndex())
1596 Возвращает false
```

<a id="sym-275097"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsSoloed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1599 · function

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 1599–1614

```
1601 Объявляет — UMovieSceneTrack* Track = GetTrack();
1602 Если (!Track)
1604   Завершает вызов без значения
1607 Объявляет — const bool bAlwaysMarkDirty = false;
1608 Вызывает Track->Modify(bAlwaysMarkDirty)
1610 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = Cast<UMovieSceneTrackRowDecoration>(Track->GetOrCreateDecoration(UMovieSceneTrackRowDecoration::StaticClass())))
1612   Вызывает TrackRowDecoration->SetSoloed(GetRowIndex(), bIsSoloed)
```

<a id="sym-275098"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSavedExpansionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayerModel.cpp, строка 1616 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::GetSavedExpansionState() const
```

AST · строки 1616–1641

```
1622 Объявляет — TStringBuilder<256> StringBuilder;
1623 Вызывает IOutlinerExtension::GetPathName(*this, StringBuilder)
1625 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
1626 Объявляет — UMovieSceneSequence* Sequence = SequenceModel ? SequenceModel->GetSequence() : nullptr;
1627 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
1629 Если (MovieScene)
1631   Объявляет — FStringView StringView = StringBuilder.ToView();
1632   Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
1633   Если (const FMovieSceneExpansionState* Expansion = EditorData.ExpansionStates.FindByHash(GetTypeHash(StringView), StringView))
1635     Возвращает Expansion->bExpanded
1640 Возвращает GetDefaultExpansionState()
```

<a id="sym-275099"></a>

## UE::Sequencer::AnimationMixerHelpers::BuildSectionModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 23 · function

```
TArray<TSharedPtr<FSectionModel>> UE::Sequencer::AnimationMixerHelpers::BuildSectionModels(const TArray<UMovieSceneSection * > & Sections,FSectionModelStorageExtension * SectionStorage,TSharedPtr<ISequencerTrackEditor> TrackEditor,UMovieSceneTrack * TrackForSections,const FGuid & ObjectBinding,bool & bOutChildrenNeedLayout)
```

AST · строки 23–62

```
31 Объявляет — TArray<TSharedPtr<FSectionModel>> SectionModels;
33 Если (!SectionStorage || !TrackEditor || !TrackForSections)
35   Возвращает SectionModels
38 Перебор — for (UMovieSceneSection* Section : Sections)
40   Если (!IsValid(Section))
42     Вызывает SectionModels.Add(nullptr)
43     Переходит к следующей итерации — continue;
46   Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionStorage->FindModelForSection(Section);
47   Если (!SectionModel)
49     Объявляет — TSharedRef<ISequencerSection> SectionInterface = TrackEditor->MakeSectionInterface(*Section, *TrackForSections, ObjectBinding);
50     Записывает в SectionModel значение SectionStorage->CreateModelForSection(Section, SectionInterface)
51     Записывает в bOutChildrenNeedLayout значение true
53   Иначе
55     Обновляет bOutChildrenNeedLayout операцией |= с SectionModel->NeedsLayout()
58   Вызывает SectionModels.Add(SectionModel)
61 Возвращает SectionModels
```

<a id="sym-275100"></a>

## UE::Sequencer::AnimationMixerHelpers::CreateSectionOutliners

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 64 · function

```
TArray<TSharedPtr<FViewModel>> UE::Sequencer::AnimationMixerHelpers::CreateSectionOutliners(const TArray<TSharedPtr<FSectionModel>> & SectionModels,FViewModelChildren & OutlinerChildren,const FViewModelChildren & RecycledChildren,TSharedPtr<FViewModel> Owner)
```

AST · строки 64–131

```
70 Объявляет — TArray<TSharedPtr<FViewModel>> SectionRoots;
71 Объявляет — TSharedPtr<FViewModel> OutlinerTail;
73 Перебор — for (TSharedPtr<FSectionModel> SectionModel : SectionModels)
75   Если (!SectionModel)
77     Вызывает SectionRoots.Add(Owner)
78     Переходит к следующей итерации — continue;
81   Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
82   Если (!Section)
84     Вызывает SectionRoots.Add(Owner)
85     Переходит к следующей итерации — continue;
89   Объявляет — TSharedPtr<FSectionOutlinerModel> SectionOutliner;
92   Перебор — for (TSharedPtr<FSectionOutlinerModel> ExistingOutliner : RecycledChildren.IterateSubList<FSectionOutlinerModel>())
94     Если (ExistingOutliner && ExistingOutliner->GetSection() == Section)
96       Записывает в SectionOutliner значение ExistingOutliner
97       Выходит из ближайшего цикла или switch — break;
102   Если (!SectionOutliner)
104     Перебор — for (TSharedPtr<FSectionOutlinerModel> ExistingOutliner : OutlinerChildren.IterateSubList<FSectionOutlinerModel>())
106       Если (ExistingOutliner && ExistingOutliner->GetSection() == Section)
108         Записывает в SectionOutliner значение ExistingOutliner
109         Выходит из ближайшего цикла или switch — break;
114   Если (!SectionOutliner)
116     Записывает в SectionOutliner значение MakeShared<FSectionOutlinerModel>(Section, SectionModel)
120   Вызывает OutlinerChildren.InsertChild(SectionOutliner, OutlinerTail)
121   Записывает в OutlinerTail значение SectionOutliner
123   Вызывает SectionOutliner->OnConstruct()
124   Вызывает SectionOutliner->GetTrackAreaChildren().AddChild(SectionModel)
125   Вызывает SectionModel->SetLinkedOutlinerItem(SectionOutliner)
127   Вызывает SectionRoots.Add(SectionOutliner)
130 Возвращает SectionRoots
```

<a id="sym-275101"></a>

## UE::Sequencer::AnimationMixerHelpers::AddSectionsDirectly

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 133 · function

```
TArray<TSharedPtr<FViewModel>> UE::Sequencer::AnimationMixerHelpers::AddSectionsDirectly(const TArray<TSharedPtr<FSectionModel>> & SectionModels,FViewModelChildren & SectionChildren,TSharedPtr<FViewModel> Owner)
```

AST · строки 133–162

```
138 Объявляет — TArray<TSharedPtr<FViewModel>> SectionRoots;
139 Объявляет — TSharedPtr<FViewModel> SectionsTail;
142 Объявляет — TViewModelPtr<IOutlinerExtension> OwnerOutliner = CastViewModel<IOutlinerExtension>(Owner.ToSharedRef());
144 Перебор — for (TSharedPtr<FSectionModel> SectionModel : SectionModels)
146   Если (SectionModel)
148     Вызывает SectionChildren.InsertChild(SectionModel, SectionsTail)
149     Записывает в SectionsTail значение SectionModel
152     Если (OwnerOutliner)
154       Вызывает SectionModel->SetLinkedOutlinerItem(OwnerOutliner)
158   Вызывает SectionRoots.Add(Owner)
161 Возвращает SectionRoots
```

<a id="sym-275102"></a>

## UE::Sequencer::AnimationMixerHelpers::RunLayoutBuilders

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 164 · function

```
void UE::Sequencer::AnimationMixerHelpers::RunLayoutBuilders(const TArray<TSharedPtr<FSectionModel>> & SectionModels,const TArray<TSharedPtr<FViewModel>> & SectionRoots)
```

AST · строки 164–178

```
168 Вызывает ensure(SectionModels.Num() == SectionRoots.Num())
170 Цикл — for (int32 i = 0; i < SectionModels.Num(); ++i)
172   Если (SectionModels[i] && SectionRoots[i])
174     Объявляет — FTrackModelLayoutBuilder LayoutBuilder(SectionRoots[i]);
175     Вызывает LayoutBuilder.RefreshLayout(SectionModels[i])
```

<a id="sym-275103"></a>

## UE::Sequencer::AnimationMixerHelpers::LayoutSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 180 · function

```
void UE::Sequencer::AnimationMixerHelpers::LayoutSections(const TArray<UMovieSceneSection * > & Sections,UMovieSceneTrack * TrackForSections,TSharedPtr<FViewModel> Owner,FViewModelChildren & OutlinerChildren,FViewModelChildren & SectionChildren,FSectionModelStorageExtension * SectionStorage,TSharedPtr<ISequencerTrackEditor> TrackEditor,const FGuid & ObjectBinding,bool bCreateSectionOutliners,bool & bOutChildrenNeedLayout,TOptional<int32> PreviousLayoutNumSections)
```

AST · строки 180–248

```
193 Если (!Owner || !SectionStorage || !TrackEditor || !TrackForSections)
195   Завершает вызов без значения
199 Если (PreviousLayoutNumSections.IsSet())
201   Обновляет bOutChildrenNeedLayout операцией |= с (Sections.Num() != PreviousLayoutNumSections.GetValue())
205 Объявляет — TArray<TSharedPtr<FSectionModel>> SectionModels = BuildSectionModels( Sections, SectionStorage, TrackEditor, TrackForSections, ObjectBinding, bOutChildrenNeedLayout);
214 Если (bOutChildrenNeedLayout)
217   Объявляет — FScopedViewModelListHead RecycledModels(Owner, EViewModelListType::Recycled);
218   Вызывает SectionChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
219   Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
221   Объявляет — TArray<TSharedPtr<FViewModel>> SectionRoots;
225   Если (bCreateSectionOutliners)
227     Записывает в SectionRoots значение CreateSectionOutliners(SectionModels, OutlinerChildren, RecycledModels.GetChildren(), Owner)
229   Иначе
231     Записывает в SectionRoots значение AddSectionsDirectly(SectionModels, SectionChildren, Owner)
235   Вызывает RunLayoutBuilders(SectionModels, SectionRoots)
241 Перебор — for (TSharedPtr<FSectionOutlinerModel> SectionOutliner : OutlinerChildren.IterateSubList<FSectionOutlinerModel>())
243   Если (SectionOutliner)
245     Вызывает SectionOutliner->RefreshDecorations()
```

<a id="sym-275104"></a>

## UE::Sequencer::AnimationMixerHelpers::UpdateLayerRowIndices

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.cpp, строка 250 · function

```
void UE::Sequencer::AnimationMixerHelpers::UpdateLayerRowIndices(UMovieSceneAnimationMixerLayer * Layer,UMovieSceneAnimationMixerTrack * MixerTrack,int32 NewRowIndex,const TSet<UMovieSceneSection * > * ExcludeSections)
```

AST · строки 250–284

```
256 Если (!Layer || !MixerTrack)
258   Завершает вызов без значения
262 Если (Layer->HasChildTrack())
264   Если (UMovieSceneTrack* ChildTrack = Layer->GetChildTrack())
266     Вызывает MixerTrack->SetChildTrackRow(ChildTrack, NewRowIndex)
271 Перебор — for (UMovieSceneSection* Section : Layer->GetSections())
273   Если (Section)
275     Если (ExcludeSections && ExcludeSections->Contains(Section))
277       Переходит к следующей итерации — continue;
280     Вызывает Section->Modify()
281     Вызывает Section->SetRowIndex(NewRowIndex)
```

<a id="sym-275105"></a>

## UE::Sequencer::AnimationMixerHelpers::LayoutSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.h, строка 29 · prototype

```
void UE::Sequencer::AnimationMixerHelpers::LayoutSections(const TArray<UMovieSceneSection * > & Sections,UMovieSceneTrack * TrackForSections,TSharedPtr<FViewModel> Owner,FViewModelChildren & OutlinerChildren,FViewModelChildren & SectionChildren,FSectionModelStorageExtension * SectionStorage,TSharedPtr<ISequencerTrackEditor> TrackEditor,const FGuid & ObjectBinding,bool bCreateSectionOutliners,bool & bOutChildrenNeedLayout,TOptional<int32> PreviousLayoutNumSections=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275103)

Комментарий исходника

```
Lays out sections for the given track: handles both single and multiple section cases
```

<a id="sym-275106"></a>

## UE::Sequencer::AnimationMixerHelpers::UpdateLayerRowIndices

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerLayoutHelpers.h, строка 46 · prototype

```
void UE::Sequencer::AnimationMixerHelpers::UpdateLayerRowIndices(UMovieSceneAnimationMixerLayer * Layer,UMovieSceneAnimationMixerTrack * MixerTrack,int32 NewRowIndex,const TSet<UMovieSceneSection * > * ExcludeSections=nullptr)
```

[Разбор связанной реализации](symbols-0276.md#sym-275104)

Комментарий исходника

```
Update row indices for a layer's contents (sections and child tracks)
Common pattern used in drag/cleanup operations
```

<a id="sym-275107"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 41 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FAnimationMixerTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-275108"></a>

## UE::Sequencer::GetLayerBarListType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 43 · function

```
EViewModelListType UE::Sequencer::GetLayerBarListType()
```

AST · строки 43–47

```
45 Объявляет — static EViewModelListType LayerBarListType = RegisterCustomModelListType();
46 Возвращает LayerBarListType
```

<a id="sym-275109"></a>

## UE::Sequencer::FAnimationMixerTrackModel::FAnimationMixerTrackModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 49 · function

```
UE::Sequencer::FAnimationMixerTrackModel::FAnimationMixerTrackModel(UMovieSceneTrack * Track)
```

AST · строки 49–54

```
50 Инициализирует — : FTrackModel(Track) , LayerBarList(GetLayerBarListType())
53 Вызывает RegisterChildList(&LayerBarList)
```

<a id="sym-275110"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnConstruct

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 56 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::OnConstruct()
```

AST · строки 56–85

```
58 Вызывает FTrackModel::OnConstruct()
60 Если (!LayerBar)
62   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
63   Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel ? EditorViewModel->GetSequencer() : nullptr;
65   Если (Sequencer && Sequencer->GetSequencerSettings()->GetShowLayerBars())
67     Записывает в LayerBar значение MakeShared<FLayerBarModel>(AsShared())
68     Вызывает LayerBar->SetLinkedOutlinerItem(SharedThis(this))
70     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
71     Объявляет — TWeakObjectPtr<UMovieSceneAnimationMixerTrack> WeakMixerTrack(MixerTrack);
72     Вызывает LayerBar->SetOverlayText(MakeAttributeLambda([WeakMixerTrack]() -> FText { if (UMovieSceneAnimationMixerTrack* Track = WeakMixerTrack.Get()) { const int32 NumLayers = Track->GetLayers().Num(); return FText::Format(NSLOCTEXT("AnimationMixerTrackModel", "LayerCount", "{0} {0}|plural(one=Layer,other=Layers)"), NumLayers); } return FText::GetEmpty(); }))
82     Вызывает GetChildrenForList(&LayerBarList).AddChild(LayerBar)
```

<a id="sym-275111"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnConstruct::__anon6e1c43030102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 73 · function

```
FText UE::Sequencer::FAnimationMixerTrackModel::OnConstruct::__anon6e1c43030102()
```

Лямбда AST · строки 73–80

```
72 Захват лямбды — [WeakMixerTrack]
74 Если (UMovieSceneAnimationMixerTrack* Track = WeakMixerTrack.Get())
76   Объявляет — const int32 NumLayers = Track->GetLayers().Num();
77   Возвращает FText::Format(NSLOCTEXT("AnimationMixerTrackModel", "LayerCount", "{0} {0}|plural(one=Layer,other=Layers)"), NumLayers)
79 Возвращает FText::GetEmpty()
```

<a id="sym-275112"></a>

## UE::Sequencer::FAnimationMixerTrackModel::GetTopLevelChildTrackAreaModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 87 · function

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerTrackModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к LayerBarList и возвращает результат.

AST · строки 87–90

```
89 Возвращает &LayerBarList
```

<a id="sym-275113"></a>

## UE::Sequencer::FAnimationMixerTrackModel::IsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 92 · function

```
bool UE::Sequencer::FAnimationMixerTrackModel::IsDeactivated() const
```

AST · строки 92–96

```
94 Объявляет — UMovieSceneTrack* Track = GetTrack();
95 Возвращает Track && Track->IsEvalDisabled(/*bInCheckLocal=*/false)
```

<a id="sym-275114"></a>

## UE::Sequencer::FAnimationMixerTrackModel::SetIsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 98 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::SetIsDeactivated(bool bInIsDeactivated)
```

AST · строки 98–117

```
100 Объявляет — UMovieSceneTrack* Track = GetTrack();
101 Если (!Track || bInIsDeactivated == Track->IsEvalDisabled(/*bInCheckLocal=*/false))
103   Завершает вызов без значения
106 Вызывает Track->Modify()
107 Вызывает Track->SetEvalDisabled(bInIsDeactivated)
109 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
110 Если (EditorViewModel)
112   Если (TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer())
114     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275115"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ForceUpdate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 119 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::ForceUpdate()
```

AST · строки 119–204

```
121 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
122 Вызывает ensure(MixerTrack)
123 Если (!MixerTrack)
125   Завершает вызов без значения
128 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
129 Если (!SequenceModel)
131   Завершает вызов без значения
134 Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
137 Объявляет — FScopedViewModelListHead RecycledOutliner(AsShared(), EViewModelListType::Recycled);
138 Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledOutliner.GetChildren(), IRecyclableExtension::CallOnRecycle)
140 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = MixerTrack->GetLayers();
143 Объявляет — TSharedPtr<FAnimationMixerLayerModel> LastLayerModel;
145 Перебор — for (UMovieSceneAnimationMixerLayer* Layer : Layers)
147   Если (!Layer)
149     Переходит к следующей итерации — continue;
153   Объявляет — TSharedPtr<FAnimationMixerLayerModel> LayerModel;
156   Перебор — for (TViewModelPtr<FAnimationMixerLayerModel> ExistingModel : RecycledOutliner.GetChildren().IterateSubList<FAnimationMixerLayerModel>().ToArray())
158     Если (ExistingModel && ExistingModel->GetLayer() == Layer)
161       Если (ExistingModel->HasChildTrack() != Layer->HasChildTrack())
163         Выходит из ближайшего цикла или switch — break;
165       Записывает в LayerModel значение ExistingModel
166       Выходит из ближайшего цикла или switch — break;
171   Объявляет — bool bNeedsLayout = false;
172   Если (!LayerModel)
174     Если (Layer->HasChildTrack())
176       Записывает в LayerModel значение MakeShared<FAnimationMixerLayerModel>(MixerTrack, Layer, Layer->GetChildTrack())
178     Иначе
180       Записывает в LayerModel значение MakeShared<FAnimationMixerLayerModel>(MixerTrack, Layer)
182     Записывает в bNeedsLayout значение true
186   Вызывает OutlinerChildren.InsertChild(LayerModel, LastLayerModel)
187   Записывает в LastLayerModel значение LayerModel
190   Если (bNeedsLayout)
192     Вызывает LayerModel->OnConstruct()
194   Вызывает LayerModel->RefreshLayout(bNeedsLayout)
198 Объявляет — FDecorationModelStorageExtension* DecorationModelStorage = SequenceModel->CastDynamic<FDecorationModelStorageExtension>();
199 Если (DecorationModelStorage)
201   Объявляет — TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer();
202   Вызывает DecorationModelStorage->SyncDecorationModels(MixerTrack, MixerTrack, OutlinerChildren, SequencerPtr.Get())
```

<a id="sym-275116"></a>

## UE::Sequencer::FAnimationMixerTrackModel::IsRowOccupiedByChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 206 · function

```
bool UE::Sequencer::FAnimationMixerTrackModel::IsRowOccupiedByChildTrack(int32 RowIndex) const
```

AST · строки 206–226

```
208 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
209 Если (!MixerTrack)
211   Возвращает false
215 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = MixerTrack->GetLayers();
216 Если (RowIndex >= 0 && RowIndex < Layers.Num())
218   Объявляет — UMovieSceneAnimationMixerLayer* Layer = Layers[RowIndex];
219   Если (Layer && Layer->HasChildTrack())
221     Возвращает true
225 Возвращает false
```

<a id="sym-275117"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ShiftRowsDownFromIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 228 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::ShiftRowsDownFromIndex(int32 StartIndex,const TSet<UMovieSceneSection * > & ExcludeSections)
```

AST · строки 228–242

```
230 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
231 Если (!MixerTrack)
233   Вызывает FTrackModel::ShiftRowsDownFromIndex(StartIndex, ExcludeSections)
234   Завершает вызов без значения
237 Вызывает MixerTrack->Modify()
238 Вызывает MixerTrack->InsertLayer(StartIndex)
241 Вызывает ForceUpdate()
```

<a id="sym-275118"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnBeginSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 244 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::OnBeginSectionVerticalDrag()
```

AST · строки 244–249

```
247 Записывает в bIsInDrag значение true
248 Вызывает CachedPreview.Reset()
```

<a id="sym-275119"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnEndSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 251 · function

```
void UE::Sequencer::FAnimationMixerTrackModel::OnEndSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

AST · строки 251–262

```
254 Если (CachedPreview.IsSet())
256   Вызывает ApplyDropPreview(CachedPreview.GetValue(), Context)
260 Записывает в bIsInDrag значение false
261 Вызывает CachedPreview.Reset()
```

<a id="sym-275120"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 264 · function

```
bool UE::Sequencer::FAnimationMixerTrackModel::OnSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

AST · строки 264–271

```
266 Объявляет — TOptional<FAnimMixerDropPreview> NewPreview = ComputeDropPreview(Context);
268 Объявляет — bool bChanged = (CachedPreview.IsSet() && NewPreview != CachedPreview);
269 Записывает в CachedPreview значение NewPreview
270 Возвращает bChanged
```

<a id="sym-275121"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnPaintSectionDragPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 273 · function

```
int32 UE::Sequencer::FAnimationMixerTrackModel::OnPaintSectionDragPreview(const FGeometry & TrackAreaGeometry,const FVirtualTrackArea & VirtualTrackArea,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 273–381

```
282 Если (!CachedPreview.IsSet())
284   Возвращает LayerId
287 Объявляет — const FAnimMixerDropPreview& Preview = CachedPreview.GetValue();
290 Объявляет — FVector2D PhysicalTop = VirtualTrackArea.VirtualToPhysical(FVector2D(0.0f, Preview.VirtualTop));
291 Объявляет — FVector2D PhysicalBottom = VirtualTrackArea.VirtualToPhysical(FVector2D(0.0f, Preview.VirtualBottom));
292 Объявляет — float PhysicalHeight = PhysicalBottom.Y - PhysicalTop.Y;
294 Если (Preview.Zone == FAnimMixerDropPreview::EZone::OntoLayer)
297   Объявляет — FSlateColor DashColor = FStyleColors::AccentBlue;
299   Объявляет — const FSlateBrush* HorizontalBrush = FAppStyle::GetBrush("WideDash.Horizontal");
300   Объявляет — const FSlateBrush* VerticalBrush = FAppStyle::GetBrush("WideDash.Vertical");
303   Объявляет — float DropMinX = 0.f;
304   Объявляет — float DropMaxX = TrackAreaGeometry.GetLocalSize().X;
306   Если (Preview.SectionFrameRange.HasLowerBound() && Preview.SectionFrameRange.HasUpperBound())
308     Записывает в DropMinX значение VirtualTrackArea.FrameToPixel(Preview.SectionFrameRange.GetLowerBoundValue())
309     Записывает в DropMaxX значение VirtualTrackArea.FrameToPixel(Preview.SectionFrameRange.GetUpperBoundValue())
312   Объявляет — float TrackPosition = PhysicalTop.Y;
313   Объявляет — float TrackHeight = PhysicalHeight;
316   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, TrackAreaGeometry.ToPaintGeometry(FVector2f(DropMaxX - DropMinX, HorizontalBrush->ImageSize.Y), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition))), HorizontalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
325   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, TrackAreaGeometry.ToPaintGeometry(FVector2f(DropMaxX - DropMinX, HorizontalBrush->ImageSize.Y), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition + (TrackHeight - HorizontalBrush->ImageSize.Y)))), HorizontalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
334   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, TrackAreaGeometry.ToPaintGeometry(FVector2f(VerticalBrush->ImageSize.X, TrackHeight), FSlateLayoutTransform(FVector2f(DropMinX, TrackPosition))), VerticalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
343   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, TrackAreaGeometry.ToPaintGeometry(FVector2f(VerticalBrush->ImageSize.X, TrackHeight), FSlateLayoutTransform(FVector2f(DropMaxX - VerticalBrush->ImageSize.X, TrackPosition))), VerticalBrush, ESlateDrawEffect::None, DashColor.GetSpecifiedColor())
351   Операция — LayerId++
353 Иначе
356   Объявляет — const FTableRowStyle* RowStyle = &FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
358   Объявляет — const FSlateBrush* Brush = (Preview.Zone == FAnimMixerDropPreview::EZone::AboveLayer) ? &RowStyle->DropIndicator_Above : &RowStyle->DropIndicator_Below;
362   Объявляет — FVector2D LocalSize(TrackAreaGeometry.GetLocalSize().X, PhysicalHeight);
363   Объявляет — FVector2D LocalPosition(0.0f, PhysicalTop.Y);
365   Объявляет — FGeometry LayerGeometry = TrackAreaGeometry.MakeChild( LocalSize, FSlateLayoutTransform(LocalPosition) );
370   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, LayerGeometry.ToPaintGeometry(), Brush, ESlateDrawEffect::None, Brush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
380 Возвращает LayerId
```

<a id="sym-275122"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ComputeDropPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 383 · function

```
TOptional<FAnimMixerDropPreview> UE::Sequencer::FAnimationMixerTrackModel::ComputeDropPreview(const FSectionVerticalDragContext & Context) const
```

AST · строки 383–541

```
385 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
386 Если (!Context.Section || !Context.DraggedSections || !MixerTrack)
388   Возвращает TOptional<FAnimMixerDropPreview>()
392 Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
395   Объявляет — const UMovieSceneSkeletalAnimationSection* SkeletalAnimationSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
398   Объявляет — const IMovieSceneAnimationMixerItemInterface* MixerItem = Cast<IMovieSceneAnimationMixerItemInterface>(Section);
399   Если (!SkeletalAnimationSection && (!MixerItem || !MixerItem->SupportsVerticalDragging()))
401     Возвращает TOptional<FAnimMixerDropPreview>()
406 Объявляет — TRange<FFrameNumber> DraggedSectionRange = TRange<FFrameNumber>::Empty();
407 Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
409   Если (Section)
411     Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
412     Если (!SectionRange.IsEmpty())
414       Записывает в DraggedSectionRange значение TRange<FFrameNumber>::Hull(DraggedSectionRange, SectionRange)
419 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = MixerTrack->GetLayers();
422 Объявляет — const bool bCtrlHeld = FSlateApplication::Get().GetModifierKeys().IsControlDown();
423 Объявляет — const int32 LastLayerIndex = Layers.Num() - 1;
426 Объявляет — int32 LastRowIndex = -1;
427 Перебор — for (TSharedPtr<FViewModel> ChildNode : const_cast<FAnimationMixerTrackModel*>(this)->GetChildren())
429   Объявляет — TViewModelPtr<FAnimationMixerLayerModel> LayerModel = ChildNode->CastThisShared<FAnimationMixerLayerModel>();
430   Если (!LayerModel)
432     Переходит к следующей итерации — continue;
435   Объявляет — int32 CurrentRowIndex = LayerModel->GetRowIndex();
437   Объявляет — FVirtualGeometry ChildVirtualGeometry;
438   Если (IGeometryExtension* ChildGeometryExtension = ChildNode->CastThis<IGeometryExtension>())
440     Записывает в ChildVirtualGeometry значение ChildGeometryExtension->GetVirtualGeometry()
443   Объявляет — float VirtualChildTop = ChildVirtualGeometry.Top;
444   Объявляет — float VirtualChildBottom = ChildVirtualGeometry.NestedBottom;
445   Объявляет — float VirtualChildHeight = VirtualChildBottom - VirtualChildTop;
448   Если (LastRowIndex == -1 && (Context.VirtualMousePos.Y <= VirtualChildTop || Context.LocalMousePos.Y <= 0))
450     Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::AboveLayer, 0, VirtualChildTop, VirtualChildBottom }
452   Иначе
452     Если (Context.VirtualMousePos.Y < VirtualChildBottom)
455       Объявляет — bool bIsChildTrackRow = IsRowOccupiedByChildTrack(CurrentRowIndex);
457       Объявляет — const float ZoneBoundary = FMath::Clamp(VirtualChildHeight * 0.25f, 3.0f, 10.0f);
458       Объявляет — float LocalMouseY = Context.VirtualMousePos.Y - VirtualChildTop;
460       Если (LocalMouseY < ZoneBoundary)
463         Если (bCtrlHeld)
465           Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::AboveLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom }
467         Иначе
470           Если (bIsChildTrackRow)
473             Возвращает TOptional<FAnimMixerDropPreview>()
475           Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::OntoLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom, DraggedSectionRange }
478       Иначе
478         Если (LocalMouseY > VirtualChildHeight - ZoneBoundary)
481           Если (bCtrlHeld)
483             Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::BelowLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom }
485           Иначе
488             Если (bIsChildTrackRow)
491               Возвращает TOptional<FAnimMixerDropPreview>()
493             Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::OntoLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom, DraggedSectionRange }
496         Иначе
499           Если (bIsChildTrackRow)
503             Если (bCtrlHeld || CurrentRowIndex == LastLayerIndex)
505               Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::BelowLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom }
507             Возвращает TOptional<FAnimMixerDropPreview>()
509           Иначе
512             Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::OntoLayer, CurrentRowIndex, VirtualChildTop, VirtualChildBottom, DraggedSectionRange }
517   Записывает в LastRowIndex значение CurrentRowIndex
521 Если (Context.VirtualMousePos.Y >= 0 && LastRowIndex >= 0)
524   Объявляет — FVirtualGeometry LastGeometry;
525   Перебор — for (TSharedPtr<FViewModel> ChildNode : const_cast<FAnimationMixerTrackModel*>(this)->GetChildren())
527     Объявляет — TViewModelPtr<FAnimationMixerLayerModel> LayerModel = ChildNode->CastThisShared<FAnimationMixerLayerModel>();
528     Если (LayerModel && LayerModel->GetRowIndex() == LastRowIndex)
530       Если (IGeometryExtension* ChildGeometryExtension = ChildNode->CastThis<IGeometryExtension>())
532         Записывает в LastGeometry значение ChildGeometryExtension->GetVirtualGeometry()
534       Выходит из ближайшего цикла или switch — break;
537   Возвращает FAnimMixerDropPreview{ FAnimMixerDropPreview::EZone::BelowLayer, LastRowIndex, LastGeometry.Top, LastGeometry.NestedBottom }
540 Возвращает TOptional<FAnimMixerDropPreview>()
```

<a id="sym-275123"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ApplyDropPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MVVM/AnimationMixerTrackModel.cpp, строка 543 · function

```
bool UE::Sequencer::FAnimationMixerTrackModel::ApplyDropPreview(const FAnimMixerDropPreview & Preview,const FSectionVerticalDragContext & Context)
```

AST · строки 543–728

```
545 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(GetTrack());
546 Если (!Context.DraggedSections || !Context.InitialSectionRowIndices || !MixerTrack)
548   Возвращает false
551 Объявляет — int32 TargetRowIndex = Preview.TargetRowIndex;
552 Объявляет — bool bInsertMode = (Preview.Zone == FAnimMixerDropPreview::EZone::AboveLayer || Preview.Zone == FAnimMixerDropPreview::EZone::BelowLayer);
556 Если (Preview.Zone == FAnimMixerDropPreview::EZone::BelowLayer)
558   Обновляет TargetRowIndex операцией += с 1
562 Объявляет — bool bNeedsRowChange = false;
563 Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
565   Если (Section && (Section->GetRowIndex() != TargetRowIndex || bInsertMode))
567     Записывает в bNeedsRowChange значение true
568     Выходит из ближайшего цикла или switch — break;
572 Если (!bNeedsRowChange)
574   Возвращает false
577 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& Layers = MixerTrack->GetLayers();
580 Объявляет — TSet<int32> AffectedRows;
584 Если (!bInsertMode)
586   Вызывает AffectedRows.Add(TargetRowIndex)
589 Если (bInsertMode)
592   Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
594     Если (Section)
596       Объявляет — int32 SourceRowIndex = Section->GetRowIndex();
597       Вызывает AffectedRows.Add(SourceRowIndex)
598       Если (SourceRowIndex >= 0 && SourceRowIndex < Layers.Num())
600         Объявляет — UMovieSceneAnimationMixerLayer* SourceLayer = Layers[SourceRowIndex];
601         Если (SourceLayer)
603           Вызывает SourceLayer->Modify()
604           Вызывает SourceLayer->RemoveSection(Section)
611   Вызывает ShiftRowsDownFromIndex(TargetRowIndex, *Context.DraggedSections)
614   Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& LayersAfterShift = MixerTrack->GetLayers();
615   Если (TargetRowIndex < LayersAfterShift.Num())
617     Если (UMovieSceneAnimationMixerLayer* TargetLayer = LayersAfterShift[TargetRowIndex])
619       Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
621         Если (Section)
623           Вызывает Section->Modify()
624           Вызывает TargetLayer->Modify()
625           Если (!TargetLayer->ContainsSection(Section))
627             Вызывает TargetLayer->AddSection(Section)
629           Вызывает Section->SetRowIndex(TargetRowIndex)
637   Объявляет — TSet<int32> ShiftedAffectedRows;
638   Перебор — for (int32 RowIndex : AffectedRows)
640     Если (RowIndex >= TargetRowIndex)
642       Вызывает ShiftedAffectedRows.Add(RowIndex + 1)
644     Иначе
646       Вызывает ShiftedAffectedRows.Add(RowIndex)
649   Записывает в AffectedRows значение MoveTemp(ShiftedAffectedRows)
652   Вызывает AffectedRows.Add(TargetRowIndex)
654 Иначе
657   Если (TargetRowIndex < Layers.Num())
659     Если (UMovieSceneAnimationMixerLayer* TargetLayer = Layers[TargetRowIndex])
661       Перебор — for (UMovieSceneSection* Section : *Context.DraggedSections)
663         Если (Section && Section->GetRowIndex() != TargetRowIndex)
665           Вызывает Section->Modify()
668           Объявляет — int32 SourceRowIndex = Section->GetRowIndex();
669           Вызывает AffectedRows.Add(SourceRowIndex)
670           Если (SourceRowIndex >= 0 && SourceRowIndex < Layers.Num())
672             Если (UMovieSceneAnimationMixerLayer* SourceLayer = Layers[SourceRowIndex])
674               Вызывает SourceLayer->Modify()
675               Вызывает SourceLayer->RemoveSection(Section)
680           Вызывает TargetLayer->Modify()
681           Если (!TargetLayer->ContainsSection(Section))
683             Вызывает TargetLayer->AddSection(Section)
685           Вызывает Section->SetRowIndex(TargetRowIndex)
693 Вызывает MixerTrack->UpdateTransitionsForRows(AffectedRows)
696 Вызывает ForceUpdate()
703 Объявляет — const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>>& CurrentLayers = MixerTrack->GetLayers();
704 Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
705 Перебор — for (int32 AffectedRow : AffectedRows)
707   Если (AffectedRow < 0 || AffectedRow >= CurrentLayers.Num())
709     Переходит к следующей итерации — continue;
711   Объявляет — UMovieSceneAnimationMixerLayer* AffectedLayer = CurrentLayers[AffectedRow];
712   Если (!AffectedLayer)
714     Переходит к следующей итерации — continue;
716   Перебор — for (TViewModelPtr<FAnimationMixerLayerModel> LayerModel : OutlinerChildren.IterateSubList<FAnimationMixerLayerModel>())
718     Если (LayerModel && LayerModel->GetLayer() == AffectedLayer)
720       Вызывает LayerModel->SetExpansion(LayerModel->IsExpanded())
721       Выходит из ближайшего цикла или switch — break;
727 Возвращает true
```

<a id="sym-275124"></a>

## DisableMixerTrackHelper

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 26 · function

```
bool DisableMixerTrackHelper(UMovieSceneSignedObject * InObject,bool bInEvalDisabled)
```

AST · строки 26–67

```
28 Объявляет — bool bWasChanged = false;
29 Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(InObject))
31   Если (Track->GetMaxRowIndex() == 0)
33     Если (Track->IsEvalDisabled() != bInEvalDisabled)
35       Записывает в bWasChanged значение true
36       Вызывает Track->Modify()
37       Вызывает Track->SetEvalDisabled(bInEvalDisabled)
40   Иначе
42     Цикл — for (int32 RowIndex = 0; RowIndex <= Track->GetMaxRowIndex(); ++RowIndex)
44       Если (Track->IsRowEvalDisabled(RowIndex) != bInEvalDisabled)
46         Записывает в bWasChanged значение true
47         Вызывает Track->Modify()
48         Вызывает Track->SetRowEvalDisabled(bInEvalDisabled, RowIndex)
53 Иначе
53   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(InObject))
55     Если (UMovieSceneTrack* SectionParent = Section->GetTypedOuter<UMovieSceneTrack>())
57       Объявляет — int32 RowIndex = Section->GetRowIndex();
58       Если (SectionParent->IsRowEvalDisabled(RowIndex) != bInEvalDisabled)
60         Записывает в bWasChanged значение true
61         Вызывает SectionParent->Modify()
62         Вызывает SectionParent->SetRowEvalDisabled(bInEvalDisabled, RowIndex)
66 Возвращает bWasChanged
```

<a id="sym-275125"></a>

## FMixerLinkedAnimTrackProvider::HasMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 69 · function

```
bool FMixerLinkedAnimTrackProvider::HasMixerTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

AST · строки 69–86

```
71 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
72 Если (!SequencerPtr.IsValid() || !SequencerPtr->GetFocusedMovieSceneSequence() || !SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
74   Возвращает false
76 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
77 Объявляет — TArray<UMovieSceneTrack*> MixerTracks = MovieScene->FindTracks(UMovieSceneAnimationMixerTrack::StaticClass(), InBindingID, NAME_None);
78 Перебор — for (UMovieSceneTrack* Track : MixerTracks)
80   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
82     Возвращает true
85 Возвращает false
```

<a id="sym-275126"></a>

## FMixerLinkedAnimTrackProvider::FindMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 88 · function

```
TPair<UMovieSceneAnimationMixerTrack *,UMovieSceneSection * > FMixerLinkedAnimTrackProvider::FindMixerTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

AST · строки 88–137

```
90 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> Pair(nullptr, nullptr);
92 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
93 Если (!SequencerPtr.IsValid() || !SequencerPtr->GetFocusedMovieSceneSequence() || !SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
95   Возвращает Pair
98 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, InBindingID);
99 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
100 Объявляет — TArray<UMovieSceneTrack*> MixerTracks = MovieScene->FindTracks(UMovieSceneAnimationMixerTrack::StaticClass(), InBindingID, NAME_None);
102 Перебор — for (UMovieSceneTrack* Track : MixerTracks)
104   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
106     Если (UMovieSceneSkeletalAnimationTrack* ChildTrack = FindLinkedChildTrack(MixerTrack, LinkedItems))
108       Объявляет — TArray<UMovieSceneSection*> Sections = ChildTrack->GetAllSections();
109       Цикл — for (int32 Index = 0; Index < LinkedItems.Num(); ++Index)
111         Объявляет — FLevelSequenceAnimSequenceLinkItem* Item = LinkedItems[Index];
112         Если (Item && Item->bAutoBake == true)
114           Объявляет — UAnimSequence* LinkedAnimSequence = Item->ResolveAnimSequence();
115           Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
117             Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Sections[SectionIndex]))
119               Если (LinkedAnimSequence && LinkedAnimSequence == AnimSection->Params.Animation)
121                 Записывает в Pair.Key значение MixerTrack
122                 Записывает в Pair.Value значение AnimSection
123                 Возвращает Pair
130     Если (Pair.Key == nullptr)
132       Записывает в Pair.Key значение MixerTrack
136 Возвращает Pair
```

<a id="sym-275127"></a>

## FMixerLinkedAnimTrackProvider::FindLinkedChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 139 · function

```
UMovieSceneSkeletalAnimationTrack * FMixerLinkedAnimTrackProvider::FindLinkedChildTrack(UMovieSceneAnimationMixerTrack * MixerTrack,const TArray<FLevelSequenceAnimSequenceLinkItem * > & LinkedItems) const
```

AST · строки 139–171

```
143 Объявляет — TArray<TObjectPtr<UMovieSceneTrack>> ChildTracks;
144 Вызывает MixerTrack->GetAllChildTracks(ChildTracks)
146 Перебор — for (const TObjectPtr<UMovieSceneTrack>& ChildTrack : ChildTracks)
148   Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(ChildTrack.Get()))
150     Объявляет — const TArray<UMovieSceneSection*>& Sections = AnimTrack->GetAllSections();
151     Перебор — for (FLevelSequenceAnimSequenceLinkItem* Item : LinkedItems)
153       Если (Item && Item->bAutoBake)
155         Объявляет — UAnimSequence* LinkedAnimSequence = Item->ResolveAnimSequence();
156         Перебор — for (UMovieSceneSection* Section : Sections)
158           Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section))
160             Если (LinkedAnimSequence && LinkedAnimSequence == AnimSection->Params.Animation)
162               Возвращает AnimTrack
170 Возвращает nullptr
```

<a id="sym-275128"></a>

## FMixerLinkedAnimTrackProvider::CanHandleBinding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 173 · function

```
bool FMixerLinkedAnimTrackProvider::CanHandleBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

Возвращает результат HasMixerTrack с аргументами InSequencer, InBindingID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает HasMixerTrack(InSequencer, InBindingID)
```

<a id="sym-275129"></a>

## FMixerLinkedAnimTrackProvider::GetLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 179 · function

```
UMovieSceneTrack * FMixerLinkedAnimTrackProvider::GetLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

AST · строки 179–190

```
181 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> MixerTrack = FindMixerTrack(InSequencer, InBindingID);
182 Если (MixerTrack.Value)
184   Если (UMovieSceneTrack* Track = MixerTrack.Value->GetTypedOuter<UMovieSceneTrack>())
186     Возвращает Track
189 Возвращает nullptr
```

<a id="sym-275130"></a>

## FMixerLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 192 · function

```
UMovieSceneTrack * FMixerLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,FCommonAnimationTrackEditor & InTrackEditor)
```

AST · строки 192–280

```
198 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
199 Если (!SequencerPtr.IsValid() || !SequencerPtr->GetFocusedMovieSceneSequence() || !SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
201   Возвращает nullptr
204 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> MixerTrackSection = FindMixerTrack(InSequencer, InBindingID);
205 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrackSection.Key;
206 Если (MixerTrack == nullptr)
208   Возвращает nullptr
210 Если (MixerTrackSection.Value)
212   Возвращает MixerTrackSection.Key
216 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
217 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateMixerLinkedAnimTrack_Transaction", "Create Mixer Linked Anim Track"));
218 Вызывает MovieScene->Modify()
221 Объявляет — int32 NextRow = MixerTrack->ComputeNextAvailableRowIndex();
222 Объявляет — UMovieSceneTrack* NewChildTrack = MixerTrack->AddChildTrack(InBindingID, UMovieSceneSkeletalAnimationTrack::StaticClass(), NextRow);
223 Объявляет — UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(NewChildTrack);
224 Если (!AnimTrack)
226   Возвращает nullptr
229 Вызывает AnimTrack->Modify()
230 Объявляет — const FString TrackName = TEXT("(Linked)");
231 Вызывает AnimTrack->SetDisplayName(FText::FromString(TrackName))
232 Вызывает AnimTrack->SetColorTint(UMovieSceneSkeletalAnimationTrack::LinkedAnimSeqTrackColor)
233 Объявляет — USkeletalMeshComponent* SkelMeshComp = FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(InBindingID, SequencerPtr);
234 Объявляет — USkeleton* Skeleton = FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(InBindingID, SequencerPtr);
237 Объявляет — bool bNeedToCreateLinkedAnim = true;
238 Объявляет — int32 LinkedItemNum = INDEX_NONE;
239 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(SequencerPtr, InBindingID);
240 Если (LinkedItems.Num() > 0)
242   Цикл — for (int32 LinkedIndex = 0; LinkedIndex < LinkedItems.Num(); ++LinkedIndex)
244     Объявляет — FLevelSequenceAnimSequenceLinkItem* LinkedItem = LinkedItems[LinkedIndex];
245     Если (LinkedItem && LinkedItem->bUseCustomTimeRange == false)
247       Записывает в bNeedToCreateLinkedAnim значение false
248       Записывает в LinkedItemNum значение LinkedIndex
252 Если (bNeedToCreateLinkedAnim)
254   Вызывает InTrackEditor.CreateLinkedAnimationSequence(SkelMeshComp, Skeleton, InBindingID, bNeedToCreateLinkedAnim)
255   Записывает в LinkedItems значение FCommonAnimationTrackEditor::GetLinkedAnimSequences(SequencerPtr, InBindingID)
256   Записывает в LinkedItemNum значение LinkedItems.Num() - 1
259 Если (LinkedItems.Num() > 0 && LinkedItemNum != INDEX_NONE)
261   Если (FLevelSequenceAnimSequenceLinkItem* LinkedItem = LinkedItems[LinkedItemNum])
263     Объявляет — UAnimSequence* AnimSequence = LinkedItem->ResolveAnimSequence();
264     Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = SequencerPtr->GetSubSequenceRange();
265     Объявляет — TRange<FFrameNumber> Range = OptionalRange.IsSet() ? OptionalRange.GetValue() : SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
266     Объявляет — FFrameNumber Frame = Range.GetLowerBoundValue();
267     Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->AddNewAnimationOnRow(Frame, AnimSequence, 0));
268     Если (NewSection)
270       Записывает в LinkedItem->bUseCustomTimeRange значение false
271       Записывает в LinkedItem->bAutoBake значение true
272       Вызывает NewSection->SetRange(Range)
273       Вызывает NewChildTrack->SetEvalDisabled(true)
274       Возвращает NewChildTrack
279 Возвращает nullptr
```

<a id="sym-275131"></a>

## FMixerLinkedAnimTrackProvider::IsolateLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 282 · function

```
bool FMixerLinkedAnimTrackProvider::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,bool bIsolate)
```

AST · строки 282–381

```
284 Объявляет — bool bWasChanged = false;
286 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
287 Если (!SequencerPtr.IsValid() || !SequencerPtr->GetFocusedMovieSceneSequence() || !SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
289   Возвращает bWasChanged
292 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, InBindingID);
293 Если (LinkedItems.Num() == 0)
295   Возвращает bWasChanged
298 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
299 Объявляет — TArray<UMovieSceneTrack*> AllTracks = MovieScene->FindTracks(UMovieSceneTrack::StaticClass(), InBindingID, NAME_None);
302 Объявляет — UMovieSceneAnimationMixerTrack* LinkedMixerTrack = nullptr;
303 Объявляет — UMovieSceneSkeletalAnimationTrack* ChildMixerTrack = nullptr;
304 Перебор — for (UMovieSceneTrack* Track : AllTracks)
306   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
308     Записывает в ChildMixerTrack значение FindLinkedChildTrack(MixerTrack, LinkedItems)
309     Если (ChildMixerTrack)
311       Записывает в LinkedMixerTrack значение MixerTrack
312       Выходит из ближайшего цикла или switch — break;
317 Перебор — for (UMovieSceneTrack* Track : AllTracks)
319   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
322     Если (MixerTrack == LinkedMixerTrack)
324       Объявляет — TArray<UMovieSceneSection*> Sections = MixerTrack->GetAllSections();
325       Перебор — for (UMovieSceneSection* Section : Sections)
327         Если (DisableMixerTrackHelper(Section, bIsolate))
329           Записывает в bWasChanged значение true
333     Если (MixerTrack != LinkedMixerTrack)
336       Если (DisableMixerTrackHelper(MixerTrack, bIsolate))
338         Записывает в bWasChanged значение true
342   Иначе
342     Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
345       Если (ChildMixerTrack == AnimTrack)
347         Если (DisableMixerTrackHelper(AnimTrack, !bIsolate))
349           Записывает в bWasChanged значение true
353       Иначе
353         Если (DisableMixerTrackHelper(AnimTrack, bIsolate))
355           Записывает в bWasChanged значение true
358     Иначе
361       Объявляет — FString TrackName = Track->GetClass()->GetName();
362       Если (TrackName == FString("MovieSceneControlRigParameterTrack"))
364         Если (DisableMixerTrackHelper(Track, bIsolate))
366           Записывает в bWasChanged значение true
372 Если (USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>())
374   Если (TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr))
376     Вызывает SequencerBaker->IgnoreLastChange()
380 Возвращает bWasChanged
```

<a id="sym-275132"></a>

## FMixerLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 383 · function

```
void FMixerLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID)
```

AST · строки 383–432

```
385 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
386 Если (!SequencerPtr.IsValid())
388   Завершает вызов без значения
390 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
391 Если (!LevelSequence || !LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
393   Завершает вызов без значения
396 Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = SequencerPtr->GetSubSequenceRange();
397 Объявляет — TRange<FFrameNumber> Range = OptionalRange.IsSet() ? OptionalRange.GetValue() : SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
399 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, InBindingID);
400 Если (LinkedItems.Num() == 0)
402   Завершает вызов без значения
405 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> MixerTrackSection = FindMixerTrack(InSequencer, InBindingID);
407 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrackSection.Key;
408 Если (!MixerTrack)
410   Завершает вызов без значения
413 Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(MixerTrackSection.Value))
415   Если (AnimSection->GetRange() != Range)
417     Вызывает AnimSection->Modify()
418     Вызывает AnimSection->SetRange(Range)
421   Если (UAnimSequenceBase* Animation = AnimSection->Params.Animation)
423     Если (Animation->HasRootMotion() && !AnimSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
425       Вызывает AnimSection->Modify()
426       Объявляет — UMovieSceneRootMotionSettingsDecoration* RootMotionSettings = NewObject<UMovieSceneRootMotionSettingsDecoration>( AnimSection, UMovieSceneRootMotionSettingsDecoration::StaticClass(), NAME_None, RF_Transactional);
428       Вызывает AnimSection->AddDecoration(RootMotionSettings)
```

<a id="sym-275133"></a>

## FMixerLinkedAnimTrackProvider::TryBakeLinkedAnimSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 434 · function

```
bool FMixerLinkedAnimTrackProvider::TryBakeLinkedAnimSequence(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,UAnimSequence * InAnimSequence,const FLevelSequenceAnimSequenceLinkItem & InLinkItem)
```

AST · строки 434–488

```
440 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
441 Если (!SequencerPtr.IsValid() || !InAnimSequence)
443   Возвращает false
446 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> MixerTrackPair = FindMixerTrack(InSequencer, InBindingID);
447 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrackPair.Key;
448 Если (!MixerTrack)
450   Возвращает false
453 Объявляет — USkeletalMeshComponent* SkelMeshComp = FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(InBindingID, SequencerPtr);
454 Если (!SkelMeshComp)
456   Возвращает false
459 Объявляет — UAnimSeqExportOption* ExportOptions = NewObject<UAnimSeqExportOption>(GetTransientPackage(), NAME_None);
460 Записывает в ExportOptions->bExportTransforms значение InLinkItem.bExportTransforms
461 Записывает в ExportOptions->bExportMorphTargets значение InLinkItem.bExportMorphTargets
462 Записывает в ExportOptions->bExportAttributeCurves значение InLinkItem.bExportAttributeCurves
463 Записывает в ExportOptions->bExportMaterialCurves значение InLinkItem.bExportMaterialCurves
464 Записывает в ExportOptions->bSkipCurvesWithZeroValue значение InLinkItem.bSkipCurvesWithZeroValue
465 Записывает в ExportOptions->bRecordInWorldSpace значение InLinkItem.bRecordInWorldSpace
466 Записывает в ExportOptions->bEvaluateAllSkeletalMeshComponents значение InLinkItem.bEvaluateAllSkeletalMeshComponents
467 Записывает в ExportOptions->bSetRetargetSourceAsset значение InLinkItem.bSetRetargetSourceAsset
468 Записывает в ExportOptions->Interpolation значение InLinkItem.Interpolation
469 Записывает в ExportOptions->CurveInterpolation значение InLinkItem.CurveInterpolation
470 Записывает в ExportOptions->IncludeAnimationNames значение InLinkItem.IncludeAnimationNames
471 Записывает в ExportOptions->ExcludeAnimationNames значение InLinkItem.ExcludeAnimationNames
472 Записывает в ExportOptions->bRemoveExcludedCurves значение InLinkItem.bRemoveExcludedCurves
473 Записывает в ExportOptions->WarmUpFrames значение InLinkItem.WarmUpFrames
474 Записывает в ExportOptions->DelayBeforeStart значение InLinkItem.DelayBeforeStart
475 Записывает в ExportOptions->bUseCustomTimeRange значение InLinkItem.bUseCustomTimeRange
476 Записывает в ExportOptions->CustomStartFrame значение InLinkItem.CustomStartFrame
477 Записывает в ExportOptions->CustomEndFrame значение InLinkItem.CustomEndFrame
478 Записывает в ExportOptions->CustomDisplayRate значение InLinkItem.CustomDisplayRate
479 Записывает в ExportOptions->bUseCustomFrameRate значение InLinkItem.bUseCustomFrameRate
480 Записывает в ExportOptions->CustomFrameRate значение InLinkItem.CustomFrameRate
481 Записывает в ExportOptions->bTransactRecording значение false
483 Объявляет — const bool bResult = UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence( SequencerPtr, InAnimSequence, ExportOptions, SkelMeshComp, MixerTrack);
486 Вызывает ExportOptions->MarkAsGarbage()
487 Возвращает bResult
```

<a id="sym-275134"></a>

## FMixerLinkedAnimTrackProvider::DeleteLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.cpp, строка 490 · function

```
bool FMixerLinkedAnimTrackProvider::DeleteLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID)
```

AST · строки 490–505

```
492 Объявляет — TPair<UMovieSceneAnimationMixerTrack*, UMovieSceneSection*> MixerTrackPair = FindMixerTrack(InSequencer, InBindingID);
493 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrackPair.Key;
494 Объявляет — UMovieSceneSection* Section = MixerTrackPair.Value;
496 Если (MixerTrack && Section)
498   Если (UMovieSceneTrack* ChildTrack = Section->GetTypedOuter<UMovieSceneTrack>())
500     Вызывает MixerTrack->RemoveChildTrack(ChildTrack)
501     Возвращает true
504 Возвращает false
```

<a id="sym-275135"></a>

## FMixerLinkedAnimTrackProvider::FMixerLinkedAnimTrackProvider

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 22 · function

```
FMixerLinkedAnimTrackProvider::FMixerLinkedAnimTrackProvider(UE::Sequencer::FAnimationMixerTrackEditor * InTrackEditor)
```

AST · строки 22–24

```
23 Инициализирует — : TrackEditor(InTrackEditor)
24 Пустое тело функции.
```

<a id="sym-275136"></a>

## FMixerLinkedAnimTrackProvider::GetLinkedAnimTrackPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 27 · function

```
int32 FMixerLinkedAnimTrackProvider::GetLinkedAnimTrackPriority() const
```

AST · строки 27–27

```
27 Возвращает 50
```

<a id="sym-275137"></a>

## FMixerLinkedAnimTrackProvider::CanHandleBinding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 28 · prototype

```
bool FMixerLinkedAnimTrackProvider::CanHandleBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275128)

<a id="sym-275138"></a>

## FMixerLinkedAnimTrackProvider::GetLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 29 · prototype

```
UMovieSceneTrack * FMixerLinkedAnimTrackProvider::GetLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InInBindingID) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275129)

<a id="sym-275139"></a>

## FMixerLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 30 · prototype

```
UMovieSceneTrack * FMixerLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,UE::Sequencer::FCommonAnimationTrackEditor & TrackEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-275140"></a>

## FMixerLinkedAnimTrackProvider::IsolateLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 31 · prototype

```
bool FMixerLinkedAnimTrackProvider::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,bool bIsolate)
```

[Разбор связанной реализации](symbols-0276.md#sym-275131)

<a id="sym-275141"></a>

## FMixerLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 32 · prototype

```
void FMixerLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID)
```

[Разбор связанной реализации](symbols-0276.md#sym-275132)

<a id="sym-275142"></a>

## FMixerLinkedAnimTrackProvider::DeleteLinkedAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 33 · prototype

```
bool FMixerLinkedAnimTrackProvider::DeleteLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID)
```

[Разбор связанной реализации](symbols-0276.md#sym-275134)

<a id="sym-275143"></a>

## FMixerLinkedAnimTrackProvider::TryBakeLinkedAnimSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 34 · prototype

```
bool FMixerLinkedAnimTrackProvider::TryBakeLinkedAnimSequence(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID,UAnimSequence * InAnimSequence,const FLevelSequenceAnimSequenceLinkItem & InLinkItem)
```

[Разбор связанной реализации](symbols-0276.md#sym-275133)

<a id="sym-275144"></a>

## FMixerLinkedAnimTrackProvider::HasMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 42 · prototype

```
bool FMixerLinkedAnimTrackProvider::HasMixerTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InInBindingID) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275125)

Комментарий исходника

```
Whether or not it has a mixer track
```

<a id="sym-275145"></a>

## FMixerLinkedAnimTrackProvider::FindMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 45 · prototype

```
TPair<UMovieSceneAnimationMixerTrack *,UMovieSceneSection * > FMixerLinkedAnimTrackProvider::FindMixerTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid InBindingID) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275126)

Комментарий исходника

```
Find the MixerTrack on the binding and associated section, if any. It may return a mixer track with no section, which means
we still need to create the section
```

<a id="sym-275146"></a>

## FMixerLinkedAnimTrackProvider::FindLinkedChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerLinkedAnimTrackProvider.h, строка 47 · prototype

```
UMovieSceneSkeletalAnimationTrack * FMixerLinkedAnimTrackProvider::FindLinkedChildTrack(UMovieSceneAnimationMixerTrack * MixerTrack,const TArray<struct FLevelSequenceAnimSequenceLinkItem * > & LinkedItems) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275127)

Комментарий исходника

```
Find the child skeletal animation track inside a MixerTrack that contains the linked anim sequence.
```

<a id="sym-275147"></a>

## UE::Sequencer::FMixerRootMotionTrail::FMixerRootMotionTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 22 · function

```
UE::Sequencer::FMixerRootMotionTrail::FMixerRootMotionTrail(UMovieSceneAnimationMixerTrack * InMixerTrack,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 22–42

```
25 Инициализирует — : FTrail(InMixerTrack) , WeakMixerTrack(InMixerTrack) , WeakSequencer(InSequencer)
29 Записывает в CalculatedArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
30 Записывает в ArrayOfTransforms значение MakeShared<FArrayOfTransforms>()
33 Объявляет — TSharedPtr<FArrayOfTransforms> DummyParentTransforms = MakeShared<FArrayOfTransforms>();
35 Записывает в DrawInfo значение MakeUnique<FTrajectoryDrawInfo>( UMotionTrailToolOptions::GetTrailOptions()->TrailStyle, UMotionTrailToolOptions::GetTrailOptions()->DefaultColor, ArrayOfTransforms, DummyParentTransforms)
41 Записывает в KeyTool значение MakeUnique<FMixerTrailKeyTool>(this)
```

<a id="sym-275148"></a>

## UE::Sequencer::FMixerRootMotionTrail::~FMixerRootMotionTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 44 · prototype

```
UE::Sequencer::FMixerRootMotionTrail::~FMixerRootMotionTrail()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-275149"></a>

## UE::Sequencer::FMixerRootMotionTrail::UpdateTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 46 · function

```
FTrailCurrentStatus UE::Sequencer::FMixerRootMotionTrail::UpdateTrail(const FNewSceneContext & NewSceneContext)
```

AST · строки 46–68

```
48 Объявляет — FTrailCurrentStatus Status;
50 Если (!WeakMixerTrack.IsValid())
52   Записывает в Status.CacheState значение ETrailCacheState::Dead
53   Возвращает Status
56 Если (bForceEvaluateNextTick)
58   Записывает в Status.CacheState значение ETrailCacheState::Stale
59   Записывает в bForceEvaluateNextTick значение false
61 Иначе
63   Записывает в Status.CacheState значение ETrailCacheState::UpToDate
66 Записывает в CacheState значение Status.CacheState
67 Возвращает Status
```

<a id="sym-275150"></a>

## UE::Sequencer::FMixerRootMotionTrail::UpdateFinished

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 70 · function

```
void UE::Sequencer::FMixerRootMotionTrail::UpdateFinished(const TRange<FFrameNumber> & UpdatedRange,const TArray<int32> & IndicesToCalcluate,bool bDoneCalcuating)
```

AST · строки 70–96

```
72 Если (CalculatedArrayOfTransforms.IsValid() && ArrayOfTransforms.IsValid())
75   Если (ArrayOfTransforms->Num() != CalculatedArrayOfTransforms->Num())
77     Вызывает ArrayOfTransforms->SetNum(CalculatedArrayOfTransforms->Num())
80   Перебор — for (int32 Index : IndicesToCalcluate)
82     Если (Index >= 0 && Index < CalculatedArrayOfTransforms->Num())
84       Записывает в ArrayOfTransforms->Transforms[Index] значение CalculatedArrayOfTransforms->Transforms[Index]
89 Вызывает CachedDrawData.PointsToDraw.SetNum(0)
90 Записывает в CacheState значение ETrailCacheState::UpToDate
92 Если (bDoneCalcuating && !bIsTracking)
94   Вызывает KeyTool->BuildKeys()
```

<a id="sym-275151"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 98 · function

```
FText UE::Sequencer::FMixerRootMotionTrail::GetName() const
```

AST · строки 98–105

```
100 Если (UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get())
102   Возвращает MixerTrack->GetDisplayName()
104 Возвращает LOCTEXT("InvalidTrail", "Invalid Mixer Trail")
```

<a id="sym-275152"></a>

## UE::Sequencer::FMixerRootMotionTrail::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 107 · function

```
void UE::Sequencer::FMixerRootMotionTrail::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

AST · строки 107–135

```
109 Если (CachedDrawData.PointsToDraw.Num() < 2)
111   Завершает вызов без значения
114 Объявляет — const float TrailThickness = UMotionTrailToolOptions::GetTrailOptions()->TrailThickness;
115 Объявляет — FVector LastPoint = CachedDrawData.PointsToDraw[0];
117 Цикл — for (int32 Idx = 1; Idx < CachedDrawData.PointsToDraw.Num(); Idx++)
119   Объявляет — const FVector CurPoint = CachedDrawData.PointsToDraw[Idx];
120   Объявляет — const FLinearColor CurColor = (Idx - 1 < CachedDrawData.Color.Num()) ? CachedDrawData.Color[Idx - 1] : FLinearColor::White;
123   Вызывает PDI->DrawLine(LastPoint, CurPoint, CurColor, SDPG_Foreground, TrailThickness)
124   Записывает в LastPoint значение CurPoint
128 Если (CurrentFramesInfo)
130   Вызывает KeyTool->UpdateViewRange(CurrentFramesInfo->ViewRange)
134 Вызывает KeyTool->Render(Guid, View, PDI, bTrailIsEvaluating)
```

<a id="sym-275153"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetTrajectoryPointsForDisplay

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 137 · function

```
void UE::Sequencer::FMixerRootMotionTrail::GetTrajectoryPointsForDisplay(const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector> & OutPoints,TArray<FFrameNumber> & OutFrames)
```

AST · строки 137–153

```
143 Если (FTrajectoryDrawInfo* DI = GetDrawInfo())
145   Вызывает DI->GetTrajectoryPointsForDisplay( FTransform::Identity, FTransform::Identity, InCurrentFramesInfo, bIsEvaluating, OutPoints, OutFrames)
```

<a id="sym-275154"></a>

## UE::Sequencer::FMixerRootMotionTrail::ReadyToDrawTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 155 · function

```
void UE::Sequencer::FMixerRootMotionTrail::ReadyToDrawTrail(FColorState & ColorState,const FCurrentFramesInfo * InCurrentFramesInfo,bool bIsEvaluating,bool bIsPinned)
```

AST · строки 155–200

```
161 Если (!InCurrentFramesInfo)
163   Завершает вызов без значения
166 Записывает в CurrentFramesInfo значение InCurrentFramesInfo
170 Если (!bIsTracking)
172   Вызывает KeyTool->UpdateKeys()
175 Вызывает ColorState.ReadyForTrail(bIsPinned, GetDrawInfo()->GetStyle())
176 Объявляет — bool bCalculateColor = (ColorState.GetStyle() == EMotionTrailTrailStyle::Time || ColorState.GetStyle() == EMotionTrailTrailStyle::Dashed);
178 Если (InCurrentFramesInfo->CurrentFrames.Num() > 0)
180   Если (!InCurrentFramesInfo->bViewRangeIsEvalRange || CachedDrawData.PointsToDraw.Num() != CachedDrawData.Color.Num() || CachedDrawData.PointsToDraw.Num() != InCurrentFramesInfo->CurrentFrames.Num() || CachedDrawData.Color.Num() != InCurrentFramesInfo->CurrentFrames.Num())
185     Вызывает GetTrajectoryPointsForDisplay(*InCurrentFramesInfo, bIsEvaluating, CachedDrawData.PointsToDraw, CachedDrawData.Frames)
187     Записывает в bCalculateColor значение true
189   Если (CachedDrawData.PointsToDraw.Num() > 1 && bCalculateColor)
191     Вызывает CachedDrawData.Color.SetNum(CachedDrawData.PointsToDraw.Num())
192     Цикл — for (int32 Idx = 1; Idx < CachedDrawData.PointsToDraw.Num(); Idx++)
194       Объявляет — const FFrameNumber CurFrame = CachedDrawData.Frames[Idx - 1];
195       Вызывает GetColor(CurFrame, ColorState)
196       Записывает в CachedDrawData.Color[Idx - 1] значение ColorState.CalculatedColor
```

<a id="sym-275155"></a>

## UE::Sequencer::FMixerRootMotionTrail::ClearCachedData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 202 · function

```
void UE::Sequencer::FMixerRootMotionTrail::ClearCachedData()
```

AST · строки 202–207

```
204 Вызывает CachedDrawData.PointsToDraw.SetNum(0)
205 Вызывает CachedDrawData.Frames.SetNum(0)
206 Вызывает CachedDrawData.Color.SetNum(0)
```

<a id="sym-275156"></a>

## UE::Sequencer::FMixerRootMotionTrail::HandleObjectsChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 209 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 209–234

```
211 Объявляет — bool bChanged = FTrail::HandleObjectsChanged(ReplacementMap);
213 Если (UObject* const* NewObject = ReplacementMap.Find(WeakMixerTrack.Get()))
215   Записывает в WeakMixerTrack значение Cast<UMovieSceneAnimationMixerTrack>(*NewObject)
216   Записывает в bChanged значение true
219 Перебор — for (TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>& WeakDec : Decorations)
221   Если (UObject* const* NewDec = ReplacementMap.Find(WeakDec.Get()))
223     Записывает в WeakDec значение Cast<UMovieSceneRootMotionSettingsDecoration>(*NewDec)
224     Записывает в bChanged значение true
227 Если (bChanged)
229   Объявляет — TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> DecCopy = Decorations;
230   Вызывает KeyTool->SetDecorations(MoveTemp(DecCopy))
233 Возвращает bChanged
```

<a id="sym-275157"></a>

## UE::Sequencer::FMixerRootMotionTrail::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 236 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

AST · строки 236–250

```
238 Объявляет — bool bHandled = KeyTool->HandleClick(Guid, InViewportClient, HitProxy, Click);
239 Если (bHandled && KeyTool->IsSelected())
243   Если (UAnimationMixerTrackEditMode* MixerEditMode = Cast<UAnimationMixerTrackEditMode>( GLevelEditorModeTools().GetActiveScriptableMode(UAnimationMixerTrackEditMode::ModeName)))
246     Вызывает MixerEditMode->SelectNone()
249 Возвращает bHandled
```

<a id="sym-275158"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 252 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected() const
```

Возвращает результат KeyTool->IsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает KeyTool->IsSelected()
```

<a id="sym-275159"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 257 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

Возвращает результат KeyTool->IsSelected с аргументами OutVectorPosition, OutRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает KeyTool->IsSelected(OutVectorPosition, OutRotation)
```

<a id="sym-275160"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 262 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected(TArray<FVector> & OutVectorPositions) const
```

Возвращает результат KeyTool->IsSelected с аргументами OutVectorPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает KeyTool->IsSelected(OutVectorPositions)
```

<a id="sym-275161"></a>

## UE::Sequencer::FMixerRootMotionTrail::SelectNone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 267 · function

```
void UE::Sequencer::FMixerRootMotionTrail::SelectNone()
```

Передаёт управление KeyTool->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает KeyTool->ClearSelection()
```

<a id="sym-275162"></a>

## UE::Sequencer::FMixerRootMotionTrail::StartTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 272 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::StartTracking()
```

AST · строки 272–284

```
274 Если (!KeyTool->IsSelected())
276   Возвращает false
278 Записывает в bIsTracking значение true
281 Вызывает DragState.SnapshotFromDecoration(KeyTool->GetPrimarySelectedKeyDecoration(), FFrameTime(KeyTool->GetPrimarySelectedKeyTime()))
283 Возвращает true
```

<a id="sym-275163"></a>

## UE::Sequencer::FMixerRootMotionTrail::ApplyDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 286 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

AST · строки 286–361

```
288 Если (!KeyTool->IsSelected())
290   Возвращает false
293 Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = KeyTool->GetPrimarySelectedKeyDecoration();
294 Если (!Decoration)
296   Возвращает false
299 Объявляет — TSharedPtr<ISequencer> SequencerPin = WeakSequencer.Pin();
300 Объявляет — const EAutoChangeMode AutoChangeMode = SequencerPin ? SequencerPin->GetAutoChangeMode() : EAutoChangeMode::None;
301 Объявляет — const bool bShouldAutoKey = (AutoChangeMode == EAutoChangeMode::AutoKey || AutoChangeMode == EAutoChangeMode::All);
307 Объявляет — const bool bWorldSpace = (EMovieSceneRootMotionSpace)Decoration->RootMotionSpace.GetDefault().Get( (uint8)EMovieSceneRootMotionSpace::AnimationSpace) == EMovieSceneRootMotionSpace::WorldSpace;
309 Объявляет — const FTransform ComponentTransform = WeakBoundComponent.IsValid() ? WeakBoundComponent->GetComponentTransform() : FTransform::Identity;
313 Объявляет — UAnimationMixerTrackEditMode* MixerEditMode = Cast<UAnimationMixerTrackEditMode>( GLevelEditorModeTools().GetActiveScriptableMode(UAnimationMixerTrackEditMode::ModeName));
315 Объявляет — const FQuat AccumulatedRotation = MixerEditMode ? MixerEditMode->GetCachedAnimSpaceAccumulatedRotation(Decoration->GetTypedOuter<UMovieSceneSection>()) : FQuat::Identity;
319 Вызывает DragState.AccumulateWorldDelta(Pos, Rot, ComponentTransform, AccumulatedRotation, bWorldSpace)
321 Объявляет — FFrameNumber KeyTime = KeyTool->GetPrimarySelectedKeyTime();
323 Вызывает UAnimationMixerTrackEditMode::KeyOffsetChannels( Decoration, DragState.GetCurrentLocationOffset(), DragState.GetCurrentRotationOffset(), KeyTime, bShouldAutoKey)
331 Если (UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get())
333   Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
337 Если (MixerEditMode)
339   Вызывает MixerEditMode->InvalidateAllCachedPoses()
343 Перебор — for (FFrameNumber SelectedTime : KeyTool->GetSelectedKeyTimes())
345   Вызывает KeyTool->ApplyWorldDelta(SelectedTime, Pos, Rot)
351 Если (SequencerPin)
353   Вызывает SequencerPin->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
358 Записывает в bNeedsSynchronousRebake значение true
360 Возвращает true
```

<a id="sym-275164"></a>

## UE::Sequencer::FMixerRootMotionTrail::EndTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 363 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::EndTracking()
```

AST · строки 363–383

```
365 Записывает в bIsTracking значение false
369 Если (UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get())
371   Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
376 Вызывает ForceEvaluateNextTick()
377 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
379   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
382 Возвращает true
```

<a id="sym-275165"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 385 · function

```
UMovieSceneAnimationMixerTrack * UE::Sequencer::FMixerRootMotionTrail::GetMixerTrack() const
```

Возвращает результат WeakMixerTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает WeakMixerTrack.Get()
```

<a id="sym-275166"></a>

## UE::Sequencer::FMixerRootMotionTrail::SetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 390 · function

```
void UE::Sequencer::FMixerRootMotionTrail::SetDecorations(TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> && InDecorations)
```

AST · строки 390–396

```
392 Записывает в Decorations значение MoveTemp(InDecorations)
394 Объявляет — TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> DecCopy = Decorations;
395 Вызывает KeyTool->SetDecorations(MoveTemp(DecCopy))
```

<a id="sym-275167"></a>

## UE::Sequencer::FMixerRootMotionTrail::SetBoundComponent

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 398 · function

```
void UE::Sequencer::FMixerRootMotionTrail::SetBoundComponent(USkeletalMeshComponent * InComponent)
```

Выполняет присваивание WeakBoundComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–401

```
400 Записывает в WeakBoundComponent значение InComponent
```

<a id="sym-275168"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 403 · function

```
FTransform UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame(FFrameNumber Frame) const
```

AST · строки 403–455

```
405 Если (!ArrayOfTransforms.IsValid() || !CurrentFramesInfo || CurrentFramesInfo->CurrentFrames.Num() == 0)
407   Возвращает FTransform::Identity
410 Объявляет — const TArray<FFrameNumber>& Frames = CurrentFramesInfo->CurrentFrames;
411 Объявляет — const TArray<int32>& Indices = CurrentFramesInfo->TransformIndices;
412 Объявляет — const int32 NumTransforms = ArrayOfTransforms->Num();
414 Если (Indices.Num() != Frames.Num() || NumTransforms == 0)
416   Возвращает FTransform::Identity
419 Объявляет — auto SafeGetTransform = [&](int32 FrameIdx) -> FTransform { const int32 TransformIdx = Indices[FrameIdx]; return (TransformIdx >= 0 && TransformIdx < NumTransforms) ? ArrayOfTransforms->Transforms[TransformIdx] : FTransform::Identity; };
427 Объявляет — const int32 StartIndex = Algo::LowerBound(Frames, Frame);
428 Если (StartIndex >= Frames.Num())
430   Возвращает SafeGetTransform(Frames.Num() - 1)
432 Если (Frame == Frames[StartIndex] || (StartIndex + 1) == Frames.Num())
434   Возвращает SafeGetTransform(StartIndex)
437 Объявляет — const FFrameNumber Frame1 = Frames[StartIndex];
438 Объявляет — const FFrameNumber Frame2 = Frames[StartIndex + 1];
439 Если (Frame1 != Frame2)
441   Объявляет — const double FrameDiff = (double)(Frame2.Value - Frame1.Value);
442   Объявляет — const double T = (double)(Frame.Value - Frame1.Value) / FrameDiff;
444   Объявляет — FTransform KeyAtom1 = SafeGetTransform(StartIndex);
445   Объявляет — FTransform KeyAtom2 = SafeGetTransform(StartIndex + 1);
446   Вызывает KeyAtom1.NormalizeRotation()
447   Вызывает KeyAtom2.NormalizeRotation()
449   Объявляет — FTransform Result;
450   Вызывает Result.Blend(KeyAtom1, KeyAtom2, T)
451   Возвращает Result
454 Возвращает SafeGetTransform(StartIndex)
```

<a id="sym-275169"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame::__anon0209041e0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.cpp, строка 420 · function

```
FTransform UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame::__anon0209041e0102(int32 FrameIdx)
```

Лямбда AST · строки 420–425

```
419 Захват лямбды — [&]
421 Объявляет — const int32 TransformIdx = Indices[FrameIdx];
422 Возвращает (TransformIdx >= 0 && TransformIdx < NumTransforms) ? ArrayOfTransforms->Transforms[TransformIdx] : FTransform::Identity
```

<a id="sym-275170"></a>

## UE::Sequencer::FMixerRootMotionTrail::FMixerRootMotionTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 26 · prototype

```
UE::Sequencer::FMixerRootMotionTrail::FMixerRootMotionTrail(UMovieSceneAnimationMixerTrack * InMixerTrack,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275147)

<a id="sym-275171"></a>

## UE::Sequencer::FMixerRootMotionTrail::~FMixerRootMotionTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 29 · prototype

```
UE::Sequencer::FMixerRootMotionTrail::~FMixerRootMotionTrail()
```

[Разбор связанной реализации](symbols-0276.md#sym-275148)

<a id="sym-275172"></a>

## UE::Sequencer::FMixerRootMotionTrail::UpdateTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 32 · prototype

```
UE::SequencerAnimTools::FTrailCurrentStatus UE::Sequencer::FMixerRootMotionTrail::UpdateTrail(const FNewSceneContext & NewSceneContext)
```

[Разбор связанной реализации](symbols-0276.md#sym-275149)

Комментарий исходника

```
FTrail interface
```

<a id="sym-275173"></a>

## UE::Sequencer::FMixerRootMotionTrail::UpdateFinished

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 33 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::UpdateFinished(const TRange<FFrameNumber> & UpdatedRange,const TArray<int32> & IndicesToCalcluate,bool bDoneCalcuating)
```

[Разбор связанной реализации](symbols-0276.md#sym-275150)

<a id="sym-275174"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 34 · prototype

```
FText UE::Sequencer::FMixerRootMotionTrail::GetName() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275151)

<a id="sym-275175"></a>

## UE::Sequencer::FMixerRootMotionTrail::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 35 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

[Разбор связанной реализации](symbols-0276.md#sym-275152)

<a id="sym-275176"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetTrajectoryPointsForDisplay

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 36 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::GetTrajectoryPointsForDisplay(const UE::SequencerAnimTools::FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector> & OutPoints,TArray<FFrameNumber> & OutFrames)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-0276.md#sym-275154)

<a id="sym-275177"></a>

## UE::Sequencer::FMixerRootMotionTrail::ClearCachedData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 37 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::ClearCachedData()
```

[Разбор связанной реализации](symbols-0276.md#sym-275155)

<a id="sym-275178"></a>

## UE::Sequencer::FMixerRootMotionTrail::ReadyToDrawTrail

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 38 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::ReadyToDrawTrail(UE::SequencerAnimTools::FColorState & ColorState,const UE::SequencerAnimTools::FCurrentFramesInfo * InCurrentFramesInfo,bool bIsEvaluating,bool bIsPinned)
```

Реализация для этой записи пока не установлена.

<a id="sym-275179"></a>

## UE::Sequencer::FMixerRootMotionTrail::HandleObjectsChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 39 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0276.md#sym-275156)

<a id="sym-275180"></a>

## UE::Sequencer::FMixerRootMotionTrail::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 41 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,UE::SequencerAnimTools::FInputClick Click)
```

Реализация для этой записи пока не установлена.

<a id="sym-275181"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 42 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275158)

<a id="sym-275182"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 43 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275159)

<a id="sym-275183"></a>

## UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 44 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::IsAnythingSelected(TArray<FVector> & OutVectorPositions) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275160)

<a id="sym-275184"></a>

## UE::Sequencer::FMixerRootMotionTrail::SelectNone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 45 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::SelectNone()
```

[Разбор связанной реализации](symbols-0276.md#sym-275161)

<a id="sym-275185"></a>

## UE::Sequencer::FMixerRootMotionTrail::StartTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 46 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::StartTracking()
```

[Разбор связанной реализации](symbols-0276.md#sym-275162)

<a id="sym-275186"></a>

## UE::Sequencer::FMixerRootMotionTrail::ApplyDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 47 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0276.md#sym-275163)

<a id="sym-275187"></a>

## UE::Sequencer::FMixerRootMotionTrail::EndTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 48 · prototype

```
bool UE::Sequencer::FMixerRootMotionTrail::EndTracking()
```

[Разбор связанной реализации](symbols-0276.md#sym-275164)

<a id="sym-275188"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 50 · prototype

```
UMovieSceneAnimationMixerTrack * UE::Sequencer::FMixerRootMotionTrail::GetMixerTrack() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275165)

<a id="sym-275189"></a>

## UE::Sequencer::FMixerRootMotionTrail::SetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 53 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::SetDecorations(TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> && InDecorations)
```

[Разбор связанной реализации](symbols-0276.md#sym-275166)

Комментарий исходника

```
Set the decorations whose offset channels provide key times (one per section)
```

<a id="sym-275190"></a>

## UE::Sequencer::FMixerRootMotionTrail::SetBoundComponent

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 56 · prototype

```
void UE::Sequencer::FMixerRootMotionTrail::SetBoundComponent(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0276.md#sym-275167)

Комментарий исходника

```
Set the bound skeletal mesh component for world-to-local delta conversion
```

<a id="sym-275191"></a>

## UE::Sequencer::FMixerRootMotionTrail::SetHierarchy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 59 · function

```
void UE::Sequencer::FMixerRootMotionTrail::SetHierarchy(FAnimMixerTrailHierarchy * InHierarchy)
```

Выполняет присваивание OwningHierarchy из InHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в OwningHierarchy значение InHierarchy
```

<a id="sym-275192"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 62 · prototype

```
FTransform UE::Sequencer::FMixerRootMotionTrail::GetTransformAtFrame(FFrameNumber Frame) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275168)

Комментарий исходника

```
Interpolate a transform from the baked trajectory at a specific frame
```

<a id="sym-275193"></a>

## UE::Sequencer::FMixerRootMotionTrail::GetCalculatedTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 65 · function

```
TSharedPtr<UE::AIE::FArrayOfTransforms> & UE::Sequencer::FMixerRootMotionTrail::GetCalculatedTransforms()
```

Границы Ctags · строки 65–65

```
65 Возвращает CalculatedArrayOfTransforms
```

<a id="sym-275194"></a>

## UE::Sequencer::FMixerRootMotionTrail::NeedsSynchronousRebake

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 67 · function

```
bool UE::Sequencer::FMixerRootMotionTrail::NeedsSynchronousRebake() const
```

AST · строки 67–67

```
67 Возвращает bNeedsSynchronousRebake
```

<a id="sym-275195"></a>

## UE::Sequencer::FMixerRootMotionTrail::ClearSynchronousRebakeFlag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 68 · function

```
void UE::Sequencer::FMixerRootMotionTrail::ClearSynchronousRebakeFlag()
```

Выполняет присваивание bNeedsSynchronousRebake из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в bNeedsSynchronousRebake значение false
```

<a id="sym-275196"></a>

## UE::Sequencer::FMixerRootMotionTrail::RequestSynchronousRebake

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerRootMotionTrail.h, строка 69 · function

```
void UE::Sequencer::FMixerRootMotionTrail::RequestSynchronousRebake()
```

Выполняет присваивание bNeedsSynchronousRebake из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bNeedsSynchronousRebake значение true
```

<a id="sym-275197"></a>

## UE::Sequencer::IMPLEMENT_HIT_PROXY

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 16 · prototype

```
UE::Sequencer::IMPLEMENT_HIT_PROXY(HMixerTrailKeyProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-275198"></a>

## UE::Sequencer::FMixerTrailKeyTool::FMixerTrailKeyTool

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 18 · function

```
UE::Sequencer::FMixerTrailKeyTool::FMixerTrailKeyTool(FMixerRootMotionTrail * InOwningTrail)
```

AST · строки 18–23

```
19 Инициализирует — : OwningTrail(InOwningTrail) , SelectedKeysTransform(FTransform::Identity) , CachedViewFrameRange(TRange<FFrameNumber>(0, 0))
22 Пустое тело функции.
```

<a id="sym-275199"></a>

## UE::Sequencer::FMixerTrailKeyTool::SetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 25 · function

```
void UE::Sequencer::FMixerTrailKeyTool::SetDecorations(TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> && InDecorations)
```

AST · строки 25–29

```
27 Записывает в Decorations значение MoveTemp(InDecorations)
28 Вызывает BuildKeys()
```

<a id="sym-275200"></a>

## UE::Sequencer::FMixerTrailKeyTool::BuildKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 31 · function

```
void UE::Sequencer::FMixerTrailKeyTool::BuildKeys()
```

AST · строки 31–93

```
34 Объявляет — TArray<TPair<FFrameNumber, TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>>> PreviousSelection;
35 Перебор — for (FMixerTrailKeyInfo* Info : CachedSelection)
37   Вызывает PreviousSelection.Emplace(Info->FrameNumber, Info->Decoration)
40 Вызывает Keys.Reset()
41 Вызывает CachedSelection.Reset()
44 Перебор — for (const TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>& WeakDec : Decorations)
46   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = WeakDec.Get();
47   Если (!Decoration)
49     Переходит к следующей итерации — continue;
52   Объявляет — TSet<FFrameNumber> UniqueKeyTimes;
53   Цикл — for (int32 i = 0; i < 3; ++i)
55     Цикл — for (int32 Idx = 0; Idx < Decoration->Location[i].GetNumKeys(); ++Idx)
57       Вызывает UniqueKeyTimes.Add(Decoration->Location[i].GetTimes()[Idx])
59     Цикл — for (int32 Idx = 0; Idx < Decoration->Rotation[i].GetNumKeys(); ++Idx)
61       Вызывает UniqueKeyTimes.Add(Decoration->Rotation[i].GetTimes()[Idx])
65   Перебор — for (const FFrameNumber& Time : UniqueKeyTimes)
67     Объявляет — TUniquePtr<FMixerTrailKeyInfo> Info = MakeUnique<FMixerTrailKeyInfo>();
68     Записывает в Info->FrameNumber значение Time
69     Записывает в Info->Decoration значение Decoration
70     Записывает в Info->bDirty значение true
71     Вызывает Keys.Add(MoveTemp(Info))
76 Вызывает Keys.Sort([](const TUniquePtr<FMixerTrailKeyInfo>& A, const TUniquePtr<FMixerTrailKeyInfo>& B) { return A->FrameNumber < B->FrameNumber; })
82 Перебор — for (const TPair<FFrameNumber, TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>>& Prev : PreviousSelection)
84   Перебор — for (const TUniquePtr<FMixerTrailKeyInfo>& Info : Keys)
86     Если (Info->FrameNumber == Prev.Key && Info->Decoration == Prev.Value)
88       Вызывает CachedSelection.Add(Info.Get())
89       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-275201"></a>

## UE::Sequencer::FMixerTrailKeyTool::BuildKeys::__anon3d4fa34b0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 77 · function

```
UE::Sequencer::FMixerTrailKeyTool::BuildKeys::__anon3d4fa34b0102(const TUniquePtr<FMixerTrailKeyInfo>& A, const TUniquePtr<FMixerTrailKeyInfo>& B)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает A->FrameNumber < B->FrameNumber
```

<a id="sym-275202"></a>

## UE::Sequencer::FMixerTrailKeyTool::DirtyKeyTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 95 · function

```
void UE::Sequencer::FMixerTrailKeyTool::DirtyKeyTransforms()
```

AST · строки 95–101

```
97 Перебор — for (const TUniquePtr<FMixerTrailKeyInfo>& Info : Keys)
99   Записывает в Info->bDirty значение true
```

<a id="sym-275203"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 103 · function

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateKeys()
```

AST · строки 103–114

```
105 Перебор — for (const TUniquePtr<FMixerTrailKeyInfo>& Info : Keys)
107   Если (Info->bDirty)
109     Записывает в Info->Transform значение OwningTrail->GetTransformAtFrame(Info->FrameNumber)
110     Записывает в Info->bDirty значение false
113 Вызывает UpdateSelectedKeysTransform()
```

<a id="sym-275204"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateViewRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 116 · function

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateViewRange(const TRange<FFrameNumber> & InViewRange)
```

Выполняет присваивание CachedViewFrameRange из InViewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в CachedViewFrameRange значение InViewRange
```

<a id="sym-275205"></a>

## UE::Sequencer::FMixerTrailKeyTool::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 121 · function

```
void UE::Sequencer::FMixerTrailKeyTool::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

AST · строки 121–166

```
123 Объявляет — const UMotionTrailToolOptions* Options = UMotionTrailToolOptions::GetTrailOptions();
124 Если (!Options || !Options->bShowKeys || !PDI)
126   Вызывает ClearSelection()
127   Завершает вызов без значения
130 Объявляет — float KeySize = Options->KeySize;
131 Объявляет — const bool bHitTesting = PDI->IsHitTesting();
134 Объявляет — const bool bIsPerspective = (View->ViewMatrices.GetViewToClip().M[3][3] < 1.0f);
135 Если (bIsPerspective)
137   Объявляет — const float ZoomFactor = FMath::Min<float>(View->ViewMatrices.GetViewToClip().M[0][0], View->ViewMatrices.GetViewToClip().M[1][1]);
138   Записывает в KeySize значение KeySize / ZoomFactor
141 Перебор — for (const TUniquePtr<FMixerTrailKeyInfo>& Info : Keys)
143   Если (!CachedViewFrameRange.Contains(Info->FrameNumber))
145     Переходит к следующей итерации — continue;
148   Объявляет — const FLinearColor KeyColor = CachedSelection.Contains(Info.Get()) ? Options->SelectedKeyColor : Options->KeyColor;
152   Объявляет — const FVector Location = Info->Transform.GetLocation();
154   Если (bHitTesting)
156     Вызывает PDI->SetHitProxy(new HMixerTrailKeyProxy(Guid, Info.Get()))
159   Вызывает PDI->DrawPoint(Location, KeyColor, KeySize, SDPG_MAX)
161   Если (bHitTesting)
163     Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-275206"></a>

## UE::Sequencer::FMixerTrailKeyTool::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 168 · function

```
bool UE::Sequencer::FMixerTrailKeyTool::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,UE::SequencerAnimTools::FInputClick Click)
```

AST · строки 168–204

```
170 Если (HMixerTrailKeyProxy* HitProxy = HitProxyCast<HMixerTrailKeyProxy>(InHitProxy))
172   Если (HitProxy->KeyInfo && HitProxy->Guid == Guid)
174     Если (Click.bShiftIsDown)
176       Вызывает CachedSelection.Add(HitProxy->KeyInfo)
178     Иначе
178       Если (Click.bCtrlIsDown)
180         Если (CachedSelection.Contains(HitProxy->KeyInfo))
182           Вызывает CachedSelection.Remove(HitProxy->KeyInfo)
184         Иначе
186           Вызывает CachedSelection.Add(HitProxy->KeyInfo)
189       Иначе
191         Вызывает CachedSelection.Reset()
192         Вызывает CachedSelection.Add(HitProxy->KeyInfo)
194     Вызывает UpdateSelectedKeysTransform()
195     Возвращает true
199 Если (!Click.bShiftIsDown && !Click.bCtrlIsDown)
201   Вызывает CachedSelection.Reset()
203 Возвращает false
```

<a id="sym-275207"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 206 · function

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected() const
```

AST · строки 206–209

```
208 Возвращает CachedSelection.Num() > 0
```

<a id="sym-275208"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 211 · function

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

AST · строки 211–221

```
213 Если (CachedSelection.Num() > 0)
215   Вызывает UpdateSelectedKeysTransform()
216   Записывает в OutVectorPosition значение SelectedKeysTransform.GetLocation()
217   Записывает в OutRotation значение SelectedKeysTransform.GetRotation()
218   Возвращает true
220 Возвращает false
```

<a id="sym-275209"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 223 · function

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected(TArray<FVector> & OutVectorPositions) const
```

AST · строки 223–234

```
225 Если (CachedSelection.Num() > 0)
227   Перебор — for (FMixerTrailKeyInfo* Info : CachedSelection)
229     Вызывает OutVectorPositions.Add(Info->Transform.GetLocation())
231   Возвращает true
233 Возвращает false
```

<a id="sym-275210"></a>

## UE::Sequencer::FMixerTrailKeyTool::ClearSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 236 · function

```
void UE::Sequencer::FMixerTrailKeyTool::ClearSelection()
```

Передаёт управление CachedSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает CachedSelection.Reset()
```

<a id="sym-275211"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetSelectedKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 241 · function

```
TArray<FFrameNumber> UE::Sequencer::FMixerTrailKeyTool::GetSelectedKeyTimes() const
```

AST · строки 241–249

```
243 Объявляет — TArray<FFrameNumber> Times;
244 Перебор — for (FMixerTrailKeyInfo* Info : CachedSelection)
246   Вызывает Times.Add(Info->FrameNumber)
248 Возвращает Times
```

<a id="sym-275212"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 251 · function

```
FFrameNumber UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyTime() const
```

AST · строки 251–259

```
253 Если (CachedSelection.Num() > 0)
256   Возвращает (*CachedSelection.FindArbitraryElement())->FrameNumber
258 Возвращает FFrameNumber(0)
```

<a id="sym-275213"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 261 · function

```
UMovieSceneRootMotionSettingsDecoration * UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyDecoration() const
```

AST · строки 261–268

```
263 Если ( FMixerTrailKeyInfo* const* Info = CachedSelection.FindArbitraryElement())
265   Возвращает (*Info)->Decoration.Get()
267 Возвращает nullptr
```

<a id="sym-275214"></a>

## UE::Sequencer::FMixerTrailKeyTool::ApplyWorldDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 270 · function

```
void UE::Sequencer::FMixerTrailKeyTool::ApplyWorldDelta(FFrameNumber KeyFrame,const FVector & WorldPosDelta,const FRotator & WorldRotDelta)
```

AST · строки 270–282

```
272 Перебор — for (const TUniquePtr<FMixerTrailKeyInfo>& Info : Keys)
274   Если (Info->FrameNumber == KeyFrame)
276     Объявляет — FVector Location = Info->Transform.GetLocation() + WorldPosDelta;
277     Вызывает Info->Transform.SetLocation(Location)
278     Выходит из ближайшего цикла или switch — break;
281 Вызывает UpdateSelectedKeysTransform()
```

<a id="sym-275215"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateSelectedKeysTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.cpp, строка 284 · function

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateSelectedKeysTransform() const
```

AST · строки 284–305

```
286 Если (CachedSelection.Num() > 0)
288   Объявляет — FVector AverageLocation = FVector::ZeroVector;
289   Объявляет — TOptional<FQuat> FirstRotation;
290   Перебор — for (FMixerTrailKeyInfo* Info : CachedSelection)
292     Обновляет AverageLocation операцией += с Info->Transform.GetLocation()
293     Если (!FirstRotation.IsSet())
295       Записывает в FirstRotation значение Info->Transform.GetRotation()
298   Обновляет AverageLocation операцией /= с (double)CachedSelection.Num()
299   Вызывает SelectedKeysTransform.SetLocation(AverageLocation)
300   Если (FirstRotation.IsSet())
302     Вызывает SelectedKeysTransform.SetRotation(FirstRotation.GetValue())
```

<a id="sym-275216"></a>

## UE::Sequencer::HMixerTrailKeyProxy::DECLARE_HIT_PROXY

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 33 · prototype

```
UE::Sequencer::HMixerTrailKeyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-275217"></a>

## UE::Sequencer::HMixerTrailKeyProxy::HMixerTrailKeyProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 38 · function

```
UE::Sequencer::HMixerTrailKeyProxy::HMixerTrailKeyProxy(const FGuid & InGuid,FMixerTrailKeyInfo * InKeyInfo)
```

AST · строки 38–43

```
39 Инициализирует — : HHitProxy(HPP_UI) , Guid(InGuid) , KeyInfo(InKeyInfo)
42 Пустое тело функции.
```

<a id="sym-275218"></a>

## UE::Sequencer::FMixerTrailKeyTool::FMixerTrailKeyTool

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 51 · prototype

```
UE::Sequencer::FMixerTrailKeyTool::FMixerTrailKeyTool(FMixerRootMotionTrail * InOwningTrail)
```

[Разбор связанной реализации](symbols-0276.md#sym-275198)

<a id="sym-275219"></a>

## UE::Sequencer::FMixerTrailKeyTool::~FMixerTrailKeyTool

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 52 · prototype

```
UE::Sequencer::FMixerTrailKeyTool::~FMixerTrailKeyTool()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-275220"></a>

## UE::Sequencer::FMixerTrailKeyTool::SetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 54 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::SetDecorations(TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> && InDecorations)
```

[Разбор связанной реализации](symbols-0276.md#sym-275199)

<a id="sym-275221"></a>

## UE::Sequencer::FMixerTrailKeyTool::BuildKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 57 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::BuildKeys()
```

[Разбор связанной реализации](symbols-0276.md#sym-275200)

Комментарий исходника

```
Rebuild the key list from all decoration channels
```

<a id="sym-275222"></a>

## UE::Sequencer::FMixerTrailKeyTool::DirtyKeyTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 60 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::DirtyKeyTransforms()
```

[Разбор связанной реализации](symbols-0276.md#sym-275202)

Комментарий исходника

```
Mark all key transforms dirty so they re-interpolate from the trail cache
```

<a id="sym-275223"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 63 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateKeys()
```

[Разбор связанной реализации](symbols-0276.md#sym-275203)

Комментарий исходника

```
Update dirty key transforms from the trail's baked trajectory
```

<a id="sym-275224"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateViewRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 66 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateViewRange(const TRange<FFrameNumber> & InViewRange)
```

[Разбор связанной реализации](symbols-0276.md#sym-275204)

Комментарий исходника

```
Cache the current view frame range for culling key rendering
```

<a id="sym-275225"></a>

## UE::Sequencer::FMixerTrailKeyTool::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 68 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

[Разбор связанной реализации](symbols-0276.md#sym-275205)

<a id="sym-275226"></a>

## UE::Sequencer::FMixerTrailKeyTool::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 69 · prototype

```
bool UE::Sequencer::FMixerTrailKeyTool::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,UE::SequencerAnimTools::FInputClick Click)
```

[Разбор связанной реализации](symbols-0276.md#sym-275206)

<a id="sym-275227"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 71 · prototype

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275207)

<a id="sym-275228"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 72 · prototype

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275208)

<a id="sym-275229"></a>

## UE::Sequencer::FMixerTrailKeyTool::IsSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 73 · prototype

```
bool UE::Sequencer::FMixerTrailKeyTool::IsSelected(TArray<FVector> & OutVectorPositions) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275209)

<a id="sym-275230"></a>

## UE::Sequencer::FMixerTrailKeyTool::ClearSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 74 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::ClearSelection()
```

[Разбор связанной реализации](symbols-0276.md#sym-275210)

<a id="sym-275231"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetSelectedKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 76 · prototype

```
TArray<FFrameNumber> UE::Sequencer::FMixerTrailKeyTool::GetSelectedKeyTimes() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275211)

<a id="sym-275232"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 77 · prototype

```
FFrameNumber UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyTime() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275212)

<a id="sym-275233"></a>

## UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 78 · prototype

```
UMovieSceneRootMotionSettingsDecoration * UE::Sequencer::FMixerTrailKeyTool::GetPrimarySelectedKeyDecoration() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275213)

<a id="sym-275234"></a>

## UE::Sequencer::FMixerTrailKeyTool::ApplyWorldDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 82 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::ApplyWorldDelta(FFrameNumber KeyFrame,const FVector & WorldPosDelta,const FRotator & WorldRotDelta)
```

[Разбор связанной реализации](symbols-0276.md#sym-275214)

Комментарий исходника

```
Directly move a key's cached transform by a world-space delta.
Used during gizmo drags to keep the gizmo in sync without re-evaluation.
```

<a id="sym-275235"></a>

## UE::Sequencer::FMixerTrailKeyTool::UpdateSelectedKeysTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MixerTrailKeyTool.h, строка 85 · prototype

```
void UE::Sequencer::FMixerTrailKeyTool::UpdateSelectedKeysTransform() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275215)

<a id="sym-275236"></a>

## Sequencer::EvaluateAndAddKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 47 · function

```
FKeyHandle Sequencer::EvaluateAndAddKey(FMovieSceneByteChannelDefaultOnly * InChannel,const TMovieSceneChannelData<uint8> & InChannelData,FFrameNumber InTime,ISequencer & InSequencer,uint8 InDefaultValue=0)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FKeyHandle::Invalid()
```

<a id="sym-275237"></a>

## Sequencer::AddKeyForExternalValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 51 · function

```
TOptional<FKeyHandle> Sequencer::AddKeyForExternalValue(FMovieSceneByteChannelDefaultOnly * InChannel,const TMovieSceneExternalValue<uint8> & InExternalValue,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

AST · строки 51–61

```
60 Возвращает TOptional<FKeyHandle>()
```

<a id="sym-275238"></a>

## Sequencer::AddOrUpdateKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 63 · function

```
FKeyHandle Sequencer::AddOrUpdateKey(FMovieSceneByteChannelDefaultOnly * InChannel,UMovieSceneSection * InSectionToKey,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–73

```
72 Возвращает FKeyHandle::Invalid()
```

<a id="sym-275239"></a>

## Sequencer::AddOrUpdateKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 75 · function

```
FKeyHandle Sequencer::AddOrUpdateKey(FMovieSceneByteChannelDefaultOnly * InChannel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<uint8> & InExternalValue,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–85

```
84 Возвращает FKeyHandle::Invalid()
```

<a id="sym-275240"></a>

## Sequencer::CopyKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 87 · function

```
void Sequencer::CopyKeys(FMovieSceneByteChannelDefaultOnly * InChannel,const UMovieSceneSection * InSection,FName KeyAreaName,FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> InHandles)
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-275241"></a>

## Sequencer::PasteKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 90 · function

```
void Sequencer::PasteKeys(FMovieSceneByteChannelDefaultOnly * InChannel,UMovieSceneSection * Section,const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment,TArray<FKeyHandle> & OutPastedKeys)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-275242"></a>

## Sequencer::SupportsCurveEditorModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 93 · function

```
bool Sequencer::SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneByteChannelDefaultOnly> & ChannelHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-275243"></a>

## Sequencer::CreateKeyEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 97 · function

```
TSharedRef<SWidget> Sequencer::CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneByteChannelDefaultOnly> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 97–100

```
99 Возвращает CreateKeyEditor(Channel.Cast<FMovieSceneByteChannel>(), Params)
```

<a id="sym-275244"></a>

## Sequencer::CanCreateKeyEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 101 · function

```
bool Sequencer::CanCreateKeyEditor(const FMovieSceneByteChannelDefaultOnly * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-275245"></a>

## Sequencer::EvaluateAndAddKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 108 · function

```
FKeyHandle Sequencer::EvaluateAndAddKey(FMovieSceneBoneMatchChannel * InChannel,const TMovieSceneChannelData<FMovieSceneBoneMatchData> & InChannelData,FFrameNumber InTime,ISequencer & InSequencer,FMovieSceneBoneMatchData InDefaultValue=FMovieSceneBoneMatchData ())
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FKeyHandle::Invalid()
```

<a id="sym-275246"></a>

## Sequencer::AddOrUpdateKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 113 · function

```
FKeyHandle Sequencer::AddOrUpdateKey(FMovieSceneBoneMatchChannel * InChannel,UMovieSceneSection * InSectionToKey,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–122

```
121 Возвращает FKeyHandle::Invalid()
```

<a id="sym-275247"></a>

## Sequencer::CopyKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 124 · function

```
void Sequencer::CopyKeys(FMovieSceneBoneMatchChannel * InChannel,const UMovieSceneSection * InSection,FName KeyAreaName,FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> InHandles)
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-275248"></a>

## Sequencer::PasteKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 128 · function

```
void Sequencer::PasteKeys(FMovieSceneBoneMatchChannel * InChannel,UMovieSceneSection * Section,const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment,TArray<FKeyHandle> & OutPastedKeys)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-275249"></a>

## Sequencer::SupportsCurveEditorModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 132 · function

```
bool Sequencer::SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneBoneMatchChannel> & ChannelHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–135

```
134 Возвращает false
```

<a id="sym-275250"></a>

## Sequencer::CanCreateKeyEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 137 · function

```
bool Sequencer::CanCreateKeyEditor(const FMovieSceneBoneMatchChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–140

```
139 Возвращает false
```

<a id="sym-275251"></a>

## Sequencer::DrawKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 142 · function

```
void Sequencer::DrawKeys(FMovieSceneBoneMatchChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 142–166

```
144 Объявляет — FKeyDrawParams ValidParams, InvalidParams;
145 Записывает в ValidParams.FillBrush значение ValidParams.BorderBrush = FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
146 Записывает в ValidParams.FillTint значение FLinearColor(0.2f, 0.8f, 0.2f, 1.0f)
148 Записывает в InvalidParams.FillBrush значение InvalidParams.BorderBrush = FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
149 Записывает в InvalidParams.FillTint значение FLinearColor(1.0f, 0.2f, 0.2f, 1.0f)
151 Объявляет — TMovieSceneChannelData<FMovieSceneBoneMatchData> ChannelData = Channel->GetData();
152 Объявляет — TArrayView<FMovieSceneBoneMatchData> Values = ChannelData.GetValues();
154 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
156   Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeyHandles[Index]);
157   Если (KeyIndex != INDEX_NONE && Values[KeyIndex].bIsValid)
159     Записывает в OutKeyDrawParams[Index] значение ValidParams
161   Иначе
163     Записывает в OutKeyDrawParams[Index] значение InvalidParams
```

<a id="sym-275252"></a>

## EvaluateChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 169 · function

```
bool EvaluateChannel(const FMovieSceneBoneMatchChannel * InChannel,FFrameTime InTime,FMovieSceneBoneMatchData & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–172

```
171 Возвращает false
```

<a id="sym-275253"></a>

## UE::MovieScene::LayerHasRootMotionSettings

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 180 · function

```
bool UE::MovieScene::LayerHasRootMotionSettings(const UMovieSceneAnimationMixerLayer * Layer)
```

AST · строки 180–200

```
182 Если (Layer->HasChildTrack())
184   Если (const UMovieSceneTrack* Track = Layer->GetChildTrack())
186     Если (Track->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
188       Возвращает true
192 Перебор — for (const UMovieSceneSection* Section : Layer->GetSections())
194   Если (Section && Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
196     Возвращает true
199 Возвращает false
```

<a id="sym-275254"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 202 · function

```
FTransform UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject) const
```

AST · строки 202–233

```
204 Если (!Linker || !AnimatedObject)
206   Возвращает FTransform::Identity
209 Объявляет — const UMovieSceneAnimMixerSystem* AnimMixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
210 Если (!AnimMixerSystem)
212   Возвращает FTransform::Identity
215 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = AnimMixerSystem->FindRootMotion(FObjectKey(AnimatedObject));
216 Если (!RootMotionData)
218   Если (const AActor* Actor = Cast<AActor>(AnimatedObject))
220     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
222       Записывает в RootMotionData значение AnimMixerSystem->FindRootMotion(FObjectKey(RootComponent))
227 Если (RootMotionData)
229   Возвращает RootMotionData->AppliedRootMotionOffset
232 Возвращает FTransform::Identity
```

<a id="sym-275255"></a>

## UE::MovieScene::FMirroringDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 240 · function

```
UClass * UE::MovieScene::FMirroringDecorationEditor::GetDecorationClass() const
```

Возвращает результат UMovieSceneMirroringDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает UMovieSceneMirroringDecoration::StaticClass()
```

<a id="sym-275256"></a>

## UE::MovieScene::FMirroringDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 242 · function

```
const FSlateBrush * UE::MovieScene::FMirroringDecorationEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "ClassIcon.MirrorDataTable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FAppStyle::GetBrush("ClassIcon.MirrorDataTable")
```

<a id="sym-275257"></a>

## UE::MovieScene::FMirroringDecorationEditor::GetMenuIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 247 · function

```
FSlateIcon UE::MovieScene::FMirroringDecorationEditor::GetMenuIcon() const
```

AST · строки 247–250

```
249 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MirrorDataTable")
```

<a id="sym-275258"></a>

## UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 252 · function

```
TSharedPtr<SWidget> UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget(UObject & Decoration,TWeakPtr<ISequencer> Sequencer)
```

AST · строки 252–294

```
254 Объявляет — UMovieSceneMirroringDecoration* MirrorDecoration = Cast<UMovieSceneMirroringDecoration>(&Decoration);
255 Если (!MirrorDecoration)
257   Возвращает nullptr
260 Объявляет — TWeakObjectPtr<UMovieSceneMirroringDecoration> WeakDecoration(MirrorDecoration);
261 Возвращает SNew(SBox) .MinDesiredWidth(100.0f) .MaxDesiredWidth(200.0f) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMirrorDataTable::StaticClass()) .ObjectPath_Lambda([WeakDecoration]() { if (UMovieSceneMirroringDecoration* Dec = WeakDecoration.Get()) { return Dec->MirrorDataTable ? Dec->MirrorDataTable->GetPathName() : FString(); } return FString(); }) .OnObjectChanged_Lambda([WeakDecoration, Sequencer](const FAssetData& AssetData) { UMovieSceneMirroringDecoration* Dec = WeakDecoration.Get(); if (!Dec) { return; } FScopedTransaction Transaction(NSLOCTEXT("MirroringDecoration", "SetMirrorTable", "Set Mirror Data Table")); Dec->Modify(); Dec->MirrorDataTable = Cast<UMirrorDataTable>(AssetData.GetAsset()); if (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin()) { PinnedSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } }) .DisplayBrowse(false) .DisplayThumbnail(false) ]
```

<a id="sym-275259"></a>

## UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget::__anona45754680102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 269 · function

```
UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget::__anona45754680102()
```

Лямбда AST · строки 269–275

```
268 Захват лямбды — [WeakDecoration]
270 Если (UMovieSceneMirroringDecoration* Dec = WeakDecoration.Get())
272   Возвращает Dec->MirrorDataTable ? Dec->MirrorDataTable->GetPathName() : FString()
274 Возвращает FString()
```

<a id="sym-275260"></a>

## UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget::__anona45754680202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 277 · function

```
UE::MovieScene::FMirroringDecorationEditor::CreateOutlinerWidget::__anona45754680202(const FAssetData& AssetData)
```

Лямбда AST · строки 277–290

```
276 Захват лямбды — [WeakDecoration, Sequencer]
278 Объявляет — UMovieSceneMirroringDecoration* Dec = WeakDecoration.Get();
279 Если (!Dec)
281   Завершает вызов без значения
283 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("MirroringDecoration", "SetMirrorTable", "Set Mirror Data Table"));
284 Вызывает Dec->Modify()
285 Записывает в Dec->MirrorDataTable значение Cast<UMirrorDataTable>(AssetData.GetAsset())
286 Если (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin())
288   Вызывает PinnedSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275261"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 297 · function

```
FTransform UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject,const UObject * EditingContext) const
```

AST · строки 297–370

```
302 Если (!EditingContext)
304   Возвращает GetRootMotionOffset(Linker, AnimatedObject)
307 Если (!Linker || !AnimatedObject)
309   Возвращает FTransform::Identity
312 Объявляет — const UMovieSceneAnimMixerSystem* AnimMixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
313 Если (!AnimMixerSystem)
315   Возвращает FTransform::Identity
319 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = AnimMixerSystem->FindRootMotion(FObjectKey(AnimatedObject));
320 Если (!RootMotionData)
322   Если (const AActor* Actor = Cast<AActor>(AnimatedObject))
324     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
326       Записывает в RootMotionData значение AnimMixerSystem->FindRootMotion(FObjectKey(RootComponent))
330 Если (!RootMotionData)
332   Возвращает FTransform::Identity
339 Объявляет — TArray<IMovieSceneEditingContextLayerResolver*> Resolvers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneEditingContextLayerResolver>( IMovieSceneEditingContextLayerResolver::GetModularFeatureName());
342 Перебор — for (IMovieSceneEditingContextLayerResolver* Resolver : Resolvers)
344   Если (!Resolver)
346     Переходит к следующей итерации — continue;
348   Если (UObject* ResolvedLayerObj = Resolver->ResolveEditingContextToMixerLayer(Linker, EditingContext))
350     Если (UMovieSceneAnimationMixerLayer* ResolvedLayer = Cast<UMovieSceneAnimationMixerLayer>(ResolvedLayerObj))
352       Если (!LayerHasRootMotionSettings(ResolvedLayer))
354         Возвращает FTransform::Identity
356       Возвращает RootMotionData->AppliedRootMotionOffset
369 Возвращает FTransform::Identity
```

<a id="sym-275262"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::UpdateRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 372 · function

```
void UE::MovieScene::FAnimMixerRootMotionOffsetProvider::UpdateRootMotionOffset(UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject)
```

AST · строки 372–383

```
374 Если (!Linker || !AnimatedObject)
376   Завершает вызов без значения
379 Если (UMovieSceneAnimMixerSystem* AnimMixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>())
381   Вызывает AnimMixerSystem->UpdateRootMotionOffset(AnimatedObject)
```

<a id="sym-275263"></a>

## UE::MovieScene::FAnimMixerBakeScope::BeginBakeScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 385 · function

```
void UE::MovieScene::FAnimMixerBakeScope::BeginBakeScope()
```

Передаёт управление UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope()
```

<a id="sym-275264"></a>

## UE::MovieScene::FAnimMixerBakeScope::EndBakeScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 390 · function

```
void UE::MovieScene::FAnimMixerBakeScope::EndBakeScope()
```

Передаёт управление UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope()
```

<a id="sym-275265"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 397 · function

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule()
```

AST · строки 397–494

```
399 Объявляет — using namespace UE::Sequencer;
401 Вызывает IModularFeatures::Get().RegisterModularFeature(IAnimGraph_SequencerMixerTargetConnector::GetModularFeatureName(), this)
403 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>(SequencerModuleName.Resolve());
404 Записывает в AnimationTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic( &FAnimationMixerTrackEditor::CreateTrackEditor))
407 Записывает в AnimationMixerTrackModelHandle значение SequencerModule.RegisterTrackModel(FOnCreateTrackModel::CreateLambda([](UMovieSceneTrack* Track) -> TSharedPtr<FTrackModel> { if (Track && Track->IsA<UMovieSceneAnimationMixerTrack>()) { return MakeShared<FAnimationMixerTrackModel>(Track); } return nullptr; } ))
417 Вызывает SequencerModule.RegisterChannelInterface<FMovieSceneByteChannelDefaultOnly>()
418 Вызывает SequencerModule.RegisterChannelInterface<FMovieSceneBoneMatchChannel>()
421 Вызывает UE::Sequencer::FAnimationMixerTrackEditor::RegisterCustomMixerAnimSection( UMovieSceneAnimCrossfadeTransitionSection::StaticClass(), FOnMakeSectionInterfaceDelegate::CreateLambda([](UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid ObjectBinding) -> TSharedRef<ISequencerSection> { return MakeShared<UE::Sequencer::FAnimTransitionSectionInterface>(Section, Track, ObjectBinding); }))
428 Вызывает UE::Sequencer::FAnimationMixerTrackEditor::RegisterCustomMixerAnimSection( UMovieSceneAnimInertialDeadBlendTransitionSection::StaticClass(), FOnMakeSectionInterfaceDelegate::CreateLambda([](UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid ObjectBinding) -> TSharedRef<ISequencerSection> { return MakeShared<UE::Sequencer::FAnimTransitionSectionInterface>(Section, Track, ObjectBinding); }))
436 Записывает в AutomaticTargetMenuProvider значение MakeUnique<FAutomaticTargetMenuProvider>()
437 Записывает в AnimInstanceTargetMenuProvider значение MakeUnique<FAnimInstanceTargetMenuProvider>()
438 Записывает в AnimBlueprintTargetMenuProvider значение MakeUnique<FAnimBlueprintTargetMenuProvider>()
439 Записывает в AnimNextInjectionTargetMenuProvider значение MakeUnique<FAnimNextInjectionTargetMenuProvider>()
441 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AutomaticTargetMenuProvider.Get())
442 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimInstanceTargetMenuProvider.Get())
443 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimBlueprintTargetMenuProvider.Get())
444 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimNextInjectionTargetMenuProvider.Get())
446 Записывает в BusTargetMenuProvider значение MakeUnique<FAnimBusTargetMenuProvider>()
447 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), BusTargetMenuProvider.Get())
450 Записывает в BusSectionMenuProvider значение MakeUnique<FAnimBusSectionMenuProvider>()
451 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), BusSectionMenuProvider.Get())
454 Объявляет — ISequencerModule& SequencerModuleForDecorations = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
456 Записывает в RootMotionTargetDecorationEditorHandle значение SequencerModuleForDecorations.RegisterDecorationEditor( FOnCreateDecorationEditor::CreateLambda([](TSharedRef<ISequencer>) -> TSharedRef<ISequencerDecorationEditor> { return MakeShared<UE::Sequencer::FRootMotionTargetDecorationEditor>(); }))
462 Записывает в RootMotionSettingsDecorationEditorHandle значение SequencerModuleForDecorations.RegisterDecorationEditor( FOnCreateDecorationEditor::CreateLambda([](TSharedRef<ISequencer> InSequencer) -> TSharedRef<ISequencerDecorationEditor> { return MakeShared<UE::Sequencer::FRootMotionSettingsDecorationEditor>(InSequencer); }))
468 Записывает в AnimMaskingDecorationEditorHandle значение SequencerModuleForDecorations.RegisterDecorationEditor( FOnCreateDecorationEditor::CreateLambda([](TSharedRef<ISequencer>) -> TSharedRef<ISequencerDecorationEditor> { return MakeShared<FMovieSceneAnimationMaskDecorationEditor>(); }))
474 Записывает в LayerWeightDecorationEditorHandle значение SequencerModuleForDecorations.RegisterDecorationEditor( FOnCreateDecorationEditor::CreateLambda([](TSharedRef<ISequencer>) -> TSharedRef<ISequencerDecorationEditor> { return MakeShared<UE::Sequencer::FLayerWeightDecorationEditor>(); }))
480 Записывает в MirroringDecorationEditorHandle значение SequencerModuleForDecorations.RegisterDecorationEditor( FOnCreateDecorationEditor::CreateLambda([](TSharedRef<ISequencer>) -> TSharedRef<ISequencerDecorationEditor> { return MakeShared<FMirroringDecorationEditor>(); }))
487 Записывает в MaskDecorationMenuProvider значение MakeUnique<FMaskDecorationMenuProvider>()
488 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneDecorationMenuProvider::GetModularFeatureName(), MaskDecorationMenuProvider.Get())
490 Записывает в LayerWeightDecorationMenuProvider значение MakeUnique<FLayerWeightDecorationMenuProvider>()
491 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneDecorationMenuProvider::GetModularFeatureName(), LayerWeightDecorationMenuProvider.Get())
492 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneRootMotionOffsetProvider::GetModularFeatureName(), &AnimMixerRootMotionProvider)
493 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimSequenceBakeScope::GetModularFeatureName(), &BakeScope)
```

<a id="sym-275266"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 408 · function

```
TSharedPtr<FTrackModel> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680302(UMovieSceneTrack* Track)
```

Лямбда AST · строки 408–414

```
407 Захват лямбды — []
409 Если (Track && Track->IsA<UMovieSceneAnimationMixerTrack>())
411   Возвращает MakeShared<FAnimationMixerTrackModel>(Track)
413 Возвращает nullptr
```

<a id="sym-275267"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 424 · function

```
TSharedRef<ISequencerSection> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680402(UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid ObjectBinding)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — []
425 Возвращает MakeShared<UE::Sequencer::FAnimTransitionSectionInterface>(Section, Track, ObjectBinding)
```

<a id="sym-275268"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 431 · function

```
TSharedRef<ISequencerSection> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680502(UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid ObjectBinding)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — []
432 Возвращает MakeShared<UE::Sequencer::FAnimTransitionSectionInterface>(Section, Track, ObjectBinding)
```

<a id="sym-275269"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 458 · function

```
TSharedRef<ISequencerDecorationEditor> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680602(TSharedRef<ISequencer>)
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — []
459 Возвращает MakeShared<UE::Sequencer::FRootMotionTargetDecorationEditor>()
```

<a id="sym-275270"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 464 · function

```
TSharedRef<ISequencerDecorationEditor> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680702(TSharedRef<ISequencer> InSequencer)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — []
465 Возвращает MakeShared<UE::Sequencer::FRootMotionSettingsDecorationEditor>(InSequencer)
```

<a id="sym-275271"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 470 · function

```
TSharedRef<ISequencerDecorationEditor> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680802(TSharedRef<ISequencer>)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — []
471 Возвращает MakeShared<FMovieSceneAnimationMaskDecorationEditor>()
```

<a id="sym-275272"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 476 · function

```
TSharedRef<ISequencerDecorationEditor> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680902(TSharedRef<ISequencer>)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — []
477 Возвращает MakeShared<UE::Sequencer::FLayerWeightDecorationEditor>()
```

<a id="sym-275273"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 482 · function

```
TSharedRef<ISequencerDecorationEditor> UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule::__anona45754680a02(TSharedRef<ISequencer>)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — []
483 Возвращает MakeShared<FMirroringDecorationEditor>()
```

<a id="sym-275274"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::ShutdownModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 496 · function

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::ShutdownModule()
```

AST · строки 496–575

```
498 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimSequenceBakeScope::GetModularFeatureName(), &BakeScope)
499 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneRootMotionOffsetProvider::GetModularFeatureName(), &AnimMixerRootMotionProvider)
502 Если (FModuleManager::Get().IsModuleLoaded("Sequencer"))
504   Объявляет — ISequencerModule& SequencerModuleForDecorations = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
505   Если (RootMotionSettingsDecorationEditorHandle.IsValid())
507     Вызывает SequencerModuleForDecorations.UnRegisterDecorationEditor(RootMotionSettingsDecorationEditorHandle)
509   Если (RootMotionTargetDecorationEditorHandle.IsValid())
511     Вызывает SequencerModuleForDecorations.UnRegisterDecorationEditor(RootMotionTargetDecorationEditorHandle)
513   Если (AnimMaskingDecorationEditorHandle.IsValid())
515     Вызывает SequencerModuleForDecorations.UnRegisterDecorationEditor(AnimMaskingDecorationEditorHandle)
517   Если (LayerWeightDecorationEditorHandle.IsValid())
519     Вызывает SequencerModuleForDecorations.UnRegisterDecorationEditor(LayerWeightDecorationEditorHandle)
521   Если (MirroringDecorationEditorHandle.IsValid())
523     Вызывает SequencerModuleForDecorations.UnRegisterDecorationEditor(MirroringDecorationEditorHandle)
528 Если (MaskDecorationMenuProvider)
530   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneDecorationMenuProvider::GetModularFeatureName(), MaskDecorationMenuProvider.Get())
532 Если (LayerWeightDecorationMenuProvider)
534   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneDecorationMenuProvider::GetModularFeatureName(), LayerWeightDecorationMenuProvider.Get())
538 Если (AutomaticTargetMenuProvider)
540   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AutomaticTargetMenuProvider.Get())
542 Если (AnimInstanceTargetMenuProvider)
544   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimInstanceTargetMenuProvider.Get())
546 Если (AnimBlueprintTargetMenuProvider)
548   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimBlueprintTargetMenuProvider.Get())
550 Если (AnimNextInjectionTargetMenuProvider)
552   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), AnimNextInjectionTargetMenuProvider.Get())
554 Если (BusTargetMenuProvider)
556   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName(), BusTargetMenuProvider.Get())
560 Если (BusSectionMenuProvider)
562   Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), BusSectionMenuProvider.Get())
566 Вызывает UE::Sequencer::FAnimationMixerTrackEditor::UnregisterCustomMixerAnimSection(UMovieSceneAnimCrossfadeTransitionSection::StaticClass())
567 Вызывает UE::Sequencer::FAnimationMixerTrackEditor::UnregisterCustomMixerAnimSection(UMovieSceneAnimInertialDeadBlendTransitionSection::StaticClass())
569 Если (ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>(SequencerModuleName.Resolve()))
571   Вызывает SequencerModule->UnregisterTrackModel(AnimationMixerTrackModelHandle)
574 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAnimGraph_SequencerMixerTargetConnector::GetModularFeatureName(), this)
```

<a id="sym-275275"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::GetSequencerMixerTargetRequiredExtensions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.cpp, строка 577 · function

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::GetSequencerMixerTargetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 577–580

```
579 Вызывает OutExtensions.Add(UAnimBlueprintExtension_SequencerMixerTarget::StaticClass())
```

<a id="sym-275276"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 27 · prototype

```
FTransform UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275254)

<a id="sym-275277"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 28 · prototype

```
FTransform UE::MovieScene::FAnimMixerRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject,const UObject * EditingContext) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275261)

<a id="sym-275278"></a>

## UE::MovieScene::FAnimMixerRootMotionOffsetProvider::UpdateRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 29 · prototype

```
void UE::MovieScene::FAnimMixerRootMotionOffsetProvider::UpdateRootMotionOffset(UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject)
```

[Разбор связанной реализации](symbols-0276.md#sym-275262)

<a id="sym-275279"></a>

## UE::MovieScene::FAnimMixerBakeScope::BeginBakeScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 40 · prototype

```
void UE::MovieScene::FAnimMixerBakeScope::BeginBakeScope()
```

[Разбор связанной реализации](symbols-0276.md#sym-275263)

<a id="sym-275280"></a>

## UE::MovieScene::FAnimMixerBakeScope::EndBakeScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 41 · prototype

```
void UE::MovieScene::FAnimMixerBakeScope::EndBakeScope()
```

[Разбор связанной реализации](symbols-0276.md#sym-275264)

<a id="sym-275281"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 49 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275265)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-275282"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::ShutdownModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 50 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275274)

<a id="sym-275283"></a>

## UE::MovieScene::FMovieSceneAnimMixerEditorModule::GetSequencerMixerTargetRequiredExtensions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorModule.h, строка 52 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerEditorModule::GetSequencerMixerTargetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275275)

<a id="sym-275284"></a>

## FMovieSceneAnimMixerEditorStyle::FMovieSceneAnimMixerEditorStyle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorStyle.h, строка 16 · function

```
FMovieSceneAnimMixerEditorStyle::FMovieSceneAnimMixerEditorStyle()
```

AST · строки 16–34

```
17 Инициализирует — : FSlateStyleSet("MovieSceneAnimMixerEditorStyle")
19 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
21 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/MovieSceneAnimMixer/Content/Editor/Slate"))
23 Вызывает Set("Tracks.AnimMixer", new IMAGE_BRUSH_SVG("AnimMixer_16", Icon16x16))
24 Вызывает Set("Tracks.MixLayer", new IMAGE_BRUSH_SVG("MixLayer_16", Icon16x16))
25 Вызывает Set("Tracks.Transition", new IMAGE_BRUSH_SVG("Transition_16", Icon16x16))
26 Вызывает Set("Tracks.SkelAnim", new IMAGE_BRUSH_SVG("SkelAnim_16", Icon16x16))
27 Вызывает Set("Tracks.Masking", new IMAGE_BRUSH_SVG("Masking_16", Icon16x16))
28 Вызывает Set("Tracks.Bus", new IMAGE_BRUSH_SVG("Bus_16", Icon16x16))
29 Вызывает Set("Tracks.RootMotion", new IMAGE_BRUSH_SVG("RootMotion_16", Icon16x16))
30 Вызывает Set("Tracks.RootMotionSettings", new IMAGE_BRUSH_SVG("RootMotionSettings_16", Icon16x16))
31 Вызывает Set("Tracks.RootMotionTarget", new IMAGE_BRUSH_SVG("RootMotionTarget_16", Icon16x16))
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-275285"></a>

## FMovieSceneAnimMixerEditorStyle::~FMovieSceneAnimMixerEditorStyle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorStyle.h, строка 36 · function

```
FMovieSceneAnimMixerEditorStyle::~FMovieSceneAnimMixerEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-275286"></a>

## FMovieSceneAnimMixerEditorStyle::Get

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimMixerEditorStyle.h, строка 41 · function

```
FMovieSceneAnimMixerEditorStyle & FMovieSceneAnimMixerEditorStyle::Get()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FMovieSceneAnimMixerEditorStyle Inst;
44 Возвращает Inst
```

<a id="sym-275287"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 82 · function

```
UE::Sequencer::SAnimMixerTargetComboWidget::SLATE_BEGIN_ARGS(SAnimMixerTargetComboWidget)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-275288"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::SLATE_END_ARGS

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 83 · function

```
UE::Sequencer::SAnimMixerTargetComboWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 83–123

```
87 Записывает в WeakTrack значение InWeakTrack
88 Записывает в WeakSequencer значение InWeakSequencer
89 Записывает в ObjectBinding значение InObjectBinding
91 Операция — ChildSlot .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(120.f) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SComboButton) .ToolTipText(this, &SAnimMixerTargetComboWidget::GetTargetDisplayName) .OnGetMenuContent(this, &SAnimMixerTargetComboWidget::GetMenuContent) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(this, &SAnimMixerTargetComboWidget::GetTargetIcon) .Visibility(this, &SAnimMixerTargetComboWidget::GetTargetIconVisibility) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAnimMixerTargetComboWidget::GetTargetDisplayName) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] ]
```

<a id="sym-275289"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 126 · function

```
TSharedRef<SWidget> UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent()
```

AST · строки 126–168

```
128 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
131 Объявляет — UObject* BoundObject = nullptr;
132 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
133 Если (Sequencer && ObjectBinding.IsValid())
135   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectBinding, Sequencer->GetFocusedTemplateID());
136   Если (BoundObjects.Num() > 0)
138     Записывает в BoundObject значение BoundObjects[0].Get()
143 Объявляет — TArray<IMovieSceneAnimMixerTargetMenuProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimMixerTargetMenuProvider>(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName());
146 Вызывает Providers.Sort([](const IMovieSceneAnimMixerTargetMenuProvider& A, const IMovieSceneAnimMixerTargetMenuProvider& B) { return A.GetTargetMenuPriority() < B.GetTargetMenuPriority(); })
152 Объявляет — auto OnTargetSelected = [this](TInstancedStruct<FMovieSceneMixedAnimationTarget> Target) { SetTarget(MoveTemp(Target)); };
158 Объявляет — UMovieSceneAnimationMixerTrack* Track = WeakTrack.Get();
159 Перебор — for (IMovieSceneAnimMixerTargetMenuProvider* Provider : Providers)
161   Если (Provider)
163     Вызывает Provider->PopulateTargetMenu(MenuBuilder, BoundObject, OnTargetSelected, Sequencer, Track)
167 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-275290"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent::__anon3ef13b120102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 147 · function

```
UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent::__anon3ef13b120102(const IMovieSceneAnimMixerTargetMenuProvider& A, const IMovieSceneAnimMixerTargetMenuProvider& B)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает A.GetTargetMenuPriority() < B.GetTargetMenuPriority()
```

<a id="sym-275291"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent::__anon3ef13b120202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 153 · function

```
UE::Sequencer::SAnimMixerTargetComboWidget::GetMenuContent::__anon3ef13b120202(TInstancedStruct<FMovieSceneMixedAnimationTarget> Target)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this]
154 Вызывает SetTarget(MoveTemp(Target))
```

<a id="sym-275292"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 170 · function

```
const FSlateBrush * UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetIcon() const
```

AST · строки 170–182

```
172 Объявляет — UMovieSceneAnimationMixerTrack* Track = WeakTrack.Get();
173 Если (Track)
175   Объявляет — const FMovieSceneMixedAnimationTarget* Target = Track->MixedAnimationTarget.GetPtr<FMovieSceneMixedAnimationTarget>();
176   Если (Target)
178     Возвращает Target->GetIcon()
181 Возвращает nullptr
```

<a id="sym-275293"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetIconVisibility

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 184 · function

```
EVisibility UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetIconVisibility() const
```

AST · строки 184–187

```
186 Возвращает GetTargetIcon() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-275294"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 189 · function

```
FText UE::Sequencer::SAnimMixerTargetComboWidget::GetTargetDisplayName() const
```

AST · строки 189–201

```
191 Объявляет — UMovieSceneAnimationMixerTrack* Track = WeakTrack.Get();
192 Если (Track)
194   Объявляет — const FMovieSceneMixedAnimationTarget* Target = Track->MixedAnimationTarget.GetPtr<FMovieSceneMixedAnimationTarget>();
195   Если (Target)
197     Возвращает Target->GetShortDisplayName()
200 Возвращает LOCTEXT("UnknownTarget", "Unknown")
```

<a id="sym-275295"></a>

## UE::Sequencer::SAnimMixerTargetComboWidget::SetTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 203 · function

```
void UE::Sequencer::SAnimMixerTargetComboWidget::SetTarget(TInstancedStruct<FMovieSceneMixedAnimationTarget> NewTarget)
```

AST · строки 203–231

```
205 Объявляет — UMovieSceneAnimationMixerTrack* Track = WeakTrack.Get();
206 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
207 Если (Track && Sequencer)
209   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetAnimMixerTarget", "Set Animation Mixer Target"));
210   Вызывает Track->Modify()
211   Объявляет — TInstancedStruct<FMovieSceneMixedAnimationTarget> PreviousTarget = Track->MixedAnimationTarget;
212   Записывает в Track->MixedAnimationTarget значение MoveTemp(NewTarget)
215   Объявляет — FAnimMixerBusValidationResult Result = FAnimMixerBusUtils::ValidateBusTopology( AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(Track, *Sequencer));
217   Если (Result.HasErrors())
219     Вызывает Transaction.Cancel()
220     Записывает в Track->MixedAnimationTarget значение MoveTemp(PreviousTarget)
222     Объявляет — FNotificationInfo Info(FText::FromString(Result.Errors[0]));
223     Записывает в Info.ExpireDuration значение 4.0f
224     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
225     Завершает вызов без значения
229   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275296"></a>

## UE::Sequencer::FAnimMixerAnimationSection::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 238 · function

```
const FSlateBrush * UE::Sequencer::FAnimMixerAnimationSection::GetIconBrush() const
```

AST · строки 238–241

```
240 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.SkelAnim")
```

<a id="sym-275297"></a>

## UE::Sequencer::FAnimMixerAnimationSection::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 243 · function

```
int32 UE::Sequencer::FAnimMixerAnimationSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 243–255

```
247 Объявляет — const bool bIsInOutlinerMode = Painter.SectionModel && Painter.SectionModel->FindAncestorOfType<UE::Sequencer::FSectionOutlinerModel>().IsValid();
252 Записывает в CachedTransitionPaddingLeft значение bIsInOutlinerMode ? 0.0f : CalculateTransitionPadding(Painter.GetTimeConverter())
254 Возвращает FCommonAnimationSection::OnPaintSection(Painter)
```

<a id="sym-275298"></a>

## UE::Sequencer::FAnimMixerAnimationSection::GetContentPadding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 257 · function

```
FMargin UE::Sequencer::FAnimMixerAnimationSection::GetContentPadding() const
```

AST · строки 257–265

```
259 Объявляет — FMargin BasePadding = FCommonAnimationSection::GetContentPadding();
262 Обновляет BasePadding.Left операцией += с CachedTransitionPaddingLeft
264 Возвращает BasePadding
```

<a id="sym-275299"></a>

## UE::Sequencer::FAnimMixerAnimationSection::CalculateTransitionPadding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 267 · function

```
float UE::Sequencer::FAnimMixerAnimationSection::CalculateTransitionPadding(const FTimeToPixel & TimeConverter) const
```

AST · строки 267–309

```
271 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
272 Если (!Section || !Section->HasStartFrame())
274   Возвращает 0.0f
277 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
278 Если (!MixerTrack)
280   Возвращает 0.0f
284 Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> Transitions = MixerTrack->FindTransitionsForSection(Section);
285 Перебор — for (UMovieSceneAnimTransitionSectionBase* Transition : Transitions)
287   Если (Transition && Transition->ToSection == Section)
290     Объявляет — TRange<FFrameNumber> TransitionRange = Transition->GetRange();
291     Если (!TransitionRange.IsEmpty() && TransitionRange.HasLowerBound() && TransitionRange.HasUpperBound())
294       Объявляет — FFrameNumber TransitionStart = TransitionRange.GetLowerBoundValue();
295       Объявляет — FFrameNumber TransitionEnd = TransitionRange.GetUpperBoundValue();
297       Объявляет — float StartPixel = TimeConverter.FrameToPixel(TransitionStart);
298       Объявляет — float EndPixel = TimeConverter.FrameToPixel(TransitionEnd);
299       Объявляет — float TransitionPixels = EndPixel - StartPixel;
302       Возвращает TransitionPixels + 4.0f
304     Выходит из ближайшего цикла или switch — break;
308 Возвращает 0.0f
```

<a id="sym-275300"></a>

## UE::Sequencer::FAnimMixerAnimationSection::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 311 · function

```
void UE::Sequencer::FAnimMixerAnimationSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 311–353

```
313 Вызывает FCommonAnimationSection::BuildSectionContextMenu(MenuBuilder, ObjectBinding)
316 Объявляет — UMovieSceneSection* Section = GetSectionObject();
317 Если (Section)
319   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
320   Если (MixerTrack)
322     Объявляет — TArray<UMovieSceneSection*> OverlappingSections = MixerTrack->FindOverlappingSections(Section);
323     Если (OverlappingSections.Num() > 0)
325       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CreateTransition_Label", "Create Transition To..."), LOCTEXT("CreateTransition_Tooltip", "Create a transition between this section and an overlapping section"), FNewMenuDelegate::CreateSP(this, &FAnimMixerAnimationSection::PopulateCreateTransitionMenu), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Transition") )
335     Объявляет — UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayerForSection(Section);
336     Если (Layer)
338       Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Layer, ObjectBinding, Sequencer, LOCTEXT("LayerModifiers", "Layer Modifiers"))
341       Если (Layer->HasChildTrack())
343         Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Layer->GetChildTrack(), ObjectBinding, Sequencer, LOCTEXT("TrackModifiers", "Track Modifiers"))
346       Иначе
348         Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Section, ObjectBinding, Sequencer)
```

<a id="sym-275301"></a>

## UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 355 · function

```
void UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 355–431

```
357 Объявляет — UMovieSceneSection* Section = GetSectionObject();
358 Если (!Section)
360   Завершает вызов без значения
363 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
364 Если (!MixerTrack)
366   Завершает вызов без значения
369 Объявляет — TArray<UMovieSceneSection*> OverlappingSections = MixerTrack->FindOverlappingSections(Section);
372 Объявляет — TArray<UClass*> TransitionClasses;
373 Цикл — for (TObjectIterator<UClass> It; It; ++It)
375   Объявляет — UClass* Class = *It;
376   Если (Class->IsChildOf(UMovieSceneAnimTransitionSectionBase::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract) && Class != UMovieSceneAnimTransitionSectionBase::StaticClass())
380     Вызывает TransitionClasses.Add(Class)
385 Вызывает TransitionClasses.Sort([](const UClass& A, const UClass& B) { return A.GetDisplayNameText().CompareTo(B.GetDisplayNameText()) < 0; })
390 Перебор — for (UMovieSceneSection* OtherSection : OverlappingSections)
393   Если (!Section->HasStartFrame() || !OtherSection->HasStartFrame())
395     Переходит к следующей итерации — continue;
399   Объявляет — UMovieSceneSection* FromSection = Section;
400   Объявляет — UMovieSceneSection* ToSection = OtherSection;
401   Если (OtherSection->GetInclusiveStartFrame() < Section->GetInclusiveStartFrame())
403     Записывает в FromSection значение OtherSection
404     Записывает в ToSection значение Section
408   Объявляет — UMovieSceneAnimTransitionSectionBase* ExistingTransition = MixerTrack->FindTransitionForPair(FromSection, ToSection);
409   Если (ExistingTransition)
411     Переходит к следующей итерации — continue;
415   Объявляет — FText OtherSectionName = FText::FromString(OtherSection->GetName());
416   Если (UMovieSceneSkeletalAnimationSection* OtherAnimSection = Cast<UMovieSceneSkeletalAnimationSection>(OtherSection))
418     Если (UAnimSequenceBase* Animation = OtherAnimSection->GetAnimation())
420       Записывает в OtherSectionName значение FText::FromString(Animation->GetName())
425   Вызывает MenuBuilder.AddSubMenu( OtherSectionName, FText::Format(LOCTEXT("CreateTransitionTo_Tooltip", "Create a transition to {0}"), OtherSectionName), FNewMenuDelegate::CreateSP(this, &FAnimMixerAnimationSection::PopulateTransitionTypeMenu, OtherSection, TransitionClasses) )
```

<a id="sym-275302"></a>

## UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu::__anon3ef13b120302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 386 · function

```
UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu::__anon3ef13b120302(const UClass& A, const UClass& B)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — []
387 Возвращает A.GetDisplayNameText().CompareTo(B.GetDisplayNameText()) < 0
```

<a id="sym-275303"></a>

## UE::Sequencer::FAnimMixerAnimationSection::PopulateTransitionTypeMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 433 · function

```
void UE::Sequencer::FAnimMixerAnimationSection::PopulateTransitionTypeMenu(FMenuBuilder & MenuBuilder,UMovieSceneSection * OtherSection,TArray<UClass * > TransitionClasses)
```

AST · строки 433–469

```
435 Объявляет — UMovieSceneSection* Section = GetSectionObject();
436 Если (!Section || !OtherSection)
438   Завершает вызов без значения
442 Если (!Section->HasStartFrame() || !OtherSection->HasStartFrame())
444   Завершает вызов без значения
448 Объявляет — UMovieSceneSection* FromSection = Section;
449 Объявляет — UMovieSceneSection* ToSection = OtherSection;
450 Если (OtherSection->GetInclusiveStartFrame() < Section->GetInclusiveStartFrame())
452   Записывает в FromSection значение OtherSection
453   Записывает в ToSection значение Section
456 Перебор — for (UClass* TransitionClass : TransitionClasses)
458   Объявляет — FText DisplayName = TransitionClass->GetDisplayNameText();
460   Вызывает MenuBuilder.AddMenuEntry( DisplayName, FText::Format(LOCTEXT("CreateTransitionOfType_Tooltip", "Create a {0} transition"), DisplayName), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Transition"), FUIAction( FExecuteAction::CreateSP(this, &FAnimMixerAnimationSection::CreateTransitionToSection, FromSection, ToSection, TransitionClass) ) )
```

<a id="sym-275304"></a>

## UE::Sequencer::FAnimMixerAnimationSection::CreateTransitionToSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 471 · function

```
void UE::Sequencer::FAnimMixerAnimationSection::CreateTransitionToSection(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection,UClass * TransitionClass)
```

AST · строки 471–487

```
473 Если (!FromSection || !ToSection || !TransitionClass)
475   Завершает вызов без значения
478 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(FromSection->GetTypedOuter<UMovieSceneTrack>());
479 Если (!MixerTrack)
481   Завершает вызов без значения
484 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateTransition", "Create Transition"));
486 Вызывает MixerTrack->CreateTransitionSectionOfType(FromSection, ToSection, TransitionClass)
```

<a id="sym-275305"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::RegisterMakeSectionInterfaceCallback

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 492 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::RegisterMakeSectionInterfaceCallback(const UClass * SectionClass,FOnMakeSectionInterfaceDelegate Callback)
```

AST · строки 492–495

```
494 Вызывает MakeSectionInterfaceCallbacks.Add(SectionClass, MoveTemp(Callback))
```

<a id="sym-275306"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::UnregisterMakeSectionInterfaceCallback

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 497 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::UnregisterMakeSectionInterfaceCallback(const UClass * SectionClass)
```

Передаёт управление MakeSectionInterfaceCallbacks.Remove с аргументами SectionClass. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает MakeSectionInterfaceCallbacks.Remove(SectionClass)
```

<a id="sym-275307"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::CreateTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 502 · function

```
TSharedRef<ISequencerTrackEditor> UE::Sequencer::FAnimationMixerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 502–505

```
504 Возвращает MakeShareable(new FAnimationMixerTrackEditor(InSequencer))
```

<a id="sym-275308"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::FAnimationMixerTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 507 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::FAnimationMixerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 507–510

```
508 Инициализирует — : FCommonAnimationTrackEditor(InSequencer)
509 Пустое тело функции.
```

<a id="sym-275309"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnInitialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 512 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnInitialize()
```

AST · строки 512–566

```
514 Вызывает FCommonAnimationTrackEditor::OnInitialize()
517 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
520 Записывает в MixerLinkedAnimProvider значение MakeUnique<FMixerLinkedAnimTrackProvider>(this)
521 Вызывает IModularFeatures::Get().RegisterModularFeature( IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName(), MixerLinkedAnimProvider.Get())
524 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
525 Если (Sequencer && Sequencer->IsLevelEditorSequencer())
527   Записывает в bRegisteredLevelEditorMode значение true
529   Операция — ++MixerEditModeRefCount
530   Вызывает GLevelEditorModeTools().ActivateMode(UAnimationMixerTrackEditMode::ModeName)
531   Если (UAnimationMixerTrackEditMode* MixerEditMode = Cast<UAnimationMixerTrackEditMode>( GLevelEditorModeTools().GetActiveScriptableMode(UAnimationMixerTrackEditMode::ModeName)))
534     Вызывает MixerEditMode->SetSequencer(Sequencer)
538   Записывает в AdditionalTrailHierarchiesHandle значение UMotionTrailTool::OnCreateAdditionalTrailHierarchies.AddRaw( this, &FAnimationMixerTrackEditor::OnCreateAdditionalTrailHierarchies)
543   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
544   Если (LevelEditorModule)
546     Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
547     Если (LevelEditor.IsValid())
549       Если (UMotionTrailTool* TrailTool = Cast<UMotionTrailTool>( LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveTool(EToolSide::Left)))
552         Объявляет — TWeakPtr<ISequencer> WeakSeq = Sequencer;
553         Записывает в MixerTrailHierarchy значение MakeShared<FAnimMixerTrailHierarchy>(WeakSeq)
554         Вызывает MixerTrailHierarchy->Initialize()
555         Вызывает TrailTool->AddTrailHierarchy(MixerTrailHierarchy)
557         Если (UAnimationMixerTrackEditMode* MixerEditMode = Cast<UAnimationMixerTrackEditMode>( GLevelEditorModeTools().GetActiveScriptableMode(UAnimationMixerTrackEditMode::ModeName)))
560           Вызывает MixerEditMode->SetTrailHierarchy(MixerTrailHierarchy)
```

<a id="sym-275310"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnRelease

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 568 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnRelease()
```

AST · строки 568–595

```
571 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
574 Если (MixerLinkedAnimProvider.IsValid())
576   Вызывает IModularFeatures::Get().UnregisterModularFeature( IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName(), MixerLinkedAnimProvider.Get())
578   Вызывает MixerLinkedAnimProvider.Reset()
581 Если (bRegisteredLevelEditorMode)
583   Вызывает UMotionTrailTool::OnCreateAdditionalTrailHierarchies.Remove(AdditionalTrailHierarchiesHandle)
584   Вызывает MixerTrailHierarchy.Reset()
586   Если (--MixerEditModeRefCount == 0)
588     Вызывает GLevelEditorModeTools().DeactivateMode(UAnimationMixerTrackEditMode::ModeName)
591   Записывает в bRegisteredLevelEditorMode значение false
594 Вызывает FCommonAnimationTrackEditor::OnRelease()
```

<a id="sym-275311"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetHandledMixerItemClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 597 · function

```
const UClass * UE::Sequencer::FAnimationMixerTrackEditor::GetHandledMixerItemClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 597–602

```
601 Возвращает nullptr
```

<a id="sym-275312"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 604 · function

```
FText UE::Sequencer::FAnimationMixerTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimationMixerTrackEditor_DisplayName", "Animation Mixer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает LOCTEXT("AnimationMixerTrackEditor_DisplayName", "Animation Mixer")
```

<a id="sym-275313"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 609 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 609–614

```
610 Пустое тело функции.
```

<a id="sym-275314"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddMixerItemMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 616 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

AST · строки 616–620

```
617 Пустое тело функции.
```

<a id="sym-275315"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::PopulateObjectBindingAnimationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 622 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

AST · строки 622–637

```
624 Если (ObjectClass != nullptr && (ObjectClass->IsChildOf(USkeletalMeshComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass())))
626   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddAnimationTrack", "Animation Mixer"), LOCTEXT("AddAnimationTrackTooltip", "Adds a new animation track for playing back Anim Sequences and other sources of animation."), FNewMenuDelegate::CreateSP(this, &FAnimationMixerTrackEditor::BuildTargetSelectionMenu, TArray<FGuid>(ObjectBindings), ObjectClass), FUIAction(), NAME_None, EUserInterfaceActionType::None, false, FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.AnimMixer") )
```

<a id="sym-275316"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 639 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,const UClass * ObjectClass)
```

AST · строки 639–676

```
642 Объявляет — UObject* BoundObject = nullptr;
643 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
644 Если (Sequencer && ObjectBindings.Num() > 0)
646   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectBindings[0], Sequencer->GetFocusedTemplateID());
647   Если (BoundObjects.Num() > 0)
649     Записывает в BoundObject значение BoundObjects[0].Get()
654 Объявляет — TArray<IMovieSceneAnimMixerTargetMenuProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimMixerTargetMenuProvider>(IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName());
657 Вызывает Providers.Sort([](const IMovieSceneAnimMixerTargetMenuProvider& A, const IMovieSceneAnimMixerTargetMenuProvider& B) { return A.GetTargetMenuPriority() < B.GetTargetMenuPriority(); })
663 Объявляет — auto OnTargetSelected = [this, ObjectBindings](TInstancedStruct<FMovieSceneMixedAnimationTarget> Target) { HandleAddMixerTrackWithTarget(ObjectBindings, MoveTemp(Target)); };
669 Перебор — for (IMovieSceneAnimMixerTargetMenuProvider* Provider : Providers)
671   Если (Provider)
673     Вызывает Provider->PopulateTargetMenu(MenuBuilder, BoundObject, OnTargetSelected, Sequencer, nullptr)
```

<a id="sym-275317"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu::__anon3ef13b120402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 658 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu::__anon3ef13b120402(const IMovieSceneAnimMixerTargetMenuProvider& A, const IMovieSceneAnimMixerTargetMenuProvider& B)
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — []
659 Возвращает A.GetTargetMenuPriority() < B.GetTargetMenuPriority()
```

<a id="sym-275318"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu::__anon3ef13b120502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 664 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu::__anon3ef13b120502(TInstancedStruct<FMovieSceneMixedAnimationTarget> Target)
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [this, ObjectBindings]
665 Вызывает HandleAddMixerTrackWithTarget(ObjectBindings, MoveTemp(Target))
```

<a id="sym-275319"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::HandleAddMixerTrackWithTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 678 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::HandleAddMixerTrackWithTarget(TArray<FGuid> ObjectBindings,TInstancedStruct<FMovieSceneMixedAnimationTarget> Target)
```

AST · строки 678–721

```
680 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
682 Если (MovieScene == nullptr)
684   Завершает вызов без значения
687 Если (MovieScene->IsReadOnly())
689   Завершает вызов без значения
692 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMixerTrack_Transaction", "Add Mixer Track"));
694 Вызывает MovieScene->Modify()
696 Перебор — for (const FGuid& Guid : ObjectBindings)
698   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MovieScene->AddTrack<UMovieSceneAnimationMixerTrack>(Guid);
699   Если (MixerTrack)
701     Вызывает MixerTrack->SetDisplayName(MixerTrack->GetDefaultDisplayName())
702     Записывает в MixerTrack->MixedAnimationTarget значение Target
705     Объявляет — FAnimMixerBusValidationResult Result = FAnimMixerBusUtils::ValidateBusTopology( AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(MixerTrack, *GetSequencer()));
707     Если (Result.HasErrors())
709       Вызывает Transaction.Cancel()
711       Объявляет — FNotificationInfo Info(FText::FromString(Result.Errors[0]));
712       Записывает в Info.ExpireDuration значение 4.0f
713       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
714       Завершает вызов без значения
718     Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275320"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildOutlinerColumnWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 723 · function

```
TSharedPtr<SWidget> UE::Sequencer::FAnimationMixerTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 723–808

```
725 Объявляет — using namespace UE::Sequencer;
727 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = Params.Editor->CastThisShared<FSequencerEditorViewModel>();
728 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Params.ViewModel.ImplicitCast();
729 Если (!Editor || !OutlinerItem)
731   Возвращает SNullWidget::NullWidget
737 Если (ColumnName == FCommonOutlinerNames::KeyFrame || ColumnName == FCommonOutlinerNames::Nav)
739   Если (TViewModelPtr<FAnimationMixerTrackModel> TrackModel = Params.ViewModel.ImplicitCast())
741     Возвращает nullptr
745 Если (ColumnName == FCommonOutlinerNames::Add)
748   Если (TViewModelPtr<ITrackRowExtension> TrackRowExtension = Params.ViewModel.ImplicitCast())
750     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(TrackRowExtension->GetParentTrack());
751     Если (MixerTrack)
753       Объявляет — const int32 LayerRowIndex = TrackRowExtension->GetRowIndex();
754       Объявляет — UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(LayerRowIndex);
755       Если (Layer && Layer->HasChildTrack())
758         Объявляет — UMovieSceneTrack* ChildTrack = Layer->GetChildTrack();
759         Если (!ChildTrack || !SequencerHelpers::HasCompatibleDecorations(ChildTrack))
761           Возвращает SNullWidget::NullWidget
764         Возвращает MakeAddButton( LOCTEXT("AddModifier", "Modifier"), FOnGetContent::CreateSP( this, &FAnimationMixerTrackEditor::BuildAddSectionSubMenu, TWeakViewModelPtr<IOutlinerExtension>(OutlinerItem), TWeakViewModelPtr<FSequencerEditorViewModel>(Editor) ), Params.ViewModel)
777   Возвращает MakeAddButton( LOCTEXT("AddSection", "Section"), FOnGetContent::CreateSP( this, &FAnimationMixerTrackEditor::BuildAddSectionSubMenu, TWeakViewModelPtr<IOutlinerExtension>(OutlinerItem), TWeakViewModelPtr<FSequencerEditorViewModel>(Editor) ), Params.ViewModel)
788 Если (ColumnName == FCommonOutlinerNames::Edit)
791   Если (TViewModelPtr<FAnimationMixerTrackModel> TrackModel = Params.ViewModel.ImplicitCast())
793     Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(TrackModel->GetTrack()))
796       Объявляет — FGuid ObjectBindingGuid;
797       Если (TViewModelPtr<IObjectBindingExtension> ObjectBinding = Params.ViewModel->FindAncestorOfType<IObjectBindingExtension>())
799         Записывает в ObjectBindingGuid значение ObjectBinding->GetObjectGuid()
802       Возвращает SNew(SAnimMixerTargetComboWidget, MixerTrack, GetSequencer(), ObjectBindingGuid)
807 Возвращает FMovieSceneTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-275321"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::SupportsSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 810 · function

```
bool UE::Sequencer::FAnimationMixerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 810–813

```
812 Возвращает true
```

<a id="sym-275322"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::SupportsType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 815 · function

```
bool UE::Sequencer::FAnimationMixerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 815–818

```
817 Возвращает (Type == UMovieSceneAnimationMixerTrack::StaticClass())
```

<a id="sym-275323"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 820 · function

```
const FSlateBrush * UE::Sequencer::FAnimationMixerTrackEditor::GetIconBrush() const
```

AST · строки 820–823

```
822 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.AnimMixer")
```

<a id="sym-275324"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetTrackClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 825 · function

```
TSubclassOf<UMovieSceneCommonAnimationTrack> UE::Sequencer::FAnimationMixerTrackEditor::GetTrackClass() const
```

Возвращает результат UMovieSceneAnimationMixerTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает UMovieSceneAnimationMixerTrack::StaticClass()
```

<a id="sym-275325"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 830 · function

```
TSharedRef<ISequencerSection> UE::Sequencer::FAnimationMixerTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 830–853

```
832 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
834 Если (SectionObject.IsA<UMovieSceneSkeletalAnimationSection>())
836   Возвращает MakeShared<FAnimMixerAnimationSection>(SectionObject, GetSequencer())
839 Если (SectionObject.IsA<UMovieSceneAnimBusSection>())
841   Возвращает MakeShared<FAnimBusSectionInterface>(SectionObject, Track, ObjectBinding, GetSequencer())
844 Если (FOnMakeSectionInterfaceDelegate* MakeSectionInterfaceDelegate = MakeSectionInterfaceCallbacks.Find(SectionObject.GetClass()))
846   Если ((*MakeSectionInterfaceDelegate).IsBound())
848     Возвращает (*MakeSectionInterfaceDelegate).Execute(SectionObject, Track, ObjectBinding)
852 Возвращает FMovieSceneTrackEditor::MakeSectionInterface(SectionObject, Track, ObjectBinding)
```

<a id="sym-275326"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 855 · function

```
TSharedRef<SWidget> UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu(TWeakViewModelPtr<IOutlinerExtension> WeakViewModel,TWeakViewModelPtr<FSequencerEditorViewModel> WeakEditor)
```

AST · строки 855–1344

```
857 Объявляет — TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin();
858 Объявляет — TViewModelPtr<ITrackRowExtension> LayerExtension = WeakViewModel.ImplicitPin();
859 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = LayerExtension ? Cast<UMovieSceneAnimationMixerTrack>(LayerExtension->GetParentTrack()) : Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr;
861 Если (!MixerTrack)
863   Возвращает SNullWidget::NullWidget
868 Объявляет — auto CreateNewSection = [WeakViewModel, WeakEditor](FTopLevelAssetPath ClassPath) { UClass* SectionClass = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneSection>(); if (!SectionClass) { return; } check(SectionClass && SectionClass->IsChildOf(UMovieSceneSection::StaticClass()) && SectionClass->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass())); TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin(); TViewModelPtr<ITrackRowExtension> LayerExtension = WeakViewModel.ImplicitPin(); TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin(); TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr; UMovieSceneAnimationMixerTrack* MixerTrack = LayerExtension ? Cast<UMovieSceneAnimationMixerTrack>(LayerExtension->GetParentTrack()) : Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr; if (Sequencer && MixerTrack) { FScopedTransaction Transaction(FText::Format(LOCTEXT("AddSectionTransaction", "Add New {0} Section"), SectionClass->GetDisplayNameText())); MixerTrack->Modify(); UMovieSceneSection* NewSection = NewObject<UMovieSceneSection>(MixerTrack, SectionClass, NAME_None, RF_Transactional); // Determine row index based on whether we're adding to a layer model or the track model
			int32 NewRowIndex;
			if (LayerExtension)
			{
				// Adding to a specific layer - use the layer's row index NewRowIndex = LayerExtension->GetRowIndex(); } else { // Adding to the track model - find next available row int32 MaxRowIndex = -1; for (UMovieSceneSection* Section : MixerTrack->GetAllSections()) { MaxRowIndex = FMath::Max(MaxRowIndex, Section->GetRowIndex()); } NewRowIndex = FMath::Max(MaxRowIndex + 1, MixerTrack->GetNextChildTrackRowIndex()); } NewSection->SetRowIndex(NewRowIndex); // Use the FSectionParameter overload to ensure lifecycle events are fired. // The mixer track's OnSectionAddedImpl assigns sections to a layer, which is // required for the section to appear in the UI. static_cast<UMovieSceneTrack*>(MixerTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*NewSection}); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); } };
924 Объявляет — auto CreateNewChildTrack = [WeakViewModel, WeakEditor](FGuid ObjectBinding, FTopLevelAssetPath ClassPath) { UClass* TrackClass = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneTrack>(); if (!TrackClass) { return; } check(TrackClass && TrackClass->IsChildOf(UMovieSceneTrack::StaticClass()) && TrackClass->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass())); TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin(); TViewModelPtr<ITrackRowExtension> LayerExtension = WeakViewModel.ImplicitPin(); TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin(); TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr; UMovieSceneAnimationMixerTrack* MixerTrack = LayerExtension ? Cast<UMovieSceneAnimationMixerTrack>(LayerExtension->GetParentTrack()) : Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr; if (Sequencer && MixerTrack) { // Cannot add child tracks to a non-empty layer if (LayerExtension) { const int32 LayerRowIndex = LayerExtension->GetRowIndex(); UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(LayerRowIndex); if (Layer && !Layer->IsEmpty()) { // Layer already has content - cannot add a child track return; } } FScopedTransaction Transaction(FText::Format(LOCTEXT("AddChildTrackTransaction", "Add New {0} Child Track"), TrackClass->GetDisplayNameText())); MixerTrack->Modify(); // Determine row index based on whether we're adding to a layer model or the track model
			int32 NewRowIndex;
			if (LayerExtension)
			{
				// Adding to a specific layer - use the layer's row index NewRowIndex = LayerExtension->GetRowIndex(); } else { // Adding to the track model - find next available row int32 MaxRowIndex = -1; for (UMovieSceneSection* Section : MixerTrack->GetAllSections()) { MaxRowIndex = FMath::Max(MaxRowIndex, Section->GetRowIndex()); } NewRowIndex = FMath::Max(MaxRowIndex + 1, MixerTrack->GetNextChildTrackRowIndex()); } UMovieSceneTrack* NewChildTrack = MixerTrack->AddChildTrack(ObjectBinding, TrackClass, NewRowIndex); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); } };
985 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
989 Если (!LayerExtension.IsValid())
991   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LayerManagement_Label", "Layer Management"))
993   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddLayer", "Layer"), LOCTEXT("AddLayer_Tooltip", "Add an empty layer at the end of the track"), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.MixLayer"), FUIAction(FExecuteAction::CreateLambda([WeakViewModel, WeakEditor]() { TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin(); TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin(); TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr; UMovieSceneAnimationMixerTrack* MixerTrack = Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr; if (Sequencer && MixerTrack) { FScopedTransaction Transaction(LOCTEXT("AddLayerTransaction", "Add Layer")); MixerTrack->Modify(); // Compute next available row index int32 NextRowIndex = MixerTrack->ComputeNextAvailableRowIndex(); // Create an empty layer at the next available row MixerTrack->GetOrCreateLayer(NextRowIndex); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); } })) )
1020   Вызывает MenuBuilder.EndSection()
1022 Иначе
1025   Объявляет — const int32 CurrentLayerIndex = LayerExtension->GetRowIndex();
1027   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LayerManagement_Label", "Layer Management"))
1029   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertLayerAbove", "Insert Layer Above"), LOCTEXT("InsertLayerAbove_Tooltip", "Insert a new empty layer above this one"), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.MixLayer"), FUIAction(FExecuteAction::CreateLambda([WeakViewModel, WeakEditor, CurrentLayerIndex]() { TViewModelPtr<ITrackRowExtension> LayerExt = WeakViewModel.ImplicitPin(); TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin(); TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr; UMovieSceneAnimationMixerTrack* MixerTrack = LayerExt ? Cast<UMovieSceneAnimationMixerTrack>(LayerExt->GetParentTrack()) : nullptr; if (Sequencer && MixerTrack) { FScopedTransaction Transaction(LOCTEXT("InsertLayerAboveTransaction", "Insert Layer Above")); MixerTrack->Modify(); MixerTrack->InsertLayer(CurrentLayerIndex); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } })) )
1052   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertLayerBelow", "Insert Layer Below"), LOCTEXT("InsertLayerBelow_Tooltip", "Insert a new empty layer below this one"), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.MixLayer"), FUIAction(FExecuteAction::CreateLambda([WeakViewModel, WeakEditor, CurrentLayerIndex]() { TViewModelPtr<ITrackRowExtension> LayerExt = WeakViewModel.ImplicitPin(); TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin(); TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr; UMovieSceneAnimationMixerTrack* MixerTrack = LayerExt ? Cast<UMovieSceneAnimationMixerTrack>(LayerExt->GetParentTrack()) : nullptr; if (Sequencer && MixerTrack) { FScopedTransaction Transaction(LOCTEXT("InsertLayerBelowTransaction", "Insert Layer Below")); MixerTrack->Modify(); MixerTrack->InsertLayer(CurrentLayerIndex + 1); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } })) )
1075   Вызывает MenuBuilder.EndSection()
1081 Если (LayerExtension)
1083   Объявляет — auto FindTimeWarpSection = [](auto&& Sections) -> UMovieSceneSection* { for (UMovieSceneSection* Section : Sections) { if (Section && Section->GetTimeWarp()) { return Section; } } return nullptr; };
1095   Объявляет — UMovieSceneSection* TimeWarpAnchor = nullptr;
1096   Если (UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(LayerExtension->GetRowIndex()))
1098     Если (Layer->HasChildTrack())
1100       Если (UMovieSceneTrack* ChildTrack = Layer->GetChildTrack())
1102         Записывает в TimeWarpAnchor значение FindTimeWarpSection(ChildTrack->GetAllSections())
1105     Иначе
1107       Записывает в TimeWarpAnchor значение FindTimeWarpSection(Layer->GetSections())
1111   Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner;
1112   Если (TimeWarpAnchor)
1114     Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorVM = WeakEditor.Pin();
1115     Объявляет — FViewModelPtr RootModel = EditorVM ? EditorVM->GetRootModel() : nullptr;
1116     Объявляет — FSectionModelStorageExtension* SectionStorage = RootModel ? RootModel->CastDynamic<FSectionModelStorageExtension>() : nullptr;
1117     Объявляет — TSharedPtr<FSectionModel> AnchorModel = SectionStorage ? SectionStorage->FindModelForSection(TimeWarpAnchor) : nullptr;
1118     Если (AnchorModel)
1120       Записывает в SectionOwner значение AnchorModel->GetParentSectionOwnerModel()
1124   Если (SectionOwner)
1126     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TimeWarp_Label", "Time Warp"))
1127     Вызывает FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, SectionOwner)
1128     Вызывает MenuBuilder.EndSection()
1133 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1135 Объявляет — TSet<FTopLevelAssetPath> AllItemClasses;
1139 Объявляет — FTopLevelAssetPath SectionClassPath(UMovieSceneSection::StaticClass());
1140 Объявляет — TSet<FTopLevelAssetPath> SectionClasses;
1141 Вызывает AssetRegistryModule.Get().GetDerivedClassNames({ SectionClassPath }, TSet<FTopLevelAssetPath>(), SectionClasses)
1142 Вызывает AllItemClasses.Append(SectionClasses)
1145 Объявляет — FTopLevelAssetPath TrackClassPath(UMovieSceneTrack::StaticClass());
1146 Объявляет — TSet<FTopLevelAssetPath> TrackClasses;
1147 Вызывает AssetRegistryModule.Get().GetDerivedClassNames({ TrackClassPath }, TSet<FTopLevelAssetPath>(), TrackClasses)
1148 Вызывает AllItemClasses.Append(TrackClasses)
1153 Цикл — for (auto It = AllItemClasses.CreateIterator(); It; ++It)
1155   Объявляет — const UClass* Class = FSoftClassPath(It->ToString()).ResolveClass();
1156   Если (!Class || Class->HasMetaData("Hidden") || !Class->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass()))
1158     Вызывает It.RemoveCurrent()
1160   Иначе
1162     Объявляет — IMovieSceneAnimationMixerItemInterface* MixerItem = Cast<IMovieSceneAnimationMixerItemInterface>(Class->GetDefaultObject());
1163     Если (MixerItem && !MixerItem->IsVisibleInAddSectionMenu())
1166       Вызывает It.RemoveCurrent()
1172 Объявляет — TArray<IMovieSceneAnimMixerItemMenuProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimMixerItemMenuProvider>(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName());
1175 Вызывает Providers.Sort([](const IMovieSceneAnimMixerItemMenuProvider& A, const IMovieSceneAnimMixerItemMenuProvider& B) { return A.GetMixerItemMenuPriority() < B.GetMixerItemMenuPriority(); })
1180 Объявляет — TSet<const UClass*> HandledClasses;
1182 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
1183 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
1185 Объявляет — FViewModelPtr Model = WeakViewModel.Pin();
1186 Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = Model ? Model->FindAncestorOfType<IObjectBindingExtension>() : nullptr;
1187 Объявляет — FGuid ObjectBindingGuid = ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid();
1189 Объявляет — TArray<FGuid> ObjectBindings;
1190 Если (ObjectBindingGuid.IsValid())
1192   Вызывает ObjectBindings.Add(ObjectBindingGuid)
1196 Объявляет — int32 TargetRowIndex = INDEX_NONE;
1197 Объявляет — bool bCanAddChildTracks = true;
1199 Объявляет — bool bHasChildTrack = false;
1200 Если (LayerExtension)
1203   Записывает в TargetRowIndex значение LayerExtension->GetRowIndex()
1206   Объявляет — UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(TargetRowIndex);
1207   Если (Layer && !Layer->IsEmpty())
1209     Записывает в bCanAddChildTracks значение false
1211   Если (Layer && Layer->HasChildTrack())
1213     Записывает в bHasChildTrack значение true
1216 Иначе
1219   Записывает в TargetRowIndex значение INDEX_NONE
1223 Если (!bHasChildTrack && (AllItemClasses.Num() > 0 || Providers.Num() > 0))
1225   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AnimationCategoryLabel", "Animation:"))
1228   Перебор — for (IMovieSceneAnimMixerItemMenuProvider* Provider : Providers)
1230     Если (Provider)
1232       Объявляет — const UClass* HandledClass = Provider->GetHandledMixerItemClass();
1233       Если (HandledClass)
1236         Объявляет — const bool bIsTrackProvider = HandledClass->IsChildOf(UMovieSceneTrack::StaticClass());
1237         Если (bIsTrackProvider && !bCanAddChildTracks)
1239           Вызывает HandledClasses.Add(HandledClass)
1240           Переходит к следующей итерации — continue;
1243         Вызывает HandledClasses.Add(HandledClass)
1244         Вызывает Provider->PopulateAddMixerItemMenu(MenuBuilder, ObjectBindings, MixerTrack, Sequencer, TargetRowIndex)
1250   Перебор — for (const FTopLevelAssetPath& ClassPath : AllItemClasses)
1252     Объявляет — const UClass* Class = FSoftClassPath(ClassPath.ToString()).ResolveClass();
1253     Если (!Class || HandledClasses.Contains(Class))
1255       Переходит к следующей итерации — continue;
1259     Объявляет — const UObject* CDO = Class->GetDefaultObject();
1260     Объявляет — const IMovieSceneAnimationMixerItemInterface* ItemInterface = Cast<IMovieSceneAnimationMixerItemInterface>(CDO);
1262     Если (ItemInterface)
1264       Объявляет — FText DisplayName = ItemInterface->GetDisplayName();
1265       Если (DisplayName.IsEmpty())
1267         Записывает в DisplayName значение Class->GetDisplayNameText()
1270       Объявляет — FText Description = ItemInterface->GetDescription();
1271       Если (Description.IsEmpty())
1273         Записывает в Description значение Class->GetToolTipText()
1277       Объявляет — bool bIsSection = Class->IsChildOf(UMovieSceneSection::StaticClass());
1278       Объявляет — bool bIsTrack = Class->IsChildOf(UMovieSceneTrack::StaticClass());
1280       Если (bIsSection)
1282         Вызывает MenuBuilder.AddMenuEntry( DisplayName, Description, ItemInterface->GetIcon(), FUIAction(FExecuteAction::CreateLambda(CreateNewSection, ClassPath)) )
1289       Иначе
1289         Если (bIsTrack)
1292           Если (bCanAddChildTracks)
1294             Вызывает MenuBuilder.AddMenuEntry( DisplayName, Description, ItemInterface->GetIcon(), FUIAction(FExecuteAction::CreateLambda(CreateNewChildTrack, ObjectBindingGuid, ClassPath)) )
1305   Вызывает MenuBuilder.EndSection()
1311 Если (LayerExtension)
1314   Объявляет — UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(LayerExtension->GetRowIndex());
1315   Если (Layer)
1317     Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Layer, ObjectBindingGuid, Sequencer, LOCTEXT("LayerModifiers", "Layer Modifiers"))
1320     Если (Layer->HasChildTrack())
1323       Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, Layer->GetChildTrack(), ObjectBindingGuid, Sequencer, LOCTEXT("TrackModifiers", "Track Modifiers"))
1326     Иначе
1329       Объявляет — TArray<UMovieSceneSection*> LayerSections = Layer->GetSections();
1330       Если (LayerSections.Num() == 1 && LayerSections[0])
1332         Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, LayerSections[0], ObjectBindingGuid, Sequencer)
1337 Иначе
1340   Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, MixerTrack, ObjectBindingGuid, Sequencer)
1343 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-275327"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 869 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120602(FTopLevelAssetPath ClassPath)
```

Лямбда AST · строки 869–921

```
868 Захват лямбды — [WeakViewModel, WeakEditor]
870 Объявляет — UClass* SectionClass = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneSection>();
871 Если (!SectionClass)
873   Завершает вызов без значения
876 Вызывает check(SectionClass && SectionClass->IsChildOf(UMovieSceneSection::StaticClass()) && SectionClass->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass()))
878 Объявляет — TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin();
879 Объявляет — TViewModelPtr<ITrackRowExtension> LayerExtension = WeakViewModel.ImplicitPin();
880 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
881 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
883 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = LayerExtension ? Cast<UMovieSceneAnimationMixerTrack>(LayerExtension->GetParentTrack()) : Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr;
885 Если (Sequencer && MixerTrack)
887   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddSectionTransaction", "Add New {0} Section"), SectionClass->GetDisplayNameText()));
889   Вызывает MixerTrack->Modify()
891   Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneSection>(MixerTrack, SectionClass, NAME_None, RF_Transactional);
894   Объявляет — int32 NewRowIndex;
895   Если (LayerExtension)
898     Записывает в NewRowIndex значение LayerExtension->GetRowIndex()
900   Иначе
903     Объявляет — int32 MaxRowIndex = -1;
904     Перебор — for (UMovieSceneSection* Section : MixerTrack->GetAllSections())
906       Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Section->GetRowIndex())
909     Записывает в NewRowIndex значение FMath::Max(MaxRowIndex + 1, MixerTrack->GetNextChildTrackRowIndex())
912   Вызывает NewSection->SetRowIndex(NewRowIndex)
917   Вызывает static_cast<UMovieSceneTrack*>(MixerTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*NewSection})
919   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275328"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 925 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120702(FGuid ObjectBinding, FTopLevelAssetPath ClassPath)
```

Лямбда AST · строки 925–983

```
924 Захват лямбды — [WeakViewModel, WeakEditor]
926 Объявляет — UClass* TrackClass = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneTrack>();
927 Если (!TrackClass)
929   Завершает вызов без значения
932 Вызывает check(TrackClass && TrackClass->IsChildOf(UMovieSceneTrack::StaticClass()) && TrackClass->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass()))
934 Объявляет — TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin();
935 Объявляет — TViewModelPtr<ITrackRowExtension> LayerExtension = WeakViewModel.ImplicitPin();
937 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
938 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
940 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = LayerExtension ? Cast<UMovieSceneAnimationMixerTrack>(LayerExtension->GetParentTrack()) : Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr;
942 Если (Sequencer && MixerTrack)
945   Если (LayerExtension)
947     Объявляет — const int32 LayerRowIndex = LayerExtension->GetRowIndex();
948     Объявляет — UMovieSceneAnimationMixerLayer* Layer = MixerTrack->GetLayer(LayerRowIndex);
949     Если (Layer && !Layer->IsEmpty())
952       Завершает вызов без значения
956   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddChildTrackTransaction", "Add New {0} Child Track"), TrackClass->GetDisplayNameText()));
958   Вызывает MixerTrack->Modify()
961   Объявляет — int32 NewRowIndex;
962   Если (LayerExtension)
965     Записывает в NewRowIndex значение LayerExtension->GetRowIndex()
967   Иначе
970     Объявляет — int32 MaxRowIndex = -1;
971     Перебор — for (UMovieSceneSection* Section : MixerTrack->GetAllSections())
973       Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Section->GetRowIndex())
976     Записывает в NewRowIndex значение FMath::Max(MaxRowIndex + 1, MixerTrack->GetNextChildTrackRowIndex())
979   Объявляет — UMovieSceneTrack* NewChildTrack = MixerTrack->AddChildTrack(ObjectBinding, TrackClass, NewRowIndex);
981   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275329"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 998 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120802()
```

Лямбда AST · строки 998–1017

```
997 Захват лямбды — [WeakViewModel, WeakEditor]
999 Объявляет — TViewModelPtr<ITrackExtension> Track = WeakViewModel.ImplicitPin();
1000 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
1001 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
1003 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Track ? Cast<UMovieSceneAnimationMixerTrack>(Track->GetTrack()) : nullptr;
1004 Если (Sequencer && MixerTrack)
1006   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddLayerTransaction", "Add Layer"));
1007   Вызывает MixerTrack->Modify()
1010   Объявляет — int32 NextRowIndex = MixerTrack->ComputeNextAvailableRowIndex();
1013   Вызывает MixerTrack->GetOrCreateLayer(NextRowIndex)
1015   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275330"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1034 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120902()
```

Лямбда AST · строки 1034–1049

```
1033 Захват лямбды — [WeakViewModel, WeakEditor, CurrentLayerIndex]
1035 Объявляет — TViewModelPtr<ITrackRowExtension> LayerExt = WeakViewModel.ImplicitPin();
1036 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
1037 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
1039 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = LayerExt ? Cast<UMovieSceneAnimationMixerTrack>(LayerExt->GetParentTrack()) : nullptr;
1040 Если (Sequencer && MixerTrack)
1042   Объявляет — FScopedTransaction Transaction(LOCTEXT("InsertLayerAboveTransaction", "Insert Layer Above"));
1043   Вызывает MixerTrack->Modify()
1045   Вызывает MixerTrack->InsertLayer(CurrentLayerIndex)
1047   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275331"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1057 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120a02()
```

Лямбда AST · строки 1057–1072

```
1056 Захват лямбды — [WeakViewModel, WeakEditor, CurrentLayerIndex]
1058 Объявляет — TViewModelPtr<ITrackRowExtension> LayerExt = WeakViewModel.ImplicitPin();
1059 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin();
1060 Объявляет — TSharedPtr<ISequencer> Sequencer = Editor ? Editor->GetSequencer() : nullptr;
1062 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = LayerExt ? Cast<UMovieSceneAnimationMixerTrack>(LayerExt->GetParentTrack()) : nullptr;
1063 Если (Sequencer && MixerTrack)
1065   Объявляет — FScopedTransaction Transaction(LOCTEXT("InsertLayerBelowTransaction", "Insert Layer Below"));
1066   Вызывает MixerTrack->Modify()
1068   Вызывает MixerTrack->InsertLayer(CurrentLayerIndex + 1)
1070   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275332"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120b02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1084 · function

```
UMovieSceneSection * UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120b02(auto&& Sections)
```

Лямбда AST · строки 1084–1093

```
1083 Захват лямбды — []
1085 Перебор — for (UMovieSceneSection* Section : Sections)
1087   Если (Section && Section->GetTimeWarp())
1089     Возвращает Section
1092 Возвращает nullptr
```

<a id="sym-275333"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120c02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1176 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu::__anon3ef13b120c02(const IMovieSceneAnimMixerItemMenuProvider& A, const IMovieSceneAnimMixerItemMenuProvider& B)
```

Лямбда AST · строки 1176–1178

```
1175 Захват лямбды — []
1177 Возвращает A.GetMixerItemMenuPriority() < B.GetMixerItemMenuPriority()
```

<a id="sym-275334"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::HandleAddAnimationTrackMenuEntryExecute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1346 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::HandleAddAnimationTrackMenuEntryExecute(TArray<FGuid> ObjectBindings)
```

AST · строки 1346–1373

```
1348 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
1350 Если (MovieScene == nullptr)
1352   Завершает вызов без значения
1355 Если (MovieScene->IsReadOnly())
1357   Завершает вызов без значения
1360 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAnimationTrack_Transaction", "Add Animation Track"));
1362 Вызывает MovieScene->Modify()
1364 Перебор — for (const FGuid& Guid : ObjectBindings)
1366   Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(Guid, UMovieSceneAnimationMixerTrack::StaticClass());
1367   Если (TrackResult.bWasCreated)
1369     Объявляет — UMovieSceneAnimationMixerTrack* AnimTrack = CastChecked<UMovieSceneAnimationMixerTrack>(TrackResult.Track);
1370     Вызывает AnimTrack->SetDisplayName(AnimTrack->GetDefaultDisplayName())
```

<a id="sym-275335"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnCreateAdditionalTrailHierarchies

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1375 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnCreateAdditionalTrailHierarchies(TArray<TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>> & TrailHierarchies,TWeakPtr<ISequencer> WeakSequencer)
```

AST · строки 1375–1397

```
1380 Объявляет — TSharedPtr<ISequencer> OurSequencer = GetSequencer();
1381 Объявляет — TSharedPtr<ISequencer> TargetSequencer = WeakSequencer.Pin();
1382 Если (!OurSequencer || !TargetSequencer || OurSequencer != TargetSequencer)
1384   Завершает вызов без значения
1387 Записывает в MixerTrailHierarchy значение MakeShared<FAnimMixerTrailHierarchy>(WeakSequencer)
1388 Вызывает MixerTrailHierarchy->Initialize()
1389 Вызывает TrailHierarchies.Add(MixerTrailHierarchy)
1392 Если (UAnimationMixerTrackEditMode* MixerEditMode = Cast<UAnimationMixerTrackEditMode>( GLevelEditorModeTools().GetActiveScriptableMode(UAnimationMixerTrackEditMode::ModeName)))
1395   Вызывает MixerEditMode->SetTrailHierarchy(MixerTrailHierarchy)
```

<a id="sym-275336"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1399 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 1399–1468

```
1401 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
1402 Если (!MixerTrack)
1402   Завершает вызов без значения
1404 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1405 Если (!SequencerPtr)
1405   Завершает вызов без значения
1407 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence() ? SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() : nullptr;
1408 Если (!MovieScene)
1408   Завершает вызов без значения
1410 Объявляет — FGuid ObjectBinding;
1411 Если (!MovieScene->FindTrackBinding(*MixerTrack, ObjectBinding))
1411   Завершает вызов без значения
1413 Объявляет — USkeletalMeshComponent* SkelMeshComp = AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1414 Если (!SkelMeshComp || !SkelMeshComp->GetSkeletalMeshAsset())
1414   Завершает вызов без значения
1416 Объявляет — USkeleton* Skeleton = SkelMeshComp->GetSkeletalMeshAsset()->GetSkeleton();
1417 Если (!Skeleton)
1417   Завершает вызов без значения
1419 Объявляет — UObject* BoundObject = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
1421 Вызывает MenuBuilder.BeginSection("AnimMixerBake", LOCTEXT("AnimMixerBake", "Bake"))
1423 Объявляет — UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter LayerFilter;
1424 Записывает в LayerFilter.bSkipRootMotionConversion значение false
1425 Вызывает UE::Sequencer::AnimMixerBake::BuildBakeMenuSection( MenuBuilder, SequencerPtr, MixerTrack, SkelMeshComp, Skeleton, ObjectBinding, BoundObject, bFilterAssetBySkeleton, LayerFilter, // empty filter = whole track // ChildTrackFactory: create bake track as a child track at the end of the mixer [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding] (UMovieScene* InMovieScene, TSubclassOf<UMovieSceneTrack> TrackClass) -> UMovieSceneTrack* { UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return nullptr; } MixerTrack->Modify(); int32 NewRowIndex = MixerTrack->ComputeNextAvailableRowIndex(); return MixerTrack->AddChildTrack(ObjectBinding, TrackClass, NewRowIndex); }, // Section layers get muted via SetRowEvalDisabled on the mixer track; child-track layers // own their own UMovieSceneTrack and must be disabled directly. [this, WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack)] (UMovieSceneTrack* /*BakeTrack*/, UObject* /*ControlRigObj*/, bool bSuccess) { TSharedPtr<ISequencer> Seq = GetSequencer(); UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!Seq || !MixerTrack || !bSuccess) return; const int32 NewLayerIndex = MixerTrack->ComputeNextAvailableRowIndex() - 1; MixerTrack->Modify(); for (const TObjectPtr<UMovieSceneAnimationMixerLayer>& Layer : MixerTrack->GetLayers()) { if (!Layer || Layer->GetLayerIndex() >= NewLayerIndex) { continue; } if (UMovieSceneTrack* ChildTrack = Layer->GetChildTrack()) { MovieSceneHelpers::DisableTrack(ChildTrack); } else { MixerTrack->SetRowEvalDisabled(true, Layer->GetLayerIndex()); } } Seq->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); })
1465 Вызывает MenuBuilder.AddSeparator()
1467 Вызывает MenuBuilder.EndSection()
```

<a id="sym-275337"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu::__anon3ef13b120d02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1432 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu::__anon3ef13b120d02(UMovieScene* InMovieScene, TSubclassOf<UMovieSceneTrack> TrackClass)
```

Лямбда AST · строки 1432–1438

```
1430 Захват лямбды — [WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack), ObjectBinding]
1433 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1434 Если (!MixerTrack)
1434   Возвращает nullptr
1435 Вызывает MixerTrack->Modify()
1436 Объявляет — int32 NewRowIndex = MixerTrack->ComputeNextAvailableRowIndex();
1437 Возвращает MixerTrack->AddChildTrack(ObjectBinding, TrackClass, NewRowIndex)
```

<a id="sym-275338"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu::__anon3ef13b120e02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.cpp, строка 1443 · function

```
UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu::__anon3ef13b120e02(UMovieSceneTrack* , UObject* , bool bSuccess)
```

Лямбда AST · строки 1443–1464

```
1441 Захват лямбды — [this, WeakMixerTrack = TWeakObjectPtr<UMovieSceneAnimationMixerTrack>(MixerTrack)]
1444 Объявляет — TSharedPtr<ISequencer> Seq = GetSequencer();
1445 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
1446 Если (!Seq || !MixerTrack || !bSuccess)
1446   Завершает вызов без значения
1448 Объявляет — const int32 NewLayerIndex = MixerTrack->ComputeNextAvailableRowIndex() - 1;
1449 Вызывает MixerTrack->Modify()
1450 Перебор — for (const TObjectPtr<UMovieSceneAnimationMixerLayer>& Layer : MixerTrack->GetLayers())
1452   Если (!Layer || Layer->GetLayerIndex() >= NewLayerIndex)
1452     Переходит к следующей итерации — continue;
1453   Если (UMovieSceneTrack* ChildTrack = Layer->GetChildTrack())
1455     Вызывает MovieSceneHelpers::DisableTrack(ChildTrack)
1457   Иначе
1459     Вызывает MixerTrack->SetRowEvalDisabled(true, Layer->GetLayerIndex())
1463 Вызывает Seq->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-275339"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(TSharedRef<ISequencerSection>,FOnMakeSectionInterfaceDelegate,UMovieSceneSection &,UMovieSceneTrack &,FGuid)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ISequencerSection>,FOnMakeSectionInterfaceDelegate,UMovieSceneSection &,UMovieSceneTrack &,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-275340"></a>

## UE::Sequencer::FAnimMixerAnimationSection::FAnimMixerAnimationSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 34 · function

```
UE::Sequencer::FAnimMixerAnimationSection::FAnimMixerAnimationSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 34–37

```
35 Инициализирует — : FCommonAnimationSection(InSection, InSequencer)
36 Пустое тело функции.
```

<a id="sym-275341"></a>

## UE::Sequencer::FAnimMixerAnimationSection::ShouldShowLegacyBoneMatching

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 39 · function

```
bool UE::Sequencer::FAnimMixerAnimationSection::ShouldShowLegacyBoneMatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-275342"></a>

## UE::Sequencer::FAnimMixerAnimationSection::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 40 · prototype

```
const FSlateBrush * UE::Sequencer::FAnimMixerAnimationSection::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275296)

<a id="sym-275343"></a>

## UE::Sequencer::FAnimMixerAnimationSection::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 42 · prototype

```
int32 UE::Sequencer::FAnimMixerAnimationSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275297)

<a id="sym-275344"></a>

## UE::Sequencer::FAnimMixerAnimationSection::GetContentPadding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 43 · prototype

```
FMargin UE::Sequencer::FAnimMixerAnimationSection::GetContentPadding() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275298)

<a id="sym-275345"></a>

## UE::Sequencer::FAnimMixerAnimationSection::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 44 · prototype

```
void UE::Sequencer::FAnimMixerAnimationSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275300)

<a id="sym-275346"></a>

## UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 46 · prototype

```
void UE::Sequencer::FAnimMixerAnimationSection::PopulateCreateTransitionMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0276.md#sym-275301)

<a id="sym-275347"></a>

## UE::Sequencer::FAnimMixerAnimationSection::PopulateTransitionTypeMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 47 · prototype

```
void UE::Sequencer::FAnimMixerAnimationSection::PopulateTransitionTypeMenu(FMenuBuilder & MenuBuilder,UMovieSceneSection * OtherSection,TArray<UClass * > TransitionClasses)
```

[Разбор связанной реализации](symbols-0276.md#sym-275303)

<a id="sym-275348"></a>

## UE::Sequencer::FAnimMixerAnimationSection::CreateTransitionToSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 48 · prototype

```
void UE::Sequencer::FAnimMixerAnimationSection::CreateTransitionToSection(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection,UClass * TransitionClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275304)

<a id="sym-275349"></a>

## UE::Sequencer::FAnimMixerAnimationSection::CalculateTransitionPadding

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 52 · prototype

```
float UE::Sequencer::FAnimMixerAnimationSection::CalculateTransitionPadding(const FTimeToPixel & TimeConverter) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275299)

<a id="sym-275350"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::CreateTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 64 · prototype

```
TSharedRef<ISequencerTrackEditor> UE::Sequencer::FAnimationMixerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275307)

<a id="sym-275351"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::RegisterCustomMixerAnimSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 67 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::RegisterCustomMixerAnimSection(const UClass * InClass,FOnMakeSectionInterfaceDelegate InMakeSectionInterfaceDelegate)
```

Передаёт управление MakeSectionInterfaceCallbacks.Add с аргументами TTuple<const UClass*, FOnMakeSectionInterfaceDelegate>{InClass, InMakeSectionInterfaceDelegate}. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает MakeSectionInterfaceCallbacks.Add(TTuple<const UClass*, FOnMakeSectionInterfaceDelegate>{InClass, InMakeSectionInterfaceDelegate})
```

<a id="sym-275352"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::UnregisterCustomMixerAnimSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 72 · function

```
void UE::Sequencer::FAnimationMixerTrackEditor::UnregisterCustomMixerAnimSection(const UClass * InClass)
```

Передаёт управление MakeSectionInterfaceCallbacks.Remove с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает MakeSectionInterfaceCallbacks.Remove(InClass)
```

<a id="sym-275353"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::FAnimationMixerTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 79 · prototype

```
UE::Sequencer::FAnimationMixerTrackEditor::FAnimationMixerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275308)

<a id="sym-275354"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 83 · prototype

```
FText UE::Sequencer::FAnimationMixerTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275312)

<a id="sym-275355"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 84 · prototype

```
TSharedRef<ISequencerSection> UE::Sequencer::FAnimationMixerTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275325)

<a id="sym-275356"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildOutlinerColumnWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 85 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FAnimationMixerTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0276.md#sym-275320)

<a id="sym-275357"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 86 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275313)

<a id="sym-275358"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnInitialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 87 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-0276.md#sym-275309)

<a id="sym-275359"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnRelease

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 88 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0276.md#sym-275310)

<a id="sym-275360"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::SupportsSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 89 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275321)

<a id="sym-275361"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::SupportsType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 90 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275322)

<a id="sym-275362"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 91 · prototype

```
const FSlateBrush * UE::Sequencer::FAnimationMixerTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275323)

<a id="sym-275363"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetTrackClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 92 · prototype

```
TSubclassOf<UMovieSceneCommonAnimationTrack> UE::Sequencer::FAnimationMixerTrackEditor::GetTrackClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275324)

<a id="sym-275364"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::ShouldActivateSkeletalAnimEditMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 93 · function

```
bool UE::Sequencer::FAnimationMixerTrackEditor::ShouldActivateSkeletalAnimEditMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-275365"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 94 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0276.md#sym-275336)

<a id="sym-275366"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetHandledMixerItemClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 97 · prototype

```
const UClass * UE::Sequencer::FAnimationMixerTrackEditor::GetHandledMixerItemClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275311)

Комментарий исходника

```
IMovieSceneAnimMixerItemMenuProvider interface
```

<a id="sym-275367"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddMixerItemMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 98 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275314)

<a id="sym-275368"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::PopulateObjectBindingAnimationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 99 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

[Разбор связанной реализации](symbols-0276.md#sym-275315)

<a id="sym-275369"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::GetObjectBindingAnimationMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 100 · function

```
int32 UE::Sequencer::FAnimationMixerTrackEditor::GetObjectBindingAnimationMenuPriority() const
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-275370"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 105 · prototype

```
TSharedRef<SWidget> UE::Sequencer::FAnimationMixerTrackEditor::BuildAddSectionSubMenu(TWeakViewModelPtr<IOutlinerExtension> WeakViewModel,TWeakViewModelPtr<FSequencerEditorViewModel> WeakEditor)
```

[Разбор связанной реализации](symbols-0276.md#sym-275326)

<a id="sym-275371"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::HandleAddAnimationTrackMenuEntryExecute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 106 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::HandleAddAnimationTrackMenuEntryExecute(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0276.md#sym-275334)

<a id="sym-275372"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::HandleAddMixerTrackWithTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 107 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::HandleAddMixerTrackWithTarget(TArray<FGuid> ObjectBindings,TInstancedStruct<FMovieSceneMixedAnimationTarget> Target)
```

[Разбор связанной реализации](symbols-0276.md#sym-275319)

<a id="sym-275373"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 108 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::BuildTargetSelectionMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275316)

<a id="sym-275374"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddAnimationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 109 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::PopulateAddAnimationMenu(FMenuBuilder & MenuBuilder,TWeakViewModelPtr<IOutlinerExtension> WeakViewModel,TWeakViewModelPtr<FSequencerEditorViewModel> WeakEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-275375"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::FilterAnimSequences

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 111 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackEditor::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-275376"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnAnimationAssetSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 112 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnAnimationAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

Реализация для этой записи пока не установлена.

<a id="sym-275377"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnAnimationAssetEnterPressed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 113 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnAnimationAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

Реализация для этой записи пока не установлена.

<a id="sym-275378"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::OnCreateAdditionalTrailHierarchies

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 115 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::OnCreateAdditionalTrailHierarchies(TArray<TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>> & TrailHierarchies,TWeakPtr<ISequencer> WeakSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275335)

<a id="sym-275379"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::RegisterMakeSectionInterfaceCallback

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 125 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::RegisterMakeSectionInterfaceCallback(const UClass * SectionClass,FOnMakeSectionInterfaceDelegate Callback)
```

[Разбор связанной реализации](symbols-0276.md#sym-275305)

<a id="sym-275380"></a>

## UE::Sequencer::FAnimationMixerTrackEditor::UnregisterMakeSectionInterfaceCallback

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/MovieSceneAnimationMixerTrackEditor.h, строка 126 · prototype

```
void UE::Sequencer::FAnimationMixerTrackEditor::UnregisterMakeSectionInterfaceCallback(const UClass * SectionClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275306)

<a id="sym-275381"></a>

## UE::Sequencer::HasOverlappingReferenceSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 29 · function

```
bool UE::Sequencer::HasOverlappingReferenceSections(UMovieSceneSection * Section)
```

AST · строки 29–48

```
31 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
32 Если (!MixerTrack)
34   Возвращает false
37 Перебор — for (UMovieSceneSection* Other : MixerTrack->GetAllSections())
39   Если (Other && Other != Section && !Other->IsA<UMovieSceneAnimTransitionSectionBase>() && !TRange<FFrameNumber>::Intersection(Section->GetRange(), Other->GetRange()).IsEmpty() && !WouldCreateBoneMatchCycle(Other, Section))
44     Возвращает true
47 Возвращает false
```

<a id="sym-275382"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 50 · function

```
UClass * UE::Sequencer::FRootMotionSettingsDecorationEditor::GetDecorationClass() const
```

Возвращает результат UMovieSceneRootMotionSettingsDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UMovieSceneRootMotionSettingsDecoration::StaticClass()
```

<a id="sym-275383"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 55 · function

```
const FSlateBrush * UE::Sequencer::FRootMotionSettingsDecorationEditor::GetIconBrush() const
```

AST · строки 55–58

```
57 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.RootMotionSettings")
```

<a id="sym-275384"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetMenuIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 60 · function

```
FSlateIcon UE::Sequencer::FRootMotionSettingsDecorationEditor::GetMenuIcon() const
```

AST · строки 60–63

```
62 Возвращает FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.RootMotionSettings")
```

<a id="sym-275385"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OnSectionInterfaceCreated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 65 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OnSectionInterfaceCreated(UMovieSceneSection & Section,UObject & Decoration,TWeakPtr<ISequencer> Sequencer)
```

AST · строки 65–97

```
70 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = Cast<UMovieSceneRootMotionSettingsDecoration>(&Decoration);
71 Если (!Settings)
73   Завершает вызов без значения
76 Если (TrackedDecorations.Contains(Settings))
78   Завершает вызов без значения
81 Вызывает Settings->BoneMatchChannel.OnKeyMovedEvent().AddRaw(this, &FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyMoved)
82 Вызывает Settings->BoneMatchChannel.OnKeyDeletedEvent().AddRaw(this, &FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyDeleted)
84 Объявляет — TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakDecoration(Settings);
86 Объявляет — FTrackedSectionInfo Info;
87 Записывает в Info.Section значение &Section
88 Записывает в Info.DecorationSigHandle значение Settings->OnSignatureChanged().AddRaw(this, &FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged, WeakDecoration)
91 Записывает в Info.SectionSigHandle значение Section.OnSignatureChanged().AddRaw(this, &FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged, WeakDecoration)
93 Записывает в Info.LastDecorationSignature значение Settings->GetSignature()
94 Записывает в Info.LastSectionSignature значение Section.GetSignature()
96 Вызывает TrackedDecorations.Add(Settings, MoveTemp(Info))
```

<a id="sym-275386"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::FindTrackedInfoForChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 99 · function

```
FRootMotionSettingsDecorationEditor::FTrackedSectionInfo * UE::Sequencer::FRootMotionSettingsDecorationEditor::FindTrackedInfoForChannel(FMovieSceneChannel * Channel,UMovieSceneRootMotionSettingsDecoration * & OutDecoration)
```

AST · строки 99–113

```
102 Записывает в OutDecoration значение nullptr
103 Перебор — for (TPair<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>, FTrackedSectionInfo>& Pair : TrackedDecorations)
105   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = Pair.Key.Get();
106   Если (Decoration && &Decoration->BoneMatchChannel == Channel)
108     Записывает в OutDecoration значение Decoration
109     Возвращает &Pair.Value
112 Возвращает nullptr
```

<a id="sym-275387"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::~FRootMotionSettingsDecorationEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 115 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::~FRootMotionSettingsDecorationEditor()
```

AST · строки 115–136

```
117 Перебор — for (TPair<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>, FTrackedSectionInfo>& Pair : TrackedDecorations)
119   Если (UMovieSceneRootMotionSettingsDecoration* Decoration = Pair.Key.Get())
121     Вызывает Decoration->BoneMatchChannel.OnKeyMovedEvent().RemoveAll(this)
122     Вызывает Decoration->BoneMatchChannel.OnKeyDeletedEvent().RemoveAll(this)
123     Если (Pair.Value.DecorationSigHandle.IsValid())
125       Вызывает Decoration->OnSignatureChanged().Remove(Pair.Value.DecorationSigHandle)
128   Если (UMovieSceneSection* Section = Pair.Value.Section.Get())
130     Если (Pair.Value.SectionSigHandle.IsValid())
132       Вызывает Section->OnSignatureChanged().Remove(Pair.Value.SectionSigHandle)
```

<a id="sym-275388"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 138 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyMoved(FMovieSceneChannel * Channel,const TArray<FKeyMoveEventItem> & Items)
```

AST · строки 138–248

```
140 Объявляет — using namespace UE::MovieScene;
142 Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = nullptr;
143 Объявляет — FTrackedSectionInfo* Info = FindTrackedInfoForChannel(Channel, Decoration);
144 Если (!Info)
146   Завершает вызов без значения
149 Объявляет — UMovieSceneSection* Section = Info->Section.Get();
150 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
151 Если (!Section || !SequencerPtr || !Decoration || Items.IsEmpty())
153   Завершает вызов без значения
156 Если (!Decoration->HasBoneMatch())
158   Завершает вызов без значения
161 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
162 Если (!MixerTrack)
164   Завершает вызов без значения
167 Объявляет — TMovieSceneChannelData<FMovieSceneBoneMatchData> Data = Decoration->BoneMatchChannel.GetData();
168 Объявляет — TArrayView<FMovieSceneBoneMatchData> Values = Data.GetValues();
169 Если (Items[0].NewIndex < 0 || Items[0].NewIndex >= Values.Num())
171   Завершает вызов без значения
174 Объявляет — FMovieSceneBoneMatchData& KeyValue = Values[Items[0].NewIndex];
175 Объявляет — const FFrameNumber KeyTime = Items[0].NewFrame;
178 Объявляет — bool bValid = Section->GetRange().Contains(KeyTime);
186 Если (bValid)
188   Объявляет — UMovieSceneSection* Ref = KeyValue.ReferenceSection.Get();
189   Если (Ref)
191     Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(Section->GetRange(), Ref->GetRange());
192     Если (Overlap.IsEmpty() || !Overlap.Contains(KeyTime))
194       Записывает в bValid значение false
197   Иначе
199     Объявляет — const int32 TargetRow = Section->GetRowIndex();
200     Объявляет — bool bHasUnderlyingPose = false;
201     Перебор — for (UMovieSceneSection* Other : MixerTrack->GetAllSections())
203       Если (Other && Other != Section && !Other->IsA<UMovieSceneAnimTransitionSectionBase>() && Other->GetRowIndex() <= TargetRow && Other->GetRange().Contains(KeyTime))
208         Записывает в bHasUnderlyingPose значение true
209         Выходит из ближайшего цикла или switch — break;
212     Если (!bHasUnderlyingPose)
214       Записывает в bValid значение false
219 Если (!bValid)
221   Записывает в KeyValue.bIsValid значение false
222   Записывает в KeyValue.bIsDirty значение true
223   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
224   Завершает вызов без значения
227 Объявляет — AnimMixerBoneMatching::FBoneMatchingContext Context;
228 Записывает в Context.Linker значение SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker()
229 Записывает в Context.InstanceHandle значение SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle()
230 Записывает в Context.MixerTrack значение MixerTrack
231 Записывает в Context.CurrentTime значение FFrameTime(KeyTime)
233 Объявляет — FMovieSceneBoneMatchData Result = AnimMixerBoneMatching::ComputeBoneMatch( Section, KeyValue, Context);
236 Записывает в KeyValue значение Result
239 Если (Result.bIsValid)
241   Объявляет — TSet<UMovieSceneSection*> Visited;
242   Вызывает Visited.Add(Section)
243   Вызывает AnimMixerBoneMatching::PropagateRematch(Section, Context, Visited)
247 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-275389"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyDeleted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 250 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyDeleted(FMovieSceneChannel * Channel,const TArray<FKeyAddOrDeleteEventItem> & Items)
```

AST · строки 250–268

```
252 Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = nullptr;
253 Объявляет — FTrackedSectionInfo* Info = FindTrackedInfoForChannel(Channel, Decoration);
254 Если (!Info)
256   Завершает вызов без значения
259 Объявляет — UMovieSceneSection* Section = Info->Section.Get();
260 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
261 Если (!Section || !SequencerPtr)
263   Завершает вызов без значения
266 Вызывает Section->InvalidateChannelProxy()
267 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275390"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 270 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged(TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakDecoration)
```

AST · строки 270–281

```
273 Если (bHandlingSignatureChange || !WeakDecoration.IsValid())
275   Завершает вызов без значения
280 Вызывает PendingRematches.Add(WeakDecoration)
```

<a id="sym-275391"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::Tick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 283 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::Tick(float)
```

AST · строки 283–438

```
285 Объявляет — using namespace UE::MovieScene;
287 Цикл — for (auto It = TrackedDecorations.CreateIterator(); It; ++It)
289   Если (!It.Key().Get() || !It.Value().Section.Get())
291     Вызывает It.RemoveCurrent()
295 Если (PendingRematches.IsEmpty())
297   Завершает вызов без значения
300 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
301 Если (!SequencerPtr)
303   Вызывает PendingRematches.Reset()
304   Завершает вызов без значения
307 Объявляет — TSet<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> ToProcess = MoveTemp(PendingRematches);
308 Вызывает PendingRematches.Reset()
312 Операция — struct FRematchWork { UMovieSceneSection* Section; UMovieSceneAnimationMixerTrack* MixerTrack; }
317 Объявляет — TArray<FRematchWork, TInlineAllocator<4>> Work;
320 Объявляет — TGuardValue<bool> ReentranceGuard(bHandlingSignatureChange, true);
322 Перебор — for (const TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>& WeakDecoration : ToProcess)
324   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = WeakDecoration.Get();
325   Если (!Decoration)
327     Переходит к следующей итерации — continue;
330   Объявляет — FTrackedSectionInfo* Info = TrackedDecorations.Find(WeakDecoration);
331   Если (!Info)
333     Переходит к следующей итерации — continue;
336   Объявляет — UMovieSceneSection* Section = Info->Section.Get();
337   Если (!Section)
339     Переходит к следующей итерации — continue;
344   Объявляет — const FGuid CurrentDecorationSignature = Decoration->GetSignature();
345   Объявляет — const FGuid CurrentSectionSignature = Section->GetSignature();
346   Если (CurrentDecorationSignature == Info->LastDecorationSignature && CurrentSectionSignature == Info->LastSectionSignature)
349     Переходит к следующей итерации — continue;
351   Записывает в Info->LastDecorationSignature значение CurrentDecorationSignature
352   Записывает в Info->LastSectionSignature значение CurrentSectionSignature
354   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
355   Если (!MixerTrack)
357     Переходит к следующей итерации — continue;
360   Объявляет — bool bHasDependentSection = false;
361   Перебор — for (UMovieSceneSection* Other : MixerTrack->GetAllSections())
363     Если (!Other || Other == Section || Other->IsA<UMovieSceneAnimTransitionSectionBase>())
365       Переходит к следующей итерации — continue;
367     Объявляет — UMovieSceneRootMotionSettingsDecoration* OtherDecoration = Other->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
368     Если (!OtherDecoration || !OtherDecoration->HasBoneMatch())
370       Переходит к следующей итерации — continue;
373     Объявляет — TMovieSceneChannelData<FMovieSceneBoneMatchData> OtherData = OtherDecoration->BoneMatchChannel.GetData();
374     Объявляет — TArrayView<const FFrameNumber> OtherTimes = OtherData.GetTimes();
375     Если (OtherTimes.IsEmpty())
377       Переходит к следующей итерации — continue;
379     Объявляет — const FFrameNumber OtherKeyTime = OtherTimes[0];
380     Объявляет — UMovieSceneSection* OtherRef = OtherDecoration->GetBoneMatchData().ReferenceSection.Get();
382     Если (AnimMixerBoneMatching::DoesSectionAffectBoneMatch(Section, Other, OtherKeyTime, OtherRef))
384       Записывает в bHasDependentSection значение true
385       Выходит из ближайшего цикла или switch — break;
389   Если (bHasDependentSection)
391     Вызывает Work.Add({ Section, MixerTrack })
396 Если (Work.IsEmpty())
398   Завершает вызов без значения
401 Объявляет — UMovieSceneEntitySystemLinker* Linker = SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker();
402 Если (!Linker)
404   Завершает вызов без значения
407 Объявляет — TGuardValue<bool> ReentranceGuard(bHandlingSignatureChange, true);
409 Объявляет — const FInstanceHandle RootInstanceHandle = SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle();
414 Объявляет — TSet<UMovieSceneAnimationMixerTrack*> SeenTracks;
415 Перебор — for (const FRematchWork& Item : Work)
417   Если (Item.MixerTrack && !SeenTracks.Contains(Item.MixerTrack))
419     Вызывает SeenTracks.Add(Item.MixerTrack)
420     Вызывает Item.MixerTrack->RebuildDirtyAccumulatedOffsetCache(Linker, RootInstanceHandle)
424 Перебор — for (const FRematchWork& Item : Work)
426   Объявляет — AnimMixerBoneMatching::FBoneMatchingContext Context;
427   Записывает в Context.Linker значение Linker
428   Записывает в Context.InstanceHandle значение RootInstanceHandle
429   Записывает в Context.MixerTrack значение Item.MixerTrack
430   Записывает в Context.CurrentTime значение SequencerPtr->GetLocalTime().Time
432   Объявляет — TSet<UMovieSceneSection*> Visited;
433   Вызывает Visited.Add(Item.Section)
434   Вызывает AnimMixerBoneMatching::PropagateRematch(Item.Section, Context, Visited)
437 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-275392"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 440 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneSection & Section,UObject & Decoration,const FGuid & ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

AST · строки 440–462

```
447 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = Cast<UMovieSceneRootMotionSettingsDecoration>(&Decoration);
448 Если (!Settings)
450   Завершает вызов без значения
453 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RootTransform_Label", "Root Transform"), LOCTEXT("RootTransform_Tooltip", "Options for root transform behavior from this section"), FNewMenuDelegate::CreateRaw(this, &FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu, TWeakObjectPtr<UMovieSceneSection>(&Section), TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>(Settings), ObjectBinding, Sequencer) )
```

<a id="sym-275393"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 464 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu(FMenuBuilder & MenuBuilder,TWeakObjectPtr<UMovieSceneSection> WeakSection,TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakSettings,FGuid ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

AST · строки 464–700

```
471 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
472 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get();
473 Если (!Section || !Settings)
475   Завершает вызов без значения
478 Объявляет — const bool bBoneMatchInvalid = Settings->HasBoneMatch() && !Settings->GetBoneMatchData().bIsValid;
480 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RootTransformModeSection_Label", "Root Transform Mode"))
482 Объявляет — FCanExecuteAction AlwaysExecute = FCanExecuteAction::CreateLambda([] { return true; });
484 Объявляет — auto IsMode = [WeakSettings](EMovieSceneRootMotionTransformMode Mode) { if (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get()) { return Settings->GetRootTransformMode() == Mode; } return Mode == EMovieSceneRootMotionTransformMode::Asset; };
493 Объявляет — auto SetMode = [WeakSettings, WeakSection, Sequencer](EMovieSceneRootMotionTransformMode Mode) { UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get(); UMovieSceneSection* Section = WeakSection.Get(); if (Settings && Section) { Settings->InvalidateDecorationChannelProxy(); Settings->Modify(); Settings->TransformMode.SetDefault((uint8)Mode); if (TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin()) { SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } } };
509 Объявляет — auto AddModeEntry = [&](FText Label, FText Tooltip, FText TxnLabel, EMovieSceneRootMotionTransformMode Mode) { MenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetMode, TxnLabel, Mode]{ FScopedTransaction Txn(TxnLabel); SetMode(Mode); }), AlwaysExecute, FIsActionChecked::CreateLambda([IsMode, Mode]{ return IsMode(Mode); }) ), NAME_None, EUserInterfaceActionType::RadioButton); };
521 Вызывает AddModeEntry( LOCTEXT("RootTransformMode_None", "From Animation"), LOCTEXT("RootTransformMode_None_Tip", "Use the root motion transform directly from the animation asset"), LOCTEXT("SetRootTransformNone", "Use Root Transform from Asset"), EMovieSceneRootMotionTransformMode::Asset)
527 Вызывает AddModeEntry( LOCTEXT("RootTransformMode_Offset", "Offset From Animation"), LOCTEXT("RootTransformMode_Offset_Tooltip", "Offset the root motion transform using keyframed values"), LOCTEXT("SetRootTransformOffset", "Offset Root Transform from Asset"), EMovieSceneRootMotionTransformMode::Offset)
533 Вызывает AddModeEntry( LOCTEXT("RootTransformMode_Override", "Manual Override"), LOCTEXT("RootTransformMode_Override_Tooltip", "Completely override the root motion transform using keyframed values"), LOCTEXT("SetRootTransformOverride", "Override Root Transform"), EMovieSceneRootMotionTransformMode::Override)
539 Вызывает AddModeEntry( LOCTEXT("RootTransformMode_AccumulatedOffset", "Accumulated Offset"), LOCTEXT("RootTransformMode_AccumulatedOffset_Tooltip", "Automatically chain from previous KeepState sections. The section starts where the previous section ended."), LOCTEXT("SetRootTransformAccumulatedOffset", "Use Accumulated Offset"), EMovieSceneRootMotionTransformMode::AccumulatedOffset)
546 Вызывает MenuBuilder.AddMenuEntry( bBoneMatchInvalid ? LOCTEXT("RootTransformMode_BoneMatchInvalid", "Bone Match (invalid)") : LOCTEXT("RootTransformMode_BoneMatch", "Bone Match"), LOCTEXT("RootTransformMode_BoneMatch_Tooltip", "Position based on bone alignment. Set automatically by the Match Bone dialog."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{}), FCanExecuteAction::CreateLambda([] { return false; }), FIsActionChecked::CreateLambda([IsMode]{ return IsMode(EMovieSceneRootMotionTransformMode::BoneMatch); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
561 Вызывает MenuBuilder.EndSection()
564 Если (Settings->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::Offset)
566   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RootTransformOffset_Label", "Offset"))
568   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RecenterRootTransform", "Re-center Root Transform"), LOCTEXT("RecenterRootTransform_Tooltip", "Center the root transform for this animation around its current position"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRootMotionSettingsDecorationEditor::RecenterRootTransform, WeakSection.Get(), WeakSettings.Get(), Sequencer) ) )
578   Вызывает MenuBuilder.EndSection()
581 Объявляет — const bool bHasReferenceSections = HasOverlappingReferenceSections(Section);
584 Вызывает MenuBuilder.BeginSection(NAME_None, bBoneMatchInvalid ? LOCTEXT("BoneMatchingInvalid_Label", "Bone Match (invalid)") : LOCTEXT("BoneMatching_Label", "Bone Matching"))
589 Если (Settings->HasBoneMatch())
592   Объявляет — auto GetMatchTimeModeLabel = [](EBoneMatchTimeMode Mode) -> FText { switch (Mode) { case EBoneMatchTimeMode::AtCurrentTime: return LOCTEXT("TimeMode_Current", "Current Time"); case EBoneMatchTimeMode::AtStartOfSelectedSection: return LOCTEXT("TimeMode_StartSel", "Start of This Section"); case EBoneMatchTimeMode::AtEndOfSelectedSection: return LOCTEXT("TimeMode_EndSel", "End of This Section"); case EBoneMatchTimeMode::AtStartOfReferenceSection:return LOCTEXT("TimeMode_StartRef", "Start of Reference"); case EBoneMatchTimeMode::AtEndOfReferenceSection: return LOCTEXT("TimeMode_EndRef", "End of Reference"); case EBoneMatchTimeMode::InBetween: return LOCTEXT("TimeMode_Between", "Midpoint"); default: return LOCTEXT("TimeMode_Unknown", "Unknown"); } };
606   Объявляет — FMovieSceneBoneMatchData CurrentMatch = Settings->GetBoneMatchData();
607   Объявляет — FText RematchLabel = FText::Format(LOCTEXT("RematchBone", "Re-match ({0})"), FText::FromName(CurrentMatch.BoneName));
609   Объявляет — FText RematchTooltip = FText::Format(LOCTEXT("RematchBone_Tooltip", "Re-compute bone match: {0}, time: {1}"), FText::FromName(CurrentMatch.BoneName), GetMatchTimeModeLabel(CurrentMatch.MatchTimeMode));
615   Объявляет — const bool bCanRematch = bHasReferenceSections;
616   Объявляет — FText DisabledTooltip = LOCTEXT("BoneMatch_NoOverlap_Tooltip", "No overlapping root-motion-producing sections available for bone matching");
618   Вызывает MenuBuilder.AddMenuEntry( RematchLabel, bCanRematch ? RematchTooltip : DisabledTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRootMotionSettingsDecorationEditor::RematchBone, WeakSection.Get(), WeakSettings.Get(), Sequencer), FCanExecuteAction::CreateLambda([bCanRematch] { return bCanRematch; }) ) )
630   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditBoneMatch", "Edit Bone Match..."), bCanRematch ? LOCTEXT("EditBoneMatch_Tooltip", "Open dialog to change bone match settings") : DisabledTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog, WeakSection.Get(), WeakSettings.Get(), ObjectBinding, Sequencer), FCanExecuteAction::CreateLambda([bCanRematch] { return bCanRematch; }) ) )
643   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearBoneMatch", "Clear Bone Match"), LOCTEXT("ClearBoneMatch_Tooltip", "Remove the bone match transform offset and revert to previous transform mode"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRootMotionSettingsDecorationEditor::ClearBoneMatch, WeakSection.Get(), WeakSettings.Get(), Sequencer) ) )
653 Иначе
656   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchBone", "Match Bone..."), bHasReferenceSections ? LOCTEXT("MatchBone_Tooltip", "Open bone match dialog to align this section's root transform with a neighboring section") : LOCTEXT("MatchBone_NoRef_Tooltip", "No other sections available for bone matching"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog, WeakSection.Get(), WeakSettings.Get(), ObjectBinding, Sequencer), FCanExecuteAction::CreateLambda([bHasReferenceSections] { return bHasReferenceSections; }) ) )
670 Вызывает MenuBuilder.EndSection()
673 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SkeletonVisualization_Label", "Visualization"))
675 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowSkeleton", "Show Skeleton"), LOCTEXT("ShowSkeleton_Tooltip", "Draw this section's skeleton in the viewport"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakSettings] { if (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get()) { Settings->bShowSkeleton = !Settings->bShowSkeleton; } }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([WeakSettings] { if (const UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get()) { return Settings->bShowSkeleton; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
699 Вызывает MenuBuilder.EndSection()
```

<a id="sym-275394"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 482 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0102
```

Лямбда AST · строки 482–482

```
482 Захват лямбды — []
482 Возвращает true
```

<a id="sym-275395"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 485 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0202(EMovieSceneRootMotionTransformMode Mode)
```

Лямбда AST · строки 485–491

```
484 Захват лямбды — [WeakSettings]
486 Если (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get())
488   Возвращает Settings->GetRootTransformMode() == Mode
490 Возвращает Mode == EMovieSceneRootMotionTransformMode::Asset
```

<a id="sym-275396"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 494 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0302(EMovieSceneRootMotionTransformMode Mode)
```

Лямбда AST · строки 494–507

```
493 Захват лямбды — [WeakSettings, WeakSection, Sequencer]
495 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get();
496 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
497 Если (Settings && Section)
499   Вызывает Settings->InvalidateDecorationChannelProxy()
500   Вызывает Settings->Modify()
501   Вызывает Settings->TransformMode.SetDefault((uint8)Mode)
502   Если (TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin())
504     Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275397"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 510 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402(FText Label, FText Tooltip, FText TxnLabel, EMovieSceneRootMotionTransformMode Mode)
```

Лямбда AST · строки 510–519

```
509 Захват лямбды — [&]
511 Вызывает MenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetMode, TxnLabel, Mode]{ FScopedTransaction Txn(TxnLabel); SetMode(Mode); }), AlwaysExecute, FIsActionChecked::CreateLambda([IsMode, Mode]{ return IsMode(Mode); }) ), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-275398"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402::__anonade5bb5d0502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 514 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402::__anonade5bb5d0502
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — [SetMode, TxnLabel, Mode]
514 Объявляет — FScopedTransaction Txn(TxnLabel);
514 Вызывает SetMode(Mode)
```

<a id="sym-275399"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402::__anonade5bb5d0602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 516 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0402::__anonade5bb5d0602
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [IsMode, Mode]
516 Возвращает IsMode(Mode)
```

<a id="sym-275400"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 553 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0702
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — []
553 Пустое тело функции.
```

<a id="sym-275401"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 554 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0802
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Возвращает false
```

<a id="sym-275402"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 555 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0902
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [IsMode]
555 Возвращает IsMode(EMovieSceneRootMotionTransformMode::BoneMatch)
```

<a id="sym-275403"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 593 · function

```
FText UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0a02(EBoneMatchTimeMode Mode)
```

Лямбда AST · строки 593–604

```
592 Захват лямбды — []
594 Выбор ветви — switch (Mode)
596   Ветка EBoneMatchTimeMode::AtCurrentTime
596     Возвращает LOCTEXT("TimeMode_Current", "Current Time")
597   Ветка EBoneMatchTimeMode::AtStartOfSelectedSection
597     Возвращает LOCTEXT("TimeMode_StartSel", "Start of This Section")
598   Ветка EBoneMatchTimeMode::AtEndOfSelectedSection
598     Возвращает LOCTEXT("TimeMode_EndSel", "End of This Section")
599   Ветка EBoneMatchTimeMode::AtStartOfReferenceSection
599     Возвращает LOCTEXT("TimeMode_StartRef", "Start of Reference")
600   Ветка EBoneMatchTimeMode::AtEndOfReferenceSection
600     Возвращает LOCTEXT("TimeMode_EndRef", "End of Reference")
601   Ветка EBoneMatchTimeMode::InBetween
601     Возвращает LOCTEXT("TimeMode_Between", "Midpoint")
602   Ветка default
602     Возвращает LOCTEXT("TimeMode_Unknown", "Unknown")
```

<a id="sym-275404"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0b02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 625 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0b02
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — [bCanRematch]
625 Возвращает bCanRematch
```

<a id="sym-275405"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0c02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 639 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0c02
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — [bCanRematch]
639 Возвращает bCanRematch
```

<a id="sym-275406"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0d02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 665 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0d02
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [bHasReferenceSections]
665 Возвращает bHasReferenceSections
```

<a id="sym-275407"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0e02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 681 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0e02
```

Лямбда AST · строки 681–686

```
680 Захват лямбды — [WeakSettings]
682 Если (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get())
684   Записывает в Settings->bShowSkeleton значение !Settings->bShowSkeleton
```

<a id="sym-275408"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0f02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 687 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d0f02
```

Лямбда AST · строки 687–687

```
687 Захват лямбды — []
687 Возвращает true
```

<a id="sym-275409"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d1002

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 689 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu::__anonade5bb5d1002
```

Лямбда AST · строки 689–695

```
688 Захват лямбды — [WeakSettings]
690 Если (const UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get())
692   Возвращает Settings->bShowSkeleton
694 Возвращает false
```

<a id="sym-275410"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::RecenterRootTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 702 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::RecenterRootTransform(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 702–740

```
707 Объявляет — using namespace UE::MovieScene;
709 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
710 Если (!SequencerPtr || !Section || !Settings)
712   Завершает вызов без значения
715 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
716 Объявляет — UMovieSceneEntitySystemLinker* Linker = SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker();
717 Если (!MixerTrack || !Linker)
719   Завершает вызов без значения
724 Объявляет — FInstanceHandle InstanceHandle = SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle();
725 Объявляет — FQualifiedFrameTime Time = SequencerPtr->GetLocalTime();
727 Объявляет — AnimMixerBakeEvaluation::FBakeFilter Filter;
728 Вызывает Filter.IncludeOnlySections.Add(FObjectKey(Section))
729 Записывает в Filter.bSkipRootMotionConversion значение false
731 Объявляет — AnimMixerBakeEvaluation::FBakeResult Result = AnimMixerBakeEvaluation::EvaluateAtTime( Linker, InstanceHandle, MixerTrack, Time.Time, Filter);
736 Объявляет — FScopedTransaction Transaction(LOCTEXT("RecenterRootTransform", "Re-center Root Transform"));
737 Вызывает Settings->Modify()
739 Записывает в Settings->RootOriginLocation значение Result.AnimationSpaceRootMotion.GetTranslation()
```

<a id="sym-275411"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 742 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,FGuid ObjectBinding,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 742–771

```
748 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
749 Если (!Section || !SequencerPtr || !Settings)
751   Завершает вызов без значения
754 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
755 Если (!MixerTrack)
757   Завершает вызов без значения
760 Объявляет — TSharedRef<SBoneMatchDialog> Dialog = SNew(SBoneMatchDialog) .Sequencer(SequencerPtr.Get()) .TargetSection(Section) .MixerTrack(MixerTrack) .Decoration(Settings) .ObjectBinding(ObjectBinding) .OnAccepted(FOnBoneMatchAccepted::CreateStatic( &FRootMotionSettingsDecorationEditor::OnBoneMatchAccepted, Section, Settings, InSequencer));
770 Вызывает Dialog->OpenDialog(true)
```

<a id="sym-275412"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OnBoneMatchAccepted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 773 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OnBoneMatchAccepted(const FMovieSceneBoneMatchData & MatchSettings,UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 773–831

```
779 Объявляет — using namespace UE::MovieScene;
781 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
782 Если (!Section || !SequencerPtr || !Settings)
784   Завершает вызов без значения
787 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Section->GetTypedOuter<UMovieSceneTrack>());
788 Если (!MixerTrack)
790   Завершает вызов без значения
793 Объявляет — AnimMixerBoneMatching::FBoneMatchingContext Context;
794 Записывает в Context.Linker значение SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker()
795 Записывает в Context.InstanceHandle значение SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle()
796 Записывает в Context.MixerTrack значение MixerTrack
797 Записывает в Context.CurrentTime значение SequencerPtr->GetLocalTime().Time
799 Объявляет — const EMovieSceneRootMotionTransformMode PreviousMode = Settings->GetRootTransformMode();
801 Объявляет — FScopedTransaction Transaction(LOCTEXT("BoneMatch", "Bone Match"));
804 Вызывает Settings->InvalidateDecorationChannelProxy()
805 Вызывает Settings->Modify()
807 Объявляет — FMovieSceneBoneMatchData Result = AnimMixerBoneMatching::ComputeBoneMatch( Section, MatchSettings, Context);
811 Вызывает Settings->BoneMatchChannel.Reset()
812 Если (Result.bIsValid)
814   Вызывает Settings->BoneMatchChannel.GetData().AddKey(Result.MatchTime, Result)
815   Вызывает Settings->TransformMode.SetDefault((uint8)EMovieSceneRootMotionTransformMode::BoneMatch)
818   Объявляет — TSet<UMovieSceneSection*> Visited;
819   Вызывает Visited.Add(Section)
820   Вызывает AnimMixerBoneMatching::PropagateRematch(Section, Context, Visited)
822 Вызывает Section->InvalidateChannelProxy()
826 Объявляет — const bool bModeChanged = Result.bIsValid && PreviousMode != EMovieSceneRootMotionTransformMode::BoneMatch;
828 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(bModeChanged ? EMovieSceneDataChangeType::MovieSceneStructureItemsChanged : EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-275413"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::RematchBone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 833 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::RematchBone(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 833–844

```
838 Если (!Section || !Settings || !Settings->HasBoneMatch())
840   Завершает вызов без значения
843 Вызывает OnBoneMatchAccepted(Settings->GetBoneMatchData(), Section, Settings, InSequencer)
```

<a id="sym-275414"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::ClearBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 846 · function

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::ClearBoneMatch(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 846–869

```
851 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
852 Если (!SequencerPtr || !Section || !Settings)
854   Завершает вызов без значения
857 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearBoneMatch", "Clear Bone Match"));
858 Вызывает Settings->Modify()
859 Вызывает Settings->BoneMatchChannel.Reset()
862 Если (Settings->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::BoneMatch)
864   Вызывает Settings->TransformMode.SetDefault((uint8)EMovieSceneRootMotionTransformMode::Asset)
866 Вызывает Section->InvalidateChannelProxy()
868 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-275415"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 871 · function

```
TSharedPtr<SWidget> UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget(UObject & Decoration,UMovieSceneSection & Section,FMovieSceneChannelHandle ChannelHandle,TWeakPtr<ISequencer> Sequencer,const FGuid & ObjectBindingID,TSharedPtr<FViewModel> ChannelGroupModel)
```

AST · строки 871–921

```
879 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = Cast<UMovieSceneRootMotionSettingsDecoration>(&Decoration);
880 Если (!Settings)
882   Возвращает nullptr
886 Объявляет — FMovieSceneChannel* RawChannel = ChannelHandle.Get();
887 Если (RawChannel != static_cast<FMovieSceneChannel*>(&Settings->BoneMatchChannel))
889   Возвращает nullptr
892 Объявляет — TWeakObjectPtr<UMovieSceneSection> WeakSection = &Section;
893 Объявляет — TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakSettings = Settings;
894 Объявляет — TWeakPtr<ISequencer> InSequencer = Sequencer;
895 Объявляет — FGuid ObjectBinding = ObjectBindingID;
897 Объявляет — auto CanMatchBone = [WeakSection]() -> bool { UMovieSceneSection* Section = WeakSection.Get(); return Section && HasOverlappingReferenceSections(Section); };
903 Объявляет — FText Tooltip = Settings->HasBoneMatch() ? LOCTEXT("EditBoneMatch_KeyFrame_Tooltip", "Edit bone match settings") : LOCTEXT("MatchBone_KeyFrame_Tooltip", "Open bone match dialog");
907 Возвращает SNew(SKeyNavigationButtons, ChannelGroupModel) .Buttons(EKeyNavigationButtons::AddKey) .AddKeyToolTip(Tooltip) .IsEnabled_Lambda(CanMatchBone) .OnAddKey(SKeyNavigationButtons::FOnAddKey::CreateLambda( [this, WeakSection, WeakSettings, ObjectBinding, InSequencer](FFrameTime, TSharedPtr<FViewModel>) { UMovieSceneSection* Section = WeakSection.Get(); UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get(); if (Section && Settings) { OpenBoneMatchDialog(Section, Settings, ObjectBinding, InSequencer); } }))
```

<a id="sym-275416"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget::__anonade5bb5d1102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 898 · function

```
bool UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget::__anonade5bb5d1102()
```

Лямбда AST · строки 898–901

```
897 Захват лямбды — [WeakSection]
899 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
900 Возвращает Section && HasOverlappingReferenceSections(Section)
```

<a id="sym-275417"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget::__anonade5bb5d1202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 913 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget::__anonade5bb5d1202(FFrameTime, TSharedPtr<FViewModel>)
```

Лямбда AST · строки 913–920

```
912 Захват лямбды — [this, WeakSection, WeakSettings, ObjectBinding, InSequencer]
914 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
915 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get();
916 Если (Section && Settings)
918   Вызывает OpenBoneMatchDialog(Section, Settings, ObjectBinding, InSequencer)
```

<a id="sym-275418"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 923 · function

```
TSharedPtr<SWidget> UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor(UObject & Decoration,UMovieSceneSection & Section,FMovieSceneChannelHandle ChannelHandle,TWeakPtr<ISequencer> Sequencer,const FGuid & ObjectBindingID)
```

AST · строки 923–995

```
930 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = Cast<UMovieSceneRootMotionSettingsDecoration>(&Decoration);
931 Если (!Settings)
933   Возвращает nullptr
937 Объявляет — FMovieSceneChannel* RawChannel = ChannelHandle.Get();
938 Если (RawChannel != static_cast<FMovieSceneChannel*>(&Settings->TransformMode))
940   Возвращает nullptr
943 Объявляет — UEnum* Enum = Settings->TransformMode.GetEnum();
944 Если (!Enum)
946   Возвращает nullptr
949 Объявляет — TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakSettings = Settings;
950 Объявляет — TWeakObjectPtr<UMovieSceneSection> WeakSection = &Section;
951 Объявляет — TWeakPtr<ISequencer> InSequencer = Sequencer;
953 Возвращает MovieSceneToolHelpers::MakeEnumComboBox( Enum, TAttribute<int32>::CreateLambda([WeakSettings]() -> int32 { if (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get()) { return (int32)Settings->TransformMode.GetDefault().Get(0); } return 0; }), SEnumComboBox::FOnEnumSelectionChanged::CreateLambda( [WeakSettings, WeakSection, InSequencer, ObjectBindingID](int32 Selection, ESelectInfo::Type) { UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get(); UMovieSceneSection* Section = WeakSection.Get(); if (!Settings || !Section) { return; } // Bone Match requires an actual match key on the channel to be valid. // If the user picks it without one, open the dialog instead of setting the mode; // the dialog's accept handler switches the mode on success. if (Selection == (int32)EMovieSceneRootMotionTransformMode::BoneMatch && !Settings->HasBoneMatch()) { FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog( Section, Settings, ObjectBindingID, InSequencer); return; } FScopedTransaction Transaction(LOCTEXT("SetTransformMode", "Set Transform Mode")); // Invalidate channel proxy before Modify() so listeners see the dirty flag. Settings->InvalidateDecorationChannelProxy(); Settings->Modify(); Settings->TransformMode.SetDefault((uint8)Selection); if (TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin()) { SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } }) )
```

<a id="sym-275419"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor::__anonade5bb5d1302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 956 · function

```
int32 UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor::__anonade5bb5d1302()
```

Лямбда AST · строки 956–962

```
955 Захват лямбды — [WeakSettings]
957 Если (UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get())
959   Возвращает (int32)Settings->TransformMode.GetDefault().Get(0)
961 Возвращает 0
```

<a id="sym-275420"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor::__anonade5bb5d1402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.cpp, строка 965 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor::__anonade5bb5d1402(int32 Selection, ESelectInfo::Type)
```

Лямбда AST · строки 965–993

```
964 Захват лямбды — [WeakSettings, WeakSection, InSequencer, ObjectBindingID]
966 Объявляет — UMovieSceneRootMotionSettingsDecoration* Settings = WeakSettings.Get();
967 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
968 Если (!Settings || !Section)
970   Завершает вызов без значения
976 Если (Selection == (int32)EMovieSceneRootMotionTransformMode::BoneMatch && !Settings->HasBoneMatch())
979   Вызывает FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog( Section, Settings, ObjectBindingID, InSequencer)
981   Завершает вызов без значения
984 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTransformMode", "Set Transform Mode"));
986 Вызывает Settings->InvalidateDecorationChannelProxy()
987 Вызывает Settings->Modify()
988 Вызывает Settings->TransformMode.SetDefault((uint8)Selection)
989 Если (TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin())
991   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-275421"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::FRootMotionSettingsDecorationEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 23 · function

```
UE::Sequencer::FRootMotionSettingsDecorationEditor::FRootMotionSettingsDecorationEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 23–25

```
24 Инициализирует — : WeakSequencer(InSequencer)
25 Пустое тело функции.
```

<a id="sym-275422"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 29 · prototype

```
UClass * UE::Sequencer::FRootMotionSettingsDecorationEditor::GetDecorationClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275382)

<a id="sym-275423"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 30 · prototype

```
const FSlateBrush * UE::Sequencer::FRootMotionSettingsDecorationEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275383)

<a id="sym-275424"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::GetMenuIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 31 · prototype

```
FSlateIcon UE::Sequencer::FRootMotionSettingsDecorationEditor::GetMenuIcon() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275384)

<a id="sym-275425"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OnSectionInterfaceCreated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 33 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OnSectionInterfaceCreated(UMovieSceneSection & Section,UObject & Decoration,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275385)

<a id="sym-275426"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::Tick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 38 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0276.md#sym-275391)

<a id="sym-275427"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 40 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneSection & Section,UObject & Decoration,const FGuid & ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275392)

<a id="sym-275428"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 46 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyEditor(UObject & Decoration,UMovieSceneSection & Section,FMovieSceneChannelHandle ChannelHandle,TWeakPtr<ISequencer> Sequencer,const FGuid & ObjectBindingID)
```

[Разбор связанной реализации](symbols-0276.md#sym-275418)

<a id="sym-275429"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 53 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FRootMotionSettingsDecorationEditor::CreateKeyFrameWidget(UObject & Decoration,UMovieSceneSection & Section,FMovieSceneChannelHandle ChannelHandle,TWeakPtr<ISequencer> Sequencer,const FGuid & ObjectBindingID,TSharedPtr<UE::Sequencer::FViewModel> ChannelGroupModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-275430"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 62 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::PopulateRootTransformMenu(FMenuBuilder & MenuBuilder,TWeakObjectPtr<UMovieSceneSection> Section,TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> Settings,FGuid ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275393)

<a id="sym-275431"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::RecenterRootTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 69 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::RecenterRootTransform(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275410)

<a id="sym-275432"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 74 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OpenBoneMatchDialog(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,FGuid ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275411)

<a id="sym-275433"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::OnBoneMatchAccepted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 80 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::OnBoneMatchAccepted(const FMovieSceneBoneMatchData & MatchSettings,UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275412)

<a id="sym-275434"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::RematchBone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 86 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::RematchBone(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275413)

<a id="sym-275435"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::ClearBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 91 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::ClearBoneMatch(UMovieSceneSection * Section,UMovieSceneRootMotionSettingsDecoration * Settings,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275414)

<a id="sym-275436"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 96 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyMoved(FMovieSceneChannel * Channel,const TArray<FKeyMoveEventItem> & Items)
```

[Разбор связанной реализации](symbols-0276.md#sym-275388)

<a id="sym-275437"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyDeleted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 97 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleBoneMatchKeyDeleted(FMovieSceneChannel * Channel,const TArray<FKeyAddOrDeleteEventItem> & Items)
```

[Разбор связанной реализации](symbols-0276.md#sym-275389)

<a id="sym-275438"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 98 · prototype

```
void UE::Sequencer::FRootMotionSettingsDecorationEditor::HandleDecorationSignatureChanged(TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration> WeakDecoration)
```

[Разбор связанной реализации](symbols-0276.md#sym-275390)

<a id="sym-275439"></a>

## UE::Sequencer::FRootMotionSettingsDecorationEditor::FindTrackedInfoForChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionSettingsDecorationEditor.h, строка 109 · prototype

```
FTrackedSectionInfo * UE::Sequencer::FRootMotionSettingsDecorationEditor::FindTrackedInfoForChannel(FMovieSceneChannel * Channel,UMovieSceneRootMotionSettingsDecoration * & OutDecoration)
```

[Разбор связанной реализации](symbols-0276.md#sym-275386)

<a id="sym-275440"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::FRootMotionTargetSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 19 · function

```
UE::Sequencer::FRootMotionTargetSectionInterface::FRootMotionTargetSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack &,FGuid)
```

AST · строки 19–25

```
23 Инициализирует — : SectionPtr(&InSection)
24 Пустое тело функции.
```

<a id="sym-275441"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 27 · function

```
UMovieSceneSection * UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionObject()
```

Возвращает результат SectionPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает SectionPtr.Get()
```

<a id="sym-275442"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 32 · function

```
FText UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionTitle() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FText::GetEmpty()
```

<a id="sym-275443"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 37 · function

```
int32 UE::Sequencer::FRootMotionTargetSectionInterface::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 37–46

```
40 Если (const UMovieSceneRootMotionSection* RootMotionSection = Cast<UMovieSceneRootMotionSection>(SectionPtr.Get()))
42   Объявляет — FLinearColor Tint = FLinearColor(RootMotionSection->GetMixerItemTint());
43   Возвращает Painter.PaintSectionBackground(Tint)
45 Возвращает Painter.PaintSectionBackground()
```

<a id="sym-275444"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 52 · function

```
UClass * UE::Sequencer::FRootMotionTargetDecorationEditor::GetDecorationClass() const
```

Возвращает результат UMovieSceneRootMotionTargetDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UMovieSceneRootMotionTargetDecoration::StaticClass()
```

<a id="sym-275445"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 57 · function

```
const FSlateBrush * UE::Sequencer::FRootMotionTargetDecorationEditor::GetIconBrush() const
```

AST · строки 57–60

```
59 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.RootMotionTarget")
```

<a id="sym-275446"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetMenuIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 62 · function

```
FSlateIcon UE::Sequencer::FRootMotionTargetDecorationEditor::GetMenuIcon() const
```

AST · строки 62–65

```
64 Возвращает FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.RootMotionTarget")
```

<a id="sym-275447"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.cpp, строка 67 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::FRootMotionTargetDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

AST · строки 67–73

```
72 Возвращает MakeShared<FRootMotionTargetSectionInterface>(Section, OwningTrack, ObjectBinding)
```

<a id="sym-275448"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::FRootMotionTargetSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 25 · prototype

```
UE::Sequencer::FRootMotionTargetSectionInterface::FRootMotionTargetSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack & InTrack,FGuid InObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275440)

<a id="sym-275449"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 28 · prototype

```
UMovieSceneSection * UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionObject()
```

[Разбор связанной реализации](symbols-0276.md#sym-275441)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-275450"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 29 · prototype

```
FText UE::Sequencer::FRootMotionTargetSectionInterface::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275442)

<a id="sym-275451"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 30 · prototype

```
int32 UE::Sequencer::FRootMotionTargetSectionInterface::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275443)

<a id="sym-275452"></a>

## UE::Sequencer::FRootMotionTargetSectionInterface::IsReadOnly

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 31 · function

```
bool UE::Sequencer::FRootMotionTargetSectionInterface::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-275453"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 44 · prototype

```
UClass * UE::Sequencer::FRootMotionTargetDecorationEditor::GetDecorationClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275444)

<a id="sym-275454"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 45 · prototype

```
const FSlateBrush * UE::Sequencer::FRootMotionTargetDecorationEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275445)

<a id="sym-275455"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::GetMenuIcon

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 46 · prototype

```
FSlateIcon UE::Sequencer::FRootMotionTargetDecorationEditor::GetMenuIcon() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275446)

<a id="sym-275456"></a>

## UE::Sequencer::FRootMotionTargetDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/RootMotionTargetDecorationEditor.h, строка 47 · prototype

```
TSharedPtr<ISequencerSection> UE::Sequencer::FRootMotionTargetDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275447)

<a id="sym-275457"></a>

## FindBoundSkeletalMeshComponent

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 27 · function

```
USkeletalMeshComponent * FindBoundSkeletalMeshComponent(ISequencer * Sequencer,const FGuid & ObjectBinding)
```

AST · строки 27–59

```
29 Если (!Sequencer || !ObjectBinding.IsValid())
31   Возвращает nullptr
34 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectBinding, Sequencer->GetFocusedTemplateID());
35 Перебор — for (const TWeakObjectPtr<>& WeakObj : BoundObjects)
37   Объявляет — UObject* Obj = WeakObj.Get();
38   Если (!Obj)
40     Переходит к следующей итерации — continue;
43   Объявляет — USkeletalMeshComponent* SkelComp = nullptr;
44   Если (AActor* Actor = Cast<AActor>(Obj))
46     Записывает в SkelComp значение Actor->FindComponentByClass<USkeletalMeshComponent>()
48   Иначе
50     Записывает в SkelComp значение Cast<USkeletalMeshComponent>(Obj)
53   Если (SkelComp && SkelComp->GetSkeletalMeshAsset())
55     Возвращает SkelComp
58 Возвращает nullptr
```

<a id="sym-275458"></a>

## GetSectionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 61 · function

```
FString GetSectionDisplayName(const UMovieSceneSection * Section,ISequencer * Sequencer)
```

AST · строки 61–86

```
63 Объявляет — using namespace UE::Sequencer;
65 Если (Sequencer)
67   Если (TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
69     Если (FSectionModelStorageExtension* Storage = ViewModel->GetRootModel()->CastDynamic<FSectionModelStorageExtension>())
71       Если (TSharedPtr<FSectionModel> Model = Storage->FindModelForSection(Section))
73         Если (TSharedPtr<ISequencerSection> SectionInterface = Model->GetSectionInterface())
75           Объявляет — FText Title = SectionInterface->GetSectionTitle();
76           Если (!Title.IsEmpty())
78             Возвращает Title.ToString()
85 Возвращает Section->GetName()
```

<a id="sym-275459"></a>

## SBoneMatchDialog::Construct

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 88 · function

```
void SBoneMatchDialog::Construct(const FArguments & InArgs)
```

AST · строки 88–348

```
90 Записывает в Sequencer значение InArgs._Sequencer
91 Записывает в TargetSection значение InArgs._TargetSection
92 Записывает в MixerTrack значение InArgs._MixerTrack
93 Записывает в Decoration значение InArgs._Decoration
94 Записывает в ObjectBinding значение InArgs._ObjectBinding
95 Записывает в OnAccepted значение InArgs._OnAccepted
97 Вызывает check(Sequencer && TargetSection && MixerTrack && Decoration)
100 Объявляет — const FMovieSceneBoneMatchData Existing = Decoration->GetBoneMatchData();
101 Записывает в BoneName значение Existing.BoneName
102 Если (BoneName.IsNone())
105   Если (USkeletalMeshComponent* SkelComp = FindBoundSkeletalMeshComponent(Sequencer, ObjectBinding))
107     Объявляет — const FReferenceSkeleton& RefSkel = SkelComp->GetSkeletalMeshAsset()->GetRefSkeleton();
108     Если (RefSkel.GetNum() > 0)
110       Записывает в BoneName значение RefSkel.GetBoneName(0)
114 Записывает в ReferenceSection значение Existing.ReferenceSection
115 Записывает в MatchTimeMode значение (uint8)Existing.MatchTimeMode
116 Записывает в bMatchLocationX значение Existing.bMatchLocationX
117 Записывает в bMatchLocationY значение Existing.bMatchLocationY
118 Записывает в bMatchLocationZ значение Existing.bMatchLocationZ
119 Записывает в bMatchRotationX значение Existing.bMatchRotationX
120 Записывает в bMatchRotationY значение Existing.bMatchRotationY
121 Записывает в bMatchRotationZ значение Existing.bMatchRotationZ
123 Вызывает BuildReferenceSectionList()
124 Вызывает RebuildMatchTimeModeOptions()
126 Объявляет — auto MakeCheckbox = [](const FText& Label, bool& BoolRef) -> TSharedRef<SHorizontalBox> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([&BoolRef]() { return BoolRef ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&BoolRef](ECheckBoxState State) { BoolRef = (State == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 12.f, 0.f) [ SNew(STextBlock).Text(Label) ]; };
146 Объявляет — FString TargetSectionName = GetSectionDisplayName(TargetSection, Sequencer);
148 Операция — ChildSlot [ SNew(SBorder) .Padding(16.f) [ SNew(SVerticalBox) // Header showing which section we're matching + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 12.f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ThisSectionHeader", "This Section: {0}"), FText::FromString(TargetSectionName))) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] // Bone picker + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock).Text(LOCTEXT("BoneLabel", "Bone")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SBoneSelectionWidget) .OnGetSelectedBone_Lambda([this](bool& bMultipleValues) -> FName { bMultipleValues = false; return BoneName; }) .OnBoneSelectionChanged(FOnBoneSelectionChanged::CreateSP(this, &SBoneMatchDialog::OnBoneSelectionChanged)) .OnGetReferenceSkeleton_Lambda([this]() -> const FReferenceSkeleton& { static FReferenceSkeleton EmptySkeleton; if (USkeletalMeshComponent* SkelComp = FindBoundSkeletalMeshComponent(Sequencer, ObjectBinding)) { return SkelComp->GetSkeletalMeshAsset()->GetRefSkeleton(); } return EmptySkeleton; }) ] ] // Reference section + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock).Text(LOCTEXT("ReferenceSectionLabel", "Reference Section")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&ReferenceSectionNames) .InitiallySelectedItem(ReferenceSectionNames.IsValidIndex(SelectedReferenceSectionIndex) ? ReferenceSectionNames[SelectedReferenceSectionIndex] : TSharedPtr<FString>()) .OnSelectionChanged(this, &SBoneMatchDialog::OnReferenceSectionChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(FText::FromString(*Item)); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { if (SelectedReferenceSectionIndex >= 0 && SelectedReferenceSectionIndex < ReferenceSectionNames.Num()) { return FText::FromString(*ReferenceSectionNames[SelectedReferenceSectionIndex]); } return LOCTEXT("NoRefSection", "(None)"); }) ] ] ] // Match time mode + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock).Text(LOCTEXT("MatchTimeLabel", "Match Time")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&MatchTimeModeNames) .InitiallySelectedItem(MatchTimeModeNames.IsValidIndex(SelectedMatchTimeModeIndex) ? MatchTimeModeNames[SelectedMatchTimeModeIndex] : TSharedPtr<FString>()) .OnSelectionChanged(this, &SBoneMatchDialog::OnMatchTimeModeChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(FText::FromString(*Item)); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { if (SelectedMatchTimeModeIndex >= 0 && SelectedMatchTimeModeIndex < MatchTimeModeNames.Num()) { return FText::FromString(*MatchTimeModeNames[SelectedMatchTimeModeIndex]); } return LOCTEXT("NoMatchTime", "Start of Section"); }) ] ] ] // Location matching + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock).Text(LOCTEXT("LocationLabel", "Match Location")) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("X", "X"), bMatchLocationX) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("Y", "Y"), bMatchLocationY) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("Z", "Z"), bMatchLocationZ) ] ] // Rotation matching + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock).Text(LOCTEXT("RotationLabel", "Match Rotation")) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("Roll", "Roll"), bMatchRotationX) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("Pitch", "Pitch"), bMatchRotationY) ] + SHorizontalBox::Slot().AutoWidth() [ MakeCheckbox(LOCTEXT("Yaw", "Yaw"), bMatchRotationZ) ] ] // OK / Cancel + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SBoneMatchDialog::OnOKClicked) .IsEnabled_Lambda([this]() { return !BoneName.IsNone(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([this]() { CloseDialog(); return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-275460"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 127 · function

```
TSharedRef<SHorizontalBox> SBoneMatchDialog::Construct::__anon44ec0c570102(const FText& Label, bool& BoolRef)
```

Лямбда AST · строки 127–144

```
126 Захват лямбды — []
128 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([&BoolRef]() { return BoolRef ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&BoolRef](ECheckBoxState State) { BoolRef = (State == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 12.f, 0.f) [ SNew(STextBlock).Text(Label) ]
```

<a id="sym-275461"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570102::__anon44ec0c570202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 134 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570102::__anon44ec0c570202()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [&BoolRef]
134 Возвращает BoolRef ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-275462"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570102::__anon44ec0c570302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 135 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570102::__anon44ec0c570302(ECheckBoxState State)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [&BoolRef]
135 Записывает в BoolRef значение (State == ECheckBoxState::Checked)
```

<a id="sym-275463"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 183 · function

```
FName SBoneMatchDialog::Construct::__anon44ec0c570402(bool& bMultipleValues)
```

Лямбда AST · строки 183–186

```
182 Захват лямбды — [this]
184 Записывает в bMultipleValues значение false
185 Возвращает BoneName
```

<a id="sym-275464"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 189 · function

```
const FReferenceSkeleton & SBoneMatchDialog::Construct::__anon44ec0c570502()
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — [this]
190 Объявляет — static FReferenceSkeleton EmptySkeleton;
191 Если (USkeletalMeshComponent* SkelComp = FindBoundSkeletalMeshComponent(Sequencer, ObjectBinding))
193   Возвращает SkelComp->GetSkeletalMeshAsset()->GetRefSkeleton()
195 Возвращает EmptySkeleton
```

<a id="sym-275465"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 221 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570602(TSharedPtr<FString> Item)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает SNew(STextBlock).Text(FText::FromString(*Item))
```

<a id="sym-275466"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 228 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570702()
```

Лямбда AST · строки 228–234

```
227 Захват лямбды — [this]
229 Если (SelectedReferenceSectionIndex >= 0 && SelectedReferenceSectionIndex < ReferenceSectionNames.Num())
231   Возвращает FText::FromString(*ReferenceSectionNames[SelectedReferenceSectionIndex])
233 Возвращает LOCTEXT("NoRefSection", "(None)")
```

<a id="sym-275467"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 260 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570802(TSharedPtr<FString> Item)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Возвращает SNew(STextBlock).Text(FText::FromString(*Item))
```

<a id="sym-275468"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 267 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570902()
```

Лямбда AST · строки 267–273

```
266 Захват лямбды — [this]
268 Если (SelectedMatchTimeModeIndex >= 0 && SelectedMatchTimeModeIndex < MatchTimeModeNames.Num())
270   Возвращает FText::FromString(*MatchTimeModeNames[SelectedMatchTimeModeIndex])
272 Возвращает LOCTEXT("NoMatchTime", "Start of Section")
```

<a id="sym-275469"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 330 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570a02()
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [this]
330 Возвращает !BoneName.IsNone()
```

<a id="sym-275470"></a>

## SBoneMatchDialog::Construct::__anon44ec0c570b02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 340 · function

```
SBoneMatchDialog::Construct::__anon44ec0c570b02()
```

Лямбда AST · строки 340–343

```
339 Захват лямбды — [this]
341 Вызывает CloseDialog()
342 Возвращает FReply::Handled()
```

<a id="sym-275471"></a>

## SBoneMatchDialog::BuildReferenceSectionList

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 350 · function

```
void SBoneMatchDialog::BuildReferenceSectionList()
```

AST · строки 350–412

```
352 Вызывает ReferenceSections.Reset()
353 Вызывает ReferenceSectionNames.Reset()
354 Записывает в SelectedReferenceSectionIndex значение INDEX_NONE
356 Если (!TargetSection || !MixerTrack)
358   Завершает вызов без значения
361 Перебор — for (UMovieSceneSection* Section : MixerTrack->GetAllSections())
363   Если (!Section || Section == TargetSection)
365     Переходит к следующей итерации — continue;
368   Если (Section->IsA<UMovieSceneAnimTransitionSectionBase>())
370     Переходит к следующей итерации — continue;
374   Если (TRange<FFrameNumber>::Intersection(TargetSection->GetRange(), Section->GetRange()).IsEmpty())
376     Переходит к следующей итерации — continue;
381   Если (WouldCreateBoneMatchCycle(Section, TargetSection))
383     Переходит к следующей итерации — continue;
386   Вызывает ReferenceSections.Add(Section)
388   Объявляет — FString Name = GetSectionDisplayName(Section, Sequencer);
389   Если (Section->HasStartFrame() && Section->HasEndFrame() && Sequencer)
391     Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
392     Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
393     Объявляет — FFrameNumber StartDisplay = FFrameRate::TransformTime(FFrameTime(Section->GetInclusiveStartFrame()), TickResolution, DisplayRate).FloorToFrame();
394     Объявляет — FFrameNumber EndDisplay = FFrameRate::TransformTime(FFrameTime(Section->GetExclusiveEndFrame()), TickResolution, DisplayRate).FloorToFrame();
395     Обновляет Name операцией += с FString::Printf(TEXT(" [%d-%d]"), StartDisplay.Value, EndDisplay.Value)
397   Вызывает ReferenceSectionNames.Add(MakeShared<FString>(Name))
400   Если (ReferenceSection.IsValid() && ReferenceSection.Get() == Section)
402     Записывает в SelectedReferenceSectionIndex значение ReferenceSections.Num() - 1
407 Если (SelectedReferenceSectionIndex == INDEX_NONE && ReferenceSections.Num() > 0)
409   Записывает в SelectedReferenceSectionIndex значение 0
410   Записывает в ReferenceSection значение ReferenceSections[0]
```

<a id="sym-275472"></a>

## SBoneMatchDialog::RebuildMatchTimeModeOptions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 414 · function

```
void SBoneMatchDialog::RebuildMatchTimeModeOptions()
```

AST · строки 414–498

```
416 Вызывает FilteredMatchTimeModes.Reset()
417 Вызывает MatchTimeModeNames.Reset()
418 Записывает в SelectedMatchTimeModeIndex значение 0
420 Объявляет — UMovieSceneSection* RefSection = nullptr;
421 Объявляет — FString RefName = TEXT("Reference");
422 Если (SelectedReferenceSectionIndex >= 0 && SelectedReferenceSectionIndex < ReferenceSections.Num())
424   Записывает в RefSection значение ReferenceSections[SelectedReferenceSectionIndex].Get()
425   Если (RefSection)
427     Записывает в RefName значение GetSectionDisplayName(RefSection, Sequencer)
433 Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::All();
434 Если (TargetSection && RefSection)
436   Объявляет — TRange<FFrameNumber> TargetRange = TargetSection->GetRange();
437   Объявляет — TRange<FFrameNumber> RefRange = RefSection->GetRange();
438   Записывает в Overlap значение TRange<FFrameNumber>::Intersection(TargetRange, RefRange)
441 Объявляет — auto AddMode = [&](EBoneMatchTimeMode Mode, const FString& Label) { FilteredMatchTimeModes.Add(Mode); MatchTimeModeNames.Add(MakeShared<FString>(Label)); if ((uint8)Mode == MatchTimeMode) { SelectedMatchTimeModeIndex = FilteredMatchTimeModes.Num() - 1; } };
454 Объявляет — TRange<FFrameNumber> TargetRange = TargetSection ? TargetSection->GetRange() : TRange<FFrameNumber>::Empty();
455 Объявляет — TRange<FFrameNumber> RefRange = RefSection ? RefSection->GetRange() : TRange<FFrameNumber>::Empty();
457 Если (Sequencer)
459   Объявляет — FFrameNumber CurrentFrame = Sequencer->GetLocalTime().Time.FloorToFrame();
460   Если (TargetRange.Contains(CurrentFrame) && RefRange.Contains(CurrentFrame))
462     Вызывает AddMode(EBoneMatchTimeMode::AtCurrentTime, TEXT("At Current Time"))
466 Если (TargetSection && TargetSection->HasStartFrame() && RefRange.Contains(TargetSection->GetInclusiveStartFrame()))
468   Вызывает AddMode(EBoneMatchTimeMode::AtStartOfSelectedSection, TEXT("At Start of This Section"))
470 Если (TargetSection && TargetSection->HasEndFrame() && RefRange.Contains(TargetSection->GetExclusiveEndFrame() - 1))
472   Вызывает AddMode(EBoneMatchTimeMode::AtEndOfSelectedSection, TEXT("At End of This Section"))
475 Если (RefSection && RefSection->HasStartFrame() && TargetRange.Contains(RefSection->GetInclusiveStartFrame()))
477   Вызывает AddMode(EBoneMatchTimeMode::AtStartOfReferenceSection, FString::Printf(TEXT("At Start of %s"), *RefName))
480 Если (RefSection && RefSection->HasEndFrame() && TargetRange.Contains(RefSection->GetExclusiveEndFrame() - 1))
482   Вызывает AddMode(EBoneMatchTimeMode::AtEndOfReferenceSection, FString::Printf(TEXT("At End of %s"), *RefName))
486 Если (!Overlap.IsEmpty())
488   Вызывает AddMode(EBoneMatchTimeMode::InBetween, TEXT("In Between (Midpoint)"))
494 Если (SelectedMatchTimeModeIndex >= 0 && SelectedMatchTimeModeIndex < FilteredMatchTimeModes.Num())
496   Записывает в MatchTimeMode значение (uint8)FilteredMatchTimeModes[SelectedMatchTimeModeIndex]
```

<a id="sym-275473"></a>

## SBoneMatchDialog::RebuildMatchTimeModeOptions::__anon44ec0c570c02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 442 · function

```
SBoneMatchDialog::RebuildMatchTimeModeOptions::__anon44ec0c570c02(EBoneMatchTimeMode Mode, const FString& Label)
```

Лямбда AST · строки 442–450

```
441 Захват лямбды — [&]
443 Вызывает FilteredMatchTimeModes.Add(Mode)
444 Вызывает MatchTimeModeNames.Add(MakeShared<FString>(Label))
446 Если ((uint8)Mode == MatchTimeMode)
448   Записывает в SelectedMatchTimeModeIndex значение FilteredMatchTimeModes.Num() - 1
```

<a id="sym-275474"></a>

## SBoneMatchDialog::OnBoneSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 500 · function

```
void SBoneMatchDialog::OnBoneSelectionChanged(FName NewBoneName)
```

Выполняет присваивание BoneName из NewBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 500–503

```
502 Записывает в BoneName значение NewBoneName
```

<a id="sym-275475"></a>

## SBoneMatchDialog::OnReferenceSectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 505 · function

```
void SBoneMatchDialog::OnReferenceSectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 505–514

```
507 Объявляет — int32 Index = ReferenceSectionNames.IndexOfByKey(NewValue);
508 Если (Index != INDEX_NONE)
510   Записывает в SelectedReferenceSectionIndex значение Index
511   Записывает в ReferenceSection значение ReferenceSections[Index]
512   Вызывает RebuildMatchTimeModeOptions()
```

<a id="sym-275476"></a>

## SBoneMatchDialog::OnMatchTimeModeChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 516 · function

```
void SBoneMatchDialog::OnMatchTimeModeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 516–524

```
518 Объявляет — int32 Index = MatchTimeModeNames.IndexOfByKey(NewValue);
519 Если (Index != INDEX_NONE && Index < FilteredMatchTimeModes.Num())
521   Записывает в SelectedMatchTimeModeIndex значение Index
522   Записывает в MatchTimeMode значение (uint8)FilteredMatchTimeModes[Index]
```

<a id="sym-275477"></a>

## SBoneMatchDialog::OnOKClicked

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 526 · function

```
FReply SBoneMatchDialog::OnOKClicked()
```

AST · строки 526–542

```
528 Объявляет — FMovieSceneBoneMatchData MatchData;
529 Записывает в MatchData.BoneName значение BoneName
530 Записывает в MatchData.ReferenceSection значение ReferenceSection
531 Записывает в MatchData.MatchTimeMode значение (EBoneMatchTimeMode)MatchTimeMode
532 Записывает в MatchData.bMatchLocationX значение bMatchLocationX
533 Записывает в MatchData.bMatchLocationY значение bMatchLocationY
534 Записывает в MatchData.bMatchLocationZ значение bMatchLocationZ
535 Записывает в MatchData.bMatchRotationX значение bMatchRotationX
536 Записывает в MatchData.bMatchRotationY значение bMatchRotationY
537 Записывает в MatchData.bMatchRotationZ значение bMatchRotationZ
539 Вызывает OnAccepted.ExecuteIfBound(MatchData)
540 Вызывает CloseDialog()
541 Возвращает FReply::Handled()
```

<a id="sym-275478"></a>

## SBoneMatchDialog::OpenDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 544 · function

```
FReply SBoneMatchDialog::OpenDialog(bool bModal)
```

AST · строки 544–573

```
546 Вызывает check(!DialogWindow.IsValid())
548 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("BoneMatchDialogTitle", "Bone Match Settings")) .CreateTitleBar(true) .Type(EWindowType::Normal) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
560 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
561 Записывает в DialogWindow значение Window
563 Если (bModal)
565   Вызывает GEditor->EditorAddModalWindow(Window)
567 Иначе
569   Вызывает FSlateApplication::Get().AddWindow(Window)
572 Возвращает FReply::Handled()
```

<a id="sym-275479"></a>

## SBoneMatchDialog::CloseDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.cpp, строка 575 · function

```
void SBoneMatchDialog::CloseDialog()
```

AST · строки 575–582

```
577 Если (DialogWindow.IsValid())
579   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
580   Вызывает DialogWindow.Reset()
```

<a id="sym-275480"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBoneMatchAccepted,const FMovieSceneBoneMatchData &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneMatchAccepted,const FMovieSceneBoneMatchData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-275481"></a>

## SBoneMatchDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 24 · function

```
SBoneMatchDialog::SLATE_BEGIN_ARGS(SBoneMatchDialog)
```

AST · строки 24–29

```
25 Инициализирует — : _Sequencer(nullptr) , _TargetSection(nullptr) , _MixerTrack(nullptr) , _Decoration(nullptr)
29 Пустое тело функции.
```

<a id="sym-275482"></a>

## SBoneMatchDialog::SLATE_ARGUMENT

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 30 · prototype

```
SBoneMatchDialog::SLATE_ARGUMENT(ISequencer *,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-275483"></a>

## SBoneMatchDialog::OpenDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 40 · prototype

```
FReply SBoneMatchDialog::OpenDialog(bool bModal=true)
```

[Разбор связанной реализации](symbols-0276.md#sym-275478)

<a id="sym-275484"></a>

## SBoneMatchDialog::CloseDialog

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 41 · prototype

```
void SBoneMatchDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0276.md#sym-275479)

<a id="sym-275485"></a>

## SBoneMatchDialog::BuildReferenceSectionList

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 46 · prototype

```
void SBoneMatchDialog::BuildReferenceSectionList()
```

[Разбор связанной реализации](symbols-0276.md#sym-275471)

Комментарий исходника

```
Build the list of candidate reference sections
```

<a id="sym-275486"></a>

## SBoneMatchDialog::RebuildMatchTimeModeOptions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 49 · prototype

```
void SBoneMatchDialog::RebuildMatchTimeModeOptions()
```

[Разбор связанной реализации](symbols-0276.md#sym-275472)

Комментарий исходника

```
Build the match time mode option list
```

<a id="sym-275487"></a>

## SBoneMatchDialog::OnBoneSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 52 · prototype

```
void SBoneMatchDialog::OnBoneSelectionChanged(FName NewBoneName)
```

[Разбор связанной реализации](symbols-0276.md#sym-275474)

Комментарий исходника

```
Callbacks
```

<a id="sym-275488"></a>

## SBoneMatchDialog::OnReferenceSectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 53 · prototype

```
void SBoneMatchDialog::OnReferenceSectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0276.md#sym-275475)

<a id="sym-275489"></a>

## SBoneMatchDialog::OnMatchTimeModeChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 54 · prototype

```
void SBoneMatchDialog::OnMatchTimeModeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0276.md#sym-275476)

<a id="sym-275490"></a>

## SBoneMatchDialog::OnOKClicked

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/SBoneMatchDialog.h, строка 55 · prototype

```
FReply SBoneMatchDialog::OnOKClicked()
```

[Разбор связанной реализации](symbols-0276.md#sym-275477)

<a id="sym-275491"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeTitleColor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 21 · prototype

```
FLinearColor UAnimGraphNode_SequencerMixerTarget::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274772)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-275492"></a>

## UAnimGraphNode_SequencerMixerTarget::GetTooltipText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 22 · prototype

```
FText UAnimGraphNode_SequencerMixerTarget::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274773)

<a id="sym-275493"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 23 · prototype

```
FText UAnimGraphNode_SequencerMixerTarget::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274774)

<a id="sym-275494"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeCategory

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 27 · prototype

```
FString UAnimGraphNode_SequencerMixerTarget::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274775)

Комментарий исходника

```
~ Begin UAnimGraphNode_Base Interface
```

<a id="sym-275495"></a>

## UAnimGraphNode_SequencerMixerTarget::BakeDataDuringCompilation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 28 · prototype

```
void UAnimGraphNode_SequencerMixerTarget::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0275.md#sym-274776)

<a id="sym-275496"></a>

## UAnimGraphNode_SequencerMixerTarget::GetRequiredExtensions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimGraphNode_SequencerMixerTarget.h, строка 29 · prototype

```
void UAnimGraphNode_SequencerMixerTarget::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274777)

<a id="sym-275497"></a>

## UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimMixerBakeHelper.h, строка 29 · prototype

```
bool UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence(const TSharedPtr<ISequencer> & Sequencer,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,USkeletalMeshComponent * SkelMeshComp,UMovieSceneAnimationMixerTrack * MixerTrack,const UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter & Filter={})
```

[Разбор связанной реализации](symbols-0275.md#sym-274780)

Комментарий исходника

```
Fills a UAnimSequence from mixer EvaluateRange results.
Filter defaults to empty (evaluates entire track); populate IncludeOnlySections for per-layer bake.
Respects all UAnimSeqExportOption settings (transforms, curves, interpolation, name filters, etc.).
```

<a id="sym-275498"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/AnimMixerBakeHelper.h, строка 52 · prototype

```
void UE::Sequencer::AnimMixerBake::BuildBakeMenuSection(FMenuBuilder & MenuBuilder,const TSharedPtr<ISequencer> & Sequencer,UMovieSceneAnimationMixerTrack * MixerTrack,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid ObjectBinding,UObject * BoundObject,bool & bFilterAssetBySkeleton,const UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter & Filter,TFunction<UMovieSceneTrack * (UMovieScene *,TSubclassOf<UMovieSceneTrack>)> ChildTrackFactory,TFunction<void (UMovieSceneTrack *,UObject *,bool)> OnComplete,const FText & EntryLabelVerb=FText::GetEmpty (),FCanExecuteAction CanExecuteOverride=FCanExecuteAction (),const FText & DisabledTooltipOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0275.md#sym-274783)

Комментарий исходника

```
Builds the full "Bake" menu section into MenuBuilder:
  - "{EntryLabelVerb} to Anim Sequence" entry (with asset creation dialog + notification)
  - "{EntryLabelVerb} to Control Rig" submenu (via IMovieSceneAnimMixerBakeProvider, if registered)

Works for both whole-track and per-layer contexts. Callers provide:
  - Filter: empty for whole track, populated with priority range for layer(s)
  - EntryLabelVerb: prefix used in leaf entry labels (e.g. "Bake", "Bake Layer", "Bake Selected Layers")
  - ChildTrackFactory: creates a child track in the mixer (the provider passes the track class)
  - OnComplete: post-bake actions (muting source layers/tracks, etc.)
  - CanExecuteOverride (optional): controls enable/disable state of the leaf entries.
    Defaults to always-enabled.
  - DisabledTooltipOverride (optional): tooltip shown when CanExecuteOverride returns false.
    Empty falls back to the normal enabled tooltip.
```

<a id="sym-275499"></a>

## UE::Sequencer::FAnimationMixerLayerModel::UE_SEQUENCER_DECLARE_CASTABLE

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 67 · prototype

```
UE::Sequencer::FAnimationMixerLayerModel::UE_SEQUENCER_DECLARE_CASTABLE(FAnimationMixerLayerModel,FEvaluableOutlinerItemModel,IRenameableExtension,IResizableExtension,ITrackExtension,ITrackRowExtension,ISectionOwnerExtension,ITopLevelChannelHolderExtension,ITrackAreaExtension,ILockableExtension,IGroupableExtension,ISortableExtension,IDraggableOutlinerExtension,IDeletableExtension,IConditionableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-275500"></a>

## UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 84 · prototype

```
UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel(UMovieSceneAnimationMixerTrack * InParentTrack,UMovieSceneAnimationMixerLayer * InLayer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275035)

Комментарий исходника

```
Constructor for layer containing sections
```

<a id="sym-275501"></a>

## UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 87 · prototype

```
UE::Sequencer::FAnimationMixerLayerModel::FAnimationMixerLayerModel(UMovieSceneAnimationMixerTrack * InParentTrack,UMovieSceneAnimationMixerLayer * InLayer,UMovieSceneTrack * InChildTrack)
```

[Разбор связанной реализации](symbols-0276.md#sym-275036)

Комментарий исходника

```
Constructor for layer containing a child track
```

<a id="sym-275502"></a>

## UE::Sequencer::FAnimationMixerLayerModel::~FAnimationMixerLayerModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 89 · prototype

```
UE::Sequencer::FAnimationMixerLayerModel::~FAnimationMixerLayerModel()
```

[Разбор связанной реализации](symbols-0276.md#sym-275037)

<a id="sym-275503"></a>

## UE::Sequencer::FAnimationMixerLayerModel::RefreshLayout

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 92 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::RefreshLayout(bool bChildrenNeedLayout=true)
```

[Разбор связанной реализации](symbols-0276.md#sym-275041)

Комментарий исходника

```
Refreshes the layout of the layer model including all child sections/outliner items
```

<a id="sym-275504"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 94 · function

```
UMovieSceneAnimationMixerLayer * UE::Sequencer::FAnimationMixerLayerModel::GetLayer() const
```

Возвращает результат WeakLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает WeakLayer.Get()
```

<a id="sym-275505"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetParentMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 96 · function

```
UMovieSceneAnimationMixerTrack * UE::Sequencer::FAnimationMixerLayerModel::GetParentMixerTrack() const
```

Возвращает результат WeakParentTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает WeakParentTrack.Get()
```

<a id="sym-275506"></a>

## UE::Sequencer::FAnimationMixerLayerModel::HasChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 98 · function

```
bool UE::Sequencer::FAnimationMixerLayerModel::HasChildTrack() const
```

Возвращает результат WeakChildTrack.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает WeakChildTrack.IsValid()
```

<a id="sym-275507"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 100 · function

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::GetChildTrack() const
```

Возвращает результат WeakChildTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает WeakChildTrack.Get()
```

<a id="sym-275508"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 103 · prototype

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::GetTrack() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275042)

Комментарий исходника

```
~ ITrackExtension
```

<a id="sym-275509"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackEditor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 104 · prototype

```
TSharedPtr<ISequencerTrackEditor> UE::Sequencer::FAnimationMixerLayerModel::GetTrackEditor() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275043)

<a id="sym-275510"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 107 · prototype

```
int32 UE::Sequencer::FAnimationMixerLayerModel::GetRowIndex() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275044)

Комментарий исходника

```
~ ITrackRowExtension
```

<a id="sym-275511"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 108 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::SetRowIndex(int32 InRowIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275045)

<a id="sym-275512"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetParentTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 109 · prototype

```
UMovieSceneTrack * UE::Sequencer::FAnimationMixerLayerModel::GetParentTrack() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275046)

<a id="sym-275513"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSectionModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 112 · prototype

```
FViewModelChildren UE::Sequencer::FAnimationMixerLayerModel::GetSectionModels()
```

[Разбор связанной реализации](symbols-0276.md#sym-275047)

Комментарий исходника

```
~ ISectionOwnerExtension
```

<a id="sym-275514"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChannels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 115 · prototype

```
FViewModelChildren UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChannels()
```

[Разбор связанной реализации](symbols-0276.md#sym-275048)

Комментарий исходника

```
~ ITopLevelChannelHolderExtension
```

<a id="sym-275515"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetOutlinerSizing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 118 · prototype

```
FOutlinerSizing UE::Sequencer::FAnimationMixerLayerModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275049)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-275516"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CreateOutlinerViewForColumn

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 119 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FAnimationMixerLayerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0276.md#sym-275050)

<a id="sym-275517"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelFont

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 120 · prototype

```
FSlateFontInfo UE::Sequencer::FAnimationMixerLayerModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275051)

<a id="sym-275518"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 121 · prototype

```
const FSlateBrush * UE::Sequencer::FAnimationMixerLayerModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275052)

<a id="sym-275519"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 122 · prototype

```
FText UE::Sequencer::FAnimationMixerLayerModel::GetLabel() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275053)

<a id="sym-275520"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelColor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 123 · prototype

```
FSlateColor UE::Sequencer::FAnimationMixerLayerModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275054)

<a id="sym-275521"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLabelToolTipText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 124 · prototype

```
FText UE::Sequencer::FAnimationMixerLayerModel::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275055)

<a id="sym-275522"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsDimmed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 127 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsDimmed() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275056)

Комментарий исходника

```
~ IDimmableExtension
```

<a id="sym-275523"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsResizable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 130 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsResizable() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275057)

Комментарий исходника

```
~ IResizableExtension
```

<a id="sym-275524"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Resize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 131 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::Resize(float NewSize)
```

[Разбор связанной реализации](symbols-0276.md#sym-275058)

<a id="sym-275525"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetLockState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 134 · prototype

```
ELockableLockState UE::Sequencer::FAnimationMixerLayerModel::GetLockState() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275059)

Комментарий исходника

```
~ ILockableExtension Interface
```

<a id="sym-275526"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsLocked

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 135 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-0276.md#sym-275060)

<a id="sym-275527"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetCondition

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 138 · prototype

```
const UMovieSceneCondition * UE::Sequencer::FAnimationMixerLayerModel::GetCondition() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275061)

Комментарий исходника

```
~ IConditionableExtension Interface
```

<a id="sym-275528"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetConditionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 139 · prototype

```
EConditionableConditionState UE::Sequencer::FAnimationMixerLayerModel::GetConditionState() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275062)

<a id="sym-275529"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetConditionEditorForceTrue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 140 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

[Разбор связанной реализации](symbols-0276.md#sym-275063)

<a id="sym-275530"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaParameters

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 143 · prototype

```
FTrackAreaParameters UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275064)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-275531"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaModelList

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 144 · prototype

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerLayerModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275065)

<a id="sym-275532"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChildTrackAreaModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 145 · prototype

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerLayerModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275066)

<a id="sym-275533"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CreateCurveModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 148 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-0276.md#sym-275067)

Комментарий исходника

```
~ ICurveEditorTreeItem
```

<a id="sym-275534"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetIdentifierForGrouping

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 151 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275068)

Комментарий исходника

```
~ IGroupableIdentifier
```

<a id="sym-275535"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanRename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 154 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanRename() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275069)

Комментарий исходника

```
~ IRenameableExtension
```

<a id="sym-275536"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Rename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 155 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::Rename(const FText & NewName)
```

[Разбор связанной реализации](symbols-0276.md#sym-275070)

<a id="sym-275537"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsRenameValidImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 156 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275071)

<a id="sym-275538"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SortChildren

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 159 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SortChildren()
```

[Разбор связанной реализации](symbols-0276.md#sym-275072)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-275539"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSortingKey

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 160 · prototype

```
FSortingKey UE::Sequencer::FAnimationMixerLayerModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275073)

<a id="sym-275540"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetCustomOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 161 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-0276.md#sym-275074)

<a id="sym-275541"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 164 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanDrag() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275075)

Комментарий исходника

```
~ IDraggableOutlinerExtension
```

<a id="sym-275542"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 167 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsDeactivated() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275090)

Комментарий исходника

```
~ FEvaluableOutlinerItemModel
```

<a id="sym-275543"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 168 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsDeactivated(bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-0276.md#sym-275091)

<a id="sym-275544"></a>

## UE::Sequencer::FAnimationMixerLayerModel::HasCurves

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 171 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::HasCurves() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275076)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-275545"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 172 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0276.md#sym-275077)

<a id="sym-275546"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetDefaultExpansionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 173 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::GetDefaultExpansionState() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275087)

<a id="sym-275547"></a>

## UE::Sequencer::FAnimationMixerLayerModel::BuildSidebarMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 174 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0276.md#sym-275088)

<a id="sym-275548"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetExpansion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 175 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetExpansion(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0276.md#sym-275089)

<a id="sym-275549"></a>

## UE::Sequencer::FAnimationMixerLayerModel::CanDelete

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 178 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275092)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-275550"></a>

## UE::Sequencer::FAnimationMixerLayerModel::Delete

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 179 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::Delete()
```

[Разбор связанной реализации](symbols-0276.md#sym-275093)

<a id="sym-275551"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsMuted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 182 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsMuted() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275094)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-275552"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsMuted

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 183 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0276.md#sym-275095)

<a id="sym-275553"></a>

## UE::Sequencer::FAnimationMixerLayerModel::IsSolo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 186 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::IsSolo() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275096)

Комментарий исходника

```
~ ISoloableExtension
```

<a id="sym-275554"></a>

## UE::Sequencer::FAnimationMixerLayerModel::SetIsSoloed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 187 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-0276.md#sym-275097)

<a id="sym-275555"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnConstruct

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 190 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::OnConstruct()
```

[Разбор связанной реализации](symbols-0276.md#sym-275040)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-275556"></a>

## UE::Sequencer::FAnimationMixerLayerModel::GetSavedExpansionState

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 199 · prototype

```
bool UE::Sequencer::FAnimationMixerLayerModel::GetSavedExpansionState() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275098)

Комментарий исходника

```
Query the saved expansion state from editor data without checking for children.
This is needed during layout because IsExpanded() checks for children, but we're
in the process of building them.
```

<a id="sym-275557"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnChildTrackChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 223 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::OnChildTrackChanged()
```

[Разбор связанной реализации](symbols-0276.md#sym-275038)

Комментарий исходника

```
Handles lightweight decoration sync when child track changes
```

<a id="sym-275558"></a>

## UE::Sequencer::FAnimationMixerLayerModel::OnLayerChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerLayerModel.h, строка 227 · prototype

```
void UE::Sequencer::FAnimationMixerLayerModel::OnLayerChanged()
```

[Разбор связанной реализации](symbols-0276.md#sym-275039)

Комментарий исходника

```
Handles decoration sync when layer changes
```

<a id="sym-275559"></a>

## UE::Sequencer::FAnimMixerDropPreview::operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 37 · function

```
bool UE::Sequencer::FAnimMixerDropPreview::operator ==(const FAnimMixerDropPreview & Other) const
```

AST · строки 37–40

```
39 Возвращает Zone == Other.Zone && TargetRowIndex == Other.TargetRowIndex
```

<a id="sym-275560"></a>

## UE::Sequencer::FAnimMixerDropPreview::operator !=

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 42 · function

```
bool UE::Sequencer::FAnimMixerDropPreview::operator !=(const FAnimMixerDropPreview & Other) const
```

AST · строки 42–45

```
44 Возвращает !(*this == Other)
```

<a id="sym-275561"></a>

## UE::Sequencer::FAnimationMixerTrackModel::UE_SEQUENCER_DECLARE_CASTABLE

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 56 · prototype

```
UE::Sequencer::FAnimationMixerTrackModel::UE_SEQUENCER_DECLARE_CASTABLE(FAnimationMixerTrackModel,FTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-275562"></a>

## UE::Sequencer::FAnimationMixerTrackModel::FAnimationMixerTrackModel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 58 · prototype

```
UE::Sequencer::FAnimationMixerTrackModel::FAnimationMixerTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0276.md#sym-275109)

<a id="sym-275563"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnConstruct

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 61 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::OnConstruct()
```

[Разбор связанной реализации](symbols-0276.md#sym-275110)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-275564"></a>

## UE::Sequencer::FAnimationMixerTrackModel::GetTopLevelChildTrackAreaModels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 64 · prototype

```
FViewModelVariantIterator UE::Sequencer::FAnimationMixerTrackModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275112)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-275565"></a>

## UE::Sequencer::FAnimationMixerTrackModel::IsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 67 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackModel::IsDeactivated() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275113)

Комментарий исходника

```
~ FEvaluableOutlinerItemModel
```

<a id="sym-275566"></a>

## UE::Sequencer::FAnimationMixerTrackModel::SetIsDeactivated

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 68 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::SetIsDeactivated(bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-0276.md#sym-275114)

<a id="sym-275567"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnBeginSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 71 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::OnBeginSectionVerticalDrag()
```

[Разбор связанной реализации](symbols-0276.md#sym-275118)

Комментарий исходника

```
~ ISectionDragOwnerExtension - Preview-based drag with outliner-style drop indicators
```

<a id="sym-275568"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 72 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackModel::OnSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275120)

<a id="sym-275569"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnEndSectionVerticalDrag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 73 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::OnEndSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275119)

<a id="sym-275570"></a>

## UE::Sequencer::FAnimationMixerTrackModel::OnPaintSectionDragPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 74 · prototype

```
int32 UE::Sequencer::FAnimationMixerTrackModel::OnPaintSectionDragPreview(const FGeometry & TrackAreaGeometry,const class FVirtualTrackArea & VirtualTrackArea,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275121)

<a id="sym-275571"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ForceUpdate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 84 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::ForceUpdate()
```

[Разбор связанной реализации](symbols-0276.md#sym-275115)

<a id="sym-275572"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ShiftRowsDownFromIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 87 · prototype

```
void UE::Sequencer::FAnimationMixerTrackModel::ShiftRowsDownFromIndex(int32 StartIndex,const TSet<UMovieSceneSection * > & ExcludeSections)
```

[Разбор связанной реализации](symbols-0276.md#sym-275117)

Комментарий исходника

```
Override section drag functions to consider both sections AND child tracks
```

<a id="sym-275573"></a>

## UE::Sequencer::FAnimationMixerTrackModel::IsRowOccupiedByChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 91 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackModel::IsRowOccupiedByChildTrack(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275116)

Комментарий исходника

```
Check if a row is occupied by a child track (prevents section drops on child track layers)
```

<a id="sym-275574"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ComputeDropPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 94 · prototype

```
TOptional<FAnimMixerDropPreview> UE::Sequencer::FAnimationMixerTrackModel::ComputeDropPreview(const FSectionVerticalDragContext & Context) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275122)

Комментарий исходника

```
Compute drop preview without modifying the track
```

<a id="sym-275575"></a>

## UE::Sequencer::FAnimationMixerTrackModel::ApplyDropPreview

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Public/MVVM/AnimationMixerTrackModel.h, строка 97 · prototype

```
bool UE::Sequencer::FAnimationMixerTrackModel::ApplyDropPreview(const FAnimMixerDropPreview & Preview,const FSectionVerticalDragContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275123)

Комментарий исходника

```
Apply the cached preview to actually move sections
```

<a id="sym-275576"></a>

## UMovieSceneAnimMixerLayerExtensions::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerLayerExtensions.cpp, строка 9 · function

```
FText UMovieSceneAnimMixerLayerExtensions::GetDisplayName(UMovieSceneAnimationMixerLayer * Layer)
```

AST · строки 9–22

```
11 Если (!Layer)
13   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetDisplayName on a null layer"), ELogVerbosity::Error)
14   Возвращает FText::GetEmpty()
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Возвращает Layer->GetDisplayName()
19   Ветка препроцессора — #else
20     Возвращает FText::GetEmpty()
```

<a id="sym-275577"></a>

## UMovieSceneAnimMixerLayerExtensions::SetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerLayerExtensions.cpp, строка 24 · function

```
void UMovieSceneAnimMixerLayerExtensions::SetDisplayName(UMovieSceneAnimationMixerLayer * Layer,const FText & InName)
```

AST · строки 24–35

```
26 Если (!Layer)
28   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetDisplayName on a null layer"), ELogVerbosity::Error)
29   Завершает вызов без значения
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Вызывает Layer->SetDisplayName(InName)
```

<a id="sym-275578"></a>

## UMovieSceneAnimMixerLayerExtensions::GetLayerIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerLayerExtensions.cpp, строка 37 · function

```
int32 UMovieSceneAnimMixerLayerExtensions::GetLayerIndex(UMovieSceneAnimationMixerLayer * Layer)
```

AST · строки 37–46

```
39 Если (!Layer)
41   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetLayerIndex on a null layer"), ELogVerbosity::Error)
42   Возвращает INDEX_NONE
45 Возвращает Layer->GetLayerIndex()
```

<a id="sym-275579"></a>

## UMovieSceneAnimMixerLayerExtensions::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerLayerExtensions.cpp, строка 48 · function

```
TArray<UMovieSceneSection * > UMovieSceneAnimMixerLayerExtensions::GetSections(UMovieSceneAnimationMixerLayer * Layer)
```

AST · строки 48–62

```
50 Если (!Layer)
52   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetSections on a null layer"), ELogVerbosity::Error)
53   Возвращает TArray<UMovieSceneSection*>()
56 Объявляет — TArray<UMovieSceneSection*> Result;
57 Перебор — for (const TObjectPtr<UMovieSceneSection>& Section : Layer->GetSections())
59   Вызывает Result.Add(Section)
61 Возвращает Result
```

<a id="sym-275580"></a>

## UMovieSceneAnimMixerLayerExtensions::IsEmpty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerLayerExtensions.cpp, строка 64 · function

```
bool UMovieSceneAnimMixerLayerExtensions::IsEmpty(UMovieSceneAnimationMixerLayer * Layer)
```

AST · строки 64–73

```
66 Если (!Layer)
68   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call IsEmpty on a null layer"), ELogVerbosity::Error)
69   Возвращает true
72 Возвращает Layer->IsEmpty()
```

<a id="sym-275581"></a>

## FMovieSceneAnimMixerScriptingModule::StartupModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerScriptingModule.h, строка 10 · function

```
void FMovieSceneAnimMixerScriptingModule::StartupModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-275582"></a>

## FMovieSceneAnimMixerScriptingModule::ShutdownModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerScriptingModule.h, строка 11 · function

```
void FMovieSceneAnimMixerScriptingModule::ShutdownModule()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-275583"></a>

## UMovieSceneAnimMixerTrackExtensions::GetLayers

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 11 · function

```
TArray<UMovieSceneAnimationMixerLayer * > UMovieSceneAnimMixerTrackExtensions::GetLayers(UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 11–25

```
13 Если (!Track)
15   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetLayers on a null track"), ELogVerbosity::Error)
16   Возвращает TArray<UMovieSceneAnimationMixerLayer*>()
19 Объявляет — TArray<UMovieSceneAnimationMixerLayer*> Result;
20 Перебор — for (const TObjectPtr<UMovieSceneAnimationMixerLayer>& Layer : Track->GetLayers())
22   Вызывает Result.Add(Layer)
24 Возвращает Result
```

<a id="sym-275584"></a>

## UMovieSceneAnimMixerTrackExtensions::GetLayerCount

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 27 · function

```
int32 UMovieSceneAnimMixerTrackExtensions::GetLayerCount(UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 27–36

```
29 Если (!Track)
31   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetLayerCount on a null track"), ELogVerbosity::Error)
32   Возвращает 0
35 Возвращает Track->GetLayers().Num()
```

<a id="sym-275585"></a>

## UMovieSceneAnimMixerTrackExtensions::AddLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 38 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerTrackExtensions::AddLayer(UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 38–47

```
40 Если (!Track)
42   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddLayer on a null track"), ELogVerbosity::Error)
43   Возвращает nullptr
46 Возвращает Track->InsertLayer(Track->GetLayers().Num())
```

<a id="sym-275586"></a>

## UMovieSceneAnimMixerTrackExtensions::InsertLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 49 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerTrackExtensions::InsertLayer(UMovieSceneAnimationMixerTrack * Track,int32 Index)
```

AST · строки 49–58

```
51 Если (!Track)
53   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call InsertLayer on a null track"), ELogVerbosity::Error)
54   Возвращает nullptr
57 Возвращает Track->InsertLayer(Index)
```

<a id="sym-275587"></a>

## UMovieSceneAnimMixerTrackExtensions::AddAnimation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 60 · function

```
UMovieSceneSection * UMovieSceneAnimMixerTrackExtensions::AddAnimation(UMovieSceneAnimationMixerTrack * Track,int32 LayerIndex,FFrameNumber StartFrame,UAnimSequenceBase * AnimSequence)
```

AST · строки 60–75

```
62 Если (!Track)
64   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddAnimation on a null track"), ELogVerbosity::Error)
65   Возвращает nullptr
68 Если (!AnimSequence)
70   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddAnimation with a null AnimSequence"), ELogVerbosity::Error)
71   Возвращает nullptr
74 Возвращает Track->AddNewAnimationOnRow(StartFrame, AnimSequence, LayerIndex)
```

<a id="sym-275588"></a>

## UMovieSceneAnimMixerTrackExtensions::GetTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 77 · function

```
TArray<UMovieSceneAnimTransitionSectionBase * > UMovieSceneAnimMixerTrackExtensions::GetTransitionsForSection(UMovieSceneAnimationMixerTrack * Track,UMovieSceneSection * Section)
```

AST · строки 77–92

```
79 Если (!Track)
81   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTransitionsForSection on a null track"), ELogVerbosity::Error)
82   Возвращает TArray<UMovieSceneAnimTransitionSectionBase*>()
85 Если (!Section)
87   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTransitionsForSection with a null section"), ELogVerbosity::Error)
88   Возвращает TArray<UMovieSceneAnimTransitionSectionBase*>()
91 Возвращает Track->FindTransitionsForSection(Section)
```

<a id="sym-275589"></a>

## UMovieSceneAnimMixerTrackExtensions::GetTransitionBetween

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 94 · function

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimMixerTrackExtensions::GetTransitionBetween(UMovieSceneAnimationMixerTrack * Track,UMovieSceneSection * FromSection,UMovieSceneSection * ToSection)
```

AST · строки 94–109

```
96 Если (!Track)
98   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTransitionBetween on a null track"), ELogVerbosity::Error)
99   Возвращает nullptr
102 Если (!FromSection || !ToSection)
104   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTransitionBetween with null sections"), ELogVerbosity::Error)
105   Возвращает nullptr
108 Возвращает Track->FindTransitionForPair(FromSection, ToSection)
```

<a id="sym-275590"></a>

## UMovieSceneAnimMixerTrackExtensions::AddChildTrackToLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTrackExtensions.cpp, строка 111 · function

```
UMovieSceneTrack * UMovieSceneAnimMixerTrackExtensions::AddChildTrackToLayer(UMovieSceneAnimationMixerTrack * Track,FGuid ObjectBinding,TSubclassOf<UMovieSceneTrack> TrackClass,int32 LayerIndex)
```

AST · строки 111–126

```
113 Если (!Track)
115   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildTrackToLayer on a null track"), ELogVerbosity::Error)
116   Возвращает nullptr
119 Если (TrackClass.Get() == nullptr)
121   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddChildTrackToLayer with a null track class"), ELogVerbosity::Error)
122   Возвращает nullptr
125 Возвращает Track->AddChildTrack(ObjectBinding, TrackClass, LayerIndex)
```

<a id="sym-275591"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTransitionExtensions.cpp, строка 10 · function

```
FText UMovieSceneAnimMixerTransitionExtensions::GetTransitionDisplayName(UMovieSceneAnimTransitionSectionBase * Transition)
```

AST · строки 10–19

```
12 Если (!Transition)
14   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetTransitionDisplayName on a null transition"), ELogVerbosity::Error)
15   Возвращает FText::GetEmpty()
18 Возвращает Transition->GetTransitionDisplayName()
```

<a id="sym-275592"></a>

## UMovieSceneAnimMixerTransitionExtensions::IsTransitionValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTransitionExtensions.cpp, строка 21 · function

```
bool UMovieSceneAnimMixerTransitionExtensions::IsTransitionValid(UMovieSceneAnimTransitionSectionBase * Transition)
```

AST · строки 21–30

```
23 Если (!Transition)
25   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call IsTransitionValid on a null transition"), ELogVerbosity::Error)
26   Возвращает false
29 Возвращает Transition->IsValid()
```

<a id="sym-275593"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetFromSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTransitionExtensions.cpp, строка 32 · function

```
UMovieSceneSection * UMovieSceneAnimMixerTransitionExtensions::GetFromSection(UMovieSceneAnimTransitionSectionBase * Transition)
```

AST · строки 32–41

```
34 Если (!Transition)
36   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetFromSection on a null transition"), ELogVerbosity::Error)
37   Возвращает nullptr
40 Возвращает Transition->FromSection
```

<a id="sym-275594"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetToSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTransitionExtensions.cpp, строка 43 · function

```
UMovieSceneSection * UMovieSceneAnimMixerTransitionExtensions::GetToSection(UMovieSceneAnimTransitionSectionBase * Transition)
```

AST · строки 43–52

```
45 Если (!Transition)
47   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetToSection on a null transition"), ELogVerbosity::Error)
48   Возвращает nullptr
51 Возвращает Transition->ToSection
```

<a id="sym-275595"></a>

## UMovieSceneAnimMixerTransitionExtensions::ChangeTransitionType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneAnimMixerTransitionExtensions.cpp, строка 54 · function

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimMixerTransitionExtensions::ChangeTransitionType(UMovieSceneAnimTransitionSectionBase * Transition,TSubclassOf<UMovieSceneAnimTransitionSectionBase> NewTransitionClass)
```

AST · строки 54–119

```
58 Если (!Transition)
60   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call ChangeTransitionType on a null transition"), ELogVerbosity::Error)
61   Возвращает nullptr
64 Если (!NewTransitionClass)
66   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call ChangeTransitionType with a null class"), ELogVerbosity::Error)
67   Возвращает nullptr
71 Если (Transition->GetClass() == NewTransitionClass)
73   Возвращает Transition
76 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Transition->GetTypedOuter<UMovieSceneAnimationMixerTrack>());
77 Если (!MixerTrack)
79   Вызывает FFrame::KismetExecutionMessage(TEXT("ChangeTransitionType: transition does not belong to a mixer track"), ELogVerbosity::Error)
80   Возвращает nullptr
84 Объявляет — UMovieSceneSection* FromSection = Transition->FromSection;
85 Объявляет — UMovieSceneSection* ToSection = Transition->ToSection;
88 Объявляет — TOptional<FMovieSceneFloatChannel> CopiedBlendChannel;
89 Если (const FMovieSceneFloatChannel* OldBlendChannel = Transition->GetBlendWeightChannel())
91   Записывает в CopiedBlendChannel значение *OldBlendChannel
95 Вызывает MixerTrack->Modify()
96 Вызывает MixerTrack->RemoveSection(*Transition)
99 Объявляет — UMovieSceneAnimTransitionSectionBase* NewTransition = MixerTrack->CreateTransitionSectionOfType(FromSection, ToSection, NewTransitionClass);
100 Если (!NewTransition)
102   Вызывает FFrame::KismetExecutionMessage(TEXT("ChangeTransitionType: failed to create new transition (sections may no longer overlap)"), ELogVerbosity::Error)
103   Возвращает nullptr
107 Объявляет — const FMovieSceneFloatChannel* NewBlendChannel = NewTransition->GetBlendWeightChannel();
108 Если (CopiedBlendChannel.IsSet() && NewBlendChannel)
110   Объявляет — FMovieSceneFloatChannel* MutableNewChannel = const_cast<FMovieSceneFloatChannel*>(NewBlendChannel);
111   Записывает в *MutableNewChannel значение CopiedBlendChannel.GetValue()
113 Иначе
115   Вызывает NewTransition->InitializeDefaultCurve()
118 Возвращает NewTransition
```

<a id="sym-275596"></a>

## UMovieSceneDecorationContainerExtensions::GetCompatibleDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneDecorationContainerExtensions.cpp, строка 10 · function

```
TArray<UClass * > UMovieSceneDecorationContainerExtensions::GetCompatibleDecorations(UMovieSceneDecorationContainerObject * Container)
```

AST · строки 10–21

```
12 Если (!Container)
14   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetCompatibleDecorations on a null container"), ELogVerbosity::Error)
15   Возвращает TArray<UClass*>()
18 Объявляет — TSet<UClass*> ClassSet;
19 Вызывает IMovieSceneModule::Get().GetCompatibleDecorationsForContainer(Container, ClassSet)
20 Возвращает ClassSet.Array()
```

<a id="sym-275597"></a>

## UMovieSceneDecorationContainerExtensions::GetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneDecorationContainerExtensions.cpp, строка 23 · function

```
TArray<UObject * > UMovieSceneDecorationContainerExtensions::GetDecorations(UMovieSceneDecorationContainerObject * Container)
```

AST · строки 23–37

```
25 Если (!Container)
27   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetDecorations on a null container"), ELogVerbosity::Error)
28   Возвращает TArray<UObject*>()
31 Объявляет — TArray<UObject*> Result;
32 Перебор — for (const TObjectPtr<UObject>& Decoration : Container->GetDecorations())
34   Вызывает Result.Add(Decoration)
36 Возвращает Result
```

<a id="sym-275598"></a>

## UMovieSceneDecorationContainerExtensions::FindDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneDecorationContainerExtensions.cpp, строка 39 · function

```
UObject * UMovieSceneDecorationContainerExtensions::FindDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

AST · строки 39–54

```
41 Если (!Container)
43   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindDecoration on a null container"), ELogVerbosity::Error)
44   Возвращает nullptr
47 Если (DecorationClass.Get() == nullptr)
49   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call FindDecoration with a null class"), ELogVerbosity::Error)
50   Возвращает nullptr
53 Возвращает Container->FindDecoration(DecorationClass)
```

<a id="sym-275599"></a>

## UMovieSceneDecorationContainerExtensions::AddDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneDecorationContainerExtensions.cpp, строка 56 · function

```
UObject * UMovieSceneDecorationContainerExtensions::AddDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

AST · строки 56–71

```
58 Если (!Container)
60   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddDecoration on a null container"), ELogVerbosity::Error)
61   Возвращает nullptr
64 Если (DecorationClass.Get() == nullptr)
66   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call AddDecoration with a null class"), ELogVerbosity::Error)
67   Возвращает nullptr
70 Возвращает Container->GetOrCreateDecoration(DecorationClass)
```

<a id="sym-275600"></a>

## UMovieSceneDecorationContainerExtensions::RemoveDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Private/MovieSceneDecorationContainerExtensions.cpp, строка 73 · function

```
void UMovieSceneDecorationContainerExtensions::RemoveDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

AST · строки 73–88

```
75 Если (!Container)
77   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveDecoration on a null container"), ELogVerbosity::Error)
78   Завершает вызов без значения
81 Если (DecorationClass.Get() == nullptr)
83   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call RemoveDecoration with a null class"), ELogVerbosity::Error)
84   Завершает вызов без значения
87 Вызывает Container->RemoveDecoration(DecorationClass)
```

<a id="sym-275601"></a>

## UMovieSceneAnimMixerLayerExtensions::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerLayerExtensions.h, строка 26 · prototype

```
UE_API FText UMovieSceneAnimMixerLayerExtensions::GetDisplayName(UMovieSceneAnimationMixerLayer * Layer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275576)

Комментарий исходника

```
Get the display name for this layer
```

<a id="sym-275602"></a>

## UMovieSceneAnimMixerLayerExtensions::SetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerLayerExtensions.h, строка 30 · prototype

```
UE_API void UMovieSceneAnimMixerLayerExtensions::SetDisplayName(UMovieSceneAnimationMixerLayer * Layer,const FText & InName)
```

[Разбор связанной реализации](symbols-0276.md#sym-275577)

Комментарий исходника

```
Set a custom display name for this layer
```

<a id="sym-275603"></a>

## UMovieSceneAnimMixerLayerExtensions::GetLayerIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerLayerExtensions.h, строка 34 · prototype

```
UE_API int32 UMovieSceneAnimMixerLayerExtensions::GetLayerIndex(UMovieSceneAnimationMixerLayer * Layer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275578)

Комментарий исходника

```
Get the index of this layer within its parent mixer track
```

<a id="sym-275604"></a>

## UMovieSceneAnimMixerLayerExtensions::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerLayerExtensions.h, строка 38 · prototype

```
UE_API TArray<UMovieSceneSection * > UMovieSceneAnimMixerLayerExtensions::GetSections(UMovieSceneAnimationMixerLayer * Layer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275579)

Комментарий исходника

```
Get all sections on this layer
```

<a id="sym-275605"></a>

## UMovieSceneAnimMixerLayerExtensions::IsEmpty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerLayerExtensions.h, строка 42 · prototype

```
UE_API bool UMovieSceneAnimMixerLayerExtensions::IsEmpty(UMovieSceneAnimationMixerLayer * Layer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275580)

Комментарий исходника

```
Check if this layer is empty (no sections and no child track)
```

<a id="sym-275606"></a>

## UMovieSceneAnimMixerTrackExtensions::GetLayers

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 33 · prototype

```
UE_API TArray<UMovieSceneAnimationMixerLayer * > UMovieSceneAnimMixerTrackExtensions::GetLayers(UMovieSceneAnimationMixerTrack * Track)
```

[Разбор связанной реализации](symbols-0276.md#sym-275583)

Комментарий исходника

```
Get all layers in this mixer track
```

<a id="sym-275607"></a>

## UMovieSceneAnimMixerTrackExtensions::GetLayerCount

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 37 · prototype

```
UE_API int32 UMovieSceneAnimMixerTrackExtensions::GetLayerCount(UMovieSceneAnimationMixerTrack * Track)
```

[Разбор связанной реализации](symbols-0276.md#sym-275584)

Комментарий исходника

```
Get the number of layers in this mixer track
```

<a id="sym-275608"></a>

## UMovieSceneAnimMixerTrackExtensions::AddLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 41 · prototype

```
UE_API UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerTrackExtensions::AddLayer(UMovieSceneAnimationMixerTrack * Track)
```

[Разбор связанной реализации](symbols-0276.md#sym-275585)

Комментарий исходника

```
Add a new empty layer at the end
```

<a id="sym-275609"></a>

## UMovieSceneAnimMixerTrackExtensions::InsertLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 45 · prototype

```
UE_API UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerTrackExtensions::InsertLayer(UMovieSceneAnimationMixerTrack * Track,int32 Index)
```

[Разбор связанной реализации](symbols-0276.md#sym-275586)

Комментарий исходника

```
Insert a new empty layer at the specified index, shifting existing layers down
```

<a id="sym-275610"></a>

## UMovieSceneAnimMixerTrackExtensions::AddAnimation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 49 · prototype

```
UE_API UMovieSceneSection * UMovieSceneAnimMixerTrackExtensions::AddAnimation(UMovieSceneAnimationMixerTrack * Track,int32 LayerIndex,FFrameNumber StartFrame,UAnimSequenceBase * AnimSequence)
```

[Разбор связанной реализации](symbols-0276.md#sym-275587)

Комментарий исходника

```
Add a skeletal animation to a specific layer at the given start frame
```

<a id="sym-275611"></a>

## UMovieSceneAnimMixerTrackExtensions::GetTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 53 · prototype

```
UE_API TArray<UMovieSceneAnimTransitionSectionBase * > UMovieSceneAnimMixerTrackExtensions::GetTransitionsForSection(UMovieSceneAnimationMixerTrack * Track,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0276.md#sym-275588)

Комментарий исходника

```
Get all transition sections that reference the given section as either "from" or "to"
```

<a id="sym-275612"></a>

## UMovieSceneAnimMixerTrackExtensions::GetTransitionBetween

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 57 · prototype

```
UE_API UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimMixerTrackExtensions::GetTransitionBetween(UMovieSceneAnimationMixerTrack * Track,UMovieSceneSection * FromSection,UMovieSceneSection * ToSection)
```

[Разбор связанной реализации](symbols-0276.md#sym-275589)

Комментарий исходника

```
Get the transition between two specific sections, or nullptr if none exists
```

<a id="sym-275613"></a>

## UMovieSceneAnimMixerTrackExtensions::AddChildTrackToLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTrackExtensions.h, строка 63 · prototype

```
UE_API UMovieSceneTrack * UMovieSceneAnimMixerTrackExtensions::AddChildTrackToLayer(UMovieSceneAnimationMixerTrack * Track,FGuid ObjectBinding,TSubclassOf<UMovieSceneTrack> TrackClass,int32 LayerIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275590)

Комментарий исходника

```
Add a child track (e.g. Control Rig) to a specific layer.
This is the UI operation of adding a track type to an empty mixer layer.
The track will occupy the entire layer (layers support either sections or a child track, not both).
```

<a id="sym-275614"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTransitionExtensions.h, строка 26 · prototype

```
UE_API FText UMovieSceneAnimMixerTransitionExtensions::GetTransitionDisplayName(UMovieSceneAnimTransitionSectionBase * Transition)
```

[Разбор связанной реализации](symbols-0276.md#sym-275591)

Комментарий исходника

```
Get the display name for this transition type
```

<a id="sym-275615"></a>

## UMovieSceneAnimMixerTransitionExtensions::IsTransitionValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTransitionExtensions.h, строка 30 · prototype

```
UE_API bool UMovieSceneAnimMixerTransitionExtensions::IsTransitionValid(UMovieSceneAnimTransitionSectionBase * Transition)
```

[Разбор связанной реализации](symbols-0276.md#sym-275592)

Комментарий исходника

```
Check if this transition is structurally valid (both sections exist, same row, overlap exists)
```

<a id="sym-275616"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetFromSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTransitionExtensions.h, строка 34 · prototype

```
UE_API UMovieSceneSection * UMovieSceneAnimMixerTransitionExtensions::GetFromSection(UMovieSceneAnimTransitionSectionBase * Transition)
```

[Разбор связанной реализации](symbols-0276.md#sym-275593)

Комментарий исходника

```
Get the section this transition blends from
```

<a id="sym-275617"></a>

## UMovieSceneAnimMixerTransitionExtensions::GetToSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTransitionExtensions.h, строка 38 · prototype

```
UE_API UMovieSceneSection * UMovieSceneAnimMixerTransitionExtensions::GetToSection(UMovieSceneAnimTransitionSectionBase * Transition)
```

[Разбор связанной реализации](symbols-0276.md#sym-275594)

Комментарий исходника

```
Get the section this transition blends to
```

<a id="sym-275618"></a>

## UMovieSceneAnimMixerTransitionExtensions::ChangeTransitionType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneAnimMixerTransitionExtensions.h, строка 43 · prototype

```
UE_API UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimMixerTransitionExtensions::ChangeTransitionType(UMovieSceneAnimTransitionSectionBase * Transition,TSubclassOf<UMovieSceneAnimTransitionSectionBase> NewTransitionClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275595)

Комментарий исходника

```
Replace this transition with a new one of the given class, preserving blend data where possible.
Returns the new transition, or nullptr on failure.
```

<a id="sym-275619"></a>

## UMovieSceneDecorationContainerExtensions::GetCompatibleDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneDecorationContainerExtensions.h, строка 26 · prototype

```
UE_API TArray<UClass * > UMovieSceneDecorationContainerExtensions::GetCompatibleDecorations(UMovieSceneDecorationContainerObject * Container)
```

[Разбор связанной реализации](symbols-0276.md#sym-275596)

Комментарий исходника

```
Get all decoration classes that can be added to this container
```

<a id="sym-275620"></a>

## UMovieSceneDecorationContainerExtensions::GetDecorations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneDecorationContainerExtensions.h, строка 30 · prototype

```
UE_API TArray<UObject * > UMovieSceneDecorationContainerExtensions::GetDecorations(UMovieSceneDecorationContainerObject * Container)
```

[Разбор связанной реализации](symbols-0276.md#sym-275597)

Комментарий исходника

```
Get all decorations currently on this container
```

<a id="sym-275621"></a>

## UMovieSceneDecorationContainerExtensions::FindDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneDecorationContainerExtensions.h, строка 34 · prototype

```
UE_API UObject * UMovieSceneDecorationContainerExtensions::FindDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275598)

Комментарий исходника

```
Find a decoration of a specific class on this container, or nullptr if not present
```

<a id="sym-275622"></a>

## UMovieSceneDecorationContainerExtensions::AddDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneDecorationContainerExtensions.h, строка 38 · prototype

```
UE_API UObject * UMovieSceneDecorationContainerExtensions::AddDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275599)

Комментарий исходника

```
Add a decoration by class. Returns the decoration (existing or newly created).
```

<a id="sym-275623"></a>

## UMovieSceneDecorationContainerExtensions::RemoveDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerScripting/Public/MovieSceneDecorationContainerExtensions.h, строка 42 · prototype

```
UE_API void UMovieSceneDecorationContainerExtensions::RemoveDecoration(UMovieSceneDecorationContainerObject * Container,TSubclassOf<UObject> DecorationClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275600)

Комментарий исходника

```
Remove a decoration by class
```

<a id="sym-275624"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/MovieSceneMixedControlRigModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieSceneMixedControlRig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-275625"></a>

## UE::MovieScene::FMovieSceneMixedControlRigModule::StartupModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/MovieSceneMixedControlRigModule.cpp, строка 18 · function

```
void UE::MovieScene::FMovieSceneMixedControlRigModule::StartupModule()
```

AST · строки 18–27

```
20 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration( UMovieSceneControlRigParameterTrack::StaticClass(), UMovieSceneMirroringDecoration::StaticClass())
24 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration( UMovieSceneControlRigParameterTrack::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
```

<a id="sym-275626"></a>

## UE::MovieScene::FMovieSceneMixedControlRigModule::ShutdownModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/MovieSceneMixedControlRigModule.cpp, строка 29 · function

```
void UE::MovieScene::FMovieSceneMixedControlRigModule::ShutdownModule()
```

AST · строки 29–41

```
31 Если (IMovieSceneModule::IsAvailable() && UObjectInitialized())
33   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration( UMovieSceneControlRigParameterTrack::StaticClass(), UMovieSceneMirroringDecoration::StaticClass())
37   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration( UMovieSceneControlRigParameterTrack::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
```

<a id="sym-275627"></a>

## UE::MovieScene::FControlRigMixerMutation::FControlRigMixerMutation

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 77 · function

```
UE::MovieScene::FControlRigMixerMutation::FControlRigMixerMutation(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 77–84

```
79 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
80 Записывает в TrackComponents значение FMovieSceneTracksComponentTypes::Get()
81 Записывает в AnimMixerComponents значение FAnimMixerComponentTypes::Get()
82 Записывает в ControlRigComponents значение FControlRigComponentTypes::Get()
83 Записывает в Linker значение InLinker
```

<a id="sym-275628"></a>

## UE::MovieScene::FControlRigMixerMutation::CreateMutation

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 86 · function

```
void UE::MovieScene::FControlRigMixerMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->SetAll с аргументами  { TrackComponents->Tags.AnimMixerPoseProducer, AnimMixerComponents->Priority, AnimMixerComponents->Target, AnimMixerComponents->Task, AnimMixerComponents->MixerEntry, BuiltInComponents->BoundObject, BuiltInComponents->BoundObjectKey }. Сам вызов записан как отдельная инструкция.

AST · строки 86–98

```
88 Вызывает InOutEntityComponentTypes->SetAll( { TrackComponents->Tags.AnimMixerPoseProducer, AnimMixerComponents->Priority, AnimMixerComponents->Target, AnimMixerComponents->Task, AnimMixerComponents->MixerEntry, BuiltInComponents->BoundObject, BuiltInComponents->BoundObjectKey })
```

<a id="sym-275629"></a>

## UE::MovieScene::FControlRigMixerMutation::InitializeAllocation

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 100 · function

```
void UE::MovieScene::FControlRigMixerMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 100–297

```
102 Объявляет — const int32 Num = Allocation->Num();
103 Объявляет — FEntityAllocationWriteContext WriteContext = FEntityAllocationWriteContext::NewAllocation();
104 Объявляет — TArrayView<const FMovieSceneEntityID> EntityIDs = Allocation->GetEntityIDs();
105 Объявляет — TComponentReader<FControlRigSourceData> ControlRigSourceData = Allocation->ReadComponents(ControlRigComponents->ControlRigSource);
106 Объявляет — TComponentReader<FRootInstanceHandle> RootInstanceHandles = Allocation->ReadComponents(BuiltInComponents->RootInstanceHandle);
107 Объявляет — TComponentReader<FGuid> ObjectBindingIDs = Allocation->ReadComponents(BuiltInComponents->GenericObjectBinding);
108 Объявляет — TOptionalComponentReader<FMovieSceneSequenceID> OptSequenceIDs = Allocation->TryReadComponents(BuiltInComponents->SequenceID);
109 Объявляет — TOptionalComponentReader<TObjectPtr<UMovieSceneAnimationMixerLayer>> OptMixerLayers = Allocation->TryReadComponents(AnimMixerComponents->MixerLayer);
110 Объявляет — TOptionalComponentReader<double> OptWeightAndEasing = Allocation->TryReadComponents(BuiltInComponents->WeightAndEasingResult);
112 Объявляет — TComponentWriter<TInstancedStruct<FMovieSceneMixedAnimationTarget>> OutAnimTargets = Allocation->WriteComponents(AnimMixerComponents->Target, WriteContext);
113 Объявляет — TComponentWriter<TSharedPtr<FAnimNextEvaluationTask>> OutTasks = Allocation->WriteComponents(AnimMixerComponents->Task, WriteContext);
114 Объявляет — TComponentWriter<TSharedPtr<FMovieSceneAnimMixerEntry>> OutMixerEntries = Allocation->WriteComponents(AnimMixerComponents->MixerEntry, WriteContext);
115 Объявляет — TComponentWriter<int32> OutPriorities = Allocation->WriteComponents(AnimMixerComponents->Priority, WriteContext);
117 Объявляет — TComponentWriter<UObject*> OutBoundObjects = Allocation->WriteComponents(BuiltInComponents->BoundObject, WriteContext);
118 Объявляет — TComponentWriter<FObjectKey> OutBoundObjectKeys = Allocation->WriteComponents(BuiltInComponents->BoundObjectKey, WriteContext);
120 Цикл — for (int32 Index = 0; Index < Num; ++Index)
123   Записывает в OutTasks[Index] значение nullptr
124   Записывает в OutMixerEntries[Index] значение nullptr
125   Записывает в OutBoundObjects[Index] значение nullptr
126   Записывает в OutBoundObjectKeys[Index] значение nullptr
128   Объявляет — const FControlRigSourceData& ControlRigSource = ControlRigSourceData[Index];
129   Если (ControlRigSource.Track)
133     Объявляет — FMovieSceneSequenceID SequenceID = OptSequenceIDs ? OptSequenceIDs[Index] : MovieSceneSequenceID::Root;
134     Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Linker->GetInstanceRegistry()->GetInstance(RootInstanceHandles[Index]).GetSharedPlaybackState()->FindBoundObjects(ObjectBindingIDs[Index], SequenceID);
135     Если (!BoundObjects.IsEmpty())
137       Объявляет — UObject* BoundObject = UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding(BoundObjects[0].Get());
138       Если (BoundObject)
140         Записывает в OutBoundObjects[Index] значение BoundObject
141         Записывает в OutBoundObjectKeys[Index] значение BoundObject
143         Объявляет — UWorld* GameWorld = (BoundObject && BoundObject->GetWorld() && BoundObject->GetWorld()->IsGameWorld()) ? BoundObject->GetWorld() : nullptr;
144         Объявляет — UControlRig* ControlRig = GameWorld ? ControlRigSource.Track->GetGameWorldControlRig(GameWorld, BoundObject) : ControlRigSource.Track->GetControlRig();
146         Если (ControlRig)
148           Объявляет — const bool bHasWeight = OptWeightAndEasing != nullptr;
149           Объявляет — UMovieSceneControlRigParameterTrack* Track = ControlRigSource.Track;
152           Объявляет — auto InitializeControlRigBinding = [](UControlRig* InControlRig, UObject* InBoundObject) -> bool { bool bNeedsInit = false; if (!InControlRig->GetObjectBinding()) { InControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>()); } if (InControlRig->GetObjectBinding()->GetBoundObject() != FControlRigObjectBinding::GetBindableObject(InBoundObject)) { InControlRig->GetObjectBinding()->BindToObject(InBoundObject); bNeedsInit = true; } return bNeedsInit; };
169           Объявляет — auto InitializeControlRigTask = [&ControlRigSource, GameWorld]( TSharedPtr<FAnimNextEvaluationTask>& Task, UControlRig* InControlRig, UObject* InBoundObject, bool bNeedsInit) { if (TSharedPtr<FAnimNextControlRigTask> ControlRigTask = StaticCastSharedPtr<FAnimNextControlRigTask>(Task)) { TArray<FName> SelectedControls = InControlRig->CurrentControlSelection(); ControlRigTask->Initialize(bNeedsInit); if (bNeedsInit) { if (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(FControlRigObjectBinding::GetBindableObject(InBoundObject))) { InControlRig->SetBoneInitialTransformsFromSkeletalMeshComponent(SkeletalMeshComponent, false); InControlRig->Evaluate_AnyThread(); } if (GameWorld == nullptr && InControlRig->IsA<UFKControlRig>()) { ControlRigSource.Track->ReplaceControlRig(InControlRig, true); } TArray<FName> NewSelectedControls = InControlRig->CurrentControlSelection(); if (SelectedControls != NewSelectedControls) { InControlRig->ClearControlSelection(); for (const FName& Name : SelectedControls) { InControlRig->SelectControl(Name, true); } } } } };
208           Объявляет — const FMovieSceneEntityID EntityID = EntityIDs[Index];
209           Объявляет — FEncounteredTrackTaskData* ExistingData = EncounteredTrackTasks.Find(Track);
210           Если (ExistingData)
212             Если (ExistingData->bHasWeight)
216               Записывает в OutTasks[Index] значение nullptr
218             Иначе
218               Если (bHasWeight)
222                 Вызывает EntitiesToClearTask.Add(ExistingData->EntityID)
225                 Объявляет — bool bNeedsInit = InitializeControlRigBinding(ControlRig, BoundObject);
227                 Объявляет — FAnimNextControlRigTaskParams Params;
228                 Записывает в Params.bConsumesPreviousPose значение false
229                 Записывает в Params.ControlRig значение ControlRig
231                 Записывает в OutTasks[Index] значение MakeShared<FAnimNextControlRigTask>(MoveTemp(Params))
232                 Вызывает InitializeControlRigTask(OutTasks[Index], ControlRig, BoundObject, bNeedsInit)
235                 Записывает в ExistingData->EntityID значение EntityID
236                 Записывает в ExistingData->bHasWeight значение true
238               Иначе
241                 Записывает в OutTasks[Index] значение nullptr
244           Иначе
247             Объявляет — bool bNeedsInit = InitializeControlRigBinding(ControlRig, BoundObject);
249             Объявляет — FAnimNextControlRigTaskParams Params;
250             Записывает в Params.bConsumesPreviousPose значение false
251             Записывает в Params.ControlRig значение ControlRig
253             Записывает в OutTasks[Index] значение MakeShared<FAnimNextControlRigTask>(MoveTemp(Params))
254             Вызывает InitializeControlRigTask(OutTasks[Index], ControlRig, BoundObject, bNeedsInit)
257             Объявляет — FEncounteredTrackTaskData NewData;
258             Записывает в NewData.EntityID значение EntityID
259             Записывает в NewData.bHasWeight значение bHasWeight
260             Вызывает EncounteredTrackTasks.Add(Track, NewData)
266         Если (!OptMixerLayers || !OptMixerLayers[Index])
269           Записывает в OutAnimTargets[Index] значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()
275           Объявляет — const int32 HighPriority = 1000000;
276           Записывает в OutPriorities[Index] значение 1 + (HighPriority - ControlRigSource.Track->GetPriorityOrder())
282         Объявляет — const bool bIsAbsoluteBlend = ControlRigSource.Section.IsValid() && ControlRigSource.Section->GetBlendType() == EMovieSceneBlendType::Absolute;
283         Если (!bIsAbsoluteBlend)
285           Объявляет — const FMovieSceneEntityID EntityID = EntityIDs[Index];
286           Вызывает EntitiesToAddSkipPoseWeight.Add(EntityID)
289         Если (OutTasks[Index])
291           Вызывает EntitiesToAddPreBakeRootMotion.Add(EntityIDs[Index])
```

<a id="sym-275630"></a>

## UE::MovieScene::FControlRigMixerMutation::InitializeAllocation::__anon0e7288700102

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 153 · function

```
bool UE::MovieScene::FControlRigMixerMutation::InitializeAllocation::__anon0e7288700102(UControlRig* InControlRig, UObject* InBoundObject)
```

Лямбда AST · строки 153–166

```
152 Захват лямбды — []
154 Объявляет — bool bNeedsInit = false;
155 Если (!InControlRig->GetObjectBinding())
157   Вызывает InControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
160 Если (InControlRig->GetObjectBinding()->GetBoundObject() != FControlRigObjectBinding::GetBindableObject(InBoundObject))
162   Вызывает InControlRig->GetObjectBinding()->BindToObject(InBoundObject)
163   Записывает в bNeedsInit значение true
165 Возвращает bNeedsInit
```

<a id="sym-275631"></a>

## UE::MovieScene::FControlRigMixerMutation::InitializeAllocation::__anon0e7288700202

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 174 · function

```
UE::MovieScene::FControlRigMixerMutation::InitializeAllocation::__anon0e7288700202( TSharedPtr<FAnimNextEvaluationTask>& Task, UControlRig* InControlRig, UObject* InBoundObject, bool bNeedsInit)
```

Лямбда AST · строки 174–205

```
169 Захват лямбды — [&ControlRigSource, GameWorld]
175 Если (TSharedPtr<FAnimNextControlRigTask> ControlRigTask = StaticCastSharedPtr<FAnimNextControlRigTask>(Task))
177   Объявляет — TArray<FName> SelectedControls = InControlRig->CurrentControlSelection();
179   Вызывает ControlRigTask->Initialize(bNeedsInit)
181   Если (bNeedsInit)
183     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(FControlRigObjectBinding::GetBindableObject(InBoundObject)))
185       Вызывает InControlRig->SetBoneInitialTransformsFromSkeletalMeshComponent(SkeletalMeshComponent, false)
186       Вызывает InControlRig->Evaluate_AnyThread()
189     Если (GameWorld == nullptr && InControlRig->IsA<UFKControlRig>())
191       Вызывает ControlRigSource.Track->ReplaceControlRig(InControlRig, true)
194     Объявляет — TArray<FName> NewSelectedControls = InControlRig->CurrentControlSelection();
195     Если (SelectedControls != NewSelectedControls)
197       Вызывает InControlRig->ClearControlSelection()
198       Перебор — for (const FName& Name : SelectedControls)
200         Вызывает InControlRig->SelectControl(Name, true)
```

<a id="sym-275632"></a>

## UE::MovieScene::FUpdateBaseControlRigs::FUpdateBaseControlRigs

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 307 · function

```
UE::MovieScene::FUpdateBaseControlRigs::FUpdateBaseControlRigs(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 307–310

```
308 Инициализирует — : InstanceRegistry(InLinker->GetInstanceRegistry())
309 Пустое тело функции.
```

<a id="sym-275633"></a>

## UE::MovieScene::FUpdateBaseControlRigs::ForEachEntity

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 312 · function

```
void UE::MovieScene::FUpdateBaseControlRigs::ForEachEntity(const FInstanceHandle & InstanceHandle,UObject * BoundObject,const FControlRigSourceData & ControlRigSource,TSharedPtr<FAnimNextEvaluationTask> & EvalTask) const
```

AST · строки 312–359

```
318 Если (BoundObject)
320   Объявляет — UWorld* GameWorld = (BoundObject && BoundObject->GetWorld() && BoundObject->GetWorld()->IsGameWorld()) ? BoundObject->GetWorld() : nullptr;
321   Объявляет — UMovieSceneControlRigParameterTrack* Track = ControlRigSource.Track;
323   Если (Track == nullptr)
325     Завершает вызов без значения
328   Объявляет — UControlRig* ControlRig = GameWorld ? Track->GetGameWorldControlRig(GameWorld, BoundObject) : Track->GetControlRig();
330   Если (ControlRig == nullptr)
332     Завершает вызов без значения
335   Объявляет — UObject* ControlRigBoundObject = ControlRig->GetObjectBinding() != nullptr ? ControlRig->GetObjectBinding()->GetBoundObject() : nullptr;
336   Если (!ControlRigBoundObject)
338     Завершает вызов без значения
341   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ControlRigBoundObject))
344     Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle);
345     Объявляет — const FMovieSceneContext& Context = SequenceInstance.GetContext();
347     Если (TSharedPtr<FAnimNextControlRigTask> ControlRigTask = StaticCastSharedPtr<FAnimNextControlRigTask>(EvalTask))
349       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
350         Вызывает ControlRigTask->SetComponentTransform(SkeletalMeshComponent->GetComponentTransform())
352       Если (ControlRigTask->GetControlRig())
354         Вызывает ControlRigTask->GetControlRig()->SetDeltaTime(Context.GetFrameRate().AsSeconds(Context.GetDelta()))
```

<a id="sym-275634"></a>

## UMovieSceneMixedControlRigSystem::UMovieSceneMixedControlRigSystem

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 365 · function

```
UMovieSceneMixedControlRigSystem::UMovieSceneMixedControlRigSystem(const FObjectInitializer & ObjInit)
```

AST · строки 365–393

```
366 Инициализирует — : Super(ObjInit)
368 Объявляет — using namespace UE::MovieScene;
370 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
371 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
372 Объявляет — FControlRigComponentTypes* ControlRigComponents = FControlRigComponentTypes::Get();
374 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
375 Записывает в RelevantComponent значение ControlRigComponents->BaseControlRigEvalData
377 Если (HasAnyFlags(RF_ClassDefaultObject))
379   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
381   Вызывает DefineComponentConsumer(GetClass(), ControlRigComponents->BaseControlRigEvalData)
382   Вызывает DefineComponentConsumer(GetClass(), ControlRigComponents->ControlRigSource)
384   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneControlRigParameterEvaluatorSystem::StaticClass())
386   Вызывает DefineComponentProducer(GetClass(), TrackComponents->Tags.AnimMixerPoseProducer)
388   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Task)
389   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Target)
390   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Priority)
```

<a id="sym-275635"></a>

## UMovieSceneMixedControlRigSystem::OnRun

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 395 · function

```
void UMovieSceneMixedControlRigSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 395–453

```
397 Объявляет — using namespace UE::MovieScene;
399 Если (!GMovieSceneControlRigAnimMixerEnabled)
401   Завершает вызов без значения
404 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
405 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
406 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
407 Объявляет — FControlRigComponentTypes* ControlRigComponents = FControlRigComponentTypes::Get();
408 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
410 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
412   Объявляет — FEntityComponentFilter Filter;
413   Вызывает Filter.All({ BuiltInComponents->RootInstanceHandle, ControlRigComponents->BaseControlRigEvalData, BuiltInComponents->Tags.NeedsLink })
414   Вызывает Filter.None({ BuiltInComponents->Tags.Ignored })
417   Объявляет — FControlRigMixerMutation ControlRigMixerMutation(Linker);
418   Вызывает Linker->EntityManager.MutateAll(Filter, ControlRigMixerMutation)
421   Если (ControlRigMixerMutation.EntitiesToClearTask.Num() > 0)
423     Объявляет — TSet<FMovieSceneEntityID> EntitiesToClear(ControlRigMixerMutation.EntitiesToClearTask);
425     Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(AnimMixerComponents->Task) .FilterAll({ TrackComponents->Tags.AnimMixerPoseProducer }) .Iterate_PerEntity(&Linker->EntityManager, [&EntitiesToClear](FMovieSceneEntityID EntityID, TSharedPtr<FAnimNextEvaluationTask>& Task) { if (EntitiesToClear.Contains(EntityID)) { Task = nullptr; } })
441   Перебор — for (const FMovieSceneEntityID& EntityID : ControlRigMixerMutation.EntitiesToAddSkipPoseWeight)
443     Вызывает Linker->EntityManager.AddComponent(EntityID, AnimMixerComponents->Tags.SkipPoseWeight)
448   Перебор — for (const FMovieSceneEntityID& EntityID : ControlRigMixerMutation.EntitiesToAddPreBakeRootMotion)
450     Вызывает Linker->EntityManager.AddComponent(EntityID, AnimMixerComponents->Tags.PreBakeRootMotion)
```

<a id="sym-275636"></a>

## UMovieSceneMixedControlRigSystem::OnRun::__anon0e7288700302

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 431 · function

```
UMovieSceneMixedControlRigSystem::OnRun::__anon0e7288700302(FMovieSceneEntityID EntityID, TSharedPtr<FAnimNextEvaluationTask>& Task)
```

Лямбда AST · строки 431–436

```
430 Захват лямбды — [&EntitiesToClear]
432 Если (EntitiesToClear.Contains(EntityID))
434   Записывает в Task значение nullptr
```

<a id="sym-275637"></a>

## UMovieSceneMixedControlRigSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Private/Systems/MovieSceneMixedControlRigSystem.cpp, строка 455 · function

```
void UMovieSceneMixedControlRigSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 455–478

```
457 Объявляет — using namespace UE::MovieScene;
459 Если (!GMovieSceneControlRigAnimMixerEnabled)
461   Завершает вызов без значения
464 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
465 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
466 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
467 Объявляет — FControlRigComponentTypes* ControlRigComponents = FControlRigComponentTypes::Get();
470 Объявляет — FTaskID UpdateTask = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BoundObject) .Read(ControlRigComponents->ControlRigSource) .Write(AnimMixerComponents->Task) .FilterAll({ TrackComponents->Tags.AnimMixerPoseProducer, ControlRigComponents->BaseControlRigEvalData }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .Schedule_PerEntity<FUpdateBaseControlRigs>(&Linker->EntityManager, TaskScheduler, Linker);
```

<a id="sym-275638"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/MovieSceneMixedControlRigModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieSceneMixedControlRig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-275639"></a>

## UE::MovieScene::FMovieSceneMixedControlRigModule::StartupModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/MovieSceneMixedControlRigModule.h, строка 16 · prototype

```
void UE::MovieScene::FMovieSceneMixedControlRigModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275625)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-275640"></a>

## UE::MovieScene::FMovieSceneMixedControlRigModule::ShutdownModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/MovieSceneMixedControlRigModule.h, строка 17 · prototype

```
void UE::MovieScene::FMovieSceneMixedControlRigModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275626)

<a id="sym-275641"></a>

## UMovieSceneMixedControlRigSystem::UMovieSceneMixedControlRigSystem

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/Systems/MovieSceneMixedControlRigSystem.h, строка 17 · prototype

```
UMovieSceneMixedControlRigSystem::UMovieSceneMixedControlRigSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0276.md#sym-275634)

<a id="sym-275642"></a>

## UMovieSceneMixedControlRigSystem::OnRun

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/Systems/MovieSceneMixedControlRigSystem.h, строка 21 · prototype

```
void UMovieSceneMixedControlRigSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0276.md#sym-275635)

<a id="sym-275643"></a>

## UMovieSceneMixedControlRigSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRig/Public/Systems/MovieSceneMixedControlRigSystem.h, строка 22 · prototype

```
void UMovieSceneMixedControlRigSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0276.md#sym-275637)

<a id="sym-275644"></a>

## FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MixedControlRigBakeProvider.cpp, строка 11 · function

```
void FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection(FMenuBuilder & MenuBuilder,const FAnimMixerBakeMenuParams & Params)
```

AST · строки 11–92

```
15 Если (!Params.Skeleton || !Params.bFilterAssetBySkeleton)
17   Завершает вызов без значения
21 Объявляет — TFunction<UMovieSceneControlRigParameterTrack*(UMovieScene*)> CRTrackFactory = [ChildTrackFactory = Params.ChildTrackFactory](UMovieScene* MovieScene) -> UMovieSceneControlRigParameterTrack* { UMovieSceneTrack* Track = ChildTrackFactory(MovieScene, UMovieSceneControlRigParameterTrack::StaticClass()); return Cast<UMovieSceneControlRigParameterTrack>(Track); };
31 Объявляет — TSharedPtr<ISequencer> SequencerShared = Params.Sequencer;
32 Объявляет — TFunction<void(UMovieSceneTrack*, UObject*, bool)> CallerOnComplete = Params.OnComplete;
34 Объявляет — TFunction<void(const UE::ControlRig::FBakeToControlRigResult&)> CROnComplete = [SequencerShared, CallerOnComplete](const UE::ControlRig::FBakeToControlRigResult& Result) { if (Result.bSuccess && Result.ControlRig && SequencerShared) { // Activate ControlRig edit mode and add the baked rig FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>( GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)); if (!ControlRigEditMode) { GLevelEditorModeTools().ActivateMode(FControlRigEditMode::ModeName); ControlRigEditMode = static_cast<FControlRigEditMode*>( GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)); } if (ControlRigEditMode) { ControlRigEditMode->AddControlRigObject(Result.ControlRig, SequencerShared); } } // Call the caller's generic completion handler if (CallerOnComplete) { CallerOnComplete(Result.Track, Result.ControlRig, Result.bSuccess); } };
62 Объявляет — UE::ControlRig::FPopulateAnimSequenceDelegate PopulateDelegate;
63 Вызывает PopulateDelegate.BindLambda( [PopulateFn = Params.PopulateAnimSequence] (UAnimSequence* AnimSeq, UAnimSeqExportOption* Opts, USkeletalMeshComponent* Mesh) -> bool { return PopulateFn.Execute(AnimSeq, Opts, Mesh); })
71 Объявляет — FText SubmenuLabelOverride;
72 Если (!Params.EntryLabelVerb.IsEmpty())
74   Записывает в SubmenuLabelOverride значение FText::Format( NSLOCTEXT("MixedControlRigBakeProvider", "BakeToControlRigFmt", "{0} to Control Rig"), Params.EntryLabelVerb)
80 Вызывает UE::ControlRig::BuildBakeToControlRigMenu( MenuBuilder, Params.Skeleton, *Params.bFilterAssetBySkeleton, PopulateDelegate, Params.Sequencer, Params.ObjectBinding, Params.BoundObject, Params.SkelMeshComp, CRTrackFactory, CROnComplete, SubmenuLabelOverride)
```

<a id="sym-275645"></a>

## FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0102

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MixedControlRigBakeProvider.cpp, строка 23 · function

```
UMovieSceneControlRigParameterTrack * FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0102(UMovieScene* MovieScene)
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [ChildTrackFactory = Params.ChildTrackFactory]
24 Объявляет — UMovieSceneTrack* Track = ChildTrackFactory(MovieScene, UMovieSceneControlRigParameterTrack::StaticClass());
25 Возвращает Cast<UMovieSceneControlRigParameterTrack>(Track)
```

<a id="sym-275646"></a>

## FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0202

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MixedControlRigBakeProvider.cpp, строка 36 · function

```
FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0202(const UE::ControlRig::FBakeToControlRigResult& Result)
```

Лямбда AST · строки 36–59

```
35 Захват лямбды — [SequencerShared, CallerOnComplete]
37 Если (Result.bSuccess && Result.ControlRig && SequencerShared)
40   Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>( GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
42   Если (!ControlRigEditMode)
44     Вызывает GLevelEditorModeTools().ActivateMode(FControlRigEditMode::ModeName)
45     Записывает в ControlRigEditMode значение static_cast<FControlRigEditMode*>( GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName))
48   Если (ControlRigEditMode)
50     Вызывает ControlRigEditMode->AddControlRigObject(Result.ControlRig, SequencerShared)
55 Если (CallerOnComplete)
57   Вызывает CallerOnComplete(Result.Track, Result.ControlRig, Result.bSuccess)
```

<a id="sym-275647"></a>

## FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0302

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MixedControlRigBakeProvider.cpp, строка 66 · function

```
bool FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection::__anonf9d91efb0302(UAnimSequence* AnimSeq, UAnimSeqExportOption* Opts, USkeletalMeshComponent* Mesh)
```

Лямбда AST · строки 66–68

```
64 Захват лямбды — [PopulateFn = Params.PopulateAnimSequence]
67 Возвращает PopulateFn.Execute(AnimSeq, Opts, Mesh)
```

<a id="sym-275648"></a>

## FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MixedControlRigBakeProvider.h, строка 15 · prototype

```
void FMixedControlRigBakeProvider::BuildBakeToControlRigMenuSection(FMenuBuilder & MenuBuilder,const FAnimMixerBakeMenuParams & Params)
```

[Разбор связанной реализации](symbols-0276.md#sym-275644)

<a id="sym-275649"></a>

## UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.cpp, строка 17 · function

```
UObject * UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer(const UMovieSceneEntitySystemLinker * Linker,const UObject * EditingContext) const
```

AST · строки 17–43

```
21 Объявляет — const UControlRig* ControlRig = Cast<UControlRig>(EditingContext);
22 Если (!ControlRig || !Linker)
24   Возвращает nullptr
27 Объявляет — const UMovieSceneAnimMixerSystem* MixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
28 Если (!MixerSystem)
30   Возвращает nullptr
33 Возвращает MixerSystem->FindMixerLayer([ControlRig](UMovieSceneAnimationMixerLayer* Layer) -> bool { if (!Layer || !Layer->HasChildTrack()) { return false; } const UMovieSceneControlRigParameterTrack* CRTrack = Cast<UMovieSceneControlRigParameterTrack>(Layer->GetChildTrack()); return CRTrack && CRTrack->GetControlRig() == ControlRig; })
```

<a id="sym-275650"></a>

## UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer::__anon9ba529d80102

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.cpp, строка 34 · function

```
bool UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer::__anon9ba529d80102(UMovieSceneAnimationMixerLayer* Layer)
```

Лямбда AST · строки 34–42

```
33 Захват лямбды — [ControlRig]
35 Если (!Layer || !Layer->HasChildTrack())
37   Возвращает false
39 Объявляет — const UMovieSceneControlRigParameterTrack* CRTrack = Cast<UMovieSceneControlRigParameterTrack>(Layer->GetChildTrack());
41 Возвращает CRTrack && CRTrack->GetControlRig() == ControlRig
```

<a id="sym-275651"></a>

## UE::MovieScene::FMovieSceneMixedControlRigEditorModule::StartupModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.cpp, строка 45 · function

```
void UE::MovieScene::FMovieSceneMixedControlRigEditorModule::StartupModule()
```

AST · строки 45–54

```
47 Вызывает IModularFeatures::Get().RegisterModularFeature( IMovieSceneEditingContextLayerResolver::GetModularFeatureName(), &LayerResolver)
51 Записывает в BakeProvider значение MakeUnique<FMixedControlRigBakeProvider>()
52 Вызывает IModularFeatures::Get().RegisterModularFeature( IMovieSceneAnimMixerBakeProvider::GetModularFeatureName(), BakeProvider.Get())
```

<a id="sym-275652"></a>

## UE::MovieScene::FMovieSceneMixedControlRigEditorModule::ShutdownModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.cpp, строка 56 · function

```
void UE::MovieScene::FMovieSceneMixedControlRigEditorModule::ShutdownModule()
```

AST · строки 56–67

```
58 Если (BakeProvider)
60   Вызывает IModularFeatures::Get().UnregisterModularFeature( IMovieSceneAnimMixerBakeProvider::GetModularFeatureName(), BakeProvider.Get())
64 Вызывает IModularFeatures::Get().UnregisterModularFeature( IMovieSceneEditingContextLayerResolver::GetModularFeatureName(), &LayerResolver)
```

<a id="sym-275653"></a>

## UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.h, строка 17 · prototype

```
UObject * UE::MovieScene::FMixedControlRigLayerResolver::ResolveEditingContextToMixerLayer(const UMovieSceneEntitySystemLinker * Linker,const UObject * EditingContext) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275649)

<a id="sym-275654"></a>

## UE::MovieScene::FMovieSceneMixedControlRigEditorModule::StartupModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.h, строка 25 · prototype

```
void UE::MovieScene::FMovieSceneMixedControlRigEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275651)

<a id="sym-275655"></a>

## UE::MovieScene::FMovieSceneMixedControlRigEditorModule::ShutdownModule

Plugins/Experimental/MovieSceneMixedControlRig/Source/MovieSceneMixedControlRigEditor/Private/MovieSceneMixedControlRigEditorModule.h, строка 26 · prototype

```
void UE::MovieScene::FMovieSceneMixedControlRigEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275652)

<a id="sym-275656"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksModule::StartupModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/MovieScenePoseSearchTracksModule.cpp, строка 18 · function

```
void UE::MovieScene::FMovieScenePoseSearchTracksModule::StartupModule()
```

AST · строки 18–21

```
20 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneStitchAnimSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
```

<a id="sym-275657"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksModule::ShutdownModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/MovieScenePoseSearchTracksModule.cpp, строка 23 · function

```
void UE::MovieScene::FMovieScenePoseSearchTracksModule::ShutdownModule()
```

AST · строки 23–29

```
25 Если (IMovieSceneModule::IsAvailable() && UObjectInitialized())
27   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneStitchAnimSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
```

<a id="sym-275658"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksModule::StartupModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/MovieScenePoseSearchTracksModule.h, строка 21 · prototype

```
void UE::MovieScene::FMovieScenePoseSearchTracksModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275656)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-275659"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksModule::ShutdownModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/MovieScenePoseSearchTracksModule.h, строка 22 · prototype

```
void UE::MovieScene::FMovieScenePoseSearchTracksModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275657)

<a id="sym-275660"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::Get

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/PoseSearchTracksComponentTypes.cpp, строка 13 · function

```
FPoseSearchTracksComponentTypes * UE::MovieScene::FPoseSearchTracksComponentTypes::Get()
```

AST · строки 13–21

```
15 Если (!GPoseSearchTracksComponentTypes.IsValid())
17   Вызывает check(!GPoseSearchTracksComponentTypesDestroyed)
18   Вызывает GPoseSearchTracksComponentTypes.Reset(new FPoseSearchTracksComponentTypes)
20 Возвращает GPoseSearchTracksComponentTypes.Get()
```

<a id="sym-275661"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::Destroy

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/PoseSearchTracksComponentTypes.cpp, строка 23 · function

```
void UE::MovieScene::FPoseSearchTracksComponentTypes::Destroy()
```

AST · строки 23–27

```
25 Вызывает GPoseSearchTracksComponentTypes.Reset()
26 Записывает в GPoseSearchTracksComponentTypesDestroyed значение true
```

<a id="sym-275662"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::FPoseSearchTracksComponentTypes

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/PoseSearchTracksComponentTypes.cpp, строка 29 · function

```
UE::MovieScene::FPoseSearchTracksComponentTypes::FPoseSearchTracksComponentTypes()
```

AST · строки 29–37

```
31 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
33 Вызывает ComponentRegistry->NewComponentType(&StitchAnim, TEXT("Stitch Animation"))
35 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(StitchAnim)
```

<a id="sym-275663"></a>

## UE::MovieScene::FOverridePoseHistory::GetTrajectory

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 41 · function

```
const FTransformTrajectory & UE::MovieScene::FOverridePoseHistory::GetTrajectory() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Trajectory
```

<a id="sym-275664"></a>

## UE::MovieScene::FOverridePoseHistory::SetTrajectory

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 46 · function

```
void UE::MovieScene::FOverridePoseHistory::SetTrajectory(const FTransformTrajectory & InTrajectory,float InTrajectorySpeedMultiplier=1.f)
```

Выполняет присваивание Trajectory из InTrajectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в Trajectory значение InTrajectory
```

<a id="sym-275665"></a>

## FMovieSceneStitchAnimEvaluationTask::Execute

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 55 · function

```
void FMovieSceneStitchAnimEvaluationTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 55–304

```
57 Объявляет — using namespace UE::UAF;
58 Объявляет — using namespace UE::MovieScene;
59 Объявляет — using namespace UE::PoseSearch;
60 Объявляет — using namespace UE::Anim;
62 Если (VM.GetActiveNamedSet())
65   Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
66   Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
68   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
69   Завершает вызов без значения
72 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
77 Объявляет — const IPoseHistory* PoseHistory = nullptr;
78 Если (const TUniquePtr<FPoseHistoryEvaluationHelper>* PoseHistoryEvalHelper = VM.PeekValue<TUniquePtr<FPoseHistoryEvaluationHelper>>(POSEHISTORY_STACK_NAME, 0))
80   Записывает в PoseHistory значение (*PoseHistoryEvalHelper)->PoseHistoryPtr.Get()
83 Объявляет — const UObject* AnimContext = ContextObject.Get();
84 Объявляет — const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext);
85 Если (PoseHistory == nullptr && AnimInstance != nullptr && !StitchData.OverridePoseHistoryTag.IsNone())
87   Если (const FAnimNode_PoseSearchHistoryCollector_Base* PoseHistoryNode = UPoseSearchLibrary::FindPoseHistoryNode(StitchData.OverridePoseHistoryTag, AnimInstance))
89     Записывает в PoseHistory значение PoseHistoryNode->GetPoseHistoryPtr()
94 Если (!MatchedAsset)
96   Если (PoseHistory && StitchData.StitchDatabase && StitchData.TargetPoseAsset)
104     Объявляет — FOverridePoseHistory OverridePoseHistory;
105     Вызывает OverridePoseHistory.Init(PoseHistory)
109     Объявляет — const TArray<FTransformTrajectorySample>& TrajectorySamples = PoseHistory->GetTrajectory().Samples;
110     Вызывает OverridePoseHistory.Trajectory.Samples.Reserve(TrajectorySamples.Num())
111     Перебор — for (const FTransformTrajectorySample& TrajectorySample : TrajectorySamples)
115       Если (TrajectorySample.TimeInSeconds > 0.f)
117         Выходит из ближайшего цикла или switch — break;
120       Вызывает OverridePoseHistory.Trajectory.Samples.Add(TrajectorySample)
124     Объявляет — FTransformTrajectorySample FutureTrajectorySample;
126     Объявляет — const FTransform MeshTargetTransform = MeshToActorTransform * StitchData.TargetTransform;
127     Записывает в FutureTrajectorySample.Position значение MeshTargetTransform.GetLocation()
128     Записывает в FutureTrajectorySample.Facing значение MeshTargetTransform.GetRotation()
129     Записывает в FutureTrajectorySample.TimeInSeconds значение TimeToTarget
130     Вызывает OverridePoseHistory.Trajectory.Samples.Add(FutureTrajectorySample)
134     Вызывает OverridePoseHistory.ExtractAndAddFuturePoses(StitchData.TargetPoseAsset, StitchData.TargetAnimationTimeSeconds, FiniteDelta, FVector::ZeroVector, TimeToTarget, nullptr, true)
136     Записывает в PoseHistory значение &OverridePoseHistory
138     Объявляет — FPoseSearchContinuingProperties ContinuingProperties;
142     Объявляет — const UObject* StitchDatabaseObj = StitchData.StitchDatabase.Get();
143     Объявляет — FSearchResults_Single SearchResults;
144     Вызывает UPoseSearchLibrary::MotionMatch(MakeArrayView(&AnimContext, 1), MakeArrayView(&DefaultRole, 1), MakeArrayView(&PoseHistory, 1), MakeArrayView(&StitchDatabaseObj, 1), ContinuingProperties, TimeToTarget, FPoseSearchEvent(), SearchResults)
147     Объявляет — const FSearchResult SearchResult = SearchResults.GetBestResult();
148     Если (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset())
150       Объявляет — const UPoseSearchDatabase* Database = SearchResult.Database.Get();
151       Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = Database->GetDatabaseAnimationAsset(SearchIndexAsset->GetSourceAssetIdx()))
153         Записывает в MatchedAsset значение Cast<UAnimationAsset>(DatabaseAnimationAssetBase->GetAnimationAsset())
154         Записывает в MatchedAssetTime значение SearchResult.GetAssetTime()
160         Записывает в MatchedAssetActualIntervalTime значение TimeToTarget
161         Если (StitchData.TargetPoseAsset)
163           Если (const UPoseSearchFeatureChannel_PermutationTime* PermutationTimeChannel = Database->Schema->FindFirstChannelOfType<UPoseSearchFeatureChannel_PermutationTime>())
165             Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
166             Если (!SearchIndex.IsValuesEmpty())
168               Объявляет — TConstArrayView<float> ResultData = Database->GetSearchIndex().GetPoseValues(SearchResult.PoseIdx);
169               Записывает в MatchedAssetActualIntervalTime значение PermutationTimeChannel->GetPermutationTime(ResultData)
178 Если (!MatchedAsset)
180   Объявляет — constexpr bool bIsAdditive = false;
181   Объявляет — FKeyframeState ReferenceKeyframe = VM.MakeReferenceKeyframe(bIsAdditive);
182   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(ReferenceKeyframe)))
183   Завершает вызов без значения
186 Объявляет — FKeyframeState Keyframe = VM.MakeUninitializedKeyframe(false);
189 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(MatchedAsset);
190 Если (!AnimSequence)
192   Объявляет — constexpr bool bIsAdditive = false;
193   Объявляет — FKeyframeState ReferenceKeyframe = VM.MakeReferenceKeyframe(bIsAdditive);
194   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(ReferenceKeyframe)))
195   Завершает вызов без значения
199 Объявляет — const float TotalTime = TimeToTarget + CurrentTime - InitialTime;
200 Объявляет — float CurrentBlendWeight = 1.f;
201 Объявляет — float PreviousBlendWeight = 1.f;
202 Если (TotalTime > UE_SMALL_NUMBER)
204   Записывает в CurrentBlendWeight значение (CurrentTime - InitialTime) / TotalTime
205   Записывает в PreviousBlendWeight значение (PreviousTime - InitialTime) / TotalTime
208 Объявляет — const float AnimationTime = MatchedAssetTime + CurrentBlendWeight * MatchedAssetActualIntervalTime;
209 Объявляет — const float PreviousAnimationTime = MatchedAssetTime + PreviousBlendWeight * MatchedAssetActualIntervalTime;
210 Объявляет — const float AnimationTargetTime = MatchedAssetTime + MatchedAssetActualIntervalTime;
213 Объявляет — const FTransform AnimSpaceInitial = AnimSequence->ExtractRootTrackTransform(FAnimExtractContext((double)MatchedAssetTime), nullptr);
214 Объявляет — const FTransform AnimSpaceCurrent = AnimSequence->ExtractRootTrackTransform(FAnimExtractContext((double)AnimationTime), nullptr);
215 Объявляет — const FTransform AnimSpaceTarget = AnimSequence->ExtractRootTrackTransform(FAnimExtractContext((double)AnimationTargetTime), nullptr);
218 Объявляет — const FTransform InitialToTarget = AnimSpaceTarget.GetRelativeTransform(AnimSpaceInitial);
219 Объявляет — const FTransform InitialToCurrent = AnimSpaceCurrent.GetRelativeTransform(AnimSpaceInitial);
222 Объявляет — const FTransform InitialMeshTransform = MeshToActorTransform * InitialRootTransform;
224 Объявляет — const FTransform FinalMeshTransform = MeshToActorTransform * StitchData.TargetTransform;
226 Объявляет — const FTransform FinalAnimationTransform = InitialToTarget * InitialMeshTransform;
228 Объявляет — const FTransform CurrentAnimationTransform = InitialToCurrent * InitialMeshTransform;
231 Объявляет — const FTransform AlignmentError = FinalMeshTransform.GetRelativeTransform(FinalAnimationTransform);
233 Объявляет — FTransform BlendedAlignmentError;
234 Вызывает BlendedAlignmentError.Blend(FTransform::Identity, AlignmentError, CurrentBlendWeight)
236 Объявляет — const FTransform CurrentMeshTransform = BlendedAlignmentError * CurrentAnimationTransform;
238 Объявляет — const FTransform CurrentRootTransform = MeshToActorTransform.GetRelativeTransformReverse(CurrentMeshTransform);
240 Объявляет — FDeltaTimeRecord DeltaTime;
241 Вызывает DeltaTime.Set(PreviousAnimationTime, AnimationTime-PreviousAnimationTime)
242 Объявляет — const FAnimExtractContext ExtractionContext((double)AnimationTime, false, DeltaTime, false);
243 Объявляет — const bool bUseRawData = FDecompressionTools::ShouldUseRawData(AnimSequence, ExtractionContext);
245 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
247   Вызывает FDecompressionTools::GetAnimationPose(AnimSequence, ExtractionContext, Keyframe.Pose, bUseRawData)
252   Объявляет — const int32 RootIndex = Keyframe.Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
253   Если (RootIndex != INDEX_NONE)
255     Записывает в Keyframe.Pose.LocalTransformsView[RootIndex] значение CurrentMeshTransform
259 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
261   Вызывает FDecompressionTools::GetAnimationCurves(AnimSequence, ExtractionContext, Keyframe.Curves, bUseRawData)
264 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
266   Вызывает FDecompressionTools::GetAnimationAttributes(AnimSequence, ExtractionContext, Keyframe.Pose.GetRefPose(), Keyframe.Attributes, bUseRawData)
269 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
271   Если (StitchData.bAuthoritativeRootMotion)
273     Объявляет — FIntegerAnimationAttribute* RootMotionIsAuthoritativeAttribute = Keyframe.Attributes.FindOrAdd<FIntegerAnimationAttribute>(AnimMixerComponents->RootTransformIsAuthoritativeAttributeId);
274     Записывает в RootMotionIsAuthoritativeAttribute->Value значение 1
278 Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
280 Ветка препроцессора — #if ENABLE_VISUAL_LOG
281   Если (FVisualLogger::IsRecording())
283     Объявляет — static const TCHAR* LogName = TEXT("MovieSceneStitchAnimSection");
286     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, InitialRootTransform.GetLocation(), FVector::UpVector, 10.f, FColorList::Blue, TEXT(""))
287     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, CurrentRootTransform.GetLocation(), FVector::UpVector, 10.f, FColorList::Blue, TEXT(""))
288     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, StitchData.TargetTransform.GetLocation(), FVector::UpVector, 10.f, FColorList::Blue, TEXT(""))
289     Вызывает UE_VLOG_SEGMENT(ContextObject.Get(), LogName, Display, InitialRootTransform.GetLocation(), StitchData.TargetTransform.GetLocation(), FColorList::Blue, TEXT(""))
292     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, InitialMeshTransform.GetLocation(), FVector::UpVector, 15.f, FColorList::Green, TEXT(""))
293     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, CurrentAnimationTransform.GetLocation(), FVector::UpVector, 15.f, FColorList::Green, TEXT(""))
294     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, FinalAnimationTransform.GetLocation(), FVector::UpVector, 15.f, FColorList::Green, TEXT(""))
295     Вызывает UE_VLOG_SEGMENT(ContextObject.Get(), LogName, Display, InitialMeshTransform.GetLocation(), FinalAnimationTransform.GetLocation(), FColorList::Green, TEXT(""))
298     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, InitialMeshTransform.GetLocation(), FVector::UpVector, 18.f, FColorList::Black, TEXT(""))
299     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, CurrentMeshTransform.GetLocation(), FVector::UpVector, 18.f, FColorList::Black, TEXT(""))
300     Вызывает UE_VLOG_CIRCLE(ContextObject.Get(), LogName, Display, FinalMeshTransform.GetLocation(), FVector::UpVector, 18.f, FColorList::Black, TEXT(""))
301     Вызывает UE_VLOG_SEGMENT(ContextObject.Get(), LogName, Display, InitialMeshTransform.GetLocation(), FinalMeshTransform.GetLocation(), FColorList::Black, TEXT(""))
```

<a id="sym-275666"></a>

## UMovieSceneStitchAnimSection::UMovieSceneStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 306 · function

```
UMovieSceneStitchAnimSection::UMovieSceneStitchAnimSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 306–325

```
307 Инициализирует — : Super(ObjectInitializer)
309 Записывает в BlendType значение EMovieSceneBlendType::Absolute
311 Вызывает Weight.SetDefault(1.f)
313 Объявляет — UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>();
315 Если (UMovieScene* MovieScene = OuterSequence ? OuterSequence->GetMovieScene() : nullptr)
317   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
318   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
320   Объявляет — FFrameTime EndTime = ConvertFrameTime(FFrameTime(5), DisplayRate, TickResolution);
322   Записывает в SectionRange.Value значение TRange<FFrameNumber>(FFrameNumber(0), EndTime.FrameNumber)
```

<a id="sym-275667"></a>

## UMovieSceneStitchAnimSection::CacheChannelProxy

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 327 · function

```
EMovieSceneChannelProxyType UMovieSceneStitchAnimSection::CacheChannelProxy()
```

AST · строки 327–346

```
329 Объявляет — FMovieSceneChannelProxyData Channels;
331 Ветка препроцессора — #if WITH_EDITOR
333   Объявляет — static FMovieSceneChannelMetaData MetaData("Weight", LOCTEXT("WeightChannelName", "Weight"));
334   Записывает в MetaData.bCanCollapseToTrack значение false
336   Вызывает Channels.Add(Weight, MetaData, TMovieSceneExternalValue<float>())
338   Ветка препроцессора — #else
340     Вызывает Channels.Add(Weight)
344 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
345 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-275668"></a>

## UMovieSceneStitchAnimSection::GetTotalWeightValue

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 348 · function

```
float UMovieSceneStitchAnimSection::GetTotalWeightValue(FFrameTime InTime) const
```

AST · строки 348–353

```
350 Объявляет — float ManualWeight = 1.f;
351 Вызывает Weight.Evaluate(InTime, ManualWeight)
352 Возвращает ManualWeight * EvaluateEasing(InTime)
```

<a id="sym-275669"></a>

## UMovieSceneStitchAnimSection::GetSourceObject

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 355 · function

```
UObject * UMovieSceneStitchAnimSection::GetSourceObject() const
```

AST · строки 355–358

```
357 Возвращает StitchDatabase
```

<a id="sym-275670"></a>

## UMovieSceneStitchAnimSection::ImportEntityImpl

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 360 · function

```
void UMovieSceneStitchAnimSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & InParams,FImportedEntity * OutImportedEntity)
```

AST · строки 360–403

```
362 Объявляет — using namespace UE::MovieScene;
364 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
365 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
366 Объявляет — const FPoseSearchTracksComponentTypes* PoseSearchTrackComponents = FPoseSearchTracksComponentTypes::Get();
367 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
369 Объявляет — const FGuid ObjectBindingID = InParams.GetObjectBindingID();
371 Если (!ObjectBindingID.IsValid())
373   Завершает вызов без значения
376 Объявляет — FMovieSceneStitchAnimComponentData StitchData;
377 Записывает в StitchData.StitchDatabase значение StitchDatabase
378 Записывает в StitchData.TargetPoseAsset значение TargetPoseAsset
379 Записывает в StitchData.TargetAnimationTimeSeconds значение TargetAnimationTimeSeconds
380 Записывает в StitchData.TargetTransform значение TargetTransform
381 Записывает в StitchData.StartFrame значение GetInclusiveStartFrame()
382 Записывает в StitchData.EndFrame значение GetExclusiveEndFrame()
383 Записывает в StitchData.TargetTransformSpace значение TargetTransformSpace
384 Записывает в StitchData.bAuthoritativeRootMotion значение bAuthoritativeRootMotion
385 Записывает в StitchData.OverridePoseHistoryTag значение OverridePoseHistoryTag
388 Объявляет — TSharedPtr<FMovieSceneStitchAnimEvaluationTask> EvalTask = MakeShared<FMovieSceneStitchAnimEvaluationTask>();
389 Записывает в EvalTask->StitchData значение StitchData
391 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(PoseSearchTrackComponents->StitchAnim, StitchData) .Add(BuiltInComponents->GenericObjectBinding, ObjectBindingID) .Add(BuiltInComponents->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .AddConditional(BuiltInComponents->WeightChannel, &Weight, Weight.HasAnyData()) .AddTag(TrackComponents->Tags.AnimMixerPoseProducer) .Add(AnimMixerComponents->Task, EvalTask) .Add(AnimMixerComponents->Target, TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()) .Add(AnimMixerComponents->MixerEntry, nullptr) .Add(AnimMixerComponents->Priority, 0) )
```

<a id="sym-275671"></a>

## FMovieSceneStitchAnimComponentData::MapTimeToSectionSeconds

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Sections/MovieSceneStitchAnimSection.cpp, строка 405 · function

```
double FMovieSceneStitchAnimComponentData::MapTimeToSectionSeconds(FFrameTime InPosition,FFrameRate InFrameRate) const
```

Возвращает результат InFrameRate.AsSeconds с аргументами InPosition - StartFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает InFrameRate.AsSeconds(InPosition - StartFrame)
```

<a id="sym-275672"></a>

## UE::MovieScene::FUpdateStitchAnimTask::FUpdateStitchAnimTask

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Systems/MovieSceneStitchAnimSystem.cpp, строка 42 · function

```
UE::MovieScene::FUpdateStitchAnimTask::FUpdateStitchAnimTask(const UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 42–46

```
43 Инициализирует — : EntityLinker(InLinker)
45 Записывает в TransformOriginSystem значение EntityLinker->FindSystem<UMovieSceneTransformOriginSystem>()
```

<a id="sym-275673"></a>

## UE::MovieScene::FUpdateStitchAnimTask::GetContextObject

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Systems/MovieSceneStitchAnimSystem.cpp, строка 50 · function

```
const UObject * UE::MovieScene::FUpdateStitchAnimTask::GetContextObject(TInstancedStruct<FMovieSceneMixedAnimationTarget> Target,const UObject * BoundObject) const
```

AST · строки 50–100

```
52 Объявляет — const UObject* ContextObject = nullptr;
55 Объявляет — auto TryFindComponent = []<typename T>(const UObject* BoundObject) -> const T* { if (const AActor* Actor = Cast<AActor>(BoundObject)) { return Actor->FindComponentByClass<T>(); } else if (const UActorComponent* ActorComponent = Cast<UActorComponent>(BoundObject)) { if (ActorComponent->GetClass() == T::StaticClass()) { return Cast<T>(ActorComponent); } else { return ActorComponent->GetOwner() ? ActorComponent->GetOwner()->FindComponentByClass<T>() : nullptr; } } return nullptr; };
75 Если (Target.IsValid() && Target.GetScriptStruct() == FMovieSceneAnimNextInjectionTarget::StaticStruct())
77   Записывает в ContextObject значение TryFindComponent.template operator()<UUAFComponent>(BoundObject)
79 Иначе
79   Если (!Target.IsValid() || Target.GetScriptStruct() == FMovieSceneMixedAnimationTarget::StaticStruct())
82     Объявляет — const UUAFComponent* AnimNextComponent = TryFindComponent.template operator()<UUAFComponent>(BoundObject);
83     Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = TryFindComponent.template operator()<USkeletalMeshComponent>(BoundObject);
84     Если (AnimNextComponent && SkeletalMeshComponent && !SkeletalMeshComponent->bEnableAnimation)
86       Записывает в ContextObject значение AnimNextComponent
91 Если (!ContextObject)
93   Если (const USkeletalMeshComponent* MeshComponent = TryFindComponent.template operator()<USkeletalMeshComponent>(BoundObject))
95     Записывает в ContextObject значение MeshComponent->GetAnimInstance()
99 Возвращает ContextObject
```

<a id="sym-275674"></a>

## UE::MovieScene::FUpdateStitchAnimTask::ForEachAllocation

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Systems/MovieSceneStitchAnimSystem.cpp, строка 102 · function

```
void UE::MovieScene::FUpdateStitchAnimTask::ForEachAllocation(const FEntityAllocationProxy AllocationProxy,TRead<FInstanceHandle> InstanceHandles,TRead<FMovieSceneStitchAnimComponentData> StitchAnims,TRead<UObject * > BoundObjects,TRead<TInstancedStruct<FMovieSceneMixedAnimationTarget>> Targets,TReadOptional<FFrameTime> OptionalEvalTimes,TWrite<TSharedPtr<FAnimNextEvaluationTask>> EvalTask) const
```

AST · строки 102–176

```
111 Объявляет — const FEntityAllocation* Allocation = AllocationProxy.GetAllocation();
112 Объявляет — const int32 Num = Allocation->Num();
113 Цикл — for (int32 Index = 0; Index < Num; ++Index)
115   Объявляет — const FInstanceHandle& InstanceHandle(InstanceHandles[Index]);
116   Объявляет — const FMovieSceneStitchAnimComponentData& StitchAnim(StitchAnims[Index]);
119   Объявляет — const FSequenceInstance& SequenceInstance = EntityLinker->GetInstanceRegistry()->GetInstance(InstanceHandle);
120   Объявляет — const FMovieSceneContext& Context = SequenceInstance.GetContext();
121   Объявляет — const FFrameTime EvalFrameTime = OptionalEvalTimes ? OptionalEvalTimes[Index] : Context.GetTime();
122   Объявляет — const UObject* BoundObject = BoundObjects[Index];
124   Объявляет — float PreviousTimeSeconds = StitchAnim.MapTimeToSectionSeconds(Context.GetPreviousTime(), Context.GetFrameRate());
125   Объявляет — float CurrentTimeSeconds = StitchAnim.MapTimeToSectionSeconds(EvalFrameTime, Context.GetFrameRate());
127   Объявляет — TSharedPtr<FMovieSceneStitchAnimEvaluationTask> AnimTask = StaticCastSharedPtr<FMovieSceneStitchAnimEvaluationTask>(EvalTask[Index]);
129   Если (!BoundObject || !StitchAnim.StitchDatabase || !StitchAnim.TargetPoseAsset || !AnimTask.IsValid())
131     Переходит к следующей итерации — continue;
134   Записывает в AnimTask->TimeToTarget значение StitchAnim.MapTimeToSectionSeconds(StitchAnim.EndFrame, Context.GetFrameRate()) - CurrentTimeSeconds
136   Если (AnimTask->InitialTime < 0.0f)
140     Записывает в AnimTask->InitialTime значение PreviousTimeSeconds
141     Если (StitchAnim.TargetTransformSpace == EMovieSceneRootMotionSpace::AnimationSpace && TransformOriginSystem)
143       Вызывает TransformOriginSystem->GetTransformOrigin(InstanceHandle, AnimTask->SequenceTransformOrigin)
146     Объявляет — const AActor* Actor = Cast<AActor>(BoundObject);
147     Если (!Actor)
149       Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(BoundObject))
151         Записывает в Actor значение ActorComponent->GetOwner()
155     Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject);
156     Если (!SkeletalMeshComponent && Actor)
158       Записывает в SkeletalMeshComponent значение Actor->GetComponentByClass<USkeletalMeshComponent>()
161     Записывает в AnimTask->ContextObject значение GetContextObject(Targets[Index], BoundObject)
163     Если (Actor)
165       Записывает в AnimTask->InitialRootTransform значение Actor->GetRootComponent()->GetRelativeTransform()
167       Если (SkeletalMeshComponent)
169         Записывает в AnimTask->MeshToActorTransform значение SkeletalMeshComponent->GetRelativeTransform()
173   Записывает в AnimTask->PreviousTime значение PreviousTimeSeconds
174   Записывает в AnimTask->CurrentTime значение CurrentTimeSeconds
```

<a id="sym-275675"></a>

## UMovieSceneStitchAnimSystem::UMovieSceneStitchAnimSystem

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Systems/MovieSceneStitchAnimSystem.cpp, строка 181 · function

```
UMovieSceneStitchAnimSystem::UMovieSceneStitchAnimSystem(const FObjectInitializer & ObjInit)
```

AST · строки 181–205

```
182 Инициализирует — : Super(ObjInit)
184 Объявляет — using namespace UE::MovieScene;
186 Объявляет — FPoseSearchTracksComponentTypes* PoseSearchTrackComponents = FPoseSearchTracksComponentTypes::Get();
187 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
188 Записывает в RelevantComponent значение PoseSearchTrackComponents->StitchAnim
189 Записывает в Phase значение ESystemPhase::Scheduling
191 Если (HasAnyFlags(RF_ClassDefaultObject))
193   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
195   Вызывает DefineImplicitPrerequisite(UMovieSceneEvalTimeSystem::StaticClass(), GetClass())
196   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
197   Вызывает DefineImplicitPrerequisite(UMovieSceneBoundSceneComponentInstantiator::StaticClass(), GetClass())
198   Вызывает DefineImplicitPrerequisite(UMovieSceneTransformOriginSystem::StaticClass(), GetClass())
199   Вызывает DefineComponentConsumer(GetClass(), PoseSearchTrackComponents->StitchAnim)
200   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneRestorePreAnimatedStateSystem::StaticClass())
201   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Task)
204 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
```

<a id="sym-275676"></a>

## UMovieSceneStitchAnimSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Systems/MovieSceneStitchAnimSystem.cpp, строка 207 · function

```
void UMovieSceneStitchAnimSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 207–225

```
209 Объявляет — using namespace UE::MovieScene;
211 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
212 Объявляет — FPoseSearchTracksComponentTypes* PoseSearchTrackComponents = FPoseSearchTracksComponentTypes::Get();
213 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
215 Объявляет — FTaskID UpdateTask = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(PoseSearchTrackComponents->StitchAnim) .Read(BuiltInComponents->BoundObject) .Read(AnimMixerComponents->Target) .ReadOptional(BuiltInComponents->EvalTime) .Write(AnimMixerComponents->Task) .FilterNone({ BuiltInComponents->Tags.Ignored }) .Schedule_PerAllocation<FUpdateStitchAnimTask>(&Linker->EntityManager, TaskScheduler, Linker);
```

<a id="sym-275677"></a>

## UMovieSceneStitchAnimTrack::UMovieSceneStitchAnimTrack

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 12 · function

```
UMovieSceneStitchAnimTrack::UMovieSceneStitchAnimTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–23

```
13 Инициализирует — : Super(ObjectInitializer)
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в TrackTint значение FColor(124, 15, 124, 65)
17   Записывает в bSupportsDefaultSections значение false
20 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
22 Записывает в EvalOptions.bCanEvaluateNearestSection значение true
```

<a id="sym-275678"></a>

## UMovieSceneStitchAnimTrack::GetAllSections

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 25 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneStitchAnimTrack::GetAllSections() const
```

Границы Ctags · строки 25–28

```
27 Возвращает AnimationSections
```

<a id="sym-275679"></a>

## UMovieSceneStitchAnimTrack::SupportsMultipleRows

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 31 · function

```
bool UMovieSceneStitchAnimTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-275680"></a>

## UMovieSceneStitchAnimTrack::SupportsType

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 36 · function

```
bool UMovieSceneStitchAnimTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 36–39

```
38 Возвращает SectionClass == UMovieSceneStitchAnimTrack::StaticClass()
```

<a id="sym-275681"></a>

## UMovieSceneStitchAnimTrack::CreateNewSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 41 · function

```
UMovieSceneSection * UMovieSceneStitchAnimTrack::CreateNewSection()
```

AST · строки 41–44

```
43 Возвращает NewObject<UMovieSceneStitchAnimSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-275682"></a>

## UMovieSceneStitchAnimTrack::HasSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 46 · function

```
bool UMovieSceneStitchAnimTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AnimationSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает AnimationSections.Contains(&Section)
```

<a id="sym-275683"></a>

## UMovieSceneStitchAnimTrack::AddSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 51 · function

```
void UMovieSceneStitchAnimTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает AnimationSections.Add(&Section)
```

<a id="sym-275684"></a>

## UMovieSceneStitchAnimTrack::RemoveSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 56 · function

```
void UMovieSceneStitchAnimTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает AnimationSections.Remove(&Section)
```

<a id="sym-275685"></a>

## UMovieSceneStitchAnimTrack::RemoveSectionAt

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 61 · function

```
void UMovieSceneStitchAnimTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AnimationSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает AnimationSections.RemoveAt(SectionIndex)
```

<a id="sym-275686"></a>

## UMovieSceneStitchAnimTrack::IsEmpty

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 66 · function

```
bool UMovieSceneStitchAnimTrack::IsEmpty() const
```

AST · строки 66–69

```
68 Возвращает AnimationSections.Num() == 0
```

<a id="sym-275687"></a>

## UMovieSceneStitchAnimTrack::GetDefaultDisplayName

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 73 · function

```
FText UMovieSceneStitchAnimTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Stitch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("TrackName", "Stitch")
```

<a id="sym-275688"></a>

## UMovieSceneStitchAnimTrack::AddNewAnimationOnRow

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Private/Tracks/MovieSceneStitchAnimTrack.cpp, строка 80 · function

```
UMovieSceneSection * UMovieSceneStitchAnimTrack::AddNewAnimationOnRow(FFrameNumber KeyTime,UPoseSearchDatabase * PoseSearchDatabase,int32 RowIndex)
```

AST · строки 80–94

```
82 Объявляет — UMovieSceneStitchAnimSection* NewSection = Cast<UMovieSceneStitchAnimSection>(CreateNewSection());
84 Объявляет — FFrameTime AnimationLength = 5.0f * GetTypedOuter<UMovieScene>()->GetTickResolution();
85 Объявляет — int32 IFrameNumber = AnimationLength.FrameNumber.Value + static_cast<int32>(AnimationLength.GetSubFrame() + 0.5f) + 1;
87 Вызывает NewSection->InitialPlacementOnRow(AnimationSections, KeyTime, IFrameNumber, RowIndex)
88 Записывает в NewSection->StitchDatabase значение PoseSearchDatabase
91 Вызывает AddSection(*NewSection)
93 Возвращает NewSection
```

<a id="sym-275689"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::Get

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/PoseSearchTracksComponentTypes.h, строка 12 · prototype

```
FPoseSearchTracksComponentTypes * UE::MovieScene::FPoseSearchTracksComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0276.md#sym-275660)

<a id="sym-275690"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::Destroy

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/PoseSearchTracksComponentTypes.h, строка 13 · prototype

```
void UE::MovieScene::FPoseSearchTracksComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0276.md#sym-275661)

<a id="sym-275691"></a>

## UE::MovieScene::FPoseSearchTracksComponentTypes::FPoseSearchTracksComponentTypes

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/PoseSearchTracksComponentTypes.h, строка 18 · prototype

```
UE::MovieScene::FPoseSearchTracksComponentTypes::FPoseSearchTracksComponentTypes()
```

[Разбор связанной реализации](symbols-0276.md#sym-275662)

<a id="sym-275692"></a>

## FMovieSceneStitchAnimComponentData::MapTimeToSectionSeconds

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 49 · prototype

```
double FMovieSceneStitchAnimComponentData::MapTimeToSectionSeconds(FFrameTime InPosition,FFrameRate InFrameRate) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275671)

<a id="sym-275693"></a>

## FMovieSceneStitchAnimEvaluationTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 57 · prototype

```
FMovieSceneStitchAnimEvaluationTask::DECLARE_ANIM_EVALUATION_TASK(FMovieSceneStitchAnimEvaluationTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-275694"></a>

## UMovieSceneStitchAnimSection::UMovieSceneStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 118 · prototype

```
UMovieSceneStitchAnimSection::UMovieSceneStitchAnimSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275666)

<a id="sym-275695"></a>

## UMovieSceneStitchAnimSection::CacheChannelProxy

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 150 · prototype

```
EMovieSceneChannelProxyType UMovieSceneStitchAnimSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0276.md#sym-275667)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-275696"></a>

## UMovieSceneStitchAnimSection::GetSourceObject

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 151 · prototype

```
UObject * UMovieSceneStitchAnimSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275669)

<a id="sym-275697"></a>

## UMovieSceneStitchAnimSection::GetMixerItemTint

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 153 · function

```
FColor UMovieSceneStitchAnimSection::GetMixerItemTint() const
```

AST · строки 153–156

```
155 Возвращает MixerTintOverride
```

<a id="sym-275698"></a>

## UMovieSceneStitchAnimSection::GetTotalWeightValue

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 160 · prototype

```
float UMovieSceneStitchAnimSection::GetTotalWeightValue(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275668)

<a id="sym-275699"></a>

## UMovieSceneStitchAnimSection::ImportEntityImpl

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Sections/MovieSceneStitchAnimSection.h, строка 163 · prototype

```
void UMovieSceneStitchAnimSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & InParams,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0276.md#sym-275670)

Комментарий исходника

```
~IMovieSceneEntityProvider interface
```

<a id="sym-275700"></a>

## UMovieSceneStitchAnimSystem::UMovieSceneStitchAnimSystem

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Systems/MovieSceneStitchAnimSystem.h, строка 19 · prototype

```
UMovieSceneStitchAnimSystem::UMovieSceneStitchAnimSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0276.md#sym-275675)

<a id="sym-275701"></a>

## UMovieSceneStitchAnimSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Systems/MovieSceneStitchAnimSystem.h, строка 23 · prototype

```
void UMovieSceneStitchAnimSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0276.md#sym-275676)

<a id="sym-275702"></a>

## UMovieSceneStitchAnimTrack::UMovieSceneStitchAnimTrack

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 23 · prototype

```
UMovieSceneStitchAnimTrack::UMovieSceneStitchAnimTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275677)

<a id="sym-275703"></a>

## UMovieSceneStitchAnimTrack::HasSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 29 · prototype

```
bool UMovieSceneStitchAnimTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275682)

<a id="sym-275704"></a>

## UMovieSceneStitchAnimTrack::AddSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 30 · prototype

```
void UMovieSceneStitchAnimTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0276.md#sym-275683)

<a id="sym-275705"></a>

## UMovieSceneStitchAnimTrack::RemoveSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 31 · prototype

```
void UMovieSceneStitchAnimTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0276.md#sym-275684)

<a id="sym-275706"></a>

## UMovieSceneStitchAnimTrack::RemoveSectionAt

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 32 · prototype

```
void UMovieSceneStitchAnimTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275685)

<a id="sym-275707"></a>

## UMovieSceneStitchAnimTrack::IsEmpty

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 33 · prototype

```
bool UMovieSceneStitchAnimTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275686)

<a id="sym-275708"></a>

## UMovieSceneStitchAnimTrack::GetAllSections

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 34 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneStitchAnimTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275678)

<a id="sym-275709"></a>

## UMovieSceneStitchAnimTrack::SupportsType

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 35 · prototype

```
bool UMovieSceneStitchAnimTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275680)

<a id="sym-275710"></a>

## UMovieSceneStitchAnimTrack::CreateNewSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 36 · prototype

```
UMovieSceneSection * UMovieSceneStitchAnimTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0276.md#sym-275681)

<a id="sym-275711"></a>

## UMovieSceneStitchAnimTrack::SupportsMultipleRows

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 37 · prototype

```
bool UMovieSceneStitchAnimTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275679)

<a id="sym-275712"></a>

## UMovieSceneStitchAnimTrack::GetDefaultDisplayName

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 40 · prototype

```
FText UMovieSceneStitchAnimTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275687)

<a id="sym-275713"></a>

## UMovieSceneStitchAnimTrack::AddNewAnimationOnRow

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracks/Public/Tracks/MovieSceneStitchAnimTrack.h, строка 44 · prototype

```
UMovieSceneSection * UMovieSceneStitchAnimTrack::AddNewAnimationOnRow(FFrameNumber KeyTime,class UPoseSearchDatabase * PoseSearchDatabase,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275688)

Комментарий исходника

```
Adds a new animation to this track
```

<a id="sym-275714"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorModule.cpp, строка 14 · function

```
void UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule()
```

AST · строки 14–34

```
16 Объявляет — using namespace UE::Sequencer;
18 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
21 Записывает в StitchAnimationTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FStitchAnimTrackEditor::CreateTrackEditor))
23 Вызывает FAnimationMixerTrackEditor::RegisterCustomMixerAnimSection(UMovieSceneStitchAnimSection::StaticClass(), FOnMakeSectionInterfaceDelegate::CreateLambda([](UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid Guid) { if (UMovieSceneStitchAnimSection* StitchSection = Cast<UMovieSceneStitchAnimSection>(&Section)) { TSharedPtr<ISequencerSection> SectionPtr = MakeShareable(new FStitchAnimSection(*StitchSection)); return SectionPtr.ToSharedRef(); } TSharedPtr<ISequencerSection> SectionPtr = MakeShareable(new FSequencerSection(Section)); return SectionPtr.ToSharedRef(); }))
```

<a id="sym-275715"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule::__anonacb8d4890102

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorModule.cpp, строка 24 · function

```
UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule::__anonacb8d4890102(UMovieSceneSection& Section, UMovieSceneTrack& Track, FGuid Guid)
```

Лямбда AST · строки 24–32

```
23 Захват лямбды — []
25 Если (UMovieSceneStitchAnimSection* StitchSection = Cast<UMovieSceneStitchAnimSection>(&Section))
27   Объявляет — TSharedPtr<ISequencerSection> SectionPtr = MakeShareable(new FStitchAnimSection(*StitchSection));
28   Возвращает SectionPtr.ToSharedRef()
30 Объявляет — TSharedPtr<ISequencerSection> SectionPtr = MakeShareable(new FSequencerSection(Section));
31 Возвращает SectionPtr.ToSharedRef()
```

<a id="sym-275716"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::ShutdownModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorModule.cpp, строка 36 · function

```
void UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::ShutdownModule()
```

AST · строки 36–51

```
38 Объявляет — using namespace UE::Sequencer;
40 Если (!FModuleManager::Get().IsModuleLoaded("Sequencer"))
42   Завершает вызов без значения
45 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().GetModuleChecked<ISequencerModule>("Sequencer");
47 Вызывает FAnimationMixerTrackEditor::UnregisterCustomMixerAnimSection(UMovieSceneStitchAnimSection::StaticClass())
50 Вызывает SequencerModule.UnRegisterTrackEditor(StitchAnimationTrackCreateEditorHandle)
```

<a id="sym-275717"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorModule.h, строка 14 · prototype

```
void UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275714)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-275718"></a>

## UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::ShutdownModule

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorModule.h, строка 15 · prototype

```
void UE::MovieScene::FMovieScenePoseSearchTracksEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275716)

<a id="sym-275719"></a>

## FMovieScenePoseSearchTracksEditorStyle::FMovieScenePoseSearchTracksEditorStyle

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorStyle.h, строка 14 · function

```
FMovieScenePoseSearchTracksEditorStyle::FMovieScenePoseSearchTracksEditorStyle()
```

AST · строки 14–24

```
15 Инициализирует — : FSlateStyleSet("MovieScenePoseSearchTracksEditorStyle")
17 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/MovieScenePoseSearchTracks/Content/Editor/Slate"))
21 Вызывает Set("Tracks.Stitch", new IMAGE_BRUSH_SVG("Stitch_16", Icon16x16))
23 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-275720"></a>

## FMovieScenePoseSearchTracksEditorStyle::~FMovieScenePoseSearchTracksEditorStyle

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorStyle.h, строка 26 · function

```
FMovieScenePoseSearchTracksEditorStyle::~FMovieScenePoseSearchTracksEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-275721"></a>

## FMovieScenePoseSearchTracksEditorStyle::Get

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/MovieScenePoseSearchTracksEditorStyle.h, строка 31 · function

```
FMovieScenePoseSearchTracksEditorStyle & FMovieScenePoseSearchTracksEditorStyle::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FMovieScenePoseSearchTracksEditorStyle Inst;
34 Возвращает Inst
```

<a id="sym-275722"></a>

## UE::MovieScene::AddDefaultStitchRootMotionDecoration

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 38 · function

```
void UE::MovieScene::AddDefaultStitchRootMotionDecoration(UMovieSceneStitchAnimSection * Section)
```

AST · строки 38–49

```
40 Если (!Section)
42   Завершает вызов без значения
45 Объявляет — UMovieSceneRootMotionSettingsDecoration* RootMotionSettings = NewObject<UMovieSceneRootMotionSettingsDecoration>( Section, UMovieSceneRootMotionSettingsDecoration::StaticClass(), NAME_None, RF_Transactional);
47 Вызывает RootMotionSettings->RootMotionSpace.SetDefault((uint8)EMovieSceneRootMotionSpace::WorldSpace)
48 Вызывает Section->AddDecoration(RootMotionSettings)
```

<a id="sym-275723"></a>

## AcquireSkeletalMeshFromObjectGuid

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 54 · function

```
USkeletalMeshComponent * AcquireSkeletalMeshFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 54–82

```
56 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
58 Если (AActor* Actor = Cast<AActor>(BoundObject))
60   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Actor->GetRootComponent()))
62     Возвращает SkeletalMeshComponent
65   Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
66   Вызывает Actor->GetComponents(SkeletalMeshComponents)
68   Если (SkeletalMeshComponents.Num() == 1)
70     Возвращает SkeletalMeshComponents[0]
73 Иначе
73   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject))
75     Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
77       Возвращает SkeletalMeshComponent
81 Возвращает nullptr
```

<a id="sym-275724"></a>

## GetSkeletonFromComponent

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 84 · function

```
USkeleton * GetSkeletonFromComponent(UActorComponent * InComponent)
```

AST · строки 84–94

```
86 Объявляет — USkeletalMeshComponent* SkeletalMeshComp = Cast<USkeletalMeshComponent>(InComponent);
87 Если (SkeletalMeshComp && SkeletalMeshComp->GetSkeletalMeshAsset() && SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton())
90   Возвращает SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton()
93 Возвращает nullptr
```

<a id="sym-275725"></a>

## AcquireSkeletalMeshComponentsFromObjectGuid

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 100 · function

```
TArray<USkeletalMeshComponent * > AcquireSkeletalMeshComponentsFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr,const bool bGetSingleRootComponent=true)
```

AST · строки 100–181

```
102 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
104 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
106 Объявляет — AActor* Actor = Cast<AActor>(BoundObject);
108 Если (!Actor)
110   Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(BoundObject))
112     Записывает в Actor значение ChildActorComponent->GetChildActor()
116 Если (Actor)
118   Если (bGetSingleRootComponent)
120     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Actor->GetRootComponent()))
122       Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
123       Возвращает SkeletalMeshComponents
127   Вызывает Actor->GetComponents(SkeletalMeshComponents)
128   Если (SkeletalMeshComponents.Num())
130     Возвращает SkeletalMeshComponents
133   Объявляет — AActor* ActorCDO = Cast<AActor>(Actor->GetClass()->GetDefaultObject());
134   Если (ActorCDO)
136     Если (bGetSingleRootComponent)
138       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ActorCDO->GetRootComponent()))
140         Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
141         Возвращает SkeletalMeshComponents
145     Вызывает ActorCDO->GetComponents(SkeletalMeshComponents)
146     Если (SkeletalMeshComponents.Num())
148       Возвращает SkeletalMeshComponents
152   Объявляет — UBlueprintGeneratedClass* ActorBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(Actor->GetClass());
153   Если (ActorBlueprintGeneratedClass && ActorBlueprintGeneratedClass->SimpleConstructionScript)
155     Объявляет — const TArray<USCS_Node*>& ActorBlueprintNodes = ActorBlueprintGeneratedClass->SimpleConstructionScript->GetAllNodes();
157     Перебор — for (USCS_Node* Node : ActorBlueprintNodes)
159       Если (Node->ComponentClass->IsChildOf(USkeletalMeshComponent::StaticClass()))
161         Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Node->GetActualComponentTemplate(ActorBlueprintGeneratedClass)))
163           Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
168     Если (SkeletalMeshComponents.Num())
170       Возвращает SkeletalMeshComponents
174 Иначе
174   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject))
176     Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
177     Возвращает SkeletalMeshComponents
180 Возвращает SkeletalMeshComponents
```

<a id="sym-275726"></a>

## AcquireSkeletonFromObjectGuid

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 183 · function

```
USkeleton * AcquireSkeletonFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 183–193

```
185 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(Guid, SequencerPtr);
187 Если (SkeletalMeshComponents.Num() == 1)
189   Возвращает GetSkeletonFromComponent(SkeletalMeshComponents[0])
192 Возвращает nullptr
```

<a id="sym-275727"></a>

## FStitchAnimSection::FStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 195 · function

```
FStitchAnimSection::FStitchAnimSection(UMovieSceneSection & InSection)
```

AST · строки 195–198

```
196 Инициализирует — : Section(*CastChecked<UMovieSceneStitchAnimSection>(&InSection))
197 Пустое тело функции.
```

<a id="sym-275728"></a>

## FStitchAnimSection::~FStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 200 · function

```
FStitchAnimSection::~FStitchAnimSection()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-275729"></a>

## FStitchAnimSection::GetSectionObject

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 204 · function

```
UMovieSceneSection * FStitchAnimSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 204–207

```
206 Возвращает &Section
```

<a id="sym-275730"></a>

## FStitchAnimSection::GetIconBrush

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 209 · function

```
const FSlateBrush * FStitchAnimSection::GetIconBrush() const
```

AST · строки 209–212

```
211 Возвращает FMovieScenePoseSearchTracksEditorStyle::Get().GetBrush("Tracks.Stitch")
```

<a id="sym-275731"></a>

## FStitchAnimSection::GetSectionTitle

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 214 · function

```
FText FStitchAnimSection::GetSectionTitle() const
```

AST · строки 214–221

```
216 Если (Section.StitchDatabase != nullptr)
218   Возвращает FText::Format(LOCTEXT("SectionTitleContentFormat", "{0}"), FText::FromString(Section.StitchDatabase->GetName()))
220 Возвращает LOCTEXT("NoStitchSection", "No Stitch Database")
```

<a id="sym-275732"></a>

## FStitchAnimSection::GetSectionToolTip

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 223 · function

```
FText FStitchAnimSection::GetSectionToolTip() const
```

AST · строки 223–230

```
225 Если (Section.StitchDatabase != nullptr && Section.TargetPoseAsset != nullptr)
227   Возвращает FText::Format(LOCTEXT("ToolTipContentFormat", "Stitch using database {0} to match pose from {1}"), FText::FromString(Section.StitchDatabase->GetName()), FText::FromString(Section.TargetPoseAsset->GetName()))
229 Возвращает FText::GetEmpty()
```

<a id="sym-275733"></a>

## FStitchAnimSection::GetSectionHeight

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 232 · function

```
float FStitchAnimSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами StitchAnimEditorConstants::AnimationTrackHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает ViewDensity.UniformHeight.Get(StitchAnimEditorConstants::AnimationTrackHeight)
```

<a id="sym-275734"></a>

## FStitchAnimSection::GetContentPadding

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 238 · function

```
FMargin FStitchAnimSection::GetContentPadding() const
```

Возвращает результат FMargin с аргументами 8.0f, 8.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FMargin(8.0f, 8.0f)
```

<a id="sym-275735"></a>

## FStitchAnimSection::OnPaintSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 243 · function

```
int32 FStitchAnimSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

Возвращает результат Painter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает Painter.PaintSectionBackground()
```

<a id="sym-275736"></a>

## FStitchAnimTrackEditor::FStitchAnimTrackEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 248 · function

```
FStitchAnimTrackEditor::FStitchAnimTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 248–252

```
249 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
250 Пустое тело функции.
```

<a id="sym-275737"></a>

## FStitchAnimTrackEditor::CreateTrackEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 254 · function

```
TSharedRef<ISequencerTrackEditor> FStitchAnimTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 254–257

```
256 Возвращает MakeShareable(new FStitchAnimTrackEditor(InSequencer))
```

<a id="sym-275738"></a>

## FStitchAnimTrackEditor::SupportsSequence

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 259 · function

```
bool FStitchAnimTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 259–263

```
261 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneStitchAnimTrack::StaticClass()) : ETrackSupport::NotSupported;
262 Возвращает TrackSupported != ETrackSupport::NotSupported
```

<a id="sym-275739"></a>

## FStitchAnimTrackEditor::SupportsType

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 265 · function

```
bool FStitchAnimTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 265–268

```
267 Возвращает Type == UMovieSceneStitchAnimTrack::StaticClass()
```

<a id="sym-275740"></a>

## FStitchAnimTrackEditor::MakeSectionInterface

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 270 · function

```
TSharedRef<ISequencerSection> FStitchAnimTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 270–275

```
272 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
274 Возвращает MakeShareable(new FStitchAnimSection(SectionObject))
```

<a id="sym-275741"></a>

## FStitchAnimTrackEditor::HandleAssetAdded

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 277 · function

```
bool FStitchAnimTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 277–308

```
279 Объявляет — using namespace UE::PoseSearch;
280 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
282 Если (Asset->IsA<UPoseSearchDatabase>() && SequencerPtr.IsValid())
284   Объявляет — UPoseSearchDatabase* PoseSearchDatabase = Cast<UPoseSearchDatabase>(Asset);
286   Если (TargetObjectGuid.IsValid() && PoseSearchDatabase)
288     Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(TargetObjectGuid, GetSequencer());
293     Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(TargetObjectGuid);
295     Объявляет — UMovieSceneTrack* Track = nullptr;
297     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddStitchedAnim_Transaction", "Add Stitched Animation"));
299     Объявляет — int32 RowIndex = INDEX_NONE;
300     Объявляет — TFunction<void(UMovieSceneSection*)> SectionCallback = nullptr;
301     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FStitchAnimTrackEditor::AddKeyInternal, Object, PoseSearchDatabase, Track, RowIndex, SectionCallback))
303     Возвращает true
307 Возвращает false
```

<a id="sym-275742"></a>

## FStitchAnimTrackEditor::OnInitialize

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 311 · function

```
void FStitchAnimTrackEditor::OnInitialize()
```

AST · строки 311–315

```
314 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
```

<a id="sym-275743"></a>

## FStitchAnimTrackEditor::OnRelease

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 317 · function

```
void FStitchAnimTrackEditor::OnRelease()
```

AST · строки 317–321

```
320 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
```

<a id="sym-275744"></a>

## FStitchAnimTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 323 · function

```
void FStitchAnimTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 323–327

```
324 Пустое тело функции.
```

<a id="sym-275745"></a>

## FStitchAnimTrackEditor::PopulateObjectBindingAnimationMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 329 · function

```
void FStitchAnimTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

AST · строки 329–361

```
331 Объявляет — using namespace UE::PoseSearch;
332 Если (ObjectClass->IsChildOf(USkeletalMeshComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()) || ObjectClass->IsChildOf(UChildActorComponent::StaticClass()))
334   Объявляет — const TSharedPtr<ISequencer> ParentSequencer = GetSequencer();
336   Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBindings[0], GetSequencer());
338   Если (Skeleton)
341     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
344     Объявляет — TArray<FAssetData> AssetDataList;
345     Вызывает AssetRegistryModule.Get().GetAssetsByClass(UPoseSearchDatabase::StaticClass()->GetClassPathName(), AssetDataList, true)
347     Если (AssetDataList.Num())
349       Объявляет — UMovieSceneTrack* Track = nullptr;
350       Объявляет — TFunction<void(UMovieSceneSection*)> SectionCallback = nullptr;
352       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddStitchAnimation", "Stitch Animation"), NSLOCTEXT("Sequencer", "AddStitchAnimationTooltip", "Adds a stitch animation track."), FNewMenuDelegate::CreateRaw(this, &FStitchAnimTrackEditor::AddAnimationSubMenu, ObjectBindings, Skeleton, Track, SectionCallback), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieScenePoseSearchTracksEditorStyle::Get().GetStyleSetName(), "Tracks.Stitch") )
```

<a id="sym-275746"></a>

## FStitchAnimTrackEditor::BuildAddAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 363 · function

```
TSharedRef<SWidget> FStitchAnimTrackEditor::BuildAddAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 363–393

```
365 Объявляет — using namespace UE::Sequencer;
366 Объявляет — TViewModelPtr<FViewModel> ViewModel = WeakViewModel.Pin();
367 Если (!ViewModel)
369   Возвращает SNullWidget::NullWidget
372 Объявляет — TViewModelPtr<ITrackExtension> TrackModel = ViewModel->FindAncestorOfType<ITrackExtension>(true);
374 Если (!TrackModel)
376   Возвращает SNullWidget::NullWidget
379 Объявляет — UMovieSceneTrack* Track = TrackModel->GetTrack();
381 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
383 Объявляет — TArray<FGuid> ObjectBindings;
384 Вызывает ObjectBindings.Add(ObjectBinding)
386 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddStitchAnimation_Label", "Add Stitch Animation"))
388 Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track, InSectionCallback)
390 Вызывает MenuBuilder.EndSection()
392 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-275747"></a>

## FStitchAnimTrackEditor::BuildAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 395 · function

```
TSharedRef<SWidget> FStitchAnimTrackEditor::BuildAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 395–405

```
397 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
399 Объявляет — TArray<FGuid> ObjectBindings;
400 Вызывает ObjectBindings.Add(ObjectBinding)
402 Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track, InSectionCallback)
404 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-275748"></a>

## FStitchAnimTrackEditor::AddAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 407 · function

```
void FStitchAnimTrackEditor::AddAnimationSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,USkeleton * Skeleton,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 407–440

```
409 Объявляет — using namespace UE::PoseSearch;
410 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
411 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
413 Объявляет — FAssetPickerConfig AssetPickerConfig;
415 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FStitchAnimTrackEditor::OnAnimationDatabaseAssetSelected, ObjectBindings, Track, InSectionCallback)
416 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FStitchAnimTrackEditor::OnAnimationDatabaseAssetEnterPressed, ObjectBindings, Track, InSectionCallback)
417 Записывает в AssetPickerConfig.bAllowNullSelection значение false
418 Записывает в AssetPickerConfig.bAddFilterUI значение true
419 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
420 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
421 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
422 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPoseSearchDatabase::StaticClass()->GetClassPathName())
423 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
424 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
427 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
429 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
430 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
432 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
439 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-275749"></a>

## FStitchAnimTrackEditor::OnAnimationDatabaseAssetSelected

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 442 · function

```
void FStitchAnimTrackEditor::OnAnimationDatabaseAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 442–463

```
444 Объявляет — using namespace UE::PoseSearch;
445 Вызывает FSlateApplication::Get().DismissAllMenus()
447 Объявляет — UObject* SelectedObject = AssetData.GetAsset();
448 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
450 Если (SelectedObject && SelectedObject->IsA(UPoseSearchDatabase::StaticClass()) && SequencerPtr.IsValid())
452   Объявляет — UPoseSearchDatabase* PoseSearchDatabase = CastChecked<UPoseSearchDatabase>(AssetData.GetAsset());
454   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddStitchAnim_Transaction", "Add Stitch Animation"));
456   Перебор — for (FGuid ObjectBinding : ObjectBindings)
458     Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
459     Объявляет — int32 RowIndex = INDEX_NONE;
460     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FStitchAnimTrackEditor::AddKeyInternal, Object, PoseSearchDatabase, Track, RowIndex, InSectionCallback))
```

<a id="sym-275750"></a>

## FStitchAnimTrackEditor::OnAnimationDatabaseAssetEnterPressed

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 465 · function

```
void FStitchAnimTrackEditor::OnAnimationDatabaseAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 465–471

```
467 Если (AssetData.Num() > 0)
469   Вызывает OnAnimationDatabaseAssetSelected(AssetData[0].GetAsset(), ObjectBindings, Track, InSectionCallback)
```

<a id="sym-275751"></a>

## FStitchAnimTrackEditor::AddKeyInternal

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 474 · function

```
FKeyPropertyResult FStitchAnimTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UPoseSearchDatabase * PoseSearchDatabase,UMovieSceneTrack * Track,int32 RowIndex,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

AST · строки 474–538

```
476 Объявляет — FKeyPropertyResult KeyPropertyResult;
478 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
479 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
480 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
481 Если (ObjectHandle.IsValid())
483   Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
486   Если (InSectionCallback)
489     Объявляет — UMovieSceneStitchAnimSection* NewSection = NewObject<UMovieSceneStitchAnimSection>(Track, NAME_None, RF_Transactional);
490     Записывает в NewSection->StitchDatabase значение PoseSearchDatabase
493     Вызывает NewSection->SetRange(TRange<FFrameNumber>(KeyTime, KeyTime + (int32)FMath::FloorToInt(3.0f * MovieScene->GetTickResolution().AsDecimal())))
495     Вызывает UE::MovieScene::AddDefaultStitchRootMotionDecoration(NewSection)
498     Вызывает InSectionCallback(NewSection)
500     Записывает в KeyPropertyResult.bTrackModified значение true
501     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
503     Вызывает GetSequencer()->EmptySelection()
504     Вызывает GetSequencer()->SelectSection(NewSection)
505     Вызывает GetSequencer()->ThrobSectionSelection()
507   Иначе
510     Объявляет — UMovieSceneStitchAnimTrack* StitchAnimTrack = Cast<UMovieSceneStitchAnimTrack>(Track);
511     Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectHandle);
514     Если (!StitchAnimTrack || (Binding && !Binding->GetTracks().Contains(StitchAnimTrack)))
516       Записывает в StitchAnimTrack значение CastChecked<UMovieSceneStitchAnimTrack>(AddTrack(MovieScene, ObjectHandle, UMovieSceneStitchAnimTrack::StaticClass(), NAME_None), ECastCheckedType::NullAllowed)
517       Записывает в KeyPropertyResult.bTrackCreated значение true
520     Если (ensure(StitchAnimTrack))
522       Вызывает StitchAnimTrack->Modify()
524       Объявляет — UMovieSceneStitchAnimSection* NewSection = Cast<UMovieSceneStitchAnimSection>(StitchAnimTrack->AddNewAnimationOnRow(KeyTime, PoseSearchDatabase, RowIndex));
525       Вызывает UE::MovieScene::AddDefaultStitchRootMotionDecoration(NewSection)
527       Записывает в KeyPropertyResult.bTrackModified значение true
528       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
530       Вызывает GetSequencer()->EmptySelection()
531       Вызывает GetSequencer()->SelectSection(NewSection)
532       Вызывает GetSequencer()->ThrobSectionSelection()
537 Возвращает KeyPropertyResult
```

<a id="sym-275752"></a>

## FStitchAnimTrackEditor::GetHandledMixerItemClass

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 540 · function

```
const UClass * FStitchAnimTrackEditor::GetHandledMixerItemClass() const
```

Возвращает результат UMovieSceneStitchAnimSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает UMovieSceneStitchAnimSection::StaticClass()
```

<a id="sym-275753"></a>

## FStitchAnimTrackEditor::PopulateAddMixerItemMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 545 · function

```
void FStitchAnimTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

AST · строки 545–590

```
547 Объявляет — using namespace UE::PoseSearch;
549 Если (ObjectBindings.Num() == 0 || !Sequencer.IsValid() || !Track)
551   Завершает вызов без значения
554 Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBindings[0], Sequencer);
555 Если (!Skeleton)
557   Завершает вызов без значения
561 Объявляет — auto SectionCallback = [Track, RowIndex](UMovieSceneSection* Section) { if (UMovieSceneCommonAnimationTrack* CommonTrack = Cast<UMovieSceneCommonAnimationTrack>(Track)) { if (RowIndex != INDEX_NONE) { // Use the specified row index Section->SetRowIndex(RowIndex); static_cast<UMovieSceneTrack*>(CommonTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*Section}); } else { // Use auto-row assignment CommonTrack->AddSectionWithAutoRow(Section); } } };
580 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddStitchAnimation", "Stitch Animation"), LOCTEXT("AddStitchAnimationTooltip", "Adds a stitch animation section"), FNewMenuDelegate::CreateLambda([this, ObjectBindings, Skeleton, Track, SectionCallback](FMenuBuilder& SubMenuBuilder) { AddAnimationSubMenu(SubMenuBuilder, ObjectBindings, Skeleton, Track, SectionCallback); }), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieScenePoseSearchTracksEditorStyle::Get().GetStyleSetName(), "Tracks.Stitch") )
```

<a id="sym-275754"></a>

## FStitchAnimTrackEditor::PopulateAddMixerItemMenu::__anon230f71670102

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 562 · function

```
FStitchAnimTrackEditor::PopulateAddMixerItemMenu::__anon230f71670102(UMovieSceneSection* Section)
```

Лямбда AST · строки 562–577

```
561 Захват лямбды — [Track, RowIndex]
563 Если (UMovieSceneCommonAnimationTrack* CommonTrack = Cast<UMovieSceneCommonAnimationTrack>(Track))
565   Если (RowIndex != INDEX_NONE)
568     Вызывает Section->SetRowIndex(RowIndex)
569     Вызывает static_cast<UMovieSceneTrack*>(CommonTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*Section})
571   Иначе
574     Вызывает CommonTrack->AddSectionWithAutoRow(Section)
```

<a id="sym-275755"></a>

## FStitchAnimTrackEditor::PopulateAddMixerItemMenu::__anon230f71670202

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 584 · function

```
FStitchAnimTrackEditor::PopulateAddMixerItemMenu::__anon230f71670202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — [this, ObjectBindings, Skeleton, Track, SectionCallback]
585 Вызывает AddAnimationSubMenu(SubMenuBuilder, ObjectBindings, Skeleton, Track, SectionCallback)
```

<a id="sym-275756"></a>

## FStitchAnimTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 592 · function

```
TSharedPtr<SWidget> FStitchAnimTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 592–606

```
594 Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBinding, GetSequencer());
596 Если (Skeleton)
598   Объявляет — TFunction<void(UMovieSceneSection*)> SectionCallback = nullptr;
599   Объявляет — FOnGetContent HandleGetAddButtonContent = FOnGetContent::CreateSP(this, &FStitchAnimTrackEditor::BuildAddAnimationSubMenu, ObjectBinding, Skeleton, Params.ViewModel.AsWeak(), SectionCallback);
600   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AnimationText", "Stitch Animation"), HandleGetAddButtonContent, Params.ViewModel)
602 Иначе
604   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-275757"></a>

## FStitchAnimTrackEditor::OnAllowDrop

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 608 · function

```
bool FStitchAnimTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

AST · строки 608–663

```
610 Объявляет — using namespace UE::PoseSearch;
611 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
613 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>())
615   Возвращает false
618 Если (!DragDropParams.TargetObjectGuid.IsValid())
620   Возвращает false
623 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
624 Если (!SequencerPtr)
626   Возвращает false
629 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
630 Если (!FocusedSequence)
632   Возвращает false
635 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(DragDropParams.TargetObjectGuid, SequencerPtr, false);
637 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
639 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
641   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
643     Переходит к следующей итерации — continue;
646   Объявляет — UPoseSearchDatabase* PoseSearchDatabase = Cast<UPoseSearchDatabase>(AssetData.GetAsset());
648   Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
650     Объявляет — USkeleton* Skeleton = GetSkeletonFromComponent(SkeletalMeshComponent);
651     Если (PoseSearchDatabase != nullptr)
654       Объявляет — FFrameRate TickResolution = SequencerPtr->GetFocusedTickResolution();
655       Объявляет — FFrameNumber LengthInFrames = TickResolution.AsFrameNumber(3.0f);
656       Записывает в DragDropParams.FrameRange значение TRange<FFrameNumber>(DragDropParams.FrameNumber, DragDropParams.FrameNumber + LengthInFrames)
657       Возвращает true
662 Возвращает false
```

<a id="sym-275758"></a>

## FStitchAnimTrackEditor::OnDrop

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.cpp, строка 666 · function

```
FReply FStitchAnimTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

AST · строки 666–729

```
668 Объявляет — using namespace UE::PoseSearch;
669 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
671 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>())
673   Возвращает FReply::Unhandled()
676 Если (!DragDropParams.TargetObjectGuid.IsValid())
678   Возвращает FReply::Unhandled()
681 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
682 Если (!SequencerPtr)
684   Возвращает FReply::Unhandled()
687 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
688 Если (!FocusedSequence)
690   Возвращает FReply::Unhandled()
693 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(DragDropParams.TargetObjectGuid, SequencerPtr, false);
695 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAssets", "Drop Assets"));
697 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
699 Вызывает FMovieSceneTrackEditor::BeginKeying(DragDropParams.FrameNumber)
701 Объявляет — bool bAnyDropped = false;
702 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
704   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
706     Переходит к следующей итерации — continue;
709   Объявляет — UPoseSearchDatabase* PoseSearchDatabase = Cast<UPoseSearchDatabase>(AssetData.GetAsset());
710   Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
712     Объявляет — USkeleton* Skeleton = GetSkeletonFromComponent(SkeletalMeshComponent);
714     Если (PoseSearchDatabase != nullptr)
716       Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(DragDropParams.TargetObjectGuid) : nullptr;
718       Объявляет — TFunction<void(UMovieSceneSection*)> SectionCallback = nullptr;
719       Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FStitchAnimTrackEditor::AddKeyInternal, BoundObject, PoseSearchDatabase, DragDropParams.Track.Get(), DragDropParams.RowIndex, SectionCallback))
721       Записывает в bAnyDropped значение true
726 Вызывает FMovieSceneTrackEditor::EndKeying()
728 Возвращает bAnyDropped ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-275759"></a>

## FStitchAnimTrackEditor::FStitchAnimTrackEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 42 · prototype

```
FStitchAnimTrackEditor::FStitchAnimTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275736)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-275760"></a>

## FStitchAnimTrackEditor::~FStitchAnimTrackEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 45 · function

```
FStitchAnimTrackEditor::~FStitchAnimTrackEditor()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-275761"></a>

## FStitchAnimTrackEditor::CreateTrackEditor

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 53 · prototype

```
TSharedRef<ISequencerTrackEditor> FStitchAnimTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0276.md#sym-275737)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-275762"></a>

## FStitchAnimTrackEditor::OnInitialize

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 58 · prototype

```
void FStitchAnimTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-0276.md#sym-275742)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-275763"></a>

## FStitchAnimTrackEditor::OnRelease

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 59 · prototype

```
void FStitchAnimTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0276.md#sym-275743)

<a id="sym-275764"></a>

## FStitchAnimTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 60 · prototype

```
void FStitchAnimTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0276.md#sym-275744)

<a id="sym-275765"></a>

## FStitchAnimTrackEditor::HandleAssetAdded

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 61 · prototype

```
bool FStitchAnimTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0276.md#sym-275741)

<a id="sym-275766"></a>

## FStitchAnimTrackEditor::MakeSectionInterface

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 62 · prototype

```
TSharedRef<ISequencerSection> FStitchAnimTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0276.md#sym-275740)

<a id="sym-275767"></a>

## FStitchAnimTrackEditor::SupportsSequence

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 63 · prototype

```
bool FStitchAnimTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275738)

<a id="sym-275768"></a>

## FStitchAnimTrackEditor::SupportsType

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 64 · prototype

```
bool FStitchAnimTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275739)

<a id="sym-275769"></a>

## FStitchAnimTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 65 · prototype

```
TSharedPtr<SWidget> FStitchAnimTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0276.md#sym-275756)

<a id="sym-275770"></a>

## FStitchAnimTrackEditor::OnAllowDrop

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 66 · prototype

```
bool FStitchAnimTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0276.md#sym-275757)

<a id="sym-275771"></a>

## FStitchAnimTrackEditor::OnDrop

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 67 · prototype

```
FReply FStitchAnimTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0276.md#sym-275758)

<a id="sym-275772"></a>

## FStitchAnimTrackEditor::BuildAddAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 72 · prototype

```
TSharedRef<SWidget> FStitchAnimTrackEditor::BuildAddAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel,TFunction<void (UMovieSceneSection *)> InSectionCallback=nullptr)
```

[Разбор связанной реализации](symbols-0276.md#sym-275746)

Комментарий исходника

```
Animation sub menu
```

<a id="sym-275773"></a>

## FStitchAnimTrackEditor::BuildAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 73 · prototype

```
TSharedRef<SWidget> FStitchAnimTrackEditor::BuildAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback=nullptr)
```

[Разбор связанной реализации](symbols-0276.md#sym-275747)

<a id="sym-275774"></a>

## FStitchAnimTrackEditor::AddAnimationSubMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 74 · prototype

```
void FStitchAnimTrackEditor::AddAnimationSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,USkeleton * Skeleton,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback=nullptr)
```

[Разбор связанной реализации](symbols-0276.md#sym-275748)

<a id="sym-275775"></a>

## FStitchAnimTrackEditor::OnAnimationDatabaseAssetSelected

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 77 · prototype

```
void FStitchAnimTrackEditor::OnAnimationDatabaseAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

[Разбор связанной реализации](symbols-0276.md#sym-275749)

Комментарий исходника

```
Animation asset selected
```

<a id="sym-275776"></a>

## FStitchAnimTrackEditor::OnAnimationDatabaseAssetEnterPressed

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 80 · prototype

```
void FStitchAnimTrackEditor::OnAnimationDatabaseAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

[Разбор связанной реализации](symbols-0276.md#sym-275750)

Комментарий исходника

```
Animation asset enter pressed
```

<a id="sym-275777"></a>

## FStitchAnimTrackEditor::AddKeyInternal

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 83 · prototype

```
FKeyPropertyResult FStitchAnimTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UPoseSearchDatabase * PoseSearchDatabase,UMovieSceneTrack * Track,int32 RowIndex,TFunction<void (UMovieSceneSection *)> InSectionCallback)
```

[Разбор связанной реализации](symbols-0276.md#sym-275751)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-275778"></a>

## FStitchAnimTrackEditor::GetHandledMixerItemClass

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 86 · prototype

```
const UClass * FStitchAnimTrackEditor::GetHandledMixerItemClass() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275752)

Комментарий исходника

```
IMovieSceneAnimMixerItemMenuProvider interface
```

<a id="sym-275779"></a>

## FStitchAnimTrackEditor::PopulateAddMixerItemMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 87 · prototype

```
void FStitchAnimTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0276.md#sym-275753)

<a id="sym-275780"></a>

## FStitchAnimTrackEditor::PopulateObjectBindingAnimationMenu

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 88 · prototype

```
void FStitchAnimTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

[Разбор связанной реализации](symbols-0276.md#sym-275745)

<a id="sym-275781"></a>

## FStitchAnimSection::FStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 100 · prototype

```
FStitchAnimSection::FStitchAnimSection(UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-0276.md#sym-275727)

Комментарий исходника

```
Constructor.
```

<a id="sym-275782"></a>

## FStitchAnimSection::~FStitchAnimSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 103 · prototype

```
FStitchAnimSection::~FStitchAnimSection()
```

[Разбор связанной реализации](symbols-0276.md#sym-275728)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-275783"></a>

## FStitchAnimSection::GetSectionObject

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 109 · prototype

```
UMovieSceneSection * FStitchAnimSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0276.md#sym-275729)

<a id="sym-275784"></a>

## FStitchAnimSection::GetIconBrush

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 110 · prototype

```
const FSlateBrush * FStitchAnimSection::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275730)

<a id="sym-275785"></a>

## FStitchAnimSection::GetSectionTitle

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 111 · prototype

```
FText FStitchAnimSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275731)

<a id="sym-275786"></a>

## FStitchAnimSection::GetSectionToolTip

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 112 · prototype

```
FText FStitchAnimSection::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275732)

<a id="sym-275787"></a>

## FStitchAnimSection::GetSectionHeight

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 113 · prototype

```
float FStitchAnimSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275733)

<a id="sym-275788"></a>

## FStitchAnimSection::GetContentPadding

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 114 · prototype

```
FMargin FStitchAnimSection::GetContentPadding() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275734)

<a id="sym-275789"></a>

## FStitchAnimSection::OnPaintSection

Plugins/Experimental/MovieScenePoseSearchTracks/Source/MovieScenePoseSearchTracksEditor/Private/TrackEditors/StitchAnimTrackEditor.h, строка 115 · prototype

```
int32 FStitchAnimSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275735)

<a id="sym-275790"></a>

## FMeshAddAssetUserData::GetInputs

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MeshAddAssetUserData.cpp, строка 18 · function

```
TArray<TPair<FText,const UScriptStruct * >> FMeshAddAssetUserData::GetInputs() const
```

AST · строки 18–26

```
20 Объявляет — TArray<TPair<FText, const UScriptStruct*>> Inputs;
22 Вызывает Inputs.Emplace(TextInputMesh, UE::Mutable::FMeshAdapter::StaticStruct())
23 Вызывает Inputs.Emplace(TextInputAssetUserData, FMutableAssetUserData::StaticStruct())
25 Возвращает Inputs
```

<a id="sym-275791"></a>

## FMeshAddAssetUserData::GetOutput

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MeshAddAssetUserData.cpp, строка 29 · function

```
TPair<FText,const UScriptStruct * > FMeshAddAssetUserData::GetOutput() const
```

AST · строки 29–32

```
31 Возвращает MakeTuple(LOCTEXT("Mesh", "Mesh"), UE::Mutable::FMeshAdapter::StaticStruct())
```

<a id="sym-275792"></a>

## FMeshAddAssetUserData::Evaluate

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MeshAddAssetUserData.cpp, строка 35 · function

```
void FMeshAddAssetUserData::Evaluate(UE::Mutable::FContext & Context) const
```

AST · строки 35–47

```
37 Объявляет — UE::Mutable::FValue InputMesh = UE::Mutable::CopyOrMove(Context.GetInput(TextInputMesh));
38 Объявляет — UE::Mutable::FMeshAdapter& MeshAdapter = InputMesh.Get<UE::Mutable::FMeshAdapter>();
40 Объявляет — UE::Mutable::FValueConst InputAssetUserData = Context.GetInput(TextInputAssetUserData);
41 Объявляет — const FMutableAssetUserData& AssetUserData = InputAssetUserData.Get<FMutableAssetUserData>();
43 Вызывает MeshAdapter.GetPrivate()->AssetUserData.Add(UE::Mutable::Private::TPassthroughObjectPtr<UAssetUserData>(AssetUserData.AssetUserData))
46 Вызывает Context.SetOutput(MoveTemp(InputMesh))
```

<a id="sym-275793"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MutableAssetUserDataModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FMutableAssetUserDataModule,MutableAssetUserData)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-275794"></a>

## FMutableAssetUserDataModule::StartupModule

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MutableAssetUserDataModule.cpp, строка 12 · function

```
void FMutableAssetUserDataModule::StartupModule()
```

AST · строки 12–17

```
14 Объявляет — ICustomizableObjectModule& Module = ICustomizableObjectModule::Get();
16 Вызывает Module.RegisterExternalOperation(FMeshAddAssetUserData::StaticStruct())
```

<a id="sym-275795"></a>

## FMutableAssetUserDataModule::ShutdownModule

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Private/MutableAssetUserDataModule.cpp, строка 20 · function

```
void FMutableAssetUserDataModule::ShutdownModule()
```

AST · строки 20–25

```
22 Объявляет — ICustomizableObjectModule& Module = ICustomizableObjectModule::Get();
24 Вызывает Module.UnregisterExternalOperation(FMeshAddAssetUserData::StaticStruct())
```

<a id="sym-275796"></a>

## FMeshAddAssetUserData::~FMeshAddAssetUserData

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MeshAddAssetUserData.h, строка 15 · prototype

```
FMeshAddAssetUserData::~FMeshAddAssetUserData()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-275797"></a>

## FMeshAddAssetUserData::GetInputs

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MeshAddAssetUserData.h, строка 16 · prototype

```
TArray<TPair<FText,const UScriptStruct * >> FMeshAddAssetUserData::GetInputs() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275790)

<a id="sym-275798"></a>

## FMeshAddAssetUserData::GetOutput

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MeshAddAssetUserData.h, строка 17 · prototype

```
TPair<FText,const UScriptStruct * > FMeshAddAssetUserData::GetOutput() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275791)

<a id="sym-275799"></a>

## FMeshAddAssetUserData::Evaluate

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MeshAddAssetUserData.h, строка 18 · prototype

```
void FMeshAddAssetUserData::Evaluate(UE::Mutable::FContext & Context) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275792)

<a id="sym-275800"></a>

## FMutableAssetUserDataModule::StartupModule

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MutableAssetUserDataModule.h, строка 10 · prototype

```
void FMutableAssetUserDataModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275794)

<a id="sym-275801"></a>

## FMutableAssetUserDataModule::ShutdownModule

Plugins/Experimental/MutableAssetUserData/Source/MutableAssetUserData/Public/MutableAssetUserDataModule.h, строка 11 · prototype

```
void FMutableAssetUserDataModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275795)

<a id="sym-275802"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 9 · function

```
IMPLEMENT_MODULE(FMutableClothingModule,MutableClothing)
```

Границы Ctags · строки 9–15

```
14 Пустое тело функции.
```

<a id="sym-275803"></a>

## FMutableClothingModule::ShutdownModule

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 18 · function

```
void FMutableClothingModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-275804"></a>

## FMutableClothingModule::UpdateClothSimulationLOD

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 22 · function

```
bool FMutableClothingModule::UpdateClothSimulationLOD(int32 InSimulationLODIndex,UClothingAssetCommon & InOutClothingAsset,TConstArrayView<TArrayView<FMeshToMeshVertData>> InOutAttachedLODsRenderData)
```

AST с фрагментами · строки 22–301

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MutableClothing_UpdateClothSimulationLOD)
29 Вызывает check(InOutClothingAsset.LodData.IsValidIndex(InSimulationLODIndex))
31 Если (!InOutAttachedLODsRenderData.Num())
33   Возвращает false
36 Объявляет — FClothLODDataCommon& ClothingSimData = InOutClothingAsset.LodData[InSimulationLODIndex];
37 Объявляет — const int32 NumSimulationVertices = ClothingSimData.PhysicalMeshData.Vertices.Num();
39 Объявляет — TBitArray<> VertexRemoveMask;
40 Вызывает VertexRemoveMask.Init(true, NumSimulationVertices)
42 Объявляет — int32 NumInvalidIndicesFound = 0;
43 Цикл — for (int32 RenderDataIndex = 0; RenderDataIndex < InOutAttachedLODsRenderData.Num(); ++RenderDataIndex)
45   Перебор — for (const FMeshToMeshVertData& VertClothData : InOutAttachedLODsRenderData[RenderDataIndex])
47     Объявляет — const uint16* Indices = VertClothData.SourceMeshVertIndices;
49     Если (Indices[0] < NumSimulationVertices)
51       Записывает в VertexRemoveMask[Indices[0]] значение false
54     Если (Indices[1] < NumSimulationVertices)
56       Записывает в VertexRemoveMask[Indices[1]] значение false
59     Если (Indices[2] < NumSimulationVertices)
61       Записывает в VertexRemoveMask[Indices[2]] значение false
64     Ветка препроцессора — #if DO_CHECK
65       Обновляет NumInvalidIndicesFound операцией += с static_cast<int32>(Indices[0] >= NumSimulationVertices) + static_cast<int32>(Indices[1] >= NumSimulationVertices) + static_cast<int32>(Indices[2] >= NumSimulationVertices)
73 Если (NumInvalidIndicesFound > 0)
75   Вызывает UE_LOGF(LogMutableClothing, Error, "Invalid clothing render data indices found.")
78 Объявляет — const int32 FirstRemoved = VertexRemoveMask.Find(true);
79 Если (FirstRemoved == INDEX_NONE)
82   Возвращает false
85 Объявляет — TArray<int32> MeshToMeshIndexRemap;
86 Вызывает MeshToMeshIndexRemap.SetNumUninitialized(NumSimulationVertices)
88 Цикл — for (int32 Index = 0; Index < FirstRemoved; ++Index)
90   Записывает в MeshToMeshIndexRemap[Index] значение Index
93 Объявляет — int32 NewMeshVerticesNum = FirstRemoved;
95 Цикл — for (int32 Index = FirstRemoved; Index < NumSimulationVertices; ++Index)
97   Записывает в MeshToMeshIndexRemap[Index] значение !VertexRemoveMask[Index] ? NewMeshVerticesNum++ : INDEX_NONE
101 Перебор — for (const TArrayView<FMeshToMeshVertData>& VertDataView : InOutAttachedLODsRenderData)
103   Перебор — for (FMeshToMeshVertData& MeshToMeshVertData : VertDataView)
105     Записывает в MeshToMeshVertData.SourceMeshVertIndices[0] значение MeshToMeshIndexRemap[MeshToMeshVertData.SourceMeshVertIndices[0]]
106     Записывает в MeshToMeshVertData.SourceMeshVertIndices[1] значение MeshToMeshIndexRemap[MeshToMeshVertData.SourceMeshVertIndices[1]]
107     Записывает в MeshToMeshVertData.SourceMeshVertIndices[2] значение MeshToMeshIndexRemap[MeshToMeshVertData.SourceMeshVertIndices[2]]
110   Ветка препроцессора — #if DO_CHECK
111     Объявляет — int32 NumUnmappedVertices = 0;
112     Перебор — for (FMeshToMeshVertData& MeshToMeshVertData : VertDataView)
114       Обновляет NumUnmappedVertices операцией += с static_cast<int32>( (MeshToMeshVertData.SourceMeshVertIndices[0] == INDEX_NONE) | (MeshToMeshVertData.SourceMeshVertIndices[1] == INDEX_NONE) | (MeshToMeshVertData.SourceMeshVertIndices[2] == INDEX_NONE) )
120     Вызывает check(NumUnmappedVertices == 0)
124 Объявляет — const auto CopyIfUsed = [&VertexRemoveMask](auto& Dst, const auto& Src) { const int32 SrcNumElems = Src.Num(); for (int32 Idx = 0, DstNumElems = 0; Idx < SrcNumElems; ++Idx) { if (!VertexRemoveMask[Idx]) { Dst[DstNumElems++] = Src[Idx]; } } };
136 Объявляет — FClothLODDataCommon ResultClothingSimData;
138 Вызывает ResultClothingSimData.PhysicalMeshData.Vertices.SetNum(NewMeshVerticesNum)
139 Вызывает ResultClothingSimData.PhysicalMeshData.Normals.SetNum(NewMeshVerticesNum)
140 Вызывает ResultClothingSimData.PhysicalMeshData.BoneData.SetNum(NewMeshVerticesNum)
141 Вызывает ResultClothingSimData.PhysicalMeshData.InverseMasses.SetNum(NewMeshVerticesNum)
143 Вызывает CopyIfUsed(ResultClothingSimData.PhysicalMeshData.Vertices, ClothingSimData.PhysicalMeshData.Vertices)
144 Вызывает CopyIfUsed(ResultClothingSimData.PhysicalMeshData.Normals, ClothingSimData.PhysicalMeshData.Normals)
145 Вызывает CopyIfUsed(ResultClothingSimData.PhysicalMeshData.BoneData, ClothingSimData.PhysicalMeshData.BoneData)
146 Вызывает CopyIfUsed(ResultClothingSimData.PhysicalMeshData.InverseMasses, ClothingSimData.PhysicalMeshData.InverseMasses)
148 Объявляет — const TMap<uint32, FPointWeightMap>& SourceWeightMaps = ClothingSimData.PhysicalMeshData.WeightMaps;
149 Объявляет — TMap<uint32, FPointWeightMap>& DestWeightMaps = ResultClothingSimData.PhysicalMeshData.WeightMaps;
151 Перебор — for (const TPair<uint32, FPointWeightMap>& WeightMap : SourceWeightMaps)
153   Если (WeightMap.Value.Values.Num() > 0)
155     Объявляет — FPointWeightMap& NewWeightMap = ResultClothingSimData.PhysicalMeshData.AddWeightMap(WeightMap.Key);
156     Вызывает NewWeightMap.Values.SetNum(NewMeshVerticesNum)
158     Вызывает CopyIfUsed(NewWeightMap.Values, WeightMap.Value.Values)
162 Объявляет — const TArray<int32>& IndexMap = MeshToMeshIndexRemap;
163 Объявляет — const auto TrimAndRemapTriangles = [&IndexMap](TArray<uint32>& Dst, const TArray<uint32>& Src) -> int32 { check(Src.Num() % 3 == 0); const int32 SrcNumElems = Src.Num(); int32 DstNumElems = 0; for (int32 Idx = 0; Idx < SrcNumElems; Idx += 3) { const int32 Idx0 = IndexMap[Src[Idx + 0]]; const int32 Idx1 = IndexMap[Src[Idx + 1]]; const int32 Idx2 = IndexMap[Src[Idx + 2]]; // triangles are only copied if all vertices are used. if (!((Idx0 < 0) | (Idx1 < 0) | (Idx2 < 0))) { Dst[DstNumElems + 0] = Idx0; Dst[DstNumElems + 1] = Idx1; Dst[DstNumElems + 2] = Idx2; DstNumElems += 3; } } return DstNumElems; };
190 Вызывает ResultClothingSimData.PhysicalMeshData.Indices.SetNum(ClothingSimData.PhysicalMeshData.Indices.Num())
191 Объявляет — const int32 NumRemainingIndices = TrimAndRemapTriangles( ResultClothingSimData.PhysicalMeshData.Indices, ClothingSimData.PhysicalMeshData.Indices);
194 Вызывает ResultClothingSimData.PhysicalMeshData.Indices.SetNum(NumRemainingIndices, EAllowShrinking::No)
196 Объявляет — const auto TrimAndRemapVertexSet = [&IndexMap](TSet<int32>& Dst, const TSet<int32>& Src) { Dst.Reserve(Src.Num()); for(const int32 SrcIdx : Src) { const int32 MappedIdx = IndexMap[SrcIdx]; if (MappedIdx >= 0) { Dst.Add(MappedIdx); } } };
210 Вызывает TrimAndRemapVertexSet( ResultClothingSimData.PhysicalMeshData.SelfCollisionVertexSet, ClothingSimData.PhysicalMeshData.SelfCollisionVertexSet)
215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MutableClothing_BuildClothTetherData)
217 Объявляет — auto TrimAndRemapTethers = [&IndexMap](FClothTetherData& Dst, const FClothTetherData& Src) { Dst.Tethers.Reserve(Src.Tethers.Num()); for (const TArray<TTuple<int32, int32, float>>& SrcTetherCluster : Src.Tethers) { TArray<TTuple<int32, int32, float>>& DstTetherCluster = Dst.Tethers.Emplace_GetRef(); DstTetherCluster.Reserve(SrcTetherCluster.Num()); for (const TTuple<int32, int32, float>& Tether : SrcTetherCluster) { const int32 Index0 = IndexMap[Tether.Get<0>()]; const int32 Index1 = IndexMap[Tether.Get<1>()]; if ((Index0 >= 0) & (Index1 >= 0)) { DstTetherCluster.Emplace(Index0, Index1, Tether.Get<2>()); } } if (!DstTetherCluster.Num()) { Dst.Tethers.RemoveAt(Dst.Tethers.Num() - 1, 1, EAllowShrinking::No); } } };
241 Вызывает TrimAndRemapTethers( ResultClothingSimData.PhysicalMeshData.GeodesicTethers, ClothingSimData.PhysicalMeshData.GeodesicTethers)
245 Вызывает TrimAndRemapTethers( ResultClothingSimData.PhysicalMeshData.EuclideanTethers, ClothingSimData.PhysicalMeshData.EuclideanTethers)
250 Записывает в ClothingSimData.PhysicalMeshData значение MoveTemp(ResultClothingSimData.PhysicalMeshData)
252 Если (ClothingSimData.TransitionUpSkinData.Num())
254   Вызывает ResultClothingSimData.TransitionUpSkinData.SetNum(NewMeshVerticesNum)
255   Вызывает CopyIfUsed(ResultClothingSimData.TransitionUpSkinData, ClothingSimData.TransitionUpSkinData)
257   Записывает в ClothingSimData.TransitionUpSkinData значение MoveTemp(ResultClothingSimData.TransitionUpSkinData)
260 Если (ClothingSimData.TransitionDownSkinData.Num())
262   Вызывает ResultClothingSimData.TransitionDownSkinData.SetNum(NewMeshVerticesNum)
263   Вызывает CopyIfUsed(ResultClothingSimData.TransitionDownSkinData, ClothingSimData.TransitionDownSkinData)
265   Записывает в ClothingSimData.TransitionDownSkinData значение MoveTemp(ResultClothingSimData.TransitionDownSkinData)
268 Объявляет — auto RemapTransitionMeshToMeshVertData = [](TArray<FMeshToMeshVertData>& InOutVertData, TArray<int32>& IndexMap) { for (FMeshToMeshVertData& VertData : InOutVertData) { uint16* Indices = VertData.SourceMeshVertIndices; Indices[0] = (uint16)IndexMap[Indices[0]]; Indices[1] = (uint16)IndexMap[Indices[1]]; Indices[2] = (uint16)IndexMap[Indices[2]]; } };
279 Если (InOutClothingAsset.LodData.Num() > InSimulationLODIndex + 1)
281   Объявляет — TArray<FMeshToMeshVertData>& NextLodTransitionData = InOutClothingAsset.LodData[InSimulationLODIndex + 1].TransitionUpSkinData;
283   Если (NextLodTransitionData.Num())
285     Вызывает RemapTransitionMeshToMeshVertData(NextLodTransitionData, MeshToMeshIndexRemap)
289 Если (InSimulationLODIndex - 1 >= 0)
291   Объявляет — TArray<FMeshToMeshVertData>& PrevLodTransitionData = InOutClothingAsset.LodData[InSimulationLODIndex - 1].TransitionDownSkinData;
293   Если (PrevLodTransitionData.Num())
295     Вызывает RemapTransitionMeshToMeshVertData(PrevLodTransitionData, MeshToMeshIndexRemap)
300 Возвращает true
```

<a id="sym-275805"></a>

## FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380102

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 125 · function

```
FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380102(auto& Dst, const auto& Src)
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [&VertexRemoveMask]
126 Объявляет — const int32 SrcNumElems = Src.Num();
127 Цикл — for (int32 Idx = 0, DstNumElems = 0; Idx < SrcNumElems; ++Idx)
129   Если (!VertexRemoveMask[Idx])
131     Записывает в Dst[DstNumElems++] значение Src[Idx]
```

<a id="sym-275806"></a>

## FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380202

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 164 · function

```
int32 FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380202(TArray<uint32>& Dst, const TArray<uint32>& Src)
```

Лямбда AST · строки 164–188

```
163 Захват лямбды — [&IndexMap]
165 Вызывает check(Src.Num() % 3 == 0)
167 Объявляет — const int32 SrcNumElems = Src.Num();
169 Объявляет — int32 DstNumElems = 0;
170 Цикл — for (int32 Idx = 0; Idx < SrcNumElems; Idx += 3)
172   Объявляет — const int32 Idx0 = IndexMap[Src[Idx + 0]];
173   Объявляет — const int32 Idx1 = IndexMap[Src[Idx + 1]];
174   Объявляет — const int32 Idx2 = IndexMap[Src[Idx + 2]];
177   Если (!((Idx0 < 0) | (Idx1 < 0) | (Idx2 < 0)))
179     Записывает в Dst[DstNumElems + 0] значение Idx0
180     Записывает в Dst[DstNumElems + 1] значение Idx1
181     Записывает в Dst[DstNumElems + 2] значение Idx2
183     Обновляет DstNumElems операцией += с 3
187 Возвращает DstNumElems
```

<a id="sym-275807"></a>

## FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380302

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 197 · function

```
FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380302(TSet<int32>& Dst, const TSet<int32>& Src)
```

Лямбда AST · строки 197–208

```
196 Захват лямбды — [&IndexMap]
198 Вызывает Dst.Reserve(Src.Num())
199 Перебор — for(const int32 SrcIdx : Src)
201   Объявляет — const int32 MappedIdx = IndexMap[SrcIdx];
203   Если (MappedIdx >= 0)
205     Вызывает Dst.Add(MappedIdx)
```

<a id="sym-275808"></a>

## FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380402

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 218 · function

```
FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380402(FClothTetherData& Dst, const FClothTetherData& Src)
```

Лямбда AST · строки 218–239

```
217 Захват лямбды — [&IndexMap]
219 Вызывает Dst.Tethers.Reserve(Src.Tethers.Num())
220 Перебор — for (const TArray<TTuple<int32, int32, float>>& SrcTetherCluster : Src.Tethers)
222   Объявляет — TArray<TTuple<int32, int32, float>>& DstTetherCluster = Dst.Tethers.Emplace_GetRef();
223   Вызывает DstTetherCluster.Reserve(SrcTetherCluster.Num())
224   Перебор — for (const TTuple<int32, int32, float>& Tether : SrcTetherCluster)
226     Объявляет — const int32 Index0 = IndexMap[Tether.Get<0>()];
227     Объявляет — const int32 Index1 = IndexMap[Tether.Get<1>()];
228     Если ((Index0 >= 0) & (Index1 >= 0))
230       Вызывает DstTetherCluster.Emplace(Index0, Index1, Tether.Get<2>())
234   Если (!DstTetherCluster.Num())
236     Вызывает Dst.Tethers.RemoveAt(Dst.Tethers.Num() - 1, 1, EAllowShrinking::No)
```

<a id="sym-275809"></a>

## FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380502

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 269 · function

```
FMutableClothingModule::UpdateClothSimulationLOD::__anon5cac57380502(TArray<FMeshToMeshVertData>& InOutVertData, TArray<int32>& IndexMap)
```

Лямбда AST · строки 269–277

```
268 Захват лямбды — []
270 Перебор — for (FMeshToMeshVertData& VertData : InOutVertData)
272   Объявляет — uint16* Indices = VertData.SourceMeshVertIndices;
273   Записывает в Indices[0] значение (uint16)IndexMap[Indices[0]]
274   Записывает в Indices[1] значение (uint16)IndexMap[Indices[1]]
275   Записывает в Indices[2] значение (uint16)IndexMap[Indices[2]]
```

<a id="sym-275810"></a>

## FMutableClothingModule::FixLODTransitionMappings

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 304 · function

```
void FMutableClothingModule::FixLODTransitionMappings(int32 SimulationLODIndex,UClothingAssetCommon & InOutClothingAsset)
```

AST с фрагментами · строки 304–454

```
308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MutableClothingModule_FixLODTransitionMappings)
310 Вызывает check(InOutClothingAsset.LodData.IsValidIndex(SimulationLODIndex))
312 Операция — struct FMeshPhysicsDesc { const TArray<FVector3f>& Vertices; const TArray<FVector3f>& Normals; const TArray<uint32>& Indices; }
319 Объявляет — auto RebindVertex = [](const FMeshPhysicsDesc& Mesh, const FVector3f& InPosition, const FVector3f& InNormal, FMeshToMeshVertData& Out) { const FVector3f Normal = InNormal; // We don't have the mesh tangent, find something plausible.
		FVector3f Tan0, Tan1;
		Normal.FindBestAxisVectors(Tan0, Tan1);
		const FVector3f Tangent = Tan0;
		
		// Some of the math functions take as argument FVector, we'd want to be FVector3f. // This should be changed once support for the single type in the FMath functions is added. const FVector Position = (FVector)InPosition; int32 BestBaseTriangleIdx = INDEX_NONE; FVector::FReal BestDistanceSq = TNumericLimits<FVector::FReal>::Max(); const int32 NumIndices = Mesh.Indices.Num(); check(NumIndices % 3 == 0); for (int32 I = 0; I < NumIndices; I += 3) { const FVector& A = (FVector)Mesh.Vertices[Mesh.Indices[I + 0]]; const FVector& B = (FVector)Mesh.Vertices[Mesh.Indices[I + 1]]; const FVector& C = (FVector)Mesh.Vertices[Mesh.Indices[I + 2]]; FVector ClosestTrianglePoint = FMath::ClosestPointOnTriangleToPoint(Position, (FVector)A, (FVector)B, (FVector)C); const FVector::FReal CurrentDistSq = (ClosestTrianglePoint - Position).SizeSquared(); if (CurrentDistSq < BestDistanceSq) { BestDistanceSq = CurrentDistSq; BestBaseTriangleIdx = I; } } check(BestBaseTriangleIdx >= 0); auto ComputeBaryCoordsAndDist = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& P) -> FVector4f { FPlane4f TrianglePlane(A, B, C); const FVector3f PointOnTriPlane = FVector3f::PointPlaneProject(P, TrianglePlane); const FVector3f BaryCoords = (FVector3f)FMath::ComputeBaryCentric2D((FVector)PointOnTriPlane, (FVector)A, (FVector)B, (FVector)C); return FVector4f(BaryCoords, TrianglePlane.PlaneDot((FVector3f)P)); }; const FVector3f& A = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 0]]; const FVector3f& B = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 1]]; const FVector3f& C = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 2]]; Out.PositionBaryCoordsAndDist = ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position ); Out.NormalBaryCoordsAndDist = ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position + Normal ); Out.TangentBaryCoordsAndDist = ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position + Tangent ); Out.SourceMeshVertIndices[0] = (uint16)Mesh.Indices[BestBaseTriangleIdx + 0]; Out.SourceMeshVertIndices[1] = (uint16)Mesh.Indices[BestBaseTriangleIdx + 1]; Out.SourceMeshVertIndices[2] = (uint16)Mesh.Indices[BestBaseTriangleIdx + 2]; };
377 Объявляет — auto RecreateTransitionData = [&RebindVertex]( const FMeshPhysicsDesc& ToMesh, const FMeshPhysicsDesc& FromMesh, TArray<FMeshToMeshVertData>& InOutTransitionData) { if (!InOutTransitionData.Num()) { return; } const int32 TransitionDataNum = InOutTransitionData.Num(); for (int32 I = 0; I < TransitionDataNum; ++I) { FMeshToMeshVertData& VertData = InOutTransitionData[I]; uint16* Indices = VertData.SourceMeshVertIndices; // If any original indices are missing but the vertex is still alive rebind the vertex. // In general, the number of rebinds should be small. // Currently, if any index is missing we rebind to the closest triangle but it could be nice to use the remaining indices, // if any, to find the most appropriate triangle to bind to. const bool bNeedsRebind = (Indices[0] == 0xFFFF) | (Indices[1] == 0xFFFF) | (Indices[2] == 0xFFFF); if (bNeedsRebind) { RebindVertex(ToMesh, FromMesh.Vertices[I], FromMesh.Normals[I], VertData); } } };
406 Объявляет — const int32 NumLODs = InOutClothingAsset.LodData.Num();
408 Объявляет — const FMeshPhysicsDesc CurrentPhysicsMesh { InOutClothingAsset.LodData[SimulationLODIndex].PhysicalMeshData.Vertices, InOutClothingAsset.LodData[SimulationLODIndex].PhysicalMeshData.Normals, InOutClothingAsset.LodData[SimulationLODIndex].PhysicalMeshData.Indices };
413 Если (SimulationLODIndex + 1 < NumLODs && InOutClothingAsset.LodData[SimulationLODIndex].TransitionDownSkinData.Num())
416   Объявляет — const FMeshPhysicsDesc TransitionUpTarget { InOutClothingAsset.LodData[SimulationLODIndex + 1].PhysicalMeshData.Vertices, InOutClothingAsset.LodData[SimulationLODIndex + 1].PhysicalMeshData.Normals, InOutClothingAsset.LodData[SimulationLODIndex + 1].PhysicalMeshData.Indices };
421   Если (TransitionUpTarget.Vertices.Num())
423     Вызывает RecreateTransitionData( TransitionUpTarget, CurrentPhysicsMesh, InOutClothingAsset.LodData[SimulationLODIndex].TransitionDownSkinData)
428   Иначе
430     Вызывает InOutClothingAsset.LodData[SimulationLODIndex].TransitionDownSkinData.Empty()
434 Если (SimulationLODIndex - 1 >= 0 && InOutClothingAsset.LodData[SimulationLODIndex].TransitionUpSkinData.Num())
437   Объявляет — FMeshPhysicsDesc TransitionDownTarget { InOutClothingAsset.LodData[SimulationLODIndex - 1].PhysicalMeshData.Vertices, InOutClothingAsset.LodData[SimulationLODIndex - 1].PhysicalMeshData.Normals, InOutClothingAsset.LodData[SimulationLODIndex - 1].PhysicalMeshData.Indices };
442   Если (TransitionDownTarget.Vertices.Num())
444     Вызывает RecreateTransitionData( TransitionDownTarget, CurrentPhysicsMesh, InOutClothingAsset.LodData[SimulationLODIndex].TransitionUpSkinData)
449   Иначе
451     Вызывает InOutClothingAsset.LodData[SimulationLODIndex].TransitionUpSkinData.Empty()
```

<a id="sym-275811"></a>

## FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380602

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 320 · function

```
FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380602(const FMeshPhysicsDesc& Mesh, const FVector3f& InPosition, const FVector3f& InNormal, FMeshToMeshVertData& Out)
```

Лямбда AST · строки 320–375

```
319 Захват лямбды — []
321 Объявляет — const FVector3f Normal = InNormal;
324 Объявляет — FVector3f Tan0, Tan1;
325 Вызывает Normal.FindBestAxisVectors(Tan0, Tan1)
326 Объявляет — const FVector3f Tangent = Tan0;
330 Объявляет — const FVector Position = (FVector)InPosition;
331 Объявляет — int32 BestBaseTriangleIdx = INDEX_NONE;
332 Объявляет — FVector::FReal BestDistanceSq = TNumericLimits<FVector::FReal>::Max();
334 Объявляет — const int32 NumIndices = Mesh.Indices.Num();
335 Вызывает check(NumIndices % 3 == 0)
337 Цикл — for (int32 I = 0; I < NumIndices; I += 3)
339   Объявляет — const FVector& A = (FVector)Mesh.Vertices[Mesh.Indices[I + 0]];
340   Объявляет — const FVector& B = (FVector)Mesh.Vertices[Mesh.Indices[I + 1]];
341   Объявляет — const FVector& C = (FVector)Mesh.Vertices[Mesh.Indices[I + 2]];
343   Объявляет — FVector ClosestTrianglePoint = FMath::ClosestPointOnTriangleToPoint(Position, (FVector)A, (FVector)B, (FVector)C);
345   Объявляет — const FVector::FReal CurrentDistSq = (ClosestTrianglePoint - Position).SizeSquared();
346   Если (CurrentDistSq < BestDistanceSq)
348     Записывает в BestDistanceSq значение CurrentDistSq
349     Записывает в BestBaseTriangleIdx значение I
353 Вызывает check(BestBaseTriangleIdx >= 0)
355 Объявляет — auto ComputeBaryCoordsAndDist = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& P) -> FVector4f { FPlane4f TrianglePlane(A, B, C); const FVector3f PointOnTriPlane = FVector3f::PointPlaneProject(P, TrianglePlane); const FVector3f BaryCoords = (FVector3f)FMath::ComputeBaryCentric2D((FVector)PointOnTriPlane, (FVector)A, (FVector)B, (FVector)C); return FVector4f(BaryCoords, TrianglePlane.PlaneDot((FVector3f)P)); };
365 Объявляет — const FVector3f& A = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 0]];
366 Объявляет — const FVector3f& B = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 1]];
367 Объявляет — const FVector3f& C = Mesh.Vertices[Mesh.Indices[BestBaseTriangleIdx + 2]];
369 Записывает в Out.PositionBaryCoordsAndDist значение ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position )
370 Записывает в Out.NormalBaryCoordsAndDist значение ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position + Normal )
371 Записывает в Out.TangentBaryCoordsAndDist значение ComputeBaryCoordsAndDist(A, B, C, (FVector3f)Position + Tangent )
372 Записывает в Out.SourceMeshVertIndices[0] значение (uint16)Mesh.Indices[BestBaseTriangleIdx + 0]
373 Записывает в Out.SourceMeshVertIndices[1] значение (uint16)Mesh.Indices[BestBaseTriangleIdx + 1]
374 Записывает в Out.SourceMeshVertIndices[2] значение (uint16)Mesh.Indices[BestBaseTriangleIdx + 2]
```

<a id="sym-275812"></a>

## FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380602::__anon5cac57380702

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 356 · function

```
FVector4f FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380602::__anon5cac57380702(const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& P)
```

Лямбда AST · строки 356–363

```
355 Захват лямбды — []
357 Объявляет — FPlane4f TrianglePlane(A, B, C);
359 Объявляет — const FVector3f PointOnTriPlane = FVector3f::PointPlaneProject(P, TrianglePlane);
360 Объявляет — const FVector3f BaryCoords = (FVector3f)FMath::ComputeBaryCentric2D((FVector)PointOnTriPlane, (FVector)A, (FVector)B, (FVector)C);
362 Возвращает FVector4f(BaryCoords, TrianglePlane.PlaneDot((FVector3f)P))
```

<a id="sym-275813"></a>

## FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380802

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.cpp, строка 379 · function

```
FMutableClothingModule::FixLODTransitionMappings::__anon5cac57380802( const FMeshPhysicsDesc& ToMesh, const FMeshPhysicsDesc& FromMesh, TArray<FMeshToMeshVertData>& InOutTransitionData)
```

Лямбда AST · строки 379–404

```
377 Захват лямбды — [&RebindVertex]
380 Если (!InOutTransitionData.Num())
382   Завершает вызов без значения
385 Объявляет — const int32 TransitionDataNum = InOutTransitionData.Num();
387 Цикл — for (int32 I = 0; I < TransitionDataNum; ++I)
389   Объявляет — FMeshToMeshVertData& VertData = InOutTransitionData[I];
390   Объявляет — uint16* Indices = VertData.SourceMeshVertIndices;
397   Объявляет — const bool bNeedsRebind = (Indices[0] == 0xFFFF) | (Indices[1] == 0xFFFF) | (Indices[2] == 0xFFFF);
399   Если (bNeedsRebind)
401     Вызывает RebindVertex(ToMesh, FromMesh.Vertices[I], FromMesh.Normals[I], VertData)
```

<a id="sym-275814"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMutableClothing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-275815"></a>

## FMutableClothingModule::StartupModule

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.h, строка 17 · prototype

```
UE_API void FMutableClothingModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-275816"></a>

## FMutableClothingModule::ShutdownModule

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.h, строка 18 · prototype

```
UE_API void FMutableClothingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275803)

<a id="sym-275817"></a>

## FMutableClothingModule::UpdateClothSimulationLOD

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.h, строка 21 · prototype

```
UE_API bool FMutableClothingModule::UpdateClothSimulationLOD(int32 InSimulationLODIndex,UClothingAssetCommon & InOutClothingAsset,TConstArrayView<TArrayView<FMeshToMeshVertData>> InOutAttachedLODsRenderData)
```

[Разбор связанной реализации](symbols-0276.md#sym-275804)

Комментарий исходника

```
IMutableClothingModule interface
```

<a id="sym-275818"></a>

## FMutableClothingModule::FixLODTransitionMappings

Plugins/Experimental/MutableClothing/Source/MutableClothing/Private/MutableClothingModule.h, строка 26 · prototype

```
UE_API void FMutableClothingModule::FixLODTransitionMappings(int32 InSimulationLODIndex,UClothingAssetCommon & InOutClothingAsset)
```

[Разбор связанной реализации](symbols-0276.md#sym-275810)

<a id="sym-275819"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/MutableDataflowEditorModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FMutableDataflowEditorModule,MutableDataflowEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-275820"></a>

## FMutableDataflowEditorModule::StartupModule

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/MutableDataflowEditorModule.cpp, строка 32 · function

```
void FMutableDataflowEditorModule::StartupModule()
```

AST · строки 32–80

```
34 Объявляет — const FLinearColor MutableNodeTitleColor = FColor(234, 255, 0);
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Mutable", MutableNodeTitleColor, UE::Dataflow::FColorScheme::NodeBody)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCOInstanceGeneratorNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCOInstanceGetComponentMesh)
42 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(TArray<FMutableGeneratedResource>, TObjectPtr<USkeletalMesh>, FCOInstanceGetComponentMesh)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableSkeletalMeshParameterNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableTextureParameterNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableMaterialParameterNode)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableBoolParameterNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableFloatParameterNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableProjectorParameterNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableTransformParameterNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableVectorParameterNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableEnumParameterNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMutableInstancedStructParameterNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableSkeletalMeshParametersArrayNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableMaterialParametersArrayNode)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableTextureParametersArrayNode)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableBoolParametersArrayNode)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableFloatParametersArrayNode)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableProjectorParametersArrayNode)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableTransformParametersArrayNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableVectorParametersArrayNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableEnumParametersArrayNode)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMutableInstancedStructParametersArrayNode)
69 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableSkeletalMeshParameter, TArray<FMutableSkeletalMeshParameter>, FMakeMutableSkeletalMeshParametersArrayNode)
70 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableMaterialParameter, TArray<FMutableMaterialParameter>, FMakeMutableMaterialParametersArrayNode)
71 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableTextureParameter, TArray<FMutableTextureParameter>, FMakeMutableTextureParametersArrayNode)
72 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableBoolParameter, TArray<FMutableBoolParameter>, FMakeMutableBoolParametersArrayNode)
73 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableFloatParameter, TArray<FMutableFloatParameter>, FMakeMutableFloatParametersArrayNode)
74 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableProjectorParameter, TArray<FMutableProjectorParameter>, FMakeMutableProjectorParametersArrayNode)
75 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableTransformParameter, TArray<FMutableTransformParameter>, FMakeMutableTransformParametersArrayNode)
76 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableVectorParameter, TArray<FMutableVectorParameter>, FMakeMutableVectorParametersArrayNode)
77 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableEnumParameter, TArray<FMutableEnumParameter>, FMakeMutableEnumParametersArrayNode)
78 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FMutableInstancedStructParameter, TArray<FMutableInstancedStructParameter>, FMakeMutableInstancedStructParametersArrayNode)
```

<a id="sym-275821"></a>

## FCOInstanceGetComponentMesh::FCOInstanceGetComponentMesh

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 11 · function

```
FCOInstanceGetComponentMesh::FCOInstanceGetComponentMesh(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–18

```
12 Инициализирует — : Super(InParam, InGuid)
14 Вызывает RegisterInputConnection(&GeneratedResources)
15 Вызывает RegisterInputConnection(&ComponentName)
17 Вызывает RegisterOutputConnection(&ComponentSkeletalMesh)
```

<a id="sym-275822"></a>

## FCOInstanceGetComponentMesh::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 21 · function

```
void FCOInstanceGetComponentMesh::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 21–40

```
23 Объявляет — const TArray<FMutableGeneratedResource> InputGeneratedResources = GetValue(Context, &GeneratedResources);
24 Объявляет — const FString TargetComponentName = GetValue(Context, &ComponentName);
26 Объявляет — TObjectPtr<USkeletalMesh> OutputSkeletalMesh = nullptr;
27 Если (!TargetComponentName.IsEmpty())
29   Перебор — for (const FMutableGeneratedResource& Resource : InputGeneratedResources)
31     Если (Resource.ComponentName.Equals(TargetComponentName))
33       Записывает в OutputSkeletalMesh значение Resource.SkeletalMesh
34       Выходит из ближайшего цикла или switch — break;
39 Вызывает SetValue(Context, OutputSkeletalMesh, &ComponentSkeletalMesh)
```

<a id="sym-275823"></a>

## FCOInstanceGeneratorNode::FCOInstanceGeneratorNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 44 · function

```
FCOInstanceGeneratorNode::FCOInstanceGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 44–65

```
45 Инициализирует — : FDataflowNode(InParam, InGuid), GenerateInstanceResources( FDataflowFunctionProperty::FDelegate::CreateRaw(this, &FCOInstanceGeneratorNode::OnGenerateInstanceResourcesRequested))
49 Вызывает RegisterInputConnection(&CustomizableObject)
51 Вызывает RegisterInputConnection(&SkeletalMeshParameters)
52 Вызывает RegisterInputConnection(&TextureParameters)
53 Вызывает RegisterInputConnection(&MaterialParameters)
54 Вызывает RegisterInputConnection(&BoolParameters)
55 Вызывает RegisterInputConnection(&EnumParameters)
56 Вызывает RegisterInputConnection(&FloatParameters)
57 Вызывает RegisterInputConnection(&VectorParameters)
58 Вызывает RegisterInputConnection(&ProjectorParameters)
59 Вызывает RegisterInputConnection(&TransformParameters)
60 Вызывает RegisterInputConnection(&InstancedStructParameters)
63 Вызывает RegisterOutputConnection(&GeneratedResources)
64 Вызывает RegisterOutputConnection(&GeneratedSkeletalMeshes)
```

<a id="sym-275824"></a>

## FCOInstanceGeneratorNode::OnPropertyChanged

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 68 · function

```
void FCOInstanceGeneratorNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 68–85

```
70 Вызывает FDataflowNode::OnPropertyChanged(Context, InPropertyChangedEvent)
72 Если (const FProperty* ModifiedProperty = InPropertyChangedEvent.Property)
74   Если (ModifiedProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FCOInstanceGeneratorNode, CustomizableObject))
76     Вызывает ClearCachedParameters()
78     Записывает в CustomizableObjectInstance значение nullptr
80     Вызывает GeneratedResources.Reset()
81     Вызывает GeneratedSkeletalMeshes.Reset()
82     Вызывает Invalidate()
```

<a id="sym-275825"></a>

## FCOInstanceGeneratorNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 88 · function

```
void FCOInstanceGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 88–123

```
90 Если (!GetValue(Context, &CustomizableObject))
92   Вызывает Context.Error(TEXT("Unable to evaluate : No Customizable Object has been set"), this)
93   Завершает вызов без значения
96 Если (!CustomizableObjectInstance)
98   Вызывает Context.Error(TEXT("Unable to evaluate : Press \"Generate Resources\" before evaluating the node"), this)
99   Завершает вызов без значения
102 Если (bIsGeneratingResources)
104   Вызывает Context.Warning(TEXT("Unable to evaluate : Resource generation is in process. Please hold"), this)
105   Завершает вызов без значения
108 Если (Out->IsA<TArray<FMutableGeneratedResource>>(&GeneratedResources))
110   Вызывает SetValue(Context, GeneratedResources, &GeneratedResources)
112 Иначе
112   Если (Out->IsA<TArray<TObjectPtr<USkeletalMesh>>>(&GeneratedSkeletalMeshes))
115     Объявляет — TArray<TObjectPtr<USkeletalMesh>> SkeletalMeshes;
116     Вызывает SkeletalMeshes.Reserve(GeneratedResources.Num())
117     Перебор — for (const FMutableGeneratedResource& Resource : GeneratedResources)
119       Вызывает SkeletalMeshes.Add(Resource.SkeletalMesh)
121     Вызывает SetValue(Context, SkeletalMeshes, &GeneratedSkeletalMeshes)
```

<a id="sym-275826"></a>

## FCOInstanceGeneratorNode::ClearCachedParameters

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 126 · function

```
void FCOInstanceGeneratorNode::ClearCachedParameters()
```

AST · строки 126–138

```
128 Вызывает CachedSkeletalMeshParameters.Reset()
129 Вызывает CachedMaterialParameters.Reset()
130 Вызывает CachedTextureParameters.Reset()
131 Вызывает CachedBoolParameters.Reset()
132 Вызывает CachedEnumParameters.Reset()
133 Вызывает CachedFloatParameters.Reset()
134 Вызывает CachedVectorParameters.Reset()
135 Вызывает CachedProjectorParameters.Reset()
136 Вызывает CachedTransformParameters.Reset()
137 Вызывает CachedInstancedStructParameters.Reset()
```

<a id="sym-275827"></a>

## FCOInstanceGeneratorNode::OnGenerateInstanceResourcesRequested

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 141 · function

```
void FCOInstanceGeneratorNode::OnGenerateInstanceResourcesRequested(UE::Dataflow::FContext & Context)
```

AST · строки 141–159

```
143 Если (bIsGeneratingResources)
145   Вызывает Context.Warning(TEXT("Unable to generate resources. Resource generation is already in process"), this)
146   Завершает вызов без значения
149 Если (GetValue(Context, &CustomizableObject))
152   Записывает в bIsGeneratingResources значение true
153   Вызывает RequestCompilation(Context)
155 Иначе
157   Вызывает Context.Error(TEXT("Unable to generate resources. The Customizable object has not been set"), this)
```

<a id="sym-275828"></a>

## FCOInstanceGeneratorNode::RequestCompilation

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 162 · function

```
void FCOInstanceGeneratorNode::RequestCompilation(UE::Dataflow::FContext & Context)
```

AST с фрагментами · строки 162–204

```
165 Вызывает CacheNodeInputs(Context)
166 Вызывает check(CustomizableObject)
168 Объявляет — FCompileNativeDelegate CompilationDelegate;
169 Объявляет — TSharedRef<FDataflowNode> This = AsShared();
170 Вызывает CompilationDelegate.BindLambda([This](const FCompileCallbackParams& CallbackParams)->void { FCOInstanceGeneratorNode* HostNode = static_cast<FCOInstanceGeneratorNode*>(&This.Get()); check(HostNode); // Early out if the request failed if (CallbackParams.bRequestFailed || CallbackParams.bErrors) { // Tell the system it is ok to generate resources again HostNode->bIsGeneratingResources = false; return; } // First generate the instance HostNode->CustomizableObjectInstance = HostNode->CustomizableObject->CreateInstance(); check(HostNode->CustomizableObjectInstance) // Apply the parameters set in the node into the instance HostNode->ApplyInstanceParameters(*HostNode->CustomizableObjectInstance); // once the compilation has been performed (if required) ask for the update of the COI HostNode->RequestUpdate(*HostNode->CustomizableObjectInstance); })
195 Объявляет — FCompileParams CompilationParams;
196 Записывает в CompilationParams.bAsync значение true
197 Записывает в CompilationParams.CallbackNative значение CompilationDelegate
200 Вызывает CustomizableObject->Compile(CompilationParams)
203 Записывает в bIsGeneratingResources значение true
```

<a id="sym-275829"></a>

## FCOInstanceGeneratorNode::RequestCompilation::__anon7e11a5a70102

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 171 · function

```
void FCOInstanceGeneratorNode::RequestCompilation::__anon7e11a5a70102(const FCompileCallbackParams& CallbackParams)
```

Лямбда AST с фрагментами · строки 171–192

```
170 Захват лямбды — [This]
172 Объявляет — FCOInstanceGeneratorNode* HostNode = static_cast<FCOInstanceGeneratorNode*>(&This.Get());
173 Вызывает check(HostNode)
176 Если (CallbackParams.bRequestFailed || CallbackParams.bErrors)
179   Записывает в HostNode->bIsGeneratingResources значение false
180   Завершает вызов без значения
184 Записывает в HostNode->CustomizableObjectInstance значение HostNode->CustomizableObject->CreateInstance()
185 Вызывает check(HostNode->CustomizableObjectInstance) // Apply the parameters set in the node into the instance HostNode->ApplyInstanceParameters(*HostNode->CustomizableObjectInstance)
191 Вызывает HostNode->RequestUpdate(*HostNode->CustomizableObjectInstance)
```

<a id="sym-275830"></a>

## FCOInstanceGeneratorNode::CacheNodeInputs

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 207 · function

```
void FCOInstanceGeneratorNode::CacheNodeInputs(UE::Dataflow::FContext & Context)
```

AST · строки 207–225

```
209 Вызывает ClearCachedParameters()
212 Записывает в CustomizableObject значение GetValue(Context, &CustomizableObject)
215 Записывает в CachedTextureParameters значение GetPropertyParameters(&TextureParameters, TEXT("Texture"), Context)
216 Записывает в CachedSkeletalMeshParameters значение GetPropertyParameters(&SkeletalMeshParameters,TEXT("Skeletal Mesh"), Context)
217 Записывает в CachedMaterialParameters значение GetPropertyParameters(&MaterialParameters,TEXT("Material"), Context)
218 Записывает в CachedBoolParameters значение GetPropertyParameters(&BoolParameters,TEXT("Bool"), Context)
219 Записывает в CachedEnumParameters значение GetPropertyParameters(&EnumParameters,TEXT("Enum"), Context)
220 Записывает в CachedFloatParameters значение GetPropertyParameters(&FloatParameters,TEXT("Float"), Context)
221 Записывает в CachedVectorParameters значение GetPropertyParameters(&VectorParameters,TEXT("Vector"), Context)
222 Записывает в CachedProjectorParameters значение GetPropertyParameters(&ProjectorParameters,TEXT("Projector"), Context)
223 Записывает в CachedTransformParameters значение GetPropertyParameters(&TransformParameters,TEXT("Transform"),Context)
224 Записывает в CachedInstancedStructParameters значение GetPropertyParameters(&InstancedStructParameters,TEXT("Instanced Struct"), Context)
```

<a id="sym-275831"></a>

## FCOInstanceGeneratorNode::ApplyInstanceParameters

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 228 · function

```
void FCOInstanceGeneratorNode::ApplyInstanceParameters(UCustomizableObjectInstance & Instance)
```

AST · строки 228–323

```
234 Перебор — for (const FMutableTextureParameter& TextureParameter : CachedTextureParameters)
236   Объявляет — const FString ParameterName = TextureParameter.Name;
237   Если (Instance.ContainsTextureParameter(ParameterName))
239     Вызывает Instance.SetTextureParameterSelectedOption(ParameterName, TextureParameter.Texture)
243 Перебор — for (const FMutableSkeletalMeshParameter& MeshParameter : CachedSkeletalMeshParameters)
245   Объявляет — const FString ParameterName = MeshParameter.Name;
246   Если (Instance.ContainsSkeletalMeshParameter(ParameterName))
248     Вызывает Instance.SetSkeletalMeshParameterSelectedOption(ParameterName, MeshParameter.Mesh)
252 Перебор — for (const FMutableMaterialParameter& MaterialParameter : CachedMaterialParameters)
254   Объявляет — const FString ParameterName = MaterialParameter.Name;
255   Если (Instance.ContainsMaterialParameter(ParameterName))
257     Вызывает Instance.SetMaterialParameterSelectedOption(ParameterName, MaterialParameter.Material)
261 Перебор — for (const FMutableBoolParameter& BoolParameter : CachedBoolParameters)
263   Объявляет — const FString ParameterName = BoolParameter.Name;
264   Если (Instance.ContainsBoolParameter(ParameterName))
266     Вызывает Instance.SetBoolParameterSelectedOption(ParameterName, BoolParameter.Bool)
270 Перебор — for (const FMutableEnumParameter& EnumParameter : CachedEnumParameters)
272   Объявляет — const FString ParameterName = EnumParameter.Name;
273   Если (Instance.ContainsEnumParameter(ParameterName))
275     Вызывает Instance.SetEnumParameterSelectedOption(ParameterName, EnumParameter.OptionName)
279 Перебор — for (const FMutableFloatParameter& FloatParameter : CachedFloatParameters)
281   Объявляет — const FString ParameterName = FloatParameter.Name;
282   Если (Instance.ContainsFloatParameter(ParameterName))
284     Вызывает Instance.SetFloatParameterSelectedOption(ParameterName, FloatParameter.Float)
288 Перебор — for (const FMutableVectorParameter& VectorParameter : CachedVectorParameters)
290   Объявляет — const FString ParameterName = VectorParameter.Name;
291   Если (Instance.ContainsVectorParameter(ParameterName))
293     Вызывает Instance.SetVectorParameterSelectedOption(ParameterName, VectorParameter.Color)
297 Перебор — for (const FMutableProjectorParameter& ProjectorParameter : CachedProjectorParameters)
299   Объявляет — const FString ParameterName = ProjectorParameter.Name;
300   Если (Instance.ContainsProjectorParameter(ParameterName))
302     Вызывает Instance.SetProjectorParameterSelectedOption(ParameterName, ProjectorParameter.Projector)
306 Перебор — for (const FMutableTransformParameter& TransformParameter : CachedTransformParameters)
308   Объявляет — const FString ParameterName = TransformParameter.Name;
309   Если (Instance.ContainsTransformParameter(ParameterName))
311     Вызывает Instance.SetTransformParameterSelectedOption(ParameterName, TransformParameter.Transform)
315 Перебор — for (const FMutableInstancedStructParameter& InstancedStructParameter : CachedInstancedStructParameters)
317   Объявляет — const FString ParameterName = InstancedStructParameter.Name;
318   Если (Instance.ContainsExternalTypeParameter(ParameterName))
320     Вызывает Instance.SetExternalTypeParameterSelectedOption(ParameterName, InstancedStructParameter.InstancedStruct)
```

<a id="sym-275832"></a>

## FCOInstanceGeneratorNode::RequestUpdate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 326 · function

```
void FCOInstanceGeneratorNode::RequestUpdate(UCustomizableObjectInstance & Instance)
```

AST · строки 326–346

```
328 Объявляет — TSharedRef<FDataflowNode> This = AsShared();
331 Объявляет — FInstanceUpdateNativeDelegate InstanceUpdateNativeDelegate;
332 Вызывает InstanceUpdateNativeDelegate.AddLambda([This](FUpdateContext OutUpdateContext) -> void { FCOInstanceGeneratorNode* HostNode = static_cast<FCOInstanceGeneratorNode*>(&This.Get()); check(HostNode); HostNode->GeneratedResources = HostNode->GetInstanceGeneratedMeshes(*OutUpdateContext.Instance); // Tell the system it is ok to generate resources again HostNode->bIsGeneratingResources = false; This->Invalidate(); })
345 Вызывает Instance.UpdateSkeletalMeshAsyncResult(InstanceUpdateNativeDelegate,true, true)
```

<a id="sym-275833"></a>

## FCOInstanceGeneratorNode::RequestUpdate::__anon7e11a5a70202

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 333 · function

```
void FCOInstanceGeneratorNode::RequestUpdate::__anon7e11a5a70202(FUpdateContext OutUpdateContext)
```

Лямбда AST · строки 333–343

```
332 Захват лямбды — [This]
334 Объявляет — FCOInstanceGeneratorNode* HostNode = static_cast<FCOInstanceGeneratorNode*>(&This.Get());
335 Вызывает check(HostNode)
337 Записывает в HostNode->GeneratedResources значение HostNode->GetInstanceGeneratedMeshes(*OutUpdateContext.Instance)
340 Записывает в HostNode->bIsGeneratingResources значение false
342 Вызывает This->Invalidate()
```

<a id="sym-275834"></a>

## FCOInstanceGeneratorNode::GetInstanceGeneratedMeshes

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/COInstanceGeneratorNode.cpp, строка 349 · function

```
TArray<FMutableGeneratedResource> FCOInstanceGeneratorNode::GetInstanceGeneratedMeshes(const UCustomizableObjectInstance & Instance) const
```

AST · строки 349–367

```
351 Объявляет — TArray<FMutableGeneratedResource> GeneratedMeshesData;
353 Объявляет — const TArray<FName> InstanceComponentNames = Instance.GetComponentNames();
354 Перебор — for (const FName& ComponentName : InstanceComponentNames)
356   Если (const TObjectPtr<USkeletalMesh> SkeletalMesh = Instance.GetSkeletalMeshComponentSkeletalMesh(ComponentName))
358     Объявляет — FMutableGeneratedResource ComponentData;
359     Записывает в ComponentData.ComponentName значение ComponentName.ToString()
360     Записывает в ComponentData.SkeletalMesh значение SkeletalMesh
362     Вызывает GeneratedMeshesData.Add(ComponentData)
366 Возвращает GeneratedMeshesData
```

<a id="sym-275835"></a>

## FMakeMutableBoolParametersArrayNode::FMakeMutableBoolParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableBoolParametersArrayNode::FMakeMutableBoolParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputBoolParameters)
```

<a id="sym-275836"></a>

## FMakeMutableBoolParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableBoolParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputBoolParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputBoolParameters, GroupedParameters, Context, Out)
```

<a id="sym-275837"></a>

## FMakeMutableBoolParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableBoolParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputBoolParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputBoolParameters)
```

<a id="sym-275838"></a>

## FMakeMutableBoolParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableBoolParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputBoolParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputBoolParameters)
```

<a id="sym-275839"></a>

## FMakeMutableBoolParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableBoolParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputBoolParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputBoolParameters)
```

<a id="sym-275840"></a>

## FMakeMutableBoolParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableBoolParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputBoolParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputBoolParameters, Pin)
```

<a id="sym-275841"></a>

## FMakeMutableBoolParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableBoolParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableBoolParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputBoolParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputBoolParameters, Ar)
```

<a id="sym-275842"></a>

## FMakeMutableEnumParametersArrayNode::FMakeMutableEnumParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableEnumParametersArrayNode::FMakeMutableEnumParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputEnumParameters)
```

<a id="sym-275843"></a>

## FMakeMutableEnumParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableEnumParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputEnumParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputEnumParameters, GroupedParameters, Context, Out)
```

<a id="sym-275844"></a>

## FMakeMutableEnumParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableEnumParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputEnumParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputEnumParameters)
```

<a id="sym-275845"></a>

## FMakeMutableEnumParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableEnumParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputEnumParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputEnumParameters)
```

<a id="sym-275846"></a>

## FMakeMutableEnumParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableEnumParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputEnumParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputEnumParameters)
```

<a id="sym-275847"></a>

## FMakeMutableEnumParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableEnumParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputEnumParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputEnumParameters, Pin)
```

<a id="sym-275848"></a>

## FMakeMutableEnumParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableEnumParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableEnumParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputEnumParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputEnumParameters, Ar)
```

<a id="sym-275849"></a>

## FMakeMutableFloatParametersArrayNode::FMakeMutableFloatParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableFloatParametersArrayNode::FMakeMutableFloatParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputFloatParameters)
```

<a id="sym-275850"></a>

## FMakeMutableFloatParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableFloatParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputFloatParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputFloatParameters, GroupedParameters, Context, Out)
```

<a id="sym-275851"></a>

## FMakeMutableFloatParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableFloatParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputFloatParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputFloatParameters)
```

<a id="sym-275852"></a>

## FMakeMutableFloatParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableFloatParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputFloatParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputFloatParameters)
```

<a id="sym-275853"></a>

## FMakeMutableFloatParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableFloatParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputFloatParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputFloatParameters)
```

<a id="sym-275854"></a>

## FMakeMutableFloatParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableFloatParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputFloatParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputFloatParameters, Pin)
```

<a id="sym-275855"></a>

## FMakeMutableFloatParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableFloatParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableFloatParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputFloatParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputFloatParameters, Ar)
```

<a id="sym-275856"></a>

## FMakeMutableInstancedStructParametersArrayNode::FMakeMutableInstancedStructParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 9 · function

```
FMakeMutableInstancedStructParametersArrayNode::FMakeMutableInstancedStructParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 9–16

```
10 Инициализирует — : Super(InParam, InGuid)
12 Вызывает RegisterOutputConnection(&GroupedParameters)
15 Вызывает AddDefaultInputs(InputStructParameters)
```

<a id="sym-275857"></a>

## FMakeMutableInstancedStructParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 19 · function

```
void FMakeMutableInstancedStructParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputStructParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает EvaluateParameterNode(InputStructParameters, GroupedParameters, Context, Out)
```

<a id="sym-275858"></a>

## FMakeMutableInstancedStructParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 25 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableInstancedStructParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputStructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает AddParameterPin(InputStructParameters)
```

<a id="sym-275859"></a>

## FMakeMutableInstancedStructParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 31 · function

```
bool FMakeMutableInstancedStructParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputStructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает CanRemoveParameterPin(InputStructParameters)
```

<a id="sym-275860"></a>

## FMakeMutableInstancedStructParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 37 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableInstancedStructParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputStructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetParameterPinsToRemove(InputStructParameters)
```

<a id="sym-275861"></a>

## FMakeMutableInstancedStructParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 43 · function

```
void FMakeMutableInstancedStructParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputStructParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnParameterPinRemoved(InputStructParameters, Pin)
```

<a id="sym-275862"></a>

## FMakeMutableInstancedStructParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableInstancedStructParametersArrayNode.cpp, строка 49 · function

```
void FMakeMutableInstancedStructParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputStructParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает PostNodeSerialize(InputStructParameters, Ar)
```

<a id="sym-275863"></a>

## FMakeMutableMaterialParametersArrayNode::FMakeMutableMaterialParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableMaterialParametersArrayNode::FMakeMutableMaterialParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputMaterialParameters)
```

<a id="sym-275864"></a>

## FMakeMutableMaterialParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableMaterialParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputMaterialParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputMaterialParameters, GroupedParameters, Context, Out)
```

<a id="sym-275865"></a>

## FMakeMutableMaterialParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableMaterialParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputMaterialParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputMaterialParameters)
```

<a id="sym-275866"></a>

## FMakeMutableMaterialParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableMaterialParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputMaterialParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputMaterialParameters)
```

<a id="sym-275867"></a>

## FMakeMutableMaterialParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableMaterialParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputMaterialParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputMaterialParameters)
```

<a id="sym-275868"></a>

## FMakeMutableMaterialParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableMaterialParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputMaterialParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputMaterialParameters, Pin)
```

<a id="sym-275869"></a>

## FMakeMutableMaterialParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableMaterialParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableMaterialParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputMaterialParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputMaterialParameters, Ar)
```

<a id="sym-275870"></a>

## FMakeMutableProjectorParametersArrayNode::FMakeMutableProjectorParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableProjectorParametersArrayNode::FMakeMutableProjectorParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputProjectorParameters)
```

<a id="sym-275871"></a>

## FMakeMutableProjectorParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableProjectorParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputProjectorParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputProjectorParameters, GroupedParameters, Context, Out)
```

<a id="sym-275872"></a>

## FMakeMutableProjectorParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableProjectorParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputProjectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputProjectorParameters)
```

<a id="sym-275873"></a>

## FMakeMutableProjectorParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableProjectorParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputProjectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputProjectorParameters)
```

<a id="sym-275874"></a>

## FMakeMutableProjectorParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableProjectorParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputProjectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputProjectorParameters)
```

<a id="sym-275875"></a>

## FMakeMutableProjectorParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableProjectorParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputProjectorParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputProjectorParameters, Pin)
```

<a id="sym-275876"></a>

## FMakeMutableProjectorParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableProjectorParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableProjectorParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputProjectorParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputProjectorParameters, Ar)
```

<a id="sym-275877"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::FMakeMutableSkeletalMeshParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableSkeletalMeshParametersArrayNode::FMakeMutableSkeletalMeshParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputSkeletalMeshParameters)
```

<a id="sym-275878"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableSkeletalMeshParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputSkeletalMeshParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputSkeletalMeshParameters, GroupedParameters, Context, Out)
```

<a id="sym-275879"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableSkeletalMeshParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputSkeletalMeshParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputSkeletalMeshParameters)
```

<a id="sym-275880"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableSkeletalMeshParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputSkeletalMeshParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputSkeletalMeshParameters)
```

<a id="sym-275881"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableSkeletalMeshParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputSkeletalMeshParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputSkeletalMeshParameters)
```

<a id="sym-275882"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableSkeletalMeshParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputSkeletalMeshParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputSkeletalMeshParameters, Pin)
```

<a id="sym-275883"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableSkeletalMeshParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableSkeletalMeshParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputSkeletalMeshParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputSkeletalMeshParameters, Ar)
```

<a id="sym-275884"></a>

## FMakeMutableTextureParametersArrayNode::FMakeMutableTextureParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableTextureParametersArrayNode::FMakeMutableTextureParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputTextureParameters)
```

<a id="sym-275885"></a>

## FMakeMutableTextureParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableTextureParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputTextureParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputTextureParameters, GroupedParameters, Context, Out)
```

<a id="sym-275886"></a>

## FMakeMutableTextureParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableTextureParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputTextureParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputTextureParameters)
```

<a id="sym-275887"></a>

## FMakeMutableTextureParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableTextureParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputTextureParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputTextureParameters)
```

<a id="sym-275888"></a>

## FMakeMutableTextureParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableTextureParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputTextureParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputTextureParameters)
```

<a id="sym-275889"></a>

## FMakeMutableTextureParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableTextureParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputTextureParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputTextureParameters, Pin)
```

<a id="sym-275890"></a>

## FMakeMutableTextureParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTextureParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableTextureParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputTextureParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputTextureParameters, Ar)
```

<a id="sym-275891"></a>

## FMakeMutableTransformParametersArrayNode::FMakeMutableTransformParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableTransformParametersArrayNode::FMakeMutableTransformParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputTransformParameters)
```

<a id="sym-275892"></a>

## FMakeMutableTransformParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableTransformParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputTransformParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputTransformParameters, GroupedParameters, Context, Out)
```

<a id="sym-275893"></a>

## FMakeMutableTransformParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableTransformParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputTransformParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputTransformParameters)
```

<a id="sym-275894"></a>

## FMakeMutableTransformParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableTransformParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputTransformParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputTransformParameters)
```

<a id="sym-275895"></a>

## FMakeMutableTransformParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableTransformParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputTransformParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputTransformParameters)
```

<a id="sym-275896"></a>

## FMakeMutableTransformParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableTransformParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputTransformParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputTransformParameters, Pin)
```

<a id="sym-275897"></a>

## FMakeMutableTransformParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableTransformParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableTransformParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputTransformParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputTransformParameters, Ar)
```

<a id="sym-275898"></a>

## FMakeMutableVectorParametersArrayNode::FMakeMutableVectorParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 7 · function

```
FMakeMutableVectorParametersArrayNode::FMakeMutableVectorParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–14

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterOutputConnection(&GroupedParameters)
13 Вызывает AddDefaultInputs(InputVectorParameters)
```

<a id="sym-275899"></a>

## FMakeMutableVectorParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 17 · function

```
void FMakeMutableVectorParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление EvaluateParameterNode с аргументами InputVectorParameters, GroupedParameters, Context, Out. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EvaluateParameterNode(InputVectorParameters, GroupedParameters, Context, Out)
```

<a id="sym-275900"></a>

## FMakeMutableVectorParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 23 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableVectorParametersArrayNode::AddPins()
```

Возвращает результат AddParameterPin с аргументами InputVectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AddParameterPin(InputVectorParameters)
```

<a id="sym-275901"></a>

## FMakeMutableVectorParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 29 · function

```
bool FMakeMutableVectorParametersArrayNode::CanRemovePin() const
```

Возвращает результат CanRemoveParameterPin с аргументами InputVectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CanRemoveParameterPin(InputVectorParameters)
```

<a id="sym-275902"></a>

## FMakeMutableVectorParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 35 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableVectorParametersArrayNode::GetPinsToRemove() const
```

Возвращает результат GetParameterPinsToRemove с аргументами InputVectorParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetParameterPinsToRemove(InputVectorParameters)
```

<a id="sym-275903"></a>

## FMakeMutableVectorParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 41 · function

```
void FMakeMutableVectorParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

Передаёт управление OnParameterPinRemoved с аргументами InputVectorParameters, Pin. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnParameterPinRemoved(InputVectorParameters, Pin)
```

<a id="sym-275904"></a>

## FMakeMutableVectorParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MakeMutableVectorParametersArrayNode.cpp, строка 47 · function

```
void FMakeMutableVectorParametersArrayNode::PostSerialize(const FArchive & Ar)
```

Передаёт управление PostNodeSerialize с аргументами InputVectorParameters, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PostNodeSerialize(InputVectorParameters, Ar)
```

<a id="sym-275905"></a>

## FMutableBoolParameterNode::FMutableBoolParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableBoolParameterNode.cpp, строка 8 · function

```
FMutableBoolParameterNode::FMutableBoolParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 8–14

```
9 Инициализирует — : Super(InParam, InGuid)
11 Вызывает RegisterInputConnection(&Bool)
13 Вызывает RegisterOutputConnection(&BoolParameter)
```

<a id="sym-275906"></a>

## FMutableBoolParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableBoolParameterNode.cpp, строка 17 · function

```
void FMutableBoolParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–27

```
19 Если (Out->IsA(&BoolParameter))
21   Объявляет — FMutableBoolParameter Output;
22   Записывает в Output.Name значение GetParameterName(Context)
23   Записывает в Output.Bool значение GetValue(Context, &Bool)
25   Вызывает SetValue(Context, Output, &BoolParameter)
```

<a id="sym-275907"></a>

## FMutableEnumParameterNode::FMutableEnumParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableEnumParameterNode.cpp, строка 7 · function

```
FMutableEnumParameterNode::FMutableEnumParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–13

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterInputConnection(&EnumOption)
12 Вызывает RegisterOutputConnection(&EnumParameter)
```

<a id="sym-275908"></a>

## FMutableEnumParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableEnumParameterNode.cpp, строка 16 · function

```
void FMutableEnumParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–26

```
18 Если (Out->IsA(&EnumParameter))
20   Объявляет — FMutableEnumParameter Output;
21   Записывает в Output.Name значение GetParameterName(Context)
22   Записывает в Output.OptionName значение GetValue(Context, &EnumOption)
24   Вызывает SetValue(Context, Output, &EnumParameter)
```

<a id="sym-275909"></a>

## FMutableFloatParameterNode::FMutableFloatParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableFloatParameterNode.cpp, строка 7 · function

```
FMutableFloatParameterNode::FMutableFloatParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–13

```
8 Инициализирует — : Super(InParam, InGuid)
10 Вызывает RegisterInputConnection(&Float)
12 Вызывает RegisterOutputConnection(&FloatParameter)
```

<a id="sym-275910"></a>

## FMutableFloatParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableFloatParameterNode.cpp, строка 16 · function

```
void FMutableFloatParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–26

```
18 Если (Out->IsA(&FloatParameter))
20   Объявляет — FMutableFloatParameter Output;
21   Записывает в Output.Name значение GetParameterName(Context)
22   Записывает в Output.Float значение GetValue(Context, &Float)
24   Вызывает SetValue(Context, Output, &FloatParameter)
```

<a id="sym-275911"></a>

## FMutableInstancedStructParameterNode::FMutableInstancedStructParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableInstancedStructParameterNode.cpp, строка 10 · function

```
FMutableInstancedStructParameterNode::FMutableInstancedStructParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–16

```
11 Инициализирует — : Super(InParam, InGuid)
13 Вызывает RegisterInputConnection(&InputStruct)
15 Вызывает RegisterOutputConnection(&InstancedStructParameter)
```

<a id="sym-275912"></a>

## FMutableInstancedStructParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableInstancedStructParameterNode.cpp, строка 19 · function

```
void FMutableInstancedStructParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 19–29

```
21 Если (Out->IsA(&InstancedStructParameter))
23   Объявляет — FMutableInstancedStructParameter Output;
24   Записывает в Output.Name значение GetParameterName(Context)
25   Записывает в Output.InstancedStruct значение GetValue(Context, &InputStruct).GetConstStructView()
27   Вызывает SetValue(Context, Output, &InstancedStructParameter)
```

<a id="sym-275913"></a>

## FMutableMaterialParameterNode::FMutableMaterialParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableMaterialParameterNode.cpp, строка 6 · function

```
FMutableMaterialParameterNode::FMutableMaterialParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 6–12

```
7 Инициализирует — : Super(InParam, InGuid)
9 Вызывает RegisterInputConnection(&Material)
11 Вызывает RegisterOutputConnection(&MaterialParameter)
```

<a id="sym-275914"></a>

## FMutableMaterialParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableMaterialParameterNode.cpp, строка 15 · function

```
void FMutableMaterialParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–25

```
17 Если (Out->IsA(&MaterialParameter))
19   Объявляет — FMutableMaterialParameter Output;
20   Записывает в Output.Name значение GetParameterName(Context)
21   Записывает в Output.Material значение GetValue(Context, &Material)
23   Вызывает SetValue(Context, Output, &MaterialParameter)
```

<a id="sym-275915"></a>

## FMutableParameterNode::FMutableParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableParameterNode.cpp, строка 6 · function

```
FMutableParameterNode::FMutableParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 6–10

```
7 Инициализирует — : Super(InParam, InGuid)
9 Вызывает RegisterInputConnection(&ParameterName)
```

<a id="sym-275916"></a>

## FMutableParameterNode::GetParameterName

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableParameterNode.cpp, строка 12 · function

```
FString FMutableParameterNode::GetParameterName(UE::Dataflow::FContext & Context) const
```

AST · строки 12–22

```
14 Объявляет — const FString OutParameterName = GetValue(Context, &ParameterName);
16 Если (OutParameterName.IsEmpty())
18   Вызывает Context.Warning(TEXT("The generated Mutable Parameter name is empty."), this)
21 Возвращает OutParameterName
```

<a id="sym-275917"></a>

## FMutableProjectorParameterNode::FMutableProjectorParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableProjectorParameterNode.cpp, строка 8 · function

```
FMutableProjectorParameterNode::FMutableProjectorParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 8–14

```
9 Инициализирует — : Super(InParam, InGuid)
11 Вызывает RegisterInputConnection(&Projector)
13 Вызывает RegisterOutputConnection(&ProjectorParameter)
```

<a id="sym-275918"></a>

## FMutableProjectorParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableProjectorParameterNode.cpp, строка 17 · function

```
void FMutableProjectorParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–27

```
19 Если (Out->IsA(&ProjectorParameter))
21   Объявляет — FMutableProjectorParameter Output;
22   Записывает в Output.Name значение GetParameterName(Context)
23   Записывает в Output.Projector значение GetValue(Context, &Projector)
25   Вызывает SetValue(Context, Output, &ProjectorParameter)
```

<a id="sym-275919"></a>

## FMutableSkeletalMeshParameterNode::FMutableSkeletalMeshParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableSkeletalMeshParameterNode.cpp, строка 8 · function

```
FMutableSkeletalMeshParameterNode::FMutableSkeletalMeshParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 8–14

```
9 Инициализирует — : Super(InParam, InGuid)
11 Вызывает RegisterInputConnection(&SkeletalMesh)
13 Вызывает RegisterOutputConnection(&SkeletalMeshParameter)
```

<a id="sym-275920"></a>

## FMutableSkeletalMeshParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableSkeletalMeshParameterNode.cpp, строка 17 · function

```
void FMutableSkeletalMeshParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–27

```
19 Если (Out->IsA(&SkeletalMeshParameter))
21   Объявляет — FMutableSkeletalMeshParameter Output;
22   Записывает в Output.Name значение GetParameterName(Context)
23   Записывает в Output.Mesh значение GetValue(Context, &SkeletalMesh)
25   Вызывает SetValue(Context, Output, &SkeletalMeshParameter)
```

<a id="sym-275921"></a>

## FMutableTextureParameterNode::FMutableTextureParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableTextureParameterNode.cpp, строка 6 · function

```
FMutableTextureParameterNode::FMutableTextureParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 6–12

```
7 Инициализирует — : Super(InParam, InGuid)
9 Вызывает RegisterInputConnection(&Texture)
11 Вызывает RegisterOutputConnection(&TextureParameter)
```

<a id="sym-275922"></a>

## FMutableTextureParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableTextureParameterNode.cpp, строка 15 · function

```
void FMutableTextureParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–25

```
17 Если (Out->IsA(&TextureParameter))
19   Объявляет — FMutableTextureParameter Output;
20   Записывает в Output.Name значение GetParameterName(Context)
21   Записывает в Output.Texture значение GetValue(Context, &Texture)
23   Вызывает SetValue(Context, Output, &TextureParameter)
```

<a id="sym-275923"></a>

## FMutableTransformParameterNode::FMutableTransformParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableTransformParameterNode.cpp, строка 8 · function

```
FMutableTransformParameterNode::FMutableTransformParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 8–14

```
9 Инициализирует — : Super(InParam, InGuid)
11 Вызывает RegisterInputConnection(&Transform)
13 Вызывает RegisterOutputConnection(&TransformParameter)
```

<a id="sym-275924"></a>

## FMutableTransformParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableTransformParameterNode.cpp, строка 17 · function

```
void FMutableTransformParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–27

```
19 Если (Out->IsA(&TransformParameter))
21   Объявляет — FMutableTransformParameter Output;
22   Записывает в Output.Name значение GetParameterName(Context)
23   Записывает в Output.Transform значение GetValue(Context, &Transform)
25   Вызывает SetValue(Context, Output, &TransformParameter)
```

<a id="sym-275925"></a>

## FMutableVectorParameterNode::FMutableVectorParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableVectorParameterNode.cpp, строка 8 · function

```
FMutableVectorParameterNode::FMutableVectorParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 8–14

```
9 Инициализирует — : Super(InParam, InGuid)
11 Вызывает RegisterInputConnection(&Color)
13 Вызывает RegisterOutputConnection(&VectorParameter)
```

<a id="sym-275926"></a>

## FMutableVectorParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Private/Nodes/MutableVectorParameterNode.cpp, строка 17 · function

```
void FMutableVectorParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–27

```
19 Если (Out->IsA(&VectorParameter))
21   Объявляет — FMutableVectorParameter Output;
22   Записывает в Output.Name значение GetParameterName(Context)
23   Записывает в Output.Color значение GetValue(Context, &Color)
25   Вызывает SetValue(Context, Output, &VectorParameter)
```

<a id="sym-275927"></a>

## FMutableDataflowEditorModule::StartupModule

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowEditorModule.h, строка 8 · prototype

```
void FMutableDataflowEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0276.md#sym-275820)

<a id="sym-275928"></a>

## FMutableParameterBase::~FMutableParameterBase

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FMutableParameterBase::~FMutableParameterBase()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-275929"></a>

## FMutableParameterBase::operator ==

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 23 · function

```
bool FMutableParameterBase::operator ==(const FMutableParameterBase & Other) const
```

AST · строки 23–26

```
25 Возвращает this->Name.ToLower() == Other.Name.ToLower()
```

<a id="sym-275930"></a>

## FMutableSkeletalMeshParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 33 · prototype

```
FMutableSkeletalMeshParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275931"></a>

## FMutableTextureParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 43 · prototype

```
FMutableTextureParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275932"></a>

## FMutableMaterialParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 53 · prototype

```
FMutableMaterialParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275933"></a>

## FMutableBoolParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 63 · prototype

```
FMutableBoolParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275934"></a>

## FMutableEnumParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 73 · prototype

```
FMutableEnumParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275935"></a>

## FMutableFloatParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 83 · prototype

```
FMutableFloatParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275936"></a>

## FMutableVectorParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 93 · prototype

```
FMutableVectorParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275937"></a>

## FMutableProjectorParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 103 · prototype

```
FMutableProjectorParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275938"></a>

## FMutableTransformParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 113 · prototype

```
FMutableTransformParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275939"></a>

## FMutableInstancedStructParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/MutableDataflowParameters.h, строка 123 · prototype

```
FMutableInstancedStructParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275940"></a>

## FMutableGeneratedResource::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 19 · prototype

```
FMutableGeneratedResource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-275941"></a>

## FCOInstanceGetComponentMesh::FCOInstanceGetComponentMesh

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 46 · prototype

```
FCOInstanceGetComponentMesh::FCOInstanceGetComponentMesh(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275821)

<a id="sym-275942"></a>

## FCOInstanceGetComponentMesh::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 48 · prototype

```
void FCOInstanceGetComponentMesh::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275822)

<a id="sym-275943"></a>

## FCOInstanceGeneratorNode::FCOInstanceGeneratorNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 64 · prototype

```
FCOInstanceGeneratorNode::FCOInstanceGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275823)

<a id="sym-275944"></a>

## FCOInstanceGeneratorNode::OnPropertyChanged

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 66 · prototype

```
void FCOInstanceGeneratorNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0276.md#sym-275824)

<a id="sym-275945"></a>

## FCOInstanceGeneratorNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 68 · prototype

```
void FCOInstanceGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275825)

<a id="sym-275946"></a>

## FCOInstanceGeneratorNode::OnGenerateInstanceResourcesRequested

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 144 · prototype

```
void FCOInstanceGeneratorNode::OnGenerateInstanceResourcesRequested(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275827)

Комментарий исходника

```
Callback method invoked when the "Generate outputs" button gets pressed. It will trigger the compilation and later update of the generated 
Customizable Object Instance
```

<a id="sym-275947"></a>

## FCOInstanceGeneratorNode::GetPropertyParameters

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 156 · function

```
TArray<T> FCOInstanceGeneratorNode::GetPropertyParameters(const TArray<T> * InParametersArrayProperty,const FString & ParameterTypeName,UE::Dataflow::FContext & Context)
```

AST · строки 156–177

```
158 Вызывает check(InParametersArrayProperty)
160 Объявляет — const TArray<T>& FoundParametersCandidates = GetValue(Context, InParametersArrayProperty);
162 Объявляет — TArray<T> OutFoundParameters;
163 Вызывает OutFoundParameters.Reserve(FoundParametersCandidates.Num())
165 Перебор — for (const T& CandidateParameter : FoundParametersCandidates)
167   Если (OutFoundParameters.Contains(CandidateParameter))
169     Вызывает Context.Warning(FString::Printf( TEXT("Multiple %s Parameters have been found sharing the \"%s\" name , only the first parameter will be used."), *ParameterTypeName, *CandidateParameter.Name), this)
170     Переходит к следующей итерации — continue;
173   Вызывает OutFoundParameters.Add(CandidateParameter)
176 Возвращает OutFoundParameters
```

<a id="sym-275948"></a>

## FCOInstanceGeneratorNode::CacheNodeInputs

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 182 · prototype

```
void FCOInstanceGeneratorNode::CacheNodeInputs(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275830)

Комментарий исходника

```
Evaluate the input nodes and add their data to our local caches so we can later access it without the dataflow context
```

<a id="sym-275949"></a>

## FCOInstanceGeneratorNode::ApplyInstanceParameters

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 188 · prototype

```
void FCOInstanceGeneratorNode::ApplyInstanceParameters(UCustomizableObjectInstance & Instance)
```

[Разбор связанной реализации](symbols-0276.md#sym-275831)

Комментарий исходника

```
Apply the values in the cached parameters into the provided Instance
@param Instance The instance that will get its parameters updated
```

<a id="sym-275950"></a>

## FCOInstanceGeneratorNode::ClearCachedParameters

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 193 · prototype

```
void FCOInstanceGeneratorNode::ClearCachedParameters()
```

[Разбор связанной реализации](symbols-0276.md#sym-275826)

Комментарий исходника

```
Empty the caches holding the data provided by the evaluation of the input pins
```

<a id="sym-275951"></a>

## FCOInstanceGeneratorNode::RequestCompilation

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 198 · prototype

```
void FCOInstanceGeneratorNode::RequestCompilation(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0276.md#sym-275828)

Комментарий исходника

```
Request the compilation of the CO so we can later generate a Customizable Object Instance.
```

<a id="sym-275952"></a>

## FCOInstanceGeneratorNode::RequestUpdate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 203 · prototype

```
void FCOInstanceGeneratorNode::RequestUpdate(UCustomizableObjectInstance & Instance)
```

[Разбор связанной реализации](symbols-0276.md#sym-275832)

Комментарий исходника

```
Request the Update of the given COI.
```

<a id="sym-275953"></a>

## FCOInstanceGeneratorNode::GetInstanceGeneratedMeshes

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/COInstanceGeneratorNode.h, строка 210 · prototype

```
TArray<FMutableGeneratedResource> FCOInstanceGeneratorNode::GetInstanceGeneratedMeshes(const UCustomizableObjectInstance & Instance) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275834)

Комментарий исходника

```
Extract from the given Customizable Object Instance the generated skeletal meshes for each one of the components the instance has.
@param Instance The COI we want to get the data from
@return An array of structures composed by the component name and the skeletal mesh generated for said component..
```

<a id="sym-275954"></a>

## FMakeMutableBoolParametersArrayNode::FMakeMutableBoolParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 30 · prototype

```
FMakeMutableBoolParametersArrayNode::FMakeMutableBoolParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275835)

<a id="sym-275955"></a>

## FMakeMutableBoolParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 32 · prototype

```
void FMakeMutableBoolParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275836)

<a id="sym-275956"></a>

## FMakeMutableBoolParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 35 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableBoolParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275837)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-275957"></a>

## FMakeMutableBoolParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 36 · prototype

```
bool FMakeMutableBoolParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275838)

<a id="sym-275958"></a>

## FMakeMutableBoolParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 37 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableBoolParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275839)

<a id="sym-275959"></a>

## FMakeMutableBoolParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableBoolParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275840)

<a id="sym-275960"></a>

## FMakeMutableBoolParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableBoolParametersArrayNode.h, строка 39 · prototype

```
void FMakeMutableBoolParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275841)

<a id="sym-275961"></a>

## FMakeMutableEnumParametersArrayNode::FMakeMutableEnumParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableEnumParametersArrayNode::FMakeMutableEnumParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275842)

<a id="sym-275962"></a>

## FMakeMutableEnumParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableEnumParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275843)

<a id="sym-275963"></a>

## FMakeMutableEnumParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableEnumParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275844)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-275964"></a>

## FMakeMutableEnumParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableEnumParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275845)

<a id="sym-275965"></a>

## FMakeMutableEnumParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableEnumParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275846)

<a id="sym-275966"></a>

## FMakeMutableEnumParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableEnumParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275847)

<a id="sym-275967"></a>

## FMakeMutableEnumParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableEnumParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableEnumParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275848)

<a id="sym-275968"></a>

## FMakeMutableFloatParametersArrayNode::FMakeMutableFloatParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableFloatParametersArrayNode::FMakeMutableFloatParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275849)

<a id="sym-275969"></a>

## FMakeMutableFloatParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableFloatParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275850)

<a id="sym-275970"></a>

## FMakeMutableFloatParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableFloatParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275851)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-275971"></a>

## FMakeMutableFloatParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableFloatParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275852)

<a id="sym-275972"></a>

## FMakeMutableFloatParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableFloatParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275853)

<a id="sym-275973"></a>

## FMakeMutableFloatParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableFloatParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275854)

<a id="sym-275974"></a>

## FMakeMutableFloatParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableFloatParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableFloatParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275855)

<a id="sym-275975"></a>

## FMakeMutableInstancedStructParametersArrayNode::FMakeMutableInstancedStructParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableInstancedStructParametersArrayNode::FMakeMutableInstancedStructParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275856)

<a id="sym-275976"></a>

## FMakeMutableInstancedStructParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableInstancedStructParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275857)

<a id="sym-275977"></a>

## FMakeMutableInstancedStructParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableInstancedStructParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275858)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-275978"></a>

## FMakeMutableInstancedStructParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableInstancedStructParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275859)

<a id="sym-275979"></a>

## FMakeMutableInstancedStructParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableInstancedStructParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275860)

<a id="sym-275980"></a>

## FMakeMutableInstancedStructParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableInstancedStructParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275861)

<a id="sym-275981"></a>

## FMakeMutableInstancedStructParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableInstancedStructParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableInstancedStructParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275862)

<a id="sym-275982"></a>

## FMakeMutableMaterialParametersArrayNode::FMakeMutableMaterialParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableMaterialParametersArrayNode::FMakeMutableMaterialParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275863)

<a id="sym-275983"></a>

## FMakeMutableMaterialParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableMaterialParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275864)

<a id="sym-275984"></a>

## FMakeMutableMaterialParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableMaterialParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275865)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-275985"></a>

## FMakeMutableMaterialParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableMaterialParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275866)

<a id="sym-275986"></a>

## FMakeMutableMaterialParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableMaterialParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275867)

<a id="sym-275987"></a>

## FMakeMutableMaterialParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableMaterialParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275868)

<a id="sym-275988"></a>

## FMakeMutableMaterialParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableMaterialParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableMaterialParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275869)

<a id="sym-275989"></a>

## FMakeMutableParametersArrayBaseNode::AddDefaultInputs

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 29 · prototype

```
void FMakeMutableParametersArrayBaseNode::AddDefaultInputs(TArray<T> & InParametersArray)
```

[Разбор связанной реализации](symbols-0276.md#sym-276000)

<a id="sym-275990"></a>

## FMakeMutableParametersArrayBaseNode::EvaluateParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 32 · prototype

```
void FMakeMutableParametersArrayBaseNode::EvaluateParameterNode(const TArray<T> & InputParameters,const TArray<T> & OutputParameters,UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276001)

<a id="sym-275991"></a>

## FMakeMutableParametersArrayBaseNode::GetConnectionReference

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 35 · prototype

```
UE::Dataflow::TConnectionReference<T> FMakeMutableParametersArrayBaseNode::GetConnectionReference(const TArray<T> & ParametersArray,int32 Index) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276002)

<a id="sym-275992"></a>

## FMakeMutableParametersArrayBaseNode::AddParameterPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 38 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableParametersArrayBaseNode::AddParameterPin(TArray<T> & InOutParametersArray)
```

[Разбор связанной реализации](symbols-0277.md#sym-276003)

<a id="sym-275993"></a>

## FMakeMutableParametersArrayBaseNode::CanRemoveParameterPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 41 · prototype

```
bool FMakeMutableParametersArrayBaseNode::CanRemoveParameterPin(const TArray<T> & ParametersArray) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276004)

<a id="sym-275994"></a>

## FMakeMutableParametersArrayBaseNode::GetParameterPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 44 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableParametersArrayBaseNode::GetParameterPinsToRemove(const TArray<T> & ParametersArray) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276005)

<a id="sym-275995"></a>

## FMakeMutableParametersArrayBaseNode::OnParameterPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 47 · prototype

```
void FMakeMutableParametersArrayBaseNode::OnParameterPinRemoved(TArray<T> & InParametersArray,const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0277.md#sym-276006)

<a id="sym-275996"></a>

## FMakeMutableParametersArrayBaseNode::PostNodeSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 50 · prototype

```
void FMakeMutableParametersArrayBaseNode::PostNodeSerialize(const TArray<T> & ParametersArray,const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0277.md#sym-276007)

<a id="sym-275997"></a>

## FMakeMutableParametersArrayBaseNode::CanAddPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 53 · prototype

```
bool FMakeMutableParametersArrayBaseNode::CanAddPin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275999)

Комментарий исходника

```
FDataflowNode
```

<a id="sym-275998"></a>

## FMakeMutableParametersArrayBaseNode::FMakeMutableParametersArrayBaseNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 57 · function

```
FMakeMutableParametersArrayBaseNode::FMakeMutableParametersArrayBaseNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 57–60

```
58 Инициализирует — : Super(InParam, InGuid)
59 Пустое тело функции.
```

<a id="sym-275999"></a>

## FMakeMutableParametersArrayBaseNode::CanAddPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 62 · function

```
bool FMakeMutableParametersArrayBaseNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-276000"></a>

## FMakeMutableParametersArrayBaseNode::AddDefaultInputs

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 69 · function

```
void FMakeMutableParametersArrayBaseNode::AddDefaultInputs(TArray<T> & InParametersArray)
```

AST · строки 69–75

```
71 Цикл — for (int32 Index = 0; Index < MinRequiredInputsCount; ++Index)
73   Вызывает AddParameterPin(InParametersArray)
```

